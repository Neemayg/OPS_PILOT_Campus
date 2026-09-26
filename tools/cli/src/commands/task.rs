use crate::api::client::ApiClient;
use crate::output::formatter::Formatter;

pub async fn list(
    client: &ApiClient,
    incident_id: Option<&str>,
    status: Option<&str>,
    assigned_to: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    let tasks = client.list_tasks(incident_id, status, assigned_to).await?;
    if json_mode {
        Formatter::print_json(&tasks);
    } else {
        Formatter::print_task_list(&tasks);
    }
    Ok(())
}

pub async fn inspect(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let task = client.get_task(id).await?;
    if json_mode {
        Formatter::print_json(&task);
    } else {
        Formatter::print_task(&task);
    }
    Ok(())
}

pub async fn create(
    client: &ApiClient,
    incident_id: &str,
    title: Option<&str>,
    description: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    let task = client.create_task(incident_id, title, description).await?;
    if json_mode {
        Formatter::print_json(&task);
    } else {
        println!("✓ Task created successfully!");
        Formatter::print_task(&task);
    }
    Ok(())
}

pub async fn approve(client: &ApiClient, id: &str, comments: Option<&str>, json_mode: bool) -> Result<(), String> {
    let task = client.approve_task(id, comments).await?;
    if json_mode {
        Formatter::print_json(&task);
    } else {
        println!("✓ Task approved successfully!");
        Formatter::print_task(&task);
    }
    Ok(())
}

pub async fn assign(client: &ApiClient, id: &str, assignee_id: &str, json_mode: bool) -> Result<(), String> {
    let task = client.assign_task(id, assignee_id).await?;
    if json_mode {
        Formatter::print_json(&task);
    } else {
        println!("✓ Task assigned to {}!", assignee_id);
        Formatter::print_task(&task);
    }
    Ok(())
}

pub async fn start(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let task = client.start_task(id, None).await?;
    if json_mode {
        Formatter::print_json(&task);
    } else {
        println!("✓ Task marked in_progress!");
        Formatter::print_task(&task);
    }
    Ok(())
}

pub async fn complete(client: &ApiClient, id: &str, json_mode: bool) -> Result<(), String> {
    let task = client.complete_task(id, None).await?;
    if json_mode {
        Formatter::print_json(&task);
    } else {
        println!("✓ Task completed by technician -> now awaiting_verification!");
        Formatter::print_task(&task);
    }
    Ok(())
}
