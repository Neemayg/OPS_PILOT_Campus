use clap::{Parser, Subcommand};
use opspilot::api::client::ApiClient;
use opspilot::commands::*;

#[derive(Parser)]
#[command(name = "opspilot")]
#[command(author = "OpsPilot Engineering Team")]
#[command(version = "0.1.0")]
#[command(about = "OpsPilot AI-Native Operational Intelligence Control Interface", long_about = None)]
pub struct Cli {
    /// Enable structured JSON output
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Check operational status of the OpsPilot backend
    Status,

    /// Incident operational signal commands
    Incident {
        #[command(subcommand)]
        command: IncidentCommands,
    },

    /// Show OKF operational context bundle
    Context {
        #[command(subcommand)]
        command: ContextCommands,
    },

    /// Show Laya operational decision recommendation
    Decision {
        #[command(subcommand)]
        command: DecisionCommands,
    },

    /// Show deterministic policy engine evaluation
    Policy {
        #[command(subcommand)]
        command: PolicyCommands,
    },

    /// Operational task execution commands
    Task {
        #[command(subcommand)]
        command: TaskCommands,
    },

    /// Submitted evidence commands
    Evidence {
        #[command(subcommand)]
        command: EvidenceCommands,
    },

    /// Verification engine completion criteria commands
    Verification {
        #[command(subcommand)]
        command: VerificationCommands,
    },

    /// Verified operational outcome commands
    Outcome {
        #[command(subcommand)]
        command: OutcomeCommands,
    },

    /// Reconstruct chronological operational lifecycle (Audit Replay)
    Replay {
        /// Incident ID (e.g. OP-849204)
        incident_id: String,
    },

    /// Operational memory historical views (Asset / Location / Technician)
    Memory {
        #[command(subcommand)]
        command: MemoryCommands,
    },

    /// Query operational metrics foundation (MTTA, MTTR, Backlog, FTR)
    Metrics {
        #[arg(long)]
        from: Option<String>,
        #[arg(long)]
        to: Option<String>,
        #[arg(long)]
        location: Option<String>,
        #[arg(long)]
        asset: Option<String>,
    },

    /// Execute canonical end-to-end hackathon demo workflow or reset environment
    Demo {
        #[command(subcommand)]
        command: Option<DemoCommands>,
    },
}

#[derive(Subcommand)]
pub enum DemoCommands {
    /// Reset demo environment database state cleanly
    Reset,
}

#[derive(Subcommand)]
pub enum IncidentCommands {
    /// List all operational incidents
    List,
    /// Inspect specific incident details
    Inspect { id: String },
    /// Run Gemini multilingual signal understanding
    Understand { id: String },
    /// Reconstruct chronological operational lifecycle (Audit Replay)
    Replay { id: String },
    /// Submit new natural language incident signal
    Create {
        #[arg(short, long)]
        signal: String,
        #[arg(long)]
        reporter: Option<String>,
        #[arg(long)]
        location: Option<String>,
        #[arg(long)]
        asset: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ContextCommands {
    /// Show OKF context bundle for incident
    Show { id: String },
}

#[derive(Subcommand)]
pub enum DecisionCommands {
    /// Show Laya decision recommendation for incident
    Show { id: String },
}

#[derive(Subcommand)]
pub enum PolicyCommands {
    /// Show policy evaluation for incident
    Show { id: String },
}

#[derive(Subcommand)]
pub enum TaskCommands {
    /// List operational tasks
    List {
        #[arg(long)]
        incident_id: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        assigned_to: Option<String>,
    },
    /// Inspect specific task details
    Inspect { id: String },
    /// Create task for incident
    Create {
        #[arg(long)]
        incident_id: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        description: Option<String>,
    },
    /// Approve task for field execution (Supervisor)
    Approve {
        id: String,
        #[arg(long)]
        comments: Option<String>,
    },
    /// Assign task to technician
    Assign {
        id: String,
        #[arg(long)]
        to: String,
    },
    /// Mark task in_progress (Technician)
    Start { id: String },
    /// Mark task complete / awaiting_verification (Technician)
    Complete { id: String },
}

#[derive(Subcommand)]
pub enum EvidenceCommands {
    /// List evidence submitted for task
    List { task_id: String },
}

#[derive(Subcommand)]
pub enum VerificationCommands {
    /// Show verification result for task
    Show { task_id: String },
    /// Supervisor verification approval signoff
    Verify {
        task_id: String,
        #[arg(long)]
        comments: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum OutcomeCommands {
    /// Show verified outcome for incident
    Show { incident_id: String },
}

#[derive(Subcommand)]
pub enum MemoryCommands {
    /// Asset operational memory history
    Asset { asset_id: String },
    /// Location operational memory history
    Location { location_id: String },
    /// Technician work history
    Technician { technician_id: String },
    /// Recurrence analysis for incident
    Recurrence { incident_id: String },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let json_mode = cli.json;
    let client = ApiClient::new();

    let result = match &cli.command {
        Some(Commands::Status) | None => {
            let health = client.get_health().await;
            match health {
                Ok(h) => {
                    if json_mode {
                        opspilot::output::formatter::Formatter::print_json(&h);
                    } else {
                        println!("\n================================================================================");
                        println!("  OPSPILOT CONTROL PLANE — SYSTEM STATUS");
                        println!("================================================================================");
                        println!("  Overall Status : {}", h.status.to_uppercase());
                        println!("  Service        : {}", h.service);
                        println!("  Backend Core   : {}", h.backend.as_deref().unwrap_or("rust-core"));
                        println!("  Version        : {}", h.version);
                        println!("  API Endpoint   : {}", client.base_url());
                        println!("================================================================ me\n");
                    }
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
        Some(Commands::Incident { command }) => match command {
            IncidentCommands::List => incident::list(&client, json_mode).await,
            IncidentCommands::Inspect { id } => incident::inspect(&client, id, json_mode).await,
            IncidentCommands::Understand { id } => incident::understand(&client, id, json_mode).await,
            IncidentCommands::Replay { id } => replay::show(&client, id, json_mode).await,
            IncidentCommands::Create {
                signal,
                reporter,
                location,
                asset,
            } => {
                incident::create(
                    &client,
                    signal,
                    reporter.as_deref(),
                    location.as_deref(),
                    asset.as_deref(),
                    json_mode,
                )
                .await
            }
        },
        Some(Commands::Context { command }) => match command {
            ContextCommands::Show { id } => context::show(&client, id, json_mode).await,
        },
        Some(Commands::Decision { command }) => match command {
            DecisionCommands::Show { id } => decision::show(&client, id, json_mode).await,
        },
        Some(Commands::Policy { command }) => match command {
            PolicyCommands::Show { id } => policy::show(&client, id, json_mode).await,
        },
        Some(Commands::Task { command }) => match command {
            TaskCommands::List {
                incident_id,
                status,
                assigned_to,
            } => {
                task::list(
                    &client,
                    incident_id.as_deref(),
                    status.as_deref(),
                    assigned_to.as_deref(),
                    json_mode,
                )
                .await
            }
            TaskCommands::Inspect { id } => task::inspect(&client, id, json_mode).await,
            TaskCommands::Create {
                incident_id,
                title,
                description,
            } => task::create(&client, incident_id, title.as_deref(), description.as_deref(), json_mode).await,
            TaskCommands::Approve { id, comments } => task::approve(&client, id, comments.as_deref(), json_mode).await,
            TaskCommands::Assign { id, to } => task::assign(&client, id, to, json_mode).await,
            TaskCommands::Start { id } => task::start(&client, id, json_mode).await,
            TaskCommands::Complete { id } => task::complete(&client, id, json_mode).await,
        },
        Some(Commands::Evidence { command }) => match command {
            EvidenceCommands::List { task_id } => evidence::list(&client, task_id, json_mode).await,
        },
        Some(Commands::Verification { command }) => match command {
            VerificationCommands::Show { task_id } => verification::show(&client, task_id, json_mode).await,
            VerificationCommands::Verify { task_id, comments } => verification::verify(&client, task_id, comments.as_deref(), json_mode).await,
        },
        Some(Commands::Outcome { command }) => match command {
            OutcomeCommands::Show { incident_id } => outcome::show(&client, incident_id, json_mode).await,
        },
        Some(Commands::Replay { incident_id }) => replay::show(&client, incident_id, json_mode).await,
        Some(Commands::Memory { command }) => match command {
            MemoryCommands::Asset { asset_id } => memory::asset(&client, asset_id, json_mode).await,
            MemoryCommands::Location { location_id } => memory::location(&client, location_id, json_mode).await,
            MemoryCommands::Technician { technician_id } => memory::technician(&client, technician_id, json_mode).await,
            MemoryCommands::Recurrence { incident_id } => memory::recurrence(&client, incident_id, json_mode).await,
        },
        Some(Commands::Metrics {
            from,
            to,
            location,
            asset,
        }) => {
            metrics::show(
                &client,
                from.as_deref(),
                to.as_deref(),
                location.as_deref(),
                asset.as_deref(),
                json_mode,
            )
            .await
        }
        Some(Commands::Demo { command }) => match command {
            Some(DemoCommands::Reset) => demo::reset(&client).await,
            None => demo::run(&client).await,
        },
    };

    if let Err(err_msg) = result {
        eprintln!("\n✗ Error: {}\n", err_msg);
        std::process::exit(1);
    }

    Ok(())
}
