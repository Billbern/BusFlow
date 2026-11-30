use crate::application::commands::*;
use crate::application::dtos::DocumentDto;
use crate::presentation::tauri_commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn render_document_pdf(
    app: State<'_, AppState>,
    service: State<'_, crate::application::services::DocumentService>,
    pdf: State<'_, crate::infrastructure::pdf::PdfAdapter>,
    document_id: String,
) -> CommandResult<Vec<u8>> {
    let _ = app;
    // Fetch the domain document entity (includes line items) then render.
    let doc = service
        .get_document_entity(&document_id)
        .await
        .map_err(|e| e.to_string())?;
    let pdf_bytes = pdf
        .render_document(&doc)
        .await
        .map_err(|e| e.to_string())?;
    to_command_result(Ok(pdf_bytes))
}
