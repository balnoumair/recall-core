use anyhow::Result;

use crate::models::Memory;
use crate::storage::Storage;

/// Store a memory (key-value pair with optional source).
pub fn remember(storage: &Storage, key: &str, value: &str, source: Option<&str>) -> Result<String> {
    storage.upsert_memory(key, value, source)
}

/// List all stored memories.
pub fn list(storage: &Storage) -> Result<Vec<Memory>> {
    storage.list_memories()
}

/// Delete a memory by key.
pub fn forget(storage: &Storage, key: &str) -> Result<bool> {
    storage.delete_memory(key)
}
