use crate::models::*;
use reqwest::Response;
use serde_json::json;
use std::env;

pub struct ApiClient {
    base_url: String,
    client: reqwest::Client,
}

impl ApiClient {
    pub fn new() -> Self {
        let base_url = env::var("OPSPILOT_API_URL")
            .or_else(|_| env::var("API_BASE_URL"))
            .unwrap_or_else(|_| "http://localhost:8000".to_string());

        Self::with_url(&base_url)
    }

    pub fn with_url(base_url: &str) -> Self {
        let base_url = base_url.trim_end_matches('/').to_string();

        Self {
            base_url,
            client: reqwest::Client::new(),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    async fn handle_error(resp: Response) -> Result<Response, String> {
        let status = resp.status();
        if status.is_success() {
            Ok(resp)
        } else {
            let body_text = resp.text().await.unwrap_or_default();
            let detail = if let Ok(val) = serde_json::from_str::<serde_json::Value>(&body_text) {
                val["detail"].as_str().unwrap_or(&body_text).to_string()
            } else {
                body_text
            };

            match status.as_u16() {
                404 => Err(format!("Not found (404): {}", detail)),
                403 => Err(format!("Permission denied / Unauthorized (403): {}", detail)),
                422 => Err(format!("Prerequisite missing or unprocessable input (422): {}", detail)),
                409 => Err(format!("Conflict / Invalid state transition (409): {}", detail)),
                503 => Err(format!("Backend dependency unavailable (503): {}", detail)),
                code => Err(format!("Backend error (HTTP {}): {}", code, detail)),
            }
        }
    }

    pub async fn get_health(&self) -> Result<HealthResponse, String> {
        let url = format!("{}/health", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Failed to connect to OpsPilot backend at {}: {}", url, e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<HealthResponse>()
            .await
            .map_err(|e| format!("Failed to parse health response: {}", e))
    }

    pub async fn list_incidents(&self) -> Result<Vec<IncidentResponse>, String> {
        let url = format!("{}/api/v1/incidents", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<Vec<IncidentResponse>>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_incident(&self, id: &str) -> Result<IncidentResponse, String> {
        let url = format!("{}/api/v1/incidents/{}", self.base_url, id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<IncidentResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn create_incident(
        &self,
        raw_signal: &str,
        reporter_id: Option<&str>,
        location_id: Option<&str>,
        asset_id: Option<&str>,
    ) -> Result<IncidentResponse, String> {
        let url = format!("{}/api/v1/incidents", self.base_url);
        let payload = json!({
            "raw_signal": raw_signal,
            "reporter_id": reporter_id,
            "location_id": location_id,
            "asset_id": asset_id,
        });

        let resp = self
            .client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<IncidentResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn understand_incident(&self, id: &str) -> Result<UnderstandingResponse, String> {
        let url = format!("{}/api/v1/incidents/{}/understand", self.base_url, id);
        let resp = self
            .client
            .post(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<UnderstandingResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_context(&self, id: &str) -> Result<ContextResponse, String> {
        let url = format!("{}/api/v1/incidents/{}/context", self.base_url, id);
        let resp = self
            .client
            .post(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<ContextResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_decision(&self, id: &str) -> Result<DecisionResponse, String> {
        let url = format!("{}/api/v1/incidents/{}/decision", self.base_url, id);
        let resp = self
            .client
            .post(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<DecisionResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_policy_evaluation(&self, id: &str) -> Result<PolicyEvaluationResponse, String> {
        let url = format!("{}/api/v1/incidents/{}/policy-evaluation", self.base_url, id);
        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", "supervisor-01")
            .header("x-actor-authority", "SUPERVISOR")
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<PolicyEvaluationResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn create_task(&self, incident_id: &str, title: Option<&str>, description: Option<&str>) -> Result<TaskResponse, String> {
        let url = format!("{}/api/v1/incidents/{}/task", self.base_url, incident_id);
        let payload = json!({
            "title": title,
            "description": description,
        });

        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", "supervisor-01")
            .header("x-actor-authority", "SUPERVISOR")
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<TaskResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn list_tasks(
        &self,
        incident_id: Option<&str>,
        status: Option<&str>,
        assigned_to: Option<&str>,
    ) -> Result<Vec<TaskResponse>, String> {
        let mut url = format!("{}/api/v1/tasks?", self.base_url);
        if let Some(inc) = incident_id {
            url.push_str(&format!("incident_id={}&", inc));
        }
        if let Some(st) = status {
            url.push_str(&format!("status={}&", st));
        }
        if let Some(ass) = assigned_to {
            url.push_str(&format!("assigned_to={}&", ass));
        }

        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<Vec<TaskResponse>>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_task(&self, id: &str) -> Result<TaskResponse, String> {
        let url = format!("{}/api/v1/tasks/{}", self.base_url, id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<TaskResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn approve_task(&self, id: &str, comments: Option<&str>) -> Result<TaskResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/approve", self.base_url, id);
        let payload = json!({ "comments": comments });

        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", "supervisor-01")
            .header("x-actor-authority", "SUPERVISOR")
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<TaskResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn assign_task(&self, id: &str, assignee_id: &str) -> Result<TaskResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/assign", self.base_url, id);
        let payload = json!({ "assignee_id": assignee_id });

        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", "supervisor-01")
            .header("x-actor-authority", "SUPERVISOR")
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<TaskResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn start_task(&self, id: &str, actor_id: Option<&str>) -> Result<TaskResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/start", self.base_url, id);
        let actor = actor_id.unwrap_or("tech-hvac-01");

        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", actor)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<TaskResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn complete_task(&self, id: &str, actor_id: Option<&str>) -> Result<TaskResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/complete", self.base_url, id);
        let actor = actor_id.unwrap_or("tech-hvac-01");

        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", actor)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<TaskResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn list_evidence(&self, task_id: &str) -> Result<Vec<EvidenceResponse>, String> {
        let url = format!("{}/api/v1/tasks/{}/evidence", self.base_url, task_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<Vec<EvidenceResponse>>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn upload_evidence(
        &self,
        task_id: &str,
        evidence_type: &str,
        filename: Option<&str>,
        mime_type: Option<&str>,
        content_base64: Option<&str>,
        metadata: Option<serde_json::Value>,
        actor_id: Option<&str>,
    ) -> Result<EvidenceResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/evidence", self.base_url, task_id);
        let actor = actor_id.unwrap_or("tech-hvac-01");

        let payload = json!({
            "evidence_type": evidence_type,
            "filename": filename,
            "mime_type": mime_type,
            "content_base64": content_base64,
            "metadata": metadata,
        });

        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", actor)
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<EvidenceResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn evaluate_verification(&self, task_id: &str) -> Result<VerificationResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/verification", self.base_url, task_id);
        let resp = self
            .client
            .post(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<VerificationResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn verify_task(&self, task_id: &str, comments: Option<&str>) -> Result<TaskResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/verify", self.base_url, task_id);
        let payload = json!({ "comments": comments });

        let resp = self
            .client
            .post(&url)
            .header("x-actor-id", "supervisor-01")
            .header("x-actor-authority", "SUPERVISOR")
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<TaskResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_outcome_by_incident(&self, incident_id: &str) -> Result<OutcomeResponse, String> {
        let url = format!("{}/api/v1/incidents/{}/outcome", self.base_url, incident_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<OutcomeResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_outcome_by_task(&self, task_id: &str) -> Result<OutcomeResponse, String> {
        let url = format!("{}/api/v1/tasks/{}/outcome", self.base_url, task_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<OutcomeResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_replay(&self, incident_id: &str) -> Result<IncidentReplayResponse, String> {
        let url = format!("{}/api/v1/incidents/{}/replay", self.base_url, incident_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<IncidentReplayResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_asset_history(&self, asset_id: &str) -> Result<AssetHistoryResponse, String> {
        let url = format!("{}/api/v1/memory/asset/{}", self.base_url, asset_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<AssetHistoryResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_location_history(&self, location_id: &str) -> Result<LocationHistoryResponse, String> {
        let url = format!("{}/api/v1/memory/location/{}", self.base_url, location_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<LocationHistoryResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_technician_history(&self, technician_id: &str) -> Result<serde_json::Value, String> {
        let url = format!("{}/api/v1/memory/technician/{}", self.base_url, technician_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<serde_json::Value>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_recurrence_info(&self, incident_id: &str) -> Result<RecurrenceInfo, String> {
        let url = format!("{}/api/v1/memory/recurrence/{}", self.base_url, incident_id);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<RecurrenceInfo>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn get_metrics(
        &self,
        from_date: Option<&str>,
        to_date: Option<&str>,
        location_id: Option<&str>,
        asset_id: Option<&str>,
    ) -> Result<OperationsMetricsResponse, String> {
        let mut url = format!("{}/api/v1/metrics/operations?", self.base_url);
        if let Some(f) = from_date {
            url.push_str(&format!("from_date={}&", f));
        }
        if let Some(t) = to_date {
            url.push_str(&format!("to_date={}&", t));
        }
        if let Some(l) = location_id {
            url.push_str(&format!("location_id={}&", l));
        }
        if let Some(a) = asset_id {
            url.push_str(&format!("asset_id={}&", a));
        }

        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<OperationsMetricsResponse>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }

    pub async fn reset_demo(&self) -> Result<serde_json::Value, String> {
        let url = format!("{}/api/v1/demo/reset", self.base_url);
        let resp = self
            .client
            .post(&url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        let valid_resp = Self::handle_error(resp).await?;
        valid_resp
            .json::<serde_json::Value>()
            .await
            .map_err(|e| format!("Parse error: {}", e))
    }
}
