> Project: Ybud

Verified: 2026-12-18

The as-built sections and the Platform and Import area map rows were reviewed and
accepted by Felipe on 2026-12-18. Sections that describe planned behavior
(encryption, backups, releases, unbuilt areas) remain proposed.

## Stack
The M2 foundation and M3 staging slice use React 19.3.1, TypeScript 6.0.3, Vite
8.4.2, Tauri 2.13.0, Rust 1.100.1, and bundled rusqlite 0.43.0. Statement
review uses csv 1.4.0, calamine 0.32.0, and zip 4.6 in Rust. Vitest 5.1.2 and
jsdom 31.0.1 exercise the frontend flow. The npm and Cargo lockfiles pin the resolved
graph. React is presentation, Rust owns parser/state services, and SQLite
repositories are planned to persist production data. SQLite is currently
unencrypted and used by the in-memory foundation check and synthetic
persistence tests; no real-data connection is opened.

The stack built and launched on Windows 11. macOS Apple Silicon remains
unvalidated on its target environment.

## Folder layout
Current layout:
- `src/`: React/TypeScript Tauri shell, light/dark styles, and `import/` staged-review modules.
- `src-tauri/src/`: Tauri entry point, IPC commands, persistence boundary, parsers, and in-memory import state.
- `src-tauri/migrations/`: numbered SQLite migration SQL.
- `index.html`, `vite.config.ts`: static shell and Vite build.
- `scripts/`: docs and foundation test runners.
- `docs/`: KEEL requirements, architecture, plans, decisions, and release gates.

## Commands
```text
npm install
npm run typecheck
npm run test:import
npm run build
npm run tauri dev
npm run tauri build -- --no-bundle
npm run test:foundation
python scripts/check-docs.py
```

## Data model & APIs
Use stable opaque IDs, foreign keys, explicit constraints, and transactional
writes. Money is a signed integer minor unit plus currency and exponent. Dates
are ISO calendar dates and timestamps are UTC.

Core production entities are institutions, accounts, import templates/batches/sources/rows,
transactions and classifications, categories and rules, tags, recurring
definitions and sources, budgets, projection scenarios and entries, application
settings, audit/undo records, and FX rates. Import batches stage before atomic
commit; source records remain immutable; scenario state is independently owned.

A recurrence definition retains its original calendar anchor, frequency,
estimated-posting policy, estimation method, historical reference period, and
currency. Projected occurrences are immutable historical facts once realized
and otherwise store their definition ID, scheduled/estimated dates, amount,
method, reference period, and override state. Quarter and annual dates derive
from the anchor, not the previous adjusted occurrence.

The frontend calls `list_synthetic_accounts`,
`parse_statement_batch`, `update_statement_mapping`, `save_staged_batch`, and
`cancel_staged_batch`. The frontend never accesses SQLite or the filesystem
through a Tauri capability. Browse/drop bytes cross IPC only after the UI
enforces CSV/XLSX extension and size limits; Rust repeats those safety checks.

The approved import slice is session-only. Rust managed state owns the selected
source bytes, parsed files, mappings, duplicate decisions, and saved staging
result until cancellation or process exit. A Save atomically replaces the
current in-memory staged result; it does not create `import_batches`,
transactions, or other durable rows. Reopening the app discards staging.
Per-file input is limited to 20 MiB and aggregate input to 50 MiB. CSV and XLSX
parsing is limited to 64 columns and 100,000 rows per file. Only 50 rows per
file cross IPC in a preview. XLSX archive expansion is preflighted across at
most 1,000 entries before Calamine parses shared strings or worksheets. A single
50 MiB retained-expansion budget is shared across every parsed file in the batch.
Raw values are retained in memory and are never
logged. Equal mapped values create a candidate that requires an explicit Keep or
Skip decision and never auto-suppress a row. Saved staging retains those
decisions beside the live-session source for later commit work.

Import as built (from code, 2026-12-17; accepted 2026-12-18; `src-tauri/src/import.rs`,
`src/import/`):
- Mapping covers only date, description, and amount. Header aliases are
  detected automatically, the user can remap each file, and the three columns
  must differ. Mapped values stay text: no date, amount, sign, or currency is
  parsed, and the account currency is not applied.
- CSV: a header row and at least 1 data row are required; cells are trimmed; a
  blank record or a row with a different column count rejects the file. XLSX:
  only the first worksheet is read; a data row with values beyond the header
  columns rejects the file; error cells become `#ERROR`; numbers and dates
  become text. File names keep only their base name, without control
  characters, up to 120 characters.
- A file that fails to parse stays in the batch with its error and its source
  bytes; the batch cannot be saved until it is removed or fixed.
- Duplicate candidates are found only inside the current batch, never against
  stored data. The key is the trimmed date, the lowercased description, and the
  amount text, so differently formatted equal values do not match. Each later
  match is paired with the first occurrence. The decisions are Keep or Skip;
  Skip only records the decision and the saved row count still includes the row.
- Save checks every row, not only the 50 previewed rows, and needs a decision for
  every candidate. A failed Save keeps the previous saved batch. A new parse
  replaces the draft but keeps the previous saved batch until the next Save or
  Cancel; Cancel clears both.
- The frontend preselects no account: Open review stays disabled until the user
  chooses one, and Cancel or Stage another clears the choice (changed
  2026-12-18 to match the accepted DESIGN). File bytes cross IPC as a JSON
  array of numbers.

`0001_init.sql` creates only the `schema_migrations` record. The second migration
creates a separately named `synthetic_accounts` table with no balance or financial
ledger fields. The application still opens only an in-memory database for its
health check; a temporary file is opened only in the synthetic reopen test.
Neither path is a production account store. Migrations, deterministic synthetic
fixtures, and their writes must be idempotent or atomic.

As built (from code, 2026-12-17; accepted 2026-12-18): `persistence::initialize` enables
foreign keys and applies every migration in one transaction, so a failing
migration rolls back all of them. `health_check` runs that migration and the
synthetic seed on a fresh in-memory database; no frontend code calls it.
`list_synthetic_accounts` builds a fresh in-memory database on every call and
returns two fixed records, `synthetic-checking` (USD, exponent 2) and
`synthetic-credit-card` (EUR, exponent 2). Nothing persists between calls or
app runs.

## Auth & security
There is no login or network account. The release boundary protects statements,
raw files, database/journal/WAL/temp files, audit history, projections, backups,
and keys against casual offline access to a copied or lost device. SQLite alone
does not provide encryption.

Before real financial data or release, select and verify a maintained
SQLite-compatible encryption mechanism, OS key-store integration, optional
passphrase design, and irreversible-loss or recovery behavior. Restrict Tauri
IPC, navigation, file access, and resource use. Never execute imported content,
store plaintext secrets, or put statements in diagnostics.

As built (from code, 2026-12-17; accepted 2026-12-18): `src-tauri/capabilities/default.json`
grants only `core:default` to the `main` window; no filesystem, dialog, shell,
or HTTP plugin is installed. The content security policy in
`src-tauri/tauri.conf.json` limits scripts, styles, images, and fonts to the app
itself and allows connections only to Tauri IPC. The release profile in
`src-tauri/Cargo.toml` strips symbols and aborts on panic.

## Hosting & deployment
This is a local desktop application. There is no server or required cloud
hosting. Target standard Tauri installers for macOS on Apple Silicon and Windows
11 x64. Intel macOS is optional. A local package must install and run without
development tools.

Release channels are local builds and manually distributed personal installers,
optionally stored in private versioned storage. Initial personal-use builds may
be unsigned and must document OS warnings and legitimate installation steps;
they must never bypass platform security. Apple Developer enrollment and Windows
signing certificates are not initial requirements. The architecture must allow
signing later without a redesign.

Updates are manual installations, not update servers or automatic downloads.
Updating must preserve the SQLite database and settings, apply migrations, and
never silently overwrite or delete financial data. Use semantic versions,
beginning with 0.1.0 for development and 1.0.0 for the first stable personal
release. Do not add CI/CD, public stores, registration, licensing, subscription,
or telemetry infrastructure without approval.

## Environment facts
- This repository is a Git clone; work happens on branch `main`.
- Node.js 22.22.2 and npm 10.9.7 run the frontend.
- Rust 1.100.1 and Cargo 1.100.1 use the stable MSVC toolchain.
- Visual C++ Build Tools 17.14.37906.3 and WebView2 158.0.4370.61 are present for Windows 11.
- React 19.3.1, TypeScript 6.0.3, Vite 8.4.2, Tauri 2.13.0, and rusqlite 0.43.0 are locked.
- Session-only statement staging is implemented; no production account, durable
  import, port, or remote service is configured.
- No secrets or `.env` values are required in Phase 1.
- `npm run tauri dev` serves the frontend from Vite at `http://localhost:1420`; the app identifier is `com.felipecaparelli.ybud`, version 0.1.0.

## Operations
Logging and diagnostics must omit statements, original rows, keys, and secrets.
Manual and automatic encrypted backups use consistent snapshots, user-selected
locations, retention rules, and atomic restore. Restore validates decryption,
integrity, and schema before replacement and preserves existing data on failure.
Test wrong keys, interrupted writes, corruption, migration failure, offline
launch, restart persistence, and backup/restore on both target platforms.
Before a potentially destructive upgrade migration, create and verify a
recoverable backup.

Manual backup is always available. Optional automatic backups may retain the
latest 7 daily and 4 weekly backups in a user-selected local folder. A backup
contains encrypted data, schema metadata, and recovery material only under the
approved key design. Restore validates decryption, integrity, and schema support,
runs migration as a dry run, and atomically replaces only after validation.

### Known traps
- Never describe SQLite as encrypted storage without a verified encryption implementation and key lifecycle. Source: ADR-002.
- Never treat an equal account/date/amount/description tuple as a proven duplicate. Source: ADR-003.
- Never count a card purchase, card settlement, internal transfer, or refund as duplicate spending. Source: `docs/SPEC.md`.

## Testing
- What must be tested: precise money, import atomicity, duplicate review, categories and undo, recurrence, scenarios, currencies, encryption, backups, recovery, accessibility, and offline persistence.
- Tools: npm, TypeScript, Vite, Vitest/jsdom, Cargo, Rust's built-in test harness, and Python 3.8+ for docs.
- Minimum bar: targeted tests and docs check; affected-area plus what-if edge cases for Shared changes; full regression before release.
- Docs check: `python scripts/check-docs.py`. The script writes `test-results/docs.md` and `test-results/status.md`.
- Checked, not secrets (developer decision; docs check 9 skips these lines): (none)
- Full regression command: `npm run test:foundation`. It runs, in order: type-check, import UI tests, frontend build, all Rust tests, the Windows release build, a 5-second launch smoke of the release executable, and the docs check; it writes `test-results/latest.md`. The Platform area has no command that runs only its tests.
- Stronger checks: what-if cases for Shared changes and releases.

### Area map
One row exists per planned area. A filled row describes only the behavior of its approved ready card.
The Platform and Import rows were updated from code by the as-built review on 2026-12-17 and accepted by the developer on 2026-12-18. Rows with Confidence Inferred describe planned areas that have no code yet.

| Area | Code (folders or files) | Entry points | Tests | Command (this area only) | ACs | Depends on | Confidence | Verified |
|---|---|---|---|---|---|---|---|---|
| Import | `src/import/`, `src-tauri/src/import.rs` | `src/import/ImportDashboard.tsx`, `parse_statement_batch`, `update_statement_mapping`, `save_staged_batch`, `cancel_staged_batch` | `src/import/tests/ImportDashboard.test.tsx`, `src-tauri/src/import.rs` | `npm run test:import`; `cargo test --manifest-path src-tauri/Cargo.toml import::tests` | AC-1, AC-2, AC-3, AC-22, AC-23, AC-24, AC-25, AC-26, AC-27, AC-28, AC-45, AC-46 | Domain, Platform, Security | High | 2026-12-18 |
| Transactions | (Not implemented) | (Not implemented) | (Not implemented) | (Not established) | AC-4, AC-5, AC-13, AC-14, AC-15, AC-16, AC-17, AC-18, AC-19, AC-21 | Domain, Persistence | Inferred | |
| Recurrence | (Not implemented) | (Not implemented) | (Not implemented) | (Not established) | AC-6, AC-7, AC-34, AC-35 | Transactions, Domain | Inferred | |
| Planning | (Not implemented) | (Not implemented) | (Not implemented) | (Not established) | AC-8, AC-9, AC-10, AC-20, AC-29, AC-36, AC-37, AC-38, AC-39 | Transactions, Recurrence, Domain | Inferred | |
| Platform | `src/`, `src-tauri/`, `scripts/tauri.mjs`, `scripts/launch-smoke.mjs` | `src/main.tsx`, `src/App.tsx`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `health_check`, `list_synthetic_accounts` | `src-tauri/src/persistence.rs`, `src-tauri/src/synthetic_accounts.rs`, `scripts/launch-smoke.mjs` | `npm run test:foundation` (full suite only) | AC-11, AC-12, AC-30, AC-31, AC-32, AC-33 | Docs, Persistence, Security | High | 2026-12-18 |
| Capture | (Not implemented) | (Proposed Chrome extension and Gmail integration) | (Not implemented) | (Not established) | AC-40, AC-41, AC-42, AC-43, AC-44 | Import, Platform, Security | Inferred | |
| Docs | `scripts/check-docs.py`, `scripts/test.mjs` | | `scripts/check-docs.py` | `python scripts/check-docs.py` | | | High | |

## Links to diagrams
(Not documented yet.)
