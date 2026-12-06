// Shapes of the sales, purchases, banking and ledger models as the Rust handlers serialize them. Money is LKR in
// integer cents, decimals arrive as strings and dates as `YYYY-MM-DD`.

export type Decimal = string;

export interface Unit {
    id: number;
    code: string;
    name: string;
}

export interface Place {
    id: number;
    name: string;
    business_unit_id: number | null;
}

export type AccountType = 'asset' | 'liability' | 'equity' | 'income' | 'expense';

export interface AccountOption {
    id: number;
    code: string;
    name: string;
    account_type: AccountType;
    business_unit_id: number | null;
}

export interface CostCentreOption {
    id: number;
    name: string;
    business_unit_id: number;
}

export interface MoneyOption {
    id: number;
    account_id: number;
    name: string;
    kind: MoneyAccountKind;
    business_unit_id: number;
}

export interface Abilities {
    create: boolean;
    approve: boolean;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
}

// Sales

export interface Client {
    id: number;
    business_unit_id: number;
    name: string;
    email: string | null;
    phone: string | null;
    address: string | null;
    credit_days: number;
    is_active: boolean;
}

export interface Project {
    id: number;
    business_unit_id: number;
    client_id: number | null;
    cost_centre_id: number | null;
    name: string;
    is_active: boolean;
}

export type InvoiceType = 'milestone' | 'licence' | 'advance' | 'retainer' | 'reseller' | 'recurring' | 'service';
export type InvoiceStatus = 'draft' | 'issued' | 'partially_paid' | 'paid' | 'void';

export interface InvoiceLine {
    id: number;
    account_id: number | null;
    description: string;
    quantity: Decimal;
    unit_price_cents: number;
    amount_cents: number;
}

export interface Invoice {
    id: number;
    business_unit_id: number;
    location_id: number;
    client_id: number;
    project_id: number | null;
    quotation_id: number | null;
    number: string | null;
    invoice_type: InvoiceType;
    status: InvoiceStatus;
    issued_on: string;
    due_on: string;
    discount_cents: number;
    tax_cents: number;
    total_cents: number;
    paid_cents: number;
    credited_cents: number;
    refunded_cents: number;
    notes: string | null;
    journal_entry_id: number | null;
    lines?: InvoiceLine[];
    client?: Client;
}

export interface ClientPaymentAllocation {
    id: number;
    client_payment_id: number;
    invoice_id: number;
    amount_cents: number;
}

export interface ClientPayment {
    id: number;
    business_unit_id: number;
    client_id: number;
    account_id: number;
    number: string;
    received_on: string;
    amount_cents: number;
    method: string;
    reference: string | null;
    allocations?: ClientPaymentAllocation[];
}

export interface CreditNote {
    id: number;
    invoice_id: number;
    number: string;
    issued_on: string;
    amount_cents: number;
    reason: string;
}

export interface ClientRefund {
    id: number;
    invoice_id: number;
    account_id: number;
    paid_on: string;
    amount_cents: number;
    reason: string;
    status: 'requested' | 'paid' | 'rejected';
}

export type QuotationStatus = 'draft' | 'pending_approval' | 'approved' | 'rejected' | 'converted';

export interface Quotation {
    id: number;
    business_unit_id: number;
    client_id: number;
    number: string;
    issued_on: string;
    valid_until: string | null;
    status: QuotationStatus;
    project_name: string | null;
    notes: string | null;
    discount_cents: number;
    total_cents: number;
    client?: Client;
}

export type Frequency = 'monthly' | 'quarterly' | 'yearly';

export interface TemplateLine {
    description: string;
    quantity: Decimal;
    unit_price_cents: number;
    account_id: number | null;
}

export interface RecurringInvoice {
    id: number;
    business_unit_id: number;
    location_id: number;
    client_id: number;
    name: string;
    frequency: Frequency;
    next_run_on: string;
    ends_on: string | null;
    auto_issue: boolean;
    lines: TemplateLine[];
    is_active: boolean;
}

export interface StatementRow {
    date: string;
    kind: string;
    number: string;
    debit_cents: number;
    credit_cents: number;
    balance_cents: number;
}

export interface Statement {
    client: Client;
    from: string;
    to: string;
    opening_balance_cents: number;
    rows: StatementRow[];
    closing_balance_cents: number;
}

// Purchases

export interface Vendor {
    id: number;
    name: string;
    email: string | null;
    phone: string | null;
    address: string | null;
    credit_days: number;
    currency: string;
    is_active: boolean;
}

export type BillKind = 'bill' | 'expense';
export type BillStatus = 'draft' | 'pending_approval' | 'open' | 'partially_paid' | 'paid' | 'void' | 'rejected';

export interface BillLine {
    id: number;
    business_unit_id: number;
    account_id: number;
    cost_centre_id: number | null;
    description: string;
    amount_cents: number;
    foreign_amount_cents: number | null;
}

export interface Bill {
    id: number;
    business_unit_id: number;
    location_id: number;
    vendor_id: number | null;
    kind: BillKind;
    number: string | null;
    vendor_reference: string | null;
    bill_date: string;
    due_on: string;
    status: BillStatus;
    currency: string;
    exchange_rate: Decimal | null;
    total_cents: number;
    foreign_total_cents: number | null;
    paid_cents: number;
    credited_cents: number;
    paid_from_account_id: number | null;
    journal_entry_id: number | null;
    attachment_path: string | null;
    notes: string | null;
    lines?: BillLine[];
    vendor?: Vendor | null;
}

export interface VendorPaymentAllocation {
    id: number;
    vendor_payment_id: number;
    bill_id: number;
    amount_cents: number;
}

export interface VendorPayment {
    id: number;
    business_unit_id: number;
    vendor_id: number;
    account_id: number;
    number: string;
    paid_on: string;
    amount_cents: number;
    method: string;
    reference: string | null;
    allocations?: VendorPaymentAllocation[];
}

export interface VendorCredit {
    id: number;
    bill_id: number;
    number: string;
    issued_on: string;
    amount_cents: number;
    reason: string;
}

// Banking

export type MoneyAccountKind = 'bank' | 'petty_cash' | 'card';

export interface MoneyAccount {
    id: number;
    business_unit_id: number;
    kind: MoneyAccountKind;
    name: string;
    bank_name: string | null;
    account_number: string | null;
    currency: string;
    account_id: number;
    float_cents: number;
    custodian_id: number | null;
    is_active: boolean;
}

export interface MoneyAccountRow extends MoneyAccount {
    balance_cents: number;
    last_reconciled_on: string | null;
}

export interface FundTransfer {
    id: number;
    from_money_account_id: number;
    to_money_account_id: number;
    transferred_on: string;
    amount_cents: number;
    reference: string | null;
    memo: string | null;
    status: 'pending_approval' | 'completed' | 'rejected';
}

export interface PettyCashVoucher {
    id: number;
    money_account_id: number;
    number: string;
    spent_on: string;
    account_id: number;
    description: string;
    paid_to: string | null;
    amount_cents: number;
    attachment_path: string | null;
}

export interface PettyCashCount {
    id: number;
    money_account_id: number;
    counted_on: string;
    counted_cents: number;
    book_cents: number;
    difference_cents: number;
    notes: string | null;
}

export type StatementLineStatus = 'unmatched' | 'matched' | 'reconciled' | 'ignored';

export interface BankStatementLine {
    id: number;
    posted_on: string;
    description: string;
    reference: string | null;
    amount_cents: number;
    status: StatementLineStatus;
    journal_line_id: number | null;
    bank_rule_id: number | null;
}

export interface BookLine {
    id: number;
    entry_date: string;
    memo: string;
    amount_cents: number;
}

export interface BankReconciliation {
    id: number;
    statement_date: string;
    statement_balance_cents: number;
    book_balance_cents: number;
}

export interface BankRule {
    id: number;
    money_account_id: number | null;
    contains: string;
    direction: 'any' | 'money_in' | 'money_out';
    account_id: number;
    cost_centre_id: number | null;
    description: string | null;
    priority: number;
    is_active: boolean;
}

// Ledger

export type Basis = 'both' | 'accrual' | 'cash';

export interface Account {
    id: number;
    code: string;
    name: string;
    account_type: AccountType;
    parent_id: number | null;
    business_unit_id: number | null;
    is_inter_unit: boolean;
    is_active: boolean;
    description: string | null;
}

export interface JournalLine {
    id: number;
    account_id: number;
    cost_centre_id: number | null;
    debit_cents: number;
    credit_cents: number;
    description: string | null;
}

export interface JournalEntry {
    id: number;
    business_unit_id: number;
    location_id: number;
    number: string | null;
    entry_date: string;
    basis: Basis;
    status: 'draft' | 'posted';
    memo: string;
    source_type: string;
    reversal_of_id: number | null;
    posted_at: string | null;
    lines?: JournalLine[];
}

export interface RecurringJournal {
    id: number;
    business_unit_id: number;
    location_id: number;
    memo: string;
    basis: Basis;
    frequency: Frequency;
    next_run_on: string;
    ends_on: string | null;
    lines: { account_id: number; debit_cents: number; credit_cents: number; description: string | null }[];
    status: 'pending_approval' | 'active' | 'rejected' | 'paused' | 'ended';
}

export interface LedgerLine {
    journal_entry_id: number;
    number: string | null;
    entry_date: string;
    memo: string;
    description: string | null;
    debit_cents: number;
    credit_cents: number;
    running_balance_cents: number;
}

export interface AccountLedger {
    account: Account;
    opening_balance_cents: number;
    lines: LedgerLine[];
}

export interface LedgerPeriod {
    id: number;
    business_unit_id: number;
    starts_on: string;
    closed_at: string | null;
}

export interface TaxSetting {
    id: number;
    business_unit_id: number;
    vat_enabled: boolean;
    vat_rate: Decimal;
    sscl_enabled: boolean;
    sscl_rate: Decimal;
    vat_number: string | null;
}
