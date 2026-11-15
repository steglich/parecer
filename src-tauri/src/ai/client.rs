//! Chamadas HTTP ao provedor de IA. Nunca registra a chave, os cabeçalhos ou o corpo enviado.

use std::time::Duration;

use futures_util::StreamExt;
use serde_json::json;
use tokio_util::sync::CancellationToken;

use crate::ai::sse::{SseItem, SseParser};
use crate::error::AppError;
use crate::models::Settings;

pub struct AiOutcome {
    pub text: String,
    pub error: Option<AppError>,
    pub cancelled: bool,
}

fn err_network() -> AppError {
    AppError::new("ai_network", "Não foi possível conectar ao provedor de IA. Verifique a URL base e sua rede.")
}

fn err_timeout(secs: u64) -> AppError {
    AppError::new("ai_timeout", format!("A IA demorou demais para responder (limite de {secs} segundos)."))
}

fn err_bad_response() -> AppError {
    AppError::new("ai_bad_response", "O provedor de IA devolveu uma resposta em formato inesperado.")
}

fn status_error(status: reqwest::StatusCode) -> AppError {
    log::warn!("provedor de IA respondeu com status {}", status.as_u16());
    match status.as_u16() {
        401 | 403 => AppError::new("ai_auth", "A chave da API foi recusada pelo provedor. Confira a chave nas Configurações."),
        404 => AppError::new("ai_not_found", "URL base ou modelo não encontrado no provedor. Confira as Configurações."),
        429 => AppError::new("ai_rate_limit", "O provedor de IA recusou por limite de uso. Tente de novo em alguns minutos."),
        500..=599 => AppError::new("ai_unavailable", "O provedor de IA está indisponível agora. Tente de novo em alguns minutos."),
        _ => err_bad_response(),
    }
}

fn request(http: &reqwest::Client, settings: &Settings, api_key: &str, body: serde_json::Value) -> reqwest::RequestBuilder {
    http.post(format!("{}/chat/completions", settings.ai_base_url))
        .bearer_auth(api_key)
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header(reqwest::header::ACCEPT, "text/event-stream")
        .json(&body)
}

pub async fn stream_analysis(
    http: &reqwest::Client,
    settings: &Settings,
    api_key: &str,
    system: String,
    user: String,
    cancel: &CancellationToken,
    mut on_delta: impl FnMut(&str),
) -> AiOutcome {
    let secs = u64::from(settings.ai_timeout_secs);
    let limit = Duration::from_secs(secs);
    let mut text = String::new();
    let fail = |text: String, e: AppError| AiOutcome { text, error: Some(e), cancelled: false };
    let cancelled = |text: String| AiOutcome { text, error: None, cancelled: true };

    let body = json!({
        "model": settings.ai_model,
        "stream": true,
        "temperature": 0.2,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user},
        ],
    });
    let send = tokio::time::timeout(limit, request(http, settings, api_key, body).send());
    let response = tokio::select! {
        _ = cancel.cancelled() => return cancelled(text),
        r = send => match r {
            Err(_) => return fail(text, err_timeout(secs)),
            Ok(Err(e)) => {
                log::warn!("falha de rede ao chamar a IA: {}", e.without_url());
                return fail(text, err_network());
            }
            Ok(Ok(resp)) => resp,
        },
    };
    if !response.status().is_success() {
        return fail(text, status_error(response.status()));
    }

    let mut stream = response.bytes_stream();
    let mut parser = SseParser::new();
    loop {
        tokio::select! {
            _ = cancel.cancelled() => return cancelled(text),
            next = tokio::time::timeout(limit, stream.next()) => match next {
                Err(_) => return fail(text, err_timeout(secs)),
                Ok(Some(Ok(bytes))) => {
                    for item in parser.push(&bytes) {
                        match item {
                            SseItem::Delta(d) => {
                                text.push_str(&d);
                                on_delta(&d);
                            }
                            SseItem::Done => return AiOutcome { text, error: None, cancelled: false },
                        }
                    }
                }
                Ok(Some(Err(e))) => {
                    log::warn!("falha de rede no streaming da IA: {}", e.without_url());
                    return fail(text, err_network());
                }
                Ok(None) => {
                    return if text.is_empty() {
                        fail(text, err_bad_response())
                    } else {
                        AiOutcome { text, error: None, cancelled: false }
                    };
                }
            },
        }
    }
}

/// Teste de conexão: requisição curta, sem streaming, com limite fixo de 20 segundos.
pub async fn test_connection(http: &reqwest::Client, settings: &Settings, api_key: &str) -> Result<(), AppError> {
    let body = json!({
        "model": settings.ai_model,
        "stream": false,
        "max_tokens": 5,
        "messages": [{"role": "user", "content": "ping"}],
    });
    let resp = match tokio::time::timeout(Duration::from_secs(20), request(http, settings, api_key, body).send()).await {
        Err(_) => return Err(err_timeout(20)),
        Ok(Err(e)) => {
            log::warn!("falha de rede no teste de conexão: {}", e.without_url());
            return Err(err_network());
        }
        Ok(Ok(r)) => r,
    };
    if resp.status().is_success() { Ok(()) } else { Err(status_error(resp.status())) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const KEY: &str = "chave-falsa-de-teste";

    fn settings(uri: &str, timeout: u32) -> Settings {
        Settings { ai_base_url: uri.into(), ai_model: "modelo-x".into(), ai_timeout_secs: timeout, search_max_results: 5 }
    }

    fn sse(parts: &[&str], done: bool) -> String {
        let mut s: String = parts
            .iter()
            .map(|p| format!("data: {{\"choices\":[{{\"delta\":{{\"content\":\"{p}\"}}}}]}}\n\n"))
            .collect();
        if done {
            s.push_str("data: [DONE]\n\n");
        }
        s
    }

    async fn run(server: &MockServer, timeout: u32, cancel: &CancellationToken) -> (AiOutcome, Vec<String>) {
        let http = reqwest::Client::new();
        let mut deltas = Vec::new();
        let out = stream_analysis(&http, &settings(&server.uri(), timeout), KEY, "sys".into(), "usr".into(), cancel, |d| {
            deltas.push(d.to_string())
        })
        .await;
        (out, deltas)
    }

    #[tokio::test]
    async fn sucesso_com_tres_trechos() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .and(header("authorization", format!("Bearer {KEY}").as_str()))
            .respond_with(ResponseTemplate::new(200).set_body_raw(sse(&["A", "B", "C"], true), "text/event-stream"))
            .mount(&server)
            .await;
        let (out, deltas) = run(&server, 10, &CancellationToken::new()).await;
        assert!(out.error.is_none());
        assert_eq!(out.text, "ABC");
        assert_eq!(deltas, vec!["A", "B", "C"]);

        let reqs = server.received_requests().await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&reqs[0].body).unwrap();
        assert_eq!(body["stream"], true);
        assert_eq!(body["model"], "modelo-x");
        assert_eq!(body["temperature"], 0.2);
        assert_eq!(body["messages"][0]["role"], "system");
    }

    #[tokio::test]
    async fn status_de_erro() {
        for (status, code) in [(401, "ai_auth"), (404, "ai_not_found"), (429, "ai_rate_limit"), (500, "ai_unavailable")] {
            let server = MockServer::start().await;
            Mock::given(method("POST")).respond_with(ResponseTemplate::new(status)).mount(&server).await;
            let (out, _) = run(&server, 10, &CancellationToken::new()).await;
            assert_eq!(out.error.unwrap().code, code, "status {status}");
        }
    }

    #[tokio::test]
    async fn tempo_esgotado() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(3)))
            .mount(&server)
            .await;
        let (out, _) = run(&server, 1, &CancellationToken::new()).await;
        let err = out.error.unwrap();
        assert_eq!(err.code, "ai_timeout");
        assert!(err.message.contains("1 segundos"));
    }

    #[tokio::test]
    async fn cancelado() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(3)))
            .mount(&server)
            .await;
        let cancel = CancellationToken::new();
        cancel.cancel();
        let (out, _) = run(&server, 10, &cancel).await;
        assert!(out.cancelled);
        assert!(out.error.is_none());
    }

    #[tokio::test]
    async fn fim_sem_done_com_texto() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(sse(&["X", "Y"], false), "text/event-stream"))
            .mount(&server)
            .await;
        let (out, _) = run(&server, 10, &CancellationToken::new()).await;
        assert!(out.error.is_none());
        assert_eq!(out.text, "XY");
    }

    #[tokio::test]
    async fn teste_de_conexao() {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
        assert!(test_connection(&reqwest::Client::new(), &settings(&server.uri(), 10), KEY).await.is_ok());

        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(401)).mount(&server).await;
        let err = test_connection(&reqwest::Client::new(), &settings(&server.uri(), 10), KEY).await.unwrap_err();
        assert_eq!(err.code, "ai_auth");
    }
}
