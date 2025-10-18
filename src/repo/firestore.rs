use super::{CatalogRepo, RepoResult};
use crate::domain::*;
use anyhow::Context;
use async_trait::async_trait;
use firestore::{FirestoreDb, FirestoreDbOptions};

pub struct FirestoreCatalogRepo {
    db: FirestoreDb,
    // collection names centralized (or read from config)
    col_orders: String,
    col_varieties: String,
    col_livestock: String,
    col_materials: String,
}

impl FirestoreCatalogRepo {
    pub async fn new(project_id: &str, database_id: &str) -> anyhow::Result<Self> {
        let options = FirestoreDbOptions::new(project_id.to_string())
            .with_database_id(database_id.to_string());
        let db = FirestoreDb::with_options(options).await?;
        Ok(Self {
            db,
            col_orders: "orders".into(),
            col_varieties: "varieties".into(),
            col_livestock: "livestock".into(),
            col_materials: "materials".into(),
        })
    }
}

#[async_trait]
impl CatalogRepo for FirestoreCatalogRepo {
    async fn upsert_variety(&self, v: &Variety) -> RepoResult<()> {
        self.db.fluent().update()
            .in_col(&self.col_varieties)
            .document_id(&v.id)
            .object(v)
            .execute::<()>()
            .await
            .context("upsert variety")?;
        Ok(())
    }

    async fn upsert_livestock(&self, l: &Livestock) -> RepoResult<()> {
        self.db.fluent().update()
            .in_col(&self.col_livestock)
            .document_id(&l.id)
            .object(l)
            .execute::<()>()
            .await
            .context("upsert livestock")?;
        Ok(())
    }

    async fn upsert_material(&self, m: &Material) -> RepoResult<()> {
        self.db.fluent().update()
            .in_col(&self.col_materials)
            .document_id(&m.id)
            .object(m)
            .execute::<()>()
            .await
            .context("upsert material")?;
        Ok(())
    }

    async fn upsert_order(&self, o: &Order) -> RepoResult<()> {
        self.db.fluent().update()
            .in_col(&self.col_orders)
            .document_id(&o.id)
            .object(o)
            .execute::<()>()
            .await
            .context("upsert order")?;
        Ok(())
    }
}
