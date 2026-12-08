# Project rules
AI working rules for every AI tool on this project.

## Project documentation standard
- Aligned to KEEL 2.3.0 (https://github.com/rickflashman/keel).
- Authority: `KEEL.md` in the project root; read it before changing project documentation.
- Precedence: direct developer instruction > docs/decisions/ > accepted `SPEC.md` and `DESIGN.md` > `ARCHITECTURE.md` and `PLAN.md` > RUNBOOK, USER-GUIDE, and MOCKUP > HANDOFF and RESEARCH > CHANGELOG > code > docs/archive/.

## Commands
- In `README.md` and `docs/ARCHITECTURE.md`. Record new commands in `ARCHITECTURE.md` only.

## Conventions
- Never: claim proposed controls, architecture, or financial behavior are implemented. Why: Phase 1 contains proposals only.
- Must: use integer minor units, explicit currency and exponent, and deterministic rules for money. Why: floating-point or implicit currency arithmetic can corrupt financial results.
- Must: keep statements, financial data, provenance, audit history, keys, and backups under the same protection boundary. Why: protecting only the database leaves sensitive data exposed.
- Never: infer duplicate suppression, transfer matching, or statement semantics from equal values alone. Why: these decisions require explicit user review.
- Must: preserve original import data and make batch commits atomic. Why: imports must remain auditable and recoverable.
- Ask before touching: data model, security/encryption, build configuration, dependencies.
- Area owners: Felipe Caparelli.

## Making changes
- A question gets an answer, not a change.
- Small: one area and no shared or ask-before-touching path; change directly with targeted tests.
- Shared: shared code, data model, auth, build, dependencies, multiple files, or unclear approach; use an approved ready card and fresh-context review.
- Release: prepare the release checklist and run the full regression.
- Never reverse a decision. Add a new decision note and mark the old one superseded.
- Update affected docs in the same task. SPEC and DESIGN changes use PROPOSED blocks; other docs update directly.

## Testing
- Read the `docs/ARCHITECTURE.md` area map first.
- Run targeted tests and `python scripts/check-docs.py` for every change.
- Shared changes also run affected-area tests and edge-case what-if checks.
- Never weaken a test to make it pass. Stop and report after three unsuccessful test-fix rounds.

## Reporting
- Lead with the result and include errors in full.
- End with the `docs/PLAN.md` task summary shape, every line present.

## Decisions
- Check `docs/decisions/` before structural or technology choices.
- Record hard-to-reverse or cross-file choices as `NNNN-short-title.md`.

## Session handoff
- Read `docs/HANDOFF.md` and the `docs/PLAN.md` work board at session start.
- Close by routing important items to their owning docs and rewriting the handoff.

## Always / Never
- Never: put secrets or customer data in code, docs, logs, or tests.
- Never: edit `docs/archive/` except to remove a secret.
- Ask first: before destructive or irreversible actions not explicitly requested.

## Docs
- `docs/SPEC.md`: requirements, glossary, constraints.
- `docs/ARCHITECTURE.md`: area map, structure, commands, operations, environment.
- `docs/DESIGN.md`: read before UI work.
- `docs/RESEARCH.md`: research worth retaining.
- `docs/HANDOFF.md`: current handoff and open waiting items.
- Not used: (none)
- Kept as is: (none)

## Skills
(none)
