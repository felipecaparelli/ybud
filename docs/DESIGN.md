> Project: Ybud

Verified: 2026-12-08 for the statement-import dashboard slice only. All other
design content remains proposed.

## Statement import dashboard
Accepted 2026-12-08 by Felipe.

- Preserve the incumbent desktop sidebar visual language and make the
  Dashboard's primary task a large statement-file drop zone.
- Support CSV and XLSX selection by drop and by a keyboard-accessible browse
  control. The user selects files, chooses one target account, and then opens a
  review screen; file selection never advances or saves automatically.
- The review screen presents detected mappings and row previews, explicit
  duplicate-candidate decisions, and explicit Save and Cancel actions.
- Empty, drag-active, loading, parser error, valid review, saved success, and
  cancelled states are visually distinct without relying on color alone.
- Errors identify the next safe action without exposing statement contents.
- Every action is keyboard operable with visible focus, semantic status
  messages, and accessible table relationships.

> PROPOSED 2026-12-08 (Documentation migration):
> ## Colors & typography
> - Light and dark themes are available.
> - Financial values remain legible in tables and charts at narrow widths.
> - Status, error, warning, and confirmation never rely on color alone.
> - Type and component tokens are selected and documented before implementation.
>
> ## Spacing & components
> - Reusable, accessible forms, tables, filters, multi-select controls, dialogs,
>   and inline editing patterns.
> - Suggestions and estimates carry explicit labels and confirmation actions.
> - Errors explain the next safe action without exposing statement content.
>
> ## Layout & responsive behavior
> - Desktop sidebar: Dashboard, Transactions, Accounts, Categories, Recurring
>   Payments, Budgets & Projections, Reports, and Settings.
> - Transaction tables support filtering, multi-select, and undo.
> - Layout must work with keyboard navigation and common desktop window sizes.
>
> ## Accessibility
> - Keyboard operation for every action and visible focus.
> - Semantic headings, labels, status messages, and table relationships.
> - Sufficient contrast, text zoom, and no information conveyed by color alone.
>
> ## Links to wireframes and brand design guidelines
> - Not documented yet.

> PROPOSED 2026-12-08 (Future feature: browser and email capture):
> ## Browser and email capture
> - A Chrome extension action is available only on an explicitly supported page
>   or after the user selects page content. It never captures in the background
>   unless Gmail automation is separately enabled.
> - The extension presents a local review panel before transfer. It separates
>   amount, currency, exponent, direction, date, account, description, and source
>   provenance; uncertain values are labeled and editable.
> - The primary action sends a draft to Ybud. The Ybud staging review remains the
>   only place that can confirm financial-record handling, and the extension
>   never displays a committed or saved-ledger success state on its own.
> - Connection, permission, stale-source, malformed-data, and limit errors give a
>   safe retry or cancel action without exposing email contents.
> - Gmail permission and automation controls show the requested access, current
>   status, and revoke action; automation is off by default.
