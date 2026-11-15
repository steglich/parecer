use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::collector::http::DomainLimiter;

/// Estado global do app, registrado com `app.manage`.
pub struct AppState {
    pub db: Mutex<rusqlite::Connection>,
    pub http: reqwest::Client,
    /// Usado só quando o cofre do sistema falha.
    pub session_secrets: Mutex<HashMap<String, String>>,
    pub vault_available: AtomicBool,
    pub limiter: DomainLimiter,
    /// Token da consulta em andamento.
    pub current: Mutex<Option<CancellationToken>>,
    /// "https://api.tavily.com" (os testes trocam).
    pub search_base_url: String,
}

impl AppState {
    pub fn new(db: rusqlite::Connection, search_base_url: impl Into<String>) -> Self {
        Self {
            db: Mutex::new(db),
            http: build_http(),
            session_secrets: Mutex::new(HashMap::new()),
            vault_available: AtomicBool::new(true),
            limiter: DomainLimiter::new(),
            current: Mutex::new(None),
            search_base_url: search_base_url.into(),
        }
    }

    #[cfg(test)]
    pub fn for_tests(search_base_url: &str) -> Self {
        Self::new(crate::db::test_conn(), search_base_url)
    }
}

fn build_http() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(format!("Parecer/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .build()
        .expect("falha ao criar o cliente HTTP")
}
