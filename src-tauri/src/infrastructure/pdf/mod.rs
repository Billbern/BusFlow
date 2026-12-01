pub mod typst_renderer;

use crate::domain::entities::Document;
use crate::domain::errors::DomainError;
use crate::domain::ports::pdf_service::PdfService;

pub struct PdfAdapter {
    renderer: typst_renderer::PdfRenderer,
}

impl PdfAdapter {
    pub fn new() -> Self {
        Self {
            renderer: typst_renderer::PdfRenderer::new(),
        }
    }
}

#[async_trait::async_trait]
impl PdfService for PdfAdapter {
    async fn render_document(&self, doc: &Document) -> Result<Vec<u8>, DomainError> {
        self.renderer.render_document(doc)
    }
}
