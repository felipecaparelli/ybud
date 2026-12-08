# Proposed data model

This is a logical schema, not a migration or a claim that storage exists.
Use stable opaque IDs, foreign keys, explicit constraints, migration versions,
and transactional writes. Monetary amounts are signed integers in currency minor
units with a currency code and explicit exponent; reject precision loss and
overflow. Dates use ISO calendar dates and timestamps UTC. Do not mix currencies
or infer exchange rates. Name uniqueness is scoped where appropriate and
case/locale behavior is explicit.

## Entities and relationships

| Entity | Key fields and relationships |
|---|---|
| Institution | id, user-editable name; seed Bank of America, Chase, Wise and Other without hard-coding account types to institutions |
| Account | id, institution id, name, checking/savings/credit card/cash/other type, currency, opening balance and date, reconciled balance/date, active/closed status |
| Import template | id, name, format, versioned mappings and parsing settings, optional institution/account association; duplicate/edit/delete without changing past batches |
| Import batch | id, account id, source filename, timestamp, template id and immutable template snapshot, status, counts and sanitized row errors |
| Import source | batch id, original source bytes or lossless source representation, format and integrity hash; protect under the same policy as financial data |
| Import row | id, batch id, row/sheet location, raw source values, normalized preview, disposition, validation errors and duplicate-review decision |
| Transaction | id, account id, import row id when imported, date, original and editable description, signed account movement, currency, external reference, status, exclusion flag and timestamps |
| Category | id, parent id, name, income/expense classification, active status; editable seeded taxonomy |
| Transaction classification | transaction id, category id, source (manual/rule/import), applied rule/version if any, transfer/settlement/refund links and audit metadata |
| Category rule | id, priority, enabled state, predicate, category id, version and conflict policy |
| Tag / transaction tag | tag id/name and many-to-many transaction associations |
| Recurring definition | id, name, category, amount/currency, frequency, start/end dates, payment day, fixed/variable, estimator/adjustment, active status and confirmation time |
| Recurrence source | recurring definition id and linked transaction id; candidates stay separate from confirmed definitions |
| Budget / allocation | id, period, currency and category allocations, independent of actuals and forecasts |
| Projection / scenario | projection id/name, start month, horizon, reference period, selected accounts and estimator; scenario id/name and independent configuration |
| Projection entry | id, scenario id, month, category, description, signed amount/currency, source type, recurrence id if applicable, adjustment, override flag and account/movement classification |
| Application settings | versioned local preferences, including theme and backup configuration; never plaintext credentials |
| Change audit / undo | operation id, timestamp, actor/source, entity references and before/after values sufficient to reverse bulk operations, protected as financial data |
| FX rate | source and target currency, effective date, precise rate and user-provided provenance; use only when explicitly selected |

Seed editable categories and subcategories: Income (Salary, Freelance,
Investments, Other Income); Housing (Rent, Mortgage, Property Taxes, Home
Maintenance); Transportation (Car Loan, Fuel, Insurance, Maintenance);
Utilities (Electricity, Water, Internet, Phone); Food (Groceries, Restaurants);
Lifestyle (Entertainment, Subscriptions, Shopping, Travel); and Financial
(Savings, Investments, Loan Interest, Banking Fees). Category names alone do not
determine whether a movement is spending, a transfer or a savings allocation.

## Invariants and lifecycle

- Each transaction belongs to one account and has that account's currency;
  original rows and imported source remain immutable. Corrections, categories,
  rules, and undo are auditable without rewriting source data.
- Internal transfers and card settlements link the participating account
  movements; unmatched movements remain visible and are not assumed to be a
  second expense. Refunds and reversals link to their original transaction
  where known. Reconciliation records matching decisions and adjustments.
- Rules have deterministic priority and explain conflicts. A manual category
  is never overwritten by automatic or retroactive rule application.
- Recurrence detection is staged as suggestions; only confirmed, active
  definitions can generate forecasts. A deleted or edited rule/template does
  not erase historical provenance.
- Scenario entries are independently owned; duplication copies configuration
  and entries, not mutable shared state. A unique scenario/entry identity prevents
  repeated regeneration from silently duplicating or overwriting overrides.
- Stage imports without committing ledger rows. On confirmation, validate the
  whole batch and atomically persist batch, source, accepted rows, decisions and
  transactions; cancellation or failure rolls all of them back. Define and report
  excluded, rejected, imported and reviewed-duplicate counts separately.
- Foreign keys must be enabled for every SQLite connection. Define restrictive
  deletion and archival behavior per relationship; never cascade-delete source
  audit history unintentionally. Validate migrations and restoration across
  supported versions before release.

Card billing-cycle semantics, duplicate confidence thresholds, FX selection
policy, and the final encrypted storage format remain approval decisions.
