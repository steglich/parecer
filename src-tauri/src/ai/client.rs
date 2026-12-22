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

fn status_error(status: reqwest::StatusCode, code: Option<&str>) -> AppError {
    log::warn!("provedor de IA respondeu com status {} (código: {})", status.as_u16(), code.unwrap_or("-"));
    match status.as_u16() {
        400 if code == Some("context_length_exceeded") => err_too_large(),
        400 => {
            let detail = code.map(|c| format!(" ({c})")).unwrap_or_default();
            AppError::new("ai_rejected", format!("O provedor de IA recusou a requisição{detail}. Confira o modelo nas Configurações."))
        }
        401 | 403 => AppError::new("ai_auth", "A chave da API foi recusada pelo provedor. Confira a chave nas Configurações."),
        402 => AppError::new("ai_no_credit", "O provedor de IA recusou por falta de saldo. Confira sua conta no provedor."),
        404 => AppError::new("ai_not_found", "URL base ou modelo não encontrado no provedor. Confira as Configurações."),
        413 => err_too_large(),
        429 => AppError::new("ai_rate_limit", "O provedor de IA recusou por limite de uso. Tente de novo em alguns minutos."),
        500..=599 => AppError::new("ai_unavailable", "O provedor de IA está indisponível agora. Tente de novo em alguns minutos."),
        _ => err_bad_response(),
    }
}

fn err_too_large() -> AppError {
    AppError::new("ai_too_large", "O conteúdo enviado passa do limite do modelo. Use menos PDFs, menos resultados por busca ou outro modelo.")
}

/// Só o `error.code` do corpo, e só se for formado por letras minúsculas e `_`:
/// o resto é texto livre do provedor, que pode repetir parte da chave.
async fn error_code(mut resp: reqwest::Response) -> Option<String> {
    const MAX_BODY: usize = 64 * 1024;
    let read = async {
        let mut body = Vec::new();
        while let Some(chunk) = resp.chunk().await.ok()? {
            if body.len() + chunk.len() > MAX_BODY {
                return None;
            }
            body.extend_from_slice(&chunk);
        }
        serde_json::from_slice::<serde_json::Value>(&body).ok()
    };
    let value = tokio::time::timeout(Duration::from_secs(5), read).await.ok()??;
    let code = value["error"]["code"].as_str()?;
    let valid = (1..=60).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
    valid.then(|| code.to_string())
}

async fn response_error(resp: reqwest::Response) -> AppError {
    let status = resp.status();
    let code = if status.as_u16() == 400 { error_code(resp).await } else { None };
    status_error(status, code.as_deref())
}

/// Decide o fim da análise (design D25).
fn outcome(text: String, errored: bool, reason: Option<&str>, done: bool, interrupted: Option<AppError>) -> AiOutcome {
    let error = if errored {
        Some(AppError::new("ai_stream_error", "O provedor de IA interrompeu a resposta com um erro. Tente de novo em alguns minutos."))
    } else if reason == Some("length") {
        Some(AppError::new("ai_truncated", "A análise foi cortada pelo limite de tamanho do modelo."))
    } else if reason == Some("content_filter") {
        Some(AppError::new("ai_filtered", "O provedor de IA interrompeu a resposta pelo filtro de conteúdo."))
    } else if let Some(e) = interrupted.filter(|_| reason != Some("stop")) {
        Some(e)
    } else if text.is_empty() {
        Some(err_bad_response())
    } else if done || reason == Some("stop") {
        None
    } else {
        Some(AppError::new("ai_incomplete", "A resposta da IA terminou antes do fim. Tente de novo."))
    };
    AiOutcome { text, error, cancelled: false }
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
        return tokio::select! {
            _ = cancel.cancelled() => cancelled(text),
            e = response_error(response) => fail(text, e),
        };
    }

    let mut stream = response.bytes_stream();
    let mut parser = SseParser::new();
    let mut reason: Option<String> = None;
    let mut errored = false;
    let mut done = false;
    let interrupted = loop {
        let (items, ended) = tokio::select! {
            _ = cancel.cancelled() => return cancelled(text),
            next = tokio::time::timeout(limit, stream.next()) => match next {
                Err(_) => break Some(err_timeout(secs)),
                Ok(Some(Ok(bytes))) => (parser.push(&bytes), false),
                Ok(Some(Err(e))) => {
                    log::warn!("falha de rede no streaming da IA: {}", e.without_url());
                    break Some(err_network());
                }
                Ok(None) => (parser.finish(), true),
            },
        };
        for item in items {
            match item {
                SseItem::Delta(d) => {
                    text.push_str(&d);
                    on_delta(&d);
                }
                // Motivo desconhecido não é sinal de fim.
                SseItem::Finish(r) => {
                    if matches!(r.as_str(), "stop" | "length" | "content_filter") {
                        reason = Some(r);
                    }
                }
                SseItem::Error => {
                    errored = true;
                    break;
                }
                SseItem::Done => done = true,
            }
        }
        if errored || done || ended {
            break None;
        }
    };
    outcome(text, errored, reason.as_deref(), done, interrupted)
}

/// Teste de conexão: requisição curta, sem streaming, com limite fixo de 20 segundos.
pub async fn test_connection(http: &reqwest::Client, settings: &Settings, api_key: &str) -> Result<(), AppError> {
    let body = json!({
        "model": settings.ai_model,
        "stream": false,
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
    if resp.status().is_success() { Ok(()) } else { Err(response_error(resp).await) }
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

    fn assert_keys(body: &serde_json::Value) {
        let mut keys: Vec<_> = body.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["messages", "model", "stream"]);
    }

    async fn run_body(body: String) -> AiOutcome {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
            .mount(&server)
            .await;
        run(&server, 10, &CancellationToken::new()).await.0
    }

    fn finish_line(reason: &str) -> String {
        format!("data: {{\"choices\":[{{\"delta\":{{}},\"finish_reason\":\"{reason}\"}}]}}\n\n")
    }

    const DONE: &str = "data: [DONE]\n\n";
    const ERROR: &str = "data: {\"error\":{\"message\":\"x\"}}\n\n";

    #[tokio::test]
    async fn tabela_do_fim() {
        let x = sse(&["X"], false);
        let cases = [
            (format!("{x}{ERROR}{DONE}"), Some("ai_stream_error"), "X"),
            (format!("{x}{}{DONE}", finish_line("length")), Some("ai_truncated"), "X"),
            (format!("{x}{}", finish_line("content_filter")), Some("ai_filtered"), "X"),
            (format!("{x}{DONE}"), None, "X"),
            (format!("{x}{}", finish_line("stop")), None, "X"),
            (DONE.to_string(), Some("ai_bad_response"), ""),
            (finish_line("stop"), Some("ai_bad_response"), ""),
            (format!("{x}{}", finish_line("outro_motivo")), Some("ai_incomplete"), "X"),
            (x.trim_end().to_string(), Some("ai_incomplete"), "X"),
            (String::new(), Some("ai_bad_response"), ""),
        ];
        for (body, code, text) in cases {
            let out = run_body(body.clone()).await;
            assert_eq!(out.error.map(|e| e.code).as_deref(), code, "{body}");
            assert_eq!(out.text, text, "{body}");
        }
    }

    /// Envia o corpo prometendo mais bytes e fecha a conexão.
    async fn run_dropped(body: String) -> AiOutcome {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            // Lê a requisição inteira (o JSON termina em "]}" ou "}") antes de responder.
            let mut request = Vec::new();
            let mut buf = [0u8; 1024];
            loop {
                let n = socket.read(&mut buf).await.unwrap();
                request.extend_from_slice(&buf[..n]);
                let head_end = request.windows(4).position(|w| w == b"\r\n\r\n");
                if n == 0 || head_end.is_some_and(|i| serde_json::from_slice::<serde_json::Value>(&request[i + 4..]).is_ok()) {
                    break;
                }
            }
            let response = format!("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: 100000\r\n\r\n{body}");
            socket.write_all(response.as_bytes()).await.unwrap();
            socket.shutdown().await.unwrap();
        });
        let http = reqwest::Client::new();
        stream_analysis(&http, &settings(&url, 10), KEY, "sys".into(), "usr".into(), &CancellationToken::new(), |_| {}).await
    }

    #[tokio::test]
    async fn queda_de_rede() {
        let x = sse(&["X"], false);
        let out = run_dropped(format!("{x}{}", finish_line("stop"))).await;
        assert!(out.error.is_none());
        assert_eq!(out.text, "X");

        let out = run_dropped(x).await;
        assert_eq!(out.error.unwrap().code, "ai_network");
        assert_eq!(out.text, "X");
    }

    async fn error_for(status: u16, body: serde_json::Value) -> AppError {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .mount(&server)
            .await;
        run(&server, 10, &CancellationToken::new()).await.0.error.unwrap()
    }

    #[tokio::test]
    async fn recusas_do_provedor() {
        let e = error_for(400, json!({"error": {"code": "unsupported_parameter"}})).await;
        assert_eq!(e.code, "ai_rejected");
        assert_eq!(e.message, "O provedor de IA recusou a requisição (unsupported_parameter). Confira o modelo nas Configurações.");

        let e = error_for(400, json!({"error": {"message": "algo"}})).await;
        assert_eq!(e.message, "O provedor de IA recusou a requisição. Confira o modelo nas Configurações.");

        assert_eq!(error_for(413, json!({})).await.code, "ai_too_large");
        assert_eq!(error_for(400, json!({"error": {"code": "context_length_exceeded"}})).await.code, "ai_too_large");
        assert_eq!(error_for(402, json!({})).await.code, "ai_no_credit");

        let e = error_for(400, json!({"error": {"message": KEY, "code": KEY}})).await;
        assert_eq!(e.code, "ai_rejected");
        assert!(!e.message.contains(KEY));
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
        assert_keys(&body);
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
        assert_eq!(out.error.unwrap().code, "ai_incomplete");
        assert_eq!(out.text, "XY");
    }

    #[tokio::test]
    async fn teste_de_conexao() {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
        assert!(test_connection(&reqwest::Client::new(), &settings(&server.uri(), 10), KEY).await.is_ok());
        let reqs = server.received_requests().await.unwrap();
        assert_keys(&serde_json::from_slice(&reqs[0].body).unwrap());

        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(401)).mount(&server).await;
        let err = test_connection(&reqwest::Client::new(), &settings(&server.uri(), 10), KEY).await.unwrap_err();
        assert_eq!(err.code, "ai_auth");
    }
}
