export const invoiceTabs = [
    { value: 'invoices', label: 'Invoices', href: '/sales/invoices' },
    { value: 'payments', label: 'Payments received', href: '/sales/payments' },
];

export const billTabs = [
    { value: 'to_pay', label: 'To pay', href: '/purchases/bills?open=true' },
    { value: 'all', label: 'All bills', href: '/purchases/bills' },
    { value: 'payments', label: 'Payments made', href: '/purchases/payments' },
];

export const journalTabs = [
    { value: 'journals', label: 'Journals', href: '/accounting/journals' },
    { value: 'recurring', label: 'Recurring journals', href: '/accounting/recurring-journals' },
];

export const invoiceTypes = [
    { value: 'service', label: 'Service' },
    { value: 'milestone', label: 'Milestone' },
    { value: 'licence', label: 'Licence' },
    { value: 'retainer', label: 'Retainer' },
    { value: 'advance', label: 'Advance' },
    { value: 'reseller', label: 'Reseller' },
    { value: 'recurring', label: 'Recurring' },
];
