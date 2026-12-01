use crate::application::commands::{PostPaymentCommand, ReversePaymentCommand};
use crate::application::dtos::PaymentDto;
use crate::application::services::post_payment::PostPaymentService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn post_payment(
    service: State<'_, PostPaymentService>,
    _app: State<'_, AppState>,
    payload: PostPaymentCommand,
) -> Result<(), String> {
    service.execute(payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn reverse_payment(
    service: State<'_, PostPaymentService>,
    _app: State<'_, AppState>,
    payload: ReversePaymentCommand,
) -> Result<(), String> {
    let _ = (service, payload);
    Err("Not implemented in this slice".into())
}

#[tauri::command]
pub async fn list_payments_for_document(
    _service: State<'_, PostPaymentService>,
    _document_id: String,
) -> Result<Vec<PaymentDto>, String> {
    Ok(vec![])
}
