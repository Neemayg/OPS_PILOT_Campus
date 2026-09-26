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
    backend: Option<String>,
    version: String,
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
                println!("Backend        : {}", health.backend.as_deref().unwrap_or("rust-core"));
                println!("Version        : {}", health.version);
                println!("===========================================\n");
            } else {
                println!("✗ Backend returned HTTP error: {}", resp.status());
            }
        }
        Err(e) => {
            println!("\n✗ Failed to reach OpsPilot Backend at {}", health_url);
            println!("  Error: {}", e);
            println!("  Make sure the Rust core backend (services/api) is running.\n");
        }
    }

    Ok(())
}
