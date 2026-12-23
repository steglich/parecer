//! Transforma o texto do usuário em ativo, tipo e buscas (design D57 a D60).
//! O texto do pedido nunca vai para o log nem para mensagens de erro.

use std::time::Duration;

use chrono::Utc;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::ai;
use crate::collector::ticker;
use crate::error::AppError;
use crate::models::{AssetInfo, AssetType, SearchKind, Settings};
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

fn ready(text: &str, ticker: String, ai_type: Option<AssetType>, searches: Vec<SearchKind>) -> Resolution {
    let detected = ticker::detect_type(&ticker);
    let format_tells = ticker::is_b3(&ticker) && detected != AssetType::Outro;
    let asset_type = ai_type.filter(|_| !format_tells).unwrap_or(detected);
    // Uma só palavra é análise geral.
    let (searches, question) = if text.contains(char::is_whitespace) {
        (searches, text.to_string())
    } else {
        (vec![SearchKind::Data, SearchKind::News], DEFAULT_QUESTION.to_string())
    };
    let asset = AssetInfo { ticker, asset_type, type_from_user: false };
    Resolution::Ready(Request { asset, searches, question })
}

/// Regras que valem antes da IA (D57). `text` já passou por `clean_text`, `chosen` por `ticker::normalize`.
pub fn before_ai(text: &str, chosen: Option<String>) -> Step {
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
            Step::Done(ready(text, ticker, None, vec![]))
        }
        (_, known) => Step::AskAi(known),
    }
}

fn searches_from(value: &Value, pdf_count: usize) -> Vec<SearchKind> {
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
) -> Option<Result<Resolution, AppError>> {
    let json = reply.get(reply.find('{')?..=reply.rfind('}')?)?;
    let v: Value = serde_json::from_str(json).ok()?;
    let ticker = match known {
        Some(t) => t.to_string(),
        None => {
            let mut found = Vec::new();
            for item in v["opcoes"].as_array().into_iter().flatten().chain([&v["ativo"]]) {
                if let Some(t) = item.as_str().and_then(|s| ticker::normalize(s).ok()) {
                    push_unique(&mut found, t);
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
    Some(Ok(ready(text, ticker, ai_type, searches_from(&v["buscas"], pdf_count))))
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
pub fn fallback(text: &str, known: Option<String>) -> Result<Resolution, AppError> {
    let ticker = known.or_else(|| foreign_code(text)).ok_or_else(|| {
        AppError::new(
            "asset_unknown",
            "Não foi possível identificar o ativo sem a IA. Inclua o código no texto, como PETR4.",
        )
    })?;
    Ok(ready(text, ticker, None, ALL.to_vec()))
}

/// Chamada de D58. `Ok(None)` quando falhou e vale a reserva; `Err` só no cancelamento.
pub async fn ask_ai(
    http: &reqwest::Client,
    settings: &Settings,
    api_key: &str,
    text: &str,
    pdf_count: usize,
    cancel: &CancellationToken,
    limit: Duration,
) -> Result<Option<String>, AppError> {
    let (system, user) = ai::interpret_prompt::build_messages(text, pdf_count, Utc::now());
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
            let r = request(done(before_ai(text, None)));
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
            assert_eq!(asked(before_ai(text, None)).as_deref(), known, "{text}");
        }
        // O escolhido vale mais que os dois códigos do texto.
        assert_eq!(asked(before_ai("PETR4 ou VALE3?", Some("VALE3".into()))).as_deref(), Some("VALE3"));
    }

    #[test]
    fn dois_codigos_e_no_maximo_cinco() {
        for (text, expected) in [
            ("PETR4 ou vale3? petr4", vec!["PETR4", "VALE3"]),
            ("AAAA3 BBBB3 CCCC3 DDDD3 EEEE3 FFFF3", vec!["AAAA3", "BBBB3", "CCCC3", "DDDD3", "EEEE3"]),
        ] {
            match done(before_ai(text, None)) {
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
            let r = request(from_reply(q, known, reply, pdfs).unwrap().unwrap());
            assert_eq!(r.asset.ticker, ticker, "{reply}");
            assert_eq!(r.asset.asset_type, asset_type, "{reply}");
            assert_eq!(r.searches, searches, "{reply}");
            assert_eq!(r.question, q);
        }
    }

    #[test]
    fn resposta_sem_ativo_com_opcoes_ou_ilegivel() {
        for reply in [r#"{"ativo":null,"opcoes":[]}"#, r#"{"ativo":"ABCDEFGHIJKLM"}"#] {
            let e = from_reply("o que é yield?", None, reply, 0).unwrap().unwrap_err();
            assert_eq!(e.code, "asset_unknown");
            assert_eq!(e.message, "Não identifiquei o ativo. Inclua o código ou o nome, como PETR4 ou Maxi Renda.");
        }
        match from_reply("a Petrobras", None, r#"{"ativo":null,"opcoes":["PETR3","PETR4"]}"#, 0).unwrap().unwrap() {
            Resolution::Options(o) => assert_eq!(o, ["PETR3", "PETR4"]),
            r => panic!("{r:?}"),
        }
        for reply in ["não sei", "} {", "{ativo: PETR4}", ""] {
            assert!(from_reply("q", None, reply, 0).is_none(), "{reply}");
        }
    }

    #[test]
    fn reserva_sem_ia() {
        for (text, ticker) in [("aapl", "AAPL"), ("brk.b", "BRK.B")] {
            let r = request(fallback(text, None).unwrap());
            assert_eq!((r.asset.ticker.as_str(), r.asset.asset_type), (ticker, AssetType::Acao));
            assert_eq!(r.searches, [Data, News]);
        }
        let r = request(fallback("como vai PETR4?", Some("PETR4".into())).unwrap());
        assert_eq!(r.searches, [Data, News, Question]);
        assert_eq!(r.question, "como vai PETR4?");
        for text in ["Petrobras", "dividendos da Petrobras", "maio26"] {
            let e = fallback(text, None).unwrap_err();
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
            ask_ai(&http, &settings, "k", "resuma o MXRF11", 2, &cancel, Duration::from_millis(limit_ms)),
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
}
