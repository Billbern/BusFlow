use crate::application::dtos::{DocumentTraceDto, TimelineEventDto};
use crate::application::services::trace_service::TraceService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn trace_document(
    service: State<'_, TraceService>,
    app: State<'_, AppState>,
    document_id: String,
) -> Result<DocumentTraceDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .trace_document(&bid, &document_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn customer_timeline(
    service: State<'_, TraceService>,
    app: State<'_, AppState>,
    customer_id: String,
) -> Result<Vec<TimelineEventDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .customer_timeline(&bid, &customer_id)
        .await
        .map_err(|e| e.to_string())
}
