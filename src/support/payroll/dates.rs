use laravel::time::civil::{self, Date, Time};

/// Every date from `from` to `to`, inclusive.
pub fn each_day(from: Date, to: Date) -> impl Iterator<Item = Date> {
    std::iter::successors(Some(from), move |day| day.tomorrow().ok().filter(|next| *next <= to))
        .take_while(move |day| *day <= to)
}

pub fn month_start(year: i16, month: i8) -> Option<Date> {
    civil::Date::new(year, month, 1).ok()
}

pub fn month_end(period: Date) -> Date {
    period.last_of_month()
}

pub fn minutes(time: Time) -> i32 {
    i32::from(time.hour()) * 60 + i32::from(time.minute())
}

/// Whole years from `from` to `to`, counting `to` as a day worked.
pub fn completed_years(from: Date, to: Date) -> i32 {
    let end = to.tomorrow().unwrap_or(to);
    let mut years = i32::from(end.year()) - i32::from(from.year());
    if (end.month(), end.day()) < (from.month(), from.day()) {
        years -= 1;
    }
    years.max(0)
}

/// The Sri Lankan year of assessment (April to March) that `date` falls in, by its starting year.
pub fn tax_year_start(date: Date) -> i16 {
    if date.month() >= 4 {
        date.year()
    } else {
        date.year() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::time::civil::date;

    #[test]
    fn walks_each_day_inclusive() {
        let days: Vec<_> = each_day(date(2026, 2, 27), date(2026, 3, 2)).collect();
        assert_eq!(
            days,
            vec![date(2026, 2, 27), date(2026, 2, 28), date(2026, 3, 1), date(2026, 3, 2)]
        );
    }

    #[test]
    fn tax_year_starts_in_april() {
        assert_eq!(tax_year_start(date(2027, 3, 31)), 2026);
        assert_eq!(tax_year_start(date(2027, 4, 1)), 2027);
    }
}
