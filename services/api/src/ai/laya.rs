use crate::config::Config;
use crate::domain::decision::RecommendationPayload;
use crate::errors::AppError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use super::{has_any_word, word_tokens};
use tracing::{info, warn};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct LayaDecisionRequest {
    pub incident_id: String,
    pub raw_signal: String,
    pub context: Value,
    /// Compact operational state Laya decides on: raw signal, Gemini
    /// understanding (category/issue/urgency) and the resolved context.
    pub structured_input: Value,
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
        self.evaluate_decision_with_understanding(incident_id, raw_signal, context_payload, None)
            .await
    }

    pub async fn evaluate_decision_with_understanding(
        &self,
        incident_id: &str,
        raw_signal: &str,
        context_payload: &Value,
        understanding: Option<&Value>,
    ) -> Result<RecommendationPayload, AppError> {
        let endpoint = format!("{}/api/v1/decision", self.service_url);
        info!(endpoint = %endpoint, incident_id = %incident_id, "Calling Laya Decision Engine microservice");

        let und = understanding.cloned().unwrap_or(Value::Null);
        let structured_input = serde_json::json!({
            "raw_signal": raw_signal,
            "category_candidate": und.get("category_candidate").cloned().unwrap_or(Value::Null),
            "issue_candidate": und.get("issue_candidate").cloned().unwrap_or(Value::Null),
            "urgency_cues": und.get("urgency_cues").cloned().unwrap_or_else(|| serde_json::json!([])),
            "understanding_confidence": und.get("understanding_confidence").cloned().unwrap_or(Value::Null),
            "context": context_payload,
        });

        let request_body = LayaDecisionRequest {
            incident_id: incident_id.to_string(),
            raw_signal: raw_signal.to_string(),
            context: context_payload.clone(),
            structured_input: structured_input.clone(),
        };

        // Try HTTP call to Laya microservice; its output is untrusted and must
        // pass the same contract validation as the fallback.
        match self
            .client
            .post(&endpoint)
            .timeout(std::time::Duration::from_secs(5))
            .json(&request_body)
            .send()
            .await
        {
            Ok(res) if res.status().is_success() => match res.json::<RecommendationPayload>().await {
                Ok(mut rec) => {
                    rec.recommended_priority = rec.recommended_priority.to_uppercase();
                    match validate_recommendation_payload(&rec) {
                        Ok(()) => return Ok(rec),
                        Err(e) => warn!(error = %e, "Laya returned an invalid recommendation; using fallback"),
                    }
                }
                Err(e) => warn!(error = %e, "Laya response did not match contract; using fallback"),
            },
            Ok(res) => warn!(status = %res.status(), "Laya service returned an error; using fallback"),
            Err(e) => info!(error = %e, "Laya service unreachable; using fallback"),
        }

        let rec = fallback_decision(raw_signal, &structured_input);
        validate_recommendation_payload(&rec)?;
        Ok(rec)
    }
}

/// Deterministic fallback evaluator used when the Laya service is offline.
/// Prefers the Gemini category, then whole-word keyword cues in the signal.
fn fallback_decision(raw_signal: &str, structured_input: &Value) -> RecommendationPayload {
    let tokens = word_tokens(raw_signal);
    let w = |stems: &[&str]| has_any_word(&tokens, stems);
    let category = structured_input["category_candidate"]
        .as_str()
        .unwrap_or("")
        .to_uppercase();
    let urgent = w(&["urgent", "emergency", "immediate", "jaldi", "asap"])
        || structured_input["urgency_cues"].as_array().map_or(false, |a| !a.is_empty());
    let safety = w(&["spark", "fire", "smoke", "shock", "burning"]);

    let routing = if category == "ELECTRICAL" || (category.is_empty() && w(&["spark", "electric", "power", "wiring", "bijli"])) {
        "Electrical"
    } else if category == "HVAC" || (category.is_empty() && w(&["ac", "hvac", "cooling"])) {
        "HVAC"
    } else if category == "PLUMBING" || (category.is_empty() && w(&["pipe", "plumb", "tap", "drain", "toilet"])) {
        "Plumbing"
    } else if category == "AV_IT" || (category.is_empty() && w(&["projector", "display", "wifi"])) {
        "AV_IT"
    } else {
        "General_Facilities"
    };

    let leak = w(&["leak", "burst", "flood", "paani"]);
    let (priority, approval, escalation, confidence) = match routing {
        "Electrical" if safety => ("CRITICAL", true, "FACILITIES_MANAGER", 0.96),
        "Electrical" => ("HIGH", true, "SUPERVISOR", 0.9),
        "HVAC" | "Plumbing" if leak || urgent => ("HIGH", true, "SUPERVISOR", 0.92),
        _ if urgent => ("HIGH", false, "SUPERVISOR", 0.85),
        "General_Facilities" => ("NORMAL", false, "NONE", 0.7),
        _ => ("NORMAL", false, "NONE", 0.86),
    };

    RecommendationPayload {
        decision_id: format!("dec-laya-{}", &Uuid::new_v4().to_string()[..8]),
        recommended_priority: priority.to_string(),
        recommended_routing: routing.to_string(),
        requires_approval: approval,
        escalation_level: escalation.to_string(),
        confidence,
        reasoning: format!(
            "Fallback evaluator: routing '{}' (category '{}'), priority '{}' from urgency/safety cues.",
            routing,
            if category.is_empty() { "unknown" } else { &category },
            priority
        ),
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

    let valid_routings = ["HVAC", "Electrical", "Plumbing", "AV_IT", "General_Facilities"];
    if !valid_routings.contains(&rec.recommended_routing.as_str()) {
        return Err(AppError::UnprocessableEntity(format!(
            "Invalid decision routing: {}",
            rec.recommended_routing
        )));
    }

    if !(0.0..=1.0).contains(&rec.confidence) {
        return Err(AppError::UnprocessableEntity(format!(
            "Invalid confidence score: {}",
            rec.confidence
        )));
    }

    Ok(())
}
