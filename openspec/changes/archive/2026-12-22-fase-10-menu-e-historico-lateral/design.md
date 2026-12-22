# Design

## Context

Motivação: ver `proposal.md`. Requisitos: ver `specs/`.

O que a fase 9 deixou no código: as variáveis de cor em `src/styles.scss` (`--cor-moldura`, `--cor-fundo`, `--cor-superficie`, `--cor-menu`, `--cor-menu-texto`, `--cor-menu-texto-suave`, `--cor-menu-ativo`, `--cor-destaque`, `--cor-erro`, `--cor-foco`), a fonte Chivo Mono e os estilos comuns de botões e campos. Não criar cores novas.

Estado atual que afeta esta fase:

- `app.html` tem `.shell` com `nav.menu` e `main.conteudo`. O `main` rola inteiro e tem o espaçamento interno.
- `History` chama `backend.listHistory(100)` por conta própria no `ngOnInit`.
- `HistoryDetail` carrega o item no `ngOnInit`. O Angular reaproveita o componente quando só o `:id` muda, então ir de um item a outro não recarregaria nada. Hoje isso não aparece porque não há link direto entre itens.
- `ResearchStore` vive fora das telas, e a consulta termina mesmo com outra tela aberta.

## Goals / Non-Goals

**Goals:**

- Uma única fonte de dados do histórico na interface.

**Non-Goals:**

- Mudar comandos do núcleo, a rota do detalhe ou o limite de 100 itens da tela de Histórico.

## Decisions

### D43. Estrutura dos painéis

`.shell` recebe `--cor-moldura` de fundo, com espaçamento de 6 px em volta e entre os painéis. Menu e `main` têm raio de 10 px. O menu tem 240 px, e 200 px em janelas com menos de 1000 px de largura.

`main` perde o espaçamento e a rolagem. Cada tela ocupa a altura toda, com duas partes definidas por classes globais em `styles.scss`: `.pagina-cabecalho`, fixo, com o `h1`, e `.pagina-corpo`, com `overflow: auto`, `min-height: 0` e o espaçamento. O componente de cada tela usa `:host { display: flex; flex-direction: column; height: 100%; min-width: 0 }`.

O nome "Parecer" do menu deixa de ser `h1` e mantém a classe `marca`, usada no teste. Assim cada tela tem um só `h1`. No detalhe do Histórico, o cabeçalho traz o link "← Voltar" e o título "Pesquisa gravada".

Em `tauri.conf.json`, a largura inicial passa de 1100 para 1280. Altura e tamanho mínimo não mudam.

### D44. `HistoryStore`

Criar `src/app/core/history-store.ts`, com `items` (`HistoryItem[] | null`), `error` (texto) e `reload()`, que chama `listHistory(100)`, trata a falha e nunca rejeita. Se duas recargas se cruzarem, vale a última pedida.

- `App` chama `reload()` ao iniciar, sem atrasar `appReady()`.
- `ResearchStore.search` chama `reload()`, sem esperar, no `finally`.
- `Settings.limparDados` chama `reload()` depois de apagar.
- `History` lê o store e chama `reload()` ao abrir, em vez de guardar uma cópia.

Alternativa descartada: um evento do núcleo a cada gravação. Só a interface grava, então ela já sabe quando recarregar.

### D45. Componente do menu

Criar `src/app/shared/side-menu/` com os links e o bloco "Recentes", mantendo `app.html` curto. O bloco usa os 20 primeiros itens do store, em `<ul>` sob um `<h2>`, com `min-height: 0` e `overflow: auto`. Cada link mostra o código e a data (`formatDateTime`) e traz a pergunta em `title`. O item ativo usa `routerLinkActive` com `ariaCurrentWhenActive="page"`. O link "Histórico" usa correspondência exata, para que só a pesquisa aberta fique marcada.

### D46. Ícones

SVG escritos no template do menu, com `stroke="currentColor"` e `aria-hidden="true"`: lupa, relógio e controles deslizantes. São três ícones, e uma biblioteca não se paga.

### D47. Detalhe reage ao `id`

`HistoryDetail` troca o `ngOnInit` por um `effect` sobre `id()`: limpa resultado e erro, busca o item e ignora a resposta se o `id` tiver mudado enquanto ela não chegava. A rolagem volta ao topo quando o `id` muda.

## Risks / Trade-offs

- [Testes atuais montam `App` e `ResearchStore` com `Backend` falso sem `listHistory`] → `reload()` captura a falha; ainda assim, incluir `listHistory` nos falsos.
- [O histórico tem até 100 itens na tela] → Limite que já existe. Paginação continua fora do escopo.
