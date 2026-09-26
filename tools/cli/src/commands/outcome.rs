use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn show(client: &ApiClient, incident_id: &str, json_mode: bool) -> Result<(), String> {
    let outcome = client.get_outcome_by_incident(incident_id).await?;
    if json_mode {
        Formatter::print_json(&outcome);
    } else {
        Formatter::print_outcome(&outcome);
    }
    Ok(())
}
