# Proposal

## Why

O build de release abre sem layout: o menu lateral vira links soltos e o formulário perde o alinhamento. Além disso, `cargo test` usa o cofre real do sistema e apaga a chave da Tavily do usuário. Os dois problemas precisam sair antes de qualquer teste com chaves reais.

## What Changes

- Corrigir a geração da interface para que os estilos sejam aplicados no build de release, sem mudar a política de segurança de conteúdo.
- Fazer o build falhar se o problema voltar, já que os testes atuais não o detectam.
- Isolar os testes do núcleo do cofre do sistema.
- Refazer as medições de abertura e instalador, que foram feitas com a interface sem layout.

Fora do escopo: mudanças visuais, builds para Windows e macOS, comportamento do cofre para o usuário (fase 6).

**Entrega ao fim da fase:** instalador `.deb` com a aparência correta nas três telas e `cargo test` seguro em uma máquina com chaves gravadas.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `app-shell`: acrescenta a exigência de aparência igual na versão instalada.

## Impact

- **Pré-requisito**: nenhum além do código atual.
- **Código**: `angular.json`, `package.json`, um script novo de conferência do build, `src-tauri/src/secrets.rs` e `src-tauri/src/state.rs`.
- **Documentos**: `docs/medicoes.md`.
- **Dependências**: nenhuma nova.
