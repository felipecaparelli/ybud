> Project: Ybud

# Session handoff
Last updated: 2026-12-08 by GitHub Copilot

Session handoff only; rewritten at each session close, not after every change,
at most 40 lines. Only add dated breadcrumbs below Where we left off between
closes. If another doc conflicts with this file, the other doc wins.

Routing: decisions -> docs/decisions/ | research -> docs/RESEARCH.md |
milestones and tasks -> docs/PLAN.md | commands and structure ->
docs/ARCHITECTURE.md | release results -> docs/RELEASE-CHECKLIST.md |
requirements and UI -> PROPOSED block in SPEC or DESIGN. Only leftovers stay here.

## Where we left off
- (2026-12-08) M2 foundation is merged to `main`; Windows 11 release build, local launch, frontend build, Rust checks, and docs check passed.
- (2026-12-08) Synthetic-only account migration, fixture repository, atomicity tests, and file-reopen persistence checks are implemented without a production database path.
- (2026-12-08) M3 statement staging accepts CSV/XLSX, synthetic account selection, mapping/row preview, explicit duplicate decisions, and session-only Save/Cancel; 7 UI tests, 21 Rust tests, Windows release/launch, 12 docs checks, Impeccable detection, and fresh-context review pass. M6 browser/email capture is separately proposed; neither slice implements durable or ledger capture.

## Next
- (2026-12-08) Review the remaining proposed SPEC and DESIGN content; AC-1 through AC-3 and the scoped statement-import dashboard DESIGN are accepted.
- (2026-12-08) Validate M2 on macOS Apple Silicon, then prepare a ready card for durable protected import or another approved M3 slice; review M6 and resolve FQ-1 through FQ-4 before a Capture ready card.

## Waiting
- (2026-12-08) Waiting for developer approval of remaining PROPOSED requirements and design.
- (2026-12-08) No open SPEC interview questions remain. AC-4 through AC-12, browser/email AC-40 through AC-44, and unrelated migrated DESIGN remain proposed and unimplemented.
- (2026-12-17) Claude Code takeover questions: next decision note number (`0004-` or `ADR-004-`); what the "Impeccable detector" is and its command; whether to update the "Phase 1" reason of the first Conventions rule in `AGENTS.md`; whether `scripts/check-docs.py` is an unmodified KEEL 2.3.0 reference copy.
- (2026-12-17) As-built review: accept or reject PROPOSED `SPEC.md` AC-45 and AC-46; decide whether the code or `DESIGN.md` changes for the preselected import account; review the Inferred area map rows so the Verified dates can be set.

## Assumed
- (2026-12-08) Ybud is a solo-developer project using one shared handoff file.

## Decided
- (2026-12-08) No tracker is used; documentation headers use `> Project: Ybud`.
- (2026-12-08) Future Shared changes and releases use what-if edge-case review.
- (2026-12-08) Developer accepted the interview-derived requirements in SPEC AC-13 through AC-39.
- (2026-12-08) M2 foundation ready card approved and implemented. macOS Apple Silicon validation remains unavailable in this Windows environment.
- (2026-12-08) Synthetic account persistence ready card approved and implemented; no production database, Accounts UI, or real financial data path is opened.
- (2026-12-08) M3 staged-import ready card approved and implemented. AC-1 through AC-3 and the scoped dashboard DESIGN are accepted; protected durable storage remains blocked.

## Trap
- (2026-12-08) (none)
