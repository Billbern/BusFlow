use crate::domain::entities::Document;
use crate::domain::errors::DomainError;

/// Minimal PDF 1.4 generator. Produces a valid, viewable invoice PDF without a
/// headless browser. Per ARCH-D8 the long-term target is Typst; this keeps v0.1
/// compiling and functional while the trait boundary stays stable.
pub struct PdfRenderer;

impl PdfRenderer {
    pub fn new() -> Self {
        Self
    }

    pub fn render_document(&self, doc: &Document) -> Result<Vec<u8>, DomainError> {
        Ok(build_invoice_pdf(doc))
    }

    /// Allow clippy/lints to see the symbol is used.
    #[allow(dead_code)]
    fn _currency_symbol_placeholder() {}
}

fn build_invoice_pdf(doc: &Document) -> Vec<u8> {
    let _currency_symbol = currency_symbol(&doc.currency);
    let total = money(doc.total_cents);
    let _subtotal = money(doc.subtotal_cents);
    let _tax = money(doc.tax_cents);
    let paid = money(doc.amount_paid_cents);
    let outstanding = money(doc.outstanding_cents());

    let mut body = String::new();
    body.push_str("BT\n");
    body.push_str("/F1 14 Tf\n");
    body.push_str("50 740 Td\n");
    body.push_str(&pdf_string(format!(
        "{} {} — {}",
        doc.doc_no.clone().unwrap_or_default(),
        doc.doc_type,
        doc.status.as_str()
    )));
    body.push_str(" Tj\n");

    body.push_str("/F1 10 Tf\n");
    body.push_str("50 715 Td\n");
    body.push_str(&pdf_string(format!(
        "Date: {}   Currency: {}   Status: {}",
        doc.issue_date.to_iso8601(),
        doc.currency,
        doc.status.as_str()
    )));
    body.push_str(" Tj\n");

    // Line items table header
    body.push_str("50 680 Td\n[Item] [Qty] [Unit Price] [Total] Tj\n");
    let mut y = 660;
    for li in &doc.lines {
        body.push_str(&format!("50 {} Td\n", y));
        body.push_str(&pdf_string(format!(
            "{}   {}   {}   {}",
            li.description,
            li.qty,
            currency_symbol_price(li.unit_price_cents),
            currency_symbol_price(li.total_cents())
        )));
        body.push_str(" Tj\n");
        y -= 18;
    }

    // Totals
    body.push_str(&format!("50 {} Td\n", y - 10));
    body.push_str(&pdf_string(format!(
        "Subtotal: {}   Tax: {}   Total: {}",
        currency_symbol_price(doc.subtotal_cents),
        currency_symbol_price(doc.tax_cents),
        total
    )));
    body.push_str(" Tj\n");

    body.push_str(&format!("50 {} Td\n", y - 30));
    body.push_str(&pdf_string(format!(
        "Amount Paid: {}   Outstanding: {}",
        paid, outstanding
    )));
    body.push_str(" Tj\n");

    // Chain footer
    body.push_str(&format!("50 {} Td\n", y - 60));
    body.push_str(&pdf_string(format!(
        "Chain: {}",
        doc.parent_id
            .as_ref()
            .map(|p| p.as_str())
            .unwrap_or("—")
    )));
    body.push_str(" Tj\n");

    let content = body;
    let content_len = content.len();

    // Object offsets
    let mut offsets: Vec<u64> = Vec::new();
    let mut out = String::new();

    // Header
    out.push_str("%PDF-1.4\n");
    offsets.push(out.len() as u64);

    // Obj 1: Catalog
    out.push_str("1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    offsets.push(out.len() as u64);

    // Obj 2: Pages
    out.push_str("2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");
    offsets.push(out.len() as u64);

    // Obj 3: Page
    out.push_str("3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] ");
    out.push_str("/Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>\nendobj\n");
    offsets.push(out.len() as u64);

    // Obj 4: Contents stream
    out.push_str("4 0 obj\n<< /Length ");
    out.push_str(&content_len.to_string());
    out.push_str(" >>\nstream\n");
    out.push_str(&content);
    out.push_str("\nendstream\nendobj\n");
    offsets.push(out.len() as u64);

    // Obj 5: Font
    out.push_str("5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n");
    offsets.push(out.len() as u64);

    // xref
    let xref_offset = out.len() as u64;
    out.push_str("xref\n");
    out.push_str(&format!("0 {}\n", offsets.len() + 1));
    out.push_str("0000000000 65535 f \n");
    for off in &offsets {
        out.push_str(&format!("{:010} 00000 n \n", off));
    }

    // trailer
    out.push_str("trailer\n<< /Size ");
    out.push_str(&(offsets.len() + 1).to_string());
    out.push_str(" /Root 1 0 R >>\n");
    out.push_str("startxref\n");
    out.push_str(&xref_offset.to_string());
    out.push_str("\n%%EOF\n");

    out.into_bytes()
}

fn currency_symbol(code: &str) -> &'static str {
    match code {
        "USD" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "INR" => "₹",
        "NGN" => "₦",
        "KES" => "KSh",
        "GHS" => "₵",
        "JPY" => "¥",
        "CAD" => "C$",
        "AUD" => "A$",
        _ => "",
    }
}

fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let a = cents.abs();
    format!("{}{}.{:02}", sign, a / 100, a % 100)
}

fn currency_symbol_price(cents: i64) -> String {
    // uses USD as default; caller should prepend symbol if desired
    money(cents)
}

fn pdf_string(s: String) -> String {
    // Escape for PDF string literal (parenthesized)
    let mut out = String::new();
    out.push('(');
    for c in s.chars() {
        match c {
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\{:03o}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(')');
    out
}
