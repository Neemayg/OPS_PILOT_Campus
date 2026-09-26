use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn show(client: &ApiClient, task_id: &str, json_mode: bool) -> Result<(), String> {
    let verif = client.evaluate_verification(task_id).await?;
    if json_mode {
        Formatter::print_json(&verif);
    } else {
        Formatter::print_verification(&verif);
    }
    Ok(())
}

pub async fn verify(client: &ApiClient, task_id: &str, comments: Option<&str>, json_mode: bool) -> Result<(), String> {
    let task = client.verify_task(task_id, comments).await?;
    if json_mode {
        Formatter::print_json(&task);
    } else {
        println!("✓ Supervisor verification approved! Task verified & Incident resolved.");
        Formatter::print_task(&task);
    }
    Ok(())
}
