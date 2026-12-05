//! Reading the fingerprint machine's USB export (spec 4.3).
//!
//! GUESS(input 7): the machine's brand and file are not known yet. Most machines sold locally are ZKTeco-compatible,
//! whose USB export (`*_attlog.dat`) has one punch per line: the device user ID, then the date and time, then status
//! columns, separated by tabs or spaces. A plain CSV of `user_id,date time` is read too. Add a format here when the
//! real sample arrives.

use laravel::time::civil::{Date, DateTime, Time};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Punch {
    pub device_user_id: String,
    pub at: DateTime,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ParsedPunches {
    pub punches: Vec<Punch>,
    /// 1-based line numbers that could not be read.
    pub skipped_lines: Vec<usize>,
}

pub fn parse(contents: &str) -> ParsedPunches {
    let mut parsed = ParsedPunches::default();

    for (index, line) in contents.lines().enumerate() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        match parse_line(line) {
            Some(punch) => parsed.punches.push(punch),
            None if index == 0 => {}
            None => parsed.skipped_lines.push(index + 1),
        }
    }

    parsed
        .punches
        .sort_by(|a, b| (&a.device_user_id, a.at).cmp(&(&b.device_user_id, b.at)));
    parsed.punches.dedup();
    parsed
}

fn parse_line(line: &str) -> Option<Punch> {
    let fields: Vec<&str> = line
        .split([',', '\t', ';', ' '])
        .map(|field| field.trim().trim_matches('"'))
        .filter(|field| !field.is_empty())
        .collect();

    let (id, rest) = fields.split_first()?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }

    let date: Date = parse_date(rest.first()?)?;
    let time: Time = parse_time(rest.get(1)?)?;

    Some(Punch {
        device_user_id: (*id).to_owned(),
        at: date.to_datetime(time),
    })
}

fn parse_date(text: &str) -> Option<Date> {
    if let Ok(date) = text.parse::<Date>() {
        return Some(date);
    }
    let parts: Vec<&str> = text.split(['/', '-', '.']).collect();
    let [day, month, year] = parts.as_slice() else {
        return None;
    };
    Date::new(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?).ok()
}

fn parse_time(text: &str) -> Option<Time> {
    let mut parts = text.split(':').map(|part| part.parse::<i8>().ok());
    let hour = parts.next()??;
    let minute = parts.next()??;
    let second = parts.next().flatten().unwrap_or(0);
    Time::new(hour, minute, second, 0).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::time::civil::date;

    #[test]
    fn reads_zkteco_attlog_lines() {
        let file = "        1\t2026-11-02 08:21:05\t1\t0\t1\t0\n       12\t2026-11-02 17:05:44\t1\t1\t1\t0\n";
        let parsed = parse(file);
        assert_eq!(parsed.punches.len(), 2);
        assert_eq!(parsed.punches[0].device_user_id, "1");
        assert_eq!(parsed.punches[0].at, date(2026, 11, 2).at(8, 21, 5, 0));
        assert!(parsed.skipped_lines.is_empty());
    }

    #[test]
    fn reads_csv_with_a_header_and_day_first_dates() {
        let parsed = parse("User ID,Time\n7,02/11/2026 08:30\n7,02/11/2026 08:30\nnot a punch\n");
        assert_eq!(
            parsed.punches,
            vec![Punch {
                device_user_id: "7".into(),
                at: date(2026, 11, 2).at(8, 30, 0, 0)
            }]
        );
        assert_eq!(parsed.skipped_lines, vec![4]);
    }
}
