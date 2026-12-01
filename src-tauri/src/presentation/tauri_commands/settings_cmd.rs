use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn get_settings(_app: State<'_, AppState>) -> Result<crate::application::dtos::BusinessDto, String> {
    Err("Wire to settings service".into())
}

#[tauri::command]
pub async fn set_setting(
    _app: State<'_, AppState>,
    _key: String,
    _value: String,
) -> Result<(), String> {
    Ok(())
}
