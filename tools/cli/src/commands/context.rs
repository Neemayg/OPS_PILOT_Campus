use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn show(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let ctx = client.get_context(id).await?;
    if json_mode {
        Formatter::print_json(&ctx);
    } else {
        Formatter::print_context(&ctx);
    }
    Ok(())
}
