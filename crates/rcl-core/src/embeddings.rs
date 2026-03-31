use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::models::Embedding;

/// Embedding provider configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingConfig {
    /// OpenAI-compatible API base URL (e.g. "https://api.openai.com/v1" or Ollama "http://localhost:11434/v1")
    pub api_base: String,
    /// API key (empty string for local providers like Ollama)
    pub api_key: String,
    /// Model name (e.g. "text-embedding-3-small", "nomic-embed-text")
    pub model: String,
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            api_base: "https://api.openai.com/v1".to_string(),
            api_key: String::new(),
            model: "text-embedding-3-small".to_string(),
        }
    }
}

#[derive(Serialize)]
struct EmbedRequest {
    model: String,
    input: Vec<String>,
}

#[derive(Deserialize)]
struct EmbedResponse {
    data: Vec<EmbedData>,
}

#[derive(Deserialize)]
struct EmbedData {
    embedding: Vec<f32>,
}

/// Generate embeddings for a list of texts using an OpenAI-compatible API.
pub async fn embed_texts(config: &EmbeddingConfig, texts: &[String]) -> Result<Vec<Embedding>> {
    if texts.is_empty() {
        return Ok(vec![]);
    }

    let client = reqwest::Client::new();
    let url = format!("{}/embeddings", config.api_base.trim_end_matches('/'));

    let body = EmbedRequest {
        model: config.model.clone(),
        input: texts.to_vec(),
    };

    let mut req = client.post(&url).json(&body);

    if !config.api_key.is_empty() {
        req = req.bearer_auth(&config.api_key);
    }

    let resp = req
        .send()
        .await
        .context("Failed to call embedding API")?
        .error_for_status()
        .context("Embedding API returned an error")?;

    let result: EmbedResponse = resp.json().await.context("Failed to parse embedding response")?;

    Ok(result.data.into_iter().map(|d| d.embedding).collect())
}

/// Generate embedding for a single text.
pub async fn embed_text(config: &EmbeddingConfig, text: &str) -> Result<Embedding> {
    let results = embed_texts(config, &[text.to_string()]).await?;
    results
        .into_iter()
        .next()
        .context("No embedding returned")
}
