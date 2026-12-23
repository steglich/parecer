use std::sync::Mutex;

use chrono::Duration;
use wiremock::matchers::{body_partial_json, body_string_contains, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;
use crate::models::{AssetType, SourceKind};

const DADOS: &str = include_str!("../../tests/fixtures/tavily_dados.json");
const NOTICIAS: &str = include_str!("../../tests/fixtures/tavily_noticias.json");
const VAZIO: &str = include_str!("../../tests/fixtures/tavily_vazio.json");

fn fixture(name: &str) -> String {
    format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

async fn tavily(data: &'static str, news: &'static str) -> MockServer {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(serde_json::json!({"topic": "news"})))
        .respond_with(ResponseTemplate::new(200).set_body_raw(news, "application/json"))
        .mount(&s)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(data, "application/json"))
        .mount(&s)
        .await;
    s
}

async fn ai_ok() -> MockServer {
    let s = MockServer::start().await;
    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"Análise [1]\"}}]}\n\ndata: [DONE]\n\n";
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
        .mount(&s)
        .await;
    s
}

fn state(search: &str, ai: &str, search_key: bool, ai_key: bool) -> AppState {
    let st = AppState::for_tests(search);
    {
        let conn = st.db.lock().unwrap();
        settings_repo::save(
            &conn,
            &Settings { ai_base_url: ai.into(), ai_model: "modelo-x".into(), ai_timeout_secs: 10, search_max_results: 5 },
        )
        .unwrap();
    }
    let mut s = st.session_secrets.lock().unwrap();
    if search_key {
        s.insert("search_api_key".into(), "chave-falsa-busca".into());
    }
    if ai_key {
        s.insert("ai_api_key".into(), "chave-falsa-ia".into());
    }
    drop(s);
    st
}

fn input(t: &str) -> ResearchInput {
    ResearchInput { text: t.into(), ticker: None, pdf_paths: vec![], force_refresh: false, conversation_id: None }
}

async fn run_collect(st: &AppState, inp: ResearchInput) -> (Result<ResearchResult, AppError>, Vec<ResearchEvent>) {
    let events = Mutex::new(Vec::new());
    let r = run(st, inp, |e| events.lock().unwrap().push(e), CancellationToken::new()).await;
    (r, events.into_inner().unwrap())
}

async fn count(s: &MockServer) -> usize {
    s.received_requests().await.unwrap().len()
}

fn kinds(events: &[ResearchEvent]) -> Vec<String> {
    events
        .iter()
        .map(|e| match e {
            ResearchEvent::Stage { stage } => format!("stage:{}", serde_json::to_string(stage).unwrap().trim_matches('"')),
            ResearchEvent::Data { .. } => "data".into(),
            ResearchEvent::Delta { .. } => "delta".into(),
            ResearchEvent::Understood { .. } => "understood".into(),
            ResearchEvent::Options { .. } => "options".into(),
        })
        .collect()
}

fn asset(t: &str, a: AssetType) -> AssetInfo {
    AssetInfo { ticker: t.into(), asset_type: a, type_from_user: false }
}

fn settings() -> Settings {
    Settings { ai_base_url: "http://x".into(), ai_model: "m".into(), ai_timeout_secs: 10, search_max_results: 5 }
}

fn put_cache(st: &AppState, section: SectionKind, a: &AssetInfo, age: Duration) {
    let at = Utc::now() - age;
    let doc = SourceDoc {
        id: 0,
        kind: SourceKind::Web,
        title: "Antiga".into(),
        url: format!("https://cache.exemplo.com/{}", section.as_str()),
        publisher: "cache.exemplo.com".into(),
        published_at: None,
        excerpt: "texto antigo".into(),
        collected_at: at,
    };
    let json = serde_json::to_string(&SectionData { docs: vec![doc], collected_at: at }).unwrap();
    let conn = st.db.lock().unwrap();
    let key = market_hours::cache_key(section, &a.ticker, a.asset_type);
    cache_repo::put(&conn, &key, &a.ticker, section.as_str(), &json, at).unwrap();
}

async fn load(st: &AppState, a: &AssetInfo, key: Option<&str>, force: bool) -> SectionOutcome {
    load_section(st, a, SectionKind::Data, &settings(), key, force, || {}).await
}

// ---- load_section (4.1) ----

#[tokio::test]
async fn cache_valido_sem_requisicao() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = AppState::for_tests(&s.uri());
    let a = asset("MXRF11", AssetType::Fii);
    put_cache(&st, SectionKind::Data, &a, Duration::minutes(1));
    let o = load(&st, &a, Some("k"), false).await;
    assert_eq!(o.origin, Origin::Cached);
    assert_eq!(count(&s).await, 0);
}

#[tokio::test]
async fn cache_vencido_busca_e_substitui() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = AppState::for_tests(&s.uri());
    let a = asset("MXRF11", AssetType::Fii);
    put_cache(&st, SectionKind::Data, &a, Duration::hours(30));
    let o = load(&st, &a, Some("k"), false).await;
    assert_eq!(o.origin, Origin::Fresh);
    assert_eq!(count(&s).await, 1);
    let again = load(&st, &a, Some("k"), false).await;
    assert_eq!(again.origin, Origin::Cached);
    assert_eq!(again.docs.len(), o.docs.len());
}

#[tokio::test]
async fn force_refresh_busca() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = AppState::for_tests(&s.uri());
    let a = asset("MXRF11", AssetType::Fii);
    put_cache(&st, SectionKind::Data, &a, Duration::minutes(1));
    assert_eq!(load(&st, &a, Some("k"), true).await.origin, Origin::Fresh);
    assert_eq!(count(&s).await, 1);
}

#[tokio::test]
async fn erro_de_rede_com_cache_vencido() {
    let st = AppState::for_tests("http://127.0.0.1:1");
    let a = asset("MXRF11", AssetType::Fii);
    put_cache(&st, SectionKind::Data, &a, Duration::hours(30));
    let o = load(&st, &a, Some("k"), false).await;
    assert_eq!(o.origin, Origin::Stale);
    assert_eq!(o.error_code.as_deref(), Some("network"));
    assert_eq!(o.docs[0].title, "Antiga");
    assert_eq!(
        o.gap.unwrap().reason,
        "Sem conexão com a internet. Verifique sua rede e tente de novo. Foram usados dados guardados."
    );
}

#[tokio::test]
async fn erro_sem_cache() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(401)).mount(&s).await;
    let st = AppState::for_tests(&s.uri());
    let a = asset("MXRF11", AssetType::Fii);
    let o = load(&st, &a, Some("k"), false).await;
    assert_eq!(o.origin, Origin::Failed);
    assert_eq!(o.error_code.as_deref(), Some("search_key_invalid"));
    assert_eq!(o.gap.unwrap().label, "Dados do ativo");
    let conn = st.db.lock().unwrap();
    assert!(cache_repo::get(&conn, "data:MXRF11:fii").unwrap().is_none());
}

#[tokio::test]
async fn sem_chave_sem_cache() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = AppState::for_tests(&s.uri());
    let o = load(&st, &asset("MXRF11", AssetType::Fii), None, false).await;
    assert_eq!(o.origin, Origin::Failed);
    assert_eq!(o.gap.unwrap().reason, "Chave da Tavily não gravada");
    assert_eq!(count(&s).await, 0);
}

#[tokio::test]
async fn busca_vazia() {
    let s = tavily(VAZIO, VAZIO).await;
    let st = AppState::for_tests(&s.uri());
    let o = load(&st, &asset("MXRF11", AssetType::Fii), Some("k"), false).await;
    assert_eq!(o.origin, Origin::Fresh);
    assert_eq!(o.gap.unwrap().reason, "A busca não encontrou resultados");
}

#[tokio::test]
async fn outro_tipo_nao_usa_o_cache() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = AppState::for_tests(&s.uri());
    put_cache(&st, SectionKind::Data, &asset("MXRF11", AssetType::Fii), Duration::minutes(1));
    assert_eq!(load(&st, &asset("MXRF11", AssetType::Outro), Some("k"), false).await.origin, Origin::Fresh);
}

// ---- build_dataset (4.2) ----

fn doc(url: &str, kind: SourceKind, mins_ago: i64) -> SourceDoc {
    SourceDoc {
        id: 0,
        kind,
        title: url.into(),
        url: url.into(),
        publisher: "p".into(),
        published_at: None,
        excerpt: "e".into(),
        collected_at: Utc::now() - Duration::minutes(mins_ago),
    }
}

fn outcome(docs: Vec<SourceDoc>, origin: Origin) -> SectionOutcome {
    SectionOutcome { docs, origin, gap: None, error_code: None }
}

#[test]
fn ordem_numeracao_e_repetidos() {
    let data = outcome(vec![doc("d1", SourceKind::Web, 5), doc("dup", SourceKind::Web, 5)], Origin::Fresh);
    let news = outcome(vec![doc("dup", SourceKind::News, 5), doc("n1", SourceKind::News, 5)], Origin::Fresh);
    let ds = build_dataset(
        asset("PETR4", AssetType::Acao),
        &[(SectionKind::Data, data), (SectionKind::News, news)],
        vec![doc("q1", SourceKind::Web, 5)],
        vec![doc("p1", SourceKind::Pdf, 5)],
        vec![],
        vec![],
        true,
        Utc::now(),
    );
    let urls: Vec<_> = ds.sources.iter().map(|s| s.url.as_str()).collect();
    assert_eq!(urls, ["d1", "dup", "q1", "n1", "p1"]);
    assert_eq!(ds.sources.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
}

fn both(data: &SectionOutcome, news: &SectionOutcome) -> [(SectionKind, SectionOutcome); 2] {
    [(SectionKind::Data, data.clone()), (SectionKind::News, news.clone())]
}

#[test]
fn from_cache_stale_e_datas() {
    let now = Utc::now();
    let a = || asset("PETR4", AssetType::Acao);
    let cached = outcome(vec![doc("a", SourceKind::Web, 50)], Origin::Cached);
    let fresh = outcome(vec![doc("b", SourceKind::News, 2)], Origin::Fresh);
    let stale = outcome(vec![doc("c", SourceKind::News, 90)], Origin::Stale);
    let ds = build_dataset(a(), &both(&cached, &cached), vec![], vec![], vec![], vec![], false, now);
    assert!(ds.from_cache && !ds.stale);
    let ds = build_dataset(a(), &both(&cached, &fresh), vec![], vec![], vec![], vec![], true, now);
    assert!(!ds.from_cache);
    assert_eq!(ds.oldest_collected_at, cached.docs[0].collected_at);
    let ds = build_dataset(a(), &both(&cached, &stale), vec![], vec![], vec![], vec![], false, now);
    assert!(ds.stale);
    let vazio = outcome(vec![], Origin::Failed);
    let ds = build_dataset(a(), &both(&vazio, &vazio), vec![], vec![], vec![], vec![], false, now);
    assert_eq!(ds.oldest_collected_at, now);
}

// ---- fontes reaproveitadas (fase 14) ----

fn urls(ds: &Dataset) -> Vec<&str> {
    ds.sources.iter().map(|s| s.url.as_str()).collect()
}

fn previous() -> Vec<SourceDoc> {
    vec![doc("w", SourceKind::Web, 60), doc("n", SourceKind::News, 60), doc("a.pdf", SourceKind::Pdf, 60)]
}

fn reuse(sections: &[(SectionKind, SectionOutcome)], question: Vec<SourceDoc>, pdfs: Vec<SourceDoc>, reused: Vec<SourceDoc>) -> Dataset {
    build_dataset(asset("PETR4", AssetType::Acao), sections, question, pdfs, reused, vec![], false, Utc::now())
}

#[test]
fn sem_busca_usa_as_anteriores() {
    let before = previous();
    let ds = reuse(&[], vec![], vec![], before.clone());
    assert_eq!(urls(&ds), ["w", "n", "a.pdf"]);
    assert_eq!(ds.sources.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3]);
    assert!(ds.from_cache && !ds.stale);
    assert_eq!(ds.oldest_collected_at, before[0].collected_at);
    assert!(!reuse(&[], vec![], vec![], vec![before[2].clone()]).from_cache);
}

#[test]
fn troca_por_tipo_e_busca_que_falha() {
    let data = outcome(vec![doc("w2", SourceKind::Web, 1)], Origin::Fresh);
    let ds = reuse(&[(SectionKind::Data, data)], vec![], vec![], previous());
    assert_eq!(urls(&ds), ["w2", "n", "a.pdf"]);

    let news = outcome(vec![doc("n2", SourceKind::News, 1)], Origin::Cached);
    let failed = outcome(vec![], Origin::Failed);
    let ds = reuse(&[(SectionKind::Data, failed), (SectionKind::News, news)], vec![], vec![], previous());
    assert_eq!(urls(&ds), ["n2", "w", "a.pdf"]);

    let stale = outcome(vec![doc("velha", SourceKind::Web, 90)], Origin::Stale);
    let ds = reuse(&[(SectionKind::Data, stale)], vec![], vec![], previous());
    assert_eq!(urls(&ds), ["velha", "w", "n", "a.pdf"]);
    assert!(ds.stale);
}

#[test]
fn dados_do_cache_mantem_o_que_veio_depois() {
    let data = doc("d", SourceKind::Web, 10);
    let question = doc("q", SourceKind::Web, 9);
    let cached = outcome(vec![data.clone()], Origin::Cached);
    let ds = reuse(&[(SectionKind::Data, cached)], vec![], vec![], vec![data, question]);
    assert_eq!(urls(&ds), ["d", "q"]);
}

#[test]
fn dados_novos_retiram_as_anteriores() {
    let before = vec![doc("d", SourceKind::Web, 10), doc("q", SourceKind::Web, 9)];
    let fresh = outcome(vec![doc("d2", SourceKind::Web, 0)], Origin::Fresh);
    let ds = reuse(&[(SectionKind::Data, fresh)], vec![], vec![], before);
    assert_eq!(urls(&ds), ["d2"]);
}

#[test]
fn cache_mais_novo_retira_as_antigas() {
    let before = vec![doc("d", SourceKind::Web, 60), doc("q", SourceKind::Web, 59)];
    let cached = outcome(vec![doc("d2", SourceKind::Web, 5)], Origin::Cached);
    let ds = reuse(&[(SectionKind::Data, cached)], vec![], vec![], before);
    assert_eq!(urls(&ds), ["d2"]);
}

#[test]
fn pergunta_pdfs_e_repetidos() {
    let pdfs = vec![doc("a.pdf", SourceKind::Pdf, 0), doc("b.pdf", SourceKind::Pdf, 0)];
    let new_a = pdfs[0].collected_at;
    let question = vec![doc("q", SourceKind::Web, 0), doc("w", SourceKind::Web, 0)];
    let ds = reuse(&[], question, pdfs, previous());
    assert_eq!(urls(&ds), ["q", "w", "a.pdf", "b.pdf", "n"]);
    assert_eq!(ds.sources[2].collected_at, new_a);
}

#[test]
fn limite_de_trinta_fontes() {
    // 26 da web e 2 PDFs; "web0" é a mais antiga.
    let mut before: Vec<_> = (0..26).map(|i| doc(&format!("web{i}"), SourceKind::Web, 100 - i)).collect();
    before.push(doc("a.pdf", SourceKind::Pdf, 500));
    before.push(doc("b.pdf", SourceKind::Pdf, 500));
    let new: Vec<_> = (0..5).map(|i| doc(&format!("q{i}"), SourceKind::Web, 0)).collect();
    let ds = reuse(&[], new, vec![], before);
    let u = urls(&ds);
    assert_eq!(u.len(), 30);
    assert!(u.starts_with(&["q0", "q1", "q2", "q3", "q4", "web3"]));
    assert!(u.ends_with(&["web25", "a.pdf", "b.pdf"]));
    assert_eq!(ds.sources.last().unwrap().id, 30);
}

// ---- run (4.3) ----

#[tokio::test]
async fn consulta_completa_e_cache() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_ok().await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let (r, ev) = run_collect(&st, input("PETR4")).await;
    let r = r.unwrap();
    let k = kinds(&ev);
    assert_eq!(&k[..5], ["understood", "stage:cache", "stage:collecting", "data", "stage:analyzing"]);
    assert!(k[5..].iter().any(|x| x == "delta"));
    assert_eq!(count(&s).await, 2);
    assert_eq!(r.ai_status, AiStatus::Ok);
    assert_eq!(r.question, DEFAULT_QUESTION);
    assert_eq!(history_repo::list(&st.db.lock().unwrap(), 10).unwrap().len(), 1);

    let (r2, ev2) = run_collect(&st, input("PETR4")).await;
    assert_eq!(count(&s).await, 2);
    assert!(!kinds(&ev2).contains(&"stage:collecting".to_string()));
    assert!(r2.unwrap().dataset.from_cache);
}

#[tokio::test]
async fn com_pergunta_tres_buscas() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_ok().await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let r = run_collect(&st, input("Como estão os dividendos de PETR4?")).await.0.unwrap();
    assert_eq!(count(&s).await, 3);
    assert_eq!(r.question, "Como estão os dividendos de PETR4?");
    let n: i64 = st.db.lock().unwrap().query_row("SELECT count(*) FROM cache_entries", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 2);
}

#[tokio::test]
async fn com_pdf() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_ok().await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let (r, ev) = run_collect(&st, ResearchInput { pdf_paths: vec![fixture("exemplo.pdf")], ..input("PETR4") }).await;
    assert!(kinds(&ev).contains(&"stage:reading_pdfs".to_string()));
    assert_eq!(r.unwrap().dataset.sources.last().unwrap().kind, SourceKind::Pdf);
}

#[tokio::test]
async fn ia_indisponivel() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(500)).mount(&ai).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let r = run_collect(&st, input("PETR4")).await.0.unwrap();
    assert_eq!(r.ai_status, AiStatus::Failed);
    assert_eq!(r.ai_error.unwrap().code, "ai_unavailable");
    assert!(!r.dataset.sources.is_empty());
}

#[tokio::test]
async fn erro_no_meio_da_resposta() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = MockServer::start().await;
    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"Começo\"}}]}\n\ndata: {\"error\":{\"message\":\"x\"}}\n\n";
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/event-stream"))
        .mount(&ai)
        .await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let r = run_collect(&st, input("PETR4")).await.0.unwrap();
    let saved = history_repo::conversation(&st.db.lock().unwrap(), r.conversation_id.unwrap()).unwrap().remove(0);
    for item in [r, saved] {
        assert_eq!(item.ai_status, AiStatus::Partial);
        assert_eq!(item.analysis_text, "Começo");
        assert_eq!(item.ai_error.unwrap().code, "ai_stream_error");
    }
}

#[tokio::test]
async fn ia_nao_configurada() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_ok().await;
    let st = state(&s.uri(), &ai.uri(), true, false);
    let r = run_collect(&st, input("PETR4")).await.0.unwrap();
    assert_eq!(r.ai_status, AiStatus::NotConfigured);
    assert_eq!(r.ai_error.unwrap().code, "ai_not_configured");
    assert_eq!(count(&ai).await, 0);
}

// ---- run: erros (4.4) ----

async fn err_code(st: &AppState, inp: ResearchInput) -> String {
    run_collect(st, inp).await.0.unwrap_err().code
}

#[tokio::test]
async fn codigo_invalido_e_pdfs_demais() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    assert_eq!(err_code(&st, ResearchInput { ticker: Some("PETR 4".into()), ..input("PETR4") }).await, "invalid_ticker");
    assert_eq!(err_code(&st, input("   ")).await, "empty_request");
    let seis = vec![fixture("exemplo.pdf"); 6];
    assert_eq!(err_code(&st, ResearchInput { pdf_paths: seis, ..input("PETR4") }).await, "too_many_pdfs");
    assert_eq!(count(&s).await, 0);
}

#[tokio::test]
async fn sem_chave_de_busca() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", false, false);
    assert_eq!(err_code(&st, input("PETR4")).await, "search_key_required");
    let r = run_collect(&st, ResearchInput { pdf_paths: vec![fixture("exemplo.pdf")], ..input("PETR4") }).await.0.unwrap();
    assert_eq!(r.dataset.sources.len(), 1);
    assert_eq!(r.dataset.gaps.iter().filter(|g| g.reason == "Chave da Tavily não gravada").count(), 2);
    assert_eq!(count(&s).await, 0);
}

#[tokio::test]
async fn offline_sem_cache() {
    let st = state("http://127.0.0.1:1", "http://127.0.0.1:1", true, false);
    let e = run_collect(&st, input("VALE3")).await.0.unwrap_err();
    assert_eq!(e.code, "offline_no_cache");
    assert_eq!(e.message, "Sem conexão com a internet e sem dados guardados para VALE3.");
}

#[tokio::test]
async fn chave_de_busca_recusada() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(401)).mount(&s).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    assert_eq!(err_code(&st, input("PETR4")).await, "search_key_invalid");
}

#[tokio::test]
async fn sem_fontes() {
    let s = tavily(VAZIO, VAZIO).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    let e = run_collect(&st, input("XXXX3")).await.0.unwrap_err();
    assert_eq!(e.code, "no_sources");
    assert_eq!(e.message, "Nenhuma fonte foi encontrada para XXXX3. Confira o código do ativo.");
}

// ---- cancelamento (fase 8) ----

/// Cancela quando `ready` terminar; devolve o erro e o tempo entre o cancelamento e o retorno.
async fn run_cancelled(
    st: &AppState,
    inp: ResearchInput,
    ready: impl std::future::Future<Output = ()>,
) -> (AppError, std::time::Duration) {
    let token = CancellationToken::new();
    let at = Mutex::new(None);
    let (r, ()) = tokio::join!(run(st, inp, |_| {}, token.clone()), async {
        ready.await;
        *at.lock().unwrap() = Some(std::time::Instant::now());
        token.cancel();
    });
    (r.unwrap_err(), at.into_inner().unwrap().unwrap().elapsed())
}

async fn requests(s: &MockServer, n: usize) {
    while count(s).await < n {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}

fn history_len(st: &AppState) -> usize {
    history_repo::list(&st.db.lock().unwrap(), 10).unwrap().len()
}

#[tokio::test]
async fn cancelar_durante_a_busca() {
    let lento = ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(10));
    for response in [lento, ResponseTemplate::new(503)] {
        let s = MockServer::start().await;
        Mock::given(method("POST")).respond_with(response).mount(&s).await;
        let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
        let (e, elapsed) = run_cancelled(&st, input("PETR4"), requests(&s, 1)).await;
        assert_eq!(e.code, "cancelled");
        assert!(elapsed < std::time::Duration::from_secs(1), "{elapsed:?}");
        let before = count(&s).await;
        tokio::time::sleep(std::time::Duration::from_millis(2200)).await;
        assert_eq!(count(&s).await, before);
        assert_eq!(history_len(&st), 0);
    }
}

#[tokio::test]
async fn cancelar_durante_as_noticias() {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(serde_json::json!({"topic": "news"})))
        .respond_with(ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(10)))
        .mount(&s)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(DADOS, "application/json"))
        .mount(&s)
        .await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    let (e, elapsed) = run_cancelled(&st, input("PETR4"), requests(&s, 2)).await;
    assert_eq!(e.code, "cancelled");
    assert!(elapsed < std::time::Duration::from_secs(1), "{elapsed:?}");
    let key = market_hours::cache_key(SectionKind::Data, "PETR4", AssetType::Acao);
    assert!(cache_repo::get(&st.db.lock().unwrap(), &key).unwrap().is_some());
    assert_eq!(history_len(&st), 0);
}

/// Um FIFO sem escritor segura a leitura do "PDF" até o teste liberar.
#[cfg(unix)]
#[tokio::test]
async fn cancelar_durante_a_leitura_de_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("preso.pdf");
    assert!(std::process::Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let st = state("http://127.0.0.1:1", "http://127.0.0.1:1", false, false);
    let inp = ResearchInput { pdf_paths: vec![fifo.to_string_lossy().into()], ..input("PETR4") };
    let (e, elapsed) = run_cancelled(&st, inp, tokio::time::sleep(std::time::Duration::from_millis(300))).await;
    // Libera a thread que ficou lendo, antes de qualquer assert.
    drop(std::fs::OpenOptions::new().write(true).open(&fifo).unwrap());
    assert_eq!(e.code, "cancelled");
    assert!(elapsed < std::time::Duration::from_secs(1), "{elapsed:?}");
    assert_eq!(history_len(&st), 0);
}

// ---- erros sem fonte, cache e histórico (fase 8) ----

#[tokio::test]
async fn servico_de_busca_fora_do_ar() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(503)).mount(&s).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    let e = run_collect(&st, input("PETR4")).await.0.unwrap_err();
    assert_eq!(e.code, "source_unavailable");
    assert_eq!(e.message, "O serviço de busca não respondeu. Tente de novo em alguns minutos.");
}

#[tokio::test]
async fn falha_so_na_busca_da_pergunta() {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .and(body_partial_json(serde_json::json!({"query": "PETR4 Dividendos de PETR4?"})))
        .respond_with(ResponseTemplate::new(401))
        .mount(&s)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(VAZIO, "application/json"))
        .mount(&s)
        .await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    let inp = input("Dividendos de PETR4?");
    assert_eq!(err_code(&st, inp).await, "search_key_invalid");
}

#[tokio::test]
async fn sem_fonte_e_pdf_ilegivel() {
    let st = state("http://127.0.0.1:1", "http://127.0.0.1:1", false, false);
    let inp = ResearchInput { pdf_paths: vec![fixture("nao_e_pdf.pdf")], ..input("PETR4") };
    let e = run_collect(&st, inp).await.0.unwrap_err();
    assert_eq!(e.code, "no_sources");
    assert_eq!(
        e.message,
        "Nenhuma fonte disponível para PETR4. Dados do ativo: Chave da Tavily não gravada. \
         Notícias: Chave da Tavily não gravada. PDF nao_e_pdf.pdf: O arquivo nao_e_pdf.pdf não é um PDF."
    );
}

#[tokio::test]
async fn cache_vencido_registra_lacuna() {
    let s = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(401)).mount(&s).await;
    let st = AppState::for_tests(&s.uri());
    let a = asset("MXRF11", AssetType::Fii);
    put_cache(&st, SectionKind::Data, &a, Duration::hours(30));
    let gap = load(&st, &a, Some("k"), false).await.gap.unwrap();
    assert_eq!(gap.label, "Dados do ativo");
    assert_eq!(
        gap.reason,
        "A chave da Tavily foi recusada. Confira a chave nas Configurações. Foram usados dados guardados."
    );
    let gap = load(&st, &a, None, false).await.gap.unwrap();
    assert_eq!(gap.reason, "Chave da Tavily não gravada. Foram usados dados guardados.");
}

fn cached_json(st: &AppState, a: &AssetInfo) -> Option<String> {
    let key = market_hours::cache_key(SectionKind::Data, &a.ticker, a.asset_type);
    cache_repo::get(&st.db.lock().unwrap(), &key).unwrap().map(|(json, _)| json)
}

#[tokio::test]
async fn busca_vazia_nao_entra_no_cache() {
    let s = tavily(VAZIO, VAZIO).await;
    let st = AppState::for_tests(&s.uri());
    let a = asset("MXRF11", AssetType::Fii);
    load(&st, &a, Some("k"), false).await;
    load(&st, &a, Some("k"), false).await;
    assert_eq!(count(&s).await, 2);
    assert!(cached_json(&st, &a).is_none());

    put_cache(&st, SectionKind::Data, &a, Duration::hours(30));
    let old = cached_json(&st, &a);
    load(&st, &a, Some("k"), false).await;
    assert_eq!(cached_json(&st, &a), old);
}

#[tokio::test]
async fn entrada_vazia_antiga_ignorada() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = AppState::for_tests(&s.uri());
    let a = asset("MXRF11", AssetType::Fii);
    let now = Utc::now();
    let json = serde_json::to_string(&SectionData { docs: vec![], collected_at: now }).unwrap();
    let key = market_hours::cache_key(SectionKind::Data, &a.ticker, a.asset_type);
    cache_repo::put(&st.db.lock().unwrap(), &key, &a.ticker, "data", &json, now).unwrap();
    assert_eq!(load(&st, &a, None, false).await.origin, Origin::Failed);
    assert_eq!(load(&st, &a, Some("k"), false).await.origin, Origin::Fresh);
    assert_eq!(count(&s).await, 1);
}

#[tokio::test]
async fn historico_que_nao_grava() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_ok().await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    st.db.lock().unwrap().execute("DROP TABLE analyses", []).unwrap();
    let r = run_collect(&st, input("PETR4")).await.0.unwrap();
    assert_eq!(r.analysis_id, None);
    assert_eq!(r.analysis_text, "Análise [1]");
    assert!(!r.dataset.sources.is_empty());
}

// ---- interpretação do pedido (fase 13) ----

fn sse(content: &str) -> ResponseTemplate {
    let chunk = serde_json::json!({"choices": [{"delta": {"content": content}}]});
    ResponseTemplate::new(200).set_body_raw(format!("data: {chunk}\n\ndata: [DONE]\n\n"), "text/event-stream")
}

/// IA que responde `reply` à interpretação e um texto fixo à análise.
async fn ai_reading(reply: &str) -> MockServer {
    let s = MockServer::start().await;
    Mock::given(method("POST")).and(body_string_contains("## Pedido")).respond_with(sse(reply)).mount(&s).await;
    Mock::given(method("POST")).respond_with(sse("Análise [1]")).mount(&s).await;
    s
}

async fn bodies(s: &MockServer) -> Vec<String> {
    s.received_requests().await.unwrap().iter().map(|r| String::from_utf8_lossy(&r.body).into_owned()).collect()
}

#[tokio::test]
async fn eventos_com_interpretacao() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"ativo":"MXRF11","tipo":"fii","buscas":["dados"]}"#).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let (r, ev) = run_collect(&st, input("rendimentos do FII MXRF11")).await;
    let r = r.unwrap();
    assert_eq!(&kinds(&ev)[..3], ["stage:interpreting", "understood", "stage:cache"]);
    assert_eq!(r.dataset.asset.asset_type, AssetType::Fii);
    assert!(!r.dataset.asset.type_from_user);
    assert_eq!(r.dataset.searches, Some(vec![SearchKind::Data]));
    assert_eq!(r.question, "rendimentos do FII MXRF11");
    // Notícias dispensadas: sem requisição, sem lacuna, avisadas à análise.
    assert_eq!(count(&s).await, 1);
    assert!(r.dataset.gaps.is_empty());
    assert!(bodies(&ai).await[1].contains("Buscas não feitas por não parecerem necessárias: Notícias, Busca da pergunta"));
}

#[tokio::test]
async fn cada_busca_dispensada() {
    for (buscas, queries, searches) in [
        (r#"["noticias"]"#, 1, vec![SearchKind::News]),
        (r#"["dados","noticias"]"#, 2, vec![SearchKind::Data, SearchKind::News]),
        (r#"["dados","pergunta"]"#, 2, vec![SearchKind::Data, SearchKind::Question]),
        (r#"["noticias","pergunta"]"#, 2, vec![SearchKind::News, SearchKind::Question]),
    ] {
        let s = tavily(DADOS, NOTICIAS).await;
        let ai = ai_reading(&format!(r#"{{"buscas":{buscas}}}"#)).await;
        let st = state(&s.uri(), &ai.uri(), true, true);
        let r = run_collect(&st, input("como vai PETR4?")).await.0.unwrap();
        assert_eq!(count(&s).await, queries, "{buscas}");
        assert!(r.dataset.gaps.is_empty(), "{buscas}");
        assert_eq!(r.dataset.searches, Some(searches));
    }
}

#[tokio::test]
async fn so_o_pdf_sem_chave_da_tavily() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"buscas":[]}"#).await;
    let st = state(&s.uri(), &ai.uri(), false, true);
    let inp = ResearchInput { pdf_paths: vec![fixture("exemplo.pdf")], ..input("resuma este relatório do MXRF11") };
    let r = run_collect(&st, inp).await.0.unwrap();
    assert_eq!(count(&s).await, 0);
    assert!(r.dataset.gaps.is_empty() && !r.dataset.from_cache);
    assert_eq!(r.dataset.sources.len(), 1);
    let sent = &bodies(&ai).await[0];
    assert!(sent.contains("PDFs anexados: 1"));
    assert!(r.dataset.sources[0].excerpt.contains("Relatorio gerencial"));
    assert!(!sent.contains("Relatorio gerencial"));

    let inp = ResearchInput { pdf_paths: vec![fixture("nao_e_pdf.pdf")], ..input("resuma este relatório do MXRF11") };
    assert_eq!(err_code(&st, inp).await, "no_sources");
}

#[tokio::test]
async fn atualizar_dados_so_refaz_o_escolhido() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"buscas":["dados"]}"#).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    run_collect(&st, input("como vai PETR4?")).await.0.unwrap();
    let again = ResearchInput { force_refresh: true, ..input("como vai PETR4?") };
    assert!(!run_collect(&st, again).await.0.unwrap().dataset.from_cache);
    assert_eq!(count(&s).await, 2);
    assert!(run_collect(&st, input("como vai PETR4?")).await.0.unwrap().dataset.from_cache);
    assert_eq!(count(&s).await, 2);
}

#[tokio::test]
async fn ativo_ambiguo() {
    for (text, calls) in [("dividendos da Petrobras", 1), ("PETR3 ou PETR4?", 0)] {
        let s = tavily(DADOS, NOTICIAS).await;
        let ai = ai_reading(r#"{"ativo":null,"opcoes":["PETR3","PETR4"]}"#).await;
        let st = state(&s.uri(), &ai.uri(), true, true);
        let (r, ev) = run_collect(&st, input(text)).await;
        let e = r.unwrap_err();
        assert_eq!(e.code, "asset_ambiguous");
        assert_eq!(e.message, "Qual destes ativos você quer pesquisar?");
        assert!(matches!(ev.last(), Some(ResearchEvent::Options { tickers }) if tickers == &["PETR3", "PETR4"]));
        assert_eq!(count(&ai).await, calls, "{text}");
        assert_eq!(count(&s).await, 0);
        assert_eq!(history_len(&st), 0);
    }
}

#[tokio::test]
async fn ativo_desconhecido() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"ativo":null}"#).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let (r, ev) = run_collect(&st, input("o que é dividend yield?")).await;
    assert_eq!(r.unwrap_err().code, "asset_unknown");
    assert_eq!(kinds(&ev), ["stage:interpreting"]);
    assert_eq!(count(&s).await, 0);
    assert_eq!(history_len(&st), 0);
}

#[tokio::test]
async fn ativo_escolhido_pelo_usuario() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"ativo":null,"opcoes":["PETR3","PETR4"],"buscas":["dados"]}"#).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let inp = ResearchInput { ticker: Some(" petr4 ".into()), ..input("PETR3 ou a outra?") };
    let r = run_collect(&st, inp).await.0.unwrap();
    assert_eq!(r.dataset.asset.ticker, "PETR4");
    assert_eq!(r.dataset.searches, Some(vec![SearchKind::Data]));
}

#[tokio::test]
async fn interpretacao_falha_e_segue_pelo_codigo() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(500)).mount(&ai).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let r = run_collect(&st, input("como vai PETR4?")).await.0.unwrap();
    assert_eq!(r.dataset.searches, Some(vec![SearchKind::Data, SearchKind::News, SearchKind::Question]));
    assert_eq!(count(&s).await, 3);
}

#[tokio::test]
async fn cancelar_durante_a_interpretacao() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(10)))
        .mount(&ai)
        .await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let (e, elapsed) = run_cancelled(&st, input("como vai PETR4?"), requests(&ai, 1)).await;
    assert_eq!(e.code, "cancelled");
    assert!(elapsed < std::time::Duration::from_secs(1), "{elapsed:?}");
    assert_eq!(count(&s).await, 0);
    assert_eq!(history_len(&st), 0);
}

// ---- conversa (fase 14) ----

fn follow(text: &str, conversation_id: Option<i64>) -> ResearchInput {
    ResearchInput { conversation_id, ..input(text) }
}

#[tokio::test]
async fn duas_perguntas_na_mesma_conversa() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"buscas":[]}"#).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let first = run_collect(&st, input("PETR4")).await.0.unwrap();
    assert_eq!(first.conversation_id, first.analysis_id);
    let second = run_collect(&st, follow("explique melhor", first.conversation_id)).await.0.unwrap();
    assert_eq!(second.conversation_id, first.conversation_id);
    assert_ne!(second.analysis_id, first.analysis_id);
    assert_eq!(count(&s).await, 2);
    assert_eq!(second.dataset.asset.ticker, "PETR4");
    assert_eq!(urls(&second.dataset), urls(&first.dataset));
    assert_eq!(second.dataset.searches, Some(vec![]));
    assert!(second.dataset.from_cache);
    assert!(bodies(&ai).await.last().unwrap().contains("## Conversa anterior"));
    assert_eq!(history_len(&st), 1);

    // Outro ativo: nenhuma fonte do anterior.
    let third = run_collect(&st, follow("e a VALE3?", first.conversation_id)).await.0.unwrap();
    assert_eq!(third.dataset.asset.ticker, "VALE3");
    assert_eq!(third.dataset.searches, Some(vec![SearchKind::Data]));
    assert_eq!(count(&s).await, 3);
    assert!(third.dataset.sources.iter().all(|d| d.kind == SourceKind::Web));
}

#[tokio::test]
async fn conversa_inexistente() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    assert_eq!(err_code(&st, follow("PETR4", Some(99))).await, "conversation_not_found");
    assert_eq!(count(&s).await, 0);
}

#[tokio::test]
async fn cancelar_a_segunda_pergunta() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    let first = run_collect(&st, input("PETR4")).await.0.unwrap();
    let before = serde_json::to_value(history_repo::conversation(&st.db.lock().unwrap(), first.conversation_id.unwrap()).unwrap()).unwrap();

    let slow = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(10)))
        .mount(&slow)
        .await;
    let st = AppState { search_base_url: slow.uri(), ..st };
    let inp = ResearchInput { force_refresh: true, ..follow("e hoje?", first.conversation_id) };
    let (e, _) = run_cancelled(&st, inp, requests(&slow, 1)).await;
    assert_eq!(e.code, "cancelled");
    let after = serde_json::to_value(history_repo::conversation(&st.db.lock().unwrap(), first.conversation_id.unwrap()).unwrap()).unwrap();
    assert_eq!(after, before);
}

#[tokio::test]
async fn busca_da_pergunta_usa_a_consulta() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"buscas":["pergunta"],"consulta":"dividendos de PETR4 em 2025"}"#).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let first = run_collect(&st, input("PETR4")).await.0.unwrap();
    let r = run_collect(&st, follow("e no ano passado?", first.conversation_id)).await.0.unwrap();
    let sent = bodies(&s).await.pop().unwrap();
    assert!(sent.contains("PETR4") && sent.contains("dividendos"), "{sent}");
    assert_eq!(r.question, "e no ano passado?");
}

#[tokio::test]
async fn atualizar_dados_em_continuacao_sem_buscas_da_ia() {
    let s = tavily(DADOS, NOTICIAS).await;
    let ai = ai_reading(r#"{"buscas":[]}"#).await;
    let st = state(&s.uri(), &ai.uri(), true, true);
    let first = run_collect(&st, input("PETR4")).await.0.unwrap();
    let inp = ResearchInput { force_refresh: true, ..follow("e agora?", first.conversation_id) };
    let r = run_collect(&st, inp).await.0.unwrap();
    assert_eq!(r.dataset.searches, Some(vec![SearchKind::Data, SearchKind::News]));
    let sent = bodies(&s).await;
    assert_eq!(sent.len(), 4);
    assert_eq!(sent[2..].iter().filter(|b| b.contains(r#""topic":"news""#)).count(), 1);
}
