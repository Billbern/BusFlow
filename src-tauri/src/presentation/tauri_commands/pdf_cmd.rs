use crate::application::services::document_service::DocumentService;
use crate::domain::ports::pdf_service::PdfService;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn render_document_pdf(
    _app: State<'_, AppState>,
    service: State<'_, DocumentService>,
    pdf: State<'_, crate::infrastructure::pdf::PdfAdapter>,
    document_id: String,
) -> Result<Vec<u8>, String> {
    // Fetch the domain document entity (includes line items) then render.
    let doc = service
        .get_document_entity(&document_id)
        .await
        .map_err(|e| e.to_string())?;
    let pdf_bytes = pdf
        .render_document(&doc)
        .await
        .map_err(|e| e.to_string())?;
    Ok(pdf_bytes)
}
