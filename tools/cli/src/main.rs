use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Parser)]
#[command(name = "opspilot")]
#[command(author = "OpsPilot Engineering Team")]
#[command(version = "0.1.0")]
#[command(about = "OpsPilot AI-Native Operational Intelligence Control Interface", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Check operational status of the OpsPilot backend and dependent services
    Status,
}

#[derive(Debug, Serialize, Deserialize)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
    environment: String,
    database: serde_json::Value,
    laya: serde_json::Value,
    gemini_pool: serde_json::Value,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Status) | None => {
            check_status().await?;
        }
    }

    Ok(())
}

async fn check_status() -> Result<(), Box<dyn std::error::Error>> {
    let api_base_url = env::var("API_BASE_URL").unwrap_or_else(|_| "http://localhost:8000".to_string());
    let health_url = format!("{}/health", api_base_url);

    println!("Connecting to OpsPilot Backend at: {}", health_url);

    let client = reqwest::Client::new();
    match client.get(&health_url).send().await {
        Ok(resp) => {
            if resp.status().is_success() {
                let health: HealthResponse = resp.json().await?;
                println!("\n===========================================");
                println!("           OPSPILOT SYSTEM STATUS           ");
                println!("===========================================");
                println!("Overall Status : {}", health.status.to_uppercase());
                println!("Service        : {}", health.service);
                println!("Version        : {}", health.version);
                println!("Environment    : {}", health.environment);
                println!("Database       : {}", health.database.get("status").unwrap_or(&serde_json::Value::String("unknown".into())));
                println!("Laya Engine    : {}", health.laya.get("status").unwrap_or(&serde_json::Value::String("unknown".into())));
                println!("Gemini Pool    : {} active credential(s)", health.gemini_pool.get("capacity_pool").and_then(|p| p.get("active_credentials")).unwrap_or(&serde_json::Value::Number(0.into())));
                println!("===========================================\n");
            } else {
                println!("✗ Backend returned HTTP error: {}", resp.status());
            }
        }
        Err(e) => {
            println!("\n✗ Failed to reach OpsPilot Backend at {}", health_url);
            println!("  Error: {}", e);
            println!("  Make sure the FastAPI backend (services/api) is running.\n");
        }
    }

    Ok(())
}
