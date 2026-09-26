use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn list(client: &ApiClient, task_id: &str, json_mode: bool) -> Result<(), String> {
    let evidence_list = client.list_evidence(task_id).await?;
    if json_mode {
        Formatter::print_json(&evidence_list);
    } else {
        Formatter::print_evidence_list(&evidence_list);
    }
    Ok(())
}
