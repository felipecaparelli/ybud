> Project: Ybud

# Research
Newest entries first. Do not delete old entries. If a finding is no longer true, mark it "Outdated (date)" and add the new finding.

## As-built review of the M2 and M3 code (2026-12-17)
- **Question:** What does the code implement today, and where does it differ from `docs/SPEC.md` and `docs/DESIGN.md`?
- **Options tried:** Read the Platform and Import areas from the area map in `docs/ARCHITECTURE.md`. Tests were not run; findings come from reading code and from `npm audit`.
- **Outcome:**
  - Built but not specified: import limits and CSV/XLSX structure rules (proposed as `SPEC.md` AC-45 and AC-46); synthetic accounts and the in-memory `health_check` (test scaffolding, no AC needed); session-only staging (scoped by the M3 ready card).
  - Specified but not built: durable atomic commit (AC-1 is met only in memory); AC-4 to AC-21 and AC-29 to AC-39 have no code; in Import, AC-22, AC-24, and AC-26 to AC-28 need stored data and external IDs; AC-25 has Keep and Skip but not Link Records, Review Later, bulk actions, or an audit record.
  - Design difference: the accepted DESIGN says the user chooses one target account; the code preselected the first synthetic account. Fixed 2026-12-18: the user must now choose.
  - Superseded approaches in code: none found.
  - Tests: only `src/import/tests/ImportDashboard.test.tsx` names ACs (AC-1 to AC-3); the 21 Rust tests name none. The Platform area has no command that runs only its tests. The UI shell has no test of its own beyond build and launch.
  - Secrets: none found in `src/`, `src-tauri/src/`, `scripts/`, or the config files.
  - Dependencies: `npm audit` reported 0 vulnerabilities in 111 packages.
- **Fallback notes:** File bytes cross IPC as a JSON array of numbers (`src/import/ImportDashboard.tsx`, `serializeFile`). At the 50 MiB batch limit this text is several times larger than the files. If large imports are slow or fail, send bytes as a binary IPC payload or read the file in Rust through a dialog.
- **Reverses if:** Durable protected import storage is built; then repeat this review for Import.
- **Sources:** `src-tauri/src/import.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/persistence.rs`, `src-tauri/src/synthetic_accounts.rs`, `src/App.tsx`, `src/import/`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/Cargo.toml`.
- **Not verified:** Rust dependency advisories (`cargo audit` is not installed); the IPC size cost at the limit; the unused fields `DraftFile.source` and `SavedBatch` are kept for later commit work, not confirmed with the developer; `src-tauri/Cargo.toml` still has the scaffold description "A Tauri App".
