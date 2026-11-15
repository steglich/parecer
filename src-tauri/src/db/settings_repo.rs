use rusqlite::{Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::Settings;

fn read(conn: &Connection, key: &str) -> Result<Option<String>, AppError> {
    Ok(conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0))
        .optional()?)
}

pub fn load(conn: &Connection) -> Result<Settings, AppError> {
    Ok(Settings {
        ai_base_url: read(conn, "ai_base_url")?.unwrap_or_else(|| "https://api.openai.com/v1".into()),
        ai_model: read(conn, "ai_model")?.unwrap_or_default(),
        ai_timeout_secs: read(conn, "ai_timeout_secs")?.and_then(|v| v.parse().ok()).unwrap_or(60),
        search_max_results: read(conn, "search_max_results")?.and_then(|v| v.parse().ok()).unwrap_or(5),
    })
}

pub fn save(conn: &Connection, s: &Settings) -> Result<(), AppError> {
    let pairs = [
        ("ai_base_url", s.ai_base_url.clone()),
        ("ai_model", s.ai_model.clone()),
        ("ai_timeout_secs", s.ai_timeout_secs.to_string()),
        ("search_max_results", s.search_max_results.to_string()),
    ];
    for (k, v) in pairs {
        conn.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)", [k, v.as_str()])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_conn;

    #[test]
    fn banco_vazio_devolve_padroes() {
        let s = load(&test_conn()).unwrap();
        assert_eq!(
            s,
            Settings {
                ai_base_url: "https://api.openai.com/v1".into(),
                ai_model: "".into(),
                ai_timeout_secs: 60,
                search_max_results: 5,
            }
        );
    }

    #[test]
    fn save_e_load() {
        let conn = test_conn();
        let s = Settings {
            ai_base_url: "https://api.exemplo.com/v1".into(),
            ai_model: "modelo-x".into(),
            ai_timeout_secs: 120,
            search_max_results: 8,
        };
        save(&conn, &s).unwrap();
        assert_eq!(load(&conn).unwrap(), s);
    }
}
