use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn asset(client: &ApiClient, asset_id: &str, json_mode: bool) -> Result<(), String> {
    let history = client.get_asset_history(asset_id).await?;
    if json_mode {
        Formatter::print_json(&history);
    } else {
        Formatter::print_header(&format!("ASSET OPERATIONAL MEMORY [{}]", asset_id));
        Formatter::print_kv("Asset ID", &history.asset_id);
        Formatter::print_kv("Total Incidents", &history.total_incidents.to_string());
        Formatter::print_kv("Total Reworks", &history.total_reworks.to_string());
        Formatter::print_section("Linked Incidents");
        Formatter::print_incident_list(&history.incidents);
    }
    Ok(())
}

pub async fn location(client: &ApiClient, location_id: &str, json_mode: bool) -> Result<(), String> {
    let history = client.get_location_history(location_id).await?;
    if json_mode {
        Formatter::print_json(&history);
    } else {
        Formatter::print_header(&format!("LOCATION OPERATIONAL MEMORY [{}]", location_id));
        Formatter::print_kv("Location ID", &history.location_id);
        Formatter::print_kv("Total Incidents", &history.total_incidents.to_string());
        Formatter::print_kv("Total Reworks", &history.total_reworks.to_string());
        Formatter::print_section("Linked Incidents");
        Formatter::print_incident_list(&history.incidents);
    }
    Ok(())
}

pub async fn technician(client: &ApiClient, technician_id: &str, json_mode: bool) -> Result<(), String> {
    let val = client.get_technician_history(technician_id).await?;
    if json_mode {
        Formatter::print_json(&val);
    } else {
        Formatter::print_header(&format!("TECHNICIAN WORK HISTORY [{}]", technician_id));
        println!("{}", serde_json::to_string_pretty(&val).unwrap_or_default());
    }
    Ok(())
}

pub async fn recurrence(client: &ApiClient, incident_id: &str, json_mode: bool) -> Result<(), String> {
    let rec = client.get_recurrence_info(incident_id).await?;
    if json_mode {
        Formatter::print_json(&rec);
    } else {
        Formatter::print_header(&format!("HISTORICAL RECURRENCE ANALYSIS [{}]", incident_id));
        Formatter::print_kv("Incident ID", &rec.incident_id);
        Formatter::print_kv("Is Repeat Failure", &rec.is_repeat.to_string());
        Formatter::print_kv("Repeat Count", &rec.repeat_count.to_string());
        Formatter::print_kv("Recurrence Linkage", &rec.recurrence_type);
        Formatter::print_kv("Prior Incident IDs", &format!("{:?}", rec.prior_incident_ids));
        println!();
    }
    Ok(())
}
