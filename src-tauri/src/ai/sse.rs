//! Leitor incremental de Server-Sent Events do streaming de chat completions.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SseItem {
    Delta(String),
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
            let mut line: Vec<u8> = self.buffer.drain(..=pos).collect();
            line.pop(); // '\n'
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            let line = String::from_utf8_lossy(&line);
            if line.is_empty() || line.starts_with(':') {
                continue;
            }
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data == "[DONE]" {
                items.push(SseItem::Done);
                break;
            }
            let Ok(value) = serde_json::from_str::<serde_json::Value>(data) else {
                continue;
            };
            if let Some(text) = value["choices"][0]["delta"]["content"].as_str() {
                if !text.is_empty() {
                    items.push(SseItem::Delta(text.to_string()));
                }
            }
        }
        items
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
}
