use tauri::State;
use tauri::ipc::Channel;
use tokio_util::sync::CancellationToken;

use crate::error::AppError;
use crate::models::{AssetType, ResearchEvent, ResearchResult};
use crate::research::{self, ResearchInput};
use crate::state::AppState;

/// Mantém o token da consulta ativa em `state.current` e o remove ao sair, com sucesso ou erro.
pub struct CurrentGuard<'a> {
    state: &'a AppState,
}

impl Drop for CurrentGuard<'_> {
    fn drop(&mut self) {
        *self.state.current.lock().unwrap() = None;
    }
}

/// Uma consulta por vez: a segunda chamada devolve `busy`.
pub fn begin(state: &AppState) -> Result<(CurrentGuard<'_>, CancellationToken), AppError> {
    let mut current = state.current.lock().unwrap();
    if current.is_some() {
        return Err(AppError::new("busy", "Já existe uma pesquisa em andamento."));
    }
    let token = CancellationToken::new();
    *current = Some(token.clone());
    Ok((CurrentGuard { state }, token))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn research_asset(
    state: State<'_, AppState>,
    ticker: String,
    asset_type: Option<AssetType>,
    question: String,
    pdf_paths: Vec<String>,
    force_refresh: bool,
    on_event: Channel<ResearchEvent>,
) -> Result<ResearchResult, AppError> {
    let (_guard, token) = begin(&state)?;
    let input = ResearchInput { ticker, asset_type, question, pdf_paths, force_refresh };
    research::run(&state, input, |e| {
        let _ = on_event.send(e);
    }, token)
    .await
}

#[tauri::command]
pub async fn cancel_research(state: State<'_, AppState>) -> Result<(), AppError> {
    if let Some(token) = state.current.lock().unwrap().as_ref() {
        token.cancel();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uma_consulta_por_vez() {
        let st = AppState::for_tests("http://127.0.0.1:1");
        let first = begin(&st).unwrap();
        assert_eq!(begin(&st).err().unwrap().code, "busy");
        drop(first);
        assert!(st.current.lock().unwrap().is_none());
        assert!(begin(&st).is_ok());
    }

    #[test]
    fn cancelar_sem_consulta() {
        let st = AppState::for_tests("http://127.0.0.1:1");
        if let Some(t) = st.current.lock().unwrap().as_ref() {
            t.cancel();
        }
        let (_g, token) = begin(&st).unwrap();
        st.current.lock().unwrap().as_ref().unwrap().cancel();
        assert!(token.is_cancelled());
    }
}
