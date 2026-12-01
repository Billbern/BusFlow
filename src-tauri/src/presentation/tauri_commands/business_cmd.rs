use crate::application::commands::{
    CreateBusinessCommand, SetupBusinessCommand, UpdateBusinessCommand,
};
use crate::application::dtos::BusinessDto;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn create_business(_payload: CreateBusinessCommand) -> Result<BusinessDto, String> {
    // Business is created during setup; this updates an existing business.
    Err("Use setup flow to create a business".into())
}

#[tauri::command]
pub async fn get_business(_app: State<'_, AppState>) -> Result<BusinessDto, String> {
    Err("Use get_settings".into())
}

#[tauri::command]
pub async fn update_business(
    _app: State<'_, AppState>,
    _payload: UpdateBusinessCommand,
) -> Result<BusinessDto, String> {
    Err("Not implemented in v0.1 slice".into())
}

// Setup: initialize the first business and set active business context.
#[tauri::command]
pub async fn setup_business(
    _app: State<'_, AppState>,
    _payload: SetupBusinessCommand,
) -> Result<BusinessDto, String> {
    Err("Wire to setup route".into())
}
