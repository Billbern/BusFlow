use crate::application::commands::*;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn create_backup(
    app: State<'_, AppState>,
    service: State<'_, crate::infrastructure::backup::BackupServiceImpl>,
    payload: CreateBackupCommand,
) -> CommandResult<String> {
    let _ = app;
    to_command_result(
        service
            .create_backup(&payload.passphrase, &payload.destination)
            .await,
    )
}

#[tauri::command]
pub async fn restore_backup(
    app: State<'_, AppState>,
    service: State<'_, crate::infrastructure::backup::BackupServiceImpl>,
    payload: RestoreBackupCommand,
) -> CommandResult<bool> {
    let _ = app;
    to_command_result(
        service
            .restore_backup(&payload.archive_path, &payload.passphrase)
            .await,
    )
}
