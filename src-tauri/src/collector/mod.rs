//! Coleta de fontes: busca na web (Tavily) e leitura de PDFs anexados.

pub mod http;
pub mod market_hours;
pub mod pdf;
pub mod queries;
pub mod tavily;
pub mod ticker;

use chrono::Utc;

use crate::error::AppError;
use crate::models::{AssetInfo, SectionData, SectionKind, Settings, SourceDoc, SourceKind};
use crate::state::AppState;
use tavily::{Depth, SearchRequest, Topic};

pub async fn collect_section(
    state: &AppState,
    asset: &AssetInfo,
    section: SectionKind,
    settings: &Settings,
    api_key: &str,
) -> Result<SectionData, AppError> {
    let t = &asset.ticker;
    let (req, kind) = match section {
        SectionKind::Data => (
            SearchRequest {
                query: queries::data_query(t, asset.asset_type),
                topic: Topic::General,
                depth: Depth::Advanced,
                max_results: settings.search_max_results,
                country_brazil: ticker::is_b3(t),
                last_month: false,
            },
            SourceKind::Web,
        ),
        SectionKind::News => (
            SearchRequest {
                query: queries::news_query(t),
                topic: Topic::News,
                depth: Depth::Basic,
                max_results: settings.search_max_results,
                country_brazil: false,
                last_month: true,
            },
            SourceKind::News,
        ),
    };
    let results = tavily::search(state, api_key, &req).await?;
    let now = Utc::now();
    Ok(SectionData { docs: queries::map_results(results, kind, now), collected_at: now })
}

pub async fn collect_question(
    state: &AppState,
    asset: &AssetInfo,
    question: &str,
    settings: &Settings,
    api_key: &str,
) -> Result<Vec<SourceDoc>, AppError> {
    let req = SearchRequest {
        query: queries::question_query(&asset.ticker, question),
        topic: Topic::General,
        depth: Depth::Advanced,
        max_results: settings.search_max_results,
        country_brazil: ticker::is_b3(&asset.ticker),
        last_month: false,
    };
    let results = tavily::search(state, api_key, &req).await?;
    Ok(queries::map_results(results, SourceKind::Web, Utc::now()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AssetType;
    use serde_json::Value;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn asset(t: &str, a: AssetType) -> AssetInfo {
        AssetInfo { ticker: t.into(), asset_type: a, type_from_user: false }
    }

    fn settings() -> Settings {
        Settings { ai_base_url: "http://x".into(), ai_model: "m".into(), ai_timeout_secs: 60, search_max_results: 7 }
    }

    async fn server(fixture: &'static str) -> MockServer {
        let s = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(fixture, "application/json"))
            .mount(&s)
            .await;
        s
    }

    async fn last_body(s: &MockServer) -> Value {
        serde_json::from_slice(&s.received_requests().await.unwrap().last().unwrap().body).unwrap()
    }

    #[tokio::test]
    async fn secao_de_dados_b3() {
        let s = server(include_str!("../../tests/fixtures/tavily_dados.json")).await;
        let st = AppState::for_tests(&s.uri());
        let d = collect_section(&st, &asset("PETR4", AssetType::Acao), SectionKind::Data, &settings(), "k").await.unwrap();
        assert!(d.docs.iter().all(|d| d.kind == SourceKind::Web));
        assert!(!d.docs.is_empty());
        let b = last_body(&s).await;
        assert_eq!(b["topic"], "general");
        assert_eq!(b["search_depth"], "advanced");
        assert_eq!(b["country"], "brazil");
        assert_eq!(b["max_results"], 7);
    }

    #[tokio::test]
    async fn secao_de_dados_fora_da_b3() {
        let s = server(include_str!("../../tests/fixtures/tavily_dados.json")).await;
        let st = AppState::for_tests(&s.uri());
        collect_section(&st, &asset("AAPL", AssetType::Acao), SectionKind::Data, &settings(), "k").await.unwrap();
        assert!(last_body(&s).await.get("country").is_none());
    }

    #[tokio::test]
    async fn secao_de_noticias() {
        let s = server(include_str!("../../tests/fixtures/tavily_noticias.json")).await;
        let st = AppState::for_tests(&s.uri());
        let d = collect_section(&st, &asset("PETR4", AssetType::Acao), SectionKind::News, &settings(), "k").await.unwrap();
        assert_eq!(d.docs.len(), 4);
        assert!(d.docs.iter().all(|d| d.kind == SourceKind::News));
        let b = last_body(&s).await;
        assert_eq!(b["topic"], "news");
        assert_eq!(b["search_depth"], "basic");
        assert_eq!(b["time_range"], "month");
        assert!(b.get("country").is_none());
    }

    #[tokio::test]
    async fn busca_da_pergunta() {
        let s = server(include_str!("../../tests/fixtures/tavily_dados.json")).await;
        let st = AppState::for_tests(&s.uri());
        collect_question(&st, &asset("PETR4", AssetType::Acao), "Como estão os dividendos?", &settings(), "k").await.unwrap();
        assert_eq!(last_body(&s).await["query"], "PETR4 Como estão os dividendos?");
    }
}
