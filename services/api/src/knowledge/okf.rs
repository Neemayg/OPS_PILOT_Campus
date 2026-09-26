use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tracing::{info, warn};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OkfEntity {
    pub id: String,
    pub name: String,
    pub entity_type: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub location_id: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone)]
pub struct KnowledgeRegistry {
    pub entities: HashMap<String, OkfEntity>,
    pub raw_docs: Vec<Value>,
}

impl KnowledgeRegistry {
    pub fn load_from_dir<P: AsRef<Path>>(dir: P) -> Self {
        let mut entities = HashMap::new();
        let mut raw_docs = Vec::new();

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let sub_registry = Self::load_from_dir(&path);
                    entities.extend(sub_registry.entities);
                    raw_docs.extend(sub_registry.raw_docs);
                } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
                    if let Ok(content) = fs::read_to_string(&path) {
                        if let Ok(value) = serde_json::from_str::<Value>(&content) {
                            raw_docs.push(value.clone());
                            if let Ok(entity) = serde_json::from_value::<OkfEntity>(value) {
                                entities.insert(entity.id.clone(), entity);
                            }
                        }
                    }
                }
            }
        } else {
            warn!("Knowledge base directory not accessible");
        }

        info!(count = %entities.len(), "Loaded OKF knowledge entities");
        KnowledgeRegistry { entities, raw_docs }
    }
}
