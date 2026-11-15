use crate::domain::understanding::GeminiStructuredPayload;
use crate::knowledge::okf::{KnowledgeRegistry, OkfEntity};
use crate::knowledge::resolver::contains_phrase;
use serde_json::{json, Value};
use tracing::info;

/// Assembles the operational context bundle for an incident from the OKF
/// knowledge base, the understanding output, what the reporter typed as the
/// location, and real resolution history from the database.
pub struct ContextBuilder<'a> {
    registry: &'a KnowledgeRegistry,
}

struct Hit<'a> {
    entity: &'a OkfEntity,
    confidence: f64,
    match_type: &'static str,
    specificity: usize,
}

impl<'a> ContextBuilder<'a> {
    pub fn new(registry: &'a KnowledgeRegistry) -> Self {
        ContextBuilder { registry }
    }

    /// Best matching entity of `etype` mentioned in any of `texts`.
    /// More specific names/aliases (longer, containing digits) win.
    fn best_match(&self, etype: &'a str, texts: &[&str], location: Option<&str>) -> Option<Hit<'a>> {
        let mut best: Option<Hit<'a>> = None;
        for e in self.registry.of_type(etype) {
            let mut names: Vec<&str> = vec![e.name.as_str()];
            names.extend(e.aliases.iter().map(String::as_str));
            for n in names {
                let specific = n.chars().any(|c| c.is_ascii_digit()) || n.split_whitespace().count() > 1;
                if !texts.iter().any(|t| contains_phrase(t, n)) {
                    continue;
                }
                // A generic asset alias ("ac", "projector") only counts if the
                // asset is in the resolved location.
                let in_location = location.is_some() && e.location_id.as_deref() == location;
                if etype == "asset" && !specific && !in_location {
                    continue;
                }
                let spec = n.len() + if specific { 100 } else { 0 } + if in_location { 50 } else { 0 };
                if best.as_ref().map_or(true, |b| spec > b.specificity) {
                    best = Some(Hit {
                        entity: e,
                        confidence: if specific { 0.95 } else { 0.85 },
                        match_type: if in_location { "location_constrained" } else if specific { "exact" } else { "alias" },
                        specificity: spec,
                    });
                }
            }
        }
        best
    }

    pub fn build_context_bundle(
        &self,
        incident_id: &str,
        raw_signal: &str,
        understanding: Option<&GeminiStructuredPayload>,
    ) -> Value {
        self.build_context_bundle_with(incident_id, raw_signal, understanding, None, vec![])
    }

    pub fn build_context_bundle_with(
        &self,
        incident_id: &str,
        raw_signal: &str,
        understanding: Option<&GeminiStructuredPayload>,
        reported_location: Option<&str>,
        history: Vec<Value>,
    ) -> Value {
        let loc_cand = understanding.and_then(|u| u.location_candidate.as_ref());
        let asset_cand = understanding.and_then(|u| u.asset_candidate.as_ref());
        let category = understanding
            .and_then(|u| u.category_candidate.clone())
            .unwrap_or_else(|| "GENERAL_FACILITIES".to_string());

        let mut texts: Vec<&str> = vec![];
        if let Some(c) = loc_cand {
            texts.push(&c.raw_text);
        }
        if let Some(r) = reported_location {
            texts.push(r);
        }
        if let Some(c) = asset_cand {
            texts.push(&c.raw_text);
        }
        texts.push(raw_signal);

        // 1. Location: candidate id -> knowledge base match -> reporter's text.
        let mut resolved_entities = vec![];
        let mut uncertainties: Vec<String> = vec![];
        let loc_hit = loc_cand
            .and_then(|c| c.candidate_id.as_deref())
            .and_then(|id| self.registry.lookup_candidate(id))
            .filter(|e| e.entity_type == "location")
            .map(|e| Hit { entity: e, confidence: 0.98, match_type: "direct_id", specificity: 0 })
            .or_else(|| self.best_match("location", &texts, None));
        let location_id = loc_hit.as_ref().map(|h| h.entity.id.clone());
        if let Some(h) = &loc_hit {
            resolved_entities.push(json!({"entity_id": h.entity.id, "entity_type": "location",
                "name": h.entity.name, "confidence": h.confidence, "match_type": h.match_type}));
        } else {
            let reported = reported_location
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .or_else(|| loc_cand.map(|c| c.raw_text.trim().to_string()).filter(|t| !t.is_empty() && t != raw_signal));
            if let Some(text) = reported {
                let slug: String = text.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
                resolved_entities.push(json!({"entity_id": format!("reported:{}", slug.trim_matches('-')),
                    "entity_type": "location", "name": text, "confidence": 0.6, "match_type": "reported"}));
                uncertainties.push(format!("Location '{}' is not in the campus knowledge base yet", text));
            } else {
                uncertainties.push("Location not stated in the report".to_string());
            }
        }

        // 2. Asset.
        let asset_hit = asset_cand
            .and_then(|c| c.candidate_id.as_deref())
            .and_then(|id| self.registry.lookup_candidate(id))
            .filter(|e| e.entity_type == "asset" && (location_id.is_none() || e.location_id == location_id))
            .map(|e| Hit { entity: e, confidence: 0.95, match_type: "direct_id", specificity: 0 })
            .or_else(|| self.best_match("asset", &texts, location_id.as_deref()));
        if let Some(h) = &asset_hit {
            resolved_entities.push(json!({"entity_id": h.entity.id, "entity_type": "asset",
                "name": h.entity.name, "confidence": h.confidence, "match_type": h.match_type}));
        } else if let Some(c) = asset_cand.filter(|c| c.raw_text != raw_signal) {
            uncertainties.push(format!("Asset '{}' is not registered in the knowledge base", c.raw_text));
        }

        // 3. Relationships of what we resolved (+ parent location chain).
        let mut relationships = vec![];
        let mut related_ids: Vec<String> = vec![];
        for h in loc_hit.iter().chain(asset_hit.iter()) {
            for (rel, target) in &h.entity.relationships {
                relationships.push(json!({"source_id": h.entity.id, "relationship_type": rel, "target_id": target}));
                related_ids.push(target.clone());
            }
        }

        // 4. Procedures and policies for this category.
        let cat_words: Vec<&str> = match category.as_str() {
            "HVAC" => vec!["hvac", "ac", "air conditioner", "cooling"],
            "ELECTRICAL" => vec!["electrical", "power", "wiring"],
            "PLUMBING" => vec!["plumbing", "water", "pipe", "leak"],
            "AV_IT" => vec!["projector", "av", "it", "display"],
            _ => vec!["general", "facilities"],
        };
        let matches_cat = |e: &OkfEntity| {
            let m = e.metadata();
            m["category"].as_str().map_or(false, |c| c.eq_ignore_ascii_case(&category))
                || cat_words.iter().any(|w| contains_phrase(&format!("{} {}", e.name, e.description), w))
        };
        let procedures: Vec<Value> = self
            .registry
            .of_type("procedure")
            .filter(|e| !e.id.contains(":history:") && matches_cat(e))
            .map(|e| json!({"sop_id": e.id, "title": e.name,
                "steps": e.metadata()["steps"], "estimated_duration_minutes": e.metadata()["estimated_duration_minutes"]}))
            .collect();
        if procedures.is_empty() {
            uncertainties.push(format!("No standard procedure on file for {}", category));
        }
        let policies: Vec<Value> = self
            .registry
            .of_type("policy")
            .map(|e| json!({"policy_id": e.id, "title": e.name, "rules": e.metadata()["rules"]}))
            .collect();

        // 5. People: maintainers of the asset, else teams matching the category.
        let people: Vec<Value> = self
            .registry
            .of_type("person")
            .filter(|p| related_ids.contains(&p.id) || matches_cat(p))
            .map(|p| json!({"person_id": p.id, "name": p.name, "role": p.metadata()["role"],
                "specialization": p.metadata()["specialization"]}))
            .collect();

        // 6. Asset details and facts.
        let assets: Vec<Value> = asset_hit
            .iter()
            .map(|h| json!({"asset_id": h.entity.id, "name": h.entity.name, "description": h.entity.description,
                "brand": h.entity.metadata()["brand"], "model": h.entity.metadata()["model"],
                "installation_date": h.entity.metadata()["installation_date"], "status": h.entity.metadata()["status"]}))
            .collect();
        let mut relevant_facts: Vec<String> = vec![];
        for h in loc_hit.iter().chain(asset_hit.iter()) {
            if !h.entity.description.is_empty() {
                relevant_facts.push(format!("{}: {}", h.entity.name, h.entity.description));
            }
        }
        if let Some(parent) = loc_hit
            .as_ref()
            .and_then(|h| h.entity.location_id.as_ref())
            .and_then(|pid| self.registry.entities.get(pid))
        {
            relevant_facts.push(format!("Located in {}", parent.name));
        }

        // 7. History: verified resolutions from the database + OKF history records.
        let mut history_out = history;
        for e in self.registry.entities.values().filter(|e| e.id.contains(":history:")) {
            let about_asset = asset_hit.as_ref().map_or(false, |a| e.relationships.iter().any(|(_, t)| t == &a.entity.id));
            if about_asset {
                history_out.push(json!({"incident_id": e.metadata()["historical_incident_id"], "summary": e.name,
                    "resolution": e.metadata()["resolution_summary"], "resolved_at": e.metadata()["resolved_at"], "source": "knowledge_base"}));
            }
        }
        if !history_out.is_empty() {
            relevant_facts.push(format!("{} previous resolution(s) recorded for this location/asset", history_out.len()));
        }

        let evidence: Vec<Value> = loc_hit
            .iter()
            .chain(asset_hit.iter())
            .map(|h| json!({"source": h.entity.id, "provenance": "OKF_KNOWLEDGE_BASE"}))
            .collect();

        info!(incident_id = %incident_id, entities = resolved_entities.len(), procedures = procedures.len(),
            history = history_out.len(), "Assembled operational context bundle");

        json!({
            "incident_id": incident_id,
            "context_version": "v2.0",
            "knowledge_version": format!("okf-{}-entities", self.registry.entities.len()),
            "category": category,
            "resolved_entities": resolved_entities,
            "relationships": relationships,
            "relevant_facts": relevant_facts,
            "procedures": procedures,
            "policies": policies,
            "people": people,
            "assets": assets,
            "history": history_out,
            "evidence": evidence,
            "uncertainties": uncertainties
        })
    }
}
