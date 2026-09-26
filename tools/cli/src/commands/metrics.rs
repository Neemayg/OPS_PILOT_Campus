use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn show(
    client: &ApiClient,
    from_date: Option<&str>,
    to_date: Option<&str>,
    location_id: Option<&str>,
    asset_id: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    let metrics = client.get_metrics(from_date, to_date, location_id, asset_id).await?;
    if json_mode {
        Formatter::print_json(&metrics);
    } else {
        Formatter::print_metrics(&metrics);
    }
    Ok(())
}
