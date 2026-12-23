//! Tipos compartilhados com a interface (espelho em `src/app/core/models.ts`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetType {
    Acao,
    Fii,
    Etf,
    Bdr,
    Outro,
}

impl AssetType {
    /// Nome como no JSON (`"acao"`, `"fii"`...).
    pub fn as_str(self) -> &'static str {
        match self {
            AssetType::Acao => "acao",
            AssetType::Fii => "fii",
            AssetType::Etf => "etf",
            AssetType::Bdr => "bdr",
            AssetType::Outro => "outro",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetInfo {
    pub ticker: String,
    pub asset_type: AssetType,
    /// Sempre false; mantido para ler e gravar o histórico (design D61).
    pub type_from_user: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Web,
    News,
    Pdf,
}

/// Uma fonte usada na análise.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceDoc {
    /// Número da citação [n]. 0 no cache, preenchido ao montar o Dataset.
    pub id: u32,
    pub kind: SourceKind,
    pub title: String,
    /// web e news: endereço da página. pdf: nome do arquivo, sem a pasta.
    pub url: String,
    /// web e news: host sem "www.". pdf: "PDF anexado".
    pub publisher: String,
    pub published_at: Option<String>,
    pub excerpt: String,
    pub collected_at: DateTime<Utc>,
}

/// Parte da coleta que falhou.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gap {
    pub label: String,
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    Data,
    News,
}

impl SectionKind {
    /// Nome como no JSON (`"data"`, `"news"`).
    pub fn as_str(self) -> &'static str {
        match self {
            SectionKind::Data => "data",
            SectionKind::News => "news",
        }
    }
}

/// Busca na web que uma consulta pode fazer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchKind {
    Data,
    News,
    Question,
}

/// Conteúdo de uma entrada do cache.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionData {
    pub docs: Vec<SourceDoc>,
    pub collected_at: DateTime<Utc>,
}

/// Tudo que foi coletado para uma consulta.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dataset {
    pub asset: AssetInfo,
    pub sources: Vec<SourceDoc>,
    pub gaps: Vec<Gap>,
    pub from_cache: bool,
    pub stale: bool,
    pub oldest_collected_at: DateTime<Utc>,
    pub queried_at: DateTime<Utc>,
    /// `None` em pesquisas gravadas antes da escolha das buscas.
    #[serde(default)]
    pub searches: Option<Vec<SearchKind>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiStatus {
    Ok,
    Partial,
    Failed,
    Cancelled,
    NotConfigured,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResearchResult {
    /// `None` quando a gravação no histórico falhou.
    pub analysis_id: Option<i64>,
    /// `id` da primeira consulta da conversa; `None` quando ela não foi gravada.
    pub conversation_id: Option<i64>,
    pub dataset: Dataset,
    pub question: String,
    pub analysis_text: String,
    pub ai_status: AiStatus,
    pub ai_error: Option<AppError>,
    pub ai_model: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    /// Id da conversa.
    pub id: i64,
    pub ticker: String,
    pub asset_type: AssetType,
    /// Texto da primeira pergunta; os demais campos são da última resposta.
    pub question: String,
    pub ai_status: AiStatus,
    pub created_at: DateTime<Utc>,
    /// Quantidade de perguntas.
    pub turns: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub ai_base_url: String,
    pub ai_model: String,
    pub ai_timeout_secs: u32,
    /// Resultados por busca na web, de 1 a 10.
    pub search_max_results: u32,
}

/// O que a interface recebe. Nunca contém o valor de uma chave.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub settings: Settings,
    pub has_ai_key: bool,
    pub has_search_key: bool,
    pub vault_available: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretKind {
    AiApiKey,
    SearchApiKey,
}

impl SecretKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SecretKind::AiApiKey => "ai_api_key",
            SecretKind::SearchApiKey => "search_api_key",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ResearchEvent {
    Stage { stage: Stage },
    Data { dataset: Dataset },
    Delta { text: String },
    Understood { asset: AssetInfo, searches: Vec<SearchKind> },
    Options { tickers: Vec<String> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Interpreting,
    Cache,
    Collecting,
    ReadingPdfs,
    Analyzing,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evento_de_etapa() {
        let json = serde_json::to_string(&ResearchEvent::Stage { stage: Stage::Collecting }).unwrap();
        assert_eq!(json, r#"{"type":"stage","stage":"collecting"}"#);
    }

    #[test]
    fn source_doc_em_camel_case() {
        let doc = SourceDoc {
            id: 1,
            kind: SourceKind::Web,
            title: "t".into(),
            url: "https://exemplo.com".into(),
            publisher: "exemplo.com".into(),
            published_at: Some("2026-11-01".into()),
            excerpt: "e".into(),
            collected_at: Utc::now(),
        };
        let v = serde_json::to_value(&doc).unwrap();
        assert!(v.get("publishedAt").is_some());
        assert!(v.get("collectedAt").is_some());
        assert_eq!(v["kind"], "web");
    }

    #[test]
    fn etapa_reading_pdfs() {
        assert_eq!(serde_json::to_string(&Stage::ReadingPdfs).unwrap(), r#""reading_pdfs""#);
    }
}
