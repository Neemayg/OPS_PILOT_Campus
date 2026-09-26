use crate::knowledge::okf::KnowledgeRegistry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResolvedEntity {
    pub entity_id: String,
    pub entity_type: String,
    pub name: String,
    pub confidence: f64,
    pub match_type: String, // exact, alias, location_constrained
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
        // Direct ID lookup first
        if let Some(id) = candidate_id {
            if let Some(entity) = self.registry.entities.get(id) {
                return Some(ResolvedEntity {
                    entity_id: entity.id.clone(),
                    entity_type: entity.entity_type.clone(),
                    name: entity.name.clone(),
                    confidence: 0.95,
                    match_type: "direct_id".to_string(),
                });
            }
        }

        let query_lower = query.to_lowercase();

        // Check exact match or alias match
        for entity in self.registry.entities.values() {
            if entity.name.to_lowercase() == query_lower || entity.id.to_lowercase() == query_lower
            {
                return Some(ResolvedEntity {
                    entity_id: entity.id.clone(),
                    entity_type: entity.entity_type.clone(),
                    name: entity.name.clone(),
                    confidence: 0.95,
                    match_type: "exact".to_string(),
                });
            }

            for alias in &entity.aliases {
                if alias.to_lowercase() == query_lower
                    || query_lower.contains(&alias.to_lowercase())
                {
                    // Check location constraint if provided
                    let conf = if let (Some(loc), Some(e_loc)) = (location_id, &entity.location_id)
                    {
                        if loc == e_loc {
                            0.98
                        } else {
                            0.85
                        }
                    } else {
                        0.90
                    };

                    return Some(ResolvedEntity {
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
                }
            }
        }

        None
    }
}
