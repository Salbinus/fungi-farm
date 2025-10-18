pub mod firestore;

use crate::domain::*;
use async_trait::async_trait;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepoError {
    #[error("not found: {0}")]
    #[allow(dead_code)]
    NotFound(String),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

pub type RepoResult<T> = Result<T, RepoError>;

#[async_trait]
pub trait CatalogRepo: Send + Sync {
    async fn upsert_variety(&self, v: &Variety) -> RepoResult<()>;
    async fn upsert_livestock(&self, l: &Livestock) -> RepoResult<()>;
    async fn upsert_material(&self, m: &Material) -> RepoResult<()>;
    async fn upsert_order(&self, o: &Order) -> RepoResult<()>;
}
