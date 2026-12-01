use crate::application::commands::{
    RecordStockMovementCommand, ReverseStockMovementCommand,
};
use crate::application::dtos::StockMovementDto;
use crate::application::services::stock_service::StockService;
use crate::application::services::trace_service::TraceService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_stock_for_product(
    service: State<'_, StockService>,
    app: State<'_, AppState>,
    product_id: String,
) -> Result<Vec<StockMovementDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .list_for_product(&bid, &product_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn record_stock_movement(
    service: State<'_, StockService>,
    app: State<'_, AppState>,
    payload: RecordStockMovementCommand,
) -> Result<StockMovementDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .record_movement(&bid, payload)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reverse_stock_movement(
    service: State<'_, StockService>,
    app: State<'_, AppState>,
    payload: ReverseStockMovementCommand,
) -> Result<(), String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .reverse_movement(&bid, payload)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn product_trace(
    service: State<'_, TraceService>,
    app: State<'_, AppState>,
    product_id: String,
) -> Result<Vec<crate::application::dtos::ProductTraceEventDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .product_trace(&bid, &product_id)
        .await
        .map_err(|e| e.to_string())
}
