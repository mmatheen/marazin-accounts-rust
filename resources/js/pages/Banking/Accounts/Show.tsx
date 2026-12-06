import { Form, useForm } from '@inertiajs/react';
import { useState } from 'react';

import {
    AccountOptions,
    Cents,
    CostCentreOptions,
    FieldGrid,
    FormErrors,
    LocationOptions,
    accountLabel,
    toCents,
    toId,
    toRupees,
} from '@/components/accounting/kit';
import {
    Button,
    Checkbox,
    Empty,
    Field,
    Figure,
    FigureStrip,
    Input,
    Modal,
    PageHeader,
    Panel,
    Select,
    StatusBadge,
    Table,
    Tabs,
    Textarea,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type {
    Abilities,
    AccountOption,
    BankReconciliation,
    BankStatementLine,
    BookLine,
    CostCentreOption,
    MoneyAccount,
    Paginated,
    PettyCashCount,
    PettyCashVoucher,
    Place,
} from '@/types/accounting';

interface Props {
    account: MoneyAccount;
    balance_cents: number;
    lines: Paginated<BankStatementLine>;
    book_lines: BookLine[];
    reconciliations: BankReconciliation[];
    vouchers: PettyCashVoucher[];
    counts: PettyCashCount[];
    others: MoneyAccount[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    locations: Place[];
    today: string;
    can: Abilities;
}

export default function MoneyAccountShow(props: Props) {
    const { account, balance_cents, can } = props;
    const petty = account.kind === 'petty_cash';
    const [view, setView] = useState(petty ? 'vouchers' : 'statement');
    const [editing, setEditing] = useState(false);
    const unmatched = props.lines.data.filter((line) => line.status === 'unmatched').length;

    return (
        <AppLayout pageErrorKeys={['statement', 'money_account']}>
            <PageHeader
                back={{ href: '/banking', label: 'Banking' }}
                title={account.name}
                description={[humanize(account.kind), account.bank_name, account.account_number, account.currency]
                    .filter(Boolean)
                    .join(' · ')}
                actions={can.approve && <Button onClick={() => setEditing(true)}>Edit account</Button>}
            />
            <FigureStrip>
                <Figure label="Book balance" value={<Cents value={balance_cents} />} sub={props.today} />
                {petty ? (
                    <>
                        <Figure label="Float" value={<Cents value={account.float_cents} />} />
                        <Figure
                            label="To top up"
                            value={<Cents value={Math.max(0, account.float_cents - balance_cents)} />}
                        />
                        <Figure label="Last count" value={props.counts[0]?.counted_on ?? 'Never'} />
                    </>
                ) : (
                    <>
                        <Figure label="Statement lines to match" value={unmatched} />
                        <Figure label="Last reconciled" value={props.reconciliations[0]?.statement_date ?? 'Never'} />
                        <Figure
                            label="Last statement balance"
                            value={
                                props.reconciliations[0] ? (
                                    <Cents value={props.reconciliations[0].statement_balance_cents} />
                                ) : (
                                    '—'
                                )
                            }
                        />
                    </>
                )}
            </FigureStrip>
            <Tabs
                value={view}
                onChange={setView}
                items={
                    petty
                        ? [
                              { value: 'vouchers', label: 'Vouchers' },
                              { value: 'counts', label: 'Cash counts' },
                          ]
                        : [
                              { value: 'statement', label: 'Statement lines' },
                              { value: 'reconcile', label: 'Reconcile' },
                          ]
                }
            />
            {view === 'statement' && <StatementLines {...props} />}
            {view === 'reconcile' && <Reconcile {...props} />}
            {view === 'vouchers' && <Vouchers {...props} />}
            {view === 'counts' && <Counts {...props} />}
            {editing && <EditAccount account={account} onClose={() => setEditing(false)} />}
        </AppLayout>
    );
}

function StatementLines({ account, lines, book_lines, accounts, cost_centres, can }: Props) {
    const [matching, setMatching] = useState<BankStatementLine | null>(null);
    return (
        <div className="space-y-6">
            {can.create && (
                <Panel title="Import a statement">
                    <Form
                        action={`/banking/accounts/${account.id}/statements`}
                        method="post"
                        className="flex flex-wrap items-end gap-3"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                    >
                        {({ processing, errors }) => (
                            <>
                                <Field
                                    label="Statement file"
                                    hint="CSV or Excel export from the bank. Rules match lines as they come in."
                                    error={errors.statement}
                                >
                                    <input type="file" name="statement" accept=".csv,.xlsx,.xls" className="text-sm" />
                                </Field>
                                <Button type="submit" variant="primary" disabled={processing}>
                                    Import
                                </Button>
                            </>
                        )}
                    </Form>
                </Panel>
            )}
            <Panel title="Statement lines" flush>
                {lines.data.length === 0 ? (
                    <Empty title="No statement lines yet">
                        Import the bank's statement to match it against the books.
                    </Empty>
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <th>Date</th>
                                <th>Description</th>
                                <th>Status</th>
                                <th className="num">Money in</th>
                                <th className="num">Money out</th>
                                <th />
                            </tr>
                        </thead>
                        <tbody>
                            {lines.data.map((line) => (
                                <tr key={line.id}>
                                    <td>{line.posted_on}</td>
                                    <td>
                                        {line.description}
                                        {line.reference && <div className="text-xs text-muted">{line.reference}</div>}
                                    </td>
                                    <td>
                                        <StatusBadge value={line.status} />
                                    </td>
                                    <td className="num">
                                        {line.amount_cents > 0 && <Cents value={line.amount_cents} />}
                                    </td>
                                    <td className="num">
                                        {line.amount_cents < 0 && <Cents value={-line.amount_cents} />}
                                    </td>
                                    <td className="text-right">
                                        {can.create && line.status === 'unmatched' && (
                                            <Button size="sm" onClick={() => setMatching(line)}>
                                                Match
                                            </Button>
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                )}
            </Panel>
            {matching && (
                <MatchLine
                    line={matching}
                    onClose={() => setMatching(null)}
                    bookLines={book_lines}
                    accounts={accounts}
                    centres={cost_centres}
                    unit={String(account.business_unit_id)}
                />
            )}
        </div>
    );
}

function MatchLine({
    line,
    onClose,
    bookLines,
    accounts,
    centres,
    unit,
}: {
    line: BankStatementLine;
    onClose: () => void;
    bookLines: BookLine[];
    accounts: AccountOption[];
    centres: CostCentreOption[];
    unit: string;
}) {
    const candidates = bookLines.filter((book) => book.amount_cents === line.amount_cents);
    const others = bookLines.filter((book) => book.amount_cents !== line.amount_cents);
    const form = useForm({
        mode: candidates.length > 0 ? 'book' : 'account',
        journal_line_id: candidates[0] ? String(candidates[0].id) : '',
        account_id: '',
        cost_centre_id: '',
        memo: line.description,
    });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) =>
            data.mode === 'book'
                ? { journal_line_id: toId(data.journal_line_id) }
                : {
                      account_id: toId(data.account_id),
                      cost_centre_id: toId(data.cost_centre_id),
                      memo: data.memo || null,
                  },
        );
        form.post(`/banking/statement-lines/${line.id}/match`, { preserveScroll: true, onSuccess: onClose });
    };
    const bookOption = (book: BookLine) => (
        <option key={book.id} value={book.id}>
            {book.entry_date} · {book.memo} · {(book.amount_cents / 100).toFixed(2)}
        </option>
    );
    return (
        <Modal
            open
            onClose={onClose}
            title="Match a statement line"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Match line
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm">
                    {line.posted_on} · {line.description} · <Cents value={line.amount_cents} />
                </p>
                <FormErrors errors={errors} />
                <Select value={form.data.mode} onChange={(e) => form.setData('mode', e.target.value)}>
                    <option value="book">It is already in the books</option>
                    <option value="account">Book it now (bank charges, interest, direct debits)</option>
                </Select>
                {form.data.mode === 'book' ? (
                    <Field label="Book entry" hint="Entries with the same amount are listed first.">
                        <Select
                            value={form.data.journal_line_id}
                            onChange={(e) => form.setData('journal_line_id', e.target.value)}
                        >
                            <option value="">Choose an entry</option>
                            {candidates.length > 0 && (
                                <optgroup label="Same amount">{candidates.map(bookOption)}</optgroup>
                            )}
                            {others.length > 0 && (
                                <optgroup label="Other unmatched entries">{others.map(bookOption)}</optgroup>
                            )}
                        </Select>
                    </Field>
                ) : (
                    <>
                        <FieldGrid>
                            <Field label="Account" error={errors.account_id}>
                                <Select
                                    value={form.data.account_id}
                                    onChange={(e) => form.setData('account_id', e.target.value)}
                                >
                                    <AccountOptions accounts={accounts} unit={unit} />
                                </Select>
                            </Field>
                            <Field label="Cost centre">
                                <Select
                                    value={form.data.cost_centre_id}
                                    onChange={(e) => form.setData('cost_centre_id', e.target.value)}
                                >
                                    <CostCentreOptions centres={centres} unit={unit} />
                                </Select>
                            </Field>
                        </FieldGrid>
                        <Field label="Memo">
                            <Input value={form.data.memo} onChange={(e) => form.setData('memo', e.target.value)} />
                        </Field>
                    </>
                )}
            </div>
        </Modal>
    );
}

function Reconcile({ account, reconciliations, today, can }: Props) {
    const form = useForm({ statement_date: today, statement_balance: '' });
    const errors = form.errors as Record<string, string | undefined>;
    return (
        <div className="space-y-6">
            {can.create && (
                <Panel title="Reconcile to a statement">
                    <div className="space-y-3">
                        <p className="text-sm text-muted">
                            Enter the closing balance from the bank statement. Matched lines up to that date are marked
                            reconciled, and anything still uncleared is listed in the result.
                        </p>
                        <FormErrors errors={errors} fields={['statement_date', 'statement_balance_cents']} />
                        <div className="flex flex-wrap items-end gap-3">
                            <Field label="Statement date" error={errors.statement_date}>
                                <Input
                                    type="date"
                                    value={form.data.statement_date}
                                    onChange={(e) => form.setData('statement_date', e.target.value)}
                                />
                            </Field>
                            <Field label="Closing balance on the statement" error={errors.statement_balance_cents}>
                                <Input
                                    inputMode="decimal"
                                    value={form.data.statement_balance}
                                    onChange={(e) => form.setData('statement_balance', e.target.value)}
                                />
                            </Field>
                            <Button
                                variant="primary"
                                disabled={form.processing}
                                onClick={() => {
                                    form.transform((data) => ({
                                        statement_date: data.statement_date,
                                        statement_balance_cents: toCents(data.statement_balance),
                                    }));
                                    form.post(`/banking/accounts/${account.id}/reconciliations`, {
                                        preserveScroll: true,
                                    });
                                }}
                            >
                                Reconcile
                            </Button>
                        </div>
                    </div>
                </Panel>
            )}
            <Panel title="Past reconciliations" flush>
                <Table
                    head={['Statement date', 'Statement balance', 'Book balance', 'Difference']}
                    empty="Not reconciled yet."
                >
                    {reconciliations.map((reconciliation) => (
                        <tr key={reconciliation.id}>
                            <td>{reconciliation.statement_date}</td>
                            <td className="num">
                                <Cents value={reconciliation.statement_balance_cents} />
                            </td>
                            <td className="num">
                                <Cents value={reconciliation.book_balance_cents} />
                            </td>
                            <td className="num">
                                <Cents
                                    muted
                                    value={reconciliation.statement_balance_cents - reconciliation.book_balance_cents}
                                />
                            </td>
                        </tr>
                    ))}
                </Table>
            </Panel>
        </div>
    );
}

function Vouchers({ account, vouchers, others, accounts, cost_centres, locations, today, can }: Props) {
    const [toppingUp, setToppingUp] = useState(false);
    const unit = String(account.business_unit_id);
    return (
        <div className="space-y-6">
            {can.create && (
                <Panel
                    title="Record a voucher"
                    actions={
                        <Button size="sm" onClick={() => setToppingUp(true)}>
                            Top up from the bank
                        </Button>
                    }
                >
                    <Form
                        action={`/banking/accounts/${account.id}/vouchers`}
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        transform={(data) => ({ ...data, amount_cents: toCents(data.amount as string) })}
                        className="space-y-4"
                    >
                        {({ processing, errors }) => (
                            <>
                                <FieldGrid columns={3}>
                                    <Field label="Date" error={errors.spent_on}>
                                        <Input type="date" name="spent_on" defaultValue={today} />
                                    </Field>
                                    <Field label="Location" error={errors.location_id}>
                                        <Select name="location_id">
                                            <LocationOptions locations={locations} unit={unit} />
                                        </Select>
                                    </Field>
                                    <Field label="Amount" error={errors.amount_cents}>
                                        <Input name="amount" inputMode="decimal" placeholder="0.00" />
                                    </Field>
                                    <Field label="Expense account" error={errors.account_id}>
                                        <Select name="account_id">
                                            <AccountOptions accounts={accounts} types={['expense']} unit={unit} />
                                        </Select>
                                    </Field>
                                    <Field label="Cost centre" error={errors.cost_centre_id}>
                                        <Select name="cost_centre_id">
                                            <CostCentreOptions centres={cost_centres} unit={unit} />
                                        </Select>
                                    </Field>
                                    <Field label="Paid to" error={errors.paid_to}>
                                        <Input name="paid_to" />
                                    </Field>
                                </FieldGrid>
                                <Field label="What it was for" error={errors.description}>
                                    <Input name="description" />
                                </Field>
                                <div className="flex flex-wrap items-end justify-between gap-3">
                                    <Field label="Receipt" error={errors.receipt}>
                                        <input
                                            type="file"
                                            name="receipt"
                                            accept="application/pdf,image/*"
                                            className="text-sm"
                                        />
                                    </Field>
                                    <Button type="submit" variant="primary" disabled={processing}>
                                        Record voucher
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Panel>
            )}
            <Panel title="Vouchers" flush>
                <Table head={['Voucher', 'Date', 'For', 'Account', 'Amount']} empty="No vouchers yet.">
                    {vouchers.map((voucher) => (
                        <tr key={voucher.id}>
                            <td className="font-medium">{voucher.number}</td>
                            <td>{voucher.spent_on}</td>
                            <td>
                                {voucher.description}
                                {voucher.paid_to && <div className="text-xs text-muted">{voucher.paid_to}</div>}
                            </td>
                            <td>{accountLabel(accounts, voucher.account_id)}</td>
                            <td className="num">
                                <Cents value={voucher.amount_cents} />
                            </td>
                        </tr>
                    ))}
                </Table>
            </Panel>
            {toppingUp && (
                <TopUp
                    account={account}
                    others={others}
                    locations={locations}
                    today={today}
                    onClose={() => setToppingUp(false)}
                />
            )}
        </div>
    );
}

function TopUp({
    account,
    others,
    locations,
    today,
    onClose,
}: {
    account: MoneyAccount;
    others: MoneyAccount[];
    locations: Place[];
    today: string;
    onClose: () => void;
}) {
    const form = useForm({ from_money_account_id: '', location_id: '', transferred_on: today });
    const errors = form.errors as Record<string, string | undefined>;
    return (
        <Modal
            open
            onClose={onClose}
            title="Top up petty cash"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button
                        variant="primary"
                        disabled={form.processing}
                        onClick={() =>
                            form.post(`/banking/accounts/${account.id}/top-ups`, {
                                preserveScroll: true,
                                onSuccess: onClose,
                            })
                        }
                    >
                        Top up
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Transfers what is needed to bring the box back to its float of {toRupees(account.float_cents)}.
                </p>
                <Field label="From" error={errors.from_money_account_id}>
                    <Select
                        value={form.data.from_money_account_id}
                        onChange={(e) => form.setData('from_money_account_id', e.target.value)}
                    >
                        <option value="">Choose a bank account</option>
                        {others
                            .filter(
                                (other) => other.kind === 'bank' && other.business_unit_id === account.business_unit_id,
                            )
                            .map((other) => (
                                <option key={other.id} value={other.id}>
                                    {other.name}
                                </option>
                            ))}
                    </Select>
                </Field>
                <FieldGrid>
                    <Field label="Location" error={errors.location_id}>
                        <Select
                            value={form.data.location_id}
                            onChange={(e) => form.setData('location_id', e.target.value)}
                        >
                            <LocationOptions locations={locations} unit={String(account.business_unit_id)} />
                        </Select>
                    </Field>
                    <Field label="Date" error={errors.transferred_on}>
                        <Input
                            type="date"
                            value={form.data.transferred_on}
                            onChange={(e) => form.setData('transferred_on', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
            </div>
        </Modal>
    );
}

function Counts({ account, counts, locations, today, can }: Props) {
    return (
        <div className="space-y-6">
            {can.create && (
                <Panel title="Record a cash count">
                    <Form
                        action={`/banking/accounts/${account.id}/counts`}
                        method="post"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                        transform={(data) => ({ ...data, counted_cents: toCents(data.counted as string) })}
                        className="space-y-4"
                    >
                        {({ processing, errors }) => (
                            <>
                                <FieldGrid columns={3}>
                                    <Field label="Date" error={errors.counted_on}>
                                        <Input type="date" name="counted_on" defaultValue={today} />
                                    </Field>
                                    <Field label="Location" error={errors.location_id}>
                                        <Select name="location_id">
                                            <LocationOptions
                                                locations={locations}
                                                unit={String(account.business_unit_id)}
                                            />
                                        </Select>
                                    </Field>
                                    <Field
                                        label="Cash counted"
                                        hint="Any difference goes to cash over and short."
                                        error={errors.counted_cents}
                                    >
                                        <Input name="counted" inputMode="decimal" placeholder="0.00" />
                                    </Field>
                                </FieldGrid>
                                <Field label="Notes">
                                    <Textarea name="notes" />
                                </Field>
                                <div className="flex justify-end">
                                    <Button type="submit" variant="primary" disabled={processing}>
                                        Record count
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Panel>
            )}
            <Panel title="Counts" flush>
                <Table head={['Date', 'Counted', 'Books', 'Difference', 'Notes']} empty="No counts yet.">
                    {counts.map((count) => (
                        <tr key={count.id}>
                            <td>{count.counted_on}</td>
                            <td className="num">
                                <Cents value={count.counted_cents} />
                            </td>
                            <td className="num">
                                <Cents value={count.book_cents} />
                            </td>
                            <td className={count.difference_cents === 0 ? 'num' : 'num text-bad'}>
                                <Cents value={count.difference_cents} />
                            </td>
                            <td>{count.notes ?? '—'}</td>
                        </tr>
                    ))}
                </Table>
            </Panel>
        </div>
    );
}

function EditAccount({ account, onClose }: { account: MoneyAccount; onClose: () => void }) {
    const form = useForm({
        name: account.name,
        bank_name: account.bank_name ?? '',
        account_number: account.account_number ?? '',
        float: toRupees(account.float_cents),
        is_active: account.is_active,
    });
    const errors = form.errors as Record<string, string | undefined>;
    return (
        <Modal
            open
            onClose={onClose}
            title="Edit account"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button
                        variant="primary"
                        disabled={form.processing}
                        onClick={() => {
                            form.transform((data) => ({
                                name: data.name,
                                bank_name: data.bank_name || null,
                                account_number: data.account_number || null,
                                float_cents: toCents(data.float),
                                is_active: data.is_active,
                            }));
                            form.patch(`/banking/accounts/${account.id}`, { onSuccess: onClose });
                        }}
                    >
                        Save changes
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <Field label="Name" error={errors.name}>
                    <Input value={form.data.name} onChange={(e) => form.setData('name', e.target.value)} />
                </Field>
                {account.kind === 'petty_cash' ? (
                    <Field label="Float" error={errors.float_cents}>
                        <Input
                            inputMode="decimal"
                            value={form.data.float}
                            onChange={(e) => form.setData('float', e.target.value)}
                        />
                    </Field>
                ) : (
                    <FieldGrid>
                        <Field label="Bank" error={errors.bank_name}>
                            <Input
                                value={form.data.bank_name}
                                onChange={(e) => form.setData('bank_name', e.target.value)}
                            />
                        </Field>
                        <Field label="Account number" error={errors.account_number}>
                            <Input
                                value={form.data.account_number}
                                onChange={(e) => form.setData('account_number', e.target.value)}
                            />
                        </Field>
                    </FieldGrid>
                )}
                <Checkbox
                    label="Open for new transactions"
                    checked={form.data.is_active}
                    onChange={(e) => form.setData('is_active', e.target.checked)}
                />
            </div>
        </Modal>
    );
}
