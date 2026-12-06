// Shapes of the Academy models as the Rust handlers serialize them. Money is whole cents, dates are
// `YYYY-MM-DD` and timestamps ISO 8601.

export type ApprovalStatus = 'pending' | 'approved' | 'rejected' | 'cancelled';
export type EnrolmentStatus = 'active' | 'dropped' | 'transferred' | 'completed';
export type InstallmentStatus = 'scheduled' | 'due' | 'paid' | 'uncollectable';
export type PaymentMethod =
    | 'payhere'
    | 'cash'
    | 'bank_transfer'
    | 'card'
    | 'cheque'
    | 'instalment_provider'
    | 'student_credit';
export type FeeKind = 'course' | 'registration' | 'exam' | 'certificate' | 'materials';
export type DiscountKind =
    | 'early_bird'
    | 'scholarship'
    | 'sibling'
    | 'referral'
    | 'consultation_credit'
    | 'management'
    | 'batch_transfer';
export type PaymentModel = 'revenue_share' | 'fixed' | 'hourly' | 'per_head';
export type PayoutTiming = 'monthly' | 'batch_end' | 'on_collection';

export interface Choice {
    id: number;
    name: string;
}

export interface BatchChoice {
    id: number;
    code: string;
    course_id: number;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    links: { url: string | null; label: string; active: boolean }[];
}

export interface Student {
    id: number;
    student_no: string;
    name: string;
    phone: string | null;
    email: string | null;
    nic: string | null;
    email_receipts: boolean;
    ims_id: string | null;
}

export interface CourseFee {
    kind: FeeKind;
    label: string;
    amount_cents: number;
    pass_through: boolean;
}

export interface PlanStep {
    amount_cents: number;
    months_after_start: number;
}

export interface Course {
    id: number;
    code: string;
    name: string;
    duration_months: number;
    fees: CourseFee[];
    default_plan: PlanStep[];
    active: boolean;
}

export interface Batch {
    id: number;
    course_id: number;
    code: string;
    location_id: number;
    starts_on: string;
    ends_on: string;
    revenue_months: number;
}

export interface Enrolment {
    id: number;
    student_id: number;
    batch_id: number;
    sales_agent_id: number | null;
    enrolled_on: string;
    status: EnrolmentStatus;
    dropped_on: string | null;
    drop_reason: string | null;
    uncollectable_cents: number;
    transferred_from_id: number | null;
}

export interface Invoice {
    id: number;
    enrolment_id: number;
    number: string;
    issued_on: string;
    lines: CourseFee[];
    gross_cents: number;
    discount_cents: number;
    pass_through_cents: number;
    revenue_cents: number;
    revenue_billed_cents: number;
    revenue_recognised_cents: number;
}

export interface Installment {
    id: number;
    sequence: number;
    due_on: string;
    amount_cents: number;
    paid_cents: number;
    status: InstallmentStatus;
    posted_on: string | null;
}

export interface Payment {
    id: number;
    number: string;
    student_id: number;
    enrolment_id: number;
    received_on: string;
    amount_cents: number;
    pass_through_cents: number;
    credit_cents: number;
    method: PaymentMethod;
    reference: string | null;
    custody_status: 'with_admin' | 'handed_over' | 'deposited' | null;
}

export interface Discount {
    id: number;
    enrolment_id: number;
    kind: DiscountKind;
    description: string;
    amount_cents: number;
    approval_status: ApprovalStatus;
    applied_at: string | null;
}

export interface Refund {
    id: number;
    enrolment_id: number;
    amount_cents: number;
    admin_deduction_cents: number;
    settlement: 'cash' | 'student_credit';
    reason: string;
    approval_status: ApprovalStatus;
    borne_by: 'mentor' | 'company' | null;
    credit_note_number: string | null;
    settled_on: string | null;
    paid_in_cash: boolean;
    paid_from_bank_account_id: number | null;
    created_at: string;
}

export interface EnrolmentAccount {
    enrolment: Enrolment;
    invoice: Invoice;
    installments: Installment[];
    payments: Payment[];
    discounts: Discount[];
    refunds: Refund[];
    balance_cents: number;
}

export interface CashHandover {
    id: number;
    handed_over_by: number;
    received_by: number;
    amount_cents: number;
    acknowledged_at: string | null;
    bank_account_id: number | null;
    deposited_on: string | null;
    deposit_reference: string | null;
    created_at: string;
}

export interface Mentor {
    id: number;
    name: string;
    kind: 'staff' | 'contract';
    employee_id: number | null;
    phone: string | null;
    bank_account_no: string | null;
    active: boolean;
}

export interface MentorAssignment {
    id: number;
    batch_id: number;
    mentor_id: number;
    model: PaymentModel;
    rate_bps: number;
    amount_cents: number;
    sessions_from: number | null;
    sessions_to: number | null;
    timing: PayoutTiming;
}

export interface MentorTimesheet {
    id: number;
    mentor_assignment_id: number;
    worked_on: string;
    minutes: number;
    notes: string | null;
    approval_status: ApprovalStatus;
}

export interface MentorPayout {
    id: number;
    mentor_assignment_id: number;
    through_on: string;
    channel: 'payroll' | 'payout';
    earned_to_date_cents: number;
    previously_paid_cents: number;
    gross_cents: number;
    refunds_deducted_cents: number;
    amount_cents: number;
    approval_status: ApprovalStatus;
    paid_on: string | null;
}

export interface SalesAgent {
    id: number;
    name: string;
    user_id: number | null;
    employee_id: number | null;
    active: boolean;
}

export interface SalesTarget {
    id: number;
    sales_agent_id: number;
    starts_on: string;
    ends_on: string;
    target_cents: number;
    base_rate_bps: number;
    bonus_rate_bps: number;
}

export interface CommissionPayout {
    id: number;
    sales_target_id: number;
    collected_cents: number;
    refunds_cents: number;
    achievement_bps: number;
    suggested_cents: number;
    approved_cents: number | null;
    approval_note: string | null;
    approval_status: ApprovalStatus;
    paid_on: string | null;
}
