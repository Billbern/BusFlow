use crate::domain::errors::DomainError;
use async_trait::async_trait;

#[async_trait]
pub trait BackupService: Send + Sync {
    async fn create_backup(
        &self,
        passphrase: &str,
        destination: &str,
    ) -> Result<String, DomainError>;
    async fn restore_backup(
        &self,
        archive_path: &str,
        passphrase: &str,
    ) -> Result<bool, DomainError>;
}
