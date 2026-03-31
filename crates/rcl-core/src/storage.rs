use anyhow::Result;
use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::models::{Document, Embedding, Level, Memory, SearchResult, Source};

/// SQLite-backed storage for documents, embeddings, and memories.
pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let storage = Self { conn };
        storage.migrate()?;
        Ok(storage)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS documents (
                id          TEXT PRIMARY KEY,
                path        TEXT NOT NULL UNIQUE,
                content     TEXT NOT NULL,
                l0_summary  TEXT NOT NULL DEFAULT '',
                l1_summary  TEXT NOT NULL DEFAULT '',
                source_json TEXT NOT NULL DEFAULT '{}',
                created_at  TEXT NOT NULL,
                updated_at  TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS embeddings (
                doc_id  TEXT PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,
                vector  BLOB NOT NULL
            );

            CREATE TABLE IF NOT EXISTS memories (
                id         TEXT PRIMARY KEY,
                key        TEXT NOT NULL UNIQUE,
                value      TEXT NOT NULL,
                source     TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_documents_path ON documents(path);
            CREATE INDEX IF NOT EXISTS idx_memories_key ON memories(key);
            ",
        )?;
        Ok(())
    }

    // -- Documents --

    pub fn insert_document(&self, path: &str, content: &str, l0: &str, l1: &str, source: &Source) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let source_json = serde_json::to_string(source)?;

        self.conn.execute(
            "INSERT INTO documents (id, path, content, l0_summary, l1_summary, source_json, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(path) DO UPDATE SET
                content = excluded.content,
                l0_summary = excluded.l0_summary,
                l1_summary = excluded.l1_summary,
                source_json = excluded.source_json,
                updated_at = excluded.updated_at",
            params![id, path, content, l0, l1, source_json, now, now],
        )?;

        // If upserted, return existing id
        let actual_id: String = self.conn.query_row(
            "SELECT id FROM documents WHERE path = ?1",
            params![path],
            |row| row.get(0),
        )?;

        Ok(actual_id)
    }

    pub fn get_document(&self, path: &str) -> Result<Option<Document>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, content, l0_summary, l1_summary, source_json, created_at, updated_at
             FROM documents WHERE path = ?1",
        )?;

        let result = stmt.query_row(params![path], |row| {
            Ok(DocumentRow {
                id: row.get(0)?,
                path: row.get(1)?,
                content: row.get(2)?,
                l0_summary: row.get(3)?,
                l1_summary: row.get(4)?,
                source_json: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        });

        match result {
            Ok(r) => Ok(Some(r.into_document()?)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn list_documents(&self, prefix: Option<&str>) -> Result<Vec<Document>> {
        let query = match prefix {
            Some(_) => "SELECT id, path, content, l0_summary, l1_summary, source_json, created_at, updated_at
                         FROM documents WHERE path LIKE ?1 ORDER BY path",
            None => "SELECT id, path, content, l0_summary, l1_summary, source_json, created_at, updated_at
                     FROM documents ORDER BY path",
        };

        let mut stmt = self.conn.prepare(query)?;

        let rows = if let Some(p) = prefix {
            stmt.query_map(params![format!("{p}%")], row_to_doc_row)?
        } else {
            stmt.query_map([], row_to_doc_row)?
        };

        let mut docs = Vec::new();
        for row in rows {
            docs.push(row?.into_document()?);
        }
        Ok(docs)
    }

    pub fn delete_document(&self, path: &str) -> Result<bool> {
        let changed = self.conn.execute("DELETE FROM documents WHERE path = ?1", params![path])?;
        Ok(changed > 0)
    }

    // -- Embeddings --

    pub fn store_embedding(&self, doc_id: &str, embedding: &Embedding) -> Result<()> {
        let bytes = embedding_to_bytes(embedding);
        self.conn.execute(
            "INSERT INTO embeddings (doc_id, vector) VALUES (?1, ?2)
             ON CONFLICT(doc_id) DO UPDATE SET vector = excluded.vector",
            params![doc_id, bytes],
        )?;
        Ok(())
    }

    pub fn get_all_embeddings(&self) -> Result<Vec<(String, String, Embedding)>> {
        let mut stmt = self.conn.prepare(
            "SELECT e.doc_id, d.path, e.vector
             FROM embeddings e JOIN documents d ON e.doc_id = d.id",
        )?;

        let rows = stmt.query_map([], |row| {
            let doc_id: String = row.get(0)?;
            let path: String = row.get(1)?;
            let bytes: Vec<u8> = row.get(2)?;
            Ok((doc_id, path, bytes_to_embedding(&bytes)))
        })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(row?);
        }
        Ok(results)
    }

    /// Brute-force cosine similarity search. Returns top-k results.
    pub fn search(&self, query_embedding: &Embedding, limit: usize, level: Level) -> Result<Vec<SearchResult>> {
        let all = self.get_all_embeddings()?;

        let mut scored: Vec<(String, String, f32)> = all
            .iter()
            .map(|(doc_id, path, emb)| {
                let score = cosine_similarity(query_embedding, emb);
                (doc_id.clone(), path.clone(), score)
            })
            .collect();

        scored.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(limit);

        let mut results = Vec::new();
        for (doc_id, path, score) in scored {
            let content = self.get_content_at_level(&doc_id, level)?;
            results.push(SearchResult {
                id: doc_id,
                path,
                score,
                content,
                level,
            });
        }

        Ok(results)
    }

    fn get_content_at_level(&self, doc_id: &str, level: Level) -> Result<String> {
        let (l0, l1, content): (String, String, String) = self.conn.query_row(
            "SELECT l0_summary, l1_summary, content FROM documents WHERE id = ?1",
            params![doc_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;

        Ok(match level {
            Level::L0 => l0,
            Level::L1 => l1,
            Level::L2 => content,
        })
    }

    // -- Memories --

    pub fn upsert_memory(&self, key: &str, value: &str, source: Option<&str>) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO memories (id, key, value, source, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(key) DO UPDATE SET
                value = excluded.value,
                source = excluded.source,
                updated_at = excluded.updated_at",
            params![id, key, value, source, now, now],
        )?;

        let actual_id: String = self.conn.query_row(
            "SELECT id FROM memories WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )?;

        Ok(actual_id)
    }

    pub fn list_memories(&self) -> Result<Vec<Memory>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, key, value, source, created_at, updated_at FROM memories ORDER BY updated_at DESC",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(Memory {
                id: row.get(0)?,
                key: row.get(1)?,
                value: row.get(2)?,
                source: row.get(3)?,
                created_at: row.get::<_, String>(4)?.parse().unwrap_or_default(),
                updated_at: row.get::<_, String>(5)?.parse().unwrap_or_default(),
            })
        })?;

        let mut memories = Vec::new();
        for row in rows {
            memories.push(row?);
        }
        Ok(memories)
    }

    pub fn delete_memory(&self, key: &str) -> Result<bool> {
        let changed = self.conn.execute("DELETE FROM memories WHERE key = ?1", params![key])?;
        Ok(changed > 0)
    }
}

// -- Helpers --

struct DocumentRow {
    id: String,
    path: String,
    content: String,
    l0_summary: String,
    l1_summary: String,
    source_json: String,
    created_at: String,
    updated_at: String,
}

impl DocumentRow {
    fn into_document(self) -> Result<Document> {
        Ok(Document {
            id: self.id,
            path: self.path,
            content: self.content,
            l0_summary: self.l0_summary,
            l1_summary: self.l1_summary,
            source: serde_json::from_str(&self.source_json)?,
            created_at: self.created_at.parse()?,
            updated_at: self.updated_at.parse()?,
        })
    }
}

fn row_to_doc_row(row: &rusqlite::Row) -> rusqlite::Result<DocumentRow> {
    Ok(DocumentRow {
        id: row.get(0)?,
        path: row.get(1)?,
        content: row.get(2)?,
        l0_summary: row.get(3)?,
        l1_summary: row.get(4)?,
        source_json: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn embedding_to_bytes(embedding: &Embedding) -> Vec<u8> {
    embedding.iter().flat_map(|f| f.to_le_bytes()).collect()
}

fn bytes_to_embedding(bytes: &[u8]) -> Embedding {
    bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect()
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }

    let mut dot = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;

    for (x, y) in a.iter().zip(b.iter()) {
        dot += x * y;
        norm_a += x * x;
        norm_b += y * y;
    }

    let denom = norm_a.sqrt() * norm_b.sqrt();
    if denom == 0.0 { 0.0 } else { dot / denom }
}
