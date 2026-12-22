# Tasks

> **Regras para quem implementa**
>
> 1. Pré-requisito: fase 5 implementada. Leia `docs/validacao-ponta-a-ponta.md`, se existir: a fase 7 pode ter acrescentado correções a esta lista.
> 2. Faça as tarefas na ordem e leia `design.md` (D31 a D38) antes de começar.
> 3. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 4. Nenhum teste acessa a internet nem o cofre do sistema. Nunca escreva uma chave real em arquivo algum.

## 1. Cancelamento (spec asset-research)

- [x] 1.1 Aplicar D31 em `research::run`. Verificar: testes com servidor falso lento e com resposta 503 repetida cancelam a consulta, recebem `cancelled` em menos de 1 segundo e não geram novas requisições nem item no histórico.
- [x] 1.2 Cobrir o cancelamento durante a busca de notícias, com a de dados já concluída. Verificar: o teste encontra a seção de dados no cache.

## 2. Leitura de PDF (spec data-collection)

- [x] 2.1 Aplicar o tempo limite de D32. Verificar: um teste com operação lenta e limite curto devolve a lacuna com o texto da spec, e um PDF normal lido em seguida funciona.
- [x] 2.2 Medir a leitura de um PDF de texto perto de 20 MB no build de release. Verificar: o tempo está em `docs/medicoes.md`; se passar de 30 segundos, relatar ao usuário antes de seguir.

## 3. Erros e cache (specs data-collection e research-cache)

- [x] 3.1 Separar o tempo esgotado da falta de conexão e aplicar a ordem de erros de D33. Verificar: testes cobrem 503 persistente, conexão aceita sem resposta (com limite curto), falta de conexão, PDF ilegível sem chave e buscas vazias, cada um com a mensagem da spec.
- [x] 3.2 Registrar a lacuna quando o cache vencido é usado, conforme D34. Verificar: testes cobrem falha da busca e falta de chave, com o texto exato e sem ponto duplicado.
- [x] 3.3 Tirar buscas vazias do cache conforme D35. Verificar: testes cobrem busca vazia repetida, entrada antiga preservada e entrada vazia ignorada.

## 4. Histórico e abertura do banco (spec research-cache)

- [x] 4.1 Aplicar D36 no núcleo e na interface. Verificar: um teste do núcleo faz a gravação falhar e recebe o resultado com `analysis_id` nulo; um teste da tela mostra o aviso junto da análise.
- [x] 4.2 Aplicar D37 em `lib.rs`. Verificar: com `XDG_DATA_HOME` em uma pasta temporária e um `parecer.db` com conteúdo inválido, o app mostra a mensagem com a pasta, fecha ao confirmar e o arquivo continua idêntico (`sha256sum` antes e depois). Não usar a pasta real do usuário.

## 5. Formulário (spec asset-research)

- [x] 5.1 Aplicar D38 em `research.html` e `research.ts`. Verificar: testes com `Backend` falso cobrem campos desabilitados durante a consulta, campos reabilitados com os valores digitados e anexos esvaziados ao trocar o código depois de cancelar.
- [x] 5.2 Cobrir com testes o comportamento já existente do formulário: botão desabilitado sem código, limite de 5 anexos e troca de "Pesquisar" por "Cancelar". Verificar: `npm test -- --watch=false` passa com esses casos.

## 6. Fechamento da fase

- [x] 6.1 No build de release, cancelar uma consulta durante a busca. Verificar: o botão volta a "Pesquisar" em até 1 segundo e outra consulta começa em seguida.
- [x] 6.2 Rodar `cargo test` em `src-tauri/`, `npm test -- --watch=false` na raiz e `openspec validate fase-8-robustez-da-consulta --strict`. Verificar: os três terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive`.
- Abrir uma change de distribuição quando o usuário decidir a licença e os sistemas atendidos.
