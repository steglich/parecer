# Tasks

> **Regras para quem implementa**
>
> 1. Faça as tarefas na ordem e leia `design.md` (D20 a D22) antes de começar.
> 2. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 3. Não rode `cargo test` em uma máquina com chaves gravadas no cofre antes de concluir o grupo 2.
> 4. Não altere versões de dependências nem a `csp` do `tauri.conf.json`. Nunca escreva uma chave real em arquivo algum.

## 1. Layout na versão instalada (spec app-shell)

- [x] 1.1 Desligar `inlineCritical` em `angular.json` conforme D20. Verificar: depois de `npm run build`, `dist/parecer/browser/index.html` não contém `<style` nem `media="print"`.
- [x] 1.2 Gerar o release com `npm run tauri build` e abrir `src-tauri/target/release/parecer` com `XDG_DATA_HOME` apontando para uma pasta temporária. Verificar: capturas de Pesquisa, Histórico e Configurações mostram o menu em coluna e os formulários alinhados. Se não mostrarem, parar e relatar ao usuário.
- [x] 1.3 Criar `scripts/check-build.mjs` e encadeá-lo no script `build` conforme D21. Verificar: `npm run build` termina com código 0; ligando `inlineCritical` por um momento, termina com código 1 e a mensagem do script; a configuração correta é restaurada.

## 2. Testes isolados do cofre

- [x] 2.1 Criar o trait `Vault`, `SystemVault` e `MemoryVault` e usá-los em `AppState` conforme D22. Verificar: `grep -rn "keyring::" src-tauri/src` só encontra usos dentro de `SystemVault`, e `cargo clippy` não traz avisos novos.
- [x] 2.2 Adaptar os testes de `secrets.rs` para cobrir os dois casos: cofre funcionando (a chave vai para o cofre e `session_secrets` fica vazio) e cofre com falha (a chave fica em `session_secrets` e `vault_available` vira falso). Verificar: `cargo test` passa e nenhum teste constrói `SystemVault`.

## 3. Fechamento da fase

- [x] 3.1 Medir de novo o tamanho do `.deb` e cinco aberturas do release e atualizar `docs/medicoes.md`, dizendo que as medições de 15/11/2026 foram feitas com a interface sem layout. Verificar: mediana menor que 2 segundos e instalador menor que 20 MB; se passar, relatar ao usuário sem mudar a meta.
- [x] 3.2 Rodar `cargo test` em `src-tauri/`, `npm test -- --watch=false` na raiz e `openspec validate fase-5-versao-instalavel --strict`. Verificar: os três terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` depois que o usuário conferir as capturas.
