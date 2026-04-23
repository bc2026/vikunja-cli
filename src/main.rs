mod api;
mod app;
mod config;
mod models;
mod ui;

use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};

use crate::{
    api::VikunjaClient,
    app::App,
    config::Config,
    models::{CreateTaskRequest, UpdateTaskRequest},
};

#[derive(Debug, Parser)]
#[command(name = "vikunja-cli", version, about = "A polished Vikunja terminal client")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Ui,
    Config {
        #[command(subcommand)]
        command: ConfigCommands,
    },
    Projects,
    Tasks {
        #[arg(long)]
        project: Option<i64>,
    },
    Task {
        #[command(subcommand)]
        command: TaskCommands,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigCommands {
    Init {
        #[arg(long)]
        base_url: Option<String>,
        #[arg(long)]
        token: Option<String>,
        #[arg(long, default_value_t = false)]
        force: bool,
    },
}

#[derive(Debug, Subcommand)]
enum TaskCommands {
    Show {
        id: i64,
    },
    Create {
        #[arg(long)]
        project: i64,
        #[arg(long)]
        title: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long, default_value_t = 0)]
        priority: i64,
    },
    Done {
        id: i64,
        #[arg(long, default_value_t = true)]
        set: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install().map_err(|error| anyhow!(error.to_string()))?;
    let cli = Cli::parse();

    match cli.command.unwrap_or(Commands::Ui) {
        Commands::Config { command } => match command {
            ConfigCommands::Init {
                base_url,
                token,
                force,
            } => {
                let path = config::init_config(base_url.as_deref(), token.as_deref(), force)?;
                println!("initialized config at {}", path.display());
                println!("edit the file or rerun with --base-url and --token to fill real values");
            }
        },
        Commands::Ui => {
            let config = Config::load()?;
            let client = VikunjaClient::new(&config)?;
            let app = App::bootstrap(client).await?;
            app.run().await?;
        }
        Commands::Projects => {
            let config = Config::load()?;
            let client = VikunjaClient::new(&config)?;
            let projects = client.projects().await?;
            for project in projects {
                println!(
                    "{:>4}  {:<32}  {}",
                    project.id,
                    project.title,
                    if project.is_archived { "archived" } else { "active" }
                );
            }
        }
        Commands::Tasks { project } => {
            let config = Config::load()?;
            let client = VikunjaClient::new(&config)?;
            let tasks = client.tasks(project).await?;
            for task in tasks {
                let state = if task.done { "done" } else { "open" };
                println!("{:>4}  {:<4}  {}", task.id, state, task.title);
            }
        }
        Commands::Task { command } => match command {
            TaskCommands::Show { id } => {
                let config = Config::load()?;
                let client = VikunjaClient::new(&config)?;
                let task = client.task(id).await?;
                println!("{} [{}]", task.title, task.id);
                println!("project: {}", task.project_id);
                println!("priority: {}", task.priority);
                println!("done: {}", task.done);
                if !task.description.trim().is_empty() {
                    println!();
                    println!("{}", task.description);
                }
            }
            TaskCommands::Create {
                project,
                title,
                description,
                priority,
            } => {
                let config = Config::load()?;
                let client = VikunjaClient::new(&config)?;
                let task = client
                    .create_task(
                        project,
                        &CreateTaskRequest {
                            title,
                            description,
                            priority,
                        },
                    )
                    .await?;
                println!("created task {} [{}]", task.title, task.id);
            }
            TaskCommands::Done { id, set } => {
                let config = Config::load()?;
                let client = VikunjaClient::new(&config)?;
                let task = client.task(id).await?;
                let updated = client
                    .update_task(
                        id,
                        &UpdateTaskRequest {
                            title: task.title,
                            description: task.description,
                            done: set,
                            priority: task.priority,
                            percent_done: if set { 1.0 } else { 0.0 },
                            project_id: task.project_id,
                        },
                    )
                    .await?;
                println!(
                    "task {} is now {}",
                    updated.id,
                    if updated.done { "done" } else { "open" }
                );
            }
        },
    }

    Ok(())
}
