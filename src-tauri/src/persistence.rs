//! Unencrypted, in-memory SQLite migration boundary for M2 validation only.
use rusqlite::{Connection, Result};

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_init.sql"),
    include_str!("../migrations/0002_synthetic_accounts.sql"),
];

/// Applies all versioned M2 schema boundaries idempotently and atomically.
pub fn initialize(connection: &Connection) -> Result<()> {
    apply_migrations(connection, MIGRATIONS)
}

fn apply_migrations(connection: &Connection, migrations: &[&str]) -> Result<()> {
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    let transaction = connection.unchecked_transaction()?;

    for migration in migrations {
        transaction.execute_batch(migration)?;
    }

    transaction.commit()
}

/// Proves that the bundled SQLite engine can migrate and use synthetic accounts.
pub fn check() -> Result<()> {
    let connection = Connection::open_in_memory()?;
    initialize(&connection)?;
    crate::synthetic_accounts::seed(&connection)?;
    debug_assert_eq!(crate::synthetic_accounts::list(&connection)?.len(), 2);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_schema_once() -> Result<()> {
        let connection = Connection::open_in_memory()?;
        initialize(&connection)?;
        initialize(&connection)?;

        let migration_count: i64 =
            connection.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })?;

        assert_eq!(migration_count, 2);
        Ok(())
    }

    #[test]
    fn rolls_back_all_migrations_when_later_migration_fails() -> Result<()> {
        let connection = Connection::open_in_memory()?;
        let result = apply_migrations(
            &connection,
            &[
                "CREATE TABLE atomic_probe (id INTEGER PRIMARY KEY);",
                "INSERT INTO missing_table (id) VALUES (1);",
            ],
        );

        assert!(result.is_err());
        let table_exists: i64 = connection.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'atomic_probe'",
            [],
            |row| row.get(0),
        )?;
        assert_eq!(table_exists, 0);
        Ok(())
    }
}
