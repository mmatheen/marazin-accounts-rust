mod attendance;
mod employee;
mod leave;
mod loan;
mod run;
mod salary;
mod settings;

use laravel::prelude::*;
use serde::{Deserialize, Serialize};

pub use attendance::{AttendanceDay, AttendanceDayFactory, AttendanceImport, AttendancePunch, DayStatus};
pub use employee::{Employee, EmployeeFactory, EmployeeType, Employment, LateRule, OtRule, PayslipChannel};
pub use leave::{Holiday, HolidayKind, LeaveEntitlement, LeaveRequest, LeaveType};
pub use loan::{LoanKind, LoanRecovery, StaffLoan};
pub use run::{
    PayrollRun, PayrollRunInput, Payslip, PayslipAttendance, PayslipLeave, PayslipLine, PayslipRecovery,
    PayslipVariance, RunKind, RunStatus,
};
pub use salary::{ApitBand, ComponentKind, PayLine, SalaryComponent, SalaryRevision, StatutoryRateSet, Variability};
pub use settings::{BankFileTemplate, PayrollJournalAccount};

/// Status of a record that needs one approval before it takes effect (salary changes, leave, loans, manual attendance).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
}
