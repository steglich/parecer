pub mod ai;
pub mod collector;
pub mod commands;
pub mod db;
pub mod error;
pub mod interpret;
pub mod models;
pub mod research;
pub mod secrets;
pub mod state;

use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

use tauri::Manager;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};

use error::AppError;
use state::AppState;

/// Instante em que `run()` começou, para medir a abertura.
pub static STARTED_AT: OnceLock<Instant> = OnceLock::new();

/// Cria a pasta de dados e abre o banco. Não apaga nem recria um arquivo existente.
fn open_data(dir: &Path) -> Result<rusqlite::Connection, AppError> {
    std::fs::create_dir_all(dir).map_err(|e| {
        log::error!("não foi possível criar a pasta de dados: {e}");
        AppError::new("db_error", "Erro ao acessar os dados locais.")
    })?;
    db::open(&dir.join("parecer.db"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    STARTED_AT.get_or_init(Instant::now);
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            match open_data(&dir) {
                Ok(conn) => {
                    app.manage(AppState::new(conn, "https://api.tavily.com"));
                }
                // Sem `AppState`, a janela fica escondida até o usuário fechar a mensagem (design D37).
                Err(e) => {
                    log::error!("não foi possível abrir os dados locais ({})", e.code);
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.hide();
                    }
                    let handle = app.handle().clone();
                    app.dialog()
                        .message(format!(
                            "Não foi possível abrir os dados do Parecer em {}. Verifique o espaço em disco e as permissões da pasta.",
                            dir.display()
                        ))
                        .kind(MessageDialogKind::Error)
                        .title("Parecer")
                        .show(move |_| handle.exit(1));
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::ping,
            commands::system::app_ready,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::set_secret,
            commands::settings::delete_secret,
            commands::settings::test_ai_connection,
            commands::research::research_asset,
            commands::research::cancel_research,
            commands::history::list_history,
            commands::history::get_history_item,
            commands::history::clear_local_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banco_invalido_nao_e_alterado() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("parecer.db");
        let garbage = b"isto nao e um banco sqlite\n".repeat(200);
        std::fs::write(&file, &garbage).unwrap();
        assert!(open_data(dir.path()).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), garbage);
    }
}
