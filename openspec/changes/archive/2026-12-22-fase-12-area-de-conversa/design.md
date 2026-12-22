# Design

## Context

Motivação: ver `proposal.md`. Requisitos: ver `specs/`.

O que as fases anteriores deixaram no código:

- Variáveis de cor e estilos comuns de botões e campos em `src/styles.scss` (fase 9). Não criar cores novas.
- `.pagina-cabecalho` fixo e `.pagina-corpo` com rolagem em cada tela (fase 10).
- Classe `.painel`, com fundo areia e raio, e o painel de referências à direita da coluna de conteúdo na Pesquisa e no detalhe do Histórico (fase 11).

`ResearchStore` guarda etapa, dados, texto, resultado e erro, mas não o pedido. Os campos vivem no componente `Research` e se perdem ao trocar de tela. Quando a pergunta vem vazia, o núcleo grava o texto padrão "Faça uma análise geral deste ativo com base nas fontes fornecidas."

## Goals / Non-Goals

**Goals:**

- Mover o formulário sem mudar seu comportamento. Os testes atuais de `research.spec.ts` continuam valendo.

**Non-Goals:**

- Lista de mensagens ou contexto entre consultas.

## Decisions

### D52. Coluna central em dois painéis

Na Pesquisa, a coluna à esquerda das referências tem dois `.painel` com 6 px entre eles: o de cima com cabeçalho e corpo, que cresce e rola, e o de baixo com o formulário, na altura do conteúdo. O painel de referências vai até o rodapé, como na imagem.

O painel do formulário tem `max-height: 50%` com rolagem interna, e a lista de anexos tem altura máxima própria de cerca de 72 px. Assim, 5 anexos não empurram o botão para fora.

### D53. Disposição do formulário

- Primeira linha: código, tipo e "Atualizar dados".
- Segunda linha: pergunta, com 2 linhas de altura.
- Terceira linha: "Anexar PDF" à esquerda e "Pesquisar" ou "Cancelar" à direita. O aviso de envio e os anexos, nessa ordem, ficam logo acima dela. Só os campos e os anexos rolam: a etapa e esta linha ficam sempre visíveis.

Os rótulos continuam visíveis e os botões mantêm o texto. A referência usa só ícones, mas a spec cita os botões pelo nome, e os testes os encontram assim. Enter na pergunta continua inserindo uma linha.

### D54. Pedido guardado no store

`ResearchStore` ganha o sinal `request` (`{ ticker, question } | null`), definido no início de `search` com o código sem espaços e em maiúsculas. Se a consulta for cancelada sem `dataset`, ele volta a `null`. Em outros erros ele fica, para o usuário saber a que pedido a mensagem se refere.

Como o store sobrevive à troca de tela, o balão reaparece ao voltar para a Pesquisa.

### D55. Balão

Criar `src/app/shared/request-bubble/`, com as entradas `ticker` e `question`. Sem pergunta, mostra "Análise geral". Fundo `--cor-destaque`, texto `--cor-sobre-destaque` e largura máxima de 75%, com `white-space: pre-wrap` e quebra de palavras longas. Usa interpolação do Angular, nunca `innerHTML`.

No detalhe do Histórico, ele substitui a linha "Pergunta:". Ali a consulta sem pergunta mostra o texto padrão gravado pelo núcleo. Não comparar com esse texto na interface: seria uma cópia fácil de desatualizar.

### D56. Etapa e avisos

A etapa vai para o topo do painel do formulário, em um elemento com `role="status"`, e sai da região `aria-live` do resultado. O erro da consulta e o aviso de histórico não gravado continuam na área do resultado. O resultado fica em um bloco `--cor-superficie`.

A tela não rola sozinha enquanto o texto chega, para não atrapalhar a leitura. Ao iniciar uma consulta, a área do resultado volta ao topo.

A área do resultado usa `overflow-anchor: none`. A análise é recriada a cada trecho, e a âncora de rolagem do navegador se prenderia ao bloco seguinte e arrastaria a tela junto com o texto.

## Risks / Trade-offs

- [O formato de conversa sugere que dá para continuar o assunto] → O campo do código continua obrigatório, e cada pesquisa substitui a anterior na tela. Uma conversa real seria outra change.
- [O formulário ocupa altura fixa em janelas baixas] → Limite de 50% com rolagem interna, conferido em 800x560.
