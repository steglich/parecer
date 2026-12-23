# Proposal

## Why

Para pesquisar, o usuário precisa saber o código do ativo e, para FIIs e ETFs, escolher o tipo: no modo automático, `MXRF11` e `BOVA11` viram "Outro" e a busca sai menos específica. Além disso, a busca de notícias é sempre feita, mesmo quando a pergunta não precisa dela.

## What Changes

- Trocar os campos "Código do ativo", "Tipo" e "Pergunta" por um único campo de texto livre.
- Interpretar o pedido antes da coleta: a IA identifica o ativo, o tipo e as buscas necessárias (dados, notícias e busca da pergunta).
- Dispensar a chamada de interpretação quando o texto for só um código cujo tipo o formato já revela, como `PETR4`.
- Perguntar ao usuário qual é o ativo quando houver mais de uma opção, com botões para escolher.
- Mostrar no balão do pedido o que foi entendido, como "PETR4 · Ação · dados e notícias".
- Sem IA configurada, ou se a interpretação falhar, procurar um código no texto e fazer todas as buscas.
- Manter "Atualizar dados" e "Anexar PDF" como estão.

Cada consulta continua independente e trata de um só ativo.

Fora do escopo: continuar o assunto em uma nova pergunta (fase 14); comparar ativos na mesma consulta; perguntas sem ativo, como "o que é P/VP?".

**Entrega ao fim da fase:** o usuário escreve "como estão os dividendos do MXRF11?" em um só campo e recebe a análise, com o tipo certo e só com as buscas necessárias.

## Capabilities

### New Capabilities

- `request-interpretation`: transforma o texto livre do usuário em ativo, tipo e buscas a fazer.

### Modified Capabilities

- `asset-research`: formulário com um campo, ordem das etapas, nova etapa de progresso, balão e orientação.
- `data-collection`: validação do código, identificação do tipo e buscas feitas só quando necessárias.
- `ai-analysis`: o prompt da análise informa as buscas que não foram feitas.
- `research-cache`: "Atualizar dados" vale para as buscas escolhidas.

## Impact

- **Pré-requisito**: fase 12 implementada.
- **Núcleo**: `src-tauri/src/research.rs`, `models.rs`, `commands/research.rs`, `ai/` e `collector/ticker.rs`. O comando `research_asset` muda de parâmetros.
- **Interface**: `src/app/features/research/`, `src/app/features/history/history-detail/`, `src/app/shared/request-bubble/` e `src/app/core/`.
- **Banco**: nenhuma migração. Pesquisas antigas continuam abrindo.
- **Custo de uso**: uma chamada curta a mais à IA na maioria das consultas.
- **Dependências**: nenhuma nova.
