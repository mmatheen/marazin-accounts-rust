use laravel::numeric::Decimal;

/// The engine uses `rust_decimal`; the database layer uses Laravel's `Decimal`. Both round-trip exactly through text.
pub fn to_engine(amount: &Decimal) -> rust_decimal::Decimal {
    amount
        .to_string()
        .parse()
        .expect("a stored decimal fits the engine's decimal")
}

pub fn from_engine(amount: rust_decimal::Decimal) -> Decimal {
    amount
        .normalize()
        .to_string()
        .parse()
        .expect("an engine decimal parses")
}

pub fn zero() -> Decimal {
    Decimal::from(0)
}

pub fn round2(amount: &Decimal) -> Decimal {
    amount.round(2).with_scale(2)
}

/// `12345.6` as `12,345.60`, for payslips.
pub fn format(amount: &Decimal) -> String {
    let text = round2(amount).to_string();
    let (sign, digits) = text.strip_prefix('-').map_or(("", text.as_str()), |rest| ("-", rest));
    let (whole, cents) = digits.split_once('.').unwrap_or((digits, "00"));

    let mut grouped = String::new();
    for (index, ch) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }

    format!("{sign}{grouped}.{cents}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_both_ways_exactly() {
        let amount: Decimal = "18571.43".parse().unwrap();
        assert_eq!(from_engine(to_engine(&amount)), amount);
    }

    #[test]
    fn formats_with_thousands_separators() {
        assert_eq!(format(&"1234567.5".parse().unwrap()), "1,234,567.50");
        assert_eq!(format(&"-950".parse().unwrap()), "-950.00");
        assert_eq!(format(&"0".parse().unwrap()), "0.00");
    }
}
