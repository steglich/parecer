# Tasks

> **Regras para quem implementa**
>
> 1. Pré-requisito: fase 10 implementada. Confirme que `.pagina-corpo` existe em `src/styles.scss`.
> 2. Faça as tarefas na ordem e leia `design.md` (D48 a D51) antes de começar.
> 3. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 4. Use só as variáveis de cor existentes.

## 1. Painel

- [ ] 1.1 Criar a preferência de D50. Verificar: testes cobrem valor inicial aberto, escolha lida de volta por uma nova instância e `localStorage` que lança erro.
- [ ] 1.2 Criar o `ReferencesPanel` de D49 com o estado de D50. Verificar: testes cobrem quantidade, esconder e mostrar, `aria-expanded`, lista fora do teclado quando escondida, botão que mantém o foco, abertura forçada sem mudar a preferência e esconder durante a abertura forçada.
- [ ] 1.3 Adaptar `SourcesList` à largura do painel conforme D51. Verificar: os testes atuais da lista passam sem mudança nas informações de cada fonte.

## 2. Telas

- [ ] 2.1 Tirar as fontes de `ResultView`, mudar o aviso e criar `isAiUnavailable` conforme D51. Verificar: testes cobrem o novo texto do aviso, e as lacunas e a data de referência continuam no resultado.
- [ ] 2.2 Mostrar o painel na Pesquisa e no detalhe do Histórico conforme D48. Verificar: testes cobrem painel ausente sem resultado, presente assim que o evento `data` chega e com as fontes do item aberto do histórico.
- [ ] 2.3 Dar rolagem própria às tabelas da análise. Verificar: uma tabela de 10 colunas em 800x560 rola dentro do bloco, e a janela não ganha rolagem horizontal.

## 3. Fechamento da fase

- [ ] 3.1 No build de release, em 1280x760 e em 800x560: rolar análise e painel separadamente, esconder o painel, fechar e abrir o aplicativo e abrir uma pesquisa. Verificar: o painel começa escondido e volta com um clique.
- [ ] 3.2 Conferir no `README.md` se há menção à posição das fontes e atualizá-la. Verificar: o texto descreve a tela atual.
- [ ] 3.3 Rodar `npm test -- --watch=false`, `npm run build` e `openspec validate fase-11-painel-de-referencias --strict`. Verificar: os três terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` antes de começar a fase 12.
