use crate::application::commands::{
    CreateDocumentCommand, CreateLineItemCommand, IssueDocumentCommand, UpdateDocumentCommand,
    VoidDocumentCommand,
};
use crate::application::dtos::{DocumentDto, LineItemDto};
use crate::application::services::document_service::DocumentService;
use crate::application::services::issue_document::IssueDocumentService;
use crate::domain::value_objects::DocumentType;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_documents(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    doc_type: Option<String>,
) -> Result<Vec<DocumentDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    let dt = doc_type.as_deref().and_then(|s| match s {
        "quotation" => Some(DocumentType::Quotation),
        "invoice" => Some(DocumentType::Invoice),
        "receipt" => Some(DocumentType::Receipt),
        _ => None,
    });
    service.list(&bid, dt).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_outstanding_invoices(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
) -> Result<Vec<DocumentDto>, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.list_outstanding_invoices(&bid).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    payload: CreateDocumentCommand,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.create_draft(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_line_item(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    document_id: String,
    payload: CreateLineItemCommand,
) -> Result<LineItemDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    let _ = bid;
    service
        .add_line_item(&bid, &document_id, payload)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    payload: UpdateDocumentCommand,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.update_draft(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn issue_document(
    service: State<'_, IssueDocumentService>,
    payload: IssueDocumentCommand,
) -> Result<DocumentDto, String> {
    service.execute(payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn void_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    payload: VoidDocumentCommand,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.void_document(&bid, payload).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_document(
    service: State<'_, DocumentService>,
    app: State<'_, AppState>,
    document_id: String,
) -> Result<DocumentDto, String> {
    let bid = app.business_id.read().unwrap().clone();
    service.get(&bid, &document_id).await.map_err(|e| e.to_string())
}
