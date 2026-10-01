use crate::config::Config;
use crate::db::DbPool;
use axum::{
    extract::State,
    http::HeaderMap,
    response::sse::{Event, KeepAlive, Sse},
};
use futures_util::stream::{self, Stream};
use std::convert::Infallible;
use std::sync::Arc;
use tracing::info;

pub async fn stream_events(
    State((pool, _config)): State<(DbPool, Arc<Config>)>,
    headers: HeaderMap,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let actor_id = headers
        .get("x-actor-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("user-01")
        .to_string();

    info!(actor_id = %actor_id, "Established SSE realtime event stream connection");

    let initial_time = chrono::Utc::now().to_rfc3339();

    let stream = stream::unfold(
        (pool, actor_id, initial_time, true),
        |(pool, actor_id, mut last_check, is_first)| async move {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;

            if is_first {
                let init_payload = serde_json::json!({
                    "event": "CONNECTED",
                    "actor_id": actor_id,
                    "timestamp": chrono::Utc::now().to_rfc3339()
                });
                let evt = Event::default().event("system").data(init_payload.to_string());
                return Some((Ok(evt), (pool, actor_id, last_check, false)));
            }

            let rows: Result<Vec<(String, String, String, String, String, String)>, _> = sqlx::query_as(
                r#"
                SELECT id, event_type, aggregate_type, aggregate_id, actor_id, created_at
                FROM domain_events
                WHERE created_at > ?
                ORDER BY created_at ASC
                "#
            )
            .bind(&last_check)
            .fetch_all(&pool)
            .await;

            if let Ok(events) = rows {
                if let Some(last_evt) = events.last() {
                    last_check = last_evt.5.clone();
                }
                if !events.is_empty() {
                    let payload = serde_json::json!({
                        "events": events.into_iter().map(|e| serde_json::json!({
                            "event_id": e.0,
                            "event_type": e.1,
                            "aggregate_type": e.2,
                            "aggregate_id": e.3,
                            "actor_id": e.4,
                            "created_at": e.5
                        })).collect::<Vec<_>>()
                    });
                    let evt = Event::default().event("domain_event").data(payload.to_string());
                    return Some((Ok(evt), (pool, actor_id, last_check, false)));
                }
            }

            let ping = serde_json::json!({
                "type": "ping",
                "timestamp": chrono::Utc::now().to_rfc3339()
            });
            let evt = Event::default().event("heartbeat").data(ping.to_string());
            Some((Ok(evt), (pool, actor_id, last_check, false)))
        },
    );

    Sse::new(stream).keep_alive(KeepAlive::default())
}
