//! Deterministic synthetic account records used only by M2 foundation tests.
use rusqlite::{Connection, Result, params};
use serde::Serialize;

type Fixture<'a> = (&'a str, &'a str, &'a str, i64);

const FIXTURES: &[Fixture<'static>] = &[
    ("synthetic-checking", "Synthetic checking", "USD", 2),
    ("synthetic-credit-card", "Synthetic credit card", "EUR", 2),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SyntheticAccount {
    pub id: String,
    pub name: String,
    pub currency_code: String,
    pub currency_exponent: i64,
}

/// Installs the fixed synthetic fixtures without reading or writing real data.
pub(crate) fn seed(connection: &Connection) -> Result<()> {
    write_fixtures(connection, FIXTURES)
}

fn write_fixtures(connection: &Connection, fixtures: &[Fixture<'_>]) -> Result<()> {
    let transaction = connection.unchecked_transaction()?;
    let mut statement = transaction.prepare(
        "INSERT INTO synthetic_accounts
            (id, name, currency_code, currency_exponent)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            currency_code = excluded.currency_code,
            currency_exponent = excluded.currency_exponent",
    )?;

    for fixture in fixtures {
        statement.execute(params![fixture.0, fixture.1, fixture.2, fixture.3])?;
    }

    drop(statement);
    transaction.commit()
}

/// Reads synthetic records in stable ID order for deterministic tests.
pub(crate) fn list(connection: &Connection) -> Result<Vec<SyntheticAccount>> {
    let mut statement = connection.prepare(
        "SELECT id, name, currency_code, currency_exponent
         FROM synthetic_accounts
         ORDER BY id",
    )?;

    let rows = statement.query_map([], |row| {
        Ok(SyntheticAccount {
            id: row.get(0)?,
            name: row.get(1)?,
            currency_code: row.get(2)?,
            currency_exponent: row.get(3)?,
        })
    })?;

    rows.collect()
}

/// Loads the same synthetic fixtures used by the foundation boundary for import review.
pub(crate) fn available() -> Result<Vec<SyntheticAccount>> {
    let connection = Connection::open_in_memory()?;
    crate::persistence::initialize(&connection)?;
    seed(&connection)?;
    list(&connection)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence::initialize;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn fixtures_are_deterministic_and_idempotent() -> Result<()> {
        let connection = Connection::open_in_memory()?;
        initialize(&connection)?;

        seed(&connection)?;
        let first = list(&connection)?;
        seed(&connection)?;

        assert_eq!(list(&connection)?, first);
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].currency_code, "USD");
        assert_eq!(first[0].currency_exponent, 2);
        Ok(())
    }

    #[test]
    fn fixtures_survive_reopening_the_database() -> Result<()> {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock must be after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "ybud-synthetic-accounts-{}-{unique}.sqlite",
            std::process::id()
        ));

        {
            let connection = Connection::open(&path)?;
            initialize(&connection)?;
            seed(&connection)?;
        }

        let reopened = Connection::open(&path)?;
        initialize(&reopened)?;
        assert_eq!(
            list(&reopened)?,
            vec![
                SyntheticAccount {
                    id: "synthetic-checking".into(),
                    name: "Synthetic checking".into(),
                    currency_code: "USD".into(),
                    currency_exponent: 2,
                },
                SyntheticAccount {
                    id: "synthetic-credit-card".into(),
                    name: "Synthetic credit card".into(),
                    currency_code: "EUR".into(),
                    currency_exponent: 2,
                },
            ]
        );
        seed(&reopened)?;
        assert_eq!(list(&reopened)?.len(), 2);
        drop(reopened);
        std::fs::remove_file(path).expect("remove synthetic account test database");
        Ok(())
    }

    #[test]
    fn fixture_writes_are_atomic_on_constraint_failure() -> Result<()> {
        let connection = Connection::open_in_memory()?;
        initialize(&connection)?;

        let result = write_fixtures(
            &connection,
            &[
                ("synthetic-valid", "Synthetic valid", "USD", 2),
                ("synthetic-invalid", "Synthetic invalid", "US", 2),
            ],
        );

        assert!(result.is_err());
        assert!(list(&connection)?.is_empty());
        Ok(())
    }

    #[test]
    fn rejects_ambiguous_currency_and_exponent_values() -> Result<()> {
        let connection = Connection::open_in_memory()?;
        initialize(&connection)?;

        let ambiguous_currency = connection.execute(
            "INSERT INTO synthetic_accounts (id, name, currency_code, currency_exponent)
             VALUES ('bad-currency', 'Bad currency', 'US', 2)",
            [],
        );
        let invalid_exponent = connection.execute(
            "INSERT INTO synthetic_accounts (id, name, currency_code, currency_exponent)
             VALUES ('bad-exponent', 'Bad exponent', 'USD', 5)",
            [],
        );

        assert!(ambiguous_currency.is_err());
        assert!(invalid_exponent.is_err());
        Ok(())
    }
}
