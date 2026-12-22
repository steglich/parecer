//! Busca na web pela API da Tavily (`POST {search_base_url}/search`).
//! A chave vai só no cabeçalho `Authorization` e nunca é registrada em log.

use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::collector::http::{FetchError, send_with_retry};
use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    General,
    News,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Depth {
    Basic,
    Advanced,
}

#[derive(Debug, Clone)]
pub struct SearchRequest {
    pub query: String,
    pub topic: Topic,
    pub depth: Depth,
    pub max_results: u32,
    pub country_brazil: bool,
    pub last_month: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TavilyResult {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub published_date: Option<String>,
}

#[derive(Deserialize)]
struct TavilyResponse {
    #[serde(default)]
    results: Vec<TavilyResult>,
}

pub fn parse_results(body: &str) -> Result<Vec<TavilyResult>, serde_json::Error> {
    Ok(serde_json::from_str::<TavilyResponse>(body)?.results)
}

fn body(req: &SearchRequest) -> Value {
    let mut b = Map::new();
    b.insert("query".into(), json!(req.query));
    b.insert("topic".into(), json!(if req.topic == Topic::General { "general" } else { "news" }));
    b.insert("search_depth".into(), json!(if req.depth == Depth::Advanced { "advanced" } else { "basic" }));
    b.insert("chunks_per_source".into(), json!(3));
    b.insert("max_results".into(), json!(req.max_results));
    b.insert("include_published_date".into(), json!(true));
    if req.country_brazil {
        b.insert("country".into(), json!("brazil"));
    }
    if req.last_month {
        b.insert("time_range".into(), json!("month"));
    }
    Value::Object(b)
}

fn unavailable() -> AppError {
    AppError::new("source_unavailable", "O serviço de busca não respondeu. Tente de novo em alguns minutos.")
}

fn quota() -> AppError {
    AppError::new("search_quota", "O limite de uso da Tavily foi atingido. Tente de novo mais tarde.")
}

pub fn network_error() -> AppError {
    AppError::new("network", "Sem conexão com a internet. Verifique sua rede e tente de novo.")
}

fn fetch_error(e: FetchError) -> AppError {
    match e {
        FetchError::Network => network_error(),
        FetchError::Unavailable(429) => quota(),
        FetchError::Timeout | FetchError::Unavailable(_) => unavailable(),
    }
}

pub async fn search(state: &AppState, api_key: &str, req: &SearchRequest) -> Result<Vec<TavilyResult>, AppError> {
    let url = format!("{}/search", state.search_base_url);
    let host = url::Url::parse(&url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    let payload = body(req);
    let resp = send_with_retry(&state.limiter, &host, || state.http.post(&url).bearer_auth(api_key).json(&payload)).await;
    let resp = resp.map_err(fetch_error)?;
    let status = resp.status().as_u16();
    let text = resp.text().await.map_err(|e| {
        log::warn!("falha ao ler a resposta da busca: {}", e.without_url());
        unavailable()
    })?;
    match status {
        200 => parse_results(&text).map_err(|e| {
            log::warn!("resposta da busca em formato inesperado: {e}");
            unavailable()
        }),
        _ => {
            let detail = serde_json::from_str::<Value>(&text)
                .ok()
                .and_then(|v| v["detail"]["error"].as_str().map(str::to_string))
                .unwrap_or_default();
            log::warn!("busca respondeu {status}: {detail}");
            Err(match status {
                401 => AppError::new("search_key_invalid", "A chave da Tavily foi recusada. Confira a chave nas Configurações."),
                432 | 433 => quota(),
                _ => unavailable(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const KEY: &str = "chave-falsa-de-busca";

    fn req(country: bool, month: bool) -> SearchRequest {
        SearchRequest { query: "PETR4 notícias".into(), topic: Topic::General, depth: Depth::Advanced,
            max_results: 5, country_brazil: country, last_month: month }
    }

    async fn server_with(status: u16, body: &str) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(status).set_body_raw(body.to_string(), "application/json"))
            .mount(&server)
            .await;
        server
    }

    #[tokio::test]
    async fn requisicao_e_resultados() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/search"))
            .and(header("authorization", format!("Bearer {KEY}").as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_raw(include_str!("../../tests/fixtures/tavily_dados.json"), "application/json"))
            .mount(&server)
            .await;
        let state = AppState::for_tests(&server.uri());
        let r = search(&state, KEY, &req(true, false)).await.unwrap();
        assert_eq!(r.len(), 5);
        let reqs = server.received_requests().await.unwrap();
        assert!(!reqs[0].url.as_str().contains(KEY));
        let raw = String::from_utf8(reqs[0].body.clone()).unwrap();
        assert!(!raw.contains(KEY));
        let b: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(b["query"], "PETR4 notícias");
        assert_eq!(b["topic"], "general");
        assert_eq!(b["search_depth"], "advanced");
        assert_eq!(b["chunks_per_source"], 3);
        assert_eq!(b["max_results"], 5);
        assert_eq!(b["include_published_date"], true);
        assert_eq!(b["country"], "brazil");
        assert!(b.get("time_range").is_none());
    }

    #[test]
    fn erros_de_envio() {
        let timeout = fetch_error(FetchError::Timeout);
        assert_eq!(timeout.code, "source_unavailable");
        assert_eq!(timeout.message, "O serviço de busca não respondeu. Tente de novo em alguns minutos.");
        assert_eq!(fetch_error(FetchError::Network).code, "network");
    }

    #[test]
    fn campos_opcionais() {
        let b = body(&req(false, true));
        assert!(b.get("country").is_none());
        assert_eq!(b["time_range"], "month");
    }

    #[tokio::test]
    async fn erros() {
        let erro = include_str!("../../tests/fixtures/tavily_erro.json");
        for (status, body, code) in [
            (401, erro, "search_key_invalid"),
            (432, erro, "search_quota"),
            (433, erro, "search_quota"),
            (400, erro, "source_unavailable"),
            (200, "isto não é json", "source_unavailable"),
        ] {
            let server = server_with(status, body).await;
            let e = search(&AppState::for_tests(&server.uri()), KEY, &req(false, false)).await.unwrap_err();
            assert_eq!(e.code, code, "status {status}");
            assert!(!e.message.contains("Unauthorized"));
        }
    }

    // Repetições com espera real (1 + 2 + 4 s).
    #[tokio::test]
    async fn erros_com_repeticao() {
        for (status, code) in [(429, "search_quota"), (500, "source_unavailable")] {
            let server = server_with(status, "{}").await;
            let e = search(&AppState::for_tests(&server.uri()), KEY, &req(false, false)).await.unwrap_err();
            assert_eq!(e.code, code, "status {status}");
            assert_eq!(server.received_requests().await.unwrap().len(), 4);
        }
    }
}
