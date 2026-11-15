use crate::knowledge::okf::KnowledgeRegistry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResolvedEntity {
    pub entity_id: String,
    pub entity_type: String,
    pub name: String,
    pub confidence: f64,
    pub match_type: String, // exact, alias, location_constrained, candidate
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResolutionResult {
    Resolved {
        entity: ResolvedEntity,
        provenance: String,
    },
    Ambiguous {
        query: String,
        candidates: Vec<ResolvedEntity>,
        reason: String,
    },
    Unresolved {
        query: String,
        reason: String,
    },
}

pub struct EntityResolver<'a> {
    registry: &'a KnowledgeRegistry,
}

impl<'a> EntityResolver<'a> {
    pub fn new(registry: &'a KnowledgeRegistry) -> Self {
        EntityResolver { registry }
    }

    pub fn resolve_entity(
        &self,
        query: &str,
        candidate_id: Option<&str>,
        location_id: Option<&str>,
    ) -> Option<ResolvedEntity> {
        match self.resolve_with_ambiguity(query, candidate_id, location_id) {
            ResolutionResult::Resolved { entity, .. } => Some(entity),
            ResolutionResult::Ambiguous { candidates, .. } => candidates.first().cloned(),
            ResolutionResult::Unresolved { .. } => None,
        }
    }

    pub fn resolve_with_ambiguity(
        &self,
        query: &str,
        candidate_id: Option<&str>,
        location_id: Option<&str>,
    ) -> ResolutionResult {
        // Direct ID lookup first
        if let Some(id) = candidate_id {
            if let Some(entity) = self.registry.lookup_candidate(id) {
                return ResolutionResult::Resolved {
                    entity: ResolvedEntity {
                        entity_id: entity.id.clone(),
                        entity_type: entity.entity_type.clone(),
                        name: entity.name.clone(),
                        confidence: 0.98,
                        match_type: "direct_id".to_string(),
                    },
                    provenance: "OKF_DIRECT_ID".to_string(),
                };
            }
        }

        let query_lower = query.to_lowercase().trim().to_string();
        if query_lower.is_empty() {
            return ResolutionResult::Unresolved {
                query: query.to_string(),
                reason: "Empty query string".to_string(),
            };
        }

        let mut matches = Vec::new();

        for entity in self.registry.entities.values() {
            if entity.name.to_lowercase() == query_lower || entity.id.to_lowercase() == query_lower
            {
                matches.push(ResolvedEntity {
                    entity_id: entity.id.clone(),
                    entity_type: entity.entity_type.clone(),
                    name: entity.name.clone(),
                    confidence: 0.95,
                    match_type: "exact".to_string(),
                });
                continue;
            }

            for alias in &entity.aliases {
                let alias_lower = alias.to_lowercase();
                if alias_lower == query_lower || contains_phrase(&query_lower, &alias_lower) {
                    let conf = if let (Some(loc), Some(e_loc)) = (location_id, &entity.location_id)
                    {
                        if loc == e_loc {
                            0.98
                        } else {
                            0.82
                        }
                    } else {
                        0.88
                    };

                    matches.push(ResolvedEntity {
                        entity_id: entity.id.clone(),
                        entity_type: entity.entity_type.clone(),
                        name: entity.name.clone(),
                        confidence: conf,
                        match_type: if location_id.is_some() {
                            "location_constrained".to_string()
                        } else {
                            "alias".to_string()
                        },
                    });
                    break;
                }
            }
        }

        if matches.len() == 1 {
            ResolutionResult::Resolved {
                entity: matches.remove(0),
                provenance: "OKF_REGISTRY_MATCH".to_string(),
            }
        } else if matches.len() > 1 {
            ResolutionResult::Ambiguous {
                query: query.to_string(),
                candidates: matches,
                reason: "Multiple matching entities found in OKF knowledge registry".to_string(),
            }
        } else {
            ResolutionResult::Unresolved {
                query: query.to_string(),
                reason: "No entity or alias matched query string".to_string(),
            }
        }
    }
}

/// True when every word of `phrase` appears consecutively in `text`
/// (whole words only, so alias "ac" does not match "back").
pub fn contains_phrase(text: &str, phrase: &str) -> bool {
    let toks = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect()
    };
    let t = toks(text);
    let p = toks(phrase);
    !p.is_empty() && t.windows(p.len()).any(|w| w == p.as_slice())
}
