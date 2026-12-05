//! A plain tabular PDF written with the 14 standard fonts, so nothing has to be
//! embedded. Those fonts only cover Latin-1; Sinhala or Tamil text needs an
//! embedded font later...

use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};

use super::{Report, RowStyle};

const MARGIN: f32 = 36.0;
const BODY_SIZE: f32 = 8.5;
const ROW_HEIGHT: f32 = 14.0;
const CELL_PADDING: f32 = 4.0;

pub fn render(report: &Report) -> Vec<u8> {
    let (width, height) = page_size(report);
    let widths = column_widths(report, width - 2.0 * MARGIN);
    let pages = paginate(report, height);

    let catalog = Ref::new(1);
    let tree = Ref::new(2);
    let regular = Ref::new(3);
    let bold = Ref::new(4);
    let page_ids: Vec<Ref> = (0..pages.len()).map(|i| Ref::new(5 + 2 * i as i32)).collect();

    let mut pdf = Pdf::new();
    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree).kids(page_ids.iter().copied()).count(pages.len() as i32);
    pdf.type1_font(regular)
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(bold)
        .base_font(Name(b"Helvetica-Bold"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));

    for (index, rows) in pages.iter().enumerate() {
        let page_id = page_ids[index];
        let content_id = Ref::new(page_id.get() + 1);

        let mut page = pdf.page(page_id);
        page.parent(tree)
            .media_box(Rect::new(0.0, 0.0, width, height))
            .contents(content_id);
        page.resources()
            .fonts()
            .pair(Name(b"F1"), regular)
            .pair(Name(b"F2"), bold);
        page.finish();

        let mut content = Content::new();
        let mut y = height - MARGIN;

        if index == 0 {
            text(&mut content, true, 14.0, MARGIN, y - 14.0, &report.title);
            y -= 22.0;
            for line in &report.details {
                text(&mut content, false, 9.0, MARGIN, y - 9.0, line);
                y -= 12.0;
            }
            y -= 6.0;
        }

        y = header(&mut content, report, &widths, y);
        for &row_index in rows {
            y = row(&mut content, report, row_index, &widths, y);
        }

        let footer = format!("Page {} of {}", index + 1, pages.len());
        text(
            &mut content,
            false,
            7.5,
            width - MARGIN - measure(&footer, 7.5),
            MARGIN / 2.0,
            &footer,
        );

        pdf.stream(content_id, &content.finish());
    }

    pdf.finish()
}

fn page_size(report: &Report) -> (f32, f32) {
    if report.columns.len() > 5 {
        (842.0, 595.0)
    } else {
        (595.0, 842.0)
    }
}

fn column_widths(report: &Report, available: f32) -> Vec<f32> {
    let mut widths: Vec<f32> = report
        .columns
        .iter()
        .enumerate()
        .map(|(column, heading)| {
            let longest = report
                .rows
                .iter()
                .filter(|row| row.style != RowStyle::Section)
                .filter_map(|row| row.cells.get(column))
                .map(|cell| measure(&cell.display(), BODY_SIZE))
                .fold(measure(&heading.heading, BODY_SIZE), f32::max);
            longest + 2.0 * CELL_PADDING
        })
        .collect();

    let scale = available / widths.iter().sum::<f32>();
    widths.iter_mut().for_each(|width| *width *= scale);
    widths
}

/// Splits row indexes into pages, leaving room for the title block on page one.
fn paginate(report: &Report, height: f32) -> Vec<Vec<usize>> {
    let title_block = 28.0 + 12.0 * report.details.len() as f32;
    let usable = height - 2.0 * MARGIN - ROW_HEIGHT;

    let mut pages = vec![Vec::new()];
    let mut room = usable - title_block;
    for index in 0..report.rows.len() {
        if room < ROW_HEIGHT {
            pages.push(Vec::new());
            room = usable;
        }
        pages.last_mut().expect("there is always a page").push(index);
        room -= ROW_HEIGHT;
    }
    pages
}

fn header(content: &mut Content, report: &Report, widths: &[f32], y: f32) -> f32 {
    let mut x = MARGIN;
    for (column, width) in report.columns.iter().zip(widths) {
        cell(content, true, &column.heading, column.numeric, x, y, *width);
        x += width;
    }
    rule(content, MARGIN, x, y - ROW_HEIGHT, 0.8);
    y - ROW_HEIGHT
}

fn row(content: &mut Content, report: &Report, index: usize, widths: &[f32], y: f32) -> f32 {
    let row = &report.rows[index];
    let emphasis = row.style != RowStyle::Normal;
    let right = MARGIN + widths.iter().sum::<f32>();

    if row.style == RowStyle::Section {
        text(
            content,
            true,
            BODY_SIZE,
            MARGIN + CELL_PADDING,
            y - ROW_HEIGHT + 4.0,
            &row.cells[0].display(),
        );
        return y - ROW_HEIGHT;
    }

    if row.style == RowStyle::Total {
        rule(content, MARGIN, right, y, 0.5);
    }

    let mut x = MARGIN;
    for ((value, column), width) in row.cells.iter().zip(&report.columns).zip(widths) {
        cell(content, emphasis, &value.display(), column.numeric, x, y, *width);
        x += width;
    }
    y - ROW_HEIGHT
}

fn cell(content: &mut Content, bold: bool, value: &str, numeric: bool, x: f32, y: f32, width: f32) {
    let value = fit(value, width - 2.0 * CELL_PADDING);
    let left = if numeric {
        x + width - CELL_PADDING - measure(&value, BODY_SIZE)
    } else {
        x + CELL_PADDING
    };
    text(content, bold, BODY_SIZE, left, y - ROW_HEIGHT + 4.0, &value);
}

fn text(content: &mut Content, bold: bool, size: f32, x: f32, y: f32, value: &str) {
    let font = if bold { Name(b"F2") } else { Name(b"F1") };
    content
        .begin_text()
        .set_font(font, size)
        .next_line(x, y)
        .show(Str(&latin1(value)))
        .end_text();
}

fn rule(content: &mut Content, from: f32, to: f32, y: f32, weight: f32) {
    content.set_line_width(weight).move_to(from, y).line_to(to, y).stroke();
}

fn fit(value: &str, width: f32) -> String {
    if measure(value, BODY_SIZE) <= width {
        return value.to_string();
    }

    let mut shortened: String = value.to_string();
    while !shortened.is_empty() && measure(&format!("{shortened}..."), BODY_SIZE) > width {
        shortened.pop();
    }
    format!("{shortened}...")
}

/// Encodes text as WinAnsi, the standard fonts' encoding: Latin-1 plus common punctuation.
fn latin1(value: &str) -> Vec<u8> {
    value
        .chars()
        .map(|c| match c {
            '€' => 0x80,
            '…' => 0x85,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            c => u8::try_from(u32::from(c))
                .ok()
                .filter(|byte| !(0x80..0xA0).contains(byte))
                .unwrap_or(b'?'),
        })
        .collect()
}

/// Text width in points, from Helvetica's character widths (per 1000 em)...
fn measure(value: &str, size: f32) -> f32 {
    value.chars().map(|c| f32::from(glyph_width(c))).sum::<f32>() * size / 1000.0
}

fn glyph_width(c: char) -> u16 {
    const WIDTHS: [u16; 95] = [
        278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556,
        556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667,
        556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556,
        556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722,
        500, 500, 500, 334, 260, 334, 584,
    ];

    match c as u32 {
        code @ 32..=126 => WIDTHS[(code - 32) as usize],
        _ => 556,
    }
}
