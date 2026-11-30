use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_stock_for_product(
    service: State<'_, StockService>,
    app: State<'_, AppState>,
    product_id: String,
) -> CommandResult<Vec<StockMovementDto>> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.list_for_product(&bid, &product_id).await)
}

#[tauri::command]
pub async fn record_stock_movement(
    service: State<'_, StockService>,
    app: State<'_, AppState>,
    payload: RecordStockMovementCommand,
) -> CommandResult<StockMovementDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.record_movement(&bid, payload).await)
}

#[tauri::command]
pub async fn reverse_stock_movement(
    service: State<'_, StockService>,
    app: State<'_, AppState>,
    payload: ReverseStockMovementCommand,
) -> CommandResult<()> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.reverse_movement(&bid, payload).await)
}

#[tauri::command]
pub async fn product_trace(
    service: State<'_, TraceService>,
    app: State<'_, AppState>,
    product_id: String,
) -> CommandResult<Vec<ProductTraceEventDto>> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.product_trace(&bid, &product_id).await)
}
