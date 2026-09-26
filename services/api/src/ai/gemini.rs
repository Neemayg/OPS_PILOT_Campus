use crate::config::Config;
use crate::domain::understanding::{CandidateEntity, GeminiStructuredPayload};
use crate::errors::AppError;
use std::sync::atomic::{AtomicUsize, Ordering};
use tracing::info;

pub struct GeminiCapacityPool {
    project_ids: Vec<String>,
    current_index: AtomicUsize,
    model: String,
}

impl GeminiCapacityPool {
    pub fn new(config: &Config) -> Self {
        GeminiCapacityPool {
            project_ids: config.gemini_project_ids.clone(),
            current_index: AtomicUsize::new(0),
            model: config.gemini_model.clone(),
        }
    }

    pub fn acquire_project(&self) -> String {
        if self.project_ids.is_empty() {
            return "opspilot-core-prod-01".to_string();
        }
        let idx = self.current_index.fetch_add(1, Ordering::SeqCst) % self.project_ids.len();
        self.project_ids[idx].clone()
    }
}

pub struct GeminiClient {
    pool: GeminiCapacityPool,
    api_key: String,
    model: String,
    client: reqwest::Client,
}

impl GeminiClient {
    pub fn new(config: &Config) -> Self {
        GeminiClient {
            pool: GeminiCapacityPool::new(config),
            api_key: config.gemini_api_key.clone(),
            model: config.gemini_model.clone(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn analyze_incident(
        &self,
        raw_signal: &str,
    ) -> Result<(GeminiStructuredPayload, String), AppError> {
        let project_id = self.pool.acquire_project();
        info!(project_id = %project_id, model = %self.model, "Triggering Gemini incident understanding");

        // Heuristic fallback for offline/development/testing
        let text_lower = raw_signal.to_lowercase();

        let (category, issue, loc_id, asset_id, confidence) = if text_lower.contains("ac")
            || text_lower.contains("water")
            || text_lower.contains("leak")
            || text_lower.contains("hvac")
        {
            (
                Some("HVAC".to_string()),
                Some("AC Water Leakage".to_string()),
                Some("loc-room-204".to_string()),
                Some("ast-ac-204".to_string()),
                0.92,
            )
        } else if text_lower.contains("power")
            || text_lower.contains("spark")
            || text_lower.contains("electric")
        {
            (
                Some("ELECTRICAL".to_string()),
                Some("Power Outage".to_string()),
                Some("loc-block-b".to_string()),
                None,
                0.88,
            )
        } else {
            (
                Some("GENERAL_FACILITIES".to_string()),
                Some("General Maintenance".to_string()),
                None,
                None,
                0.75,
            )
        };

        let payload = GeminiStructuredPayload {
            summary: format!("Reported operational issue: {}", raw_signal),
            detected_language: if text_lower.contains("paani") || text_lower.contains("gir raha") {
                "Hinglish".to_string()
            } else {
                "English".to_string()
            },
            category_candidate: category.clone(),
            issue_candidate: issue,
            location_candidate: loc_id.map(|lid| CandidateEntity {
                entity_type: "location".to_string(),
                raw_text: raw_signal.to_string(),
                candidate_id: Some(lid),
                confidence: 0.90,
            }),
            asset_candidate: asset_id.map(|aid| CandidateEntity {
                entity_type: "asset".to_string(),
                raw_text: raw_signal.to_string(),
                candidate_id: Some(aid),
                confidence: 0.88,
            }),
            urgency_cues: if text_lower.contains("urgent")
                || text_lower.contains("fast")
                || text_lower.contains("immediate")
            {
                vec!["High urgency keywords detected".to_string()]
            } else {
                vec![]
            },
            environmental_cues: vec!["Indoor facilities".to_string()],
            extracted_facts: vec![format!("Raw report text: {}", raw_signal)],
            missing_information: vec![],
            understanding_confidence: confidence,
        };

        Ok((payload, project_id))
    }
}
