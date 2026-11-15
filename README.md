# Parecer

Aplicativo desktop (Tauri 2 + Angular) que reúne informações públicas sobre ativos
da bolsa e gera, com ajuda de IA, um parecer de pesquisa. Toda a rede passa pelo
núcleo em Rust; a interface só conversa com ele por IPC.

> Fase 1: esqueleto com janela, navegação entre Pesquisa, Histórico e Configurações
> e um comando IPC de teste.

## Pré-requisitos (Linux / WSL2 Ubuntu 24.04)

- Node 24 e npm.
- Rust:

  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  . "$HOME/.cargo/env"
  ```

- Bibliotecas de sistema do Tauri:

  ```bash
  sudo apt update && sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev libsecret-1-dev
  ```

No WSL2 a janela aparece pelo WSLg.

## Comandos

Instalar dependências:

```bash
npm install
```

Rodar em desenvolvimento (abre a janela):

```bash
npm run tauri dev
```

Gerar o instalador `.deb`:

```bash
npm run tauri build
```

Testes do núcleo (dentro de `src-tauri/`):

```bash
cd src-tauri && cargo test
```

Testes da interface:

```bash
npm test -- --watch=false
```
