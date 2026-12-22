use std::sync::Mutex;

use chrono::Duration;
use wiremock::matchers::{body_partial_json, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;
use crate::models::SourceKind;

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
    ResearchInput { ticker: t.into(), asset_type: None, question: String::new(), pdf_paths: vec![], force_refresh: false }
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
        &data,
        &news,
        vec![doc("q1", SourceKind::Web, 5)],
        vec![doc("p1", SourceKind::Pdf, 5)],
        vec![],
        true,
        Utc::now(),
    );
    let urls: Vec<_> = ds.sources.iter().map(|s| s.url.as_str()).collect();
    assert_eq!(urls, ["d1", "dup", "q1", "n1", "p1"]);
    assert_eq!(ds.sources.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
}

#[test]
fn from_cache_stale_e_datas() {
    let now = Utc::now();
    let a = || asset("PETR4", AssetType::Acao);
    let cached = outcome(vec![doc("a", SourceKind::Web, 50)], Origin::Cached);
    let fresh = outcome(vec![doc("b", SourceKind::News, 2)], Origin::Fresh);
    let stale = outcome(vec![doc("c", SourceKind::News, 90)], Origin::Stale);
    let ds = build_dataset(a(), &cached, &cached.clone(), vec![], vec![], vec![], false, now);
    assert!(ds.from_cache && !ds.stale);
    let ds = build_dataset(a(), &cached, &fresh, vec![], vec![], vec![], true, now);
    assert!(!ds.from_cache);
    assert_eq!(ds.oldest_collected_at, cached.docs[0].collected_at);
    let ds = build_dataset(a(), &cached, &stale, vec![], vec![], vec![], false, now);
    assert!(ds.stale);
    let vazio = outcome(vec![], Origin::Failed);
    let ds = build_dataset(a(), &vazio, &vazio, vec![], vec![], vec![], false, now);
    assert_eq!(ds.oldest_collected_at, now);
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
    assert_eq!(&k[..4], ["stage:cache", "stage:collecting", "data", "stage:analyzing"]);
    assert!(k[4..].iter().any(|x| x == "delta"));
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
    let r = run_collect(&st, ResearchInput { question: "Como estão os dividendos?".into(), ..input("PETR4") }).await.0.unwrap();
    assert_eq!(count(&s).await, 3);
    assert_eq!(r.question, "Como estão os dividendos?");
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
    let saved = history_repo::get(&st.db.lock().unwrap(), r.analysis_id.unwrap()).unwrap().unwrap();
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
    assert_eq!(err_code(&st, input("PETR 4")).await, "invalid_ticker");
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

#[tokio::test]
async fn tipo_do_usuario_prevalece() {
    let s = tavily(DADOS, NOTICIAS).await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    let r = run_collect(&st, ResearchInput { asset_type: Some(AssetType::Fii), ..input("MXRF11") }).await.0.unwrap();
    assert_eq!(r.dataset.asset.asset_type, AssetType::Fii);
    assert!(r.dataset.asset.type_from_user);
    let r = run_collect(&st, input("MXRF11")).await.0.unwrap();
    assert_eq!(r.dataset.asset.asset_type, AssetType::Outro);
    assert!(!r.dataset.asset.type_from_user);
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
        .and(body_partial_json(serde_json::json!({"query": "PETR4 Dividendos?"})))
        .respond_with(ResponseTemplate::new(401))
        .mount(&s)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(VAZIO, "application/json"))
        .mount(&s)
        .await;
    let st = state(&s.uri(), "http://127.0.0.1:1", true, false);
    let inp = ResearchInput { question: "Dividendos?".into(), ..input("PETR4") };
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
