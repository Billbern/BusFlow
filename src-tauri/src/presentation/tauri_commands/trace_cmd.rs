use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn trace_document(
    service: State<'_, TraceService>,
    app: State<'_, AppState>,
    document_id: String,
) -> CommandResult<DocumentTraceDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.trace_document(&bid, &document_id).await)
}

#[tauri::command]
pub async fn customer_timeline(
    service: State<'_, TraceService>,
    app: State<'_, AppState>,
    customer_id: String,
) -> CommandResult<Vec<TimelineEventDto>> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.customer_timeline(&bid, &customer_id).await)
}

#[tauri::command]
pub async fn search(
    service: State<'_, SearchService>,
    app: State<'_, AppState>,
    payload: SearchCommand,
) -> CommandResult<Vec<SearchResultDto>> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.search(&bid, payload).await)
}
