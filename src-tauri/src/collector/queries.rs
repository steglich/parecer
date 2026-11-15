//! Texto das buscas e conversão dos resultados da Tavily em fontes.

use std::collections::HashSet;

use chrono::{DateTime, Utc};

use crate::collector::tavily::TavilyResult;
use crate::models::{AssetType, SourceDoc, SourceKind};

pub const EXCERPT_CHARS: usize = 2000;
pub const QUESTION_QUERY_CHARS: usize = 300;

pub fn data_query(ticker: &str, asset_type: AssetType) -> String {
    match asset_type {
        AssetType::Acao => format!("{ticker} ação cotação hoje P/L dividend yield balanço"),
        AssetType::Bdr => format!("{ticker} BDR cotação hoje P/L dividend yield balanço"),
        AssetType::Fii => format!("{ticker} FII cotação hoje P/VP dividend yield últimos rendimentos"),
        AssetType::Etf => format!("{ticker} ETF cotação hoje composição da carteira taxa de administração"),
        AssetType::Outro => format!("{ticker} cotação hoje indicadores dividend yield P/VP composição"),
    }
}

pub fn news_query(ticker: &str) -> String {
    format!("{ticker} notícias")
}

pub fn question_query(ticker: &str, question: &str) -> String {
    let q: String = question.chars().take(QUESTION_QUERY_CHARS).collect();
    format!("{ticker} {q}")
}

fn publisher(url: &str) -> Option<String> {
    let host = url::Url::parse(url).ok()?.host_str()?.to_string();
    Some(host.strip_prefix("www.").map(str::to_string).unwrap_or(host))
}

pub fn map_results(results: Vec<TavilyResult>, kind: SourceKind, now: DateTime<Utc>) -> Vec<SourceDoc> {
    let mut seen = HashSet::new();
    let mut docs = Vec::new();
    for r in results {
        let Some(url) = r.url.map(|u| u.trim().to_string()) else { continue };
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            continue;
        }
        let Some(content) = r.content.map(|c| c.trim().to_string()).filter(|c| !c.is_empty()) else {
            continue;
        };
        let Some(publisher) = publisher(&url) else { continue };
        if !seen.insert(url.clone()) {
            continue;
        }
        let title = r
            .title
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| publisher.clone());
        docs.push(SourceDoc {
            id: 0,
            kind,
            title,
            url,
            publisher,
            published_at: r.published_date,
            excerpt: content.chars().take(EXCERPT_CHARS).collect(),
            collected_at: now,
        });
    }
    docs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(json: &str) -> Vec<TavilyResult> {
        crate::collector::tavily::parse_results(json).unwrap()
    }

    #[test]
    fn textos_das_buscas() {
        let q = data_query("MXRF11", AssetType::Fii);
        for t in ["MXRF11", "P/VP", "dividend yield", "rendimentos"] {
            assert!(q.contains(t), "{t}");
        }
        let q = data_query("BOVA11", AssetType::Etf);
        assert!(q.contains("composição") && q.contains("taxa de administração"));
        assert_eq!(news_query("PETR4"), "PETR4 notícias");
        let longa = "á".repeat(400);
        assert_eq!(question_query("PETR4", &longa).chars().count(), "PETR4 ".len() + 300);
    }

    #[test]
    fn resultados_sujos() {
        let docs = map_results(fixture(include_str!("../../tests/fixtures/tavily_sujo.json")), SourceKind::Web, Utc::now());
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].url, "https://www.duplicada.com/a");
        assert_eq!(docs[0].title, "Duplicada");
        assert_eq!(docs[1].excerpt.chars().count(), 2000);
        assert_eq!(docs[1].kind, SourceKind::Web);
    }

    #[test]
    fn publisher_titulo_e_data() {
        let r = vec![TavilyResult {
            title: None,
            url: Some("https://www.exemplo.com.br/x".into()),
            content: Some("texto".into()),
            published_date: None,
        }];
        let d = &map_results(r, SourceKind::News, Utc::now())[0];
        assert_eq!(d.publisher, "exemplo.com.br");
        assert_eq!(d.title, "exemplo.com.br");
        assert_eq!(d.published_at, None);
        assert_eq!(d.id, 0);
    }
}
