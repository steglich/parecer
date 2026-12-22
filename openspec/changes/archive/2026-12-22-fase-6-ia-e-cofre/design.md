# Design

## Context

Motivação: ver `proposal.md`. Requisitos: ver `specs/`.

- `ai/client.rs` envia `temperature: 0.2` em `stream_analysis` e `max_tokens: 5` em `test_connection`. Pela documentação da OpenAI, `max_tokens` é recusado por modelos de raciocínio e `temperature` fora do padrão pode ser recusada. Isso não foi testado com chave real; a fase 7 testa.
- `ai/sse.rs` só entende `delta.content` e `[DONE]`. `finish_reason`, eventos `error` e uma última linha sem `\n` são perdidos.
- `vault_available` começa verdadeiro e só muda quando uma gravação falha.
- A interface já mostra a mensagem do erro junto de "Análise incompleta" (`result-view.html`) e já mostra o aviso do cofre quando `vaultAvailable` é falso (`settings.html`). O trabalho é quase todo no núcleo.

## Goals / Non-Goals

**Goals:**

- Uma só regra para decidir se a análise está completa.
- Nenhum texto livre do provedor na tela ou no log, porque ele pode repetir parte da chave.

**Non-Goals:**

- Repetir a chamada com outros parâmetros quando o provedor recusar.
- Tratar respostas de provedores fora do padrão chat completions.

## Decisions

### D23. Não enviar parâmetros de geração

O corpo da análise fica com `model`, `stream` e `messages`. O teste de conexão usa os mesmos campos, com `stream: false`. Sem `max_tokens`, a resposta ao "ping" pode ser um pouco mais longa; o limite de 20 segundos continua.

Alternativas descartadas: repetir sem o campo quando vier 400 (dobra as chamadas e depende do texto do erro) e oferecer os campos nas Configurações (o usuário teria de saber o que cada modelo aceita).

### D24. Leitura do fluxo

`SseItem` passa a ter `Delta(String)`, `Finish(String)`, `Error` e `Done`. Para cada `data:` com JSON válido:

1. Se houver `error` não nulo na raiz, gere `Error`.
2. Se `choices[0].delta.content` tiver texto, gere `Delta`.
3. Se `choices[0].finish_reason` for texto, gere `Finish`, depois do `Delta` da mesma linha.

Acrescente `finish(&mut self) -> Vec<SseItem>`, que processa o que restou no buffer como última linha. O cliente a chama quando o fluxo acaba.

### D25. Quando a análise está completa

O cliente guarda o último `finish_reason`. Ao sair do laço, aplica a primeira regra que servir:

| Situação | Código | Resultado |
| --- | --- | --- |
| `Error` recebido | `ai_stream_error` | erro |
| motivo `length` | `ai_truncated` | erro |
| motivo `content_filter` | `ai_filtered` | erro |
| `[DONE]` ou motivo `stop`, com texto | nenhum | sucesso |
| `[DONE]` ou motivo `stop`, sem texto | `ai_bad_response` | erro |
| fluxo acabou sem sinal, com texto | `ai_incomplete` | erro |
| fluxo acabou sem sinal, sem texto | `ai_bad_response` | erro |

As mensagens estão na spec `ai-analysis`. Um motivo desconhecido não conta como sinal de fim: vale o que vier depois (`[DONE]` ou o fim do fluxo). Se a rede cair ou o tempo esgotar depois do motivo `stop`, a análise é completa, porque o texto já terminou.

`research.rs` não muda: erro com texto já vira `Partial`, e sem texto vira `Failed`.

Alternativa descartada: exigir `[DONE]` sempre. Provedores compatíveis que omitem essa linha mas enviam `finish_reason` apareceriam sempre como incompletos.

### D26. Erros HTTP do provedor

`status_error` passa a receber o status e o código de erro. Só para status 400, o cliente lê o corpo, com limite de 5 segundos e 64 KB, e extrai `error.code`. O código só é usado se tiver de 1 a 60 caracteres, todos `a-z` ou `_`. Uma chave de API contém dígitos ou outros símbolos, então não passa nesse filtro. O log registra status e código filtrado, nunca o corpo.

| Status | Código do app |
| --- | --- |
| 400 com `context_length_exceeded`, ou 413 | `ai_too_large` |
| 400, demais casos | `ai_rejected` |
| 402 | `ai_no_credit` |

Os outros status não mudam. A leitura do corpo respeita o cancelamento da consulta.

### D27. Estado do cofre

`secrets::get` e `secrets::set` atualizam `vault_available` a cada acesso: verdadeiro se o cofre respondeu (inclusive com "chave não existe"), falso se deu erro. `commands::settings::view` já consulta as duas chaves antes de ler o sinal, então abrir a tela basta para detectar a falta do cofre. Mantenha essa ordem e registre-a em um comentário.

`secrets::delete`, com o cofre em erro, devolve `Ok` só se havia uma chave na memória da sessão; caso contrário, devolve `vault_error`. A regra atual, baseada em `vault_available`, passaria a esconder uma chave que ficou em um cofre bloqueado.

`secrets::set` aplica `trim` e recusa o vazio com o código `empty_secret`.

Na tela, os avisos de erro ganham `role="alert"` e os de sucesso `role="status"`.

## Risks / Trade-offs

- [Sem `temperature`, o texto varia mais] → Aceito. O prompt continua limitando a IA às fontes.
- [Um provedor que omite `[DONE]` e `finish_reason` mostraria sempre "Análise incompleta"] → O texto continua visível. É melhor avisar a mais do que esconder um corte.
- [Modelos de raciocínio podem ficar em silêncio antes do primeiro trecho e passar dos 60 segundos] → O README orienta a aumentar o tempo limite, que vai até 600 segundos.
- [Um cofre bloqueado aparece como indisponível] → O efeito para o usuário é o mesmo: o app não consegue ler a chave.
