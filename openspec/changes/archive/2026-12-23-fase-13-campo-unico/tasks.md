# Tasks

> **Regras para quem implementa**
>
> 1. Pré-requisito: fase 12 implementada. Confirme que `src/app/shared/request-bubble/` existe.
> 2. Faça as tarefas na ordem e leia `design.md` (D57 a D64) antes de começar.
> 3. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 4. Não acrescente campos ao corpo enviado ao provedor de IA nem registre o texto do pedido no log.

## 1. Interpretação no núcleo

- [x] 1.1 Criar as regras puras de D57, D59 e D60 em `src-tauri/src/interpret.rs`. Verificar: testes de tabela cobrem código sozinho, minúsculas, sufixo 11, dois códigos, "maio26", JSON cercado por crases, JSON ilegível, código inválido, código do texto contra o da IA, tipo desconhecido, buscas ausentes, vazias com e sem PDF, e AAPL e "Petrobras" sem IA.
- [x] 1.2 Criar o prompt e a chamada de D58. Verificar: testes com servidor simulado cobrem resposta válida, erro 500, limite de tempo e cancelamento, e confirmam que o corpo só tem `model`, `stream` e `messages` e não traz o texto dos PDFs.

## 2. Consulta

- [x] 2.1 Mudar `models.rs`, `ResearchInput` e o comando `research_asset` conforme D61, e chamar a interpretação no início de `run`. Verificar: testes cobrem a ordem dos eventos com e sem a chamada de interpretação, `asset_ambiguous` com opções e sem gravação no histórico, `asset_unknown` sem requisições de busca e o ativo escolhido pelo usuário.
- [x] 2.2 Coletar só as buscas escolhidas e informar as dispensadas no prompt, conforme D62. Verificar: testes cobrem cada busca dispensada sem requisição e sem lacuna, só PDF sem chave da Tavily, "Atualizar dados" e a linha do prompt.
- [x] 2.3 Garantir a leitura do histórico antigo. Verificar: um teste abre um `dataset_json` sem `searches`, e os testes existentes de cache, PDFs e cancelamento passam, adaptados só aos novos parâmetros.

## 3. Interface

- [x] 3.1 Atualizar `core/models.ts`, `backend.ts` e `ResearchStore` conforme D61 e D64. Verificar: testes cobrem os argumentos enviados ao comando, os eventos `understood` e `options`, e a escolha de uma opção com o formulário já alterado.
- [x] 3.2 Trocar o formulário conforme D63. Verificar: testes cobrem campo vazio, Enter, Shift+Enter, composição de acentos, campos desabilitados durante a consulta e a regra dos anexos depois de resultado, cancelamento e ativo não identificado.
- [x] 3.3 Atualizar o balão na Pesquisa e no detalhe do Histórico, mostrar as opções e a nova orientação, conforme D64. Verificar: testes cobrem uma, duas e três buscas, pesquisa antiga sem buscas, texto com `<b>x</b>` exibido literalmente e botões de opção acionados pelo teclado.

## 4. Fechamento da fase

- [x] 4.1 No build de release, com chaves reais, enviar: "PETR4", "BOVA11", "como estão os dividendos do MXRF11?", "por que PETR4 caiu hoje?", "dividendos da Petrobras", "o que é dividend yield?" e "resuma este relatório do MXRF11" com um PDF. Verificar: ativo, tipo e buscas coerentes em cada caso, e os desvios relatados ao usuário.
- [x] 4.2 Conferir a tela em 1280x760 e em 800x560 com 5 PDFs anexados. Verificar: botão e etapa sempre visíveis e nenhuma rolagem horizontal na janela.
- [x] 4.3 Rodar `cargo test` em `src-tauri/`, `npm test -- --watch=false`, `npm run build` e `openspec validate fase-13-campo-unico --strict`. Verificar: os quatro terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` antes de começar a fase 14.
