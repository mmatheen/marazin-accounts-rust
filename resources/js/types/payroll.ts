// Shapes of the payroll models as the Rust handlers serialize them. Decimals arrive as strings, dates as
// `YYYY-MM-DD` and times as `HH:MM:SS`.

export type Decimal = string;
export type ApprovalStatus = 'pending' | 'approved' | 'rejected';

export interface Person {
    id: number;
    employee_no: string;
    name: string;
}

export interface Unit {
    id: number;
    code: string;
    name: string;
}

export interface Employee {
    id: number;
    employee_no: string;
    full_name: string;
    name_with_initials: string | null;
    nic: string;
    epf_number: string | null;
    bank_name: string | null;
    bank_code: string | null;
    branch_code: string | null;
    account_number: string | null;
    email: string | null;
    whatsapp_number: string | null;
    payslip_channel: 'email' | 'whatsapp' | 'both';
    employee_type: string;
    joined_on: string;
    resigned_on: string | null;
    last_working_day: string | null;
    attendance_device_user_id: string | null;
    shift_start: string;
    shift_end: string;
    grace_minutes: number;
    half_day_after_minutes: number;
    ot_after_minutes: number;
    weekly_off_days: number[];
}

export interface PayLine {
    component: string;
    amount: Decimal;
}

export interface SalaryRevision {
    id: number;
    employment_id: number;
    effective_from: string;
    lines: PayLine[];
    reason: string;
    status: ApprovalStatus;
    rejection_reason: string | null;
}

export interface Employment {
    id: number;
    employee_id: number;
    business_unit_id: number;
    designation: string;
    department: string | null;
    location: string | null;
    starts_on: string;
    ends_on: string | null;
    late_rule: string;
    ot_rule: string;
    late_rate?: string | null;
    ot_rate?: string | null;
    hours_per_day?: string;
    no_pay_divisor?: string;
    revisions: SalaryRevision[];
}

export interface SalaryComponent {
    id: number;
    code: string;
    name: string;
    kind: 'earning' | 'deduction';
    variability: 'fixed' | 'variable';
    is_active: boolean;
}

export interface LeaveBalance {
    leave_type: string;
    name: string;
    entitlement: Decimal;
    taken: Decimal;
    available: Decimal;
}

export interface LeaveType {
    id: number;
    code: string;
    name: string;
    is_paid: boolean;
    default_days: Decimal;
}

export interface LeaveRequest {
    id: number;
    employee_id: number;
    leave_type_id: number;
    starts_on: string;
    ends_on: string;
    days: Decimal;
    reason: string;
    status: ApprovalStatus;
    rejection_reason: string | null;
}

export interface StaffLoan {
    id: number;
    employee_id: number;
    business_unit_id: number;
    kind: 'loan' | 'advance';
    amount: Decimal;
    instalment: Decimal;
    balance: Decimal;
    recover_from: string;
    settle_in_full: boolean;
    reason: string;
    status: ApprovalStatus;
    paid_out_on: string | null;
}

export type DayStatus = 'present' | 'half_day' | 'absent' | 'leave' | 'holiday' | 'off';

export interface AttendanceDay {
    id: number;
    employee_id: number;
    date: string;
    status: DayStatus;
    first_in: string | null;
    last_out: string | null;
    late_minutes: number;
    ot_minutes: number;
    exception: string | null;
    source: string;
    approval_status: ApprovalStatus;
    reason: string | null;
    approval_request_id: number | null;
    rejection_reason: string | null;
}

/** A fingerprint ID whose punches belong to no employee yet. */
export interface UnmatchedDeviceId {
    device_user_id: string;
    punch_count: number;
    first_punch: string;
    last_punch: string;
}

export interface AttendanceImport {
    id: number;
    file_name: string;
    format: string;
    punch_count: number;
    unmapped_count: number;
    unmapped_device_ids: string[];
    created_at: string | null;
}

export type RunKind = 'regular' | 'bonus' | 'arrears' | 'final_settlement' | 'correction';
export type RunStatus = 'draft' | 'calculated' | 'pending_approval' | 'approved' | 'rejected' | 'locked';

export interface PayrollRun {
    id: number;
    business_unit_id: number;
    period: string;
    kind: RunKind;
    employee_id: number | null;
    corrects_run_id: number | null;
    attendance_from: string;
    attendance_to: string;
    pay_date: string;
    status: RunStatus;
    notes: string | null;
    headcount: number;
    gross_earnings: Decimal;
    total_deductions: Decimal;
    net_pay: Decimal;
    epf_employee: Decimal;
    epf_employer: Decimal;
    etf: Decimal;
    apit: Decimal;
    employer_cost: Decimal;
}

export interface PayslipLine {
    code: string;
    name: string;
    amount: Decimal;
}

export interface PayslipVariance {
    field: string;
    previous: Decimal;
    current: Decimal;
    change: Decimal;
    outlier: boolean;
}

export interface Payslip {
    id: number;
    employee_id: number;
    business_unit_id: number;
    earnings: PayslipLine[];
    deductions: PayslipLine[];
    gross_earnings: Decimal;
    no_pay_days: Decimal;
    epf_employee: Decimal;
    apit: Decimal;
    epf_employer: Decimal;
    etf: Decimal;
    total_deductions: Decimal;
    net_pay: Decimal;
    variance: PayslipVariance[];
    warnings: string[];
    delivery_status: string;
}

export interface RunInput {
    id: number;
    employee_id: number;
    component_code: string;
    amount: Decimal;
    note: string | null;
}

export type PayrollApprovalType =
    | 'payroll_run'
    | 'salary_change'
    | 'loan_or_advance'
    | 'leave_request'
    | 'attendance_correction';

/** Who approves one kind of payroll request: `roles` always, or `above_roles` from `threshold` up. */
export interface ApprovalChain {
    transaction_type: PayrollApprovalType;
    roles: number[];
    threshold: string | null;
    above_roles: number[];
}

export interface RoleOption {
    id: number;
    name: string;
}

export interface PayPolicy {
    multi_unit_policy: string;
    variance_threshold: number;
    loan_max_basic_multiple: number;
    loan_max_instalments: number;
    gratuity_min_years: number;
}

export interface ApitCheckBand {
    from: string;
    to: string | null;
    rate: string;
    taxed: string;
    tax: string;
}

export interface ApitCheck {
    rates: string;
    monthly_taxable: string;
    annual_taxable: string;
    annual_tax: string;
    monthly_apit: string;
    bands: ApitCheckBand[];
    epf_base: string;
    epf_employee: string;
    epf_employer: string;
    etf: string;
}

export interface StatutoryRateSet {
    id: number;
    effective_from: string;
    label: string;
    epf_employee: string;
    epf_employer: string;
    etf_employer: string;
    apit_bands: { up_to: string | null; rate: string }[];
    rounding: string;
}
