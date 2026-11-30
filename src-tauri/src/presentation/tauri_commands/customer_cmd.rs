use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_customers(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
) -> CommandResult<Vec<CustomerDto>> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.list(&bid).await)
}

#[tauri::command]
pub async fn create_customer(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    payload: CreateCustomerCommand,
) -> CommandResult<CustomerDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.create(&bid, payload).await)
}

#[tauri::command]
pub async fn update_customer(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    payload: UpdateCustomerCommand,
) -> CommandResult<CustomerDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.update(&bid, payload).await)
}

#[tauri::command]
pub async fn delete_customer(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    customer_id: String,
) -> CommandResult<()> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.soft_delete(&bid, &customer_id).await)
}

#[tauri::command]
pub async fn get_customer_walkin(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
) -> CommandResult<Option<CustomerDto>> {
    let bid = app.business_id.read().unwrap().clone();
    // fetch walkin via a dedicated query; for now return None handled by UI default
    let _ = (service, bid);
    to_command_result(Ok(None))
}

#[tauri::command]
pub async fn customer_balance(
    service: State<'_, CustomerService>,
    app: State<'_, AppState>,
    customer_id: String,
) -> CommandResult<i64> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = (service, bid, customer_id);
    to_command_result(Ok(0))
}
