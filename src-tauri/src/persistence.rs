//! Unencrypted, in-memory SQLite migration boundary for M2 validation only.
use rusqlite::{Connection, Result};

const INITIAL_MIGRATION: &str = include_str!("../migrations/0001_init.sql");

/// Applies the versioned M2 schema boundary idempotently.
pub fn initialize(connection: &Connection) -> Result<()> {
    connection.execute_batch(INITIAL_MIGRATION)
}

/// Proves that the bundled SQLite engine can execute the versioned migration.
pub fn check() -> Result<()> {
    let connection = Connection::open_in_memory()?;
    initialize(&connection)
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
            connection.query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| row.get(0))?;

        assert_eq!(migration_count, 1);
        Ok(())
    }
}
