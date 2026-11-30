use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn create_business(
    payload: CreateBusinessCommand,
) -> CommandResult<BusinessDto> {
    // Business is created during setup; this updates an existing business.
    to_command_result(Err(crate::domain::errors::DomainError::Validation(
        "Use setup flow to create a business".into(),
    )))
}

#[tauri::command]
pub async fn get_business(
    app: State<'_, AppState>,
) -> CommandResult<BusinessDto> {
    let bid = app.business_id.read().unwrap().clone();
    if bid.is_empty() {
        return to_command_result(Err(crate::domain::errors::DomainError::NotFound {
            entity: "business".into(),
            id: "(none)".into(),
        }));
    }
    // Fetch via document service is overkill; expose a minimal business read.
    // For v0.1 we return a DTO built from settings; implement in settings_cmd.
    to_command_result(Err(crate::domain::errors::DomainError::Validation(
        "Use get_settings".into(),
    )))
}

#[tauri::command]
pub async fn update_business(
    app: State<'_, AppState>,
    payload: UpdateBusinessCommand,
) -> CommandResult<BusinessDto> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = (bid, payload);
    to_command_result(Err(crate::domain::errors::DomainError::Validation(
        "Not implemented in v0.1 slice".into(),
    )))
}

// Setup: initialize the first business and set active business context.
#[tauri::command]
pub async fn setup_business(
    app: State<'_, AppState>,
    payload: SetupBusinessCommand,
) -> CommandResult<BusinessDto> {
    let _ = payload;
    to_command_result(Err(crate::domain::errors::DomainError::Validation(
        "Wire to setup route".into(),
    )))
}
