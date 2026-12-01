use crate::application::commands::SearchCommand;
use crate::application::dtos::SearchResultDto;
use crate::application::services::search_service::SearchService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn search(
    service: State<'_, SearchService>,
    app: State<'_, AppState>,
    payload: SearchCommand,
) -> Result<Vec<SearchResultDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.search(&bid, payload).await.map_err(|e| e.to_string())
}
