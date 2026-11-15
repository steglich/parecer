# Design

> **Como usar este documento.** Ele é a referência técnica da fase 1. Cada seção "D<n>" é uma decisão já tomada: siga-a como está escrita. Nomes de arquivos, comandos e textos definidos aqui são obrigatórios. A numeração das decisões (D1, D2, ...) é a mesma nas quatro fases, por isso há saltos de número neste arquivo. Se algo aqui contradisser uma spec em `specs/`, a spec vale, e a contradição deve ser relatada ao usuário.
>
> **Esta fase é independente.** Tudo o que é preciso para implementá-la está nesta pasta. Ela não depende de nenhuma outra change.

## Context

Motivação e escopo: ver `proposal.md`. Requisitos: ver `specs/app-shell/spec.md`.

Estado observado em 15/11/2026:

- O repositório contém só `openspec/` e `.claude/`. Não há código nem commits.
- Máquina de desenvolvimento: Linux em WSL2 (Ubuntu 24.04), Node 24.16, npm 11.13. **Rust não está instalado.** Das bibliotecas de sistema do Tauri, só `libgtk-3-dev` está presente.

O projeto completo tem 4 fases, cada uma em sua própria change:

| Fase | Change | Entrega |
| --- | --- | --- |
| 1 | `fase-1-esqueleto-tauri-angular` | janela, navegação e IPC de teste |
| 2 | `fase-2-configuracoes-banco-e-ia` | tipos, banco, configurações, cofre e cliente de IA |
| 3 | `fase-3-coleta-e-pesquisa` | coleta, cache, fluxo da consulta, telas de Pesquisa e Histórico |
| 4 | `fase-4-desempenho-e-revisao-legal` | medições, revisão de segurança e avisos legais |

## Goals / Non-Goals

**Goals:**

- Um esqueleto que compila, abre a janela e prova a ponte IPC.
- Todas as dependências do projeto declaradas agora, para as fases seguintes não mexerem em versões.
- Estrutura de pastas definida, em que cada arquivo tem uma responsabilidade.

**Non-Goals:**

- Qualquer lógica de negócio, banco, rede ou conteúdo real nas telas.
- Build para macOS e Windows.
## Decisions

### D1. Identidade do projeto

| Item | Valor |
| --- | --- |
| Nome do produto | `Parecer` |
| Nome do pacote npm e do projeto Angular | `parecer` |
| Nome do crate Rust | `parecer` (biblioteca: `parecer_lib`) |
| Identificador do app (Tauri `identifier`) | `br.com.parecer.app` |
| Versão inicial | `0.1.0` |
| Gerenciador de pacotes | `npm` (não usar pnpm nem yarn) |
| Local do projeto | raiz do repositório (`/home/marlon/projetos/parecer`) |

### D2. Versões das dependências

Frontend (`package.json`):

| Pacote | Versão | Uso |
| --- | --- | --- |
| `@angular/*` | `^22` (a que o `@angular/cli@22` instalar) | interface |
| `@tauri-apps/api` | `^2` | `invoke` e `Channel` |
| `@tauri-apps/cli` (dev) | `^2` | comandos `tauri dev` e `tauri build` |
| `@tauri-apps/plugin-opener` | `^2` | abrir links no navegador do sistema |
| `@tauri-apps/plugin-dialog` | `^2` | seletor de arquivos para anexar PDFs |
| `marked` | `^18` | Markdown para HTML |
| `dompurify` | `^3` | limpar o HTML gerado |

Núcleo (`src-tauri/Cargo.toml`):

```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-opener = "2"
tauri-plugin-log = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["sync", "time", "macros", "rt-multi-thread"] }
tokio-util = "0.7"
futures-util = "0.3"
reqwest = { version = "0.12", default-features = false, features = ["json", "stream", "rustls-tls", "gzip"] }
rusqlite = { version = "0.32", features = ["bundled"] }
keyring = { version = "3", features = ["apple-native", "windows-native", "sync-secret-service"] }
pdf-extract = "0.12"
tauri-plugin-dialog = "2"
chrono = { version = "0.4", features = ["serde"] }
chrono-tz = "0.10"
thiserror = "2"
url = "2"
log = "0.4"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dev-dependencies]
wiremock = "0.6"
tempfile = "3"
tokio = { version = "1", features = ["full", "test-util"] }

[profile.release]
opt-level = "s"
lto = true
codegen-units = 1
strip = true
```

**Sem `panic = "abort"` no perfil de release.** A leitura de PDFs (fase 3) usa uma biblioteca que pode entrar em pânico com um arquivo defeituoso. Sem `abort`, esse pânico é contido e vira uma mensagem de erro, em vez de fechar o app. Não acrescente essa opção.

**Por que não as versões mais novas.** `reqwest 0.13`, `keyring 4` e `rusqlite 0.43` existem, mas mudaram a API. As versões acima são as que este documento descreve. Não atualize a versão maior de nenhuma delas. Se um nome de função daqui não compilar, consulte `https://docs.rs/<crate>/<versão>` da versão fixada antes de tentar outra coisa.

**Alternativas descartadas.** `tauri-plugin-sql` (deixaria o SQL na interface, contra a regra de que a lógica fica no núcleo). `sqlx` (compilação mais pesada, sem ganho aqui). `tauri-plugin-http` (faria HTTP a partir da interface).

### D3. Estrutura de pastas

A árvore abaixo mostra o projeto completo, ao fim das quatro fases. **Nesta fase, crie só o que as tarefas pedem**: os arquivos de configuração, `src/app` com `app.*`, `core/backend.ts` e as três pastas de `features/`, e em `src-tauri/src` os arquivos `main.rs`, `lib.rs`, `error.rs` e `commands/` (`mod.rs` e `system.rs`). Os outros arquivos são criados nas fases seguintes.

```
/
├── package.json, angular.json, tsconfig*.json
├── README.md
├── src/                              # Angular
│   ├── index.html, main.ts, styles.scss
│   └── app/
│       ├── app.ts, app.html, app.scss, app.config.ts, app.routes.ts
│       ├── core/
│       │   ├── models.ts             # tipos TypeScript, espelho de models.rs
│       │   ├── backend.ts            # serviço Backend: único lugar que chama invoke
│       │   ├── format.ts             # funções puras de formatação
│       │   └── format.spec.ts
│       ├── shared/
│       │   ├── disclaimer/           # aviso legal
│       │   ├── markdown-view/        # Markdown seguro
│       │   ├── sources-list/         # fontes numeradas
│       │   └── gaps-list/            # bloco "Não foi possível coletar"
│       └── features/
│           ├── research/             # tela Pesquisa
│           ├── history/              # telas Histórico e detalhe
│           └── settings/             # tela Configurações
└── src-tauri/
    ├── Cargo.toml, build.rs, tauri.conf.json
    ├── capabilities/default.json
    ├── tests/fixtures/               # respostas de exemplo em JSON e um PDF de teste
    └── src/
        ├── main.rs                   # só chama parecer_lib::run()
        ├── lib.rs                    # monta o app, registra comandos e estado
        ├── error.rs                  # AppError
        ├── models.rs                 # tipos compartilhados com a interface
        ├── state.rs                  # AppState
        ├── research.rs               # orquestra uma consulta
        ├── commands/
        │   ├── mod.rs
        │   ├── system.rs             # ping
        │   ├── settings.rs
        │   ├── research.rs
        │   └── history.rs
        ├── db/
        │   ├── mod.rs                # abrir banco e migrar
        │   ├── settings_repo.rs
        │   ├── cache_repo.rs
        │   └── history_repo.rs
        ├── secrets.rs                # cofre do sistema
        ├── collector/
        │   ├── mod.rs                # collect_section(...)
        │   ├── ticker.rs             # normalizar o código e deduzir o tipo
        │   ├── http.rs               # limite por domínio e repetição
        │   ├── tavily.rs             # chamada à API de busca na web
        │   ├── queries.rs            # texto das buscas e conversão em fontes
        │   ├── pdf.rs                # leitura dos PDFs anexados
        │   └── market_hours.rs       # pregão e validade do cache
        └── ai/
            ├── mod.rs
            ├── prompt.rs             # montar mensagens
            ├── sse.rs                # ler o streaming
            └── client.rs             # chamar o provedor
```

Os nomes de arquivo do Angular seguem o que `ng generate component` criar na versão 22 (por exemplo `research.ts`, sem o sufixo `.component`). Crie componentes sempre com `ng generate component`, e não à mão.

### D5. Erros (`error.rs`)

```rust
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
#[error("{message}")]
pub struct AppError { pub code: String, pub message: String }

impl AppError {
    pub fn new(code: &str, message: impl Into<String>) -> Self { ... }
}
```

Todo comando Tauri devolve `Result<T, AppError>`. Na interface, `invoke` rejeita com o objeto `{ code, message }`, e a interface mostra `message`.

Nesta fase só o tipo é criado. Os códigos e as mensagens de erro são definidos na fase que usa cada um.

### D13. Comandos IPC (`commands/`)

Todo comando é `#[tauri::command] async fn`, devolve `Result<_, AppError>` e é registrado em `tauri::generate_handler![...]` em `lib.rs`. Na interface, os argumentos são passados em camelCase.

Comando desta fase:

| Comando | Argumentos (JS) | Retorno | Observação |
| --- | --- | --- | --- |
| `ping` | `{ message: string }` | `string` | devolve `"pong: " + message` |

Arquivo: `src-tauri/src/commands/system.rs`. Assinatura: `pub async fn ping(message: String) -> Result<String, AppError>`.

### D14. Configuração do Tauri

`src-tauri/tauri.conf.json`, campos que importam:

```json
{
  "productName": "Parecer",
  "version": "0.1.0",
  "identifier": "br.com.parecer.app",
  "build": {
    "beforeDevCommand": "npm run start",
    "devUrl": "http://localhost:4200",
    "beforeBuildCommand": "npm run build",
    "frontendDist": "../dist/parecer/browser"
  },
  "app": {
    "windows": [ { "title": "Parecer", "width": 1100, "height": 760, "minWidth": 800, "minHeight": 560 } ],
    "security": {
      "csp": "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; connect-src ipc: http://ipc.localhost"
    }
  },
  "bundle": { "active": true, "targets": ["deb"], "icon": ["icons/32x32.png", "icons/128x128.png", "icons/icon.png"] }
}
```

- Confira `frontendDist` contra o campo `outputPath` do `angular.json` gerado. O caminho deve apontar para a pasta que contém `index.html` depois de `npm run build`.
- O `connect-src` só libera o IPC do Tauri. É isso que cumpre o requisito "Rede somente pelo núcleo". Não acrescente domínios externos. Em `tauri dev`, o Tauri acrescenta sozinho o que o servidor de desenvolvimento precisa.
- O alvo `deb` é o instalador medido no Linux. O AppImage embute o WebKit e passa de 70 MB, por isso não é usado.
- `src-tauri/capabilities/default.json`: `"windows": ["main"]`, `"permissions": ["core:default", "opener:default", "dialog:default"]`.
- Plugins em `lib.rs`: `tauri_plugin_opener::init()`, `tauri_plugin_dialog::init()` e `tauri_plugin_log::Builder::new().level(log::LevelFilter::Info).build()`.

### D15. Interface Angular

- Componentes standalone, estado com `signal()`, sem NgRx e sem biblioteca de componentes. CSS próprio em SCSS.
- Só o serviço `Backend` (`src/app/core/backend.ts`, `providedIn: 'root'`) importa `@tauri-apps/api`. Nesta fase ele tem um método: `ping(message: string): Promise<string>`, que chama `invoke<string>('ping', { message })`. As fases seguintes acrescentam um método por comando.
- Rotas (`app.routes.ts`): `''` → Pesquisa. `'historico'` → Histórico. `'configuracoes'` → Configurações. `'**'` → redireciona para `''`. Use `withHashLocation()` em `provideRouter`, porque o app não tem servidor para resolver rotas.
- Carregue as telas de Histórico e Configurações com `loadComponent` (carregamento sob demanda).
- Layout do componente raiz: menu lateral fixo à esquerda com os itens "Pesquisa", "Histórico" e "Configurações", e a área de conteúdo à direita com `<router-outlet>`.
- Todos os textos da interface em português do Brasil.
- Crie componentes sempre com `ng generate component`, e não à mão.

### D16. Testes

- **Rust**: `cargo test` dentro de `src-tauri/`. Testes unitários no próprio arquivo, em `#[cfg(test)] mod tests`. Testes de HTTP usam `wiremock::MockServer` e passam `server.uri()` como URL base do serviço chamado. Fixtures ficam em `src-tauri/tests/fixtures/` e são lidas com `include_str!`.
- **Angular**: o executor de testes que o `ng new` configurar. Comando: `npm test -- --watch=false`. Nesta fase não há teste de interface obrigatório.
- **Manual**: cada fase termina com um roteiro de verificação no app rodando (`npm run tauri dev`).
- Nenhum teste automático acessa a internet.

### D17. Ambiente de desenvolvimento

- No WSL2, a janela aparece pelo WSLg. Se `npm run tauri dev` terminar com erro de display, o WSLg não está ativo: peça ao usuário para conferir, e não tente contornar.
- A primeira compilação Rust leva vários minutos. Isso é normal.
- Instalar pacotes do sistema exige `sudo`. Se pedir senha, pare e peça ao usuário para rodar o comando.

## Risks / Trade-offs

- [Dependências declaradas antes de serem usadas geram avisos de compilação e compilam mais devagar na fase 1] → Aceito. Evita que cada fase altere `Cargo.toml` e `package.json`.
- [Versões fixadas de crates ficam atrás das mais novas] → Troca-se novidade por previsibilidade. A atualização fica para uma change futura.
- [O `ng new` pode recusar a pasta não vazia ou alguma opção da linha de comando] → A tarefa 2.1 descreve o caminho alternativo.
- [No WSL2 a janela depende do WSLg] → Se não houver display, parar e avisar o usuário.

## Migration Plan

Projeto novo, sem dados nem usuários. Para desfazer, basta remover os arquivos criados.
