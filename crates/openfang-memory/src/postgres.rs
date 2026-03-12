//! PostgreSQL memory backend for distributed deployments (adapted from ZeroClaw).
//!
//! Provides a persistent memory store backed by PostgreSQL, suitable for
//! multi-instance deployments where SQLite's single-writer limitation is a bottleneck.

use serde::{Deserialize, Serialize};

/// Configuration for PostgreSQL memory backend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PostgresConfig {
    pub enabled: bool,
    pub connection_url: String,
    pub schema: String,
    pub max_connections: u32,
    pub connect_timeout_secs: u64,
}

impl Default for PostgresConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            connection_url: "postgres://localhost:5432/openfang".to_string(),
            schema: "openfang".to_string(),
            max_connections: 5,
            connect_timeout_secs: 30,
        }
    }
}

/// Memory category for organizing stored data.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryCategory {
    Core,
    Daily,
    Conversation,
    Custom(String),
}

impl std::fmt::Display for MemoryCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Core => write!(f, "core"),
            Self::Daily => write!(f, "daily"),
            Self::Conversation => write!(f, "conversation"),
            Self::Custom(name) => write!(f, "custom:{name}"),
        }
    }
}

impl From<&str> for MemoryCategory {
    fn from(s: &str) -> Self {
        match s {
            "core" => Self::Core,
            "daily" => Self::Daily,
            "conversation" => Self::Conversation,
            other => {
                if let Some(name) = other.strip_prefix("custom:") {
                    Self::Custom(name.to_string())
                } else {
                    Self::Custom(other.to_string())
                }
            }
        }
    }
}

/// A memory entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub key: String,
    pub content: String,
    pub category: MemoryCategory,
    pub session_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// PostgreSQL memory store (abstract implementation — actual DB calls need tokio-postgres).
///
/// This provides the interface and SQL generation. Wire it up with `tokio-postgres`
/// or `sqlx` for actual database connectivity.
pub struct PostgresMemoryStore {
    config: PostgresConfig,
    // In a full implementation, this would hold a connection pool.
    // For now, we provide the SQL and interface.
}

impl PostgresMemoryStore {
    pub fn new(config: PostgresConfig) -> Self {
        Self { config }
    }

    /// SQL to create the schema and tables.
    pub fn init_sql(&self) -> String {
        let schema = &self.config.schema;
        format!(
            r#"
CREATE SCHEMA IF NOT EXISTS {schema};

CREATE TABLE IF NOT EXISTS {schema}.memories (
    id TEXT PRIMARY KEY,
    key TEXT UNIQUE NOT NULL,
    content TEXT NOT NULL,
    category TEXT NOT NULL,
    session_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_memories_category ON {schema}.memories(category);
CREATE INDEX IF NOT EXISTS idx_memories_session_id ON {schema}.memories(session_id);
CREATE INDEX IF NOT EXISTS idx_memories_updated_at ON {schema}.memories(updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_memories_key ON {schema}.memories(key);
"#
        )
    }

    /// SQL to store a memory entry (upsert).
    pub fn store_sql(&self) -> String {
        let schema = &self.config.schema;
        format!(
            r#"
INSERT INTO {schema}.memories (id, key, content, category, session_id, created_at, updated_at)
VALUES ($1, $2, $3, $4, $5, NOW(), NOW())
ON CONFLICT (key) DO UPDATE SET
    content = EXCLUDED.content,
    category = EXCLUDED.category,
    session_id = EXCLUDED.session_id,
    updated_at = NOW()
"#
        )
    }

    /// SQL to retrieve by ID.
    pub fn retrieve_by_id_sql(&self) -> String {
        let schema = &self.config.schema;
        format!("SELECT * FROM {schema}.memories WHERE id = $1")
    }

    /// SQL to retrieve by category.
    pub fn retrieve_by_category_sql(&self) -> String {
        let schema = &self.config.schema;
        format!(
            "SELECT * FROM {schema}.memories WHERE category = $1 ORDER BY updated_at DESC LIMIT $2"
        )
    }

    /// SQL to search by keyword.
    pub fn search_sql(&self) -> String {
        let schema = &self.config.schema;
        format!(
            "SELECT * FROM {schema}.memories WHERE content ILIKE '%' || $1 || '%' ORDER BY updated_at DESC LIMIT $2"
        )
    }

    /// SQL to delete a memory entry.
    pub fn delete_sql(&self) -> String {
        let schema = &self.config.schema;
        format!("DELETE FROM {schema}.memories WHERE id = $1")
    }

    /// SQL to delete all memories for a session.
    pub fn delete_session_sql(&self) -> String {
        let schema = &self.config.schema;
        format!("DELETE FROM {schema}.memories WHERE session_id = $1")
    }

    /// Get the configuration.
    pub fn config(&self) -> &PostgresConfig {
        &self.config
    }

    /// Validate the schema name to prevent SQL injection.
    pub fn validate_schema(schema: &str) -> bool {
        !schema.is_empty()
            && schema.len() <= 63
            && schema.chars().all(|c| c.is_alphanumeric() || c == '_')
            && schema.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postgres_config_defaults() {
        let cfg = PostgresConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.schema, "openfang");
    }

    #[test]
    fn memory_category_display() {
        assert_eq!(MemoryCategory::Core.to_string(), "core");
        assert_eq!(MemoryCategory::Daily.to_string(), "daily");
        assert_eq!(MemoryCategory::Custom("test".into()).to_string(), "custom:test");
    }

    #[test]
    fn memory_category_from_str() {
        assert_eq!(MemoryCategory::from("core"), MemoryCategory::Core);
        assert_eq!(MemoryCategory::from("daily"), MemoryCategory::Daily);
        assert_eq!(MemoryCategory::from("custom:test"), MemoryCategory::Custom("test".into()));
    }

    #[test]
    fn init_sql_uses_schema() {
        let store = PostgresMemoryStore::new(PostgresConfig {
            schema: "myschema".into(),
            ..Default::default()
        });
        let sql = store.init_sql();
        assert!(sql.contains("myschema.memories"));
    }

    #[test]
    fn validate_schema_names() {
        assert!(PostgresMemoryStore::validate_schema("openfang"));
        assert!(PostgresMemoryStore::validate_schema("my_schema"));
        assert!(!PostgresMemoryStore::validate_schema("")); // Empty
        assert!(!PostgresMemoryStore::validate_schema("1bad")); // Starts with digit
        assert!(!PostgresMemoryStore::validate_schema("has spaces")); // Spaces
        assert!(!PostgresMemoryStore::validate_schema("drop;table")); // SQL injection
    }

    #[test]
    fn store_sql_is_upsert() {
        let store = PostgresMemoryStore::new(PostgresConfig::default());
        let sql = store.store_sql();
        assert!(sql.contains("ON CONFLICT"));
        assert!(sql.contains("DO UPDATE"));
    }
}
