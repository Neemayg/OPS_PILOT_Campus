use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn show(client: &ApiClient, incident_id: &str, json_mode: bool) -> Result<(), String> {
    let replay = client.get_replay(incident_id).await?;
    if json_mode {
        Formatter::print_json(&replay);
    } else {
        Formatter::print_replay(&replay);
    }
    Ok(())
}
