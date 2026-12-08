# Financial calculation contract

These are proposed domain rules, to be implemented as deterministic shared
services and verified with labeled fixtures. Reports, dashboard and projections
must use the same definitions, not independently recompute totals.

## Money and actuals

Use integer minor units with an explicit currency and exponent; reject overflow,
unsupported precision, and ambiguous input. Parse source signs, decimal
separators and debit/credit conventions using explicit mapping settings. An
account movement is positive for an inflow and negative for an outflow;
expense and income report totals are positive magnitudes after refunds or
reversals. A refund reduces the original expense category, not income.
No arithmetic combines currencies without a user-selected rate, effective date,
rounding rule and provenance. Until then, show separate currency totals.

## Cash, spending and debt

- External income and purchase spending affect the budget. A savings
  allocation is tracked separately and is not an expense.
- Internal transfers between tracked cash accounts affect each account balance
  but net to zero in consolidated cash. External transfers and unmatched items
  require classification rather than silently being treated as internal.
- Card purchases create spending and increase a separate card liability; they
  do not decrease cash until payment. A card payment reduces cash and liability
  but is not a second expense. Interest and fees are expenses; principal
  repayment is not. Refunds reverse the relevant spending and liability/cash
  movement. Do not infer settlement matches without review.
- For example, a $300 card grocery purchase followed by a $300 payment is
  $300 food spending, a $300 liability increase then decrease, and a $300 cash
  outflow at payment; it is not $600 spending. A forecast containing both
  purchases and payment must preserve those distinct dates and flows.

## Projection definitions

For each month and currency, with opening and closing values from the account
movement ledger:

| Measure | Definition |
|---|---|
| Income | external forecast income |
| Expenses | forecast spending, including card purchases and interest, excluding internal transfers, card principal settlement and savings allocations |
| Net cash flow | income − expenses (budget measure, not necessarily change in cash when credit is used) |
| Planned savings | allocations to savings, shown separately |
| Unallocated cash flow | income − expenses − planned savings |
| Consolidated closing cash | opening tracked cash + external cash inflows − external cash outflows; internal cash transfers net to zero; card purchases do not move cash until settlement |
| Account closing balance | opening account balance + dated inflows − dated outflows; card balances/liabilities are shown separately |

Planned savings transferred between tracked cash accounts changes account
balances, not consolidated cash. Cash-flow forecasts must also include external
debt principal payments and cash movements not classified as budget spending.
For untracked counterparties, do not assume an internal transfer nets to zero.
Savings rate and favorable/unfavorable variance must state their denominator,
sign convention, and treatment of zero income.

## Recurrence and scenarios

Suggest weekly, biweekly, monthly, quarterly, and annual candidates from
description, amount and dates; a candidate is never forecast before confirmation.
Allow fixed amounts or variable mean, median, most recent, user-entered and
percentage-adjusted estimates with an explicit reference period and rounding.
Insufficient history must be disclosed rather than guessed. Calendar rules for
month ends, leap days, posting-day shifts, and inclusive start/end dates must be
specified and fixture-tested before implementation.

Scenarios are independent snapshots. Each entry identifies its source
(historical estimate, confirmed recurrence, manual or formula), adjustments,
currency and manual override. Regeneration must preserve overrides, avoid
duplicates and never mutate another scenario. Support single-month and future
edits, percentage adjustments, additions, deletion and scenario comparison.
Actual versus plan compares the same month, currency and category; income above
plan is favorable, spending above plan unfavorable, with refunds and excluded
transactions handled consistently.

## Required fixtures

Test exact monthly and annual totals, rounding and overflow, cross-year
recurrences, missing history, transfers and unmatched transfers, the card
purchase/payment example above, refunds, savings, account versus consolidated
cash, different currencies, scenario independence and manual overrides.
Expected values must be independently specified, not derived by the code tested.
