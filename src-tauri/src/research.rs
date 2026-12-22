//! Orquestra uma consulta: cache, busca, PDFs, IA e histórico (design D11).

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, Utc};
use tokio_util::sync::CancellationToken;

use crate::ai;
use crate::collector::{self, market_hours, pdf, ticker};
use crate::db::{cache_repo, history_repo, settings_repo};
use crate::error::AppError;
use crate::models::{
    AiStatus, AssetInfo, AssetType, Dataset, Gap, ResearchEvent, ResearchResult, SecretKind, SectionData,
    SectionKind, Settings, SourceDoc, Stage,
};
use crate::secrets;
use crate::state::AppState;

pub const DEFAULT_QUESTION: &str = "Faça uma análise geral deste ativo com base nas fontes fornecidas.";
pub const MAX_QUESTION_CHARS: usize = 500;
const NO_SEARCH_KEY: &str = "Chave da Tavily não gravada";

pub struct ResearchInput {
    pub ticker: String,
    pub asset_type: Option<AssetType>,
    pub question: String,
    pub pdf_paths: Vec<String>,
    pub force_refresh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Fresh,
    Cached,
    Stale,
    Failed,
}

#[derive(Debug, Clone)]
pub struct SectionOutcome {
    pub docs: Vec<SourceDoc>,
    pub origin: Origin,
    pub gap: Option<Gap>,
    pub error_code: Option<String>,
}

fn section_label(section: SectionKind) -> &'static str {
    match section {
        SectionKind::Data => "Dados do ativo",
        SectionKind::News => "Notícias",
    }
}

pub fn cancelled() -> AppError {
    AppError::new("cancelled", "Pesquisa cancelada.")
}

/// Lacuna de uma parte que usou o cache vencido (design D34).
fn stale_gap(label: &str, reason: &str) -> Gap {
    let reason = reason.trim_end_matches('.');
    Gap { label: label.into(), reason: format!("{reason}. Foram usados dados guardados.") }
}

/// Lê uma seção do cache ou da busca. `before_fetch` é chamado logo antes de uma requisição de rede.
pub async fn load_section(
    state: &AppState,
    asset: &AssetInfo,
    section: SectionKind,
    settings: &Settings,
    search_key: Option<&str>,
    force_refresh: bool,
    before_fetch: impl FnOnce(),
) -> SectionOutcome {
    let key = market_hours::cache_key(section, &asset.ticker, asset.asset_type);
    let cached: Option<SectionData> = {
        let conn = state.db.lock().unwrap();
        match cache_repo::get(&conn, &key) {
            Ok(Some((json, _))) => serde_json::from_str(&json)
                .map_err(|e| log::warn!("entrada de cache ilegível ({key}): {e}"))
                .ok()
                // Entrada sem resultados vale como ausente (design D35).
                .filter(|c: &SectionData| !c.docs.is_empty()),
            Ok(None) => None,
            Err(_) => None,
        }
    };
    let label = section_label(section);
    let now = Utc::now();

    if let Some(c) = &cached {
        if !force_refresh && market_hours::is_fresh(c.collected_at, section, asset.asset_type, now) {
            return SectionOutcome { docs: c.docs.clone(), origin: Origin::Cached, gap: None, error_code: None };
        }
    }
    let Some(api_key) = search_key else {
        return match cached {
            Some(c) => SectionOutcome {
                docs: c.docs,
                origin: Origin::Stale,
                gap: Some(stale_gap(label, NO_SEARCH_KEY)),
                error_code: None,
            },
            None => SectionOutcome {
                docs: vec![],
                origin: Origin::Failed,
                gap: Some(Gap { label: label.into(), reason: NO_SEARCH_KEY.into() }),
                error_code: None,
            },
        };
    };

    before_fetch();
    match collector::collect_section(state, asset, section, settings, api_key).await {
        Ok(data) => {
            if !data.docs.is_empty() {
                match serde_json::to_string(&data) {
                    Ok(json) => {
                        let conn = state.db.lock().unwrap();
                        let _ = cache_repo::put(&conn, &key, &asset.ticker, section.as_str(), &json, data.collected_at);
                    }
                    Err(e) => log::warn!("não foi possível gravar o cache ({key}): {e}"),
                }
            }
            let gap = data
                .docs
                .is_empty()
                .then(|| Gap { label: label.into(), reason: "A busca não encontrou resultados".into() });
            SectionOutcome { docs: data.docs, origin: Origin::Fresh, gap, error_code: None }
        }
        Err(e) => match cached {
            Some(c) => {
                log::warn!("busca falhou ({key}), usando cache vencido: {}", e.code);
                let gap = Some(stale_gap(label, &e.message));
                SectionOutcome { docs: c.docs, origin: Origin::Stale, gap, error_code: Some(e.code) }
            }
            None => SectionOutcome {
                docs: vec![],
                origin: Origin::Failed,
                gap: Some(Gap { label: label.into(), reason: e.message }),
                error_code: Some(e.code),
            },
        },
    }
}

/// Monta o `Dataset` (design D11, passo 6).
pub fn build_dataset(
    asset: AssetInfo,
    data: &SectionOutcome,
    news: &SectionOutcome,
    question_docs: Vec<SourceDoc>,
    pdf_docs: Vec<SourceDoc>,
    gaps: Vec<Gap>,
    fetched: bool,
    queried_at: DateTime<Utc>,
) -> Dataset {
    let mut seen = HashSet::new();
    let mut sources = Vec::new();
    let all = data.docs.iter().cloned().chain(question_docs).chain(news.docs.iter().cloned()).chain(pdf_docs);
    for mut doc in all {
        if !seen.insert(doc.url.clone()) {
            continue;
        }
        doc.id = sources.len() as u32 + 1;
        sources.push(doc);
    }
    let origins = [data.origin, news.origin];
    let any_cache = origins.iter().any(|o| matches!(o, Origin::Cached | Origin::Stale));
    let oldest_collected_at = sources.iter().map(|s| s.collected_at).min().unwrap_or(queried_at);
    Dataset {
        asset,
        sources,
        gaps,
        from_cache: any_cache && !fetched,
        stale: origins.contains(&Origin::Stale),
        oldest_collected_at,
        queried_at,
    }
}

/// Escolhe o erro de uma consulta sem nenhuma fonte (design D33).
/// `failures` traz o código e a mensagem de cada busca que falhou.
fn no_sources_error(ticker: &str, gaps: &[Gap], pdf_failed: bool, has_key: bool, failures: &[AppError]) -> AppError {
    let failure = |code: &str| failures.iter().find(|f| f.code == code);
    if pdf_failed {
        let parts: String = gaps.iter().map(|g| format!(" {}: {}.", g.label, g.reason.trim_end_matches('.'))).collect();
        AppError::new("no_sources", format!("Nenhuma fonte disponível para {ticker}.{parts}"))
    } else if !has_key {
        AppError::new("search_key_required", "Grave a chave da Tavily nas Configurações para pesquisar na web, ou anexe um PDF.")
    } else if failure("network").is_some() {
        AppError::new("offline_no_cache", format!("Sem conexão com a internet e sem dados guardados para {ticker}."))
    } else if let Some(f) = ["search_key_invalid", "search_quota", "source_unavailable"].into_iter().find_map(failure) {
        f.clone()
    } else {
        AppError::new("no_sources", format!("Nenhuma fonte foi encontrada para {ticker}. Confira o código do ativo."))
    }
}

pub async fn run(
    state: &AppState,
    input: ResearchInput,
    emit: impl Fn(ResearchEvent) + Send + Sync,
    cancel: CancellationToken,
) -> Result<ResearchResult, AppError> {
    // 1. Validações, sem rede.
    let ticker = ticker::normalize(&input.ticker)?;
    if input.pdf_paths.len() > pdf::MAX_PDFS {
        return Err(AppError::new("too_many_pdfs", "Anexe no máximo 5 PDFs."));
    }
    let asset = AssetInfo {
        asset_type: input.asset_type.unwrap_or_else(|| ticker::detect_type(&ticker)),
        type_from_user: input.asset_type.is_some(),
        ticker,
    };
    let user_question: String = input.question.trim().chars().take(MAX_QUESTION_CHARS).collect();
    let question = if user_question.is_empty() { DEFAULT_QUESTION.to_string() } else { user_question.clone() };

    // 2. Configurações e chave de busca.
    let settings = {
        let conn = state.db.lock().unwrap();
        settings_repo::load(&conn)?
    };
    let search_key = secrets::get(state, SecretKind::SearchApiKey);

    // 3. Seções do cache ou da busca.
    emit(ResearchEvent::Stage { stage: Stage::Cache });
    let collecting = AtomicBool::new(false);
    let mark_collecting = || {
        if !collecting.swap(true, Ordering::SeqCst) {
            emit(ResearchEvent::Stage { stage: Stage::Collecting });
        }
    };
    // Passos 3 a 5 em um só bloco: cancelar descarta a requisição ou a leitura em andamento (design D31).
    let collect = async {
        let mut gaps = Vec::new();
        let mut failures = Vec::new();
        let mut outcomes = Vec::new();
        for section in [SectionKind::Data, SectionKind::News] {
            let out = load_section(state, &asset, section, &settings, search_key.as_deref(), input.force_refresh, mark_collecting).await;
            if let Some(g) = &out.gap {
                gaps.push(g.clone());
            }
            if let Some(code) = &out.error_code {
                let reason = out.gap.as_ref().map(|g| g.reason.clone()).unwrap_or_default();
                failures.push(AppError::new(code, reason));
            }
            outcomes.push(out);
        }
        let news = outcomes.pop().unwrap();
        let data = outcomes.pop().unwrap();

        // 4. Busca dirigida pela pergunta.
        let mut question_docs = Vec::new();
        if !user_question.is_empty() {
            match &search_key {
                Some(key) => {
                    mark_collecting();
                    match collector::collect_question(state, &asset, &user_question, &settings, key).await {
                        Ok(docs) => question_docs = docs,
                        Err(e) => {
                            gaps.push(Gap { label: "Busca da pergunta".into(), reason: e.message.clone() });
                            failures.push(e);
                        }
                    }
                }
                None => gaps.push(Gap { label: "Busca da pergunta".into(), reason: NO_SEARCH_KEY.into() }),
            }
        }

        // 5. PDFs.
        let mut pdf_docs = Vec::new();
        let mut pdf_failed = false;
        if !input.pdf_paths.is_empty() {
            emit(ResearchEvent::Stage { stage: Stage::ReadingPdfs });
            let (docs, pdf_gaps) = pdf::read_pdfs(&input.pdf_paths, Utc::now()).await;
            pdf_docs = docs;
            pdf_failed = !pdf_gaps.is_empty();
            gaps.extend(pdf_gaps);
        }
        (data, news, question_docs, pdf_docs, gaps, pdf_failed, failures)
    };
    let (data, news, question_docs, pdf_docs, gaps, pdf_failed, failures) = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Err(cancelled()),
        collected = collect => collected,
    };

    // 6. Dataset.
    let fetched = collecting.load(Ordering::SeqCst);
    let dataset = build_dataset(asset, &data, &news, question_docs, pdf_docs, gaps, fetched, Utc::now());

    // 7. Sem fontes, a consulta falha.
    if dataset.sources.is_empty() {
        let has_key = search_key.is_some();
        return Err(no_sources_error(&dataset.asset.ticker, &dataset.gaps, pdf_failed, has_key, &failures));
    }

    // 8. Dados para a interface.
    emit(ResearchEvent::Data { dataset: dataset.clone() });

    // 9 e 10. IA.
    let ai_key = secrets::get(state, SecretKind::AiApiKey);
    let (analysis_text, ai_status, ai_error) = match ai_key {
        Some(key) if !settings.ai_model.is_empty() => {
            if cancel.is_cancelled() {
                (String::new(), AiStatus::Cancelled, None)
            } else {
                emit(ResearchEvent::Stage { stage: Stage::Analyzing });
                let (system, user) = ai::prompt::build_messages(&dataset, &question);
                let out = ai::client::stream_analysis(&state.http, &settings, &key, system, user, &cancel, |d| {
                    emit(ResearchEvent::Delta { text: d.to_string() })
                })
                .await;
                let status = if out.cancelled {
                    AiStatus::Cancelled
                } else if out.error.is_none() {
                    AiStatus::Ok
                } else if out.text.is_empty() {
                    AiStatus::Failed
                } else {
                    AiStatus::Partial
                };
                (out.text, status, out.error)
            }
        }
        _ => (
            String::new(),
            AiStatus::NotConfigured,
            Some(AppError::new(
                "ai_not_configured",
                "Configure a URL, o modelo e a chave da API de IA nas Configurações para receber a análise.",
            )),
        ),
    };

    // 11. Histórico.
    let mut result = ResearchResult {
        analysis_id: None,
        dataset,
        question,
        analysis_text,
        ai_status,
        ai_error,
        ai_model: settings.ai_model.clone(),
        created_at: Utc::now(),
    };
    // Sem histórico o resultado ainda vale: a interface avisa que não foi gravado.
    let saved = history_repo::insert(&state.db.lock().unwrap(), &result);
    result.analysis_id = saved
        .map_err(|e| log::error!("não foi possível gravar a pesquisa no histórico: {}", e.code))
        .ok();
    Ok(result)
}

#[cfg(test)]
mod tests;
