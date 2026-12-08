-- Synthetic foundation records only; no production account storage is opened.
CREATE TABLE IF NOT EXISTS synthetic_accounts (
    id TEXT PRIMARY KEY
        CHECK (length(id) BETWEEN 1 AND 64),
    name TEXT NOT NULL
        CHECK (length(trim(name)) BETWEEN 1 AND 100),
    currency_code TEXT NOT NULL
        CHECK (length(currency_code) = 3 AND currency_code GLOB '[A-Z][A-Z][A-Z]'),
    currency_exponent INTEGER NOT NULL
        CHECK (currency_exponent BETWEEN 0 AND 4)
) STRICT;

INSERT OR IGNORE INTO schema_migrations (version, name)
VALUES (2, 'synthetic-account-boundary');
