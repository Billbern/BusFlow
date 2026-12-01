use crate::application::commands::{
    CreateProductCommand, UpdateProductCommand,
};
use crate::application::dtos::ProductDto;
use crate::application::services::product_service::ProductService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_products(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    include_inactive: Option<bool>,
) -> Result<Vec<ProductDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .list(&bid, include_inactive.unwrap_or(false))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_product(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    payload: CreateProductCommand,
) -> Result<ProductDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.create(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_product(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    payload: UpdateProductCommand,
) -> Result<ProductDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.update(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_product(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    product_id: String,
) -> Result<(), String> {
    let bid = app.business_id.read().unwrap().clone();
    service.soft_delete(&bid, &product_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn recompute_product_stock(
    service: State<'_, ProductService>,
    app: State<'_, AppState>,
    product_id: String,
) -> Result<f64, String> {
    let bid = app.business_id.read().unwrap().clone();
    service
        .recompute_stock(&bid, &product_id)
        .await
        .map_err(|e| e.to_string())
}
