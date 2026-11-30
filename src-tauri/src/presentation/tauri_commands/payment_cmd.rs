use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn post_payment(
    service: State<'_, PostPaymentService>,
    app: State<'_, AppState>,
    payload: PostPaymentCommand,
) -> CommandResult<()> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = bid;
    to_command_result(service.execute(payload).await)
}

#[tauri::command]
pub async fn reverse_payment(
    service: State<'_, PostPaymentService>,
    app: State<'_, AppState>,
    payload: ReversePaymentCommand,
) -> CommandResult<()> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = (service, bid, payload);
    to_command_result(Err(crate::domain::errors::DomainError::Validation(
        "Not implemented in this slice".into(),
    )))
}

#[tauri::command]
pub async fn list_payments_for_document(
    service: State<'_, PostPaymentService>,
    document_id: String,
) -> CommandResult<Vec<PaymentDto>> {
    let _ = (service, document_id);
    to_command_result(Ok(vec![]))
}
