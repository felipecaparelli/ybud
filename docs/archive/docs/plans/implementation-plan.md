# Implementation plan and approval gate

Status: Phase 1 proposal; approval required before application code. The
repository has only a README and these Phase 1 documents, with no established
build, test, application or CI setup. No implementation or platform validation
has been performed.

## Phase 1: discovery and architecture

Review the architecture, schema, financial rules, security and ADRs with the
product owner. Direct access to vendor documentation was blocked, so verify
current official platform, dependency, packaging, signing and encryption
documentation before approving technology choices. Record versions, supported
platforms, licenses, and results; test assumptions on macOS Apple Silicon and
Windows 11. **Stop here until explicit approval.**

Resolve or assign owners and due dates for:

1. Encryption implementation, OS key storage, optional unlock and recovery.
2. Credit-card billing cycles and reconciliation, including unmatched transfers.
3. Duplicate confidence criteria and what constitutes an explicit review.
4. FX rate source, date selection, rounding and missing-rate behavior.
5. PDF/OCR scope and local dependency footprint for a later release.
6. Installer formats, signing, notarization, distribution and update policy.
7. Backup retention, key portability, restore verification and corruption recovery.
8. Recurrence calendar rules, estimator rounding, and insufficient-history UX.

## Delivery after approval

| Phase | Deliverables | Targeted exit checks |
|---|---|---|
| 2. Foundation | Tauri/React shell, accessible navigation, themes, onboarding, accounts, Rust domain boundaries, SQLite and versioned migrations | Build and launch on both targets; account persistence and migration tests; restrict capabilities. Use synthetic data until secure storage is verified. |
| 3. Import | CSV/XLSX adapters, mapping detection and editing, templates, preview, corrections, exclusions, duplicate review, provenance and atomic commit | Fixtures for locale/sign/date parsing, missing/invalid files, duplicates, repeated import, cancellation and rollback; original source preserved. |
| 4. Transactions | Filterable table, bulk actions and undo, editable categories/tags, rule management and retroactive application | Tests for multi-select, audit/undo, conflict explanations and manual-category precedence. |
| 5. Recurrence | Suggestions and explicit confirmation, linked transactions, fixed/variable estimators and overrides | Tests for frequency/date boundaries, estimation, insufficient history, confirmation and card settlements. |
| 6. Planning | 3/6/12/24/custom horizons, independent scenarios, editable entries, allocations, cash and liabilities | Deterministic calculations, account/consolidated cash, card purchase/payment, refunds, FX isolation, year transitions and override preservation. |
| 7. Dashboard and reports | Balances, income, expenses, savings, trends, upcoming payments, alerts, planned vs actual and exports | Reconcile all reports against shared calculation fixtures; accessibility and export safety checks. |
| 8. Release hardening | Complete and verify encryption, OS key handling, encrypted backups/restore, installers, signing and release validation | Run security and recovery tests on both targets, launch installed builds offline, validate upgrade and restart persistence, and meet production acceptance criteria. |

Phase 8 must not defer security for real-user data: encrypted storage, key
management and recovery must be implemented and verified **before** real financial
data is used or any MVP is released. Backup/restore is an MVP requirement, not a
post-release feature. Later PDF/OCR, bank sync, cloud sync, AI categorization
and advanced savings goals require separate approval.

## Cross-phase quality gates

- Test precise money, transfers, card liabilities, refunds, currencies and
  scenario independence with independently labeled expected results.
- Test accessibility, keyboard use, themes, persistence and migrations; test
  failures and recovery, not just happy paths.
- Use synthetic financial fixtures; protect raw data and avoid sensitive logging.
- Review dependencies and their licenses/advisories, least-privilege capabilities,
  encryption coverage and backups before release.
- At each phase end report features, files, tests and results, limitations, risks
  and the next phase. Do not describe planned controls as implemented.

## Production acceptance

On each supported OS, install and launch offline; create an account; map and
review a CSV; commit and audit it; bulk categorize and apply rules; confirm
recurrences; create and edit a 12-month forecast; duplicate and compare a
scenario; review totals and balances; restart with data intact; and successfully
back up and restore. Automated financial-calculation tests must pass.
