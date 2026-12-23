//! Banco SQLite local: abertura e migrações.

pub mod cache_repo;
pub mod history_repo;
pub mod settings_repo;

use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::Connection;

use crate::error::AppError;

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        log::error!("erro no banco: {err}");
        AppError::new("db_error", "Erro ao acessar os dados locais.")
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        log::error!("erro de JSON no banco: {err}");
        AppError::new("db_error", "Erro ao acessar os dados locais.")
    }
}

/// Data em texto ISO 8601 UTC, como gravada nas colunas `*_at`.
pub fn ts_to_sql(dt: &DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Lê uma coluna de data gravada por `ts_to_sql`.
pub fn ts_from_sql(row: &rusqlite::Row, idx: usize) -> rusqlite::Result<DateTime<Utc>> {
    let text: String = row.get(idx)?;
    DateTime::parse_from_rfc3339(&text)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e)))
}

/// Abre o banco, aplica os PRAGMA e roda as migrações.
pub fn open(path: &Path) -> Result<Connection, AppError> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrate(&conn)?;
    Ok(conn)
}

/// Conversa como coluna (design D65). Linhas antigas viram conversas de uma pergunta.
const MIGRATION_2: &str = "BEGIN;
    ALTER TABLE analyses ADD COLUMN conversation_id INTEGER;
    UPDATE analyses SET conversation_id = id;
    CREATE INDEX idx_analyses_conversation ON analyses(conversation_id);
    PRAGMA user_version = 2;
    COMMIT;";

/// Aplica as migrações pendentes, controladas por `PRAGMA user_version`.
pub fn migrate(conn: &Connection) -> Result<(), AppError> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version < 1 {
        conn.execute_batch(
            "BEGIN;
            CREATE TABLE settings (
              key   TEXT PRIMARY KEY,
              value TEXT NOT NULL
            );
            CREATE TABLE cache_entries (
              cache_key    TEXT PRIMARY KEY,
              ticker       TEXT NOT NULL,
              section      TEXT NOT NULL,
              payload_json TEXT NOT NULL,
              collected_at TEXT NOT NULL
            );
            CREATE TABLE analyses (
              id            INTEGER PRIMARY KEY AUTOINCREMENT,
              ticker        TEXT NOT NULL,
              asset_type    TEXT NOT NULL,
              question      TEXT NOT NULL,
              dataset_json  TEXT NOT NULL,
              analysis_text TEXT NOT NULL DEFAULT '',
              ai_model      TEXT NOT NULL DEFAULT '',
              ai_status     TEXT NOT NULL,
              ai_error_json TEXT,
              created_at    TEXT NOT NULL
            );
            CREATE INDEX idx_analyses_created ON analyses(created_at DESC);
            PRAGMA user_version = 1;
            COMMIT;",
        )?;
    }
    if version < 2 {
        conn.execute_batch(MIGRATION_2)?;
    }
    Ok(())
}

#[cfg(test)]
pub fn test_conn() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    migrate(&conn).unwrap();
    conn
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migra_duas_vezes() {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        migrate(&conn).unwrap();
        let v: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0)).unwrap();
        assert_eq!(v, 2);
        for t in ["settings", "cache_entries", "analyses"] {
            let n: i64 = conn
                .query_row(
                    "SELECT count(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    [t],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(n, 1, "tabela {t}");
        }
    }

    #[test]
    fn migra_banco_na_versao_1_com_pesquisas() {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        // Volta ao esquema da versão 1.
        conn.execute_batch(
            "DROP INDEX idx_analyses_conversation;
             ALTER TABLE analyses DROP COLUMN conversation_id;
             PRAGMA user_version = 1;
             INSERT INTO analyses (ticker, asset_type, question, dataset_json, ai_status, created_at)
             VALUES ('PETR4', 'acao', 'q', '{}', 'ok', 't'), ('VALE3', 'acao', 'q', '{}', 'ok', 't');",
        )
        .unwrap();
        migrate(&conn).unwrap();
        migrate(&conn).unwrap();
        let n: i64 = conn
            .query_row("SELECT count(*) FROM analyses WHERE conversation_id = id", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 2);
    }
}
