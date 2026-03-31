use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

use rcl_core::embeddings::EmbeddingConfig;
use rcl_core::models::Level;
use rcl_core::storage::Storage;

/// recall-core: A simple context database for AI agents.
#[derive(Parser)]
#[command(name = "rcl", version, about)]
struct Cli {
    /// Path to the data directory (default: ~/.recall-core)
    #[arg(long, env = "RCL_DATA_DIR")]
    data_dir: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Ingest a file, directory, or git repo
    Ingest {
        /// Path or git URL to ingest
        source: String,

        /// Store path prefix (e.g. "resources/myproject")
        #[arg(long)]
        prefix: Option<String>,
    },

    /// Semantic search across stored context
    Search {
        /// Search query
        query: String,

        /// Detail level: l0, l1, l2
        #[arg(long, default_value = "l0")]
        level: String,

        /// Max results
        #[arg(long, default_value = "5")]
        limit: usize,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// List stored documents
    Ls {
        /// Path prefix filter
        prefix: Option<String>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Remove a document by path
    Rm {
        /// Document path to remove
        path: String,
    },

    /// Store a memory (key-value)
    Remember {
        /// Memory key
        key: String,

        /// Memory value
        value: String,

        /// Source label (e.g. session id)
        #[arg(long)]
        source: Option<String>,
    },

    /// List all memories
    Memories {
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Delete a memory by key
    Forget {
        /// Memory key to delete
        key: String,
    },
}

fn data_dir(cli_override: Option<&str>) -> PathBuf {
    if let Some(dir) = cli_override {
        PathBuf::from(dir)
    } else {
        dirs_path()
    }
}

fn dirs_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".recall-core")
}

fn ensure_data_dir(dir: &PathBuf) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    Ok(())
}

fn open_storage(dir: &PathBuf) -> Result<Storage> {
    let db_path = dir.join("recall.db");
    Storage::open(&db_path.to_string_lossy())
}

fn load_embed_config() -> EmbeddingConfig {
    EmbeddingConfig {
        api_base: std::env::var("RCL_EMBED_API_BASE")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_string()),
        api_key: std::env::var("RCL_EMBED_API_KEY")
            .or_else(|_| std::env::var("OPENAI_API_KEY"))
            .unwrap_or_default(),
        model: std::env::var("RCL_EMBED_MODEL")
            .unwrap_or_else(|_| "text-embedding-3-small".to_string()),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let dir = data_dir(cli.data_dir.as_deref());
    ensure_data_dir(&dir)?;
    let storage = open_storage(&dir)?;
    let embed_config = load_embed_config();

    match cli.command {
        Commands::Ingest { source, prefix } => {
            let is_git = source.starts_with("http://")
                || source.starts_with("https://")
                || source.starts_with("git@")
                || source.ends_with(".git");

            let ids = if is_git {
                rcl_core::git::ingest_repo(&storage, &embed_config, &source, &dir.to_string_lossy()).await?
            } else {
                rcl_core::ingest::ingest_path(&storage, &embed_config, &source, prefix.as_deref()).await?
            };

            println!("Ingested {} document(s)", ids.len());
        }

        Commands::Search { query, level, limit, json } => {
            let level: Level = level.parse()?;
            let results = rcl_core::retrieve::search(&storage, &embed_config, &query, level, limit).await?;

            if json {
                println!("{}", serde_json::to_string_pretty(&results)?);
            } else {
                if results.is_empty() {
                    println!("No results found.");
                }
                for r in &results {
                    println!("--- [{:.3}] {} ({})", r.score, r.path, r.level);
                    println!("{}", r.content);
                    println!();
                }
            }
        }

        Commands::Ls { prefix, json } => {
            let docs = storage.list_documents(prefix.as_deref())?;

            if json {
                let items: Vec<serde_json::Value> = docs.iter().map(|d| {
                    serde_json::json!({
                        "id": d.id,
                        "path": d.path,
                        "source": d.source,
                        "created_at": d.created_at,
                        "updated_at": d.updated_at,
                    })
                }).collect();
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                if docs.is_empty() {
                    println!("No documents stored.");
                }
                for d in &docs {
                    println!("  {}", d.path);
                }
            }
        }

        Commands::Rm { path } => {
            if storage.delete_document(&path)? {
                println!("Removed: {path}");
            } else {
                println!("Not found: {path}");
            }
        }

        Commands::Remember { key, value, source } => {
            rcl_core::memory::remember(&storage, &key, &value, source.as_deref())?;
            println!("Remembered: {key}");
        }

        Commands::Memories { json } => {
            let memories = rcl_core::memory::list(&storage)?;

            if json {
                println!("{}", serde_json::to_string_pretty(&memories)?);
            } else {
                if memories.is_empty() {
                    println!("No memories stored.");
                }
                for m in &memories {
                    println!("  [{}] {} = {}", m.updated_at.format("%Y-%m-%d"), m.key, m.value);
                }
            }
        }

        Commands::Forget { key } => {
            if rcl_core::memory::forget(&storage, &key)? {
                println!("Forgot: {key}");
            } else {
                println!("Not found: {key}");
            }
        }
    }

    Ok(())
}
