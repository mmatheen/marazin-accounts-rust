use rust_xlsxwriter::{Format, FormatBorder, Workbook};

use super::{Cell, Report, RowStyle};

pub fn render(report: &Report) -> laravel::Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name(sheet_name(&report.title)).map_err(failed)?;

    let title = Format::new().set_bold().set_font_size(14);
    let heading = Format::new().set_bold().set_border_bottom(FormatBorder::Thin);
    let bold = Format::new().set_bold();
    let money = Format::new().set_num_format("#,##0.00");
    let percent = Format::new().set_num_format("0.0\"%\"");
    let count = Format::new().set_num_format("#,##0");

    let mut row = 0;
    sheet
        .write_string_with_format(row, 0, &report.title, &title)
        .map_err(failed)?;
    for line in &report.details {
        row += 1;
        sheet.write_string(row, 0, line).map_err(failed)?;
    }

    row += 2;
    for (column, heading_text) in report.columns.iter().enumerate() {
        sheet
            .write_string_with_format(row, column as u16, &heading_text.heading, &heading)
            .map_err(failed)?;
    }
    sheet.set_freeze_panes(row + 1, 0).map_err(failed)?;

    for line in &report.rows {
        row += 1;
        let emphasis = line.style != RowStyle::Normal;

        for (column, cell) in line.cells.iter().enumerate() {
            let column = column as u16;
            let number_format = match cell {
                Cell::Money(_) => &money,
                Cell::Percent(_) => &percent,
                _ => &count,
            };
            let format = if emphasis {
                &number_format.clone().set_bold()
            } else {
                number_format
            };

            match cell {
                Cell::Empty => {}
                Cell::Text(text) if emphasis => {
                    sheet
                        .write_string_with_format(row, column, text, &bold)
                        .map_err(failed)?;
                }
                Cell::Text(text) => {
                    sheet.write_string(row, column, text).map_err(failed)?;
                }
                Cell::Money(value) | Cell::Count(value) | Cell::Percent(value) => {
                    let value = value.to_f64().unwrap_or_default();
                    sheet
                        .write_number_with_format(row, column, value, format)
                        .map_err(failed)?;
                }
            }
        }
    }

    sheet.autofit();

    workbook.save_to_buffer().map_err(failed)
}

/// Excel sheet names are at most 31 characters and may not contain []:*?/\ ...
fn sheet_name(title: &str) -> String {
    title.chars().filter(|c| !"[]:*?/\\".contains(*c)).take(31).collect()
}

fn failed(error: rust_xlsxwriter::XlsxError) -> laravel::Error {
    laravel::Error::msg(format!("could not build the Excel file: {error}"))
}
