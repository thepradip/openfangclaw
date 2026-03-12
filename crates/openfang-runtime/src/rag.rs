//! RAG (Retrieval-Augmented Generation) document ingestion (adapted from ZeroClaw).
//!
//! Supports loading, chunking, and retrieving documents for context injection.
//! Phase 1: Keyword-based retrieval. Phase 2: Vector embeddings via Qdrant.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// A chunk of a document for retrieval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentChunk {
    /// Source file path.
    pub source: String,
    /// Optional tag (e.g., board name, topic).
    pub tag: Option<String>,
    /// The text content of this chunk.
    pub content: String,
    /// Chunk index within the source document.
    pub chunk_index: usize,
}

/// Configuration for the RAG system.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RagConfig {
    pub enabled: bool,
    pub documents_dir: String,
    pub chunk_size_chars: usize,
    pub chunk_overlap_chars: usize,
    pub max_results: usize,
}

impl Default for RagConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            documents_dir: "documents".to_string(),
            chunk_size_chars: 2000,
            chunk_overlap_chars: 200,
            max_results: 5,
        }
    }
}

/// The RAG document store.
pub struct RagStore {
    chunks: Vec<DocumentChunk>,
    config: RagConfig,
}

impl RagStore {
    /// Create a new RAG store with the given configuration.
    pub fn new(config: RagConfig) -> Self {
        Self {
            chunks: Vec::new(),
            config,
        }
    }

    /// Load documents from the configured directory.
    pub fn load_from_dir(&mut self, base_dir: &Path) -> Result<usize, String> {
        let docs_dir = base_dir.join(&self.config.documents_dir);
        if !docs_dir.exists() {
            return Ok(0);
        }

        let mut count = 0;
        self.load_recursive(&docs_dir, &mut count)?;
        Ok(count)
    }

    fn load_recursive(&mut self, dir: &Path, count: &mut usize) -> Result<(), String> {
        let entries = std::fs::read_dir(dir)
            .map_err(|e| format!("Failed to read directory {}: {e}", dir.display()))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("Directory entry error: {e}"))?;
            let path = entry.path();

            if path.is_dir() {
                self.load_recursive(&path, count)?;
            } else {
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                match ext {
                    "md" | "txt" | "text" | "rst" => {
                        self.load_text_file(&path)?;
                        *count += 1;
                    }
                    _ => {} // Skip unsupported formats
                }
            }
        }
        Ok(())
    }

    /// Load and chunk a single text file.
    pub fn load_text_file(&mut self, path: &Path) -> Result<(), String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;

        let tag = path.file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string());

        let source = path.to_string_lossy().to_string();
        let chunks = self.chunk_text(&content);

        for (i, chunk) in chunks.into_iter().enumerate() {
            self.chunks.push(DocumentChunk {
                source: source.clone(),
                tag: tag.clone(),
                content: chunk,
                chunk_index: i,
            });
        }

        Ok(())
    }

    /// Add a document directly (not from file).
    pub fn add_document(&mut self, source: &str, tag: Option<&str>, content: &str) {
        let chunks = self.chunk_text(content);
        for (i, chunk) in chunks.into_iter().enumerate() {
            self.chunks.push(DocumentChunk {
                source: source.to_string(),
                tag: tag.map(|t| t.to_string()),
                content: chunk,
                chunk_index: i,
            });
        }
    }

    /// Retrieve chunks matching a keyword query.
    pub fn retrieve_by_keyword(
        &self,
        query: &str,
        tag: Option<&str>,
        max_results: Option<usize>,
    ) -> Vec<&DocumentChunk> {
        let max = max_results.unwrap_or(self.config.max_results);
        let query_lower = query.to_lowercase();
        let keywords: Vec<&str> = query_lower.split_whitespace().collect();

        let mut scored: Vec<(usize, &DocumentChunk)> = self.chunks.iter()
            .filter(|c| tag.is_none_or(|t| c.tag.as_deref() == Some(t)))
            .map(|c| {
                let content_lower = c.content.to_lowercase();
                let score = keywords.iter()
                    .filter(|kw| content_lower.contains(*kw))
                    .count();
                (score, c)
            })
            .filter(|(score, _)| *score > 0)
            .collect();

        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.into_iter().take(max).map(|(_, c)| c).collect()
    }

    /// Get the total number of chunks loaded.
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Get all unique tags.
    pub fn tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = self.chunks.iter()
            .filter_map(|c| c.tag.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        tags.sort();
        tags
    }

    fn chunk_text(&self, text: &str) -> Vec<String> {
        let size = self.config.chunk_size_chars;
        let overlap = self.config.chunk_overlap_chars;

        if text.len() <= size {
            return vec![text.to_string()];
        }

        let mut chunks = Vec::new();
        let mut start = 0;

        while start < text.len() {
            let end = (start + size).min(text.len());
            // Try to break at a paragraph or sentence boundary
            let actual_end = if end < text.len() {
                text[start..end].rfind("\n\n")
                    .or_else(|| text[start..end].rfind('\n'))
                    .or_else(|| text[start..end].rfind(". "))
                    .map(|pos| start + pos + 1)
                    .unwrap_or(end)
            } else {
                end
            };

            chunks.push(text[start..actual_end].to_string());

            if actual_end >= text.len() {
                break;
            }
            start = if actual_end > overlap { actual_end - overlap } else { actual_end };
        }

        chunks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunking_small_document() {
        let store = RagStore::new(RagConfig::default());
        let chunks = store.chunk_text("Short document.");
        assert_eq!(chunks.len(), 1);
    }

    #[test]
    fn test_chunking_large_document() {
        let config = RagConfig {
            chunk_size_chars: 100,
            chunk_overlap_chars: 20,
            ..Default::default()
        };
        let store = RagStore::new(config);
        let text = "A ".repeat(200); // 400 chars
        let chunks = store.chunk_text(&text);
        assert!(chunks.len() > 1);
    }

    #[test]
    fn test_keyword_retrieval() {
        let mut store = RagStore::new(RagConfig::default());
        store.add_document("doc1.md", Some("rust"), "Rust is a systems programming language focused on safety.");
        store.add_document("doc2.md", Some("python"), "Python is a high-level dynamic language.");
        store.add_document("doc3.md", Some("rust"), "Cargo is Rust's package manager and build system.");

        let results = store.retrieve_by_keyword("rust", None, None);
        assert_eq!(results.len(), 2);

        let results = store.retrieve_by_keyword("rust", Some("rust"), None);
        assert_eq!(results.len(), 2);

        let results = store.retrieve_by_keyword("python", None, None);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_add_document() {
        let mut store = RagStore::new(RagConfig::default());
        store.add_document("test.md", Some("topic"), "Some content here.");
        assert_eq!(store.chunk_count(), 1);
        assert_eq!(store.tags(), vec!["topic"]);
    }

    #[test]
    fn test_rag_config_defaults() {
        let cfg = RagConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.chunk_size_chars, 2000);
        assert_eq!(cfg.max_results, 5);
    }
}
