> Project: Ybud

# Ybud

## Description
Ybud is an offline-first, single-user desktop financial planner for macOS,
including Apple Silicon, and Windows 11. The MVP centers on **Import →
Organize → Plan**: import CSV/XLSX statements, organize transactions, detect
and confirm recurrence, compare projections, review reports, and back up or
restore local data.

The Phase 1 architecture is approved. M2 has a React/Tauri application, a
versioned migration boundary, synthetic account persistence, and a passing
foundation test workflow on Windows; macOS Apple Silicon is not yet validated.
M3 begins with session-only CSV/XLSX statement staging on Windows. No ledger
transaction, real-data connection, or production encryption is implemented.

## Run it
- Prerequisites: Node.js 22, stable Rust, Visual C++ Build Tools 2022, and WebView2 on Windows.
- Install: `npm install`
- Dev: `npm run tauri dev`
- Test: `npm run test:foundation`
- Build without installer: `npm run tauri build -- --no-bundle`
- More commands added during development: see `docs/ARCHITECTURE.md`

## Owners and support
- Owner: @felipecaparelli
- Report issues: https://github.com/felipecaparelli/ybud/issues

## Docs
See the `docs/` folder: `SPEC.md` (what and why), `ARCHITECTURE.md` (how), and
`PLAN.md` (the work). `KEEL.md` is the project documentation standard.
