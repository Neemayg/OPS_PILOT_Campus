use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn show(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let pol = client.get_policy_evaluation(id).await?;
    if json_mode {
        Formatter::print_json(&pol);
    } else {
        Formatter::print_policy(&pol);
    }
    Ok(())
}
