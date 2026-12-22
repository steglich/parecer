# Design

## Context

Motivação: ver `proposal.md`. Requisitos: ver `specs/`.

- As cores são variáveis CSS em `src/styles.scss`, com uma segunda versão em `@media (prefers-color-scheme: dark)`.
- Há cores fixas fora das variáveis: `#cf222e` e `#1a7f37` em `research.scss`, `history.scss`, `history-detail.scss` e `settings.scss`; `#fff8c5`, `#6f5300`, `#3b2e00` e `#f2cc60` em `result-view.scss`.
- `--cor-menu` pinta o menu e também botões (`styles.scss`), o aviso legal e o trecho das fontes.
- O CSP permite fontes só de `'self'` e `data:`. O release exige `inlineCritical: false`, conferido por `scripts/check-build.mjs`.

## Goals / Non-Goals

**Goals:**

- Todas as cores em variáveis, para as próximas fases não criarem cores novas.

**Non-Goals:**

- Biblioteca de componentes ou de ícones.
- Alterar templates. Se uma classe for indispensável, ela não muda textos nem estrutura.

## Decisions

### D39. Paleta em variáveis

Substituir o bloco `:root` por estes valores e apagar o bloco `prefers-color-scheme`:

| Variável | Valor | Uso |
| --- | --- | --- |
| `--cor-moldura` | `#0F0F0F` | fundo da janela, atrás dos painéis |
| `--cor-fundo` | `#EEEADE` | áreas de conteúdo |
| `--cor-superficie` | `#FBF8F0` | blocos, campos, botões secundários |
| `--cor-texto` | `#0F0F0F` | texto |
| `--cor-texto-suave` | `#5F5B50` | texto secundário |
| `--cor-borda` | `#D8D2C2` | divisórias |
| `--cor-borda-campo` | `#8A8473` | borda de campos |
| `--cor-hover` | `#E2DCCB` | ponteiro sobre itens claros, etiquetas |
| `--cor-destaque` | `#FF6200` | ação principal |
| `--cor-sobre-destaque` | `#0F0F0F` | texto sobre o laranja |
| `--cor-link` | `#A84000` | links em fundo claro |
| `--cor-menu` | `#232323` | fundo do menu |
| `--cor-menu-texto` | `#FBF8F0` | texto do menu |
| `--cor-menu-texto-suave` | `#B5B0A3` | texto secundário do menu |
| `--cor-menu-ativo` | `#3A2417` | fundo do item ativo, com texto `--cor-destaque` |
| `--cor-ok` | `#17692D` | sucesso |
| `--cor-erro` | `#B3261E` | erro |
| `--cor-aviso-fundo` / `--cor-aviso-texto` | `#FFE9A8` / `#5C4400` | dados desatualizados |
| `--cor-foco` | `#0F0F0F` | contorno de foco; no menu, `#FF6200` |

`color-scheme` fica fixo em `light`. O laranja, o preto, a areia e o creme vêm da referência. O fundo do menu foi estimado pela imagem, e os demais foram derivados para atender ao contraste.

Contrastes calculados: preto no laranja 6,39; laranja no menu 5,24 e no item ativo 4,84; texto suave na areia 5,63, no creme 6,39 e no hover 4,95; link na areia 5,14; sucesso 5,64; erro 5,43; borda de campo na areia 3,10.

O laranja puro não serve para texto em fundo claro (2,49 na areia), por isso existe `--cor-link`. A referência usa branco sobre o laranja (3,00); aqui o texto é preto.

### D40. Trocar os usos de `--cor-menu`

Com `--cor-menu` escuro, botões, aviso legal e `pre` passam a usar `--cor-superficie`. Os campos trocam `--cor-fundo` por `--cor-superficie` e `--cor-borda` por `--cor-borda-campo`. Links trocam `--cor-destaque` por `--cor-link`.

### D41. Fonte pelo pacote do Fontsource

Instalar `@fontsource-variable/chivo-mono` e incluir `wght.css` e `wght-italic.css` do pacote na lista `styles` do `angular.json`, antes de `src/styles.scss`. O build copia os arquivos `woff2` para a saída, e o CSP atual já os aceita. A família se chama `"Chivo Mono Variable"`, seguida de `ui-monospace, monospace`.

A fonte é mais larga que a atual, então o corpo passa de 15 para 14 px. `button`, `input`, `select`, `textarea` e `pre` herdam a fonte.

Alternativas descartadas: Google Fonts (o CSP bloqueia, e exigiria internet) e copiar os `woff2` à mão (perde a versão e a licença controladas pelo npm).

### D42. Forma dos componentes

Raio de 10 px em blocos e botões e de 8 px em campos e itens do menu. O estilo comum de campos vai para `styles.scss`, e as cópias em `research.scss` e `settings.scss` saem. A caixa de seleção usa `accent-color`. O foco usa `:focus-visible` com contorno de 2 px em `--cor-foco`.

### D42a. Ajustes vindos da conferência visual

- O HTML da análise entra por `innerHTML` e não recebe o atributo de encapsulamento do Angular, então os estilos de `markdown-view.scss` para links, títulos e tabelas nunca se aplicavam. `MarkdownView` passa a usar `ViewEncapsulation.None`. As regras já ficam todas sob `.markdown`.
- Com a fonte mais larga, a pergunta sumia da lista do Histórico em 800x560. O arranjo em mais de uma linha, que valia até 720 px, passa a valer até 1000 px de janela.
- No WebKitGTK, `select` ignora a cor de fundo e fica mais alto que os outros campos. Ele passa a usar `appearance: none`, com a seta desenhada em CSS a partir de `--cor-texto`.

## Risks / Trade-offs

- [Quem usa o sistema em tema escuro perde o tema escuro] → Decisão desta proposta, porque a referência só define uma aparência. As variáveis permitem criar um tema escuro depois.
- [A fonte monoespaçada ocupa mais largura e pode quebrar linhas do histórico] → Conferir as três telas em 800x560, o tamanho mínimo da janela.
