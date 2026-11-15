pub mod ai;
pub mod collector;
pub mod commands;
pub mod db;
pub mod error;
pub mod models;
pub mod research;
pub mod secrets;
pub mod state;

use tauri::Manager;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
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
            std::fs::create_dir_all(&dir)?;
            let conn = db::open(&dir.join("parecer.db"))?;
            app.manage(AppState::new(conn, "https://api.tavily.com"));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::ping,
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
