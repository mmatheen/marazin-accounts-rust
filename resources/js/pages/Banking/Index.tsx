import { Link, useForm } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import {
    Cents,
    FieldGrid,
    FormErrors,
    LocationOptions,
    UnitOptions,
    nameOf,
    toCents,
    toId,
    useDefaultUnit,
    useUnitScope,
} from '@/components/accounting/kit';
import {
    Badge,
    Button,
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
    UnitTag,
    buttonClasses,
    humanize,
} from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type {
    Abilities,
    FundTransfer,
    MoneyAccountRow,
    Paginated,
    PettyCashCount,
    Place,
    Unit,
} from '@/types/accounting';

interface Props {
    accounts: MoneyAccountRow[];
    transfers: Paginated<FundTransfer>;
    counts: PettyCashCount[];
    units: Unit[];
    locations: Place[];
    today: string;
    can: Abilities;
}

type View = 'accounts' | 'transfers' | 'reconcile' | 'counts';

export default function BankingIndex({ accounts, transfers, counts, units, locations, today, can }: Props) {
    const [view, setView] = useState<View>('accounts');
    const [dialog, setDialog] = useState<'account' | 'transfer' | null>(null);
    const shown = useUnitScope(accounts);
    const total = (kind: MoneyAccountRow['kind']) =>
        shown.filter((account) => account.kind === kind).reduce((sum, account) => sum + account.balance_cents, 0);
    const banks = shown.filter((account) => account.kind !== 'petty_cash');

    return (
        <AppLayout>
            <PageHeader
                title="Banking"
                description="Bank accounts, petty cash boxes and cards, with transfers between them and bank reconciliations."
                actions={
                    <>
                        <Link href="/banking/rules" className={buttonClasses('ghost')}>
                            Bank rules
                        </Link>
                        {can.create && <Button onClick={() => setDialog('transfer')}>Transfer money</Button>}
                        {can.approve && (
                            <Button variant="primary" icon={<Plus size={16} />} onClick={() => setDialog('account')}>
                                Add account
                            </Button>
                        )}
                    </>
                }
            />
            <FigureStrip>
                <Figure label="In the bank" value={<Cents value={total('bank')} />} />
                <Figure label="Petty cash" value={<Cents value={total('petty_cash')} />} />
                <Figure label="Owed on cards" value={<Cents value={-total('card') || 0} />} />
                <Figure
                    label="Accounts"
                    value={shown.length}
                    sub={`${banks.filter((a) => !a.last_reconciled_on).length} never reconciled`}
                />
            </FigureStrip>
            <Tabs
                value={view}
                onChange={setView}
                items={[
                    { value: 'accounts', label: 'Accounts' },
                    { value: 'transfers', label: 'Transfers' },
                    { value: 'reconcile', label: 'Reconcile' },
                    { value: 'counts', label: 'Petty cash counts' },
                ]}
            />

            {view === 'accounts' && (
                <Panel flush>
                    {shown.length === 0 ? (
                        <Empty title="No accounts yet">
                            Add the company's bank accounts, petty cash boxes and cards.
                        </Empty>
                    ) : (
                        <Table>
                            <thead>
                                <tr>
                                    <th>Account</th>
                                    <th>Type</th>
                                    <th>Unit</th>
                                    <th className="num">Book balance</th>
                                </tr>
                            </thead>
                            <tbody>
                                {shown.map((account) => (
                                    <tr key={account.id}>
                                        <td>
                                            <Link
                                                href={`/banking/accounts/${account.id}`}
                                                className="font-medium text-[var(--unit)] hover:underline"
                                            >
                                                {account.name}
                                            </Link>
                                            <div className="text-xs text-muted">
                                                {[
                                                    account.bank_name,
                                                    account.account_number,
                                                    account.currency !== 'LKR' ? account.currency : null,
                                                ]
                                                    .filter(Boolean)
                                                    .join(' · ') || ' '}
                                            </div>
                                        </td>
                                        <td>
                                            {humanize(account.kind)} {!account.is_active && <Badge>Closed</Badge>}
                                        </td>
                                        <td>
                                            <UnitTag
                                                unit={units.find((unit) => unit.id === account.business_unit_id)}
                                            />
                                        </td>
                                        <td className="num">
                                            <Cents value={account.balance_cents} />
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </Table>
                    )}
                </Panel>
            )}

            {view === 'transfers' && (
                <Panel flush>
                    <Table head={['Date', 'From', 'To', 'Reference', 'Status', 'Amount']} empty="No transfers yet.">
                        {transfers.data.map((transfer) => (
                            <tr key={transfer.id}>
                                <td>{transfer.transferred_on}</td>
                                <td>{nameOf(accounts, transfer.from_money_account_id)}</td>
                                <td>{nameOf(accounts, transfer.to_money_account_id)}</td>
                                <td>{transfer.reference ?? transfer.memo ?? '—'}</td>
                                <td>
                                    <StatusBadge value={transfer.status} />
                                </td>
                                <td className="num">
                                    <Cents value={transfer.amount_cents} />
                                </td>
                            </tr>
                        ))}
                    </Table>
                </Panel>
            )}

            {view === 'reconcile' && (
                <Panel flush>
                    <Table
                        head={['Account', 'Last reconciled', 'Book balance', '']}
                        empty="No bank accounts or cards yet."
                    >
                        {banks.map((account) => (
                            <tr key={account.id}>
                                <td className="font-medium">{account.name}</td>
                                <td>{account.last_reconciled_on ?? <span className="text-muted">Never</span>}</td>
                                <td className="num">
                                    <Cents value={account.balance_cents} />
                                </td>
                                <td className="text-right">
                                    <Link
                                        href={`/banking/accounts/${account.id}`}
                                        className="text-[13px] text-[var(--unit)] hover:underline"
                                    >
                                        Import statement and reconcile
                                    </Link>
                                </td>
                            </tr>
                        ))}
                    </Table>
                </Panel>
            )}

            {view === 'counts' && (
                <Panel flush>
                    <Table
                        head={['Date', 'Box', 'Counted', 'Books', 'Difference', 'Notes']}
                        empty="No petty cash counts yet."
                    >
                        {counts.map((count) => (
                            <tr key={count.id}>
                                <td>{count.counted_on}</td>
                                <td>
                                    <Link
                                        href={`/banking/accounts/${count.money_account_id}`}
                                        className="text-[var(--unit)] hover:underline"
                                    >
                                        {nameOf(accounts, count.money_account_id)}
                                    </Link>
                                </td>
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
            )}

            <NewAccount open={dialog === 'account'} onClose={() => setDialog(null)} units={units} />
            <NewTransfer
                open={dialog === 'transfer'}
                onClose={() => setDialog(null)}
                accounts={accounts}
                locations={locations}
                today={today}
            />
        </AppLayout>
    );
}

function NewAccount({ open, onClose, units }: { open: boolean; onClose: () => void; units: Unit[] }) {
    const form = useForm({
        business_unit_id: useDefaultUnit(units),
        kind: 'bank',
        name: '',
        bank_name: '',
        account_number: '',
        currency: 'LKR',
        float: '',
    });
    const errors = form.errors as Record<string, string | undefined>;
    const submit = () => {
        form.transform((data) => ({
            business_unit_id: toId(data.business_unit_id),
            kind: data.kind,
            name: data.name,
            bank_name: data.bank_name || null,
            account_number: data.account_number || null,
            currency: data.currency || 'LKR',
            float_cents: toCents(data.float),
        }));
        form.post('/banking/accounts');
    };
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Add an account"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Add account
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Each account gets its own ledger account so its balance shows in the books.
                </p>
                <FieldGrid>
                    <Field label="Unit" error={errors.business_unit_id}>
                        <Select
                            value={form.data.business_unit_id}
                            onChange={(e) => form.setData('business_unit_id', e.target.value)}
                        >
                            <UnitOptions units={units} />
                        </Select>
                    </Field>
                    <Field label="Type" error={errors.kind}>
                        <Select value={form.data.kind} onChange={(e) => form.setData('kind', e.target.value)}>
                            <option value="bank">Bank account</option>
                            <option value="petty_cash">Petty cash box</option>
                            <option value="card">Card</option>
                        </Select>
                    </Field>
                </FieldGrid>
                <Field label="Name" error={errors.name}>
                    <Input
                        value={form.data.name}
                        onChange={(e) => form.setData('name', e.target.value)}
                        placeholder="Commercial Bank current account"
                    />
                </Field>
                {form.data.kind !== 'petty_cash' ? (
                    <FieldGrid columns={3}>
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
                        <Field label="Currency" error={errors.currency}>
                            <Input
                                maxLength={3}
                                value={form.data.currency}
                                onChange={(e) => form.setData('currency', e.target.value.toUpperCase())}
                            />
                        </Field>
                    </FieldGrid>
                ) : (
                    <Field label="Float" hint="The amount the box is topped back up to." error={errors.float_cents}>
                        <Input
                            inputMode="decimal"
                            value={form.data.float}
                            onChange={(e) => form.setData('float', e.target.value)}
                        />
                    </Field>
                )}
            </div>
        </Modal>
    );
}

function NewTransfer({
    open,
    onClose,
    accounts,
    locations,
    today,
}: {
    open: boolean;
    onClose: () => void;
    accounts: MoneyAccountRow[];
    locations: Place[];
    today: string;
}) {
    const form = useForm({
        from_money_account_id: '',
        to_money_account_id: '',
        location_id: '',
        transferred_on: today,
        amount: '',
        reference: '',
        memo: '',
    });
    const errors = form.errors as Record<string, string | undefined>;
    const active = accounts.filter((account) => account.is_active);
    const submit = () => {
        form.transform((data) => ({
            from_money_account_id: toId(data.from_money_account_id),
            to_money_account_id: toId(data.to_money_account_id),
            location_id: toId(data.location_id),
            transferred_on: data.transferred_on,
            amount_cents: toCents(data.amount),
            reference: data.reference || null,
            memo: data.memo || null,
        }));
        form.post('/banking/transfers', {
            onSuccess: () => {
                form.reset();
                onClose();
            },
        });
    };
    const options = (
        <>
            <option value="">Choose an account</option>
            {active.map((account) => (
                <option key={account.id} value={account.id}>
                    {account.name}
                </option>
            ))}
        </>
    );
    return (
        <Modal
            open={open}
            onClose={onClose}
            title="Transfer money"
            footer={
                <>
                    <Button onClick={onClose}>Cancel</Button>
                    <Button variant="primary" disabled={form.processing} onClick={submit}>
                        Transfer
                    </Button>
                </>
            }
        >
            <div className="space-y-4">
                <p className="text-sm text-muted">
                    Transfers above the approval limit wait for approval before they post.
                </p>
                <FormErrors
                    errors={errors}
                    fields={[
                        'from_money_account_id',
                        'to_money_account_id',
                        'location_id',
                        'transferred_on',
                        'amount_cents',
                    ]}
                />
                <FieldGrid>
                    <Field label="From" error={errors.from_money_account_id}>
                        <Select
                            value={form.data.from_money_account_id}
                            onChange={(e) => form.setData('from_money_account_id', e.target.value)}
                        >
                            {options}
                        </Select>
                    </Field>
                    <Field label="To" error={errors.to_money_account_id}>
                        <Select
                            value={form.data.to_money_account_id}
                            onChange={(e) => form.setData('to_money_account_id', e.target.value)}
                        >
                            {options}
                        </Select>
                    </Field>
                    <Field label="Amount" error={errors.amount_cents}>
                        <Input
                            inputMode="decimal"
                            value={form.data.amount}
                            onChange={(e) => form.setData('amount', e.target.value)}
                            placeholder="0.00"
                        />
                    </Field>
                    <Field label="Date" error={errors.transferred_on}>
                        <Input
                            type="date"
                            value={form.data.transferred_on}
                            onChange={(e) => form.setData('transferred_on', e.target.value)}
                        />
                    </Field>
                    <Field label="Location" error={errors.location_id}>
                        <Select
                            value={form.data.location_id}
                            onChange={(e) => form.setData('location_id', e.target.value)}
                        >
                            <LocationOptions locations={locations} />
                        </Select>
                    </Field>
                    <Field label="Reference">
                        <Input
                            value={form.data.reference}
                            onChange={(e) => form.setData('reference', e.target.value)}
                        />
                    </Field>
                </FieldGrid>
            </div>
        </Modal>
    );
}
