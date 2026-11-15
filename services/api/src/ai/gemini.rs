use crate::config::Config;
use crate::domain::understanding::{CandidateEntity, GeminiStructuredPayload};
use crate::errors::AppError;
use std::sync::atomic::{AtomicUsize, Ordering};
use super::{has_any_word, word_tokens};
use tracing::{info, warn};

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

    /// True when a real Gemini API key is configured.
    pub fn is_live(&self) -> bool {
        let k = self.api_key.trim();
        !k.is_empty() && k != "mock_key" && !k.starts_with("place_your")
    }

    /// Run incident understanding. Calls the Gemini API when a key is
    /// configured; on any API/parse failure (or with no key) it falls back to
    /// the deterministic heuristic so the pipeline never stalls.
    /// Returns `(payload, project_id, provider)`, where provider is
    /// `google_gemini` for a live call or `heuristic_fallback` otherwise.
    pub async fn analyze_incident_with_provider(
        &self,
        raw_signal: &str,
    ) -> Result<(GeminiStructuredPayload, String, &'static str), AppError> {
        let project_id = self.pool.acquire_project();
        info!(project_id = %project_id, model = %self.model, live = self.is_live(), "Triggering Gemini incident understanding");

        if self.is_live() {
            match self.call_gemini(raw_signal).await {
                Ok(payload) => return Ok((payload, project_id, "google_gemini")),
                Err(e) => warn!(error = %e, "Gemini call failed; using heuristic fallback"),
            }
        }
        Ok((Self::heuristic_understanding(raw_signal), project_id, "heuristic_fallback"))
    }

    pub async fn analyze_incident(
        &self,
        raw_signal: &str,
    ) -> Result<(GeminiStructuredPayload, String), AppError> {
        let (payload, project_id, _) = self.analyze_incident_with_provider(raw_signal).await?;
        Ok((payload, project_id))
    }

    /// Send a prompt (optionally with one inline image/audio part) to Gemini
    /// and parse the JSON object it returns.
    /// Models to try, in order: GEMINI_MODEL then GEMINI_FALLBACK_MODELS.
    /// Free-tier quotas are per model, so spreading load across a chain keeps
    /// the pipeline responsive under rate limits.
    fn model_chain(&self) -> Vec<String> {
        let mut chain = vec![self.model.clone()];
        let fallbacks = std::env::var("GEMINI_FALLBACK_MODELS").unwrap_or_else(|_| {
            "gemini-2.5-flash-lite,gemini-flash-lite-latest,gemini-3.5-flash-lite".to_string()
        });
        for m in fallbacks.split(',').map(str::trim).filter(|m| !m.is_empty()) {
            if !chain.iter().any(|c| c == m) {
                chain.push(m.to_string());
            }
        }
        chain
    }

    /// Send a prompt (optionally with one inline image/audio part) to Gemini
    /// and parse the JSON object it returns. Retries across the model chain on
    /// rate limits (429), timeouts, empty/5xx responses, and remembers each
    /// model's retry-after so throttled models are skipped.
    pub async fn generate_json(
        &self,
        prompt: &str,
        inline: Option<(&str, &[u8])>,
    ) -> Result<serde_json::Value, String> {
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        if !self.is_live() {
            return Err("GEMINI_API_KEY not configured".to_string());
        }
        let mut parts = vec![serde_json::json!({ "text": prompt })];
        if let Some((mime, bytes)) = inline {
            parts.push(serde_json::json!({
                "inline_data": { "mime_type": mime, "data": STANDARD.encode(bytes) }
            }));
        }
        let body = serde_json::json!({
            "contents": [{"role": "user", "parts": parts}],
            "generationConfig": {"temperature": 0.1, "responseMimeType": "application/json"}
        });
        let per_try = std::time::Duration::from_secs(if inline.is_some() { 25 } else { 15 });

        let mut errors = vec![];
        for model in self.model_chain() {
            if let Some(wait) = cooldown_remaining(&model) {
                errors.push(format!("{}: cooling down {}s", model, wait.as_secs()));
                continue;
            }
            match self.try_model(&model, &body, per_try).await {
                Ok(v) => {
                    if model != self.model {
                        info!(model = %model, "Gemini fallback model answered");
                    }
                    return Ok(v);
                }
                Err((msg, retry_after)) => {
                    warn!(model = %model, error = %msg, "Gemini model attempt failed");
                    if let Some(d) = retry_after {
                        set_cooldown(&model, d);
                    }
                    errors.push(format!("{}: {}", model, msg));
                }
            }
        }
        Err(format!("all Gemini models failed [{}]", errors.join("; ")))
    }

    async fn try_model(
        &self,
        model: &str,
        body: &serde_json::Value,
        timeout: std::time::Duration,
    ) -> Result<serde_json::Value, (String, Option<std::time::Duration>)> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            model
        );
        let res = self
            .client
            .post(&url)
            .header("x-goog-api-key", &self.api_key)
            .timeout(timeout)
            .json(body)
            .send()
            .await
            .map_err(|e| {
                let msg = if e.is_timeout() { "timed out".to_string() } else { format!("request error: {}", e) };
                // A hung request is usually throttling: back off briefly.
                (msg, Some(std::time::Duration::from_secs(20)))
            })?;
        let status = res.status();
        let text_body = res.text().await.map_err(|e| (format!("read error: {}", e), None))?;
        if text_body.trim().is_empty() {
            return Err((format!("HTTP {} with empty body", status), Some(std::time::Duration::from_secs(15))));
        }
        let json: serde_json::Value = serde_json::from_str(&text_body)
            .map_err(|e| (format!("HTTP {} non-JSON body: {}", status, e), None))?;
        if !status.is_success() {
            let retry = if status.as_u16() == 429 {
                let secs = json["error"]["details"]
                    .as_array()
                    .and_then(|d| d.iter().find_map(|x| x["retryDelay"].as_str()))
                    .and_then(|s| s.trim_end_matches('s').parse::<f64>().ok())
                    .unwrap_or(30.0);
                Some(std::time::Duration::from_secs_f64(secs.max(1.0)))
            } else if status.is_server_error() {
                Some(std::time::Duration::from_secs(10))
            } else if status.as_u16() == 404 {
                Some(std::time::Duration::from_secs(600))
            } else {
                None
            };
            let msg: String = json["error"]["message"].as_str().unwrap_or("").chars().take(160).collect();
            return Err((format!("HTTP {}: {}", status, msg), retry));
        }
        let text = json["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or(("missing candidate text".to_string(), None))?;
        serde_json::from_str(text.trim().trim_start_matches("```json").trim_end_matches("```"))
            .map_err(|e| (format!("model returned non-JSON: {}", e), None))
    }

    async fn call_gemini(&self, raw_signal: &str) -> Result<GeminiStructuredPayload, String> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            self.model
        );
        let prompt = format!(
            "You are the incident understanding stage of a campus facilities operations system. \
Extract structured facts from the maintenance report below. The report may be in English, Hindi or Hinglish.\n\
Return ONLY a JSON object with these keys:\n\
summary (string, one sentence in English), detected_language (\"English\"|\"Hindi\"|\"Hinglish\"|other), \
category_candidate (one of HVAC, ELECTRICAL, PLUMBING, AV_IT, GENERAL_FACILITIES), issue_candidate (short string), \
location_text (string or null, the place as written), room_number (string or null), asset_text (string or null), \
urgency_cues (string array), environmental_cues (string array), extracted_facts (string array), \
missing_information (string array), understanding_confidence (number 0..1).\n\nReport: {}",
            raw_signal
        );
        let out = self.generate_json(&prompt, None).await?;

        let str_list = |k: &str| -> Vec<String> {
            out[k]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
                .unwrap_or_default()
        };
        let opt_str = |k: &str| out[k].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);

        let category = opt_str("category_candidate")
            .map(|c| c.to_uppercase())
            .filter(|c| VALID_CATEGORIES.contains(&c.as_str()))
            .unwrap_or_else(|| "GENERAL_FACILITIES".to_string());
        let confidence = out["understanding_confidence"].as_f64().unwrap_or(0.8).clamp(0.0, 1.0);

        // Map free-text location/asset onto the OKF candidate id scheme.
        let room = opt_str("room_number").map(|r| r.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase());
        let location_candidate = opt_str("location_text").map(|txt| CandidateEntity {
            entity_type: "location".to_string(),
            raw_text: txt,
            candidate_id: room.as_ref().map(|r| format!("loc-room-{}", r)),
            confidence: confidence.min(0.95),
        });
        let asset_candidate = opt_str("asset_text").map(|txt| CandidateEntity {
            entity_type: "asset".to_string(),
            raw_text: txt,
            candidate_id: match (&room, category.as_str()) {
                (Some(r), "HVAC") => Some(format!("ast-ac-{}", r)),
                _ => None,
            },
            confidence: confidence.min(0.9),
        });

        Ok(GeminiStructuredPayload {
            summary: opt_str("summary").unwrap_or_else(|| raw_signal.to_string()),
            detected_language: opt_str("detected_language").unwrap_or_else(|| "English".to_string()),
            category_candidate: Some(category),
            issue_candidate: opt_str("issue_candidate"),
            location_candidate,
            asset_candidate,
            urgency_cues: str_list("urgency_cues"),
            environmental_cues: str_list("environmental_cues"),
            extracted_facts: str_list("extracted_facts"),
            missing_information: str_list("missing_information"),
            understanding_confidence: confidence,
        })
    }

    /// Deterministic offline understanding. Uses whole-word keyword matching
    /// (so "ac" does not match "back"/"place"), checks safety-relevant
    /// categories before HVAC, and lowers confidence when nothing matched.
    pub fn heuristic_understanding(raw_signal: &str) -> GeminiStructuredPayload {
        let tokens = word_tokens(raw_signal);
        let w = |stems: &[&str]| has_any_word(&tokens, stems);

        let (category, issue, loc_id, asset_id, confidence) = if w(&["spark", "electric", "power", "shock", "wiring", "fuse", "bijli", "switch", "socket"]) {
            ("ELECTRICAL", "Electrical Fault", Some("loc-block-b"), None, 0.85)
        } else if w(&["ac", "hvac", "aircon", "cooling", "thermostat", "compressor"]) {
            ("HVAC", if w(&["leak", "drip", "paani", "water"]) { "AC Water Leakage" } else { "AC Malfunction" }, Some("loc-room-204"), Some("ast-ac-204"), 0.9)
        } else if w(&["projector", "display", "wifi", "screen", "speaker", "computer"]) {
            ("AV_IT", "AV/IT Equipment Fault", None, None, 0.82)
        } else if w(&["water", "leak", "pipe", "plumb", "tap", "drain", "toilet", "flood", "paani"]) {
            ("PLUMBING", "Water Leakage", None, None, 0.84)
        } else {
            ("GENERAL_FACILITIES", "General Maintenance", None, None, 0.6)
        };

        let is_hinglish = w(&["paani", "gir", "raha", "rahi", "hai", "ka", "ki", "nahi", "bijli"]);

        GeminiStructuredPayload {
            summary: format!("Reported operational issue: {}", raw_signal),
            detected_language: if is_hinglish { "Hinglish" } else { "English" }.to_string(),
            category_candidate: Some(category.to_string()),
            issue_candidate: Some(issue.to_string()),
            location_candidate: loc_id.map(|lid| CandidateEntity {
                entity_type: "location".to_string(),
                raw_text: raw_signal.to_string(),
                candidate_id: Some(lid.to_string()),
                confidence: 0.90,
            }),
            asset_candidate: asset_id.map(|aid| CandidateEntity {
                entity_type: "asset".to_string(),
                raw_text: raw_signal.to_string(),
                candidate_id: Some(aid.to_string()),
                confidence: 0.88,
            }),
            urgency_cues: if w(&["urgent", "fast", "immediate", "emergency", "jaldi", "asap"]) {
                vec!["High urgency keywords detected".to_string()]
            } else {
                vec![]
            },
            environmental_cues: vec!["Indoor facilities".to_string()],
            extracted_facts: vec![format!("Raw report text: {}", raw_signal)],
            missing_information: if loc_id.is_none() {
                vec!["Exact location (building / room) not identified".to_string()]
            } else {
                vec![]
            },
            understanding_confidence: confidence,
        }
    }
}

const VALID_CATEGORIES: [&str; 5] = ["HVAC", "ELECTRICAL", "PLUMBING", "AV_IT", "GENERAL_FACILITIES"];

// Per-model cool-down after rate limiting (shared across requests).
static COOLDOWNS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, std::time::Instant>>> =
    std::sync::OnceLock::new();

fn cooldowns() -> &'static std::sync::Mutex<std::collections::HashMap<String, std::time::Instant>> {
    COOLDOWNS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn set_cooldown(model: &str, d: std::time::Duration) {
    if let Ok(mut m) = cooldowns().lock() {
        m.insert(model.to_string(), std::time::Instant::now() + d);
    }
}

fn cooldown_remaining(model: &str) -> Option<std::time::Duration> {
    let m = cooldowns().lock().ok()?;
    let until = *m.get(model)?;
    until.checked_duration_since(std::time::Instant::now()).filter(|d| !d.is_zero())
}
