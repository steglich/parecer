//! Limite de uma requisição por segundo por domínio e repetição com espera.

use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;

#[derive(Default)]
pub struct DomainLimiter {
    next_allowed: tokio::sync::Mutex<HashMap<String, Instant>>,
}

impl DomainLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Espera até poder fazer uma requisição a `host` (no mínimo 1 s entre requisições).
    pub async fn wait(&self, host: &str) {
        let start = {
            let mut map = self.next_allowed.lock().await;
            let now = Instant::now();
            let start = map.get(host).map_or(now, |&t| t.max(now));
            map.insert(host.to_string(), start + Duration::from_secs(1));
            start
        };
        tokio::time::sleep_until(start).await;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// Não conseguiu conectar em nenhuma tentativa.
    Network,
    /// Conectou, mas a resposta não chegou no tempo limite.
    Timeout,
    /// 429 ou 5xx em todas as tentativas.
    Unavailable(u16),
}

const MAX_ATTEMPTS: u32 = 4;

fn retry_after(resp: &reqwest::Response) -> Option<Duration> {
    let secs: u64 = resp
        .headers()
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Some(Duration::from_secs(secs.min(30)))
}

/// Envia com até 4 tentativas. Status que não pedem repetição voltam para quem chamou.
pub async fn send_with_retry(
    limiter: &DomainLimiter,
    host: &str,
    build: impl Fn() -> reqwest::RequestBuilder,
) -> Result<reqwest::Response, FetchError> {
    send_with_limit(limiter, host, Duration::from_secs(30), build).await
}

async fn send_with_limit(
    limiter: &DomainLimiter,
    host: &str,
    limit: Duration,
    build: impl Fn() -> reqwest::RequestBuilder,
) -> Result<reqwest::Response, FetchError> {
    let mut last = FetchError::Network;
    for attempt in 1..=MAX_ATTEMPTS {
        limiter.wait(host).await;
        let mut delay = Duration::from_secs(1 << (attempt - 1));
        match build().timeout(limit).send().await {
            Ok(resp) => {
                let status = resp.status();
                if status.as_u16() == 429 || status.is_server_error() {
                    log::warn!("busca respondeu {} (tentativa {attempt})", status.as_u16());
                    last = FetchError::Unavailable(status.as_u16());
                    if let Some(d) = retry_after(&resp) {
                        delay = d;
                    }
                } else {
                    return Ok(resp);
                }
            }
            Err(e) => {
                last = if e.is_timeout() && !e.is_connect() { FetchError::Timeout } else { FetchError::Network };
                log::warn!("falha de rede na busca (tentativa {attempt}): {}", e.without_url());
            }
        }
        if attempt < MAX_ATTEMPTS {
            tokio::time::sleep(delay).await;
        }
    }
    Err(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test(start_paused = true)]
    async fn mesmo_host_espera_um_segundo() {
        let l = DomainLimiter::new();
        let t0 = Instant::now();
        l.wait("a.com").await;
        l.wait("a.com").await;
        assert!(t0.elapsed() >= Duration::from_secs(1));
    }

    #[tokio::test(start_paused = true)]
    async fn hosts_diferentes_nao_esperam() {
        let l = DomainLimiter::new();
        let t0 = Instant::now();
        l.wait("a.com").await;
        l.wait("b.com").await;
        assert!(t0.elapsed() < Duration::from_millis(1));
    }

    // Os testes de HTTP usam tempo real: com o relógio pausado, o tokio avança o tempo
    // enquanto espera a rede do servidor falso e dispara o limite de 30 s.
    async fn send(server: &MockServer) -> Result<reqwest::Response, FetchError> {
        let http = reqwest::Client::new();
        let url = format!("{}/search", server.uri());
        send_with_retry(&DomainLimiter::new(), "teste", || http.post(&url)).await
    }

    #[tokio::test]
    async fn repete_503_e_depois_200() {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(503)).up_to_n_times(1).mount(&server).await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
        assert_eq!(send(&server).await.unwrap().status(), 200);
        assert_eq!(server.received_requests().await.unwrap().len(), 2);
    }

    #[tokio::test]
    async fn quatro_503() {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(503)).mount(&server).await;
        assert_eq!(send(&server).await.unwrap_err(), FetchError::Unavailable(503));
        assert_eq!(server.received_requests().await.unwrap().len(), 4);
    }

    #[tokio::test]
    async fn sem_repeticao_para_4xx() {
        for status in [400, 401, 432, 433] {
            let server = MockServer::start().await;
            Mock::given(method("POST")).respond_with(ResponseTemplate::new(status)).mount(&server).await;
            assert_eq!(send(&server).await.unwrap().status(), status);
            assert_eq!(server.received_requests().await.unwrap().len(), 1, "status {status}");
        }
    }

    #[tokio::test]
    async fn respeita_retry_after() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "2"))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
        let t0 = Instant::now();
        assert_eq!(send(&server).await.unwrap().status(), 200);
        assert!(t0.elapsed() >= Duration::from_secs(2));
    }

    #[tokio::test]
    async fn conexao_aceita_sem_resposta() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            let mut open = Vec::new();
            loop {
                open.push(listener.accept().await.unwrap());
            }
        });
        let http = reqwest::Client::new();
        let r = send_with_limit(&DomainLimiter::new(), "teste", Duration::from_millis(200), || http.post(&url)).await;
        assert_eq!(r.unwrap_err(), FetchError::Timeout);
    }

    #[tokio::test]
    async fn sem_conexao() {
        let http = reqwest::Client::new();
        let r = send_with_retry(&DomainLimiter::new(), "teste", || http.post("http://127.0.0.1:1")).await;
        assert_eq!(r.unwrap_err(), FetchError::Network);
    }
}
