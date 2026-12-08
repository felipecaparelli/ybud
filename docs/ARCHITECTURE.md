> Project: Ybud

Verified: Not reviewed. Architecture below is proposed.

## Stack
The M2 foundation uses React 19.3.1, TypeScript 6.0.3, Vite 8.4.2, Tauri 2.13.0,
Rust 1.100.1, and bundled rusqlite 0.43.0. The npm and Cargo lockfiles pin the
resolved graph. React is presentation, Rust owns domain services, and SQLite
repositories are planned to persist data. SQLite is currently unencrypted and
used only by an in-memory migration test; no real-data connection is opened.

The stack built and launched on Windows 11. macOS Apple Silicon remains
unvalidated on its target environment.

## Folder layout
Current layout:
- `src/`: React/TypeScript Tauri shell and light/dark styles.
- `src-tauri/src/`: Tauri entry point, IPC health command, and persistence boundary.
- `src-tauri/migrations/`: numbered SQLite migration SQL.
- `public/`, `index.html`, `vite.config.ts`: static shell and Vite build.
- `scripts/`: docs and foundation test runners.
- `docs/`: KEEL requirements, architecture, plans, decisions, and release gates.

## Commands
```text
npm install
npm run typecheck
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

Core entities are institutions, accounts, import templates/batches/sources/rows,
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

The frontend currently calls one IPC command, `health_check`, which validates
the bundled SQLite migration against an in-memory connection. Future Tauri
commands expose only required account, import, classification, recurrence,
projection, and backup operations. The frontend never accesses SQLite directly.

`0001_init.sql` creates only the `schema_migrations` record and stores no
financial or user data. The test verifies idempotent migration application.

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
- This repository is in a Git worktree on branch `copilot/initial-definition-architecture-review`.
- Node.js 22.22.2 and npm 10.9.7 run the frontend.
- Rust 1.100.1 and Cargo 1.100.1 use the stable MSVC toolchain.
- Visual C++ Build Tools 17.14.37906.3 and WebView2 158.0.4370.61 are present for Windows 11.
- React 19.3.1, TypeScript 6.0.3, Vite 8.4.2, Tauri 2.13.0, and rusqlite 0.43.0 are locked.
- No staging, production, accounts, ports, or remote services are configured.
- No secrets or `.env` values are required in Phase 1.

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
- Tools: npm, TypeScript, Vite, Cargo, Rust's built-in test harness, and Python 3.8+ for docs.
- Minimum bar: targeted tests and docs check; affected-area plus what-if edge cases for Shared changes; full regression before release.
- Docs check: `python scripts/check-docs.py`. The script writes `test-results/docs.md` and `test-results/status.md`.
- Checked, not secrets (developer decision; docs check 9 skips these lines): (none)
- Full regression command: `npm run test:foundation`
- Stronger checks: what-if cases for Shared changes and releases.

### Area map
One row exists per planned area. Code and test cells remain unimplemented until their approved work starts.

| Area | Code (folders or files) | Entry points | Tests | Command (this area only) | ACs | Depends on | Confidence | Verified |
|---|---|---|---|---|---|---|---|---|
| Import | (Not implemented) | (Not implemented) | (Not implemented) | (Not established) | AC-1, AC-2, AC-3, AC-22, AC-23, AC-24, AC-25, AC-26, AC-27, AC-28 | Domain, Persistence, Security, Transactions | Inferred | |
| Transactions | (Not implemented) | (Not implemented) | (Not implemented) | (Not established) | AC-4, AC-5, AC-13, AC-14, AC-15, AC-16, AC-17, AC-18, AC-19, AC-21 | Domain, Persistence | Inferred | |
| Recurrence | (Not implemented) | (Not implemented) | (Not implemented) | (Not established) | AC-6, AC-7, AC-34, AC-35 | Transactions, Domain | Inferred | |
| Planning | (Not implemented) | (Not implemented) | (Not implemented) | (Not established) | AC-8, AC-9, AC-10, AC-20, AC-29, AC-36, AC-37, AC-38, AC-39 | Transactions, Recurrence, Domain | Inferred | |
| Platform | `src/`, `src-tauri/` | `src/main.tsx`, `src-tauri/src/main.rs` | `src-tauri/src/persistence.rs` | `npm run test:foundation` | AC-11, AC-12, AC-30, AC-31, AC-32, AC-33 | Docs, Persistence, Security | Inferred | |
| Docs | `scripts/check-docs.py`, `scripts/test.mjs` | | `test-results/docs.md` | `python scripts/check-docs.py` | | | High | |

## Links to diagrams
(Not documented yet.)
