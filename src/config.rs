use anyhow::Context;

pub struct AppConfig {
    pub gcp_project_id: String,
    pub firestore_database_id: String,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        // load .env in dev if present
        let _ = dotenvy::dotenv();
        let project = std::env::var("GCP_PROJECT_ID")
            .context("GCP_PROJECT_ID not set")?;
        let database_id = std::env::var("FIRESTORE_DATABASE_ID")
            .unwrap_or_else(|_| "(default)".to_string());
        Ok(Self { 
            gcp_project_id: project,
            firestore_database_id: database_id,
        })
    }
}
