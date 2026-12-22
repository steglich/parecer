# Design

## Context

Motivação: ver `proposal.md`. Requisitos: ver `specs/`.

O que as fases anteriores deixaram no código:

- Variáveis de cor em `src/styles.scss` (fase 9). Não criar cores novas.
- `main` sem rolagem nem espaçamento. Cada tela é uma coluna com `.pagina-cabecalho` fixo e `.pagina-corpo` com rolagem (fase 10).
- Menu de 240 px, ou 200 px em janelas com menos de 1000 px, e painéis com raio de 10 px separados por 6 px sobre `--cor-moldura` (fase 10).
- `HistoryDetail` recarrega quando o `id` muda (fase 10).

`ResultView` é usado na Pesquisa e no detalhe do Histórico, e desenha `SourcesList` e `GapsList`. Durante a consulta, o `dataset` chega uma vez pelo evento `data` e é trocado por outro objeto quando o resultado final chega.

## Goals / Non-Goals

**Goals:**

- Um só componente de painel nas duas telas, sem estado de fontes compartilhado entre elas.

**Non-Goals:**

- Painel sobreposto ou gaveta em janelas pequenas.

## Decisions

### D48. O painel pertence à tela, e não à casca

Criar `src/app/shared/references-panel/`, com as entradas `sources` (`SourceDoc[]`) e `forceOpen` (`boolean`). Pesquisa e detalhe do Histórico o mostram ao lado da coluna de conteúdo, só quando há `dataset`. O `:host` dessas duas telas vira uma linha: coluna com cabeçalho e corpo, e painel.

Para o painel parecer separado como na referência, `main` fica transparente nessas telas, e a coluna e o painel têm cada um seu fundo `--cor-fundo` e raio, com 6 px entre eles. Aplicar isso a todas as telas pela classe global `.painel`, e não com exceções por rota.

Alternativa descartada: painel na casca, alimentado por um serviço. Exigiria limpar as fontes a cada troca de rota, com risco de mostrar as de outra pesquisa.

### D49. Um botão fixo e uma faixa

O painel é um `<aside aria-label="Referências">`. O mesmo elemento `<button>` existe nos dois estados, com `aria-expanded`, `aria-controls` e o nome acessível "Esconder referências" ou "Mostrar referências", repetido em `title`. Por não ser recriado, ele não perde o foco.

- Aberto: 320 px (260 px em janelas com menos de 1000 px), com o título "Referências", a quantidade, o botão no canto e a lista com rolagem.
- Escondido: faixa de 52 px com o botão e a quantidade. A lista fica com o atributo `hidden`, fora da navegação por teclado.

Sem animação de largura, que refaria o layout da análise a cada quadro.

### D50. Estado do painel

Criar `src/app/core/panel-preference.ts`, com o sinal `open`, lido de `localStorage` (`parecer.referencias`, valores `aberto` e `escondido`) e gravado a cada mudança. Leitura e gravação ficam em `try/catch`: se falharem, vale "aberto" e a escolha dura até fechar. O dado fica só no computador do usuário e não contém nada da pesquisa.

No componente:

- `dismissed`: `linkedSignal` que volta a `false` quando `sources` ou `forceOpen` mudam.
- `visible = open() || (forceOpen() && !dismissed())`.
- Esconder com `forceOpen` ativo só marca `dismissed` se a preferência já era "escondido". Se era "aberto", grava "escondido" e marca `dismissed`.
- Mostrar grava "aberto".

Alternativa descartada: gravar no banco, pelas configurações. Exigiria mudar o núcleo para uma preferência de tela.

### D51. O que sai de `ResultView`

`ResultView` deixa de desenhar `SourcesList`. A regra `failed` ou `not_configured`, hoje em `aiUnavailable`, vira a função `isAiUnavailable(status)` em `core/format.ts`, usada também pelas telas para `forceOpen`. O aviso passa a ser "A análise por IA não está disponível agora. Veja as fontes coletadas no painel Referências."

`SourcesList` perde o título "Fontes", que o painel substitui, e ajusta os itens à largura menor: número e tipo na primeira linha, título abaixo e datas em seguida. O conteúdo de cada item não muda.

A região `aria-live` da Pesquisa continua só no resultado, para o leitor de tela não ler todas as fontes.

## Risks / Trade-offs

- [Em 800x560 com tudo aberto sobram cerca de 320 px para a análise] → Ainda é legível, e esconder o painel resolve. Tabelas largas rolam dentro do próprio bloco: `markdown-view.scss` recebe `overflow-x: auto` para elas.
- [Com o painel escondido, o usuário pode não notar as fontes] → A faixa sempre mostra a quantidade, e o aviso legal continua mandando conferir as fontes.
