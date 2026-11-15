use crate::error::AppError;

/// Comando de teste da ponte IPC.
#[tauri::command]
pub async fn ping(message: String) -> Result<String, AppError> {
    Ok(format!("pong: {message}"))
}

/// Chamado uma vez pela interface ao abrir: registra o tempo de abertura.
#[tauri::command]
pub async fn app_ready() -> Result<(), AppError> {
    if let Some(start) = crate::STARTED_AT.get() {
        log::info!("abertura: {} ms", start.elapsed().as_millis());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn responde_pong() {
        assert_eq!(ping("olá".into()).await.unwrap(), "pong: olá");
    }
}
