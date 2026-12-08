# ADR-002: Local database and encryption

Status: Proposed; storage encryption and key recovery are unresolved release
blockers.

## Context

Ybud needs local relational storage, atomic imports, migrations, audit history,
precise money and reliable backup/restore without a server.

## Decision

Propose SQLite behind Rust repositories with versioned migrations, enabled
foreign keys and transactional writes. Store minor-unit integers and explicit
currencies; keep original imports, actuals, recurring definitions and projection
entries distinct. SQLite alone must not be presented as encrypted storage.

Before using real financial data or releasing the app, select and validate a
SQLite-compatible encryption mechanism and key lifecycle, including journals,
temporary files, original imports, backups and recovery. Evaluate native OS key
storage and optional passphrase protection; do not assume a particular plugin
provides database encryption. See [security](../architecture/security.md).

## Alternatives and consequences

Plain files make referential integrity and atomic changes harder; a local server
adds operational complexity. SQLite is a fit for a single-user local store but
requires explicit migration, encryption integration and backup design. A
database encryption extension can introduce platform, licensing and maintenance
constraints; an OS-protected key alone does not encrypt data files.

## Validation

Verify the chosen SQLite library, encryption implementation and Rust bindings
against current official documentation and licenses, build on both target
platforms, test upgrades and rollback behavior, examine database/WAL/temp files,
and test encrypted backup and recovery. Reference:
[SQLite documentation](https://www.sqlite.org/docs.html). Direct access was
blocked during Phase 1; compatibility is not verified.
