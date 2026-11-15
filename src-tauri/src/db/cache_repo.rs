use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension};

use crate::error::AppError;

pub fn get(conn: &Connection, cache_key: &str) -> Result<Option<(String, DateTime<Utc>)>, AppError> {
    Ok(conn
        .query_row(
            "SELECT payload_json, collected_at FROM cache_entries WHERE cache_key = ?1",
            [cache_key],
            |r| Ok((r.get(0)?, crate::db::ts_from_sql(r, 1)?)),
        )
        .optional()?)
}

pub fn put(
    conn: &Connection,
    cache_key: &str,
    ticker: &str,
    section: &str,
    payload_json: &str,
    collected_at: DateTime<Utc>,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT OR REPLACE INTO cache_entries (cache_key, ticker, section, payload_json, collected_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![cache_key, ticker, section, payload_json, crate::db::ts_to_sql(&collected_at)],
    )?;
    Ok(())
}

pub fn clear(conn: &Connection) -> Result<(), AppError> {
    conn.execute("DELETE FROM cache_entries", [])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_conn;
    use chrono::TimeZone;

    #[test]
    fn chave_ausente() {
        assert!(get(&test_conn(), "data:PETR4:acao").unwrap().is_none());
    }

    #[test]
    fn put_get_substitui_e_clear() {
        let conn = test_conn();
        let t1 = Utc.with_ymd_and_hms(2026, 11, 15, 12, 0, 0).unwrap();
        let t2 = Utc.with_ymd_and_hms(2026, 11, 15, 13, 0, 0).unwrap();
        put(&conn, "k", "PETR4", "data", "{\"a\":1}", t1).unwrap();
        assert_eq!(get(&conn, "k").unwrap(), Some(("{\"a\":1}".into(), t1)));
        put(&conn, "k", "PETR4", "data", "{\"a\":2}", t2).unwrap();
        assert_eq!(get(&conn, "k").unwrap(), Some(("{\"a\":2}".into(), t2)));
        clear(&conn).unwrap();
        let n: i64 = conn.query_row("SELECT count(*) FROM cache_entries", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }
}
