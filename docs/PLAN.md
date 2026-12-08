> Project: Ybud

# Implementation plan

Phase 1 documentation and architecture approval is complete. M2 now has a
scaffolded React/Tauri application, a versioned migration boundary, lockfiles,
and a passing foundation test workflow. Windows 11 is build- and launch-verified;
macOS Apple Silicon remains unverified. No financial feature, production
encryption, or real-data connection is implemented.

## Definition of ready
A Shared, multi-file, or unclear change starts only after the developer approves this card:

    Change: (one line)
    Class: (Small / Shared / Release, and why)
    ACs: (added or changed; write each SPEC or DESIGN change as a PROPOSED block)
    Files: (paths and areas from the ARCHITECTURE area map)
    Tests: (commands and affected areas)
    Docs: (files to update)
    Open questions: (blocking Q-n IDs, or none)
    Out of scope: (what will not change)
    Least sure: (the one item requiring the most care, or none)

    Do you approve this ready card? Reply "yes", or tell me what to change.

After approval, save the card word for word in the milestone file with its date.

## Definition of done
Before calling a task done:
- Add or update tests; targeted tests and the docs check pass.
- For Shared work, run affected-area tests, what-if cases, and a fresh-context review.
- Update the area map and affected docs; SPEC and DESIGN changes remain PROPOSED until accepted.
- Update `RELEASE-CHECKLIST.md` if acceptance criteria change.
- Update the work board and close or preserve the milestone record.
- Report in this shape:

      Changed:
      Class:
      Tested:
      Reviewed:
      Docs updated:
      Proposed:
      Decided without asking:
      Skipped:
      Least sure:
      Next:

## Review checklist
- The diff matches the ready card and every named AC.
- No unrelated change or unlisted rename is present.
- Comments explain code and rationale, not the session.
- Affected docs are current; SPEC and DESIGN changes are PROPOSED.
- The report states the reviewed scope; every later diff gets a new review.

## Milestones
- [x] M1: Documentation and architecture approval; owner Felipe; closed 2026-12-08; record: `docs/plans/M1.md`.
- [ ] M2: Foundation and platform validation; in progress on Windows, with macOS Apple Silicon outstanding.
- [ ] M3: Import and transaction organization; blocked by M2.
- [ ] M4: Recurrence and planning; blocked by M3.
- [ ] M5: Dashboard, reports, and release hardening; blocked by M4.

## Phase 1 gate
Before application code:
1. Approve or revise the SPEC, DESIGN, architecture, and ADR proposals.
2. Validate supported OS versions, Apple Silicon, WebViews, Rust/Node tools, libraries, licenses, packaging, signing, and offline launch on target machines.
3. Review the proposed encryption, key storage, optional unlock, and recovery model.
4. Review the proposed card billing/reconciliation, duplicate, FX, and installer/update rules.
5. Review the proposed recurrence-calendar, estimation, and backup-recovery rules.
6. Record exact versions and validation evidence. Do not implement from unverified links.

## Planned delivery
| Phase | Deliverables | Exit checks |
|---|---|---|
| M2 | Tauri/React shell, navigation, themes, onboarding, account persistence, Rust boundaries, migrations | Builds and launches on both targets; persistence and migrations tested; capabilities restricted; synthetic data only |
| M3 | CSV/XLSX import, mapping, preview, corrections, provenance, duplicate review, categories, rules, audit and undo | Invalid inputs, locales, rollback, repeated imports, rules, and manual-category precedence tested |
| M4 | Confirmed recurrence, projections, independent scenarios, liabilities, cash, currencies, allocations | Deterministic fixtures cover month ends, leap years, recurrence anchors, estimate methods, limited history, currency rounding, card flows, refunds, FX isolation, overrides, year boundaries, and scenario independence |
| M5 | Reports, backup/restore, encryption, installers, signing, accessibility, release verification | Supported-OS installed builds launch offline; acceptance workflow and recovery tests pass |

For M5, signing means documenting the unsigned personal-use installation path
for the first release unless signing is later approved. Do not add an updater,
public store, mandatory cloud release service, registration, license manager,
subscription, or telemetry. Release versions begin at 0.1.0; 1.0.0 is the first
stable personal release.

PDF/OCR, bank sync, cloud sync, AI categorization, and advanced savings goals
require separate approval.

## Cross-phase quality gates
- Use independently labeled money and finance fixtures.
- Test month ends, leap years, quarterly anchors, weekend policies, estimation methods, limited history, currency rounding, date boundaries, and scenario isolation.
- Use synthetic financial data until storage protection is verified.
- Protect original data and avoid sensitive logs.
- Review licenses, advisories, least-privilege capabilities, encryption, and recovery before release.
- At each phase end, report changed files, tests, limitations, risks, and the next phase.

## Production acceptance
On both supported operating systems, install and launch offline; create an
account; map and review a statement; commit and audit it; bulk categorize and
apply rules; confirm recurrence; create and compare a 12-month scenario; restart
with data intact; and successfully restore an encrypted backup. Automated
financial-calculation tests must pass.

## Work board
| Item | Owner | Areas | Files | Status | Branch or ticket | Started |
|---|---|---|---|---|---|---|
| Approve migrated SPEC and DESIGN proposals | Felipe | All planned areas | `docs/SPEC.md`, `docs/DESIGN.md` | Ready | `copilot/initial-definition-architecture-review` | 2026-12-08 |
| Approve architecture and ADRs | Felipe | Architecture, Docs | `docs/ARCHITECTURE.md`, `docs/decisions/` | Done | `copilot/initial-definition-architecture-review` | 2026-12-08 |
| Validate and scaffold foundation | Felipe / Copilot | Platform, Docs | manifests, lockfiles, `src/`, `src-tauri/`, `README.md`, `docs/ARCHITECTURE.md` | Done | `copilot/initial-definition-architecture-review` | 2026-12-08 |
| Validate macOS Apple Silicon toolchain | Felipe | Platform | `docs/ARCHITECTURE.md` | Blocked | matching macOS target | |
| Validate encryption and key lifecycle | | Security, Persistence | `docs/ARCHITECTURE.md`, `docs/decisions/ADR-002-local-database.md` | Blocked | M1 approval | |
