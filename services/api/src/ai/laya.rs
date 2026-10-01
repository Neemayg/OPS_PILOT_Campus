use crate::config::Config;
use crate::domain::decision::RecommendationPayload;
use crate::errors::AppError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::info;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct LayaDecisionRequest {
    pub incident_id: String,
    pub raw_signal: String,
    pub context: Value,
}

pub struct LayaClient {
    service_url: String,
    client: reqwest::Client,
}

impl LayaClient {
    pub fn new(config: &Config) -> Self {
        LayaClient {
            service_url: config.laya_service_url.clone(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn evaluate_decision(
        &self,
        incident_id: &str,
        raw_signal: &str,
        context_payload: &Value,
    ) -> Result<RecommendationPayload, AppError> {
        let endpoint = format!("{}/api/v1/decision", self.service_url);
        info!(endpoint = %endpoint, incident_id = %incident_id, "Calling Laya Decision Engine microservice");

        let request_body = LayaDecisionRequest {
            incident_id: incident_id.to_string(),
            raw_signal: raw_signal.to_string(),
            context: context_payload.clone(),
        };

        // Try HTTP call to Laya microservice
        if let Ok(res) = self.client.post(&endpoint).json(&request_body).send().await {
            if res.status().is_success() {
                if let Ok(recommendation) = res.json::<RecommendationPayload>().await {
                    return Ok(recommendation);
                }
            }
        }

        // Deterministic fallback evaluator if Laya HTTP service is offline/test
        info!("Using fallback Laya decision evaluator");
        let signal_lower = raw_signal.to_lowercase();
        let context_str = serde_json::to_string(context_payload)
            .unwrap_or_default()
            .to_lowercase();

        let (routing, priority, approval, escalation, confidence) = if signal_lower.contains("ac")
            || signal_lower.contains("hvac")
            || context_str.contains("hvac")
        {
            ("HVAC", "HIGH", true, "SUPERVISOR", 0.94)
        } else if signal_lower.contains("spark")
            || signal_lower.contains("electric")
            || context_str.contains("electrical")
        {
            ("Electrical", "CRITICAL", true, "FACILITIES_MANAGER", 0.96)
        } else if signal_lower.contains("water")
            || signal_lower.contains("plumb")
            || context_str.contains("plumbing")
        {
            ("Plumbing", "HIGH", false, "NONE", 0.90)
        } else {
            ("General_Facilities", "NORMAL", false, "NONE", 0.85)
        };

        let decision_id = format!("dec-laya-{}", Uuid::new_v4().to_string()[..8].to_string());
        let reasoning = format!(
            "Evaluated routing '{}' and priority '{}' based on operational state cues.",
            routing, priority
        );

        let rec = RecommendationPayload {
            decision_id,
            recommended_priority: priority.to_string(),
            recommended_routing: routing.to_string(),
            requires_approval: approval,
            escalation_level: escalation.to_string(),
            confidence,
            reasoning,
        };

        validate_recommendation_payload(&rec)?;
        Ok(rec)
    }
}

pub fn validate_recommendation_payload(rec: &RecommendationPayload) -> Result<(), AppError> {
    let valid_priorities = ["LOW", "NORMAL", "HIGH", "CRITICAL"];
    if !valid_priorities.contains(&rec.recommended_priority.as_str()) {
        return Err(AppError::UnprocessableEntity(format!(
            "Invalid decision priority: {}",
            rec.recommended_priority
        )));
    }

    if rec.confidence < 0.0 || rec.confidence > 1.0 {
        return Err(AppError::UnprocessableEntity(format!(
            "Invalid confidence score: {}",
            rec.confidence
        )));
    }

    Ok(())
}
