use std::sync::atomic::Ordering;

use tauri::State;

use crate::db::settings_repo;
use crate::error::AppError;
use crate::models::{SecretKind, Settings, SettingsView};
use crate::secrets;
use crate::state::AppState;

/// Valida e normaliza as configurações antes de gravar (design D8).
pub fn validate_settings(mut s: Settings) -> Result<Settings, AppError> {
    s.ai_base_url = s.ai_base_url.trim().trim_end_matches('/').to_string();
    let url_ok = (s.ai_base_url.starts_with("http://") || s.ai_base_url.starts_with("https://"))
        && url::Url::parse(&s.ai_base_url).is_ok();
    if !url_ok {
        return Err(AppError::new(
            "invalid_base_url",
            "A URL base deve começar com http:// ou https://",
        ));
    }
    if !(5..=600).contains(&s.ai_timeout_secs) {
        return Err(AppError::new(
            "invalid_timeout",
            "O tempo limite deve ficar entre 5 e 600 segundos",
        ));
    }
    s.ai_model = s.ai_model.trim().to_string();
    if !(1..=10).contains(&s.search_max_results) {
        return Err(AppError::new(
            "invalid_max_results",
            "A quantidade de resultados deve ficar entre 1 e 10",
        ));
    }
    Ok(s)
}

fn view(state: &AppState) -> Result<SettingsView, AppError> {
    let settings = {
        let conn = state.db.lock().unwrap();
        settings_repo::load(&conn)?
    };
    // A ordem importa: consultar as chaves atualiza `vault_available`, lido logo depois.
    Ok(SettingsView {
        settings,
        has_ai_key: secrets::exists(state, SecretKind::AiApiKey),
        has_search_key: secrets::exists(state, SecretKind::SearchApiKey),
        vault_available: state.vault_available.load(Ordering::SeqCst),
    })
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<SettingsView, AppError> {
    view(&state)
}

#[tauri::command]
pub async fn save_settings(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<SettingsView, AppError> {
    let settings = validate_settings(settings)?;
    {
        let conn = state.db.lock().unwrap();
        settings_repo::save(&conn, &settings)?;
    }
    view(&state)
}

#[tauri::command]
pub async fn set_secret(
    state: State<'_, AppState>,
    kind: SecretKind,
    value: String,
) -> Result<SettingsView, AppError> {
    secrets::set(&state, kind, &value)?;
    view(&state)
}

#[tauri::command]
pub async fn delete_secret(
    state: State<'_, AppState>,
    kind: SecretKind,
) -> Result<SettingsView, AppError> {
    secrets::delete(&state, kind)?;
    view(&state)
}

#[tauri::command]
pub async fn test_ai_connection(state: State<'_, AppState>) -> Result<(), AppError> {
    let settings = {
        let conn = state.db.lock().unwrap();
        settings_repo::load(&conn)?
    };
    let key = secrets::get(&state, SecretKind::AiApiKey);
    let (Some(key), false) = (key, settings.ai_model.is_empty()) else {
        return Err(AppError::new(
            "ai_not_configured",
            "Configure a URL, o modelo e a chave da API de IA nas Configurações para receber a análise.",
        ));
    };
    crate::ai::client::test_connection(&state.http, &settings, &key).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Settings {
        Settings {
            ai_base_url: "https://api.exemplo.com/v1".into(),
            ai_model: " modelo-x ".into(),
            ai_timeout_secs: 60,
            search_max_results: 5,
        }
    }

    fn code(s: Settings) -> String {
        validate_settings(s).unwrap_err().code
    }

    #[test]
    fn cofre_em_falha_sem_chave() {
        let mut state = AppState::for_tests("http://127.0.0.1:9");
        state.vault = Box::new(crate::secrets::MemoryVault::failing());
        let v = view(&state).unwrap();
        assert!(!v.vault_available && !v.has_ai_key && !v.has_search_key);
    }

    #[test]
    fn url_sem_esquema() {
        assert_eq!(code(Settings { ai_base_url: "api.exemplo.com/v1".into(), ..base() }), "invalid_base_url");
    }

    #[test]
    fn url_com_barra_final() {
        let s = validate_settings(Settings { ai_base_url: " https://api.exemplo.com/v1/ ".into(), ..base() }).unwrap();
        assert_eq!(s.ai_base_url, "https://api.exemplo.com/v1");
        assert_eq!(s.ai_model, "modelo-x");
    }

    #[test]
    fn tempo_limite() {
        assert_eq!(code(Settings { ai_timeout_secs: 3, ..base() }), "invalid_timeout");
        assert_eq!(code(Settings { ai_timeout_secs: 900, ..base() }), "invalid_timeout");
        assert!(validate_settings(Settings { ai_timeout_secs: 5, ..base() }).is_ok());
        assert!(validate_settings(Settings { ai_timeout_secs: 600, ..base() }).is_ok());
    }

    #[test]
    fn resultados_por_busca() {
        assert_eq!(code(Settings { search_max_results: 0, ..base() }), "invalid_max_results");
        assert_eq!(code(Settings { search_max_results: 11, ..base() }), "invalid_max_results");
        assert!(validate_settings(Settings { search_max_results: 1, ..base() }).is_ok());
        assert!(validate_settings(Settings { search_max_results: 10, ..base() }).is_ok());
    }
}
