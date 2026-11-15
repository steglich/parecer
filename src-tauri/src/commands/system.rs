use crate::error::AppError;

/// Comando de teste da ponte IPC.
#[tauri::command]
pub async fn ping(message: String) -> Result<String, AppError> {
    Ok(format!("pong: {message}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn responde_pong() {
        assert_eq!(ping("olá".into()).await.unwrap(), "pong: olá");
    }
}
