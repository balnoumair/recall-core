use anyhow::Result;

use crate::embeddings::{self, EmbeddingConfig};
use crate::models::{Level, SearchResult};
use crate::storage::Storage;

/// Search for documents matching a query using semantic similarity.
pub async fn search(
    storage: &Storage,
    embed_config: &EmbeddingConfig,
    query: &str,
    level: Level,
    limit: usize,
) -> Result<Vec<SearchResult>> {
    let query_embedding = embeddings::embed_text(embed_config, query).await?;
    storage.search(&query_embedding, limit, level)
}
