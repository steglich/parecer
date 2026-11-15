//! Normalização do código do ativo e dedução do tipo, sem rede.

use crate::error::AppError;
use crate::models::AssetType;

pub fn invalid_ticker() -> AppError {
    AppError::new(
        "invalid_ticker",
        "Código de ativo inválido. Use o código de negociação, como PETR4, MXRF11, BOVA11 ou AAPL.",
    )
}

pub fn normalize(input: &str) -> Result<String, AppError> {
    let t = input.trim().to_uppercase();
    let len = t.chars().count();
    let first_ok = t.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
    let all_ok = t.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if (1..=12).contains(&len) && first_ok && all_ok {
        Ok(t)
    } else {
        Err(invalid_ticker())
    }
}

/// Dígitos finais quando o código tem o formato da B3: 4 letras seguidas só de dígitos.
fn b3_digits(ticker: &str) -> Option<&str> {
    let b = ticker.as_bytes();
    if b.len() < 5 || !b[..4].iter().all(u8::is_ascii_alphabetic) {
        return None;
    }
    let digits = &ticker[4..];
    digits.bytes().all(|c| c.is_ascii_digit()).then_some(digits)
}

pub fn detect_type(ticker: &str) -> AssetType {
    match b3_digits(ticker) {
        Some("3" | "4" | "5" | "6" | "7" | "8") => AssetType::Acao,
        Some("31" | "32" | "33" | "34" | "35" | "39") => AssetType::Bdr,
        Some(_) => AssetType::Outro,
        None => AssetType::Acao,
    }
}

/// Verdadeiro quando o código tem 4 letras seguidas de 1 ou 2 dígitos.
pub fn is_b3(ticker: &str) -> bool {
    b3_digits(ticker).is_some_and(|d| (1..=2).contains(&d.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza() {
        assert_eq!(normalize(" petr4 ").unwrap(), "PETR4");
        assert_eq!(normalize("aapl").unwrap(), "AAPL");
        assert_eq!(normalize("brk.b").unwrap(), "BRK.B");
        for bad in ["", "PETR 4", "4PETR", "PETR4$", "ABCDEFGHIJKLM"] {
            assert_eq!(normalize(bad).unwrap_err().code, "invalid_ticker", "{bad}");
        }
    }

    #[test]
    fn tipos() {
        assert_eq!(detect_type("PETR4"), AssetType::Acao);
        assert_eq!(detect_type("VALE3"), AssetType::Acao);
        assert_eq!(detect_type("AAPL34"), AssetType::Bdr);
        assert_eq!(detect_type("MXRF11"), AssetType::Outro);
        assert_eq!(detect_type("BOVA11"), AssetType::Outro);
        assert_eq!(detect_type("AAPL"), AssetType::Acao);
        assert_eq!(detect_type("BRK.B"), AssetType::Acao);
    }

    #[test]
    fn b3() {
        assert!(is_b3("PETR4"));
        assert!(is_b3("MXRF11"));
        assert!(!is_b3("AAPL"));
    }
}
