# Parecer

Aplicativo desktop (Tauri 2 + Angular) que reúne informações públicas sobre ativos
da bolsa e gera, com ajuda de IA, um parecer de pesquisa. Toda a rede passa pelo
núcleo em Rust; a interface só conversa com ele por IPC.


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

## Como pesquisar

1. **O que é preciso.** Uma chave da [Tavily](https://tavily.com) (busca na web; o plano
   gratuito basta) gravada em Configurações → Chaves, **ou** PDFs anexados à consulta.
   Sem nenhum dos dois não há fontes para analisar. Para receber a análise por IA, grave
   também a URL base, o modelo e a chave de um provedor compatível com chat completions.
2. **Tipos de ativo.** Ação, FII, ETF e BDR. Com o tipo "Automático", o app deduz pelo
   código: final 3 a 8 é ação, 31 a 39 é BDR, e o final 11 fica como "Tipo não
   identificado" (pode ser FII, ETF ou unit). Escolha o tipo para uma busca mais precisa.
3. **PDFs.** No máximo 5 por consulta, de até 20 MB cada. O texto deles é enviado ao
   provedor de IA configurado.
4. **PDFs digitalizados não são lidos.** O app não faz OCR: um PDF que é só imagem aparece
   em "Não foi possível coletar".

Uma consulta sem pergunta gasta 2 buscas na Tavily (3 créditos); com pergunta, 3 buscas
(5 créditos). Resultados recentes ficam em cache e não gastam créditos.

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
