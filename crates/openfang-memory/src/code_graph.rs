//! Code-aware knowledge graph for codebase understanding.
//!
//! Provides a specialized graph overlay on top of the generic knowledge graph,
//! optimized for storing and querying code structure: files, functions, structs,
//! traits, modules, imports, call graphs, and dependencies.
//!
//! **Design philosophy:**
//! - Long-term memory: code graph stores *structural* understanding (survives sessions)
//! - Short-term memory: standard session memory handles current conversation context
//! - Incremental updates: only re-index changed files, not entire codebase
//! - Query-first: designed around "what calls X?", "what does this module export?",
//!   "what files import Y?", "show me the dependency chain" queries

use chrono::Utc;
use openfang_types::error::{OpenFangError, OpenFangResult};
use openfang_types::memory::{
    Entity, EntityType, GraphMatch, GraphPattern, Relation, RelationType,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::knowledge::KnowledgeStore;

// ─── Code entity helpers ────────────────────────────────────────────────────

/// Metadata for a file entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub language: String,
    pub size_bytes: u64,
    pub line_count: u32,
    #[serde(default)]
    pub hash: Option<String>,
}

/// Metadata for a function entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionInfo {
    pub name: String,
    pub file_path: String,
    pub line_start: u32,
    pub line_end: u32,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub is_public: bool,
    #[serde(default)]
    pub is_async: bool,
    #[serde(default)]
    pub doc_comment: Option<String>,
}

/// Metadata for a struct/class entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructInfo {
    pub name: String,
    pub file_path: String,
    pub line_start: u32,
    pub line_end: u32,
    #[serde(default)]
    pub is_public: bool,
    #[serde(default)]
    pub fields: Vec<FieldInfo>,
    #[serde(default)]
    pub derives: Vec<String>,
    #[serde(default)]
    pub doc_comment: Option<String>,
}

/// A struct field.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldInfo {
    pub name: String,
    pub field_type: String,
    pub is_public: bool,
}

/// Metadata for a trait/interface entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraitInfo {
    pub name: String,
    pub file_path: String,
    pub line_start: u32,
    pub line_end: u32,
    #[serde(default)]
    pub is_public: bool,
    #[serde(default)]
    pub methods: Vec<String>,
    #[serde(default)]
    pub doc_comment: Option<String>,
}

/// Metadata for a module entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleInfo {
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub is_public: bool,
    #[serde(default)]
    pub children: Vec<String>,
}

/// Result of a code query.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeQueryResult {
    pub entity_name: String,
    pub entity_type: String,
    pub file_path: Option<String>,
    pub line_start: Option<u32>,
    pub relation: Option<String>,
    pub related_to: Option<String>,
    pub properties: HashMap<String, serde_json::Value>,
}

// ─── CodeGraph ──────────────────────────────────────────────────────────────

/// Code-aware knowledge graph — a high-level API over the generic KnowledgeStore,
/// specialized for codebase understanding.
pub struct CodeGraph {
    store: KnowledgeStore,
    conn: Arc<Mutex<Connection>>,
}

impl CodeGraph {
    /// Create a new CodeGraph wrapping a KnowledgeStore.
    pub fn new(store: KnowledgeStore, conn: Arc<Mutex<Connection>>) -> Self {
        Self { store, conn }
    }

    // ─── Indexing: Add code entities ────────────────────────────────────

    /// Index a source file.
    pub fn index_file(&self, info: &FileInfo) -> OpenFangResult<String> {
        let props = serde_json::to_value(info)
            .map_err(|e| OpenFangError::Serialization(e.to_string()))?;
        let properties: HashMap<String, serde_json::Value> =
            serde_json::from_value(props).unwrap_or_default();

        self.store.add_entity(Entity {
            id: format!("file:{}", info.path),
            entity_type: EntityType::File,
            name: info.path.clone(),
            properties,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }

    /// Index a function/method.
    pub fn index_function(&self, info: &FunctionInfo) -> OpenFangResult<String> {
        let qualified_name = format!("{}::{}", info.file_path, info.name);
        let props = serde_json::to_value(info)
            .map_err(|e| OpenFangError::Serialization(e.to_string()))?;
        let properties: HashMap<String, serde_json::Value> =
            serde_json::from_value(props).unwrap_or_default();

        let fn_id = self.store.add_entity(Entity {
            id: format!("fn:{qualified_name}"),
            entity_type: EntityType::Function,
            name: info.name.clone(),
            properties,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })?;

        // Auto-create "contains" relation from file to function
        self.store.add_relation(Relation {
            source: format!("file:{}", info.file_path),
            relation: RelationType::Contains,
            target: fn_id.clone(),
            properties: HashMap::new(),
            confidence: 1.0,
            created_at: Utc::now(),
        })?;

        Ok(fn_id)
    }

    /// Index a struct/class.
    pub fn index_struct(&self, info: &StructInfo) -> OpenFangResult<String> {
        let qualified_name = format!("{}::{}", info.file_path, info.name);
        let props = serde_json::to_value(info)
            .map_err(|e| OpenFangError::Serialization(e.to_string()))?;
        let properties: HashMap<String, serde_json::Value> =
            serde_json::from_value(props).unwrap_or_default();

        let struct_id = self.store.add_entity(Entity {
            id: format!("struct:{qualified_name}"),
            entity_type: EntityType::Struct,
            name: info.name.clone(),
            properties,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })?;

        // Auto-create "contains" relation from file
        self.store.add_relation(Relation {
            source: format!("file:{}", info.file_path),
            relation: RelationType::Contains,
            target: struct_id.clone(),
            properties: HashMap::new(),
            confidence: 1.0,
            created_at: Utc::now(),
        })?;

        Ok(struct_id)
    }

    /// Index a trait/interface.
    pub fn index_trait(&self, info: &TraitInfo) -> OpenFangResult<String> {
        let qualified_name = format!("{}::{}", info.file_path, info.name);
        let props = serde_json::to_value(info)
            .map_err(|e| OpenFangError::Serialization(e.to_string()))?;
        let properties: HashMap<String, serde_json::Value> =
            serde_json::from_value(props).unwrap_or_default();

        let trait_id = self.store.add_entity(Entity {
            id: format!("trait:{qualified_name}"),
            entity_type: EntityType::Trait,
            name: info.name.clone(),
            properties,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })?;

        self.store.add_relation(Relation {
            source: format!("file:{}", info.file_path),
            relation: RelationType::Contains,
            target: trait_id.clone(),
            properties: HashMap::new(),
            confidence: 1.0,
            created_at: Utc::now(),
        })?;

        Ok(trait_id)
    }

    /// Index a module.
    pub fn index_module(&self, info: &ModuleInfo) -> OpenFangResult<String> {
        let props = serde_json::to_value(info)
            .map_err(|e| OpenFangError::Serialization(e.to_string()))?;
        let properties: HashMap<String, serde_json::Value> =
            serde_json::from_value(props).unwrap_or_default();

        self.store.add_entity(Entity {
            id: format!("mod:{}", info.name),
            entity_type: EntityType::Module,
            name: info.name.clone(),
            properties,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
    }

    // ─── Relationships ─────────────────────────────────────────────────

    /// Record that function A calls function B.
    pub fn add_call(&self, caller: &str, callee: &str) -> OpenFangResult<String> {
        self.store.add_relation(Relation {
            source: caller.to_string(),
            relation: RelationType::Calls,
            target: callee.to_string(),
            properties: HashMap::new(),
            confidence: 1.0,
            created_at: Utc::now(),
        })
    }

    /// Record that file A imports from file/module B.
    pub fn add_import(&self, importer: &str, imported: &str) -> OpenFangResult<String> {
        self.store.add_relation(Relation {
            source: importer.to_string(),
            relation: RelationType::Imports,
            target: imported.to_string(),
            properties: HashMap::new(),
            confidence: 1.0,
            created_at: Utc::now(),
        })
    }

    /// Record that struct implements a trait.
    pub fn add_implements(
        &self,
        struct_id: &str,
        trait_id: &str,
    ) -> OpenFangResult<String> {
        self.store.add_relation(Relation {
            source: struct_id.to_string(),
            relation: RelationType::Implements,
            target: trait_id.to_string(),
            properties: HashMap::new(),
            confidence: 1.0,
            created_at: Utc::now(),
        })
    }

    /// Record a dependency (crate A depends on crate B).
    pub fn add_dependency(
        &self,
        dependent: &str,
        dependency: &str,
        version: Option<&str>,
    ) -> OpenFangResult<String> {
        let mut props = HashMap::new();
        if let Some(v) = version {
            props.insert("version".to_string(), serde_json::Value::String(v.to_string()));
        }
        self.store.add_relation(Relation {
            source: dependent.to_string(),
            relation: RelationType::DependsOn,
            target: dependency.to_string(),
            properties: props,
            confidence: 1.0,
            created_at: Utc::now(),
        })
    }

    // ─── Queries ────────────────────────────────────────────────────────

    /// Find all functions in a file.
    pub fn functions_in_file(&self, file_path: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: Some(format!("file:{file_path}")),
            relation: Some(RelationType::Contains),
            target: None,
            max_depth: 1,
        })
    }

    /// Find what calls a given function.
    pub fn callers_of(&self, function_id: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: None,
            relation: Some(RelationType::Calls),
            target: Some(function_id.to_string()),
            max_depth: 1,
        })
    }

    /// Find what a function calls.
    pub fn callees_of(&self, function_id: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: Some(function_id.to_string()),
            relation: Some(RelationType::Calls),
            target: None,
            max_depth: 1,
        })
    }

    /// Find all files that import a given module/file.
    pub fn importers_of(&self, module_id: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: None,
            relation: Some(RelationType::Imports),
            target: Some(module_id.to_string()),
            max_depth: 1,
        })
    }

    /// Find what a file imports.
    pub fn imports_of(&self, file_id: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: Some(file_id.to_string()),
            relation: Some(RelationType::Imports),
            target: None,
            max_depth: 1,
        })
    }

    /// Find all structs that implement a trait.
    pub fn implementors_of(&self, trait_id: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: None,
            relation: Some(RelationType::Implements),
            target: Some(trait_id.to_string()),
            max_depth: 1,
        })
    }

    /// Find all dependencies of a crate/module.
    pub fn dependencies_of(&self, crate_id: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: Some(crate_id.to_string()),
            relation: Some(RelationType::DependsOn),
            target: None,
            max_depth: 1,
        })
    }

    /// Find all reverse dependencies (what depends on this crate).
    pub fn dependents_of(&self, crate_id: &str) -> OpenFangResult<Vec<GraphMatch>> {
        self.store.query_graph(GraphPattern {
            source: None,
            relation: Some(RelationType::DependsOn),
            target: Some(crate_id.to_string()),
            max_depth: 1,
        })
    }

    /// Search entities by name (fuzzy).
    pub fn search_by_name(&self, query: &str) -> OpenFangResult<Vec<CodeQueryResult>> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| OpenFangError::Internal(e.to_string()))?;

        let pattern = format!("%{query}%");
        let mut stmt = conn
            .prepare(
                "SELECT id, entity_type, name, properties FROM entities
                 WHERE name LIKE ?1 OR id LIKE ?1
                 ORDER BY name LIMIT 50",
            )
            .map_err(|e| OpenFangError::Memory(e.to_string()))?;

        let rows = stmt
            .query_map([&pattern], |row| {
                let id: String = row.get(0)?;
                let etype: String = row.get(1)?;
                let name: String = row.get(2)?;
                let props_str: String = row.get(3)?;
                Ok((id, etype, name, props_str))
            })
            .map_err(|e| OpenFangError::Memory(e.to_string()))?;

        let mut results = Vec::new();
        for row in rows {
            let (id, etype, name, props_str) =
                row.map_err(|e| OpenFangError::Memory(e.to_string()))?;
            let properties: HashMap<String, serde_json::Value> =
                serde_json::from_str(&props_str).unwrap_or_default();
            let file_path = properties
                .get("file_path")
                .and_then(|v| v.as_str())
                .or_else(|| properties.get("path").and_then(|v| v.as_str()))
                .map(|s| s.to_string());
            let line_start = properties
                .get("line_start")
                .and_then(|v| v.as_u64())
                .map(|v| v as u32);

            results.push(CodeQueryResult {
                entity_name: name,
                entity_type: etype,
                file_path,
                line_start,
                relation: None,
                related_to: None,
                properties: HashMap::from([("id".to_string(), serde_json::Value::String(id))]),
            });
        }
        Ok(results)
    }

    /// Get summary stats of the code graph.
    pub fn stats(&self) -> OpenFangResult<CodeGraphStats> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| OpenFangError::Internal(e.to_string()))?;

        let count_entity = |etype: &str| -> u32 {
            conn.query_row(
                "SELECT COUNT(*) FROM entities WHERE entity_type = ?1",
                [etype],
                |row| row.get(0),
            )
            .unwrap_or(0)
        };

        let count_relation = |rtype: &str| -> u32 {
            conn.query_row(
                "SELECT COUNT(*) FROM relations WHERE relation_type = ?1",
                [rtype],
                |row| row.get(0),
            )
            .unwrap_or(0)
        };

        let total_entities: u32 = conn
            .query_row("SELECT COUNT(*) FROM entities", [], |row| row.get(0))
            .unwrap_or(0);
        let total_relations: u32 = conn
            .query_row("SELECT COUNT(*) FROM relations", [], |row| row.get(0))
            .unwrap_or(0);

        Ok(CodeGraphStats {
            total_entities,
            total_relations,
            files: count_entity(r#""file""#),
            functions: count_entity(r#""function""#),
            structs: count_entity(r#""struct""#),
            traits: count_entity(r#""trait""#),
            modules: count_entity(r#""module""#),
            calls: count_relation(r#""calls""#),
            imports: count_relation(r#""imports""#),
            implements: count_relation(r#""implements""#),
            dependencies: count_relation(r#""depends_on""#),
        })
    }

    /// Remove all entities for a file (for re-indexing).
    pub fn remove_file(&self, file_path: &str) -> OpenFangResult<()> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| OpenFangError::Internal(e.to_string()))?;

        let file_id = format!("file:{file_path}");

        // Remove relations where this file or its children are involved
        conn.execute(
            "DELETE FROM relations WHERE source_entity = ?1 OR target_entity = ?1",
            [&file_id],
        )
        .map_err(|e| OpenFangError::Memory(e.to_string()))?;

        // Remove child entities (functions, structs, traits in this file)
        let prefix = format!("fn:{file_path}::%");
        conn.execute("DELETE FROM entities WHERE id LIKE ?1", [&prefix])
            .map_err(|e| OpenFangError::Memory(e.to_string()))?;
        let prefix = format!("struct:{file_path}::%");
        conn.execute("DELETE FROM entities WHERE id LIKE ?1", [&prefix])
            .map_err(|e| OpenFangError::Memory(e.to_string()))?;
        let prefix = format!("trait:{file_path}::%");
        conn.execute("DELETE FROM entities WHERE id LIKE ?1", [&prefix])
            .map_err(|e| OpenFangError::Memory(e.to_string()))?;

        // Remove the file entity itself
        conn.execute("DELETE FROM entities WHERE id = ?1", [&file_id])
            .map_err(|e| OpenFangError::Memory(e.to_string()))?;

        // Clean up orphan relations
        conn.execute(
            "DELETE FROM relations WHERE source_entity NOT IN (SELECT id FROM entities)
             OR target_entity NOT IN (SELECT id FROM entities)",
            [],
        )
        .map_err(|e| OpenFangError::Memory(e.to_string()))?;

        Ok(())
    }
}

/// Summary statistics for the code graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeGraphStats {
    pub total_entities: u32,
    pub total_relations: u32,
    pub files: u32,
    pub functions: u32,
    pub structs: u32,
    pub traits: u32,
    pub modules: u32,
    pub calls: u32,
    pub imports: u32,
    pub implements: u32,
    pub dependencies: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migration::run_migrations;

    fn setup() -> CodeGraph {
        let conn = Connection::open_in_memory().unwrap();
        run_migrations(&conn).unwrap();
        let conn = Arc::new(Mutex::new(conn));
        let store = KnowledgeStore::new(conn.clone());
        CodeGraph::new(store, conn)
    }

    #[test]
    fn test_index_file() {
        let graph = setup();
        let id = graph
            .index_file(&FileInfo {
                path: "src/main.rs".into(),
                language: "rust".into(),
                size_bytes: 5000,
                line_count: 150,
                hash: None,
            })
            .unwrap();
        assert_eq!(id, "file:src/main.rs");
    }

    #[test]
    fn test_index_function_with_containment() {
        let graph = setup();
        graph
            .index_file(&FileInfo {
                path: "src/lib.rs".into(),
                language: "rust".into(),
                size_bytes: 3000,
                line_count: 100,
                hash: None,
            })
            .unwrap();

        let _fn_id = graph
            .index_function(&FunctionInfo {
                name: "process_data".into(),
                file_path: "src/lib.rs".into(),
                line_start: 10,
                line_end: 25,
                signature: Some("fn process_data(input: &str) -> Result<String>".into()),
                is_public: true,
                is_async: false,
                doc_comment: Some("Processes raw data".into()),
            })
            .unwrap();

        // Should have auto-created Contains relation
        let contents = graph.functions_in_file("src/lib.rs").unwrap();
        assert_eq!(contents.len(), 1);
        assert_eq!(contents[0].target.name, "process_data");
    }

    #[test]
    fn test_call_graph() {
        let graph = setup();
        graph
            .index_file(&FileInfo {
                path: "src/a.rs".into(),
                language: "rust".into(),
                size_bytes: 1000,
                line_count: 30,
                hash: None,
            })
            .unwrap();

        let fn_a = graph
            .index_function(&FunctionInfo {
                name: "foo".into(),
                file_path: "src/a.rs".into(),
                line_start: 1,
                line_end: 10,
                signature: None,
                is_public: true,
                is_async: false,
                doc_comment: None,
            })
            .unwrap();

        let fn_b = graph
            .index_function(&FunctionInfo {
                name: "bar".into(),
                file_path: "src/a.rs".into(),
                line_start: 12,
                line_end: 20,
                signature: None,
                is_public: false,
                is_async: false,
                doc_comment: None,
            })
            .unwrap();

        graph.add_call(&fn_a, &fn_b).unwrap();

        // foo calls bar
        let callees = graph.callees_of(&fn_a).unwrap();
        assert_eq!(callees.len(), 1);
        assert_eq!(callees[0].target.name, "bar");

        // bar is called by foo
        let callers = graph.callers_of(&fn_b).unwrap();
        assert_eq!(callers.len(), 1);
        assert_eq!(callers[0].source.name, "foo");
    }

    #[test]
    fn test_imports() {
        let graph = setup();
        graph
            .index_file(&FileInfo {
                path: "src/main.rs".into(),
                language: "rust".into(),
                size_bytes: 500,
                line_count: 20,
                hash: None,
            })
            .unwrap();
        let mod_id = graph
            .index_module(&ModuleInfo {
                name: "utils".into(),
                path: "src/utils.rs".into(),
                is_public: true,
                children: vec![],
            })
            .unwrap();

        graph
            .add_import("file:src/main.rs", &mod_id)
            .unwrap();

        let imports = graph.imports_of("file:src/main.rs").unwrap();
        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].target.name, "utils");
    }

    #[test]
    fn test_trait_implementation() {
        let graph = setup();
        graph
            .index_file(&FileInfo {
                path: "src/types.rs".into(),
                language: "rust".into(),
                size_bytes: 2000,
                line_count: 80,
                hash: None,
            })
            .unwrap();

        let trait_id = graph
            .index_trait(&TraitInfo {
                name: "Processor".into(),
                file_path: "src/types.rs".into(),
                line_start: 1,
                line_end: 10,
                is_public: true,
                methods: vec!["process".into()],
                doc_comment: None,
            })
            .unwrap();

        let struct_id = graph
            .index_struct(&StructInfo {
                name: "FastProcessor".into(),
                file_path: "src/types.rs".into(),
                line_start: 15,
                line_end: 30,
                is_public: true,
                fields: vec![FieldInfo {
                    name: "speed".into(),
                    field_type: "u32".into(),
                    is_public: false,
                }],
                derives: vec!["Debug".into(), "Clone".into()],
                doc_comment: None,
            })
            .unwrap();

        graph.add_implements(&struct_id, &trait_id).unwrap();

        let impls = graph.implementors_of(&trait_id).unwrap();
        assert_eq!(impls.len(), 1);
        assert_eq!(impls[0].source.name, "FastProcessor");
    }

    #[test]
    fn test_search_by_name() {
        let graph = setup();
        graph
            .index_file(&FileInfo {
                path: "src/handler.rs".into(),
                language: "rust".into(),
                size_bytes: 1000,
                line_count: 40,
                hash: None,
            })
            .unwrap();
        graph
            .index_function(&FunctionInfo {
                name: "handle_request".into(),
                file_path: "src/handler.rs".into(),
                line_start: 5,
                line_end: 20,
                signature: None,
                is_public: true,
                is_async: true,
                doc_comment: None,
            })
            .unwrap();

        let results = graph.search_by_name("handle").unwrap();
        assert!(!results.is_empty());
        assert!(results.iter().any(|r| r.entity_name == "handle_request"));
    }

    #[test]
    fn test_remove_file() {
        let graph = setup();
        graph
            .index_file(&FileInfo {
                path: "src/temp.rs".into(),
                language: "rust".into(),
                size_bytes: 500,
                line_count: 15,
                hash: None,
            })
            .unwrap();
        graph
            .index_function(&FunctionInfo {
                name: "temp_fn".into(),
                file_path: "src/temp.rs".into(),
                line_start: 1,
                line_end: 10,
                signature: None,
                is_public: false,
                is_async: false,
                doc_comment: None,
            })
            .unwrap();

        // Verify entities exist
        let results = graph.search_by_name("temp").unwrap();
        assert!(results.len() >= 2); // file + function

        // Remove file and its children
        graph.remove_file("src/temp.rs").unwrap();

        // Verify cleanup
        let results = graph.search_by_name("temp").unwrap();
        assert!(results.is_empty());
    }

    #[test]
    fn test_stats() {
        let graph = setup();
        graph
            .index_file(&FileInfo {
                path: "src/main.rs".into(),
                language: "rust".into(),
                size_bytes: 1000,
                line_count: 30,
                hash: None,
            })
            .unwrap();
        graph
            .index_function(&FunctionInfo {
                name: "main".into(),
                file_path: "src/main.rs".into(),
                line_start: 1,
                line_end: 10,
                signature: None,
                is_public: true,
                is_async: false,
                doc_comment: None,
            })
            .unwrap();

        let stats = graph.stats().unwrap();
        assert!(stats.total_entities >= 2);
        assert!(stats.total_relations >= 1); // Contains
    }

    #[test]
    fn test_dependencies() {
        let graph = setup();
        let crate_a = graph
            .index_module(&ModuleInfo {
                name: "openfang-kernel".into(),
                path: "crates/openfang-kernel".into(),
                is_public: true,
                children: vec![],
            })
            .unwrap();
        let crate_b = graph
            .index_module(&ModuleInfo {
                name: "openfang-types".into(),
                path: "crates/openfang-types".into(),
                is_public: true,
                children: vec![],
            })
            .unwrap();

        graph
            .add_dependency(&crate_a, &crate_b, Some("0.3.34"))
            .unwrap();

        let deps = graph.dependencies_of(&crate_a).unwrap();
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0].target.name, "openfang-types");

        let rdeps = graph.dependents_of(&crate_b).unwrap();
        assert_eq!(rdeps.len(), 1);
        assert_eq!(rdeps[0].source.name, "openfang-kernel");
    }
}
