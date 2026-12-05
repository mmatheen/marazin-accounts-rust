use laravel::event::Event;

/// The final approval level signed off. Modules listen for this to post the approved transaction.
#[derive(Event)]
pub struct ApprovalGranted {
    pub approval_request_id: u64,
}

/// An approver rejected a request. The requester can correct it and resubmit.
#[derive(Event)]
pub struct ApprovalRejected {
    pub approval_request_id: u64,
    pub reason: String,
}

/// A request reached a level that needs a new approver; used to notify them (push, SMS, email).
#[derive(Event)]
pub struct ApprovalAwaiting {
    pub approval_request_id: u64,
    pub level: i32,
}

/// An online gateway confirmed a payment. The Academy module listens to match it to an invoice.
#[derive(Event)]
pub struct OnlinePaymentReceived {
    pub online_payment_id: u64,
}

/// An invoice was issued; delivery by email or WhatsApp hooks in here.
#[derive(Event)]
pub struct InvoiceIssued {
    pub invoice_id: u64,
}

/// An invoice is past its due date with money still owed; reminders hook in here.
#[derive(Event)]
pub struct InvoiceOverdue {
    pub invoice_id: u64,
}

/// A student dropped out; their remaining balance is now flagged uncollectable (spec 5.2).
#[derive(Event)]
pub struct EnrolmentDropped {
    pub enrolment_id: u64,
    pub uncollectable_cents: i64,
}
