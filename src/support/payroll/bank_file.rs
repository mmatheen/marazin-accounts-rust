//! Bank bulk-transfer files from a per-bank template (spec 4.6). Placeholders in braces are replaced per payslip:
//! `{name}`, `{account_number}`, `{bank_code}`, `{branch_code}`, `{amount}` (1234.50), `{amount_cents}` (123450),
//! `{reference}`, `{employee_no}`, `{pay_date}` (YYYY-MM-DD) and `{pay_date_compact}` (YYYYMMDD). The header and
//! footer may also use `{count}`, `{total}` and `{total_cents}`.

use std::collections::BTreeMap;

pub struct Transfer {
    pub name: String,
    pub employee_no: String,
    pub account_number: String,
    pub bank_code: String,
    pub branch_code: String,
    pub amount_cents: i64,
}

pub struct Layout<'a> {
    pub header: Option<&'a str>,
    pub row: &'a str,
    pub footer: Option<&'a str>,
}

pub fn render(layout: &Layout<'_>, transfers: &[Transfer], reference: &str, pay_date: &str) -> String {
    let total_cents: i64 = transfers.iter().map(|t| t.amount_cents).sum();
    let mut totals = BTreeMap::new();
    totals.insert("count", transfers.len().to_string());
    totals.insert("total", rupees(total_cents));
    totals.insert("total_cents", total_cents.to_string());
    totals.insert("reference", reference.to_owned());
    totals.insert("pay_date", pay_date.to_owned());
    totals.insert("pay_date_compact", pay_date.replace('-', ""));

    let mut lines = Vec::new();
    if let Some(header) = layout.header {
        lines.push(fill(header, &totals));
    }
    for transfer in transfers {
        let mut values = totals.clone();
        values.insert("name", transfer.name.clone());
        values.insert("employee_no", transfer.employee_no.clone());
        values.insert("account_number", transfer.account_number.clone());
        values.insert("bank_code", transfer.bank_code.clone());
        values.insert("branch_code", transfer.branch_code.clone());
        values.insert("amount", rupees(transfer.amount_cents));
        values.insert("amount_cents", transfer.amount_cents.to_string());
        lines.push(fill(layout.row, &values));
    }
    if let Some(footer) = layout.footer {
        lines.push(fill(footer, &totals));
    }

    lines.join("\r\n") + "\r\n"
}

fn fill(template: &str, values: &BTreeMap<&str, String>) -> String {
    let mut out = template.to_owned();
    for (key, value) in values {
        out = out.replace(&format!("{{{key}}}"), value);
    }
    out
}

fn rupees(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_rows_header_and_footer() {
        let layout = Layout {
            header: Some("H,{count},{total}"),
            row: "{account_number},{amount_cents},{name}",
            footer: Some("T,{total_cents}"),
        };
        let transfers = vec![
            Transfer {
                name: "A".into(),
                employee_no: "1".into(),
                account_number: "111".into(),
                bank_code: "7056".into(),
                branch_code: "001".into(),
                amount_cents: 12_345_050,
            },
            Transfer {
                name: "B".into(),
                employee_no: "2".into(),
                account_number: "222".into(),
                bank_code: "7010".into(),
                branch_code: "002".into(),
                amount_cents: 5_000_000,
            },
        ];
        let file = render(&layout, &transfers, "PAY-1", "2026-11-28");
        assert_eq!(
            file,
            "H,2,173450.50\r\n111,12345050,A\r\n222,5000000,B\r\nT,17345050\r\n"
        );
    }
}
