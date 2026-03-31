use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Detail level for context retrieval.
/// L0 = short summary (~100 tokens), L1 = overview (~2k tokens), L2 = full content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    L0,
    L1,
    L2,
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Level::L0 => write!(f, "l0"),
            Level::L1 => write!(f, "l1"),
            Level::L2 => write!(f, "l2"),
        }
    }
}

impl std::str::FromStr for Level {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "l0" => Ok(Level::L0),
            "l1" => Ok(Level::L1),
            "l2" => Ok(Level::L2),
            _ => Err(anyhow::anyhow!("Invalid level: {s}. Use l0, l1, or l2")),
        }
    }
}

/// A stored document with its summaries and metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub path: String,
    pub content: String,
    pub l0_summary: String,
    pub l1_summary: String,
    pub source: Source,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Where the document came from.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Source {
    File { file_path: String },
    Git { repo_url: String, file_path: String },
    Text { label: String },
}

/// A search result with relevance score.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub path: String,
    pub score: f32,
    pub content: String,
    pub level: Level,
}

/// A stored memory (key-value with metadata).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub id: String,
    pub key: String,
    pub value: String,
    pub source: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Embedding vector.
pub type Embedding = Vec<f32>;
