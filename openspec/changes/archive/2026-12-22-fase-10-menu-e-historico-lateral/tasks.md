# Tasks

> **Regras para quem implementa**
>
> 1. Pré-requisito: fase 9 implementada. Confirme que `--cor-moldura` existe em `src/styles.scss`.
> 2. Faça as tarefas na ordem e leia `design.md` (D43 a D47) antes de começar.
> 3. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 4. Use só as variáveis de cor existentes.

## 1. Dados do histórico

- [x] 1.1 Criar o `HistoryStore` de D44 e usá-lo na tela de Histórico. Verificar: testes cobrem lista carregada, erro do núcleo e duas recargas que terminam fora de ordem; os testes atuais do Histórico passam.
- [x] 1.2 Recarregar ao fim da consulta e depois da limpeza. Verificar: testes com `Backend` falso mostram a chamada a `listHistory` ao terminar uma consulta e ao confirmar a limpeza, e nenhuma chamada ao desistir da limpeza.
- [x] 1.3 Fazer o detalhe reagir ao `id` conforme D47. Verificar: um teste troca o `id` de 1 para 2 e vê só o item 2, mesmo quando a resposta do item 1 chega por último.

## 2. Menu e painéis

- [x] 2.1 Aplicar a estrutura de D43 na casca e nas quatro telas (Pesquisa, Histórico, detalhe e Configurações). Verificar: cada tela tem um só `h1`, e com conteúdo longo só `.pagina-corpo` rola.
- [x] 2.2 Criar o menu de D45 com os ícones de D46. Verificar: testes cobrem os três itens, 25 pesquisas com só 20 visíveis e na ordem recebida, lista vazia, erro e o endereço de cada link.
- [x] 2.3 Mudar a largura inicial da janela. Verificar: o aplicativo abre com 1280x760.

## 3. Fechamento da fase

- [x] 3.1 No build de release, conferir em 1280x760 e em 800x560: abrir uma pesquisa recente, trocar para outra, fazer uma consulta e trocar de tela antes do fim. Verificar: o resultado certo aparece, a nova pesquisa entra no topo de "Recentes" e não há rolagem horizontal.
- [x] 3.2 Rodar `npm test -- --watch=false`, `npm run build` e `openspec validate fase-10-menu-e-historico-lateral --strict`. Verificar: os três terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` antes de começar a fase 11.
