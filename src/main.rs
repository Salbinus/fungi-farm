mod config;
mod domain;
mod repo;
mod services;

use clap::{Parser, Subcommand};
use config::AppConfig;
use services::seed::seed_sample;
use repo::firestore::FirestoreCatalogRepo;

#[derive(Parser)]
#[command(name = "fs-seed")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Insert sample data into Firestore
    Seed,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let cfg = AppConfig::from_env()?;

    match cli.command {
        Commands::Seed => {
            let repo = FirestoreCatalogRepo::new(&cfg.gcp_project_id, &cfg.firestore_database_id).await?;
            seed_sample(&repo).await?;
            println!("✅ Seed completed");
        }
    }
    Ok(())
}
