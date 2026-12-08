> Project: Ybud

# Ybud

## Description
Ybud is an offline-first, single-user desktop financial planner for macOS,
including Apple Silicon, and Windows 11. The MVP centers on **Import →
Organize → Plan**: import CSV/XLSX statements, organize transactions, detect
and confirm recurrence, compare projections, review reports, and back up or
restore local data.

The repository is in M2 foundation. The Phase 1 architecture is approved, the
React/Tauri desktop shell builds on Windows, and the initial SQLite migration
boundary has one passing test. Financial features and real-data persistence are
not implemented.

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
