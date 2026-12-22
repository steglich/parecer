# Design

## Context

Motivação: ver `proposal.md`. Requisito: ver `specs/app-shell/spec.md`.

O que foi observado no código:

- O build de produção do Angular embute um `<style>` no `index.html` (CSS crítico) e carrega `styles-*.css` com `media="print"`, trocado depois por um script.
- No release, o Tauri põe um nonce nesse `<style>` e acrescenta `'nonce-…'` à diretiva `style-src`. Pela regra do CSP, a presença de um nonce faz o navegador ignorar `'unsafe-inline'`, e os estilos que o Angular injeta em cada componente são bloqueados.
- O efeito foi visto em uma captura do binário de release. A causa foi deduzida do código do Tauri e do HTML gerado; a tarefa 1.2 a confirma.
- `secrets.rs` fala direto com o `keyring`. O teste `set_exists_get_delete` grava e apaga `search_api_key` no serviço `br.com.parecer.app`, o mesmo do usuário. Os testes de `research` também leem o cofre real por `secrets::get`.

## Goals / Non-Goals

**Goals:**

- Nenhum `<style>` embutido no `index.html` gerado, para o Tauri não ter onde pôr nonce.
- Nenhum teste automático toca o cofre do sistema.

**Non-Goals:**

- Remover `'unsafe-inline'` de `style-src`. O Angular ainda depende dele.

## Decisions

### D20. Desligar o CSS crítico embutido

Em `angular.json`, na configuração `production`, definir `optimization` como objeto: `scripts: true`, `styles: { minify: true, inlineCritical: false }`, `fonts: true`. O CSS crítico serve para páginas lidas pela rede; aqui os arquivos são locais.

Alternativa descartada: `dangerousDisableAssetCspModification` para `style-src` no `tauri.conf.json`. Também resolve, mas desliga uma proteção do Tauri e mantém o truque do `media="print"`.

### D21. Conferência depois do build

Criar `scripts/check-build.mjs`, só com módulos do Node: lê `dist/parecer/browser/index.html` e termina com código 1 e uma mensagem clara se encontrar `<style` ou `media="print"`. O script `build` do `package.json` passa a ser `ng build && node scripts/check-build.mjs`. Como `beforeBuildCommand` já chama `npm run build`, o instalador não é gerado com o defeito.

Efeito colateral: `npm run build -- <opções>` passaria as opções ao script de conferência, e não ao `ng build`. Nenhum uso atual faz isso.

### D22. Cofre atrás de uma interface

Em `secrets.rs`, criar o trait `Vault: Send + Sync` com `get(kind) -> Result<Option<String>, VaultError>`, `set(kind, &str) -> Result<(), VaultError>` e `delete(kind) -> Result<(), VaultError>`; `delete` de uma chave que não existe é `Ok`. `VaultError` guarda só o texto do erro do `keyring`, para o log. Duas implementações:

- `SystemVault`, com o código atual do `keyring`.
- `MemoryVault`, sob `#[cfg(test)]`, com um mapa em memória e um sinal `fail` que faz todas as operações falharem.

`AppState` ganha `vault: Box<dyn Vault>`. `AppState::new` usa `SystemVault`; `AppState::for_tests` usa `MemoryVault` funcionando; os testes que precisam de falha trocam o campo. As funções públicas de `secrets` mantêm assinatura e comportamento.

Alternativa descartada: o armazenamento falso do próprio `keyring`. Ele não guarda o valor entre duas instâncias de `Entry`, e o código cria uma a cada chamada.

## Risks / Trade-offs

- [A causa do layout pode não ser só o nonce] → A tarefa 1.2 exige uma captura do release. Se o layout continuar quebrado, parar e investigar antes de seguir.
- [`check-build.mjs` depende do formato do HTML do Angular] → Ele só procura dois padrões. Se o Angular mudar a técnica, a captura manual continua sendo a prova.
