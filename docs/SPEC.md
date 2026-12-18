> Project: Ybud

Verified: 2026-12-08 for AC-1 through AC-3 only. All other migrated
requirements remain proposed.

## Goals
> PROPOSED 2026-12-08 (Documentation migration): build an offline-first,
> single-user desktop planner for macOS, including Apple Silicon, and Windows 11.
> The MVP must cover importing, organizing, planning, reporting, and recovery.

## Users
> PROPOSED 2026-12-08 (Documentation migration): one local user who wants to
> understand transactions, recurring payments, cash flow, liabilities, and
> future financial scenarios without a required account or network service.

## Glossary
> PROPOSED 2026-12-08 (Documentation migration):
> - **Actual:** an imported or manually entered historical account movement.
> - **Account movement:** a signed change to one account balance.
> - **Import batch:** one staged, reviewable file import committed atomically.
> - **Scenario:** an independent forecast configuration and set of entries.
> - **Consolidated cash:** tracked cash after internal transfers net to zero.
> - **Recurrence candidate:** a detected pattern that is not a forecast until confirmed.

- **Spending:** budget-recognized purchases and charges, separate from cash movement.
- **Cash flow:** money entering or leaving a financial account.
- **Liability:** an outstanding amount owed to a card issuer or lender.
- **Verified duplicate:** a transaction whose identity is conclusively established by account and stable external identity.
- **Duplicate candidate:** a similarity-based match that requires user review.

### Retired names and IDs
- (none)

## Features & user stories
> PROPOSED 2026-12-08 (Documentation migration):
> ### Import
> As a user, I can select an account and a CSV or XLSX statement, review detected
> mappings and rows, resolve uncertain duplicates, and commit or cancel the batch.
>
> ### Organize
> As a user, I can browse, filter, select, edit, categorize, tag, and undo changes
> to transactions. Rules require deterministic priority and never override a
> manual category.
>
> ### Recurrence
> As a user, I can confirm recurring candidates and use fixed or labeled
> variable estimates in projections.
>
> ### Planning
> As a user, I can create independent scenarios, edit future values, compare
> cash and liabilities, and preserve manual overrides during regeneration.
>
> ### Reports and recovery
> As a user, I can reconcile balances and cash flow, see planned versus actual
> results, export selected reports, and back up and restore encrypted data.

> PROPOSED 2026-12-08 (Future feature: browser and email capture):
> ### Browser and email capture
> As a user, I can select an email visible in a browser tab, review extracted
> expense or income details in a Chrome extension, edit uncertain fields, and
> explicitly send the reviewed draft to Ybud's staging flow.

## Constraints
> PROPOSED 2026-12-08 (Documentation migration):
> - Money uses signed integer minor units with currency and exponent.
> - No arithmetic combines currencies without a selected rate, date, rounding rule, and provenance.
> - Real financial data and release are blocked until encryption, key lifecycle, and recovery are implemented and verified.
> - The application is offline by default and sends no analytics or unsolicited data.
> - UI interactions must support keyboard use, accessible controls, and light/dark themes.
> - Original import sources, decisions, and audit history remain immutable and auditable.

- The MVP does not fetch FX rates. A user may enter a rate with source and effective date.
- Original amount and currency are always retained. A conversion uses the stored rate and rounding rule; a missing required rate leaves totals separated or blocks consolidation.
- PDF text extraction and OCR are excluded from the MVP.
- The supported installer targets are macOS Apple Silicon and Windows 11 x64. Intel macOS is not required initially.
- Personal-use local builds may be unsigned. Security warnings and legitimate installation steps are documented rather than bypassed.
- Updates are manual. Installing a newer version preserves data and settings, applies migrations, and creates a recoverable backup before a potentially destructive migration.
- Manual backup is always available. Automatic backups are optional and use a user-selected local folder.
- The default retention keeps the latest 7 daily and 4 weekly backups and remains user-configurable.
- An encrypted backup contains the data, schema metadata, and key material needed for a trusted-device restore only when valid recovery material is available.
- Restore validates decryption, integrity, supported schema version, and migration in a dry run before atomic replacement.
- Wrong keys, corruption, unsupported versions, and interrupted writes preserve the current database and show recovery options.
- Local financial data uses encrypted SQLite-compatible storage.
- A random database key is wrapped by the supported macOS Keychain and Windows platform-protection mechanisms.
- An optional user passphrase may add a protection layer.
- The application presents key loss as irreversible unless a separately stored recovery key is implemented and verified.

## Acceptance criteria & test cases
Accepted 2026-12-08 by Felipe.

### Import - Area: Import
- **AC-1:** Given a mapped valid statement, when the user commits it, then the complete batch persists atomically and a failure or cancellation leaves no partial ledger rows.
- **AC-2:** Given an uncertain duplicate, when equal-value transactions may be different, then the user reviews and explicitly imports or skips the candidate.
- **AC-3:** Given invalid rows or a parser error, when import preview runs, then sanitized errors are shown and the original source remains available.

> PROPOSED 2026-12-17 (Claude Code, as-built review): add AC-45 and AC-46. Inferred from code, needs developer review.
> - **AC-45:** Given a statement selection, when a file is not CSV or XLSX, is empty, or is larger than 20 MiB, the batch is larger than 50 MiB, a file has more than 64 columns or 100,000 data rows, or an XLSX archive has more than 1,000 entries or expands beyond the 50 MiB batch budget, then the problem is shown with a sanitized message and the batch cannot be saved.
> - **AC-46:** Given a CSV with a blank record or a row whose column count differs from its header, or an XLSX data row with values beyond its header columns, when the file is parsed, then the file is rejected with the row number where known; only the first XLSX worksheet is read.
> Reason: these rules exist in code but in no requirement. Code: src-tauri/src/import.rs, src/import/ImportDashboard.tsx.

> PROPOSED 2026-12-08 (Documentation migration; AC-1 through AC-3 accepted separately):
> ### Organize - Area: Transactions
> - **AC-4:** Given selected transactions, when the user applies a bulk category or rule, then the operation is auditable, undoable, and a manual category has precedence.
> - **AC-5:** Given linked account transfers, card settlements, and refunds, when reports calculate, then they are counted once and their effects on cash, spending, and liabilities remain distinct.
>
> ### Recurrence - Area: Recurrence
> - **AC-6:** Given a suggested recurrence, when it is not confirmed, then it cannot generate forecast entries.
> - **AC-7:** Given cross-month, year, or leap-day boundaries, when recurrence dates are generated, then documented calendar rules produce deterministic results.
>
> ### Planning and reports - Area: Planning
> - **AC-8:** Given a scenario edit or regeneration, when projections update, then other scenarios and manual overrides remain unchanged.
> - **AC-9:** Given different currencies, when totals are shown without an explicit conversion selection, then amounts remain separate.
> - **AC-10:** Given independently labeled fixtures, when financial calculations run, then reports, dashboard, and projections use the same exact totals and rounding.
>
> ### Security and recovery - Area: Platform
> - **AC-11:** Given a supported platform and an installed release, when the application runs offline, then data persists across restart without unsolicited network access.
> - **AC-12:** Given backup, wrong key, corruption, interrupted write, and restore cases, when recovery runs, then valid data restores atomically and failure preserves the existing data.

### Financial accounting and reconciliation - Areas: Transactions, Planning
- **AC-13:** Given a credit-card purchase, when it posts, then spending and card liability increase while cash remains unchanged.
- **AC-14:** Given a credit-card payment, when it settles, then cash and card liability decrease and spending does not increase again; previously posted interest is not charged twice.
- **AC-15:** Given a credit-card refund, interest, fee, loan principal payment, or card principal repayment, when it posts, then the separate spending, cash, and liability effects follow the explicit transaction rule and preserve the audit trail.
- **AC-16:** Given an internal transfer, when both account movements match, then neither income nor expense changes; both account records remain and are linked.
- **AC-17:** Given a missing transfer counterpart or unclassified movement, when a statement is imported, then the known cash movement remains visible with a reconciliation status and is never silently converted to expense.
- **AC-18:** Given billing-cycle opening balance, posted purchases, interest, fees, payments, refunds, adjustments, and reported closing balance, when reconciliation runs, then the expected liability is computed and any discrepancy is shown without automatic correction.
- **AC-19:** Given pending and posted transactions, transaction and posting dates, statement dates, and current and statement balances, when reports are generated, then each value is used only in its correct reporting window.
- **AC-20:** Given historical and projected credit-card activity, when spending and cash-flow projections are calculated, then purchases and payments remain separate by month, existing liabilities are included, and no projected expense is duplicated.
- **AC-21:** Given a change to an already reconciled transaction, when it is saved, then prior decisions remain in the audit trail and affected reconciliation is identified.

### Duplicate detection and import safety - Area: Import
- **AC-22:** Given the same account and a verified stable external transaction or bank reference plus consistent amount, currency, direction, and no conflicts, when the same transaction is reimported, then Ybud may skip the incoming record and audit the decision without modifying the existing transaction.
- **AC-23:** Given only similarity such as account, amount, date, and description, when two records may be distinct, then Ybud preserves both and requires explicit review before suppression.
- **AC-24:** Given different external IDs, different accounts or currencies, a pending/posted pair, refund, reversal, split, installment, repeated subscription, or overlapping statement, when duplicate detection runs, then the case is reviewable and is never automatically suppressed.
- **AC-25:** Given a duplicate candidate, when the user chooses Keep Both, Skip New, Link Records, Review Later, or a confirmed bulk action, then the chosen result and matching evidence are preserved in the import audit.
- **AC-26:** Given account-level records for a credit-card payment, checking withdrawal, or internal transfer, when matching runs, then duplicate detection does not remove either side; transfer or liability linkage preserves both records.
- **AC-27:** Given a confidence score, when it prioritizes candidate review, then the score alone cannot authorize suppression; verified identity is still required.
- **AC-28:** Given overlapping statements, missing or conflicting identifiers, lifecycle changes, or partial refunds, when import completes, then legitimate records remain available and balances, audit, and projections stay consistent.

### Currency and personal desktop release - Areas: Planning, Platform
- **AC-29:** Given a user-entered FX rate with source and effective date, when conversion runs, then the original amount and currency remain unchanged and consolidated totals use the selected rounding rule; without a required rate, totals stay separate or conversion is blocked.
- **AC-30:** Given a PDF or OCR input, when the MVP runs, then the feature is reported as unsupported without an external service or hidden processing.
- **AC-31:** Given a macOS Apple Silicon or Windows 11 x64 target machine, when a standard unsigned local Tauri package is installed, then the application launches offline without development tools, with security warnings documented.
- **AC-32:** Given an existing database and settings, when a manual upgrade runs, then data survives, required migrations run, and a recoverable backup exists before a potentially destructive migration.

### Backup and recurrence - Areas: Recurrence, Planning, Platform
- **AC-33:** Given a manual or automatic backup, when retention or restore runs, then encrypted backups are consistent, the latest 7 daily and 4 weekly defaults are enforced when enabled, and invalid restore input never replaces the current database.
- **AC-34:** Given weekly, biweekly, monthly, quarterly, annual, or last-day-of-month recurrence, when a scheduled day is missing, then the occurrence uses that month's last valid day, while the original anchor remains unchanged and quarterly/annual dates are recomputed from it.
- **AC-35:** Given a weekend recurrence, when projection runs, then no shift occurs by default; optional previous/next business day applies Monday-Friday only and keeps scheduled, estimated-posting, and actual-posting dates separate.
- **AC-36:** Given confirmed historical occurrences, a selected 3/6/12/all/custom period, and the average, median, last, manual, or percentage method, when an estimate is generated, then it uses only linked same-currency records, excludes duplicates and canceled entries, reports its method and observation count, and permits month overrides.
- **AC-37:** Given zero, one, two, or at least three observations, when recurrence is estimated, then no amount is invented with zero; one or two use limited-history warnings; three or more allow every supported method; and manual input is always available.
- **AC-38:** Given money and date boundaries, when recurrence calculates, then it uses integer minor units or exact decimal arithmetic, currency precision and ROUND_HALF_UP only at final output, with start inclusive and end exclusive without timezone changes.
- **AC-39:** Given a generated or edited recurring occurrence, when scenarios update, then recurrence ID, dates, amount, currency, method, reference period, and override state are preserved; this-only, this-and-future, and definition edits stay isolated per scenario and never modify history.

> PROPOSED 2026-12-08 (Future feature: browser and email capture):
> ### Browser and email capture - Areas: Capture, Import, Platform
> - **AC-40:** Given an email visible in a browser tab, when the user explicitly selects content and requests capture, then a Chrome extension opens a review draft without sending, committing, categorizing, or suppressing a financial record automatically.
> - **AC-41:** Given an extracted email draft, when uncertain or missing fields exist, then the review shows amount with currency and exponent, date, direction, account, description, confidence, and source provenance as separately editable values; money remains exact.
> - **AC-42:** Given a reviewed browser payload, when Ybud receives it, then only a size-limited and schema-validated draft enters the existing staging flow; malformed, stale, unauthorized, or unavailable-destination payloads fail safely without ledger changes.
> - **AC-43:** Given any optional Gmail automation, when it is enabled, then access is disabled by default, uses the least privilege required, explains its scope and revocation path, and creates only reviewable drafts; it never commits a transaction without explicit Ybud confirmation.
> - **AC-44:** Given a captured draft, when the source email, browser page, connection, or selected field changes before transfer, then Ybud or the extension identifies the stale source or failed handoff and keeps the user's existing staged data unchanged.

## Non-goals
- PDF text extraction and optional local OCR.

> PROPOSED 2026-12-08 (Documentation migration):
> - Bank synchronization, cloud synchronization, mandatory accounts, analytics, or automatic transmission.
> - AI categorization and advanced savings goals.
> - Treating SQLite alone as encrypted storage.

> PROPOSED 2026-12-08 (Future feature: browser and email capture):
> - Automatic posting of browser- or Gmail-derived financial records.

## Open questions / assumptions
> PROPOSED 2026-12-08 (Future feature: browser and email capture):
> - FQ-1: Which local communication and authentication boundary should connect
>   the Chrome extension to the Ybud desktop app?
> - FQ-2: Should Gmail automation begin with page actions, a Gmail add-on, or a
>   Gmail API integration with explicit read-only authorization?
> - FQ-3: What source content may be retained as provenance after transfer, and
>   what must be redacted or discarded?
> - FQ-4: Will the first release support arbitrary web pages or Gmail only?

The Q-1 through Q-8 answers are incorporated into the accepted constraints and
AC-13 through AC-39 above. Source: developer answers on 2026-12-08.
