# Tasks

> **Regras para quem implementa**
>
> 1. Faça as tarefas na ordem e leia `design.md` (D39 a D42) antes de começar.
> 2. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 3. Não mude textos, comportamento nem a posição dos elementos nesta fase.

## 1. Base

- [x] 1.1 Instalar a fonte e registrá-la conforme D41. Verificar: `npm run build` passa, há arquivos `chivo-mono*.woff2` em `dist/parecer/browser` e nenhum CSS gerado aponta para um endereço externo.
- [x] 1.2 Aplicar em `src/styles.scss` as variáveis de D39, a fonte, o estilo comum de botões e campos e o foco de D42. Verificar: não resta `prefers-color-scheme` em `src/`.

## 2. Telas

- [x] 2.1 Aplicar a paleta ao menu em `app.scss`, com o item ativo e o foco no fundo escuro. Verificar: percorrer o menu com Tab mostra o contorno em cada item.
- [x] 2.2 Aplicar D40 e trocar as cores fixas por variáveis nos `.scss` de Pesquisa, Histórico, detalhe do Histórico, Configurações e `shared/`. Verificar: `grep -rnE '#[0-9a-fA-F]{3,8}\b' src/app --include=*.scss` não encontra nenhuma cor.
- [x] 2.3 Conferir as três telas, um resultado com fontes e um aviso de erro em 1100x760 e em 800x560. Verificar: nenhum texto cortado ou sobreposto e nenhuma barra de rolagem horizontal na janela.

## 3. Fechamento da fase

- [x] 3.1 Abrir o build de release com o sistema em tema claro e em tema escuro. Verificar: mesma aparência nos dois, com a Chivo Mono aplicada.
- [x] 3.2 Medir de novo a abertura (5 execuções) e o tamanho do instalador. Verificar: `docs/medicoes.md` traz os novos valores, abaixo de 2 segundos e de 20 MB.
- [x] 3.3 Rodar `npm test -- --watch=false`, `npm run build` e `openspec validate fase-9-identidade-visual --strict`. Verificar: os três terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` antes de começar a fase 10.
