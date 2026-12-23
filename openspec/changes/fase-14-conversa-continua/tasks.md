# Tasks

> **Regras para quem implementa**
>
> 1. Pré-requisito: fase 13 implementada e arquivada. Confirme que `src-tauri/src/interpret.rs` e `openspec/specs/request-interpretation/` existem.
> 2. Faça as tarefas na ordem e leia `design.md` (D65 a D72) antes de começar.
> 3. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 4. Não acrescente campos nem papéis novos ao corpo enviado ao provedor de IA, e não registre textos da conversa no log.

## 1. Banco e histórico

- [x] 1.1 Criar a migração 2 e gravar `conversation_id` conforme D65. Verificar: testes cobrem banco novo, banco na versão 1 com pesquisas gravadas, migração repetida, primeira consulta e continuação.
- [x] 1.2 Agrupar `list_history` e criar `get_conversation` conforme D70. Verificar: testes cobrem ordem pela última resposta, limite contado em conversas, quantidade de perguntas, linha com `conversation_id` nulo e conversa inexistente.

## 2. Consulta com contexto

- [x] 2.1 Interpretar continuações conforme D67. Verificar: testes de tabela cobrem ativo omitido, outro ativo, opções que incluem o ativo atual, buscas vazias com o mesmo ativo e com outro, "Dividendos?", "ok" sem IA, "Atualizar dados" e `consulta` ausente.
- [x] 2.2 Reaproveitar as fontes conforme D68. Verificar: testes cobrem nenhuma busca, troca por tipo, busca que falha, PDF mantido e substituído, endereço repetido, limite de 30, numeração a partir de 1 e troca de ativo.
- [x] 2.3 Incluir a conversa no prompt conforme D69. Verificar: testes cobrem primeira pergunta sem o bloco, nona pergunta com 5 respostas, retirada das citações, corte de texto e resposta sem texto ignorada.
- [x] 2.4 Ligar `conversationId` em `research_asset` conforme D66. Verificar: testes de `run` com servidores simulados cobrem duas perguntas seguidas na mesma conversa, conversa inexistente e cancelamento da segunda sem alterar a primeira.

## 3. Interface

- [x] 3.1 Mudar `models.ts`, `backend.ts` e `ResearchStore` conforme D71. Verificar: testes cobrem duas perguntas, erro e cancelamento antes e depois das fontes, `reset`, `load` e primeira resposta não gravada.
- [x] 3.2 Criar a tela da conversa e ajustar o painel de referências conforme D72. Verificar: testes cobrem três perguntas em ordem, "Ver referências" em uma resposta anterior com o painel escondido, preferência gravada inalterada e painel trocado ao chegar uma nova resposta.
- [x] 3.3 Ajustar o formulário e criar "Nova pesquisa". Verificar: testes cobrem campo e anexos limpos ao chegar as fontes, devolvidos em erro e cancelamento, e o botão ausente sem conversa e desabilitado durante a consulta.
- [x] 3.4 Atualizar o Histórico, "Recentes" e "Continuar conversa". Verificar: testes cobrem item com várias perguntas, conversa continuada no topo sem repetição, botão desabilitado durante uma consulta e tela de Pesquisa vazia depois da limpeza dos dados.

## 4. Fechamento da fase

- [x] 4.1 No build de release, com chaves reais: "PETR4", "e os dividendos?", "explique melhor o primeiro ponto", "e a VALE3?" e "por que caiu este mês?". Depois fechar, abrir e continuar pelo histórico. Verificar: ativo e buscas coerentes em cada pergunta, citações que batem com o painel, e os desvios relatados ao usuário.
  - Concluída por decisão do usuário com teste parcial: com chaves reais foram feitas "e a VALE3?" e "Esses dividendos estão bons?", na mesma conversa. Sem teste com a IA real: troca de ativo no meio da conversa, pergunta sem busca nova e retomada pelo histórico depois de reabrir o aplicativo.
- [x] 4.2 Abrir o build com uma cópia de um banco da versão anterior. Verificar: todas as pesquisas antigas aparecem e podem ser continuadas.
- [x] 4.3 Conferir uma conversa de 5 perguntas em 1280x760 e em 800x560. Verificar: formulário, etapa e botões visíveis e nenhuma rolagem horizontal na janela.
- [x] 4.4 Rodar `cargo test` em `src-tauri/`, `npm test -- --watch=false`, `npm run build` e `openspec validate fase-14-conversa-continua --strict`. Verificar: os quatro terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive`.
