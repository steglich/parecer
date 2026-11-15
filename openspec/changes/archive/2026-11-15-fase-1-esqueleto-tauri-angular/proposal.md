# Proposal

## Why

O projeto "Parecer" é um assistente de pesquisa de investimentos para desktop (documento de origem: `openspec/Documentação Assistente de Pesquisa de Investimentos.md`). O repositório está vazio. Esta é a fase 1 de 4: ela cria a base sobre a qual as outras fases trabalham, um aplicativo Tauri 2 com Angular que abre uma janela e troca mensagens entre a interface e o núcleo em Rust.

## What Changes

- Preparar a máquina de desenvolvimento (Rust e bibliotecas de sistema do Tauri).
- Criar o projeto Angular e o núcleo Tauri 2 na raiz do repositório, com todas as dependências que as fases seguintes usam já instaladas.
- Abrir uma janela nativa "Parecer" com menu e três telas vazias: Pesquisa, Histórico e Configurações.
- Criar o comando IPC de teste `ping` e um botão de diagnóstico que o chama.
- Bloquear a rede externa na interface pela política de segurança de conteúdo.
- Criar o `README.md` com os comandos de desenvolvimento.

Fora do escopo desta fase: configurações, banco, IA, busca na web, leitura de PDFs e qualquer conteúdo real nas telas. Tudo isso entra nas fases 2, 3 e 4.

**Entrega ao fim da fase:** `npm run tauri dev` abre a janela, o menu troca de tela e o botão "Testar IPC" mostra "pong: olá".

## Capabilities

### New Capabilities

- `app-shell`: janela desktop, navegação entre telas e ponte IPC entre interface e núcleo.

### Modified Capabilities

Nenhuma.

## Impact

- **Código**: projeto novo. `src/` (Angular) e `src-tauri/` (Rust).
- **Máquina de desenvolvimento**: instala o Rust e as bibliotecas `libwebkit2gtk-4.1-dev`, `libsecret-1-dev` e outras, que exigem `sudo`.
- **Dependências**: todas as do projeto são declaradas nesta fase (lista no design D2), para que as fases seguintes não mexam em versões.
- **Fases seguintes**: dependem do esqueleto criado aqui. Esta change deve ser implementada e arquivada antes da fase 2.
