//! Orquestra uma consulta: interpretação, cache, busca, PDFs, IA e histórico (design D11 e D62).

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, Utc};
use tokio_util::sync::CancellationToken;

use crate::ai;
use crate::collector::{self, market_hours, pdf, ticker};
use crate::db::{cache_repo, history_repo, settings_repo};
use crate::error::AppError;
use crate::interpret::{self, Resolution, Step};
use crate::models::{
    AiStatus, AssetInfo, Dataset, Gap, ResearchEvent, ResearchResult, SearchKind, SecretKind, SectionData,
    SectionKind, Settings, SourceDoc, SourceKind, Stage,
};
use crate::secrets;
use crate::state::AppState;

pub const DEFAULT_QUESTION: &str = "Faça uma análise geral deste ativo com base nas fontes fornecidas.";
pub const MAX_QUESTION_CHARS: usize = 500;
const MAX_SOURCES: usize = 30;
const NO_SEARCH_KEY: &str = "Chave da Tavily não gravada";

pub struct ResearchInput {
    pub text: String,
    /// Só quando o usuário escolheu uma das opções.
    pub ticker: Option<String>,
    pub pdf_paths: Vec<String>,
    pub force_refresh: bool,
    /// Conversa que esta pergunta continua.
    pub conversation_id: Option<i64>,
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

/// Monta o `Dataset` (design D11, passo 6). `reused` são as fontes da resposta anterior
/// sobre o mesmo ativo (design D68).
#[allow(clippy::too_many_arguments)]
pub fn build_dataset(
    asset: AssetInfo,
    sections: &[(SectionKind, SectionOutcome)],
    question_docs: Vec<SourceDoc>,
    pdf_docs: Vec<SourceDoc>,
    mut reused: Vec<SourceDoc>,
    gaps: Vec<Gap>,
    fetched: bool,
    queried_at: DateTime<Utc>,
) -> Dataset {
    let mut seen = HashSet::new();
    let docs_of = |kind: SectionKind| sections.iter().filter(move |(k, _)| *k == kind).flat_map(|(_, o)| o.docs.iter().cloned());
    let all = docs_of(SectionKind::Data).chain(question_docs).chain(docs_of(SectionKind::News)).chain(pdf_docs);
    let mut sources: Vec<SourceDoc> = all.filter(|d| seen.insert(d.url.clone())).collect();
    let new_len = sources.len();
    // Só sai o que é anterior ao que entra: o cache não apaga o que foi coletado depois dele.
    // Cache vencido significa que a busca falhou, e nada sai.
    let cutoff = |kind: SectionKind| {
        let section = sections.iter().filter(|(k, o)| *k == kind && o.origin != Origin::Stale);
        section.flat_map(|(_, o)| &o.docs).map(|d| d.collected_at).min()
    };
    let (data_cutoff, news_cutoff) = (cutoff(SectionKind::Data), cutoff(SectionKind::News));
    reused.retain(|d| {
        let cutoff = match d.kind {
            SourceKind::Web => data_cutoff,
            SourceKind::News => news_cutoff,
            SourceKind::Pdf => None,
        };
        cutoff.is_none_or(|at| d.collected_at >= at)
    });
    sources.extend(reused.into_iter().filter(|d| seen.insert(d.url.clone())));

    // O limite corta as reaproveitadas da web mais antigas; as novas e os PDFs ficam.
    let mut cut: Vec<usize> = (new_len..sources.len()).filter(|&i| sources[i].kind != SourceKind::Pdf).collect();
    cut.sort_by_key(|&i| sources[i].collected_at);
    cut.truncate(sources.len().saturating_sub(MAX_SOURCES));
    cut.sort_unstable();
    for i in cut.into_iter().rev() {
        sources.remove(i);
    }
    let reused_web = sources[new_len..].iter().any(|d| d.kind != SourceKind::Pdf);
    for (i, doc) in sources.iter_mut().enumerate() {
        doc.id = i as u32 + 1;
    }

    let origins: Vec<_> = sections.iter().map(|(_, o)| o.origin).collect();
    let any_cache = reused_web || origins.iter().any(|o| matches!(o, Origin::Cached | Origin::Stale));
    let oldest_collected_at = sources.iter().map(|s| s.collected_at).min().unwrap_or(queried_at);
    Dataset {
        asset,
        sources,
        gaps,
        from_cache: any_cache && !fetched,
        stale: origins.contains(&Origin::Stale),
        oldest_collected_at,
        queried_at,
        searches: None,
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
    let text = interpret::clean_text(&input.text)?;
    let chosen = input.ticker.as_deref().map(ticker::normalize).transpose()?;
    let pdf_count = input.pdf_paths.len();
    if pdf_count > pdf::MAX_PDFS {
        return Err(AppError::new("too_many_pdfs", "Anexe no máximo 5 PDFs."));
    }
    // O contexto sai do banco, não da interface (design D66).
    let history = match input.conversation_id {
        Some(id) => history_repo::conversation(&state.db.lock().unwrap(), id)?,
        None => Vec::new(),
    };

    // 2. Configurações e chaves.
    let settings = {
        let conn = state.db.lock().unwrap();
        settings_repo::load(&conn)?
    };
    let search_key = secrets::get(state, SecretKind::SearchApiKey);
    let ai_key = secrets::get(state, SecretKind::AiApiKey).filter(|_| !settings.ai_model.is_empty());

    // Interpretação do pedido (design D57 a D60).
    let resolution = match interpret::before_ai(&text, chosen, &history) {
        Step::Done(resolution) => resolution,
        Step::AskAi(known) => {
            let reply = match &ai_key {
                Some(key) => {
                    emit(ResearchEvent::Stage { stage: Stage::Interpreting });
                    interpret::ask_ai(&state.http, &settings, key, &text, pdf_count, &history, &cancel, interpret::AI_LIMIT).await?
                }
                None => None,
            };
            let from_ai = reply.and_then(|r| {
                let parsed = interpret::from_reply(&text, known.as_deref(), &r, pdf_count, &history);
                if parsed.is_none() {
                    log::warn!("interpretação do pedido em formato ilegível");
                }
                parsed
            });
            match from_ai {
                Some(resolution) => resolution?,
                None => interpret::fallback(&text, known, &history)?,
            }
        }
    };
    let interpret::Request { asset, mut searches, question, query } = match resolution {
        Resolution::Ready(request) => request,
        Resolution::Options(tickers) => {
            emit(ResearchEvent::Options { tickers });
            return Err(AppError::new("asset_ambiguous", "Qual destes ativos você quer pesquisar?"));
        }
    };
    if input.force_refresh && !history.is_empty() {
        searches = interpret::with_refresh(&searches);
    }
    emit(ResearchEvent::Understood { asset: asset.clone(), searches: searches.clone() });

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
        for (search, section) in [(SearchKind::Data, SectionKind::Data), (SearchKind::News, SectionKind::News)] {
            if !searches.contains(&search) {
                continue;
            }
            let out = load_section(state, &asset, section, &settings, search_key.as_deref(), input.force_refresh, mark_collecting).await;
            if let Some(g) = &out.gap {
                gaps.push(g.clone());
            }
            if let Some(code) = &out.error_code {
                let reason = out.gap.as_ref().map(|g| g.reason.clone()).unwrap_or_default();
                failures.push(AppError::new(code, reason));
            }
            outcomes.push((section, out));
        }

        // 4. Busca dirigida pela pergunta.
        let mut question_docs = Vec::new();
        if searches.contains(&SearchKind::Question) {
            match &search_key {
                Some(key) => {
                    mark_collecting();
                    match collector::collect_question(state, &asset, &query, &settings, key).await {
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
        (outcomes, question_docs, pdf_docs, gaps, pdf_failed, failures)
    };
    let (outcomes, question_docs, pdf_docs, gaps, pdf_failed, failures) = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Err(cancelled()),
        collected = collect => collected,
    };

    // 6. Dataset.
    let fetched = collecting.load(Ordering::SeqCst);
    let reused = history
        .last()
        .filter(|r| r.dataset.asset.ticker == asset.ticker)
        .map(|r| r.dataset.sources.clone())
        .unwrap_or_default();
    let mut dataset = build_dataset(asset, &outcomes, question_docs, pdf_docs, reused, gaps, fetched, Utc::now());
    dataset.searches = Some(searches.clone());

    // 7. Sem fontes, a consulta falha.
    if dataset.sources.is_empty() {
        // Sem busca escolhida, a chave da Tavily não faz falta.
        let has_key = search_key.is_some() || searches.is_empty();
        return Err(no_sources_error(&dataset.asset.ticker, &dataset.gaps, pdf_failed, has_key, &failures));
    }

    // 8. Dados para a interface.
    emit(ResearchEvent::Data { dataset: dataset.clone() });

    // 9 e 10. IA.
    let (analysis_text, ai_status, ai_error) = match ai_key {
        Some(key) => {
            if cancel.is_cancelled() {
                (String::new(), AiStatus::Cancelled, None)
            } else {
                emit(ResearchEvent::Stage { stage: Stage::Analyzing });
                let (system, user) = ai::prompt::build_messages(&dataset, &question, &history);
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
        conversation_id: input.conversation_id,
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
    match saved {
        Ok(id) => {
            result.analysis_id = Some(id);
            result.conversation_id = result.conversation_id.or(Some(id));
        }
        Err(e) => log::error!("não foi possível gravar a pesquisa no histórico: {}", e.code),
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
