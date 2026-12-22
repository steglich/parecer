# Proposal

## Why

O formulário ocupa o topo da tela de Pesquisa e empurra o resultado para baixo. Na referência, a área central funciona como uma conversa: a pergunta e a resposta ocupam o espaço principal, e a entrada fica sempre à mão no rodapé.

## What Changes

- Fixar o formulário de pesquisa em um painel no rodapé da tela, com os mesmos campos e regras de hoje.
- Mostrar o pedido do usuário em um balão laranja acima do resultado, na Pesquisa e nas pesquisas abertas do histórico.
- Mostrar o resultado em um bloco creme abaixo do balão.
- Mostrar a etapa em andamento logo acima do formulário, sempre visível.
- Mostrar uma orientação curta quando ainda não há resultado.

Cada consulta continua independente: uma nova pesquisa substitui o resultado na tela, e a anterior fica no histórico. A IA não recebe as perguntas anteriores.

Fora do escopo: conversa com várias perguntas sobre o mesmo resultado, que exige mudar o núcleo, o prompt e o banco; entrada por voz; escolha de modelo no formulário.

**Entrega ao fim da fase:** a tela de Pesquisa segue a organização da referência, com a entrada no rodapé e o resultado no centro.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `asset-research`: posição do formulário, pedido exibido com o resultado, etapa sempre visível e tela sem resultado.

## Impact

- **Pré-requisito**: fase 11 implementada.
- **Código**: `src/app/features/research/`, `src/app/features/history/history-detail/`, `src/app/shared/` e `src/app/core/research-store.ts`. Nenhuma mudança no núcleo.
- **Dependências**: nenhuma nova.
