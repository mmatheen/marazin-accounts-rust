//! A report is a titled table. Every report in the system builds one of these and
//! gets PDF and Excel exports from the same data (spec 7.3).

mod pdf;
mod xlsx;

use laravel::http::Download;
use laravel::numeric::Decimal;
use laravel::prelude::{Enum, IntoResponse, Json, Response};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub title: String,
    pub details: Vec<String>,
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Column {
    pub heading: String,
    pub numeric: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub style: RowStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RowStyle {
    Normal,
    Section,
    Total,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Cell {
    Empty,
    Text(String),
    Money(Decimal),
    Count(Decimal),
    Percent(Decimal),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    #[default]
    Pdf,
    Xlsx,
    Json,
}

impl Report {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            details: Vec::new(),
            columns: Vec::new(),
            rows: Vec::new(),
        }
    }

    pub fn detail(mut self, line: impl Into<String>) -> Self {
        self.details.push(line.into());
        self
    }

    pub fn text_column(mut self, heading: impl Into<String>) -> Self {
        self.columns.push(Column {
            heading: heading.into(),
            numeric: false,
        });
        self
    }

    pub fn number_column(mut self, heading: impl Into<String>) -> Self {
        self.columns.push(Column {
            heading: heading.into(),
            numeric: true,
        });
        self
    }

    pub fn row(&mut self, cells: impl IntoIterator<Item = Cell>) {
        self.push(cells, RowStyle::Normal);
    }

    pub fn section(&mut self, heading: impl Into<String>) {
        self.push([Cell::Text(heading.into())], RowStyle::Section);
    }

    pub fn total(&mut self, cells: impl IntoIterator<Item = Cell>) {
        self.push(cells, RowStyle::Total);
    }

    fn push(&mut self, cells: impl IntoIterator<Item = Cell>, style: RowStyle) {
        let mut cells: Vec<Cell> = cells.into_iter().collect();
        cells.resize(self.columns.len().max(cells.len()), Cell::Empty);
        self.rows.push(Row { cells, style });
    }

    pub fn to_pdf(&self) -> Vec<u8> {
        pdf::render(self)
    }

    pub fn to_xlsx(&self) -> laravel::Result<Vec<u8>> {
        xlsx::render(self)
    }

    /// The report as a file, or as JSON for screens that draw it themselves.
    pub fn respond(&self, name: &str, format: Format) -> laravel::Result<Response> {
        Ok(match format {
            Format::Pdf => Download::new(format!("{name}.pdf"), self.to_pdf()).into_response(),
            Format::Xlsx => Download::new(format!("{name}.xlsx"), self.to_xlsx()?).into_response(),
            Format::Json => Json(self).into_response(),
        })
    }
}

impl Cell {
    pub fn text(value: impl Into<String>) -> Self {
        Cell::Text(value.into())
    }

    pub fn money(value: impl Into<Option<Decimal>>) -> Self {
        value.into().map_or(Cell::Empty, Cell::Money)
    }

    /// How the cell reads on paper: money with thousands separators and two decimals.
    pub fn display(&self) -> String {
        match self {
            Cell::Empty => String::new(),
            Cell::Text(text) => text.clone(),
            Cell::Money(amount) => group_thousands(&amount.round(2).with_scale(2).to_string()),
            Cell::Count(count) => group_thousands(&count.to_string()),
            Cell::Percent(percent) => format!("{}%", percent.round(1).with_scale(1)),
        }
    }
}

fn group_thousands(number: &str) -> String {
    let (sign, unsigned) = number.strip_prefix('-').map_or(("", number), |rest| ("-", rest));
    let (whole, fraction) = unsigned.split_once('.').map_or((unsigned, None), |(w, f)| (w, Some(f)));

    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }

    match fraction {
        Some(fraction) => format!("{sign}{grouped}.{fraction}"),
        None => format!("{sign}{grouped}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(value: &str) -> Decimal {
        value.parse().unwrap()
    }

    #[test]
    fn money_reads_with_separators_and_cents() {
        assert_eq!(Cell::Money(d("1234567.5")).display(), "1,234,567.50");
        assert_eq!(Cell::Money(d("-950")).display(), "-950.00");
        assert_eq!(Cell::Percent(d("12.345")).display(), "12.3%");
    }

    #[test]
    fn short_rows_are_padded_to_the_column_count() {
        let mut report = Report::new("Test").text_column("A").number_column("B");
        report.section("Heading");

        assert_eq!(report.rows[0].cells, vec![Cell::text("Heading"), Cell::Empty]);
    }

    #[test]
    fn both_exports_produce_files() {
        let mut report = Report::new("Test")
            .detail("November 2026")
            .text_column("Item")
            .number_column("Amount");
        report.row([Cell::text("Fees"), Cell::Money(d("1500"))]);
        report.total([Cell::text("Total"), Cell::Money(d("1500"))]);

        assert!(report.to_pdf().starts_with(b"%PDF-"));
        assert!(report.to_xlsx().unwrap().starts_with(b"PK"));
    }
}
