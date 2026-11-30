use crate::application::commands::*;
use crate::application::dtos::*;
use crate::application::ports::unit_of_work::to_command_result;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_documents(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    doc_type: Option<String>,
) -> CommandResult<Vec<DocumentDto>> {
    let bid = app.business_id.read().unwrap().clone();
    let dt = doc_type.as_deref().and_then(|s| match s {
        "quotation" => Some(crate::domain::value_objects::DocumentType::Quotation),
        "invoice" => Some(crate::domain::value_objects::DocumentType::Invoice),
        "receipt" => Some(crate::domain::value_objects::DocumentType::Receipt),
        _ => None,
    });
    to_command_result(service.list(&bid, dt).await)
}

#[tauri::command]
pub async fn list_outstanding_invoices(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
) -> CommandResult<Vec<DocumentDto>> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.list_outstanding_invoices(&bid).await)
}

#[tauri::command]
pub async fn create_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    payload: CreateDocumentCommand,
) -> CommandResult<DocumentDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.create_draft(&bid, payload).await)
}

#[tauri::command]
pub async fn add_line_item(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    document_id: String,
    payload: CreateLineItemCommand,
) -> CommandResult<LineItemDto> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = bid;
    to_command_result(service.add_line_item(&bid, &document_id, payload).await)
}

#[tauri::command]
pub async fn update_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    payload: UpdateDocumentCommand,
) -> CommandResult<DocumentDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.update_draft(&bid, payload).await)
}

#[tauri::command]
pub async fn issue_document(
    service: State<'_, IssueDocumentService>,
    payload: IssueDocumentCommand,
) -> CommandResult<DocumentDto> {
    to_command_result(service.execute(payload).await)
}

#[tauri::command]
pub async fn void_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    payload: VoidDocumentCommand,
) -> CommandResult<DocumentDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.void_document(&bid, payload).await)
}

#[tauri::command]
pub async fn get_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    document_id: String,
) -> CommandResult<DocumentDto> {
    let bid = app.business_id.read().unwrap().clone();
    to_command_result(service.get(&bid, &document_id).await)
}
