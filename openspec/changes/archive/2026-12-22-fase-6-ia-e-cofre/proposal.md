# Proposal

## Why

Com o provedor padrão, modelos que recusam `temperature` ou `max_tokens` devem falhar, e o app esconde o motivo. Uma resposta cortada ou interrompida por erro aparece como análise completa. No WSL2 sem serviço de cofre, as chaves somem ao fechar o app e o aviso só aparece depois de gravar uma chave.

## What Changes

- Deixar de enviar `temperature` na análise e `max_tokens` no teste de conexão.
- Traduzir os erros 400, 402 e 413 em mensagens próprias, sem expor o texto do provedor.
- Marcar como "Análise incompleta" toda resposta sem sinal de fim normal, cortada por limite, interrompida pelo filtro de conteúdo ou por erro no meio.
- Avisar que o cofre está indisponível ao abrir as Configurações.
- Limpar espaços das chaves coladas e dar mensagem própria para chave vazia.
- Não dizer que uma chave foi removida quando o cofre não respondeu.

Esta fase também resolve um conflito: a spec atual trata queda de conexão como análise incompleta, mas o design da fase 2 aceita como completo um texto que termina sem `[DONE]`.

Fora do escopo: escolha de parâmetros de geração na interface, corte automático do conteúdo enviado à IA e instalação de um serviço de cofre.

**Entrega ao fim da fase:** o app funciona com modelos que recusam parâmetros de geração, diz quando a análise está incompleta e avisa sobre o cofre logo ao abrir as Configurações.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `ai-analysis`: corpo da requisição, sinal de fim da análise e mensagens de erro do provedor.
- `settings-secrets`: aviso de cofre indisponível na abertura da tela, remoção sem cofre e validação da chave digitada.

## Impact

- **Pré-requisito**: fase 5 implementada (o trait `Vault` permite testar o cofre sem tocar no real).
- **Código**: `src-tauri/src/ai/client.rs`, `src-tauri/src/ai/sse.rs`, `src-tauri/src/secrets.rs`, `src/app/features/settings/`.
- **Documentos**: `README.md`.
- **Efeito visível**: sem `temperature: 0.2`, cada modelo usa seu valor padrão, e o texto pode variar mais entre consultas iguais.
