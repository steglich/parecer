use serde::{Deserialize, Serialize};

/// Erro devolvido por todo comando Tauri. Na interface chega como `{ code, message }`.
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
#[error("{message}")]
pub struct AppError {
    pub code: String,
    pub message: String,
}

impl AppError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializa_como_code_e_message() {
        let json = serde_json::to_string(&AppError::new("x", "y")).unwrap();
        assert_eq!(json, r#"{"code":"x","message":"y"}"#);
    }
}
