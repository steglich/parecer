//! Transforma o texto do usuário em ativo, tipo e buscas (design D57 a D60).
//! O texto do pedido nunca vai para o log nem para mensagens de erro.

use std::time::Duration;

use chrono::Utc;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::ai;
use crate::collector::ticker;
use crate::error::AppError;
use crate::models::{AssetInfo, AssetType, ResearchResult, SearchKind, Settings};
use crate::research::{DEFAULT_QUESTION, MAX_QUESTION_CHARS, cancelled};

/// Limite total da chamada de interpretação.
pub const AI_LIMIT: Duration = Duration::from_secs(30);
const MAX_OPTIONS: usize = 5;
const ALL: [SearchKind; 3] = [SearchKind::Data, SearchKind::News, SearchKind::Question];

/// Pedido entendido, pronto para a coleta.
#[derive(Debug)]
pub struct Request {
    pub asset: AssetInfo,
    pub searches: Vec<SearchKind>,
    pub question: String,
    /// Texto da busca da pergunta; em continuações, o `consulta` da IA.
    pub query: String,
}

#[derive(Debug)]
pub enum Resolution {
    Ready(Request),
    /// Mais de um ativo possível: o usuário escolhe.
    Options(Vec<String>),
}

#[derive(Debug)]
pub enum Step {
    Done(Resolution),
    /// Falta consultar a IA; traz o ativo já conhecido, se houver.
    AskAi(Option<String>),
}

pub fn clean_text(input: &str) -> Result<String, AppError> {
    let text: String = input.trim().chars().take(MAX_QUESTION_CHARS).collect();
    if text.is_empty() {
        return Err(AppError::new("empty_request", "Escreva o que você quer pesquisar."));
    }
    Ok(text)
}

/// A palavra em maiúsculas, se for um código da B3. A lista de finais é fechada.
fn b3_code(word: &str) -> Option<String> {
    let b = word.as_bytes();
    if b.len() < 5 || !b[..4].iter().all(u8::is_ascii_alphabetic) {
        return None;
    }
    matches!(&word[4..], "3" | "4" | "5" | "6" | "7" | "8" | "11" | "31" | "32" | "33" | "34" | "35" | "39")
        .then(|| word.to_ascii_uppercase())
}

fn push_unique(list: &mut Vec<String>, item: String) {
    if !list.contains(&item) {
        list.push(item);
    }
}

fn codes_in(text: &str) -> Vec<String> {
    let mut codes = Vec::new();
    for code in text.split(|c: char| !c.is_alphanumeric()).filter_map(b3_code) {
        push_unique(&mut codes, code);
    }
    codes
}

fn options(mut tickers: Vec<String>) -> Resolution {
    tickers.truncate(MAX_OPTIONS);
    Resolution::Options(tickers)
}

/// `history` traz as respostas anteriores da conversa; vazio na primeira pergunta (design D67).
fn ready(
    text: &str,
    ticker: String,
    ai_type: Option<AssetType>,
    searches: Vec<SearchKind>,
    history: &[ResearchResult],
) -> Resolution {
    let detected = ticker::detect_type(&ticker);
    let format_tells = ticker::is_b3(&ticker) && detected != AssetType::Outro;
    // Com o mesmo ativo, o tipo da conversa é mantido, para não invalidar o cache.
    let kept = history.last().map(|r| &r.dataset.asset).filter(|a| a.ticker == ticker).map(|a| a.asset_type);
    let asset_type = kept.unwrap_or_else(|| ai_type.filter(|_| !format_tells).unwrap_or(detected));
    // Uma só palavra é análise geral; em continuações, só se for um código.
    let word = text.trim_matches(|c: char| !c.is_alphanumeric());
    let general = !text.contains(char::is_whitespace)
        && (history.is_empty() || b3_code(word).is_some() || word.eq_ignore_ascii_case(&ticker));
    let (searches, question) = if general {
        (vec![SearchKind::Data, SearchKind::News], DEFAULT_QUESTION.to_string())
    } else {
        (searches, text.to_string())
    };
    let asset = AssetInfo { ticker, asset_type, type_from_user: false };
    let query = question.clone();
    Resolution::Ready(Request { asset, searches, question, query })
}

/// "Atualizar dados" em uma continuação refaz ao menos os dados e as notícias.
pub fn with_refresh(searches: &[SearchKind]) -> Vec<SearchKind> {
    ALL.into_iter().filter(|k| *k != SearchKind::Question || searches.contains(k)).collect()
}

/// Regras que valem antes da IA (D57). `text` já passou por `clean_text`, `chosen` por `ticker::normalize`.
pub fn before_ai(text: &str, chosen: Option<String>, history: &[ResearchResult]) -> Step {
    let known = match chosen {
        Some(t) => Some(t),
        None => {
            let mut codes = codes_in(text);
            if codes.len() > 1 {
                return Step::Done(options(codes));
            }
            codes.pop()
        }
    };
    match (b3_code(text), known) {
        (Some(code), Some(ticker)) if ticker::detect_type(&code) != AssetType::Outro => {
            Step::Done(ready(text, ticker, None, vec![], history))
        }
        (_, known) => Step::AskAi(known),
    }
}

fn searches_from(value: &Value, pdf_count: usize, same_asset: bool) -> Vec<SearchKind> {
    // As fontes da conversa podem bastar.
    if same_asset && value.as_array().is_some_and(Vec::is_empty) {
        return Vec::new();
    }
    let mut searches = match value.as_array() {
        Some(list) => {
            let has = |name: &str| list.iter().any(|v| v.as_str() == Some(name));
            let known: Vec<_> = ALL
                .into_iter()
                .filter(|k| {
                    has(match k {
                        SearchKind::Data => "dados",
                        SearchKind::News => "noticias",
                        SearchKind::Question => "pergunta",
                    })
                })
                .collect();
            if known.is_empty() && !list.is_empty() { ALL.to_vec() } else { known }
        }
        None => ALL.to_vec(),
    };
    if pdf_count == 0 && !searches.iter().any(|k| matches!(k, SearchKind::Data | SearchKind::News)) {
        searches.insert(0, SearchKind::Data);
    }
    searches
}

/// Valida a resposta da IA (D59). `None` quando o JSON é ilegível.
pub fn from_reply(
    text: &str,
    known: Option<&str>,
    reply: &str,
    pdf_count: usize,
    history: &[ResearchResult],
) -> Option<Result<Resolution, AppError>> {
    let json = reply.get(reply.find('{')?..=reply.rfind('}')?)?;
    let v: Value = serde_json::from_str(json).ok()?;
    let current = history.last().map(|r| r.dataset.asset.ticker.clone());
    let ticker = match known {
        Some(t) => t.to_string(),
        None => {
            let mut found = Vec::new();
            let items = || v["opcoes"].as_array().into_iter().flatten().chain([&v["ativo"]]);
            for item in items() {
                if let Some(t) = item.as_str().and_then(|s| ticker::normalize(s).ok()) {
                    push_unique(&mut found, t);
                }
            }
            // Em continuações (D67): nada citado, ou o próprio ativo da conversa, mantém o ativo.
            // Um ativo citado e não reconhecido não é substituído por ele.
            if let Some(current) = &current {
                let filled = |v: &Value| !v.is_null() && v.as_str().is_none_or(|s| !s.trim().is_empty());
                let named = v["ativo"].as_str().and_then(|s| ticker::normalize(s).ok());
                let keeps = !items().any(filled)
                    || named.as_ref() == Some(current)
                    || (!filled(&v["ativo"]) && found.contains(current));
                if keeps {
                    found = vec![current.clone()];
                }
            }
            if found.len() > 1 {
                return Some(Ok(options(found)));
            }
            match found.pop() {
                Some(t) => t,
                None => {
                    return Some(Err(AppError::new(
                        "asset_unknown",
                        "Não identifiquei o ativo. Inclua o código ou o nome, como PETR4 ou Maxi Renda.",
                    )));
                }
            }
        }
    };
    let ai_type = serde_json::from_value(v["tipo"].clone()).ok();
    let searches = searches_from(&v["buscas"], pdf_count, current.as_ref() == Some(&ticker));
    let mut resolution = ready(text, ticker, ai_type, searches, history);
    if let Resolution::Ready(request) = &mut resolution {
        let query = v["consulta"].as_str().map(str::trim).filter(|q| !q.is_empty());
        if let Some(query) = query.filter(|_| !history.is_empty() && request.question != DEFAULT_QUESTION) {
            request.query = query.to_string();
        }
    }
    Some(Ok(resolution))
}

/// Uma palavra de 1 a 5 letras, com sufixo opcional como `.B`.
fn foreign_code(text: &str) -> Option<String> {
    let letters = |s: &str, max: usize| (1..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic());
    let (base, suffix) = match text.split_once('.') {
        Some((base, suffix)) => (base, Some(suffix)),
        None => (text, None),
    };
    (letters(base, 5) && suffix.is_none_or(|s| letters(s, 2))).then(|| text.to_ascii_uppercase())
}

/// Reserva sem IA (D60).
pub fn fallback(text: &str, known: Option<String>, history: &[ResearchResult]) -> Result<Resolution, AppError> {
    // Em continuações, "ok" não é um código do exterior: vale o ativo da conversa.
    let implied = || match history.last() {
        Some(r) => Some(r.dataset.asset.ticker.clone()),
        None => foreign_code(text),
    };
    let ticker = known.or_else(implied).ok_or_else(|| {
        AppError::new(
            "asset_unknown",
            "Não foi possível identificar o ativo sem a IA. Inclua o código no texto, como PETR4.",
        )
    })?;
    Ok(ready(text, ticker, None, ALL.to_vec(), history))
}

/// Chamada de D58. `Ok(None)` quando falhou e vale a reserva; `Err` só no cancelamento.
pub async fn ask_ai(
    http: &reqwest::Client,
    settings: &Settings,
    api_key: &str,
    text: &str,
    pdf_count: usize,
    history: &[ResearchResult],
    cancel: &CancellationToken,
    limit: Duration,
) -> Result<Option<String>, AppError> {
    let (system, user) = ai::interpret_prompt::build_messages(text, pdf_count, Utc::now(), history);
    let call = ai::client::stream_analysis(http, settings, api_key, system, user, cancel, |_| {});
    let result = tokio::time::timeout(limit, call).await;
    if cancel.is_cancelled() {
        return Err(cancelled());
    }
    Ok(match result {
        Ok(out) => match out.error {
            None => Some(out.text),
            Some(e) => {
                log::warn!("interpretação do pedido falhou: {}", e.code);
                None
            }
        },
        Err(_) => {
            log::warn!("interpretação do pedido passou do limite de tempo");
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};
    use SearchKind::{Data, News, Question};

    fn request(r: Resolution) -> Request {
        match r {
            Resolution::Ready(r) => r,
            Resolution::Options(o) => panic!("opções: {o:?}"),
        }
    }

    fn done(step: Step) -> Resolution {
        match step {
            Step::Done(r) => r,
            Step::AskAi(k) => panic!("pediu a IA: {k:?}"),
        }
    }

    fn asked(step: Step) -> Option<String> {
        match step {
            Step::AskAi(k) => k,
            Step::Done(r) => panic!("sem IA: {r:?}"),
        }
    }

    #[test]
    fn texto() {
        assert_eq!(clean_text("  \n ").unwrap_err().code, "empty_request");
        assert_eq!(clean_text(&"á".repeat(600)).unwrap().chars().count(), 500);
    }

    #[test]
    fn codigo_sozinho_sem_ia() {
        for (text, ticker, t) in [("PETR4", "PETR4", AssetType::Acao), ("petr4", "PETR4", AssetType::Acao), ("aapl34", "AAPL34", AssetType::Bdr)] {
            let r = request(done(before_ai(text, None, &[])));
            assert_eq!((r.asset.ticker.as_str(), r.asset.asset_type), (ticker, t), "{text}");
            assert_eq!(r.searches, [Data, News]);
            assert_eq!(r.question, DEFAULT_QUESTION);
        }
    }

    #[test]
    fn quando_pede_a_ia() {
        for (text, known) in [
            ("BOVA11", Some("BOVA11")),
            ("como estão os dividendos do mxrf11?", Some("MXRF11")),
            ("relatório de maio26, nota10", None),
            ("AAPL", None),
            ("Petrobras", None),
        ] {
            assert_eq!(asked(before_ai(text, None, &[])).as_deref(), known, "{text}");
        }
        // O escolhido vale mais que os dois códigos do texto.
        assert_eq!(asked(before_ai("PETR4 ou VALE3?", Some("VALE3".into()), &[])).as_deref(), Some("VALE3"));
    }

    #[test]
    fn dois_codigos_e_no_maximo_cinco() {
        for (text, expected) in [
            ("PETR4 ou vale3? petr4", vec!["PETR4", "VALE3"]),
            ("AAAA3 BBBB3 CCCC3 DDDD3 EEEE3 FFFF3", vec!["AAAA3", "BBBB3", "CCCC3", "DDDD3", "EEEE3"]),
        ] {
            match done(before_ai(text, None, &[])) {
                Resolution::Options(o) => assert_eq!(o, expected),
                r => panic!("{r:?}"),
            }
        }
    }

    #[test]
    fn respostas_da_ia() {
        let q = "o fundo vai bem?";
        // (código conhecido, resposta, PDFs, código, tipo, buscas)
        let cases: [(Option<&str>, &str, usize, &str, AssetType, &[SearchKind]); 9] = [
            (None, "```json\n{\"ativo\":\"mxrf11\",\"tipo\":\"fii\",\"buscas\":[\"dados\"]}\n```", 0, "MXRF11", AssetType::Fii, &[Data]),
            (Some("PETR3"), r#"{"ativo":"PETR4","opcoes":["VALE3","ITUB4"],"tipo":"fii"}"#, 0, "PETR3", AssetType::Acao, &[Data, News, Question]),
            (None, r#"{"ativo":"PETR 4","opcoes":["4PETR","PETR4$","ITUB4","itub4"],"tipo":"x","buscas":"dados"}"#, 0, "ITUB4", AssetType::Acao, &[Data, News, Question]),
            (Some("MXRF11"), r#"{"tipo":"cripto","buscas":["outra"]}"#, 0, "MXRF11", AssetType::Outro, &[Data, News, Question]),
            (Some("MXRF11"), r#"{"buscas":[]}"#, 0, "MXRF11", AssetType::Outro, &[Data]),
            (Some("MXRF11"), r#"{"buscas":[]}"#, 1, "MXRF11", AssetType::Outro, &[]),
            (Some("MXRF11"), r#"{"buscas":["pergunta"]}"#, 0, "MXRF11", AssetType::Outro, &[Data, Question]),
            (Some("MXRF11"), r#"{"buscas":["pergunta","xyz"]}"#, 1, "MXRF11", AssetType::Outro, &[Question]),
            (None, r#"{"ativo":"SPY","tipo":"etf","buscas":["noticias"]}"#, 0, "SPY", AssetType::Etf, &[News]),
        ];
        for (known, reply, pdfs, ticker, asset_type, searches) in cases {
            let r = request(from_reply(q, known, reply, pdfs, &[]).unwrap().unwrap());
            assert_eq!(r.asset.ticker, ticker, "{reply}");
            assert_eq!(r.asset.asset_type, asset_type, "{reply}");
            assert_eq!(r.searches, searches, "{reply}");
            assert_eq!(r.question, q);
        }
    }

    #[test]
    fn resposta_sem_ativo_com_opcoes_ou_ilegivel() {
        for reply in [r#"{"ativo":null,"opcoes":[]}"#, r#"{"ativo":"ABCDEFGHIJKLM"}"#] {
            let e = from_reply("o que é yield?", None, reply, 0, &[]).unwrap().unwrap_err();
            assert_eq!(e.code, "asset_unknown");
            assert_eq!(e.message, "Não identifiquei o ativo. Inclua o código ou o nome, como PETR4 ou Maxi Renda.");
        }
        match from_reply("a Petrobras", None, r#"{"ativo":null,"opcoes":["PETR3","PETR4"]}"#, 0, &[]).unwrap().unwrap() {
            Resolution::Options(o) => assert_eq!(o, ["PETR3", "PETR4"]),
            r => panic!("{r:?}"),
        }
        for reply in ["não sei", "} {", "{ativo: PETR4}", ""] {
            assert!(from_reply("q", None, reply, 0, &[]).is_none(), "{reply}");
        }
    }

    #[test]
    fn reserva_sem_ia() {
        for (text, ticker) in [("aapl", "AAPL"), ("brk.b", "BRK.B")] {
            let r = request(fallback(text, None, &[]).unwrap());
            assert_eq!((r.asset.ticker.as_str(), r.asset.asset_type), (ticker, AssetType::Acao));
            assert_eq!(r.searches, [Data, News]);
        }
        let r = request(fallback("como vai PETR4?", Some("PETR4".into()), &[]).unwrap());
        assert_eq!(r.searches, [Data, News, Question]);
        assert_eq!(r.question, "como vai PETR4?");
        for text in ["Petrobras", "dividendos da Petrobras", "maio26"] {
            let e = fallback(text, None, &[]).unwrap_err();
            assert_eq!(e.code, "asset_unknown");
            assert_eq!(e.message, "Não foi possível identificar o ativo sem a IA. Inclua o código no texto, como PETR4.");
        }
    }

    async fn call(response: ResponseTemplate, cancel_after: Option<u64>, limit_ms: u64) -> (Result<Option<String>, AppError>, MockServer) {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(response).mount(&server).await;
        let settings = Settings { ai_base_url: server.uri(), ai_model: "m".into(), ai_timeout_secs: 10, search_max_results: 5 };
        let cancel = CancellationToken::new();
        let http = reqwest::Client::new();
        let (r, ()) = tokio::join!(
            ask_ai(&http, &settings, "k", "resuma o MXRF11", 2, &[], &cancel, Duration::from_millis(limit_ms)),
            async {
                if let Some(ms) = cancel_after {
                    tokio::time::sleep(Duration::from_millis(ms)).await;
                    cancel.cancel();
                }
            }
        );
        (r, server)
    }

    #[tokio::test]
    async fn chamada() {
        let body = "data: {\"choices\":[{\"delta\":{\"content\":\"{}\"}}]}\n\ndata: [DONE]\n\n";
        let ok = ResponseTemplate::new(200).set_body_raw(body, "text/event-stream");
        let (r, server) = call(ok, None, 5000).await;
        assert_eq!(r.unwrap().as_deref(), Some("{}"));
        let sent: Value = serde_json::from_slice(&server.received_requests().await.unwrap()[0].body).unwrap();
        let mut keys: Vec<_> = sent.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["messages", "model", "stream"]);
        let user = sent["messages"][1]["content"].as_str().unwrap();
        assert!(user.starts_with("Data: ") && user.contains("PDFs anexados: 2") && user.ends_with("resuma o MXRF11"));

        let (r, _s) = call(ResponseTemplate::new(500), None, 5000).await;
        assert_eq!(r.unwrap(), None);
        let slow = ResponseTemplate::new(200).set_delay(Duration::from_secs(3));
        let (r, _s) = call(slow.clone(), None, 100).await;
        assert_eq!(r.unwrap(), None);
        let (r, _s) = call(slow, Some(100), 5000).await;
        assert_eq!(r.unwrap_err().code, "cancelled");
    }

    // ---- continuação (fase 14) ----

    fn talk(ticker: &str, asset_type: AssetType) -> Vec<ResearchResult> {
        let mut r = crate::db::history_repo::tests::exemplo(ticker, 0);
        r.dataset.asset.asset_type = asset_type;
        vec![r]
    }

    #[test]
    fn respostas_da_ia_em_continuacao() {
        let h = talk("MXRF11", AssetType::Fii);
        // (texto, resposta, código, tipo, buscas)
        let cases: [(&str, &str, &str, AssetType, &[SearchKind]); 7] = [
            ("e o rendimento?", r#"{"ativo":null,"opcoes":[],"tipo":"etf","buscas":["dados"]}"#, "MXRF11", AssetType::Fii, &[Data]),
            ("e a vale?", r#"{"ativo":"VALE3","buscas":["dados"]}"#, "VALE3", AssetType::Acao, &[Data]),
            ("e esse fundo?", r#"{"opcoes":["HGLG11","MXRF11"],"buscas":[]}"#, "MXRF11", AssetType::Fii, &[]),
            ("explique melhor", r#"{"buscas":[]}"#, "MXRF11", AssetType::Fii, &[]),
            ("e a vale?", r#"{"ativo":"VALE3","buscas":[]}"#, "VALE3", AssetType::Acao, &[Data]),
            ("Dividendos?", r#"{"buscas":["pergunta"]}"#, "MXRF11", AssetType::Fii, &[Data, Question]),
            ("ok", r#"{"buscas":[]}"#, "MXRF11", AssetType::Fii, &[]),
        ];
        for (text, reply, ticker, asset_type, searches) in cases {
            let r = request(from_reply(text, None, reply, 0, &h).unwrap().unwrap());
            assert_eq!((r.asset.ticker.as_str(), r.asset.asset_type), (ticker, asset_type), "{text} {reply}");
            assert_eq!(r.searches, searches, "{text} {reply}");
            assert_eq!((r.question.as_str(), r.query.as_str()), (text, text), "{reply}");
        }
    }

    #[test]
    fn ativo_da_resposta_em_continuacao() {
        let h = talk("MXRF11", AssetType::Fii);
        // (resposta, ativo ou opções esperadas; vazio é `asset_unknown`)
        let cases: [(&str, &[&str]); 12] = [
            (r#"{}"#, &["MXRF11"]),
            (r#"{"ativo":null,"opcoes":[]}"#, &["MXRF11"]),
            (r#"{"ativo":"","opcoes":[""]}"#, &["MXRF11"]),
            (r#"{"ativo":null,"opcoes":["HGLG11","MXRF11"]}"#, &["MXRF11"]),
            (r#"{"ativo":"mxrf11","opcoes":["HGLG11","KNRI11"]}"#, &["MXRF11"]),
            (r#"{"ativo":"PETR 4"}"#, &[]),
            (r#"{"ativo":null,"opcoes":["4PETR","PETR4$"]}"#, &[]),
            (r#"{"ativo":"ABCDEFGHIJKLM","opcoes":[]}"#, &[]),
            (r#"{"ativo":"VALE3"}"#, &["VALE3"]),
            (r#"{"ativo":"VALE3","opcoes":["MXRF11"]}"#, &["MXRF11", "VALE3"]),
            (r#"{"ativo":null,"opcoes":["PETR3","PETR4"]}"#, &["PETR3", "PETR4"]),
            (r#"{"ativo":null,"opcoes":["HGLG11"]}"#, &["HGLG11"]),
        ];
        for (reply, expected) in cases {
            let got = match from_reply("e esse?", None, reply, 0, &h).unwrap() {
                Ok(Resolution::Ready(r)) => vec![r.asset.ticker],
                Ok(Resolution::Options(o)) => o,
                Err(e) => {
                    assert_eq!(e.code, "asset_unknown", "{reply}");
                    vec![]
                }
            };
            assert_eq!(got, expected, "{reply}");
        }
    }

    #[test]
    fn consulta_so_em_continuacao() {
        let reply = r#"{"ativo":"PETR4","consulta":" dividendos de PETR4 em 2025 "}"#;
        let h = talk("PETR4", AssetType::Acao);
        let r = request(from_reply("e no ano passado?", None, reply, 0, &h).unwrap().unwrap());
        assert_eq!((r.question.as_str(), r.query.as_str()), ("e no ano passado?", "dividendos de PETR4 em 2025"));
        let r = request(from_reply("e no ano passado?", None, reply, 0, &[]).unwrap().unwrap());
        assert_eq!(r.query, "e no ano passado?");
    }

    #[test]
    fn sem_ia_em_continuacao() {
        let h = talk("MXRF11", AssetType::Fii);
        let r = request(fallback("ok", None, &h).unwrap());
        assert_eq!((r.asset.ticker.as_str(), r.asset.asset_type, r.question.as_str()), ("MXRF11", AssetType::Fii, "ok"));
        assert_eq!(r.searches, [Data, News, Question]);
        let r = request(fallback("e VALE3?", Some("VALE3".into()), &h).unwrap());
        assert_eq!(r.asset.ticker, "VALE3");
        // Um código sozinho continua sendo análise geral.
        let r = request(done(before_ai("petr4", None, &h)));
        assert_eq!((r.asset.ticker.as_str(), r.question.as_str()), ("PETR4", DEFAULT_QUESTION));
    }

    #[test]
    fn atualizar_dados() {
        assert_eq!(with_refresh(&[]), [Data, News]);
        assert_eq!(with_refresh(&[Question]), [Data, News, Question]);
    }
}
