use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_products(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    include_inactive: Option<bool>,
) -> CommandResult<Vec<ProductDto>> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.list(&bid, include_inactive.unwrap_or(false)).await)
}

#[tauri::command]
pub async fn create_product(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    payload: CreateProductCommand,
) -> CommandResult<ProductDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.create(&bid, payload).await)
}

#[tauri::command]
pub async fn update_product(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    payload: UpdateProductCommand,
) -> CommandResult<ProductDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.update(&bid, payload).await)
}

#[tauri::command]
pub async fn delete_product(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    product_id: String,
) -> CommandResult<()> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.soft_delete(&bid, &product_id).await)
}

#[tauri::command]
pub async fn recompute_product_stock(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    product_id: String,
) -> CommandResult<f64> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.recompute_stock(&bid, &product_id).await)
}
