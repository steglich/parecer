//! Leitor incremental de Server-Sent Events do streaming de chat completions.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SseItem {
    Delta(String),
    /// `finish_reason` informado pelo provedor.
    Finish(String),
    /// Evento com o campo `error`; o texto do provedor não é guardado.
    Error,
    Done,
}

#[derive(Debug, Default)]
pub struct SseParser {
    buffer: Vec<u8>,
}

impl SseParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Acrescenta um pedaço recebido e devolve os itens completos encontrados.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<SseItem> {
        self.buffer.extend_from_slice(chunk);
        let mut items = Vec::new();
        while let Some(pos) = self.buffer.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = self.buffer.drain(..=pos).collect();
            Self::parse_line(&line[..pos], &mut items);
            if items.last() == Some(&SseItem::Done) {
                break;
            }
        }
        items
    }

    /// Fim do fluxo: trata o que sobrou no buffer como a última linha.
    pub fn finish(&mut self) -> Vec<SseItem> {
        let mut items = Vec::new();
        Self::parse_line(&std::mem::take(&mut self.buffer), &mut items);
        items
    }

    fn parse_line(line: &[u8], items: &mut Vec<SseItem>) {
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let line = String::from_utf8_lossy(line);
        let Some(data) = line.strip_prefix("data:") else {
            return;
        };
        let data = data.trim();
        if data == "[DONE]" {
            items.push(SseItem::Done);
            return;
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(data) else {
            return;
        };
        if !value["error"].is_null() {
            items.push(SseItem::Error);
            return;
        }
        let choice = &value["choices"][0];
        if let Some(text) = choice["delta"]["content"].as_str() {
            if !text.is_empty() {
                items.push(SseItem::Delta(text.to_string()));
            }
        }
        if let Some(reason) = choice["finish_reason"].as_str() {
            items.push(SseItem::Finish(reason.to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linha(t: &str) -> String {
        format!("data: {{\"choices\":[{{\"delta\":{{\"content\":\"{t}\"}}}}]}}\n\n")
    }

    #[test]
    fn duas_linhas_num_pedaco() {
        let mut p = SseParser::new();
        let chunk = format!("{}{}", linha("Olá"), linha(" mundo"));
        assert_eq!(
            p.push(chunk.as_bytes()),
            vec![SseItem::Delta("Olá".into()), SseItem::Delta(" mundo".into())]
        );
    }

    #[test]
    fn linha_partida() {
        let mut p = SseParser::new();
        let l = linha("abc");
        let (a, b) = l.split_at(10);
        assert!(p.push(a.as_bytes()).is_empty());
        assert_eq!(p.push(b.as_bytes()), vec![SseItem::Delta("abc".into())]);
    }

    #[test]
    fn acento_partido() {
        let mut p = SseParser::new();
        let l = linha("ação");
        let bytes = l.as_bytes();
        let corte = l.find('ç').unwrap() + 1; // no meio dos 2 bytes do 'ç'
        assert!(p.push(&bytes[..corte]).is_empty());
        assert_eq!(p.push(&bytes[corte..]), vec![SseItem::Delta("ação".into())]);
    }

    #[test]
    fn done() {
        let mut p = SseParser::new();
        assert_eq!(p.push(b"data: [DONE]\n\n"), vec![SseItem::Done]);
    }

    #[test]
    fn ignora_comentario_evento_e_json_invalido() {
        let mut p = SseParser::new();
        assert!(p.push(b": keep-alive\nevent: message\ndata: {invalido\nid: 3\n\n").is_empty());
    }

    #[test]
    fn crlf() {
        let mut p = SseParser::new();
        let chunk = linha("x").replace('\n', "\r\n") + "data: [DONE]\r\n";
        assert_eq!(p.push(chunk.as_bytes()), vec![SseItem::Delta("x".into()), SseItem::Done]);
    }

    #[test]
    fn texto_e_motivo_na_mesma_linha() {
        let mut p = SseParser::new();
        assert_eq!(
            p.push(b"data: {\"choices\":[{\"delta\":{\"content\":\"fim\"},\"finish_reason\":\"stop\"}]}\n"),
            vec![SseItem::Delta("fim".into()), SseItem::Finish("stop".into())]
        );
    }

    #[test]
    fn evento_de_erro() {
        let mut p = SseParser::new();
        assert_eq!(p.push(b"data: {\"error\":{\"message\":\"x\"}}\n"), vec![SseItem::Error]);
        assert_eq!(p.push(b"data: {\"error\":\"x\"}\n"), vec![SseItem::Error]);
        assert_eq!(
            p.push(b"data: {\"error\":null,\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n"),
            vec![SseItem::Delta("a".into())]
        );
    }

    #[test]
    fn ultima_linha_sem_quebra() {
        for fim in ["", "\r"] {
            let mut p = SseParser::new();
            let l = linha("z").trim_end().to_string() + fim;
            assert!(p.push(l.as_bytes()).is_empty());
            assert_eq!(p.finish(), vec![SseItem::Delta("z".into())]);
            assert!(p.finish().is_empty());
        }
    }
}
