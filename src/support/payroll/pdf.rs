//! A minimal one-page-per-document PDF writer for payslips and certificates: text in the standard Helvetica fonts and
//! thin rules, A4 portrait, coordinates in points from the top-left corner. Standard fonts need no embedding, so the
//! file stays small and needs no extra crate.

const PAGE_WIDTH: f32 = 595.0;
const PAGE_HEIGHT: f32 = 842.0;

#[derive(Default)]
pub struct Page {
    content: String,
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Right,
}

impl Page {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(&mut self, x: f32, y: f32, size: f32, bold: bool, text: &str) -> &mut Self {
        self.text_aligned(x, y, size, bold, text, Align::Left)
    }

    /// Right-aligned text ends at `x`, using approximate Helvetica widths, which suits columns of figures.
    pub fn text_aligned(&mut self, x: f32, y: f32, size: f32, bold: bool, text: &str, align: Align) -> &mut Self {
        let x = match align {
            Align::Left => x,
            Align::Right => x - approximate_width(text, size),
        };
        let font = if bold { "F2" } else { "F1" };
        self.content.push_str(&format!(
            "BT /{font} {size} Tf {x:.2} {:.2} Td ({}) Tj ET\n",
            PAGE_HEIGHT - y,
            escape(text)
        ));
        self
    }

    pub fn rule(&mut self, x1: f32, y: f32, x2: f32) -> &mut Self {
        let y = PAGE_HEIGHT - y;
        self.content
            .push_str(&format!("0.5 w {x1:.2} {y:.2} m {x2:.2} {y:.2} l S\n"));
        self
    }

    pub fn width() -> f32 {
        PAGE_WIDTH
    }
}

/// Assembles the pages into a PDF file.
pub fn render(pages: &[Page]) -> Vec<u8> {
    let mut objects: Vec<String> = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        String::new(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".into(),
    ];

    let mut kids = Vec::new();
    for page in pages {
        let content_id = objects.len() + 1;
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}endstream",
            page.content.len(),
            page.content
        ));
        let page_id = objects.len() + 1;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>"
        ));
        kids.push(format!("{page_id} 0 R"));
    }
    objects[1] = format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), pages.len());

    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", index + 1).as_bytes());
    }

    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes());
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    out
}

fn escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '(' | ')' | '\\' => format!("\\{c}"),
            c if c.is_ascii() && !c.is_control() => c.to_string(),
            _ => "?".into(),
        })
        .collect()
}

fn approximate_width(text: &str, size: f32) -> f32 {
    text.chars()
        .map(|c| match c {
            '0'..='9' | ' ' => 0.556,
            ',' | '.' => 0.278,
            'A'..='Z' => 0.667,
            _ => 0.5,
        })
        .sum::<f32>()
        * size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_well_formed_file() {
        let mut page = Page::new();
        page.text(40.0, 40.0, 12.0, true, "Payslip (Nov 2026)")
            .rule(40.0, 50.0, 555.0);
        let pdf = render(&[page]);
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.contains("(Payslip \\(Nov 2026\\)) Tj"));
        assert!(text.trim_end().ends_with("%%EOF"));
    }
}
