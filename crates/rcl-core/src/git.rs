use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use crate::embeddings::EmbeddingConfig;
use crate::storage::Storage;

/// Clone a git repo into a local directory and ingest its files.
pub async fn ingest_repo(
    storage: &Storage,
    embed_config: &EmbeddingConfig,
    repo_url: &str,
    data_dir: &str,
) -> Result<Vec<String>> {
    // Derive a folder name from the repo URL
    let repo_name = repo_url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("repo")
        .trim_end_matches(".git");

    let clone_dir = Path::new(data_dir).join("repos").join(repo_name);

    if clone_dir.exists() {
        // Pull latest
        let output = Command::new("git")
            .args(["pull"])
            .current_dir(&clone_dir)
            .output()
            .context("Failed to run git pull")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("git pull failed: {stderr}");
        }
    } else {
        // Clone
        let output = Command::new("git")
            .args(["clone", "--depth", "1", repo_url, &clone_dir.to_string_lossy()])
            .output()
            .context("Failed to run git clone")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("git clone failed: {stderr}");
        }
    }

    let prefix = format!("git/{repo_name}");
    crate::ingest::ingest_path(storage, embed_config, &clone_dir.to_string_lossy(), Some(&prefix)).await
}
