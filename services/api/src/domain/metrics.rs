use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricValue {
    pub metric: String,
    pub name: String,
    pub value: Option<f64>,
    pub unit: String,
    pub availability: String, // "available" or "insufficient_data"
    pub missing_inputs: Vec<String>,
    pub sample_size: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationsMetricsResponse {
    pub period: String,
    pub scope: serde_json::Value,
    pub mtta: MetricValue,
    pub mttr: MetricValue,
    pub sla_compliance: MetricValue,
    pub backlog: MetricValue,
    pub repeat_incident_rate: MetricValue,
    pub first_time_right_rate: MetricValue,
    pub verified_closure_rate: MetricValue,
}
