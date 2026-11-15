# Tasks

> **Regras para quem implementa**
>
> 1. Esta é a fase 1 de 4. Ela não tem pré-requisito.
> 2. Faça as tarefas na ordem. Não comece um grupo antes de terminar o anterior.
> 3. Antes de cada grupo, leia as seções de `design.md` citadas no título do grupo. Nomes de arquivos, comandos e textos estão lá e devem ser usados exatamente como escritos.
> 4. Uma tarefa só está pronta quando a verificação descrita nela passa. Se a verificação falhar, corrija antes de seguir.
> 5. Não troque versões maiores de dependências (design D2). Não adicione dependências que não estão em D2 sem perguntar ao usuário.
> 6. Se um comando pedir senha de `sudo`, ou se algo do ambiente impedir o avanço (sem display, sem rede), pare e avise o usuário. Não contorne.
> 7. Rode os comandos a partir da raiz do repositório, salvo quando a tarefa indicar `src-tauri/`.
> 8. Faça só o que esta fase pede. Banco, configurações, IA e coleta são de outras fases.
> 9. Marque a caixa da tarefa (`- [x]`) logo depois de concluir cada uma.

## 1. Ambiente de desenvolvimento (design D17)

- [x] 1.1 Instalar o Rust com `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y` e carregar o ambiente com `. "$HOME/.cargo/env"`. Verificar: `cargo --version` e `rustc --version` imprimem versões.
- [x] 1.2 Instalar as bibliotecas de sistema do Tauri: `sudo apt update && sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev libsecret-1-dev`. Verificar: `pkg-config --modversion webkit2gtk-4.1` imprime uma versão.
- [x] 1.3 Criar `.gitignore` na raiz com as linhas `node_modules/`, `dist/`, `.angular/`, `src-tauri/target/`, `src-tauri/gen/`, `*.log`. Verificar: `git status --short` não lista `node_modules` depois da tarefa 2.1.

## 2. Projeto Tauri 2 com Angular e janela vazia (design D1, D2, D3, D14)

- [x] 2.1 Criar o projeto Angular na raiz: `npx @angular/cli@22 new parecer --directory . --defaults --style=scss --ssr=false --skip-git --ai-config=none`. Se o CLI recusar alguma opção, rode `npx @angular/cli@22 new --help`, remova só a opção recusada e repita. Se recusar por a pasta não estar vazia, crie em `/tmp/parecer-novo` com o mesmo comando (trocando `--directory .` por `--directory /tmp/parecer-novo`) e mova todo o conteúdo, inclusive arquivos ocultos, para a raiz, sem apagar `openspec/` nem `.claude/`. Verificar: `npm run build` termina sem erro e existe um `index.html` dentro de `dist/`.
- [x] 2.2 Instalar as dependências do frontend: `npm install @tauri-apps/api@^2 @tauri-apps/plugin-opener@^2 @tauri-apps/plugin-dialog@^2 marked@^18 dompurify@^3` e `npm install -D @tauri-apps/cli@^2`. Acrescentar em `package.json`, em `scripts`, a linha `"tauri": "tauri"`. Verificar: `npx tauri --version` imprime uma versão 2.x.
- [x] 2.3 Criar o núcleo: `npx tauri init --ci --app-name parecer --window-title Parecer --frontend-dist ../dist/parecer/browser --dev-url http://localhost:4200 --before-dev-command "npm run start" --before-build-command "npm run build"`. Verificar: existem `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` e `src-tauri/src/lib.rs`.
- [x] 2.4 Ajustar `src-tauri/tauri.conf.json` conforme o design D14: `productName`, `version`, `identifier`, a janela (título, tamanho e mínimos), a `csp` e `bundle.targets` igual a `["deb"]`. Conferir `frontendDist` contra o `outputPath` do `angular.json`. Verificar: `npm run build` seguido de `ls` no caminho de `frontendDist` mostra `index.html`.
- [x] 2.5 Ajustar `src-tauri/Cargo.toml` conforme o design D2: nome do pacote `parecer`, `[lib] name = "parecer_lib"`, todas as dependências, dependências de desenvolvimento e o bloco `[profile.release]`. Garantir que `src-tauri/src/main.rs` contém só a chamada `parecer_lib::run()`. Verificar: `cargo check` dentro de `src-tauri/` termina sem erro.
- [x] 2.6 Criar `src-tauri/capabilities/default.json` conforme o design D14 e registrar os plugins `opener`, `dialog` e `log` em `lib.rs`. Verificar: `cargo check` dentro de `src-tauri/` termina sem erro.
- [x] 2.7 Trocar o conteúdo de exemplo do Angular por uma página com o título "Parecer" e mais nada. Verificar: `npm run tauri dev` abre uma janela nativa com o título "Parecer" e o texto "Parecer" na página. Fechar a janela depois.

## 3. Comando IPC de teste e navegação (design D3, D13, D15; spec app-shell)

- [x] 3.1 Criar `src-tauri/src/error.rs` com `AppError` e a função auxiliar `AppError::new(code, message)`, conforme o design D5. Verificar: um teste unitário serializa `AppError::new("x", "y")` com `serde_json` e obtém `{"code":"x","message":"y"}`. `cargo test` passa.
- [x] 3.2 Criar `src-tauri/src/commands/mod.rs` e `commands/system.rs` com o comando `ping`, e registrá-lo em `lib.rs` com `tauri::generate_handler!`. Verificar: um teste unitário chama a função `ping("olá".into())` e obtém `"pong: olá"`. `cargo test` passa.
- [x] 3.3 Criar `src/app/core/backend.ts` com o serviço `Backend` e o método `ping(message)`, que chama `invoke('ping', { message })`. Verificar: `npm run build` termina sem erro.
- [x] 3.4 Configurar as rotas em `app.routes.ts` conforme o design D15, com `withHashLocation()`, e criar três componentes com `ng generate component`: `features/research`, `features/history` e `features/settings`. Cada um mostra por enquanto só o seu título. Verificar: `npm run build` termina sem erro.
- [x] 3.5 Montar o layout do `app` com um menu lateral ("Pesquisa", "Histórico", "Configurações"), usando `routerLink` e `routerLinkActive`, e a área de conteúdo com `<router-outlet>`. Definir em `styles.scss` as cores e a tipografia base. Verificar: em `npm run tauri dev`, clicar em cada item troca a tela e marca o item ativo.
- [x] 3.6 Na tela de Configurações, adicionar um bloco temporário "Diagnóstico" com um botão "Testar IPC", que chama `backend.ping('olá')` e mostra o retorno. Verificar: em `npm run tauri dev`, clicar no botão mostra "pong: olá".
- [x] 3.7 Criar `README.md` com: o que é o app, pré-requisitos (tarefas 1.1 e 1.2), e os comandos `npm install`, `npm run tauri dev`, `npm run tauri build`, `cargo test` (em `src-tauri/`) e `npm test -- --watch=false`. Verificar: cada comando do README roda como escrito.

## 4. Fechamento da fase

- [x] 4.1 Rodar `cargo test` em `src-tauri/` e `npm run build` na raiz. Verificar: os dois terminam sem falhas.
- [x] 4.2 Conferir a entrega da fase em `npm run tauri dev`: a janela "Parecer" abre na tela de Pesquisa, o menu troca entre as três telas e "Testar IPC" mostra "pong: olá". Verificar: os três comportamentos acontecem.
- [x] 4.3 Validar a change com `openspec validate fase-1-esqueleto-tauri-angular --strict`. Verificar: o comando termina sem erros.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` antes de começar a fase 2 (`fase-2-configuracoes-banco-e-ia`).
