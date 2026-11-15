//! Chaves no cofre do sistema operacional, com reserva em memória quando o cofre falha.
//! Nenhuma função daqui registra o valor de uma chave em log.

use std::sync::atomic::Ordering;

use crate::error::AppError;
use crate::models::SecretKind;
use crate::state::AppState;

const SERVICE: &str = "br.com.parecer.app";

fn vault_error() -> AppError {
    AppError::new("vault_error", "Não foi possível acessar o cofre do sistema.")
}

fn entry(kind: SecretKind) -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(SERVICE, kind.as_str())
}

fn vault_get(kind: SecretKind) -> keyring::Result<Option<String>> {
    match entry(kind)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e),
    }
}

fn session_get(state: &AppState, kind: SecretKind) -> Option<String> {
    state.session_secrets.lock().unwrap().get(kind.as_str()).cloned()
}

pub fn get(state: &AppState, kind: SecretKind) -> Option<String> {
    match vault_get(kind) {
        Ok(Some(v)) => Some(v),
        Ok(None) => session_get(state, kind),
        Err(e) => {
            log::warn!("cofre indisponível ao ler {}: {e}", kind.as_str());
            session_get(state, kind)
        }
    }
}

/// Grava a chave. `Ok(true)` se foi para o cofre, `Ok(false)` se ficou só na memória da sessão.
pub fn set(state: &AppState, kind: SecretKind, value: &str) -> Result<bool, AppError> {
    if value.trim().is_empty() {
        return Err(vault_error());
    }
    match entry(kind).and_then(|e| e.set_password(value)) {
        Ok(()) => {
            state.session_secrets.lock().unwrap().remove(kind.as_str());
            Ok(true)
        }
        Err(e) => {
            log::warn!("cofre indisponível ao gravar {}: {e}", kind.as_str());
            state
                .session_secrets
                .lock()
                .unwrap()
                .insert(kind.as_str().to_string(), value.to_string());
            state.vault_available.store(false, Ordering::SeqCst);
            Ok(false)
        }
    }
}

pub fn delete(state: &AppState, kind: SecretKind) -> Result<(), AppError> {
    state.session_secrets.lock().unwrap().remove(kind.as_str());
    match entry(kind).and_then(|e| e.delete_credential()) {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => {
            log::warn!("cofre indisponível ao apagar {}: {e}", kind.as_str());
            if state.vault_available.load(Ordering::SeqCst) {
                Err(vault_error())
            } else {
                // Sem cofre a chave só existia na memória, que já foi limpa.
                Ok(())
            }
        }
    }
}

pub fn exists(state: &AppState, kind: SecretKind) -> bool {
    get(state, kind).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_exists_get_delete() {
        // Funciona com ou sem cofre: sem cofre, o valor fica em session_secrets.
        let state = AppState::for_tests("http://127.0.0.1:9");
        let kind = SecretKind::SearchApiKey;
        let _ = delete(&state, kind);
        let no_vault = !set(&state, kind, "valor-de-teste").unwrap();
        assert_eq!(no_vault, !state.vault_available.load(Ordering::SeqCst));
        assert!(exists(&state, kind));
        assert_eq!(get(&state, kind).as_deref(), Some("valor-de-teste"));
        delete(&state, kind).unwrap();
        assert!(!exists(&state, kind));
        assert_eq!(get(&state, kind), None);
    }

    #[test]
    fn valor_vazio_recusado() {
        let state = AppState::for_tests("http://127.0.0.1:9");
        assert_eq!(set(&state, SecretKind::AiApiKey, "  ").unwrap_err().code, "vault_error");
    }
}
