use rusqlite::Connection;

use crate::error::AppError;
use crate::models::{AiStatus, AssetType, HistoryItem, ResearchResult};

fn to_text<T: serde::Serialize>(v: &T) -> Result<String, AppError> {
    // Enums simples serializam como "texto"; tiramos as aspas.
    Ok(serde_json::to_string(v)?.trim_matches('"').to_string())
}

fn from_text<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(&format!("\"{s}\""))
}

/// Sem `conversation_id`, a linha começa uma conversa com o próprio `id` (design D65).
pub fn insert(conn: &Connection, r: &ResearchResult) -> Result<i64, AppError> {
    let ai_error_json = r.ai_error.as_ref().map(serde_json::to_string).transpose()?;
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO analyses (ticker, asset_type, question, dataset_json, analysis_text, ai_model,
                               ai_status, ai_error_json, created_at, conversation_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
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
            r.conversation_id,
        ],
    )?;
    let id = tx.last_insert_rowid();
    if r.conversation_id.is_none() {
        tx.execute("UPDATE analyses SET conversation_id = id WHERE id = ?1", [id])?;
    }
    tx.commit()?;
    Ok(id)
}

fn conv_err(e: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
}

/// Um item por conversa, da respondida por último à mais antiga (design D70).
pub fn list(conn: &Connection, limit: u32) -> Result<Vec<HistoryItem>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT c.cid, l.ticker, l.asset_type, f.question, l.ai_status, l.created_at, c.turns
         FROM (SELECT COALESCE(conversation_id, id) AS cid, MIN(id) AS first_id, MAX(id) AS last_id,
                      COUNT(*) AS turns
               FROM analyses GROUP BY cid) c
         JOIN analyses f ON f.id = c.first_id
         JOIN analyses l ON l.id = c.last_id
         ORDER BY l.created_at DESC, l.id DESC LIMIT ?1",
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
            turns: r.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// As respostas de uma conversa, em ordem de criação. Nunca devolve uma lista vazia.
pub fn conversation(conn: &Connection, id: i64) -> Result<Vec<ResearchResult>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT question, dataset_json, analysis_text, ai_model, ai_status, ai_error_json, created_at, id
         FROM analyses WHERE COALESCE(conversation_id, id) = ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map([id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, Option<String>>(5)?,
            crate::db::ts_from_sql(r, 6)?,
            r.get::<_, i64>(7)?,
        ))
    })?;
    let mut turns = Vec::new();
    for row in rows {
        let (question, dataset_json, analysis_text, ai_model, ai_status, ai_error_json, created_at, analysis_id) = row?;
        turns.push(ResearchResult {
            analysis_id: Some(analysis_id),
            conversation_id: Some(id),
            dataset: serde_json::from_str(&dataset_json)?,
            question,
            analysis_text,
            ai_status: from_text(&ai_status)?,
            ai_error: ai_error_json.as_deref().map(serde_json::from_str).transpose()?,
            ai_model,
            created_at,
        });
    }
    if turns.is_empty() {
        return Err(AppError::new(
            "conversation_not_found",
            "Esta conversa não está mais no histórico. Comece uma nova pesquisa.",
        ));
    }
    Ok(turns)
}

pub fn clear(conn: &Connection) -> Result<(), AppError> {
    conn.execute("DELETE FROM analyses", [])?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::db::test_conn;
    use crate::error::AppError;
    use crate::models::{AssetInfo, Dataset, Gap, SourceDoc, SourceKind};
    use chrono::{Duration, TimeZone, Utc};

    pub(crate) fn exemplo(ticker: &str, minutos: i64) -> ResearchResult {
        let t = Utc.with_ymd_and_hms(2026, 11, 15, 12, 0, 0).unwrap() + Duration::minutes(minutos);
        ResearchResult {
            analysis_id: None,
            conversation_id: None,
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
        let lido = conversation(&conn, id).unwrap().remove(0);
        let mut esperado = r.clone();
        esperado.analysis_id = Some(id);
        esperado.conversation_id = Some(id);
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
        let lido = conversation(&conn, id).unwrap().remove(0);
        assert_eq!(lido.dataset.searches, None);
        assert!(lido.dataset.asset.type_from_user);
    }

    #[test]
    fn get_ausente() {
        assert_eq!(conversation(&test_conn(), 42).unwrap_err().code, "conversation_not_found");
    }

    fn turno(conn: &Connection, conversation_id: Option<i64>, ticker: &str, minutos: i64) -> i64 {
        let r = ResearchResult { conversation_id, question: format!("{ticker} {minutos}"), ..exemplo(ticker, minutos) };
        insert(conn, &r).unwrap()
    }

    #[test]
    fn primeira_consulta_e_continuacao() {
        let conn = test_conn();
        let first = turno(&conn, None, "PETR4", 0);
        let second = turno(&conn, Some(first), "VALE3", 1);
        let turns = conversation(&conn, first).unwrap();
        assert_eq!(turns.iter().map(|t| t.analysis_id).collect::<Vec<_>>(), [Some(first), Some(second)]);
        assert!(turns.iter().all(|t| t.conversation_id == Some(first)));
        assert_eq!(conversation(&conn, second).unwrap_err().code, "conversation_not_found");
    }

    #[test]
    fn lista_agrupada_por_conversa() {
        let conn = test_conn();
        let a = turno(&conn, None, "AAAA3", 0);
        let b = turno(&conn, None, "BBBB3", 1);
        let c = turno(&conn, None, "CCCC3", 2);
        turno(&conn, Some(a), "DDDD3", 3);
        // Linha gravada por uma versão anterior, sem a coluna.
        conn.execute("UPDATE analyses SET conversation_id = NULL WHERE id = ?1", [c]).unwrap();
        let l = list(&conn, 2).unwrap();
        assert_eq!(l.iter().map(|i| i.id).collect::<Vec<_>>(), [a, c]);
        assert_eq!((l[0].ticker.as_str(), l[0].question.as_str(), l[0].turns), ("DDDD3", "AAAA3 0", 2));
        assert_eq!(l[1].turns, 1);
        assert_eq!(list(&conn, 10).unwrap()[2].id, b);
        assert_eq!(conversation(&conn, c).unwrap().len(), 1);
    }

    #[test]
    fn clear_esvazia() {
        let conn = test_conn();
        insert(&conn, &exemplo("PETR4", 0)).unwrap();
        clear(&conn).unwrap();
        assert!(list(&conn, 10).unwrap().is_empty());
    }
}
