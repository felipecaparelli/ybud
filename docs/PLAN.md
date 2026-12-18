> Project: Ybud

# Implementation plan

Phase 1 documentation and architecture approval is complete. M2 has a scaffolded
React/Tauri application, a versioned migration boundary, synthetic account
persistence, lockfiles, and a passing foundation test workflow. M3 begins with
session-only CSV/XLSX statement staging on Windows. AC-1 through AC-3 and the
scoped import-dashboard DESIGN are accepted; other migrated criteria and design
remain proposed. macOS Apple Silicon and production encryption remain
unverified. No ledger transaction or real-data connection is implemented.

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
- [ ] M3: Import and transaction organization; staging slice implemented on Windows while M2 platform validation remains open.
- [ ] M4: Recurrence and planning; blocked by M3.
- [ ] M5: Dashboard, reports, and release hardening; blocked by M4.
- [ ] M6: Browser and email capture; proposed as a separate future feature and blocked by protected durable import plus M5 security/release gates.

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
| M6 | Review-first Chrome capture, Ybud intake, optional Gmail automation, permissions and recovery | AC-40 through AC-44 pass; no background or automatic ledger commit; Gmail access is separately approved and revocable |

For M5, signing means documenting the unsigned personal-use installation path
for the first release unless signing is later approved. Do not add an updater,
public store, mandatory cloud release service, registration, license manager,
subscription, or telemetry. Release versions begin at 0.1.0; 1.0.0 is the first
stable personal release.

PDF/OCR, bank sync, cloud sync, AI categorization, and advanced savings goals
require separate approval.

## M6 feature plan: Browser and email capture
1. Resolve FQ-1 through FQ-4 and approve new requirements and design. Compare a
   page-selection/Chrome-extension flow with a narrow Gmail integration, and
   select a local authenticated handoff; this plan does not choose one yet.
2. Implement a manifest-v3 Chrome extension for explicit selection only. It
   extracts reviewable fields, shows uncertainty, limits hosts and payload size,
   and sends no background financial data.
3. Add a validated Ybud intake boundary that maps a reviewed browser draft into
   the existing import-staging review without bypassing duplicate review,
   account selection, audit, protection, or atomic commit behavior.
4. Add optional Gmail automation only after a separate ready card. Compare page
   actions, a Gmail add-on, and Gmail API authorization; require least-privilege
   consent, revocation, disabled-by-default settings, and draft creation only.
5. Verify permissions, source freshness, disconnect/retry, redaction, malformed
   payloads, extension upgrades, and protected storage with extension,
   desktop-integration, and browser-to-desktop what-if tests.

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
| Add synthetic account persistence | Copilot | Platform, Persistence, Docs | `src-tauri/migrations/`, `src-tauri/src/`, `docs/` | Done | `main` | 2026-12-08 |
| Stage statement review without ledger commit | Felipe / Copilot | Import, Platform, Docs | `src/`, `src-tauri/`, manifests, lockfiles, `docs/` | Done | `main` | 2026-12-08 |
| Approve browser and email capture feature plan | Felipe | Capture, Import, Platform, Docs | `docs/SPEC.md`, `docs/DESIGN.md`, `docs/ARCHITECTURE.md`, `docs/PLAN.md` | Proposed | M6 | 2026-12-08 |
| Validate macOS Apple Silicon toolchain | Felipe | Platform | `docs/ARCHITECTURE.md` | Blocked | matching macOS target | |
| Validate encryption and key lifecycle | | Security, Persistence | `docs/ARCHITECTURE.md`, `docs/decisions/ADR-002-local-database.md` | Blocked | M1 approval | |
| Require an explicit import account choice (no preselected account), per accepted DESIGN | Felipe / Claude Code | Import | `src/import/ImportDashboard.tsx`, `src/import/tests/ImportDashboard.test.tsx` | Done | `main` | 2026-12-18 |
