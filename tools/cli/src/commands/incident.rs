use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn list(client: &ApiClient, json_mode: bool) -> Result<(), String> {
    let incidents = client.list_incidents().await?;
    if json_mode {
        Formatter::print_json(&incidents);
    } else {
        Formatter::print_incident_list(&incidents);
    }
    Ok(())
}

pub async fn inspect(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let incident = client.get_incident(id).await?;
    if json_mode {
        Formatter::print_json(&incident);
    } else {
        Formatter::print_incident(&incident);
    }
    Ok(())
}

pub async fn understand(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let und = client.understand_incident(id).await?;
    if json_mode {
        Formatter::print_json(&und);
    } else {
        Formatter::print_understanding(&und);
    }
    Ok(())
}

pub async fn create(
    client: &ApiClient,
    raw_signal: &str,
    reporter_id: Option<&str>,
    location_id: Option<&str>,
    asset_id: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    let inc = client
        .create_incident(raw_signal, reporter_id, location_id, asset_id)
        .await?;
    if json_mode {
        Formatter::print_json(&inc);
    } else {
        println!("✓ Incident created successfully!");
        Formatter::print_incident(&inc);
    }
    Ok(())
}
