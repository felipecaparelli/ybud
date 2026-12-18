> Project: Ybud

# Release checklist
Never mark a check passed without running it. A human gives final approval.

## Requirement checks
| ID | Check | Method | Result |
|---|---|---|---|
| AC-1 | Import commits atomically or leaves no partial batch | Automated | Partial: session-only staged Save/Cancel is tested; durable batch and ledger commit are not implemented |
| AC-2 | Uncertain duplicate requires explicit review | Both | Partial: synthetic CSV staging tests and UI tests require Keep/Skip; manual visual review pending |
| AC-3 | Invalid import reports sanitized errors and retains source | Automated | Partial: parser/error and in-memory source retention tests pass; durable source storage is not implemented |
| AC-4 | Bulk/rule changes are auditable, undoable, and respect manual category | Automated | Not run: application not implemented |
| AC-5 | Transfers, cards, settlements, and refunds are counted correctly | Automated | Not run: application not implemented |
| AC-6 | Unconfirmed recurrence never creates forecast entries | Automated | Not run: application not implemented |
| AC-7 | Calendar boundaries produce deterministic recurrence | Automated | Not run: application not implemented |
| AC-8 | Scenario regeneration preserves isolation and overrides | Automated | Not run: application not implemented |
| AC-9 | Unconverted currencies stay separate | Automated | Not run: application not implemented |
| AC-10 | Shared financial fixtures reconcile all reports | Automated | Not run: application not implemented |
| AC-11 | Installed release runs offline and persists after restart | Both | Not run: application not implemented |
| AC-12 | Backup and restore preserve valid data on every failure case | Automated | Not run: application not implemented |
| AC-13 | Card purchase increases spending and liability, not cash | Automated | Not run: application not implemented |
| AC-14 | Card payment decreases cash and liability, not spending | Automated | Not run: application not implemented |
| AC-15 | Refund, interest, fee, and principal effects remain distinct | Automated | Not run: application not implemented |
| AC-16 | Internal transfer links account records without income or expense | Automated | Not run: application not implemented |
| AC-17 | Unmatched transfer remains visible for reconciliation | Both | Not run: application not implemented |
| AC-18 | Billing-cycle discrepancy is shown and never auto-corrected | Automated | Not run: application not implemented |
| AC-19 | Transaction and statement windows stay distinct | Automated | Not run: application not implemented |
| AC-20 | Spending and cash projections avoid double counting | Automated | Not run: application not implemented |
| AC-21 | Reconciled changes preserve an audit trail | Automated | Not run: application not implemented |
| AC-22 | Only verified identity permits duplicate auto-skip | Automated | Not run: application not implemented |
| AC-23 | Similarity candidates require explicit review | Both | Not run: application not implemented |
| AC-24 | Mandatory review cases are never auto-suppressed | Automated | Not run: application not implemented |
| AC-25 | Duplicate resolutions and evidence are audited | Both | Not run: application not implemented |
| AC-26 | Transfer sides are linked, never suppressed as duplicates | Automated | Not run: application not implemented |
| AC-27 | Confidence score cannot authorize suppression | Automated | Not run: application not implemented |
| AC-28 | Complex candidate cases preserve balances, audit, and projections | Automated | Not run: application not implemented |
| AC-29 | Manual FX preserves source values and required-rate behavior | Automated | Not run: application not implemented |
| AC-30 | PDF/OCR is unsupported in MVP | Both | Not run: application not implemented |
| AC-31 | Local unsigned packages launch offline without developer tools | Both | Not run: application not implemented |
| AC-32 | Manual upgrade preserves data and backs up migrations | Automated | Not run: application not implemented |
| AC-33 | Backup retention and restore failure preserve a valid database | Automated | Not run: application not implemented |
| AC-34 | Recurrence anchor and last-valid-day behavior are deterministic | Automated | Not run: application not implemented |
| AC-35 | Weekend policy keeps scheduled and posting dates distinct | Automated | Not run: application not implemented |
| AC-36 | Estimation uses selected history, method, and currency | Automated | Not run: application not implemented |
| AC-37 | Limited history is disclosed and never invents an amount | Both | Not run: application not implemented |
| AC-38 | Recurrence money and date boundaries are exact | Automated | Not run: application not implemented |
| AC-39 | Recurrence edits remain scenario-local and preserve history | Automated | Not run: application not implemented |
| AC-45 | Import limits reject oversized, empty, or unsupported input with sanitized messages | Automated | Not run: Rust import tests cover these limits but do not yet name AC-45 |
| AC-46 | CSV/XLSX structure errors reject the file with row numbers; first worksheet only | Automated | Not run: Rust import tests cover these rules but do not yet name AC-46 |
| AC-40 | Explicit browser selection opens a review without auto-commit | Both | Not run: future feature not implemented |
| AC-41 | Extracted fields remain exact, labeled, editable, and traceable | Both | Not run: future feature not implemented |
| AC-42 | Ybud accepts only validated browser drafts into staging | Automated | Not run: future feature not implemented |
| AC-43 | Optional Gmail access is least-privilege and creates drafts only | Both | Not run: future feature not implemented |
| AC-44 | Stale or failed handoffs preserve existing staged data | Automated | Not run: future feature not implemented |

## Release steps
- [ ] Fresh-context review completed.
- [ ] Drift report written and every finding fixed or accepted.
- [ ] Full regression passed, including the docs check.
- [ ] No pending PROPOSED blocks remain in SPEC or DESIGN.
- [ ] Dependencies reviewed for license, maintenance, and known vulnerabilities.
- [ ] `docs/CHANGELOG.md` contains the release entry.
- [ ] Version number updated.
- [ ] README, ARCHITECTURE, and USER-GUIDE match the release and have Verified dates.
- [ ] DESIGN-GUIDE regenerated from DESIGN.
- [ ] `.env.example` is current; no secrets or customer data are present.
- [ ] Local unsigned-installer warnings and legitimate installation steps documented for personal use; signing status explicitly recorded.
- [ ] Manual update, installer, offline launch, database preservation, migration backup, encryption, backup, and restore verified on both targets.
- [ ] Recurrence and projection boundary fixtures pass, including month-end, leap-year, anchor, rounding, limited-history, and scenario-isolation cases.
- [ ] Open release items accepted or resolved.

## Latest release
- Release: Not released.
- Checked by: n/a
- Result: No application release exists.
- Approved by: n/a
