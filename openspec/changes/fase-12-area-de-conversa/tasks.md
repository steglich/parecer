# Tasks

> **Regras para quem implementa**
>
> 1. Pré-requisito: fase 11 implementada. Confirme que `src/app/shared/references-panel/` existe.
> 2. Faça as tarefas na ordem e leia `design.md` (D52 a D56) antes de começar.
> 3. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 4. Use só as variáveis de cor existentes e não mude as regras do formulário.

## 1. Pedido e balão

- [ ] 1.1 Guardar o pedido no `ResearchStore` conforme D54. Verificar: testes cobrem o pedido durante a consulta, depois do fim, depois de um erro, cancelado sem fontes (nulo) e cancelado com fontes (mantido).
- [ ] 1.2 Criar o balão de D55 e usá-lo na Pesquisa e no detalhe do Histórico. Verificar: testes cobrem pergunta, falta de pergunta, texto com `<b>x</b>` exibido literalmente e formulário alterado depois da consulta.

## 2. Tela de Pesquisa

- [ ] 2.1 Mover o formulário para o rodapé conforme D52 e D53. Verificar: os testes atuais de `research.spec.ts` sobre campos, anexos e botões passam sem afrouxar nenhuma expectativa.
- [ ] 2.2 Mover a etapa e organizar o resultado conforme D56. Verificar: testes cobrem a etapa dentro do painel do formulário e o aviso de histórico não gravado junto do resultado.
- [ ] 2.3 Mostrar a orientação da tela sem resultado. Verificar: testes cobrem primeira abertura, consulta em andamento, erro e cancelamento antes das fontes.

## 3. Fechamento da fase

- [ ] 3.1 No build de release, em 1280x760 e em 800x560 com 5 PDFs anexados: pesquisar, rolar durante a análise, cancelar e pesquisar de novo. Verificar: formulário, etapa e botão sempre visíveis e nenhuma rolagem horizontal na janela.
- [ ] 3.2 Comparar o aplicativo com a referência visual junto do usuário. Verificar: o usuário aprovou ou listou os ajustes.
- [ ] 3.3 Rodar `npm test -- --watch=false`, `npm run build` e `openspec validate fase-12-area-de-conversa --strict`. Verificar: os três terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive`.
