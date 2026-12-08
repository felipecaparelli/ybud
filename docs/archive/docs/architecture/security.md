# Security and privacy proposal

No encryption, key management, backup, access control, or security test has
been implemented or verified. The release must not claim any of these controls
until implemented and tested.

## Threats and boundaries

Protect statements, raw files, audit history, account data, projections, backups,
temporary files and keys against casual offline access to a lost or copied device.
Local encryption does not protect data from malware or a compromised unlocked
user session. The app is offline by default; disable analytics and unsolicited
network access. Limit Tauri IPC and file permissions, validate untrusted CSV/XLSX
content and paths, bound file size and resource use, and never execute imported
content. Escape spreadsheet formulas on export where appropriate.

## Encryption and keys: decision required

Plain SQLite does not itself establish an encrypted-at-rest solution. Evaluate
an actively maintained SQLite-compatible encryption mechanism, including
licensing, supported Rust bindings, macOS/Windows builds, encryption of database,
journal/WAL and temporary files, integrity, migrations, and backup behavior.
Compare OS key stores such as Apple Keychain and Windows protection APIs for
wrapping a randomly generated database key. Verify exact platform guarantees
and implementation before selection.

An optional unlock passphrase requires a documented, reviewed key derivation and
wrapping design. Decide whether recovery is possible using a separate recovery
key or encrypted backup; if neither exists, loss of the key/passphrase must be
presented as irreversible data loss. Never log or store plaintext secrets.
Protect imported originals and audit records with the same guarantees as the
database, and ensure plaintext exports are explicitly chosen by the user.

The implementation sequence may use synthetic fixtures in development, but
real financial data and production release are blocked until encrypted storage,
key lifecycle, and recovery are implemented and verified. Phase 8 is the
hardening/release milestone, not permission to ship an unencrypted MVP.

## Backup, restore and recovery

Provide explicit manual and automatic encrypted backups with user-controlled
location and retention. Use a consistent database snapshot, including required
source records and metadata; do not copy a live database while ignoring WAL.
Define backup key handling, version compatibility and corruption recovery.
Restore must authenticate/decrypt and validate integrity and schema before an
atomic replacement, preserve the current data on failure, and require explicit
confirmation. Exercise backup and restore on both target platforms, including
wrong keys, interrupted writes, corruption and migration failures.

## Release controls

Use least privilege for file dialogs and capabilities, restrict webview
navigation, keep secrets out of logs/crash reports, and review dependencies and
licenses. Verify reproducible release provenance, signing, notarization and
installer/update policies for both platforms. Test encryption including journals
and temporary artifacts, backup/restore, unauthorized access, migration and
logging with synthetic data. Document residual risks and recovery limits.
Official starting points: [Apple Keychain Services](https://developer.apple.com/documentation/security/keychain-services),
[Windows data protection](https://learn.microsoft.com/en-us/windows/win32/seccng/cng-dpapi),
[SQLite WAL](https://www.sqlite.org/wal.html), and
[Tauri security](https://v2.tauri.app/security/). These links were not
independently verified during this discovery because direct access was blocked.
