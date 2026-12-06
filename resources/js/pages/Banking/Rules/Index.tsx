import { Form, router } from '@inertiajs/react';

import { AccountOptions, CostCentreOptions, FieldGrid, accountLabel, nameOf } from '@/components/accounting/kit';
import { Button, Field, Input, PageHeader, Panel, Select, Table, humanize } from '@/components/ui';
import AppLayout from '@/layouts/AppLayout';
import type { Abilities, AccountOption, BankRule, CostCentreOption, MoneyAccount } from '@/types/accounting';

interface Props {
    rules: BankRule[];
    money: MoneyAccount[];
    accounts: AccountOption[];
    cost_centres: CostCentreOption[];
    can: Abilities;
}

export default function BankRulesIndex({ rules, money, accounts, cost_centres, can }: Props) {
    return (
        <AppLayout>
            <PageHeader
                back={{ href: '/banking', label: 'Banking' }}
                title="Bank rules"
                description="Statement lines whose description contains the text are booked to the account automatically when imported."
            />
            <div className="space-y-6">
                {can.create && (
                    <Panel title="Add a rule">
                        <Form action="/banking/rules" method="post" resetOnSuccess className="space-y-4">
                            {({ processing, errors }) => (
                                <>
                                    <FieldGrid columns={3}>
                                        <Field label="Description contains" error={errors.contains}>
                                            <Input name="contains" placeholder="SERVICE CHARGE" />
                                        </Field>
                                        <Field label="Direction" error={errors.direction}>
                                            <Select name="direction" defaultValue="any">
                                                <option value="any">Money in or out</option>
                                                <option value="money_in">Money in</option>
                                                <option value="money_out">Money out</option>
                                            </Select>
                                        </Field>
                                        <Field label="Bank account" error={errors.money_account_id}>
                                            <Select name="money_account_id">
                                                <option value="">Any account</option>
                                                {money
                                                    .filter((account) => account.kind !== 'petty_cash')
                                                    .map((account) => (
                                                        <option key={account.id} value={account.id}>
                                                            {account.name}
                                                        </option>
                                                    ))}
                                            </Select>
                                        </Field>
                                        <Field label="Book to" error={errors.account_id}>
                                            <Select name="account_id">
                                                <AccountOptions accounts={accounts} />
                                            </Select>
                                        </Field>
                                        <Field label="Cost centre" error={errors.cost_centre_id}>
                                            <Select name="cost_centre_id">
                                                <CostCentreOptions centres={cost_centres} />
                                            </Select>
                                        </Field>
                                        <Field
                                            label="Priority"
                                            hint="Lower numbers are tried first."
                                            error={errors.priority}
                                        >
                                            <Input name="priority" inputMode="numeric" defaultValue="100" />
                                        </Field>
                                    </FieldGrid>
                                    <Field label="Memo for the entry" error={errors.description}>
                                        <Input name="description" />
                                    </Field>
                                    <div className="flex justify-end">
                                        <Button type="submit" variant="primary" disabled={processing}>
                                            Add rule
                                        </Button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </Panel>
                )}
                <Panel title="Rules" flush>
                    <Table
                        head={['Contains', 'Direction', 'Account', 'Books to', 'Priority', '']}
                        empty="No rules yet."
                    >
                        {rules.map((rule) => (
                            <tr key={rule.id}>
                                <td className="font-medium">{rule.contains}</td>
                                <td>{humanize(rule.direction)}</td>
                                <td>{rule.money_account_id ? nameOf(money, rule.money_account_id) : 'Any'}</td>
                                <td>{accountLabel(accounts, rule.account_id)}</td>
                                <td>{rule.priority}</td>
                                <td className="text-right">
                                    {can.create && (
                                        <Button
                                            size="sm"
                                            variant="ghost"
                                            onClick={() =>
                                                router.delete(`/banking/rules/${rule.id}`, { preserveScroll: true })
                                            }
                                        >
                                            Remove
                                        </Button>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </Table>
                </Panel>
            </div>
        </AppLayout>
    );
}
