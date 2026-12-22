# Design

## Context

Motivação: ver `proposal.md`. Requisitos: ver `specs/`.

- `research::run` só olha o cancelamento entre etapas. Uma busca faz até 4 tentativas de 30 segundos, com esperas entre elas.
- `pdf.rs` extrai o texto em `spawn_blocking`, sem limite. Uma tarefa bloqueante não pode ser morta.
- `send_with_retry` devolve `Network` tanto para falta de conexão quanto para resposta que não chega.
- `history_repo::insert(...)?` transforma falha de gravação em falha da consulta.
- Em `lib.rs`, um erro em `setup` derruba o app. O Tauri cria a janela antes de chamar `setup`.

## Goals / Non-Goals

**Goals:**

- Cancelamento em um só lugar, sem passar o token por todo o coletor.
- Nenhuma mudança na estrutura do banco.

**Non-Goals:**

- Matar a tarefa de extração de um PDF travado.

## Decisions

### D31. Cancelar descartando a coleta

Em `research::run`, juntar os passos 3 a 5 (seções, pergunta e PDFs) em um bloco `async` e esperá-lo com `tokio::select!` contra `cancel.cancelled()`, com `biased` e o cancelamento primeiro. Se o cancelamento vencer, `run` devolve `cancelled()`. Descartar o bloco encerra a requisição e as esperas em andamento. As verificações entre etapas saem.

A gravação no cache é síncrona, logo depois de cada seção, então o descarte não deixa entrada pela metade. O `CurrentGuard` já libera a consulta quando `run` retorna.

Alternativa descartada: passar o token a `send_with_retry` e `read_pdfs`. São mais pontos para esquecer, sem ganho.

### D32. Tempo limite por PDF

Envolver a espera do `spawn_blocking` em `tokio::time::timeout`, com a constante `PDF_TIMEOUT` de 60 segundos. Separar essa parte em uma função que recebe o limite e a operação, para testar com uma operação lenta e um limite curto.

O valor de 60 segundos é uma escolha, e não uma medição. A tarefa 2.2 mede um PDF grande.

### D33. Origem dos erros de busca

`FetchError` ganha `Timeout`, para erros com `is_timeout()` e sem `is_connect()`. `tavily::search` traduz `Timeout` como `source_unavailable`. A repetição não muda.

Sem nenhuma fonte, `run` escolhe o erro nesta ordem:

1. Houve lacuna de PDF: código `no_sources`, mensagem "Nenhuma fonte disponível para {código}." seguida de cada lacuna como " {parte}: {motivo}.", sem duplicar o ponto final.
2. Sem chave de busca: `search_key_required`, como hoje.
3. `network`: `offline_no_cache`, como hoje.
4. `search_key_invalid`, `search_quota` ou `source_unavailable`: o código e a mensagem da própria falha.
5. Demais casos: `no_sources`, com "Nenhuma fonte foi encontrada…".

### D34. Lacuna quando o cache vencido é usado

`load_section` passa a devolver uma lacuna também com `Origin::Stale`: o motivo da falha (ou "Chave da Tavily não gravada"), com um só ponto final, seguido de " Foram usados dados guardados.". O aviso de dados desatualizados continua. A lacuna também vai para o prompt, e o sufixo evita que a IA entenda que não há dados daquela parte.

### D35. Busca vazia

Se `data.docs` vier vazio, `load_section` não chama `cache_repo::put`. Ao ler, uma entrada com `docs` vazio é tratada como ausente. A consulta seguinte refaz a busca e gasta créditos de novo; é o preço de não esconder a falta de dados.

### D36. Histórico que não grava

`ResearchResult.analysis_id` passa a ser `Option<i64>` (`number | null` na interface). Se `insert` falhar, `run` registra o erro no log e devolve o resultado com `None`. A tela de Pesquisa mostra o aviso quando há resultado e `analysisId` é nulo. O detalhe do Histórico sempre tem valor.

### D37. Banco que não abre

Em `setup`, se a criação da pasta ou `db::open` falhar: registrar no log, esconder a janela `main`, abrir uma mensagem de erro com `tauri-plugin-dialog` pela função `show`, que não bloqueia, e chamar `exit(1)` no retorno dela. `setup` devolve `Ok(())` sem registrar `AppState`. Os comandos que dependem dele respondem com erro, e a janela está escondida.

Não use `blocking_show`: a documentação do plugin avisa que ela trava o app na thread principal. O arquivo do banco não é apagado nem renomeado.

### D38. Formulário

Os campos de código, tipo, pergunta e "Atualizar dados" ganham `[disabled]="store.running()"`. Em `setTicker`, a condição `finished` passa a ser só `!this.store.running()`; `lastTicker` já garante que houve uma consulta antes.

## Risks / Trade-offs

- [Um PDF travado continua usando processador até o app fechar] → Aceito. A consulta e o app ficam livres. Matar a extração exigiria um processo separado.
- [Um PDF legítimo muito grande pode passar de 60 segundos em máquina lenta] → A lacuna diz o motivo, e o valor é uma constante fácil de mudar.
- [Uma busca cancelada pode já ter gasto créditos na Tavily] → Não há como evitar depois do envio.
