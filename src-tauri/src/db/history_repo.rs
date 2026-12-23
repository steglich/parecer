use rusqlite::{Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::{AiStatus, AssetType, HistoryItem, ResearchResult};

fn to_text<T: serde::Serialize>(v: &T) -> Result<String, AppError> {
    // Enums simples serializam como "texto"; tiramos as aspas.
    Ok(serde_json::to_string(v)?.trim_matches('"').to_string())
}

fn from_text<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(&format!("\"{s}\""))
}

pub fn insert(conn: &Connection, r: &ResearchResult) -> Result<i64, AppError> {
    let ai_error_json = r.ai_error.as_ref().map(serde_json::to_string).transpose()?;
    conn.execute(
        "INSERT INTO analyses (ticker, asset_type, question, dataset_json, analysis_text, ai_model,
                               ai_status, ai_error_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        rusqlite::params![
            r.dataset.asset.ticker,
            to_text(&r.dataset.asset.asset_type)?,
            r.question,
            serde_json::to_string(&r.dataset)?,
            r.analysis_text,
            r.ai_model,
            to_text(&r.ai_status)?,
            ai_error_json,
            crate::db::ts_to_sql(&r.created_at),
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

fn conv_err(e: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
}

pub fn list(conn: &Connection, limit: u32) -> Result<Vec<HistoryItem>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, ticker, asset_type, question, ai_status, created_at
         FROM analyses ORDER BY created_at DESC, id DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |r| {
        let asset_type: String = r.get(2)?;
        let ai_status: String = r.get(4)?;
        Ok(HistoryItem {
            id: r.get(0)?,
            ticker: r.get(1)?,
            asset_type: from_text::<AssetType>(&asset_type).map_err(conv_err)?,
            question: r.get(3)?,
            ai_status: from_text::<AiStatus>(&ai_status).map_err(conv_err)?,
            created_at: crate::db::ts_from_sql(r, 5)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn get(conn: &Connection, id: i64) -> Result<Option<ResearchResult>, AppError> {
    let row = conn
        .query_row(
            "SELECT question, dataset_json, analysis_text, ai_model, ai_status, ai_error_json, created_at
             FROM analyses WHERE id = ?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    crate::db::ts_from_sql(r, 6)?,
                ))
            },
        )
        .optional()?;
    let Some((question, dataset_json, analysis_text, ai_model, ai_status, ai_error_json, created_at)) = row
    else {
        return Ok(None);
    };
    Ok(Some(ResearchResult {
        analysis_id: Some(id),
        dataset: serde_json::from_str(&dataset_json)?,
        question,
        analysis_text,
        ai_status: from_text(&ai_status)?,
        ai_error: ai_error_json.as_deref().map(serde_json::from_str).transpose()?,
        ai_model,
        created_at,
    }))
}

pub fn clear(conn: &Connection) -> Result<(), AppError> {
    conn.execute("DELETE FROM analyses", [])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_conn;
    use crate::error::AppError;
    use crate::models::{AssetInfo, Dataset, Gap, SourceDoc, SourceKind};
    use chrono::{Duration, TimeZone, Utc};

    fn exemplo(ticker: &str, minutos: i64) -> ResearchResult {
        let t = Utc.with_ymd_and_hms(2026, 11, 15, 12, 0, 0).unwrap() + Duration::minutes(minutos);
        ResearchResult {
            analysis_id: None,
            dataset: Dataset {
                asset: AssetInfo { ticker: ticker.into(), asset_type: AssetType::Acao, type_from_user: false },
                sources: vec![SourceDoc {
                    id: 1,
                    kind: SourceKind::News,
                    title: "Notícia".into(),
                    url: "https://exemplo.com/n".into(),
                    publisher: "exemplo.com".into(),
                    published_at: None,
                    excerpt: "texto".into(),
                    collected_at: t,
                }],
                gaps: vec![Gap { label: "Notícias".into(), reason: "falhou".into() }],
                from_cache: false,
                stale: false,
                oldest_collected_at: t,
                queried_at: t,
                searches: Some(vec![crate::models::SearchKind::News]),
            },
            question: "Como está?".into(),
            analysis_text: "Análise".into(),
            ai_status: AiStatus::Partial,
            ai_error: Some(AppError::new("ai_timeout", "demorou")),
            ai_model: "modelo-x".into(),
            created_at: t,
        }
    }

    #[test]
    fn ids_crescentes_e_lista_ordenada() {
        let conn = test_conn();
        let a = insert(&conn, &exemplo("AAAA3", 0)).unwrap();
        let b = insert(&conn, &exemplo("BBBB3", 1)).unwrap();
        let c = insert(&conn, &exemplo("CCCC3", 2)).unwrap();
        assert!(a < b && b < c);
        let l = list(&conn, 2).unwrap();
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].ticker, "CCCC3");
        assert_eq!(l[1].ticker, "BBBB3");
    }

    #[test]
    fn get_igual_ao_inserido() {
        let conn = test_conn();
        let r = exemplo("PETR4", 0);
        let id = insert(&conn, &r).unwrap();
        let lido = get(&conn, id).unwrap().unwrap();
        let mut esperado = r.clone();
        esperado.analysis_id = Some(id);
        assert_eq!(serde_json::to_value(&lido).unwrap(), serde_json::to_value(&esperado).unwrap());
        assert_eq!(lido.ai_error.unwrap().code, "ai_timeout");
    }

    #[test]
    fn dataset_antigo_sem_buscas() {
        let conn = test_conn();
        let id = insert(&conn, &exemplo("PETR4", 0)).unwrap();
        let old = r#"{"asset":{"ticker":"PETR4","assetType":"acao","typeFromUser":true},"sources":[],"gaps":[],
            "fromCache":false,"stale":false,"oldestCollectedAt":"2026-11-15T12:00:00Z","queriedAt":"2026-11-15T12:00:00Z"}"#;
        conn.execute("UPDATE analyses SET dataset_json = ?1 WHERE id = ?2", rusqlite::params![old, id]).unwrap();
        let lido = get(&conn, id).unwrap().unwrap();
        assert_eq!(lido.dataset.searches, None);
        assert!(lido.dataset.asset.type_from_user);
    }

    #[test]
    fn get_ausente() {
        assert!(get(&test_conn(), 42).unwrap().is_none());
    }

    #[test]
    fn clear_esvazia() {
        let conn = test_conn();
        insert(&conn, &exemplo("PETR4", 0)).unwrap();
        clear(&conn).unwrap();
        assert!(list(&conn, 10).unwrap().is_empty());
    }
}
