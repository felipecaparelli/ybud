# ADR-003: Statement import and provenance

Status: Accepted for implementation planning; detail remains subject to mapped
fixtures and SPEC acceptance.

## Context

CSV and XLSX exports differ by institution and can change without notice. A
single fixed bank parser cannot safely cover every statement. Duplicate detection
is uncertain and source data must remain auditable.

## Decision

Use format adapters and versioned, reusable user-editable mapping templates
independent of the canonical transaction model. Start with CSV and XLSX; defer
text PDF and optional local OCR. Offer institution-specific detection hints,
not rigid assumptions.

Select account and file; detect probable delimiter, encoding, header, date,
amount, currency, debit/credit, description, references and balance; then let the
user edit mappings and parsing settings. Display normalized rows with corrections,
exclusions and categories before committing. Detect possible duplicates using
external IDs and combinations of account, date, amount and normalized
description; identical values are not proof. Require explicit review of uncertain
matches, including a decision to import or skip. Invalid rows are reported rather
than silently accepted.

Persist source bytes or a lossless original, raw row values, template snapshot,
account, filename, time, counts, decisions and sanitized errors. Stage safely,
then commit accepted rows and audit data in one database transaction. A canceled
or failed commit leaves no partial batch. Support template create, edit,
duplicate and delete without changing prior batch provenance.

## Alternatives and consequences

Hard-coded bank parsers are convenient for fixed formats but fragile across
export revisions. Automatic duplicate suppression risks deleting legitimate
same-day transactions. User-reviewed mapping is more work initially but is
auditable and reusable. Original files require protected storage and increase
backup size.

## Validation

Use deterministic fixtures for encodings, delimiters, dates, decimal separators,
debit/credit signs, invalid files, missing fields, multiple sheets, repeated
imports, uncertain duplicates, cancellation and rollback. Validate resource
limits and safe handling of untrusted spreadsheet content. Review duplicate
thresholds with users before treating any candidate as certain.
