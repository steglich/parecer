# Proposal

## Why

Depois de ler uma análise, o usuário quer aprofundar: "e os dividendos?", "por que caiu?". Hoje cada consulta é independente: ele precisa repetir o ativo, a resposta anterior some da tela e a IA não sabe do que se falava.

## What Changes

- Continuar o assunto no mesmo campo: a nova pergunta entra na conversa atual, abaixo das anteriores.
- Interpretar a pergunta com o contexto da conversa, sem exigir que o ativo seja repetido.
- Reaproveitar as fontes já coletadas e buscar na web só o que faltar.
- Enviar à IA as perguntas e respostas anteriores, como contexto e não como fonte.
- Acrescentar o botão "Nova pesquisa", que começa uma conversa vazia.
- Agrupar o histórico e o bloco "Recentes" por conversa, e permitir continuar uma conversa gravada.
- Limpar o campo depois do envio, como em uma conversa.

Fora do escopo: comparar ativos na mesma resposta; editar ou refazer uma pergunta anterior; apagar uma conversa isolada; dar nome às conversas; resumir conversas longas com a IA.

**Entrega ao fim da fase:** o usuário pesquisa `PETR4`, pergunta "e os dividendos?" e recebe a resposta sobre PETR4 na mesma tela, com novas buscas só se forem necessárias.

## Capabilities

### New Capabilities

- `research-conversation`: continuação de uma pesquisa em várias perguntas, com contexto e fontes reaproveitadas.

### Modified Capabilities

- `asset-research`: campo limpo após o envio, anexos, balões e painel de referências com várias respostas.
- `ai-analysis`: o prompt inclui a conversa anterior.
- `research-cache`: histórico agrupado por conversa e reaproveitamento das fontes dentro dela.
- `app-shell`: "Recentes" mostra conversas.

## Impact

- **Pré-requisito**: fase 13 implementada e arquivada. Os requisitos modificados partem do texto dela.
- **Núcleo**: `src-tauri/src/research.rs`, `interpret.rs`, `ai/`, `models.rs`, `commands/` e `db/`.
- **Interface**: `src/app/features/research/`, `src/app/features/history/`, `src/app/shared/` e `src/app/core/`.
- **Banco**: migração para a versão 2, que transforma cada pesquisa existente em uma conversa de uma pergunta.
- **Custo de uso**: cada pergunta de continuação envia mais texto à IA que uma consulta isolada.
- **Dependências**: nenhuma nova.
