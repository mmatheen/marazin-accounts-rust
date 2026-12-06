import { Link } from '@inertiajs/react';

import { StatusBadge, Table } from '@/components/ui';
import type { Bill, Vendor } from '@/types/accounting';

import { Cents, nameOf } from './kit';

/** Bills or expenses as a list; the first column links to the bill. */
export default function BillTable({
    bills,
    vendors,
    kind,
}: {
    bills: Bill[];
    vendors: Vendor[];
    kind: 'bill' | 'expense';
}) {
    return (
        <Table>
            <thead>
                <tr>
                    <th>{kind === 'bill' ? 'Bill' : 'Expense'}</th>
                    <th>Vendor</th>
                    <th>Date</th>
                    {kind === 'bill' && <th>Due</th>}
                    <th>Status</th>
                    <th className="num">Total</th>
                    {kind === 'bill' && <th className="num">Still to pay</th>}
                </tr>
            </thead>
            <tbody>
                {bills.map((bill) => (
                    <tr key={bill.id}>
                        <td>
                            <Link
                                href={`/purchases/bills/${bill.id}`}
                                className="font-medium text-[var(--unit)] hover:underline"
                            >
                                {bill.number ?? 'Draft'}
                            </Link>
                            <div className="text-xs text-muted">
                                {[
                                    bill.vendor_reference,
                                    bill.currency !== 'LKR' ? bill.currency : null,
                                    bill.attachment_path ? null : 'No receipt yet',
                                ]
                                    .filter(Boolean)
                                    .join(' · ')}
                            </div>
                        </td>
                        <td>{bill.vendor_id ? nameOf(vendors, bill.vendor_id) : '—'}</td>
                        <td>{bill.bill_date}</td>
                        {kind === 'bill' && <td>{bill.due_on}</td>}
                        <td>
                            <StatusBadge value={bill.status} />
                        </td>
                        <td className="num">
                            <Cents value={bill.total_cents} />
                        </td>
                        {kind === 'bill' && (
                            <td className="num">
                                <Cents
                                    muted
                                    value={
                                        bill.status === 'open' || bill.status === 'partially_paid'
                                            ? bill.total_cents - bill.paid_cents - bill.credited_cents
                                            : 0
                                    }
                                />
                            </td>
                        )}
                    </tr>
                ))}
            </tbody>
        </Table>
    );
}
