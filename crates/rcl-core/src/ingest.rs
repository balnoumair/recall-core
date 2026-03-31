use std::path::Path;

use anyhow::{Context, Result};

use crate::embeddings::{self, EmbeddingConfig};
use crate::models::Source;
use crate::storage::Storage;

/// Ingest a file or directory into the store.
/// For now, reads text files. Summarization is a placeholder until LLM integration.
pub async fn ingest_path(
    storage: &Storage,
    embed_config: &EmbeddingConfig,
    file_path: &str,
    base_prefix: Option<&str>,
) -> Result<Vec<String>> {
    let path = Path::new(file_path);
    let mut ingested = Vec::new();

    if path.is_dir() {
        ingest_dir(storage, embed_config, path, base_prefix.unwrap_or(""), &mut ingested).await?;
    } else {
        let id = ingest_file(storage, embed_config, path, base_prefix.unwrap_or("")).await?;
        ingested.push(id);
    }

    Ok(ingested)
}

async fn ingest_dir(
    storage: &Storage,
    embed_config: &EmbeddingConfig,
    dir: &Path,
    prefix: &str,
    ingested: &mut Vec<String>,
) -> Result<()> {
    let entries = std::fs::read_dir(dir).context("Failed to read directory")?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        // Skip hidden files and common noise
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') || name_str == "node_modules" || name_str == "target" {
            continue;
        }

        if path.is_dir() {
            Box::pin(ingest_dir(storage, embed_config, &path, prefix, ingested)).await?;
        } else {
            match ingest_file(storage, embed_config, &path, prefix).await {
                Ok(id) => ingested.push(id),
                Err(e) => eprintln!("Skipping {}: {e}", path.display()),
            }
        }
    }

    Ok(())
}

async fn ingest_file(
    storage: &Storage,
    embed_config: &EmbeddingConfig,
    file_path: &Path,
    prefix: &str,
) -> Result<String> {
    let content = std::fs::read_to_string(file_path)
        .with_context(|| format!("Failed to read {}", file_path.display()))?;

    if content.trim().is_empty() {
        anyhow::bail!("Empty file: {}", file_path.display());
    }

    let store_path = if prefix.is_empty() {
        file_path.to_string_lossy().to_string()
    } else {
        format!("{}/{}", prefix.trim_end_matches('/'), file_path.file_name().unwrap_or_default().to_string_lossy())
    };

    // Summaries: truncate for now. Replace with LLM calls later.
    let l0 = generate_l0(&content);
    let l1 = generate_l1(&content);

    let source = Source::File {
        file_path: file_path.to_string_lossy().to_string(),
    };

    let doc_id = storage.insert_document(&store_path, &content, &l0, &l1, &source)?;

    // Embed and store vector
    let embedding = embeddings::embed_text(embed_config, &content).await?;
    storage.store_embedding(&doc_id, &embedding)?;

    Ok(doc_id)
}

/// L0: First ~100 tokens worth of content (rough approximation: first 400 chars).
fn generate_l0(content: &str) -> String {
    let truncated: String = content.chars().take(400).collect();
    if content.len() > 400 {
        format!("{truncated}...")
    } else {
        truncated
    }
}

/// L1: First ~2000 tokens worth of content (rough approximation: first 8000 chars).
fn generate_l1(content: &str) -> String {
    let truncated: String = content.chars().take(8000).collect();
    if content.len() > 8000 {
        format!("{truncated}...")
    } else {
        truncated
    }
}
