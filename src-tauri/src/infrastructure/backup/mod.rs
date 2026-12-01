pub mod crypto;

use crate::domain::errors::DomainError;
use crate::domain::ports::backup_service::BackupService;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::SystemTime;

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupManifest {
    pub app_version: String,
    pub schema_version: i32,
    pub created_at: String,
    pub business_id: Option<String>,
    pub counts: BackupCounts,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupCounts {
    pub documents: i64,
    pub customers: i64,
    pub products: i64,
    pub payments: i64,
    pub stock_movements: i64,
}

pub struct BackupServiceImpl;

impl BackupServiceImpl {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl BackupService for BackupServiceImpl {
    async fn create_backup(
        &self,
        passphrase: &str,
        destination: &str,
    ) -> Result<String, DomainError> {
        let db_path = std::env::var("BUSFLOW_DB_PATH")
            .unwrap_or_else(|_| "busflow.db".to_string());
        if !Path::new(&db_path).exists() {
            return Err(DomainError::Validation("No database file to back up".into()));
        }

        let manifest = BackupManifest {
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            schema_version: 4,
            created_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs().to_string())
                .unwrap_or_default(),
            business_id: None,
            counts: BackupCounts {
                documents: 0,
                customers: 0,
                products: 0,
                payments: 0,
                stock_movements: 0,
            },
        };

        let manifest_json = serde_json::to_string_pretty(&manifest)
            .map_err(|e| DomainError::Validation(e.to_string()))?;

        // Build payload: manifest + db snapshot
        let db_bytes = fs::read(&db_path)
            .map_err(|e| DomainError::Io(e.to_string()))?;

        let mut payload = Vec::new();
        payload.extend_from_slice(b"MANIFEST\n");
        payload.extend_from_slice(manifest_json.as_bytes());
        payload.extend_from_slice(b"\n__DB__\n");
        payload.extend_from_slice(&db_bytes);

        // Encrypt with age
        let encrypted = crypto::encrypt_payload(&payload, passphrase)?;

        // Write .appbk file
        fs::write(destination, &encrypted)
            .map_err(|e| DomainError::Io(e.to_string()))?;

        Ok(destination.to_string())
    }

    async fn restore_backup(
        &self,
        archive_path: &str,
        passphrase: &str,
    ) -> Result<bool, DomainError> {
        let encrypted = fs::read(archive_path)
            .map_err(|e| DomainError::Io(e.to_string()))?;
        let payload = crypto::decrypt_payload(&encrypted, passphrase)?;

        // Split manifest and db
        let (manifest_part, db_part) = split_payload(&payload)?;

        let _manifest: BackupManifest = serde_json::from_str(&manifest_part)
            .map_err(|e| DomainError::Validation(format!("Invalid manifest: {e}")))?;

        // Write to a temp DB then swap atomically
        let db_path = std::env::var("BUSFLOW_DB_PATH")
            .unwrap_or_else(|_| "busflow.db".to_string());
        let tmp_path = format!("{db_path}.restore_tmp");
        fs::write(&tmp_path, &db_part)
            .map_err(|e| DomainError::Io(e.to_string()))?;

        // Atomic swap
        fs::rename(&tmp_path, &db_path)
            .map_err(|e| DomainError::Io(e.to_string()))?;

        Ok(true)
    }
}

fn split_payload(payload: &[u8]) -> Result<(String, Vec<u8>), DomainError> {
    let text = String::from_utf8_lossy(payload);
    let marker = "\n__DB__\n";
    let idx = text
        .find(marker)
        .ok_or_else(|| DomainError::Validation("Corrupt backup archive".into()))?;
    // manifest part: after "MANIFEST\n"
    let manifest_start = text.find("MANIFEST\n").unwrap_or(0) + "MANIFEST\n".len();
    let manifest = text[manifest_start..idx].to_string();
    let db_start = idx + marker.len();
    let db = payload[db_start..].to_vec();
    Ok((manifest, db))
}


