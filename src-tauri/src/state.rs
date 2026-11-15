use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Estado global do app, registrado com `app.manage`.
pub struct AppState {
    pub db: Mutex<rusqlite::Connection>,
    pub http: reqwest::Client,
    /// Usado só quando o cofre do sistema falha.
    pub session_secrets: Mutex<HashMap<String, String>>,
    pub vault_available: AtomicBool,
}

impl AppState {
    pub fn new(db: rusqlite::Connection) -> Self {
        Self {
            db: Mutex::new(db),
            http: build_http(),
            session_secrets: Mutex::new(HashMap::new()),
            vault_available: AtomicBool::new(true),
        }
    }

    #[cfg(test)]
    pub fn for_tests() -> Self {
        Self::new(crate::db::test_conn())
    }
}

fn build_http() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(format!("Parecer/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .build()
        .expect("falha ao criar o cliente HTTP")
}
