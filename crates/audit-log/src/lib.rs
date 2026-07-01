use anyhow::{Context, Result};
use async_trait::async_trait;
use shared_types::AuditRecord;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::io::AsyncWriteExt;

#[async_trait]
pub trait AuditWriter: Send + Sync {
    async fn write_record(&self, record: &AuditRecord) -> Result<String>;
}

#[derive(Clone, Debug)]
pub struct FileAuditWriter {
    directory: PathBuf,
}

impl FileAuditWriter {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    fn record_path(&self, record: &AuditRecord) -> PathBuf {
        self.directory.join(format!("{}.json", record.run_id))
    }
}

#[async_trait]
impl AuditWriter for FileAuditWriter {
    async fn write_record(&self, record: &AuditRecord) -> Result<String> {
        fs::create_dir_all(&self.directory).await.with_context(|| {
            format!(
                "failed to create audit directory {}",
                self.directory.display()
            )
        })?;

        let path = self.record_path(record);
        let payload =
            serde_json::to_vec_pretty(record).context("failed to serialize audit record")?;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .await
            .with_context(|| format!("failed to create audit file {}", path.display()))?;
        file.write_all(&payload)
            .await
            .with_context(|| format!("failed to write audit file {}", path.display()))?;
        file.write_all(b"\n")
            .await
            .with_context(|| format!("failed to finalize audit file {}", path.display()))?;

        Ok(path.display().to_string())
    }
}

pub fn audit_directory_exists(path: &Path) -> bool {
    path.is_dir()
}
