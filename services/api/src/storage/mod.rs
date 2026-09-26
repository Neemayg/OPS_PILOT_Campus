use crate::errors::AppError;
use async_trait::async_trait;

pub mod local;

#[async_trait]
pub trait EvidenceStorage: Send + Sync {
    async fn store_file(
        &self,
        incident_id: &str,
        task_id: &str,
        evidence_id: &str,
        filename: &str,
        data: &[u8],
    ) -> Result<String, AppError>;

    async fn read_file(&self, storage_ref: &str) -> Result<Vec<u8>, AppError>;
}
