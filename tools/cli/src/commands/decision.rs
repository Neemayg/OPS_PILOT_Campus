use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn show(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let dec = client.get_decision(id).await?;
    if json_mode {
        Formatter::print_json(&dec);
    } else {
        Formatter::print_decision(&dec);
    }
    Ok(())
}
