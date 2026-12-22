//! Chaves no cofre do sistema operacional, com reserva em memória quando o cofre falha.
//! Nenhuma função daqui registra o valor de uma chave em log.

use std::fmt;
use std::sync::atomic::Ordering;

use crate::error::AppError;
use crate::models::SecretKind;
use crate::state::AppState;

const SERVICE: &str = "br.com.parecer.app";

fn vault_error() -> AppError {
    AppError::new("vault_error", "Não foi possível acessar o cofre do sistema.")
}

/// Texto do erro do cofre, só para o log.
#[derive(Debug)]
pub struct VaultError(String);

impl fmt::Display for VaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

pub trait Vault: Send + Sync {
    fn get(&self, kind: SecretKind) -> Result<Option<String>, VaultError>;
    fn set(&self, kind: SecretKind, value: &str) -> Result<(), VaultError>;
    /// Apagar uma chave que não existe é `Ok`.
    fn delete(&self, kind: SecretKind) -> Result<(), VaultError>;
}

pub struct SystemVault;

impl SystemVault {
    fn entry(kind: SecretKind) -> Result<keyring::Entry, VaultError> {
        keyring::Entry::new(SERVICE, kind.as_str()).map_err(Self::error)
    }

    fn error(e: keyring::Error) -> VaultError {
        VaultError(e.to_string())
    }
}

impl Vault for SystemVault {
    fn get(&self, kind: SecretKind) -> Result<Option<String>, VaultError> {
        match Self::entry(kind)?.get_password() {
            Ok(v) => Ok(Some(v)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Self::error(e)),
        }
    }

    fn set(&self, kind: SecretKind, value: &str) -> Result<(), VaultError> {
        Self::entry(kind)?.set_password(value).map_err(Self::error)
    }

    fn delete(&self, kind: SecretKind) -> Result<(), VaultError> {
        match Self::entry(kind)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Self::error(e)),
        }
    }
}

/// Cofre em memória dos testes; com `fail`, todas as operações falham.
#[cfg(test)]
#[derive(Default)]
pub struct MemoryVault {
    values: std::sync::Mutex<std::collections::HashMap<&'static str, String>>,
    fail: bool,
}

#[cfg(test)]
impl MemoryVault {
    pub fn failing() -> Self {
        Self { fail: true, ..Default::default() }
    }

    fn values(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, std::collections::HashMap<&'static str, String>>, VaultError>
    {
        if self.fail {
            return Err(VaultError("falha simulada".into()));
        }
        Ok(self.values.lock().unwrap())
    }
}

#[cfg(test)]
impl Vault for MemoryVault {
    fn get(&self, kind: SecretKind) -> Result<Option<String>, VaultError> {
        Ok(self.values()?.get(kind.as_str()).cloned())
    }

    fn set(&self, kind: SecretKind, value: &str) -> Result<(), VaultError> {
        self.values()?.insert(kind.as_str(), value.to_string());
        Ok(())
    }

    fn delete(&self, kind: SecretKind) -> Result<(), VaultError> {
        self.values()?.remove(kind.as_str());
        Ok(())
    }
}

fn session_get(state: &AppState, kind: SecretKind) -> Option<String> {
    state.session_secrets.lock().unwrap().get(kind.as_str()).cloned()
}

pub fn get(state: &AppState, kind: SecretKind) -> Option<String> {
    let read = state.vault.get(kind);
    state.vault_available.store(read.is_ok(), Ordering::SeqCst);
    match read {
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
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::new("empty_secret", "Digite a chave antes de gravar."));
    }
    let written = state.vault.set(kind, value);
    state.vault_available.store(written.is_ok(), Ordering::SeqCst);
    match written {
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
            Ok(false)
        }
    }
}

pub fn delete(state: &AppState, kind: SecretKind) -> Result<(), AppError> {
    let in_memory = state.session_secrets.lock().unwrap().remove(kind.as_str()).is_some();
    match state.vault.delete(kind) {
        Ok(()) => Ok(()),
        Err(e) => {
            log::warn!("cofre indisponível ao apagar {}: {e}", kind.as_str());
            // Sem chave na memória, ela pode ter ficado no cofre: não dá para dizer que foi removida.
            if in_memory { Ok(()) } else { Err(vault_error()) }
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
    fn cofre_funcionando() {
        let state = AppState::for_tests("http://127.0.0.1:9");
        let kind = SecretKind::SearchApiKey;
        assert!(set(&state, kind, "valor-de-teste").unwrap());
        assert_eq!(state.vault.get(kind).unwrap().as_deref(), Some("valor-de-teste"));
        assert!(state.session_secrets.lock().unwrap().is_empty());
        assert!(state.vault_available.load(Ordering::SeqCst));
        assert!(exists(&state, kind));
        assert_eq!(get(&state, kind).as_deref(), Some("valor-de-teste"));
        delete(&state, kind).unwrap();
        assert!(!exists(&state, kind));
        assert_eq!(get(&state, kind), None);
    }

    #[test]
    fn cofre_com_falha() {
        let mut state = AppState::for_tests("http://127.0.0.1:9");
        state.vault = Box::new(MemoryVault::failing());
        let kind = SecretKind::SearchApiKey;
        assert!(!set(&state, kind, "valor-de-teste").unwrap());
        assert_eq!(
            state.session_secrets.lock().unwrap().get(kind.as_str()).map(String::as_str),
            Some("valor-de-teste")
        );
        assert!(!state.vault_available.load(Ordering::SeqCst));
        assert_eq!(get(&state, kind).as_deref(), Some("valor-de-teste"));
        delete(&state, kind).unwrap();
        assert!(state.session_secrets.lock().unwrap().is_empty());
        assert!(!exists(&state, kind));
    }

    #[test]
    fn leitura_detecta_cofre_indisponivel_e_de_volta() {
        let mut state = AppState::for_tests("http://127.0.0.1:9");
        state.vault = Box::new(MemoryVault::failing());
        assert_eq!(get(&state, SecretKind::AiApiKey), None);
        assert!(!state.vault_available.load(Ordering::SeqCst));
        state.vault = Box::new(MemoryVault::default());
        assert_eq!(get(&state, SecretKind::AiApiKey), None);
        assert!(state.vault_available.load(Ordering::SeqCst));
    }

    #[test]
    fn remover_sem_cofre_e_sem_chave_na_memoria() {
        let mut state = AppState::for_tests("http://127.0.0.1:9");
        state.vault = Box::new(MemoryVault::failing());
        assert_eq!(delete(&state, SecretKind::AiApiKey).unwrap_err().code, "vault_error");
    }

    #[test]
    fn espacos_nas_pontas_e_valor_vazio() {
        let state = AppState::for_tests("http://127.0.0.1:9");
        let kind = SecretKind::AiApiKey;
        set(&state, kind, " valor-de-teste\n").unwrap();
        assert_eq!(get(&state, kind).as_deref(), Some("valor-de-teste"));
        assert_eq!(set(&state, kind, "  ").unwrap_err().code, "empty_secret");
        assert_eq!(get(&state, kind).as_deref(), Some("valor-de-teste"));
    }
}
