# Ybud architecture proposal

Status: Phase 1 proposal, awaiting approval. No application, platform, or security
control has been implemented or verified in this repository.

## Context and scope

Ybud is an offline-first, single-user desktop planner for macOS (including Apple
Silicon) and Windows 11. The MVP centers on **Import → Organize → Plan**: accounts,
CSV/XLSX mapping and review, categorization, confirmed recurrence, editable
projections, reporting, and backup/restore. PDF/OCR, bank synchronization,
cloud sync, AI categorization, and advanced savings goals are later work.
No account, network service, analytics, or automatic data transmission is
required. External access, if ever added, requires explicit authorization.

The repository initially contains only a README; there is no existing application,
build system, migration system, test suite, or dependency lockfile to reuse.

## Proposed boundaries

1. **Presentation:** React and TypeScript views, accessible forms and tables,
   keyboard interaction, light/dark themes, and local UI state. shadcn/ui and
   Tailwind are candidates, Recharts for charts, and Zustand for client state.
   UI state is not the authoritative financial ledger.
2. **Application services:** Tauri commands expose narrowly scoped operations
   for accounts, imports, categorization, recurrence, projections, and backups.
   Validate all inputs and return actionable, non-sensitive errors. Commands
   coordinate transactions and authorization of file operations.
3. **Domain:** Rust types and deterministic services implement money, currency,
   account movements, categories, rules, recurrence, and projections. Historical
   actuals, confirmed recurring definitions, budgets, and scenarios are separate.
4. **Persistence:** SQLite repositories and versioned migrations enforce
   constraints and atomic changes. The encryption/key design is an unresolved
   release gate, not a feature already provided by SQLite.
5. **File adapters:** CSV and XLSX readers convert source cells into a staged
   representation; versioned, user-editable mapping templates convert that to
   canonical records. Bank-specific heuristics must not leak into domain rules.

The frontend talks to local Rust services, not directly to the database.
Restrict Tauri capabilities, file-system access, navigation, and IPC to the
minimum required. The import flow selects an account and file, detects probable
layout, lets the user edit mappings and rows, reviews uncertain duplicates, and
commits or cancels as one operation. Detection is never authoritative.

## UX and operations

The sidebar exposes Dashboard, Transactions, Accounts, Categories, Recurring
Payments, Budgets & Projections, Reports, and Settings. Onboarding guides account
creation and import. Tables support filters, multi-select, inline edits and
undo; suggestions and estimates are labeled and confirmation is explicit.
Backups and restore must be available before release. Diagnostics must not
include statement contents or secrets.

## Platform and dependency discovery

Tauri 2, React/TypeScript, Rust and SQLite are recommended candidates, not an
approved or pinned bill of materials. Validate current versions, licenses,
supported OS versions, Apple Silicon native builds, WebView prerequisites,
Rust/Node toolchains, migration and encryption integration, and each UI library
before adding dependencies. Official references to review:

- [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and
  [distribution](https://v2.tauri.app/distribute/).
- [Tauri capabilities](https://v2.tauri.app/security/capabilities/).
- [React installation](https://react.dev/learn/installation),
  [TypeScript](https://www.typescriptlang.org/docs/),
  [shadcn/ui](https://ui.shadcn.com/docs),
  [Tailwind CSS](https://tailwindcss.com/docs/installation),
  [Recharts](https://recharts.github.io/), and
  [Zustand](https://zustand.docs.pmnd.rs/).
- [SQLite documentation](https://www.sqlite.org/docs.html).

Direct access to official sites was unavailable during this discovery; these
links are research starting points, not proof of current compatibility. The
approval and implementation gates in the plan require documented verification
on real target platforms. No dependencies or installers were tested.

## Related decisions

See the [schema](database-schema.md), [financial rules](financial-rules.md),
[security design](security.md), [ADRs](../decisions/), and
[implementation plan](../plans/implementation-plan.md).
