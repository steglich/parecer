# Design

## Context

Motivação: ver `proposal.md`. Requisitos: ver `specs/`.

O que a fase 13 deixou no código:

- `research_asset(text, ticker, pdfPaths, forceRefresh, onEvent)`. `ticker` só vem preenchido quando o usuário escolheu uma opção.
- `src-tauri/src/interpret.rs`: regras puras, chamada à IA e reserva sem IA. A resposta da IA é um JSON com `ativo`, `opcoes`, `tipo` e `buscas`.
- Eventos `Understood { asset, searches }` e `Options { tickers }`, e `Dataset.searches: Option<Vec<SearchKind>>`, com os valores `Data`, `News` e `Question`.
- `ResearchStore` com `request`, `understood`, `options` e um só resultado. `RequestBubble` recebe `text`, `asset` e `searches`.

O que já existia:

- Tabela `analyses`, com uma linha por consulta e o `Dataset` inteiro em `dataset_json`. `PRAGMA user_version` está em 1.
- As fontes são numeradas de 1 a n em cada `Dataset`, e a análise cita esses números.
- O corpo enviado à IA só pode ter `model`, `stream` e `messages`, com uma mensagem `system` e uma `user`.

## Goals / Non-Goals

**Goals:**

- Cada resposta se sustenta sozinha: abrir, exibir e conferir uma resposta não depende das outras.

**Non-Goals:**

- Numeração única de fontes para toda a conversa.
- Limite de perguntas por conversa. O que limita o custo é o tamanho do contexto enviado.

## Decisions

### D65. Conversa como coluna em `analyses`

A migração 2 acrescenta `conversation_id INTEGER`, preenche as linhas existentes com o próprio `id` e cria um índice. A migração roda em uma transação junto com `user_version = 2`. O identificador da conversa é o `id` da primeira consulta. Na primeira, `insert` grava e atualiza a coluna na mesma transação.

Alternativa descartada: uma tabela `conversations`. Ela só guardaria dados que já saem das linhas.

`ResearchResult` ganha `conversation_id: Option<i64>`, nulo quando a gravação da primeira resposta falha. Se falhar a gravação de uma continuação, a conversa segue, mas essa resposta não entra no contexto das próximas.

### D66. O núcleo monta o contexto

`research_asset` ganha `conversationId`, opcional. O núcleo lê as respostas anteriores do banco; a interface não envia textos nem fontes de volta. Uma conversa que não existe mais devolve `conversation_not_found`, "Esta conversa não está mais no histórico. Comece uma nova pesquisa."

### D67. Interpretação com contexto

Em uma continuação, a mensagem de interpretação traz também: o ativo e o tipo atuais, as 5 perguntas anteriores só com o texto do usuário, os primeiros 1.000 caracteres da última resposta, e os tipos de fonte disponíveis com a data de coleta mais antiga de cada um. O JSON ganha `consulta`, o texto completo para a busca da pergunta. Sem `consulta`, usar o texto do usuário.

As regras da fase 13 mudam só nisto:

- `ativo` nulo e `opcoes` vazias, sem código no texto, significam o ativo da conversa. O código digitado e o ativo escolhido pelo usuário continuam prevalecendo.
- Se `ativo` for nulo e o ativo da conversa estiver entre as `opcoes`, ele é escolhido sem perguntar.
- Se a IA indicar só códigos inválidos, vale o erro `asset_unknown`: o ativo da conversa não substitui um ativo citado que não foi reconhecido.
- Com o mesmo ativo, o tipo da conversa é mantido, para não invalidar o cache.
- Com o mesmo ativo, `buscas` vazia é aceita mesmo sem PDF. Com outro ativo, valem as regras da primeira consulta.
- Palavra única só é análise geral se for um código. "Dividendos?" é uma pergunta.
- "Atualizar dados" marcado inclui sempre as buscas de dados e de notícias.
- Na reserva sem IA, sem código da B3 no texto, usar o ativo da conversa. A regra do código do exterior não vale em continuações: "ok" não é um ativo.

### D68. Fontes reaproveitadas

Se o ativo for o mesmo, `run` parte das fontes da última resposta gravada, e só dela, pois cada resposta já carrega as anteriores. Depois, por tipo:

- Busca de dados feita com resultado: sai toda fonte `Web` reaproveitada.
- Busca de notícias feita com resultado: sai toda fonte `News` reaproveitada.
- Busca da pergunta: acrescenta, sem retirar nada.
- PDFs anexados agora: acrescentam. Um arquivo com o mesmo nome substitui o anterior.

Nos dois primeiros casos só saem as fontes coletadas antes das que entram. Quando os dados vêm do cache sem busca nova, as fontes da pergunta anterior, coletadas depois deles, continuam. Um cache vencido, usado porque a busca falhou, não retira nada.

Retirar só depois do resultado mantém as fontes antigas quando a busca falha. Misturar cotações antigas e novas faria a IA apontar divergências falsas, por isso a troca é por tipo.

A ordem é: novas (dados, pergunta, notícias, PDFs) e depois as reaproveitadas, sem endereço repetido, numeradas de novo a partir de 1. O limite de 30 corta as reaproveitadas `Web` e `News` com a coleta mais antiga. PDFs são identificados pelo nome, que já é o `url` deles.

`from_cache` fica verdadeiro quando nenhuma busca foi feita na rede e há fontes do cache ou reaproveitadas da web. `stale` considera só as buscas desta consulta. `oldest_collected_at` já cobre as fontes reaproveitadas.

### D69. Conversa no prompt da análise

`build_messages` recebe as respostas anteriores e as escreve em um bloco `## Conversa anterior`, antes da pergunta, dentro da mensagem `user`. Só entram respostas com texto, inclusive parciais. As citações `[n]` são retiradas, porque os números mudam de uma resposta para outra. Cada resposta é cortada em 4.000 caracteres com a marca "[texto cortado]".

`SYSTEM` ganha duas regras: usar a conversa só para entender a pergunta, sem tratá-la como fonte; e, em continuações, responder direto ao que foi perguntado, sem repetir a análise geral.

Alternativa descartada: mensagens com o papel `assistant`. A IA tenderia a tratar as respostas antigas como fatos já verificados, e o contrato de duas mensagens teria de mudar.

### D70. Histórico por conversa

- `list_history` devolve um item por conversa: `id` da conversa, ativo, tipo, situação e data da última resposta, texto da primeira pergunta e `turns`, a quantidade de perguntas. A ordem é pela última resposta. O limite conta conversas.
- `get_history_item` dá lugar a `get_conversation(id)`, que devolve `Vec<ResearchResult>` em ordem de criação.
- A rota `/historico/:id` passa a usar o id da conversa, que para pesquisas antigas é o mesmo de antes.

### D71. Estado na interface

`ResearchStore` passa a ter `turns`, uma lista de `{ request, understood, dataset, analysisText, result, error }`, e `conversationId`. A consulta em andamento é o último item. Ganha `reset()`, usado por "Nova pesquisa" e depois da limpeza dos dados, e `load(turns)`, usado por "Continuar conversa".

Se a consulta terminar sem `dataset`, por erro ou cancelamento, o item sai da lista e o pedido volta ao formulário. A mensagem do erro ou as opções de ativo ficam no fim da conversa até o próximo envio. Para isso, o texto e os anexos do formulário passam a morar no store, o que também os preserva na troca de tela. Se o usuário já tiver digitado algo durante a coleta não há conflito: o campo fica desabilitado até o fim.

O formulário é limpo quando chega o evento `Data`.

Um envio com `conversationId` nulo, porque a primeira resposta não foi gravada, esvazia `turns` e começa outra conversa.

O botão de limpar o cache e o histórico, nas Configurações, fica desabilitado durante uma consulta. Sem isso, a consulta em andamento gravaria uma resposta em uma conversa já apagada.

### D72. Tela da conversa

Criar `src/app/shared/conversation-view/`, com a lista de balões e resultados, usada na Pesquisa e no detalhe do Histórico. Cada resultado tem o botão "Ver referências", mostrado só quando a conversa tem mais de uma pergunta, já contando a que está em andamento. Se aparecesse só com a segunda resposta, empurraria para baixo o balão que acabou de ir ao topo. Ele troca as fontes do painel e o abre, sem alterar a preferência gravada. O painel mostra "Pergunta 2 de 3" sob o título quando há mais de uma.

Ao enviar, a tela rola até o novo balão ficar no topo da área visível, e depois não rola sozinha, como hoje. Só o último resultado fica em região `aria-live`.

"Nova pesquisa" fica no cabeçalho da Pesquisa e "Continuar conversa", no do detalhe do Histórico. Com uma conversa na tela, o exemplo do campo passa a ser "Continue perguntando sobre PETR4".

## Risks / Trade-offs

- [Perguntas de continuação enviam mais texto e custam mais] → Limites de 30 fontes, 5 respostas e 4.000 caracteres por resposta. O erro de conteúdo grande demais já tem mensagem própria.
- [Uma resposta errada contamina as seguintes] → A conversa entra como contexto, e os fatos precisam vir das fontes numeradas.
- [A IA responde com dados velhos em uma conversa retomada] → A interpretação recebe as datas de coleta, e o resultado mostra o selo e a data das fontes.
- [O banco cresce, pois cada resposta guarda suas fontes] → São no máximo 30 trechos por resposta, e o usuário já pode limpar o histórico. PDFs longos são o pior caso.

## Migration Plan

A migração roda ao abrir o aplicativo e não apaga dados. Uma versão anterior do aplicativo continua lendo o banco migrado, porque a coluna nova aceita nulo e ela só migra bancos abaixo da versão 1. As linhas que ela gravar ficam com `conversation_id` nulo, então as consultas usam `COALESCE(conversation_id, id)`.
