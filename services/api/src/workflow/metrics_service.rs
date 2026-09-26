use crate::db::DbPool;
use crate::domain::incident::Incident;
use crate::domain::metrics::{MetricValue, OperationsMetricsResponse};
use crate::domain::outcome::OutcomeRow;
use crate::errors::AppError;
use chrono::{DateTime, Utc};
use serde_json::json;

pub struct MetricsService;

impl MetricsService {
    pub async fn get_operations_metrics(
        pool: &DbPool,
        from_date: Option<&str>,
        to_date: Option<&str>,
        location_id: Option<&str>,
        asset_id: Option<&str>,
    ) -> Result<OperationsMetricsResponse, AppError> {
        // Build base incidents query
        let mut inc_query = String::from(
            "SELECT id, raw_signal, reporter_id, location_id, asset_id, status, created_at, updated_at FROM incidents WHERE 1=1",
        );
        if let Some(loc) = location_id {
            inc_query.push_str(&format!(" AND location_id = '{}'", loc.replace('\'', "")));
        }
        if let Some(ass) = asset_id {
            inc_query.push_str(&format!(" AND asset_id = '{}'", ass.replace('\'', "")));
        }
        if let Some(from) = from_date {
            inc_query.push_str(&format!(" AND created_at >= '{}'", from.replace('\'', "")));
        }
        if let Some(to) = to_date {
            inc_query.push_str(&format!(" AND created_at <= '{}'", to.replace('\'', "")));
        }
        inc_query.push_str(" ORDER BY created_at DESC");

        let incidents = sqlx::query_as::<_, Incident>(&inc_query)
            .fetch_all(pool)
            .await?;

        // 1. MTTA Calculation
        let mut mtta_durations: Vec<f64> = Vec::new();
        for inc in &incidents {
            let ack_event_ts: Option<String> = sqlx::query_scalar(
                "SELECT timestamp FROM audit_events WHERE (resource_id = ? OR details LIKE ?) AND event_type IN ('INCIDENT_UNDERSTOOD', 'TASK_ASSIGNED', 'TASK_CREATED') ORDER BY timestamp ASC LIMIT 1"
            )
            .bind(&inc.id)
            .bind(format!("%{}%", inc.id))
            .fetch_optional(pool)
            .await?;

            if let (Some(ack_ts), Ok(c_dt)) =
                (ack_event_ts, DateTime::parse_from_rfc3339(&inc.created_at))
            {
                if let Ok(a_dt) = DateTime::parse_from_rfc3339(&ack_ts) {
                    let diff =
                        (a_dt.with_timezone(&Utc) - c_dt.with_timezone(&Utc)).num_seconds() as f64;
                    if diff >= 0.0 {
                        mtta_durations.push(diff);
                    }
                }
            }
        }

        let mtta = if mtta_durations.is_empty() {
            MetricValue {
                metric: "mtta".to_string(),
                name: "Mean Time to Acknowledge".to_string(),
                value: None,
                unit: "seconds".to_string(),
                availability: "insufficient_data".to_string(),
                missing_inputs: vec!["acknowledged_incidents".to_string()],
                sample_size: 0,
            }
        } else {
            let avg = mtta_durations.iter().sum::<f64>() / mtta_durations.len() as f64;
            MetricValue {
                metric: "mtta".to_string(),
                name: "Mean Time to Acknowledge".to_string(),
                value: Some(avg),
                unit: "seconds".to_string(),
                availability: "available".to_string(),
                missing_inputs: vec![],
                sample_size: mtta_durations.len(),
            }
        };

        // 2. Fetch outcomes in scope
        let mut out_query = String::from("SELECT * FROM outcomes WHERE 1=1");
        if let Some(loc) = location_id {
            out_query.push_str(&format!(" AND location_id = '{}'", loc.replace('\'', "")));
        }
        if let Some(ass) = asset_id {
            out_query.push_str(&format!(" AND asset_id = '{}'", ass.replace('\'', "")));
        }
        if let Some(from) = from_date {
            out_query.push_str(&format!(" AND created_at >= '{}'", from.replace('\'', "")));
        }
        if let Some(to) = to_date {
            out_query.push_str(&format!(" AND created_at <= '{}'", to.replace('\'', "")));
        }

        let outcomes = sqlx::query_as::<_, OutcomeRow>(&out_query)
            .fetch_all(pool)
            .await?;

        // 3. MTTR Calculation
        let mttr_durations: Vec<f64> = outcomes
            .iter()
            .filter_map(|o| o.resolution_duration_seconds.map(|d| d as f64))
            .collect();

        let mttr = if mttr_durations.is_empty() {
            MetricValue {
                metric: "mttr".to_string(),
                name: "Mean Time to Resolve".to_string(),
                value: None,
                unit: "seconds".to_string(),
                availability: "insufficient_data".to_string(),
                missing_inputs: vec!["resolved_outcomes".to_string()],
                sample_size: 0,
            }
        } else {
            let avg = mttr_durations.iter().sum::<f64>() / mttr_durations.len() as f64;
            MetricValue {
                metric: "mttr".to_string(),
                name: "Mean Time to Resolve".to_string(),
                value: Some(avg),
                unit: "seconds".to_string(),
                availability: "available".to_string(),
                missing_inputs: vec![],
                sample_size: mttr_durations.len(),
            }
        };

        // 4. SLA Compliance Calculation
        let sla_compliance = MetricValue {
            metric: "sla_compliance".to_string(),
            name: "SLA Compliance Rate".to_string(),
            value: None,
            unit: "percent".to_string(),
            availability: "insufficient_data".to_string(),
            missing_inputs: vec!["sla_target".to_string()],
            sample_size: outcomes.len(),
        };

        // 5. Backlog Calculation
        let active_backlog_count = incidents
            .iter()
            .filter(|i| i.status != "resolved" && i.status != "closed")
            .count();

        let backlog = MetricValue {
            metric: "backlog".to_string(),
            name: "Active Operational Backlog".to_string(),
            value: Some(active_backlog_count as f64),
            unit: "incidents".to_string(),
            availability: "available".to_string(),
            missing_inputs: vec![],
            sample_size: incidents.len(),
        };

        // 6. Repeat Incident Rate Calculation
        let mut repeat_count = 0;
        for inc in &incidents {
            let prior_count: i64 = if let Some(ref ass) = inc.asset_id {
                sqlx::query_scalar("SELECT COUNT(*) FROM incidents WHERE asset_id = ? AND id != ? AND created_at < ?")
                    .bind(ass)
                    .bind(&inc.id)
                    .bind(&inc.created_at)
                    .fetch_one(pool)
                    .await
                    .unwrap_or(0)
            } else if let Some(ref loc) = inc.location_id {
                sqlx::query_scalar("SELECT COUNT(*) FROM incidents WHERE location_id = ? AND id != ? AND created_at < ?")
                    .bind(loc)
                    .bind(&inc.id)
                    .bind(&inc.created_at)
                    .fetch_one(pool)
                    .await
                    .unwrap_or(0)
            } else {
                0
            };

            if prior_count > 0 {
                repeat_count += 1;
            }
        }

        let repeat_incident_rate = if incidents.is_empty() {
            MetricValue {
                metric: "repeat_incident_rate".to_string(),
                name: "Repeat Incident Rate".to_string(),
                value: None,
                unit: "ratio".to_string(),
                availability: "insufficient_data".to_string(),
                missing_inputs: vec!["incidents".to_string()],
                sample_size: 0,
            }
        } else {
            let rate = repeat_count as f64 / incidents.len() as f64;
            MetricValue {
                metric: "repeat_incident_rate".to_string(),
                name: "Repeat Incident Rate".to_string(),
                value: Some(rate),
                unit: "ratio".to_string(),
                availability: "available".to_string(),
                missing_inputs: vec![],
                sample_size: incidents.len(),
            }
        };

        // 7. First-Time-Right (FTR) Resolution Rate
        let ftr_count = outcomes.iter().filter(|o| o.rework_count == 0).count();
        let first_time_right_rate = if outcomes.is_empty() {
            MetricValue {
                metric: "first_time_right_rate".to_string(),
                name: "First-Time-Right Rate".to_string(),
                value: None,
                unit: "ratio".to_string(),
                availability: "insufficient_data".to_string(),
                missing_inputs: vec!["outcomes".to_string()],
                sample_size: 0,
            }
        } else {
            let rate = ftr_count as f64 / outcomes.len() as f64;
            MetricValue {
                metric: "first_time_right_rate".to_string(),
                name: "First-Time-Right Rate".to_string(),
                value: Some(rate),
                unit: "ratio".to_string(),
                availability: "available".to_string(),
                missing_inputs: vec![],
                sample_size: outcomes.len(),
            }
        };

        // 8. Verified Closure Rate
        let closed_incidents_count = incidents
            .iter()
            .filter(|i| i.status == "resolved" || i.status == "closed")
            .count();
        let verified_closure_rate = if closed_incidents_count == 0 {
            MetricValue {
                metric: "verified_closure_rate".to_string(),
                name: "Verified Closure Rate".to_string(),
                value: None,
                unit: "ratio".to_string(),
                availability: "insufficient_data".to_string(),
                missing_inputs: vec!["closed_incidents".to_string()],
                sample_size: 0,
            }
        } else {
            let rate = outcomes.len() as f64 / closed_incidents_count as f64;
            MetricValue {
                metric: "verified_closure_rate".to_string(),
                name: "Verified Closure Rate".to_string(),
                value: Some(rate.min(1.0)),
                unit: "ratio".to_string(),
                availability: "available".to_string(),
                missing_inputs: vec![],
                sample_size: closed_incidents_count,
            }
        };

        let scope = json!({
            "from_date": from_date,
            "to_date": to_date,
            "location_id": location_id,
            "asset_id": asset_id,
        });

        Ok(OperationsMetricsResponse {
            period: "all_time".to_string(),
            scope,
            mtta,
            mttr,
            sla_compliance,
            backlog,
            repeat_incident_rate,
            first_time_right_rate,
            verified_closure_rate,
        })
    }
}
