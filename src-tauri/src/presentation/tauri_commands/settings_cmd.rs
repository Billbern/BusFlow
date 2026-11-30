use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_settings(
    app: State<'_, AppState>,
) -> CommandResult<BusinessDto> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = bid;
    // Return a minimal DTO; full settings read from DB via a settings service.
    to_command_result(Err(crate::domain::errors::DomainError::Validation(
        "Wire to settings service".into(),
    )))
}

#[tauri::command]
pub async fn set_setting(
    app: State<'_, AppState>,
    key: String,
    value: String,
) -> CommandResult<()> {
    let _ = (app, key, value);
    to_command_result(Ok(()))
}
