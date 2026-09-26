use super::EvidenceStorage;
use crate::errors::AppError;
use async_trait::async_trait;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::info;

pub struct LocalEvidenceStorage {
    base_dir: PathBuf,
}

impl LocalEvidenceStorage {
    pub fn new(base_dir: impl AsRef<Path>) -> Self {
        LocalEvidenceStorage {
            base_dir: base_dir.as_ref().to_path_buf(),
        }
    }

    fn sanitize_name(filename: &str) -> String {
        let clean: String = filename
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '.' || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        if clean.is_empty() {
            "evidence_file.bin".to_string()
        } else {
            clean
        }
    }

    pub fn compute_sha256(data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }
}

#[async_trait]
impl EvidenceStorage for LocalEvidenceStorage {
    async fn store_file(
        &self,
        incident_id: &str,
        task_id: &str,
        evidence_id: &str,
        filename: &str,
        data: &[u8],
    ) -> Result<String, AppError> {
        let safe_name = Self::sanitize_name(filename);
        let rel_dir = format!("{}/{}", incident_id, task_id);
        let target_dir = self.base_dir.join(&rel_dir);

        fs::create_dir_all(&target_dir).await.map_err(|e| {
            AppError::Internal(format!("Failed to create storage directory: {}", e))
        })?;

        let target_filename = format!("{}_{}", evidence_id, safe_name);
        let full_path = target_dir.join(&target_filename);

        fs::write(&full_path, data)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to write evidence file: {}", e)))?;

        let storage_ref = format!("{}/{}", rel_dir, target_filename);
        info!(storage_ref = %storage_ref, size = data.len(), "Stored evidence file locally");

        Ok(storage_ref)
    }

    async fn read_file(&self, storage_ref: &str) -> Result<Vec<u8>, AppError> {
        let full_path = self.base_dir.join(storage_ref);
        if !full_path.exists() {
            return Err(AppError::NotFound(format!(
                "Evidence file {} not found",
                storage_ref
            )));
        }

        fs::read(&full_path)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to read evidence file: {}", e)))
    }
}
