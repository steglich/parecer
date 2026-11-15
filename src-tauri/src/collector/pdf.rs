//! Leitura dos PDFs anexados pelo usuário. O texto nunca vai para o log.

use std::path::Path;

use chrono::{DateTime, Utc};

use crate::models::{Gap, SourceDoc, SourceKind};

pub const MAX_PDFS: usize = 5;
pub const MAX_PDF_BYTES: u64 = 20 * 1024 * 1024;
pub const PDF_TOTAL_CHARS: usize = 90_000;
pub const MIN_PDF_CHARS: usize = 50;

/// Junta espaços e tabulações, tira espaços do fim das linhas e reduz 3+ quebras a 2.
pub fn clean_text(text: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let mut out = String::with_capacity(line.len());
        let mut in_space = false;
        for c in line.chars() {
            if c == ' ' || c == '\t' || c == '\r' {
                if !in_space {
                    out.push(' ');
                }
                in_space = true;
            } else {
                out.push(c);
                in_space = false;
            }
        }
        lines.push(out.trim_end().to_string());
    }
    let mut joined = lines.join("\n");
    while joined.contains("\n\n\n") {
        joined = joined.replace("\n\n\n", "\n\n");
    }
    joined.trim().to_string()
}

/// Corta por caracteres (nunca por bytes) e marca o corte.
pub fn truncate_chars(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    let mut out: String = text.chars().take(limit).collect();
    out.push_str("\n[texto cortado]");
    out
}

/// Verdadeiro quando há ao menos `MIN_PDF_CHARS` caracteres que não são espaço.
pub fn has_legible_text(text: &str) -> bool {
    text.chars().filter(|c| !c.is_whitespace()).count() >= MIN_PDF_CHARS
}

fn gap(name: &str, reason: String) -> Gap {
    Gap { label: format!("PDF {name}"), reason }
}

async fn read_one(path: &str, name: &str, limit: usize, now: DateTime<Utc>) -> Result<SourceDoc, Gap> {
    if !name.to_lowercase().ends_with(".pdf") {
        return Err(gap(name, format!("O arquivo {name} não é um PDF")));
    }
    let open_err = || gap(name, format!("Não foi possível abrir o PDF {name}"));
    let meta = tokio::fs::metadata(path).await.map_err(|_| open_err())?;
    if meta.len() > MAX_PDF_BYTES {
        return Err(gap(name, format!("O PDF {name} passa do limite de 20 MB")));
    }
    let bytes = tokio::fs::read(path).await.map_err(|_| open_err())?;
    if !bytes.starts_with(b"%PDF") {
        return Err(gap(name, format!("O arquivo {name} não é um PDF")));
    }
    let read_err = || gap(name, format!("Não foi possível ler o PDF {name}"));
    let text = match tokio::task::spawn_blocking(move || pdf_extract::extract_text_from_mem(&bytes)).await {
        Ok(Ok(t)) => t,
        Ok(Err(e)) => {
            log::warn!("falha ao extrair texto de um PDF: {e}");
            return Err(read_err());
        }
        Err(_) => {
            log::warn!("a leitura de um PDF entrou em pânico");
            return Err(read_err());
        }
    };
    let text = clean_text(&text);
    if !has_legible_text(&text) {
        return Err(gap(
            name,
            format!("O PDF {name} não tem texto legível (pode ser um documento digitalizado)"),
        ));
    }
    Ok(SourceDoc {
        id: 0,
        kind: SourceKind::Pdf,
        title: name.to_string(),
        url: name.to_string(),
        publisher: "PDF anexado".into(),
        published_at: None,
        excerpt: truncate_chars(&text, limit),
        collected_at: now,
    })
}

pub async fn read_pdfs(paths: &[String], now: DateTime<Utc>) -> (Vec<SourceDoc>, Vec<Gap>) {
    let mut docs = Vec::new();
    let mut gaps = Vec::new();
    if paths.is_empty() {
        return (docs, gaps);
    }
    let limit = PDF_TOTAL_CHARS / paths.len();
    for path in paths {
        let name = Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        match read_one(path, &name, limit, now).await {
            Ok(d) => docs.push(d),
            Err(g) => gaps.push(g),
        }
    }
    (docs, gaps)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
    }

    #[tokio::test]
    async fn le_exemplo() {
        let (docs, gaps) = read_pdfs(&[fixture("exemplo.pdf")], Utc::now()).await;
        assert!(gaps.is_empty(), "{gaps:?}");
        let d = &docs[0];
        assert_eq!(d.kind, SourceKind::Pdf);
        assert_eq!(d.title, "exemplo.pdf");
        assert_eq!(d.url, "exemplo.pdf");
        assert_eq!(d.publisher, "PDF anexado");
        assert!(d.excerpt.contains("Dividend yield"), "{}", d.excerpt);
    }

    #[tokio::test]
    async fn lacunas() {
        let paths = [fixture("nao_e_pdf.pdf"), "/caminho/que/nao/existe.pdf".to_string(), fixture("x.txt")];
        let (docs, gaps) = read_pdfs(&paths, Utc::now()).await;
        assert!(docs.is_empty());
        assert_eq!(gaps[0].reason, "O arquivo nao_e_pdf.pdf não é um PDF");
        assert_eq!(gaps[0].label, "PDF nao_e_pdf.pdf");
        assert_eq!(gaps[1].reason, "Não foi possível abrir o PDF existe.pdf");
        assert_eq!(gaps[2].reason, "O arquivo x.txt não é um PDF");
    }

    #[tokio::test]
    async fn dois_arquivos_na_ordem() {
        let dir = tempfile::tempdir().unwrap();
        let b = dir.path().join("b.pdf");
        std::fs::copy(fixture("exemplo.pdf"), &b).unwrap();
        let (docs, _) = read_pdfs(&[fixture("exemplo.pdf"), b.to_string_lossy().into()], Utc::now()).await;
        assert_eq!(docs.iter().map(|d| d.title.as_str()).collect::<Vec<_>>(), ["exemplo.pdf", "b.pdf"]);
    }

    #[test]
    fn limpeza() {
        assert_eq!(clean_text("a   b\t\tc  \n\n\n\n d"), "a b c\n\n d");
    }

    #[test]
    fn corte() {
        let t = "é".repeat(100);
        assert_eq!(truncate_chars(&t, 10), format!("{}\n[texto cortado]", "é".repeat(10)));
        assert_eq!(truncate_chars("curto", 10), "curto");
    }

    #[test]
    fn sem_texto_legivel() {
        assert!(!has_legible_text(&clean_text("   \n\n\t \n  ")));
        assert!(has_legible_text(&"x".repeat(50)));
    }
}
