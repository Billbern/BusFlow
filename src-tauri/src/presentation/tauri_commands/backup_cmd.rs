use crate::application::commands::{
    CreateBackupCommand, RestoreBackupCommand,
};
use crate::domain::ports::backup_service::BackupService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn create_backup(
    _app: State<'_, AppState>,
    service: State<'_, crate::infrastructure::backup::BackupServiceImpl>,
    payload: CreateBackupCommand,
) -> Result<String, String> {
    service
        .create_backup(&payload.passphrase, &payload.destination)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn restore_backup(
    _app: State<'_, AppState>,
    service: State<'_, crate::infrastructure::backup::BackupServiceImpl>,
    payload: RestoreBackupCommand,
) -> Result<bool, String> {
    service
        .restore_backup(&payload.archive_path, &payload.passphrase)
        .await
        .map_err(|e| e.to_string())
}
