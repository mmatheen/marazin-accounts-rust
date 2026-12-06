use std::collections::{BTreeMap, BTreeSet};

use laravel::db::{self, values};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::{Date, Time};

use crate::models::User;
use crate::models::payroll::{
    ApprovalStatus, AttendanceDay, AttendanceImport, AttendancePunch, DayStatus, Employee, LeaveRequest,
};
use crate::support::payroll::dates::{each_day, minutes};
use crate::support::payroll::money::zero;
use crate::support::payroll::punch_file;

use super::leave::holidays_between;

/// What attendance contributes to one month's pay, before leave.
#[derive(Debug, Clone)]
pub struct Summary {
    pub absent_days: Decimal,
    pub late_minutes: Decimal,
    pub ot_hours: Decimal,
}

/// Stores the punches from a fingerprint export, maps them to employees by device user ID, and rebuilds the affected
/// employees' days. Punches already imported are skipped, so the same file can be uploaded twice.
pub async fn import(file_name: &str, contents: &str, importer: &User) -> laravel::Result<AttendanceImport> {
    let parsed = punch_file::parse(contents);
    let device_ids: BTreeSet<String> = parsed.punches.iter().map(|p| p.device_user_id.clone()).collect();
    let employees = Employee::query()
        .filter(Employee::attendance_device_user_id.is_in(device_ids.iter().cloned().collect::<Vec<_>>()))
        .get()
        .await?;
    let by_device: BTreeMap<String, &Employee> = employees
        .iter()
        .filter_map(|e| e.attendance_device_user_id.clone().map(|id| (id, e)))
        .collect();
    let unmapped: Vec<String> = device_ids
        .iter()
        .filter(|id| !by_device.contains_key(*id))
        .cloned()
        .collect();

    db::transaction(async |_| {
        let import = create!(AttendanceImport {
            file_name,
            format: "zkteco_attlog_or_csv",
            punch_count: parsed.punches.len() as i32,
            unmapped_count: unmapped.len() as i32,
            unmapped_device_ids: laravel::db::Json(unmapped.clone()),
            imported_by: importer.id,
        })
        .await?;

        let now = laravel::now();
        for chunk in parsed.punches.chunks(1_000) {
            let rows: Vec<_> = chunk
                .iter()
                .map(|punch| {
                    values! {
                        attendance_import_id: import.id,
                        device_user_id: punch.device_user_id.clone(),
                        employee_id: by_device.get(&punch.device_user_id).map(|e| e.id),
                        punched_at: punch.at,
                        created_at: now.clone(),
                        updated_at: now.clone(),
                    }
                })
                .collect();
            db::table("attendance_punches").insert_or_ignore(rows).await?;
        }

        for employee in &employees {
            let id = employee.attendance_device_user_id.as_deref();
            let dates: Vec<Date> = parsed
                .punches
                .iter()
                .filter(|p| Some(p.device_user_id.as_str()) == id)
                .map(|p| p.at.date())
                .collect();
            if let (Some(from), Some(to)) = (dates.iter().min(), dates.iter().max()) {
                rebuild(employee, *from, *to).await?;
            }
        }

        Ok(import)
    })
    .await
}

/// Works out each day from `from` to `to` from the employee's punches, shift rules, holidays and approved leave.
/// Manual entries are left alone. Absences, missed punches and late arrivals are listed as exceptions for approval
/// before payroll (spec 4.3).
pub async fn rebuild(employee: &Employee, from: Date, to: Date) -> laravel::Result<()> {
    let holidays = holidays_between(from, to).await?;
    let leave = LeaveRequest::query()
        .filter(LeaveRequest::employee_id.eq(employee.id))
        .filter(LeaveRequest::status.eq(ApprovalStatus::Approved))
        .filter(LeaveRequest::starts_on.le(to) & LeaveRequest::ends_on.ge(from))
        .get()
        .await?;
    let punches = AttendancePunch::query()
        .filter(AttendancePunch::employee_id.eq(employee.id))
        .filter(AttendancePunch::punched_at.between(from.at(0, 0, 0, 0), to.at(23, 59, 59, 0)))
        .order_by(AttendancePunch::punched_at.asc())
        .get()
        .await?;
    let manual: BTreeSet<Date> = AttendanceDay::query()
        .filter(AttendanceDay::employee_id.eq(employee.id))
        .filter(AttendanceDay::date.between(from, to))
        .filter(AttendanceDay::source.eq("manual"))
        .pluck(AttendanceDay::date)
        .await?
        .into_iter()
        .collect();

    for date in each_day(from, to).filter(|d| employee.is_employed_on(*d) && !manual.contains(d)) {
        let times: Vec<Time> = punches
            .iter()
            .filter(|p| p.punched_at.date() == date)
            .map(|p| p.punched_at.time())
            .collect();
        let on_leave = leave.iter().any(|request| request.covers(date));
        let day = classify(
            employee,
            &times,
            holidays.contains(&date),
            on_leave,
            employee.is_off_day(date),
        );
        save_day(employee.id, date, day).await?;
    }

    Ok(())
}

/// Totals for the attendance window from approved days. Days with no record are not charged: staff who do not use
/// the machine (or before the first import) are treated as present.
pub async fn summary(employee: &Employee, from: Date, to: Date) -> laravel::Result<Summary> {
    let days = AttendanceDay::query()
        .filter(AttendanceDay::employee_id.eq(employee.id))
        .filter(AttendanceDay::date.between(from, to))
        .filter(AttendanceDay::approval_status.eq(ApprovalStatus::Approved))
        .get()
        .await?;

    let half: Decimal = "0.5".parse()?;
    let mut summary = Summary {
        absent_days: zero(),
        late_minutes: zero(),
        ot_hours: zero(),
    };
    let (mut late, mut ot) = (0_i64, 0_i64);
    for day in &days {
        match day.status {
            DayStatus::Absent => summary.absent_days = summary.absent_days.clone() + Decimal::from(1),
            DayStatus::HalfDay => summary.absent_days = summary.absent_days.clone() + half.clone(),
            _ => {}
        }
        late += i64::from(day.late_minutes);
        ot += i64::from(day.ot_minutes);
    }
    summary.late_minutes = Decimal::from(late);
    summary.ot_hours = (Decimal::from(ot) / Decimal::from(60)).round(2);

    Ok(summary)
}

/// Days in the window still waiting for approval or rejected, which block a payroll calculation.
pub async fn unresolved(employee_ids: &[u64], from: Date, to: Date) -> laravel::Result<u64> {
    AttendanceDay::query()
        .filter(AttendanceDay::employee_id.is_in(employee_ids.to_vec()))
        .filter(AttendanceDay::date.between(from, to))
        .filter(AttendanceDay::approval_status.ne(ApprovalStatus::Approved))
        .count()
        .await
}

/// Marks absent days covered by newly approved leave as leave.
pub async fn apply_leave(request: &LeaveRequest) -> laravel::Result<()> {
    update!(AttendanceDay::query()
        .filter(AttendanceDay::employee_id.eq(request.employee_id))
        .filter(AttendanceDay::date.between(request.starts_on, request.ends_on))
        .filter(AttendanceDay::status.is_in([DayStatus::Absent, DayStatus::HalfDay])) {
        status: DayStatus::Leave,
        exception: None::<String>,
        approval_status: ApprovalStatus::Approved,
    })
    .await?;
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
pub struct Classified {
    pub status: DayStatus,
    pub first_in: Option<Time>,
    pub last_out: Option<Time>,
    pub late_minutes: i32,
    pub ot_minutes: i32,
    pub exception: Option<&'static str>,
}

/// GUESS(input 11): once an arrival is past the grace minutes, every minute from shift start counts as late; an
/// arrival later than `half_day_after_minutes`, or leaving that early, makes a half day with no late minutes; OT
/// counts from shift end once it reaches `ot_after_minutes`. Punches on holidays and off days are not paid as OT.
pub fn classify(employee: &Employee, punches: &[Time], is_holiday: bool, on_leave: bool, is_off: bool) -> Classified {
    let mut day = Classified {
        status: DayStatus::Present,
        first_in: punches.first().copied(),
        last_out: (punches.len() > 1).then(|| *punches.last().expect("non-empty")),
        late_minutes: 0,
        ot_minutes: 0,
        exception: None,
    };

    if is_holiday {
        day.status = DayStatus::Holiday;
        return day;
    }
    if is_off {
        day.status = DayStatus::Off;
        return day;
    }
    if on_leave {
        day.status = DayStatus::Leave;
        return day;
    }

    let (Some(first_in), Some(last_out)) = (day.first_in, day.last_out) else {
        if day.first_in.is_some() {
            day.exception = Some("missed_punch");
        } else {
            day.status = DayStatus::Absent;
            day.exception = Some("absent");
        }
        return day;
    };

    let late = minutes(first_in) - minutes(employee.shift_start);
    let early = minutes(employee.shift_end) - minutes(last_out);
    if late > employee.half_day_after_minutes || early > employee.half_day_after_minutes {
        day.status = DayStatus::HalfDay;
        day.exception = Some("half_day");
        return day;
    }
    if late > employee.grace_minutes {
        day.late_minutes = late;
        day.exception = Some("late");
    }
    let ot = minutes(last_out) - minutes(employee.shift_end);
    if ot >= employee.ot_after_minutes {
        day.ot_minutes = ot;
    }

    day
}

async fn save_day(employee_id: u64, date: Date, day: Classified) -> laravel::Result<()> {
    let approval_status = if day.exception.is_some() {
        ApprovalStatus::Pending
    } else {
        ApprovalStatus::Approved
    };
    let existing = AttendanceDay::query()
        .filter(AttendanceDay::employee_id.eq(employee_id))
        .filter(AttendanceDay::date.eq(date))
        .first()
        .await?;

    match existing {
        Some(mut existing) => {
            update!(existing {
                status: day.status,
                first_in: day.first_in,
                last_out: day.last_out,
                late_minutes: day.late_minutes,
                ot_minutes: day.ot_minutes,
                exception: day.exception.map(String::from),
                approval_status,
            })
            .await?;
        }
        None => {
            create!(AttendanceDay {
                employee_id,
                date,
                status: day.status,
                first_in: day.first_in,
                last_out: day.last_out,
                late_minutes: day.late_minutes,
                ot_minutes: day.ot_minutes,
                exception: day.exception.map(String::from),
                source: "device",
                approval_status,
            })
            .await?;
        }
    }

    Ok(())
}

/// A fingerprint ID that sent punches but belongs to no employee.
#[derive(Debug, Clone, serde::Serialize)]
pub struct UnmatchedId {
    pub device_user_id: String,
    pub punch_count: usize,
    pub first_punch: Date,
    pub last_punch: Date,
}

pub async fn unmatched_ids() -> laravel::Result<Vec<UnmatchedId>> {
    let punches = AttendancePunch::query()
        .filter(AttendancePunch::employee_id.is_null())
        .order_by(AttendancePunch::punched_at.asc())
        .get()
        .await?;
    let mut by_id: BTreeMap<String, UnmatchedId> = BTreeMap::new();
    for punch in punches {
        let date = punch.punched_at.date();
        by_id
            .entry(punch.device_user_id.clone())
            .and_modify(|id| {
                id.punch_count += 1;
                id.last_punch = date;
            })
            .or_insert(UnmatchedId {
                device_user_id: punch.device_user_id,
                punch_count: 1,
                first_punch: date,
                last_punch: date,
            });
    }
    Ok(by_id.into_values().collect())
}

/// Gives `employee` the fingerprint ID, claims the punches already imported under it and builds those days.
pub async fn link_device_id(employee: &mut Employee, device_user_id: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(employee {
            attendance_device_user_id: Some(device_user_id.to_string()),
        })
        .await?;
        let employee_id = employee.id;
        db::query!(
            "UPDATE attendance_punches SET employee_id = {employee_id}
             WHERE device_user_id = {device_user_id} AND employee_id IS NULL"
        )
        .update()
        .await?;
        let dates: Vec<Date> = AttendancePunch::query()
            .filter(AttendancePunch::employee_id.eq(employee_id))
            .get()
            .await?
            .iter()
            .map(|p| p.punched_at.date())
            .collect();
        if let (Some(from), Some(to)) = (dates.iter().min(), dates.iter().max()) {
            rebuild(employee, *from, *to).await?;
        }
        Ok(())
    })
    .await
}
