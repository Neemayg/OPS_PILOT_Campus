use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tracing::{info, warn};

/// A knowledge entity normalised from an OKF document.
///
/// OKF files on disk look like
/// `{"id": "okf:location:room-204", "type": "location", "title": "Room 204",
///   "metadata": {"aliases": [...]}, "relationships": [{"rel": "LOCATED_IN", "target_id": ...}]}`.
/// The legacy flat shape (`name`, `entity_type`, `aliases`, `location_id`) is
/// also accepted.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OkfEntity {
    pub id: String,
    pub name: String,
    pub entity_type: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub location_id: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub relationships: Vec<(String, String)>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

impl OkfEntity {
    pub fn from_doc(v: &Value) -> Option<Self> {
        let id = v["id"].as_str()?.to_string();
        let name = v["title"].as_str().or_else(|| v["name"].as_str())?.to_string();
        let entity_type = v["type"]
            .as_str()
            .or_else(|| v["entity_type"].as_str())
            .unwrap_or("unknown")
            .to_string();
        let mut aliases: Vec<String> = vec![];
        for src in [&v["metadata"]["aliases"], &v["aliases"]] {
            if let Some(a) = src.as_array() {
                aliases.extend(a.iter().filter_map(|x| x.as_str().map(|s| s.to_lowercase())));
            }
        }
        let relationships: Vec<(String, String)> = v["relationships"]
            .as_array()
            .map(|rels| {
                rels.iter()
                    .filter_map(|r| Some((r["rel"].as_str()?.to_string(), r["target_id"].as_str()?.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        let location_id = v["location_id"].as_str().map(str::to_string).or_else(|| {
            relationships.iter().find(|(rel, _)| rel == "LOCATED_IN").map(|(_, t)| t.clone())
        });
        let mut extra = HashMap::new();
        if let Some(m) = v.get("metadata") {
            extra.insert("metadata".to_string(), m.clone());
        }
        Some(OkfEntity {
            id,
            name,
            entity_type,
            aliases,
            location_id,
            description: v["description"].as_str().unwrap_or("").to_string(),
            relationships,
            extra,
        })
    }

    pub fn metadata(&self) -> &Value {
        self.extra.get("metadata").unwrap_or(&Value::Null)
    }

    /// Short id without the `okf:<type>:` prefix, e.g. `room-204`.
    pub fn slug(&self) -> &str {
        self.id.rsplit(':').next().unwrap_or(&self.id)
    }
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
        Self::walk(dir.as_ref(), &mut entities, &mut raw_docs);
        info!(count = %entities.len(), "Loaded OKF knowledge entities");
        KnowledgeRegistry { entities, raw_docs }
    }

    fn walk(dir: &Path, entities: &mut HashMap<String, OkfEntity>, raw_docs: &mut Vec<Value>) {
        let Ok(entries) = fs::read_dir(dir) else {
            warn!(dir = %dir.display(), "Knowledge base directory not accessible");
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if path.is_dir() {
                // Skip legacy evidence-upload folders (OP-xxxxxx) and caches.
                if fname.starts_with("OP-") || fname.starts_with('.') || fname == "__pycache__" || fname == "examples" {
                    continue;
                }
                Self::walk(&path, entities, raw_docs);
            } else if path.extension().and_then(|s| s.to_str()) == Some("json") && fname != "schema.json" {
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(value) = serde_json::from_str::<Value>(&content) {
                        if let Some(entity) = OkfEntity::from_doc(&value) {
                            entities.insert(entity.id.clone(), entity);
                        }
                        raw_docs.push(value);
                    }
                }
            }
        }
    }

    pub fn of_type<'a>(&'a self, t: &'a str) -> impl Iterator<Item = &'a OkfEntity> + 'a {
        self.entities.values().filter(move |e| e.entity_type == t)
    }

    /// Find an entity by exact id, or by a short candidate id such as
    /// `loc-room-204` / `ast-ac-204` produced by the understanding stage.
    pub fn lookup_candidate(&self, candidate: &str) -> Option<&OkfEntity> {
        if let Some(e) = self.entities.get(candidate) {
            return Some(e);
        }
        let c = candidate.to_lowercase();
        let suffix = c
            .strip_prefix("loc-")
            .or_else(|| c.strip_prefix("ast-"))
            .or_else(|| c.strip_prefix("asset-"))
            .unwrap_or(&c);
        self.entities.values().find(|e| e.slug() == suffix || e.slug() == c)
    }
}
