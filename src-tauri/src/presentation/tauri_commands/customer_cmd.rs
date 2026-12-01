use crate::application::commands::{
    CreateCustomerCommand, UpdateCustomerCommand,
};
use crate::application::dtos::CustomerDto;
use crate::application::services::customer_service::CustomerService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_customers(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
) -> Result<Vec<CustomerDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.list(&bid).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_customer(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    payload: CreateCustomerCommand,
) -> Result<CustomerDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.create(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_customer(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    payload: UpdateCustomerCommand,
) -> Result<CustomerDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.update(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_customer(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    customer_id: String,
) -> Result<(), String> {
    let bid = app.business_id.read().unwrap().clone();
    service.soft_delete(&bid, &customer_id).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_customer_walkin(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
) -> Result<Option<CustomerDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = (service, bid);
    Ok(None)
}

#[tauri::command]
pub async fn customer_balance(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    customer_id: String,
) -> Result<i64, String> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = (service, bid, customer_id);
    Ok(0)
}
