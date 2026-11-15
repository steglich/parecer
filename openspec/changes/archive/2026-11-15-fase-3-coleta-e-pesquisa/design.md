# Design

> **Como usar este documento.** Ele é a referência técnica da fase 3. Cada seção "D<n>" é uma decisão já tomada: siga-a como está escrita. Nomes de arquivos, tipos, comandos, textos e mensagens de erro definidos aqui são obrigatórios. A numeração das decisões é a mesma nas quatro fases, por isso há saltos de número neste arquivo. Se algo aqui contradisser uma spec em `specs/`, a spec vale, e a contradição deve ser relatada ao usuário.
>
> **Esta fase é independente no papel, mas não no código.** Tudo o que é preciso saber está nesta pasta e no código já existente. Não é preciso ler as changes das fases 1 e 2, que podem já estar arquivadas.

## Context

Motivação e escopo: ver `proposal.md`. Requisitos: ver `specs/`.

O que as fases 1 e 2 deixaram pronto no código (confira antes de começar):

- Janela, menu, rotas e o serviço `Backend` (`src/app/core/backend.ts`).
- `src-tauri/src/models.rs` e `src/app/core/models.ts` com todos os tipos usados aqui: `AssetType`, `AssetInfo`, `SourceKind`, `SourceDoc`, `Gap`, `SectionKind`, `SectionData`, `Dataset`, `AiStatus`, `ResearchResult`, `HistoryItem`, `Settings`, `ResearchEvent`, `Stage`. **Leia `models.rs` antes de começar.**
- `src-tauri/src/db/`: `settings_repo` (`load`, `save`), `cache_repo` (`get`, `put`, `clear`), `history_repo` (`insert`, `list`, `get`, `clear`).
- `src-tauri/src/secrets.rs`: `get`, `set`, `delete`, `exists`, com `SecretKind::AiApiKey` e `SecretKind::SearchApiKey`.
- `src-tauri/src/ai/`: `prompt::build_messages(dataset, question)` e `client::stream_analysis(...)`, que devolve `AiOutcome { text, error, cancelled }`.
- `src-tauri/src/state.rs` com `AppState { db, http, session_secrets, vault_available }` e `AppState::for_tests()`.
- Tela de Configurações completa, com a chave da busca na web e a quantidade de resultados por busca.
- Em `Cargo.toml`: `pdf-extract`, `tauri-plugin-dialog`, `reqwest`, `tokio`, `tokio-util`, `chrono`, `chrono-tz`, `url`, `wiremock`. Em `package.json`: `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-opener`, `marked`, `dompurify`. O plugin de diálogo já está registrado em `lib.rs` e liberado em `capabilities/default.json`.

Se algum desses itens não existir, pare e avise o usuário: a fase anterior não foi concluída.

Fonte dos dados: **busca na web pela API da Tavily** e **PDFs anexados pelo usuário**. Não há API de cotações. A API da Tavily descrita em D9.3 foi conferida na documentação oficial em 15/11/2026 (`https://docs.tavily.com/documentation/api-reference/endpoint/search`).

Restrições: toda rede sai do núcleo Rust. **Não altere versões de dependências.** Se um nome de função daqui não compilar, consulte `https://docs.rs/<crate>/<versão>` da versão declarada em `Cargo.toml`.

## Goals / Non-Goals

**Goals:**

- Todo acesso externo testável com servidor HTTP falso, sem internet e sem gastar créditos da Tavily.
- Uma falha parcial (uma busca, um PDF, a IA) nunca derruba a consulta inteira.
- Poucas buscas por consulta, para caber no plano gratuito da Tavily: 2 buscas sem pergunta, 3 com pergunta.

**Non-Goals:**

- Tabela de indicadores estruturada. Os números aparecem só no texto da análise, com citação da fonte.
- Baixar e ler páginas HTML diretamente. O texto das páginas vem da Tavily.
- Leitura de PDFs digitalizados (OCR).
- Conversa com várias mensagens. Cada consulta é uma pergunta e uma análise.
- Gráficos e comparação entre ativos.

## Decisions

### D3. Arquivos desta fase

```
src-tauri/
├── tests/fixtures/               # respostas de exemplo em JSON e um PDF de teste (novo)
└── src/
    ├── research.rs               # orquestra uma consulta (novo)
    ├── state.rs                  # (alterar) novos campos, ver D6
    ├── lib.rs                    # (alterar) registrar comandos
    ├── collector/
    │   ├── mod.rs                # collect_section(...)
    │   ├── ticker.rs             # normalizar o código e deduzir o tipo
    │   ├── http.rs               # limite por domínio e repetição
    │   ├── tavily.rs             # chamada à API de busca
    │   ├── queries.rs            # texto das buscas e conversão em SourceDoc
    │   ├── pdf.rs                # leitura dos PDFs anexados
    │   └── market_hours.rs       # pregão e validade do cache
    └── commands/
        ├── research.rs           # research_asset, cancel_research
        └── history.rs            # list_history, get_history_item, clear_local_data

src/app/
├── core/
│   ├── backend.ts                # (alterar) novos métodos
│   ├── research-store.ts         # estado da consulta
│   ├── format.ts                 # funções puras de formatação
│   └── format.spec.ts
├── shared/
│   ├── disclaimer/               # aviso legal
│   ├── markdown-view/            # Markdown seguro
│   ├── sources-list/             # fontes numeradas
│   └── gaps-list/                # bloco "Não foi possível coletar"
└── features/
    ├── research/                 # tela Pesquisa (preencher)
    ├── history/                  # telas Histórico e detalhe (preencher)
    └── settings/                 # (alterar) bloco "Dados locais"
```

Crie componentes Angular sempre com `ng generate component`, e não à mão. Os nomes de arquivo seguem o que o gerador criar.

### D4. Tipos compartilhados

Os tipos já existem em `src-tauri/src/models.rs` (Rust) e `src/app/core/models.ts` (TypeScript). Não os recrie nem renomeie campos. Resumo dos que esta fase mais usa:

- `AssetType`: `Acao`, `Fii`, `Etf`, `Bdr`, `Outro`.
- `AssetInfo { ticker, asset_type, type_from_user }`.
- `SourceKind`: `Web`, `News`, `Pdf`.
- `SourceDoc { id, kind, title, url, publisher, published_at, excerpt, collected_at }`. `id` é o número da citação. Ele fica 0 no cache e é preenchido ao montar o `Dataset`.
- `Gap { label, reason }`: uma parte da coleta que falhou.
- `SectionKind`: `Data`, `News` (JSON: `data`, `news`).
- `SectionData { docs, collected_at }`: o conteúdo de uma entrada do cache.
- `Dataset { asset, sources, gaps, from_cache, stale, oldest_collected_at, queried_at }`.
- `ResearchEvent`: `Stage { stage }`, `Data { dataset }`, `Delta { text }`.
- `Stage`: `Cache`, `Collecting`, `ReadingPdfs`, `Analyzing`.
- `ResearchResult { analysis_id, dataset, question, analysis_text, ai_status, ai_error, ai_model, created_at }`.

Se faltar um campo necessário em `models.rs`, pare e avise o usuário em vez de mudar o tipo por conta própria.

### D5. Erros desta fase

O tipo `AppError { code, message }` já existe em `src-tauri/src/error.rs`. Os erros de IA (`ai_*`) já são produzidos pelo cliente de IA da fase 2. Use o código e o texto exatos:

| `code` | `message` |
| --- | --- |
| `invalid_ticker` | Código de ativo inválido. Use o código de negociação, como PETR4, MXRF11, BOVA11 ou AAPL. |
| `too_many_pdfs` | Anexe no máximo 5 PDFs. |
| `search_key_required` | Grave a chave da Tavily nas Configurações para pesquisar na web, ou anexe um PDF. |
| `search_key_invalid` | A chave da Tavily foi recusada. Confira a chave nas Configurações. |
| `search_quota` | O limite de uso da Tavily foi atingido. Tente de novo mais tarde. |
| `source_unavailable` | O serviço de busca não respondeu. Tente de novo em alguns minutos. |
| `network` | Sem conexão com a internet. Verifique sua rede e tente de novo. |
| `offline_no_cache` | Sem conexão com a internet e sem dados guardados para {TICKER}. |
| `no_sources` | Nenhuma fonte foi encontrada para {TICKER}. Confira o código do ativo. |
| `busy` | Já existe uma pesquisa em andamento. |
| `cancelled` | Pesquisa cancelada. |
| `not_found` | Item não encontrado. |
| `ai_not_configured` | Configure a URL, o modelo e a chave da API de IA nas Configurações para receber a análise. |

O detalhe técnico de um erro vai para o log com `log::error!` ou `log::warn!`, e nunca para `message`. Nunca registre a chave, o cabeçalho `Authorization` nem o texto de um PDF no log.

### D6. Estado do app: campos novos (`state.rs`)

Acrescente três campos ao `AppState` que já existe:

```rust
pub limiter: collector::http::DomainLimiter,
pub current: std::sync::Mutex<Option<tokio_util::sync::CancellationToken>>,  // consulta em andamento
pub search_base_url: String,                                                 // "https://api.tavily.com" (os testes trocam)
```

Atualize os dois lugares que constroem o `AppState`: o `setup` em `lib.rs` e `AppState::for_tests()`. Em `for_tests`, aceite a URL base da busca como argumento, para os testes passarem o endereço do servidor falso.

Continua valendo a regra: **nunca segure o `Mutex` do banco através de um `.await`.** Abra um bloco `{ let conn = state.db.lock().unwrap(); ... }`, feche o bloco, e só então faça `.await`.

### D9. Coleta (`collector/`)

#### D9.1 Código e tipo do ativo (`ticker.rs`)

`normalize(input: &str) -> Result<String, AppError>`: remove espaços das pontas e converte para maiúsculas. Aceita quando: tem de 1 a 12 caracteres, o primeiro é letra ASCII, e todos são letra ASCII, dígito, `.` ou `-`. Implemente com `chars()`, sem o crate `regex`. Falha vira `invalid_ticker`.

`detect_type(ticker: &str) -> AssetType`: função pura, sem rede. Regras, na ordem:

1. Se o código tem exatamente 4 letras seguidas só de dígitos (formato da B3), olhe os dígitos:
   - `3`, `4`, `5`, `6`, `7` ou `8` → `Acao`
   - `31`, `32`, `33`, `34`, `35` ou `39` → `Bdr`
   - qualquer outro, inclusive `11` → `Outro`
2. Qualquer outro formato (ex.: `AAPL`, `BRK.B`) → `Acao`.

`is_b3(ticker: &str) -> bool`: verdadeiro quando o código tem 4 letras seguidas de 1 ou 2 dígitos.

O sufixo `11` fica como `Outro` porque serve a FIIs, ETFs e units, e não há como saber sem consultar uma fonte. O usuário pode escolher o tipo no formulário.

#### D9.2 Limite e repetição (`http.rs`)

```rust
pub struct DomainLimiter { next_allowed: tokio::sync::Mutex<HashMap<String, tokio::time::Instant>> }
```

- `async fn wait(&self, host: &str)`: trave o mutex, calcule `start = max(agora, next_allowed[host])`, grave `next_allowed[host] = start + 1s`, solte o mutex, e então durma até `start` com `tokio::time::sleep_until`. Assim duas requisições ao mesmo domínio começam com pelo menos 1 segundo de intervalo.
- `async fn send_with_retry(limiter: &DomainLimiter, host: &str, build: impl Fn() -> reqwest::RequestBuilder) -> Result<reqwest::Response, FetchError>`. `build` monta a requisição do zero a cada tentativa, porque um `RequestBuilder` só pode ser enviado uma vez.
  1. Até 4 tentativas no total (1 inicial e 3 repetições).
  2. Antes de cada tentativa, chame `limiter.wait(host)`.
  3. Cada tentativa usa `.timeout(Duration::from_secs(30))`.
  4. Repetir quando: erro de conexão ou de tempo, status 429, ou status de 500 a 599.
  5. Espera antes da repetição `n` (n = 1, 2, 3): 1 s, 2 s, 4 s. Se a resposta tiver o cabeçalho `Retry-After` com um número inteiro, use esse número de segundos, limitado a 30.
  6. Qualquer outro status (inclusive 400, 401, 422, 432 e 433) não repete. Devolva a resposta para quem chamou decidir.
- `FetchError` tem duas variantes: `Network` (não conseguiu conectar em nenhuma tentativa) e `Unavailable(u16)` (429 ou 5xx em todas as tentativas).

Nos testes, use `tokio::time::pause()` para não esperar tempo real.

#### D9.3 Busca na web: API da Tavily (`tavily.rs`)

Requisição: `POST {state.search_base_url}/search`

Cabeçalhos: `Authorization: Bearer {chave}`, `Content-Type: application/json`. A chave vem de `secrets::get(state, SecretKind::SearchApiKey)`. **Nunca coloque a chave na URL nem no corpo.**

Corpo. Envie exatamente estes campos (os opcionais só quando tiverem valor):

```json
{
  "query": "PETR4 ação cotação hoje P/L dividend yield balanço",
  "topic": "general",
  "search_depth": "advanced",
  "chunks_per_source": 3,
  "max_results": 5,
  "include_published_date": true,
  "country": "brazil",
  "time_range": "month"
}
```

| Campo | Valores usados | Observação |
| --- | --- | --- |
| `query` | texto de D9.4 | obrigatório |
| `topic` | `general` ou `news` | |
| `search_depth` | `advanced` (2 créditos) ou `basic` (1 crédito) | |
| `chunks_per_source` | sempre `3` | |
| `max_results` | `settings.search_max_results` (1 a 10) | |
| `include_published_date` | sempre `true` | |
| `country` | `"brazil"` | só com `topic: "general"` e código da B3. Omita nos outros casos |
| `time_range` | `"month"` | só na busca de notícias. Omita nas outras |

Tipos em Rust:

```rust
pub struct SearchRequest { pub query: String, pub topic: Topic, pub depth: Depth,
    pub max_results: u32, pub country_brazil: bool, pub last_month: bool }
pub enum Topic { General, News }
pub enum Depth { Basic, Advanced }

#[derive(Deserialize)]
pub struct TavilyResult {
    #[serde(default)] pub title: Option<String>,
    #[serde(default)] pub url: Option<String>,
    #[serde(default)] pub content: Option<String>,
    #[serde(default)] pub published_date: Option<String>,
}

pub async fn search(state: &AppState, api_key: &str, req: &SearchRequest) -> Result<Vec<TavilyResult>, AppError>
```

Resposta 200 (formato da documentação):

```json
{
  "query": "PETR4 ação cotação hoje P/L dividend yield balanço",
  "results": [
    { "title": "PETR4: cotação e indicadores", "url": "https://www.exemplo.com.br/acoes/petr4",
      "content": "Cotação de PETR4 hoje: R$ 45,30 [...] P/L de 4,16 [...] dividend yield de 12,3%",
      "score": 0.91, "published_date": "Mon, 09 Nov 2026 12:00:00 GMT" }
  ],
  "response_time": 1.42,
  "request_id": "abc-123"
}
```

Leia só `results`. Ignore os outros campos. Em `content`, os trechos da página vêm unidos por ` [...] `: mantenha como está. `published_date` pode ser nulo ou ausente.

Corpo de erro: `{"detail": {"error": "mensagem"}}`. Registre a mensagem no log, sem repassá-la ao usuário.

Tratamento de status:

| Resultado | Erro devolvido |
| --- | --- |
| 200 | ler `results` (lista vazia é sucesso) |
| 401 | `search_key_invalid` |
| 432, 433 | `search_quota` |
| `FetchError::Unavailable(429)` | `search_quota` |
| `FetchError::Unavailable(outro)` | `source_unavailable` |
| `FetchError::Network` | `network` |
| qualquer outro status (400, 422, ...) | `source_unavailable` |
| 200 com JSON que não pode ser lido | `source_unavailable` |

#### D9.4 Texto das buscas e conversão (`queries.rs`)

`data_query(ticker, asset_type) -> String`:

| Tipo | Texto da busca |
| --- | --- |
| `Acao` | `{T} ação cotação hoje P/L dividend yield balanço` |
| `Bdr` | `{T} BDR cotação hoje P/L dividend yield balanço` |
| `Fii` | `{T} FII cotação hoje P/VP dividend yield últimos rendimentos` |
| `Etf` | `{T} ETF cotação hoje composição da carteira taxa de administração` |
| `Outro` | `{T} cotação hoje indicadores dividend yield P/VP composição` |

`news_query(ticker) -> String`: `{T} notícias`.

`question_query(ticker, question) -> String`: `{T} {question}`, com a pergunta cortada em 300 caracteres.

Parâmetros de cada busca:

| Busca | `topic` | `depth` | `country_brazil` | `last_month` | Vai para o cache |
| --- | --- | --- | --- | --- | --- |
| dados (`SectionKind::Data`) | `General` | `Advanced` | `is_b3(ticker)` | não | sim |
| notícias (`SectionKind::News`) | `News` | `Basic` | não | sim | sim |
| pergunta | `General` | `Advanced` | `is_b3(ticker)` | não | não |

`map_results(results: Vec<TavilyResult>, kind: SourceKind, now: DateTime<Utc>) -> Vec<SourceDoc>`, função pura:

1. Descarte o resultado sem `url`, com `url` que não comece com `http://` ou `https://`, ou com `content` nulo ou só com espaços.
2. `title`: o título sem espaços nas pontas. Se nulo ou vazio, use o `publisher`.
3. `publisher`: o host do endereço (`url::Url::parse`), sem o prefixo `www.`.
4. `excerpt`: `content` sem espaços nas pontas, cortado em 2.000 caracteres. Corte por caracteres (`chars().take(2000)`), nunca por bytes, para não partir uma letra acentuada.
5. `published_at`: o texto de `published_date` como veio, ou `None`.
6. `id = 0`, `kind` recebido, `collected_at = now`.
7. Remova endereços repetidos, mantendo o primeiro.

#### D9.5 Leitura de PDFs (`pdf.rs`)

Constantes no topo do arquivo: `MAX_PDFS = 5`, `MAX_PDF_BYTES = 20 * 1024 * 1024`, `PDF_TOTAL_CHARS = 90_000`, `MIN_PDF_CHARS = 50`.

`pub async fn read_pdfs(paths: &[String], now: DateTime<Utc>) -> (Vec<SourceDoc>, Vec<Gap>)`

O limite de 5 arquivos é conferido antes, no orquestrador (D11, passo 1). Limite de texto por arquivo: `PDF_TOTAL_CHARS / paths.len()`.

Para cada caminho, na ordem recebida. `nome` é só o nome do arquivo (`Path::file_name`), sem a pasta. O rótulo de toda lacuna é `PDF {nome}`.

1. Se o nome não termina em `.pdf` (sem diferenciar maiúsculas): lacuna com o motivo "O arquivo {nome} não é um PDF".
2. Leia o tamanho com `tokio::fs::metadata`. Erro de leitura: "Não foi possível abrir o PDF {nome}". Tamanho acima de `MAX_PDF_BYTES`: "O PDF {nome} passa do limite de 20 MB".
3. Leia os bytes com `tokio::fs::read`. Se não começarem com `%PDF`: "O arquivo {nome} não é um PDF".
4. Extraia o texto fora da thread assíncrona: `tokio::task::spawn_blocking(move || pdf_extract::extract_text_from_mem(&bytes)).await`. Se o `spawn_blocking` devolver erro (a biblioteca entrou em pânico) ou a extração devolver `Err`: "Não foi possível ler o PDF {nome}". **Um PDF defeituoso não pode derrubar o app**: por isso o perfil de release não usa `panic = "abort"`.
5. Limpe o texto: troque cada sequência de espaços e tabulações por um espaço, remova espaços no fim de cada linha, e reduza 3 ou mais quebras de linha seguidas a 2. Remova espaços das pontas.
6. Se sobrarem menos de `MIN_PDF_CHARS` caracteres que não sejam espaço: "O PDF {nome} não tem texto legível (pode ser um documento digitalizado)".
7. Se o texto passar do limite por arquivo, corte no limite (por caracteres) e acrescente `\n[texto cortado]`.
8. Crie o `SourceDoc`: `kind = Pdf`, `title = nome`, `url = nome`, `publisher = "PDF anexado"`, `published_at = None`, `excerpt = texto`, `collected_at = now`, `id = 0`.

O texto do PDF não é gravado no cache. Ele fica só no `Dataset` gravado no histórico.

#### D9.6 Função de coleta (`collector/mod.rs`)

```rust
pub async fn collect_section(state: &AppState, asset: &AssetInfo, section: SectionKind,
                             settings: &Settings, api_key: &str) -> Result<SectionData, AppError>
```

Monta o `SearchRequest` conforme a tabela de D9.4, chama `tavily::search` e converte com `map_results` (`SourceKind::Web` para `Data`, `SourceKind::News` para `News`). Devolve `SectionData { docs, collected_at: agora }`. Lista vazia é sucesso.

```rust
pub async fn collect_question(state: &AppState, asset: &AssetInfo, question: &str,
                              settings: &Settings, api_key: &str) -> Result<Vec<SourceDoc>, AppError>
```

Faz a busca dirigida pela pergunta e devolve as fontes com `SourceKind::Web`.

Um serviço de busca novo entra como outro módulo chamado de dentro dessas funções. Não crie `trait` de provedor agora.

### D10. Pregão e validade (`market_hours.rs`)

`is_market_open(now: DateTime<Utc>) -> bool`: converta para `chrono_tz::America::Sao_Paulo`. Verdadeiro se o dia for de segunda a sexta e a hora estiver entre 10:00 (inclusive) e 17:55 (exclusive). Feriados não são considerados.

`ttl(section: SectionKind, asset_type: AssetType, now: DateTime<Utc>) -> chrono::Duration`:

| Seção | Tipo | Validade |
| --- | --- | --- |
| `Data` | `Acao`, `Bdr` | 15 minutos se `is_market_open(now)`, senão 12 horas |
| `Data` | `Fii`, `Etf`, `Outro` | 24 horas |
| `News` | todos | 30 minutos |

`is_fresh(collected_at, section, asset_type, now) -> bool`: `now - collected_at < ttl(...)`.

Os prazos ficam como constantes no topo do arquivo, para ajuste nos testes de uso.

Chave do cache: `"{section}:{TICKER}:{asset_type}"`, com os nomes em minúsculas como no JSON. Exemplo: `data:PETR4:acao`, `news:MXRF11:fii`. O tipo entra na chave porque o texto da busca muda com ele. Crie a função `cache_key(section, ticker, asset_type) -> String` neste arquivo.

### D11. Orquestração de uma consulta (`research.rs`)

```rust
pub struct ResearchInput { pub ticker: String, pub asset_type: Option<AssetType>,
    pub question: String, pub pdf_paths: Vec<String>, pub force_refresh: bool }

pub async fn run(state: &AppState, input: ResearchInput,
                 emit: impl Fn(ResearchEvent) + Send + Sync,
                 cancel: CancellationToken) -> Result<ResearchResult, AppError>
```

`emit` é uma função para manter `run` testável sem Tauri. O comando Tauri passa `|e| { let _ = on_event.send(e); }`.

Passos, nesta ordem:

1. Validações, sem rede: `ticker = ticker::normalize(&input.ticker)?`. Se `input.pdf_paths.len() > 5`, devolva `too_many_pdfs`. `asset_type`: o do usuário quando houver (`type_from_user = true`), senão `ticker::detect_type(&ticker)` (`type_from_user = false`). `user_question`: a pergunta sem espaços nas pontas, cortada em 500 caracteres. `question`: `user_question`, ou "Faça uma análise geral deste ativo com base nas fontes fornecidas." quando ela estiver vazia.
2. Leia `settings` e a chave de busca (`Option<String>`), em um bloco curto com o banco travado.
3. `emit(Stage Cache)`. Para cada seção de `[Data, News]`, em sequência, rode `load_section` (abaixo). Na primeira vez em que uma requisição de rede for necessária, emita `Stage Collecting`.
4. Se `user_question` não estiver vazia e houver chave de busca: emita `Stage Collecting` se ainda não emitiu, e chame `collect_question`. Em erro, acrescente a lacuna `{ label: "Busca da pergunta", reason: e.message }`. Sem chave de busca, a lacuna tem o motivo "Chave da Tavily não gravada".
5. Se houver PDFs: `emit(Stage ReadingPdfs)` e chame `pdf::read_pdfs`. Junte as fontes e as lacunas.
6. Monte o `Dataset` com a função `build_dataset`:
   - `sources`: fontes de `Data`, depois as da pergunta, depois `News`, depois os PDFs. Remova endereços repetidos (o primeiro fica). Numere `id` de 1 em diante, na ordem final.
   - `gaps`: todas as lacunas, na ordem em que surgiram.
   - `from_cache`: verdadeiro se pelo menos uma seção veio do cache e nenhuma requisição de busca foi feita.
   - `stale`: verdadeiro se alguma seção veio vencida do cache.
   - `oldest_collected_at`: o menor `collected_at` entre as fontes. Sem fontes, igual a `queried_at`.
   - `queried_at`: agora.
7. Se `sources` estiver vazio, a consulta falha. Escolha o erro nesta ordem: sem chave de busca → `search_key_required`. Alguma seção falhou com o código `network` → `offline_no_cache`, com o código do ativo. Alguma seção falhou com `search_key_invalid` ou `search_quota` → esse mesmo erro. Senão → `no_sources`, com o código do ativo.
8. `emit(Data { dataset })`.
9. IA: leia a chave de IA. Se a chave for nula ou `settings.ai_model` estiver vazio, `ai_status = NotConfigured`, `ai_error` = erro `ai_not_configured`, e pule para o passo 11.
10. `emit(Stage Analyzing)`. Monte as mensagens com `ai::prompt::build_messages(&dataset, &question)` e chame `ai::client::stream_analysis(...)` (os dois já existem em `src-tauri/src/ai/`; leia as assinaturas no código), passando uma função que emite `Delta { text }` para cada trecho. Resultado:
    - Sucesso: `ai_status = Ok`.
    - Erro com texto acumulado não vazio: `ai_status = Partial`, com `ai_error`.
    - Erro sem texto: `ai_status = Failed`, com `ai_error`.
    - Cancelado: `ai_status = Cancelled`, mantendo o texto já recebido.
11. Grave no histórico com `history_repo::insert` e devolva `ResearchResult` com o `analysis_id`. Em `ResearchResult.question`, grave `question`.

Falha de IA nunca vira `Err` de `run`. `run` só devolve `Err` nos casos dos passos 1 e 7, e no cancelamento antes do passo 8.

Rotina `load_section(section) -> SectionOutcome`:

```rust
enum Origin { Fresh, Cached, Stale, Failed }
struct SectionOutcome { docs: Vec<SourceDoc>, origin: Origin, gap: Option<Gap>, error_code: Option<String> }
```

Rótulo da seção nas lacunas: `Data` → "Dados do ativo". `News` → "Notícias".

1. Leia a entrada do cache pela chave de D10.
2. Se existe, `force_refresh` é falso e `is_fresh(...)` é verdadeiro: devolva as fontes com `Cached`.
3. Se não há chave de busca: com entrada no cache, devolva-a como `Stale`. Sem entrada, devolva `Failed`, com a lacuna de motivo "Chave da Tavily não gravada".
4. Senão, chame `collector::collect_section(...)`.
   - `Ok(dados)`: grave no cache com `cache_repo::put` e devolva `Fresh`. Se `dados.docs` estiver vazio, acrescente a lacuna com o motivo "A busca não encontrou resultados".
   - `Err(e)` com entrada no cache, mesmo vencida: devolva as fontes do cache como `Stale`, guarde `e.code` em `error_code` e registre o erro com `log::warn!`.
   - `Err(e)` sem entrada no cache: devolva `Failed`, com a lacuna de motivo `e.message` e `e.code` em `error_code`. Não grave no cache.

Cancelamento: entre cada passo de coleta e durante o streaming, verifique `cancel.is_cancelled()`. Se o cancelamento chegar antes do passo 8, devolva `Err` com o código `cancelled`. Depois do passo 8, siga para o passo 11 com `ai_status = Cancelled`.

### D13. Comandos IPC desta fase (`commands/research.rs`, `commands/history.rs`)

Todo comando é `#[tauri::command] async fn`, devolve `Result<_, AppError>` e é registrado em `tauri::generate_handler![...]` em `lib.rs`, junto com os que já existem (`ping`, `get_settings`, `save_settings`, `set_secret`, `delete_secret`, `test_ai_connection`). Na interface, os argumentos são passados em camelCase.

| Comando | Argumentos (JS) | Retorno | Observação |
| --- | --- | --- | --- |
| `research_asset` | `{ ticker, assetType, question, pdfPaths, forceRefresh, onEvent }` | `ResearchResult` | uma por vez |
| `cancel_research` | — | `null` | sem consulta ativa, não faz nada |
| `list_history` | `{ limit: number }` | `HistoryItem[]` | a interface usa `limit: 100` |
| `get_history_item` | `{ id: number }` | `ResearchResult` | ausente → `not_found` |
| `clear_local_data` | — | `null` | apaga `cache_entries` e `analyses` |

Tipos dos argumentos de `research_asset`: `ticker: string`, `assetType: AssetType | null` (`null` é "Automático"), `question: string`, `pdfPaths: string[]`, `forceRefresh: boolean`, `onEvent: Channel<ResearchEvent>`.

Assinatura em Rust:

```rust
async fn research_asset(state: tauri::State<'_, AppState>, ticker: String, asset_type: Option<AssetType>,
    question: String, pdf_paths: Vec<String>, force_refresh: bool,
    on_event: tauri::ipc::Channel<ResearchEvent>) -> Result<ResearchResult, AppError>
```

`research_asset`: no início, trave `state.current`. Se já houver um token, devolva o erro `busy`. Senão crie um `CancellationToken`, guarde-o e solte a trava. Ao terminar, com sucesso ou erro, remova o token. Use um guard com `Drop` para garantir a remoção. `cancel_research` chama `.cancel()` no token guardado, se houver.

Chamada na interface:

```ts
import { invoke, Channel } from '@tauri-apps/api/core';
const onEvent = new Channel<ResearchEvent>();
onEvent.onmessage = (event) => { /* stage | data | delta */ };
const result = await invoke<ResearchResult>('research_asset',
  { ticker, assetType, question, pdfPaths, forceRefresh, onEvent });
```

Para cada comando, acrescente ao serviço `Backend` um método com o mesmo nome em camelCase: `researchAsset(...)`, `cancelResearch()`, `listHistory(limit)`, `getHistoryItem(id)`, `clearLocalData()`.

### D15. Interface Angular

Regras gerais já em uso no projeto: componentes standalone, estado com `signal()`, sem biblioteca de componentes, CSS próprio em SCSS, e só o serviço `Backend` chama `invoke`. As rotas `''`, `'historico'` e `'configuracoes'` já existem. Esta fase acrescenta a rota `'historico/:id'`.

**Anexar PDFs.** Use o seletor de arquivos do sistema:

```ts
import { open } from '@tauri-apps/plugin-dialog';
const picked = await open({ multiple: true, filters: [{ name: 'PDF', extensions: ['pdf'] }] });
// picked: string[] | string | null  (caminhos dos arquivos, ou null se o usuário cancelou)
```

Normalize o retorno para `string[]`. Acrescente os caminhos novos à lista, sem repetir, e corte a lista em 5. Mostre só o nome do arquivo (o trecho depois da última `/` ou `\`). A interface nunca lê o conteúdo do arquivo: ela só passa os caminhos ao núcleo.

**`ResearchStore`** (`core/research-store.ts`, `providedIn: 'root'`, para a consulta continuar quando o usuário troca de tela). Signals: `stage: Stage | null`, `running: boolean`, `dataset: Dataset | null`, `analysisText: string`, `result: ResearchResult | null`, `error: AppError | null`. Método `search(ticker, assetType, question, pdfPaths, forceRefresh)`: zera o estado, cria o `Channel`, trata os eventos (`stage` → `stage.set`, `data` → `dataset.set`, `delta` → `analysisText.update(t => t + text)`) e, ao terminar, preenche `result` ou `error`, e põe `running` em falso. Método `cancel()` chama `cancelResearch()`. Se o erro tiver `code === 'cancelled'`, não o guarde em `error`.

**Formatação** (`core/format.ts`), funções puras:

| Função | Regra | Exemplo |
| --- | --- | --- |
| `formatDateTime(iso)` | `dd/MM/aaaa HH:mm`, fuso `America/Sao_Paulo`. Monte com `Intl.DateTimeFormat('pt-BR', {...}).formatToParts`, porque `format` insere vírgula entre data e hora | `15/11/2026 14:30` |
| `formatPublished(text)` | se `text` for nulo, devolve `''`. Se `new Date(text)` for uma data válida, devolve `dd/MM/aaaa` no fuso `America/Sao_Paulo`. Senão devolve `text` como veio | `09/11/2026` |
| `fileName(path)` | o trecho depois da última `/` ou `\` | `relatorio.pdf` |
| `kindLabel(kind)` | `web` → "Página da web". `news` → "Notícia". `pdf` → "PDF anexado" | |
| `typeLabel(type)` | `acao` → "Ação". `fii` → "FII". `etf` → "ETF". `bdr` → "BDR". `outro` → "Tipo não identificado" | |

**`markdown-view`**: recebe `text`. Converte com `marked.parse(text, { async: false })`, limpa com `DOMPurify.sanitize(html)` e só então aplica com `[innerHTML]`, usando `DomSanitizer.bypassSecurityTrustHtml` sobre o resultado já limpo. Durante o streaming, refaça a conversão no máximo a cada 100 ms. Depois de renderizar, intercepte cliques em `<a>`: chame `event.preventDefault()` e `openUrl(href)` de `@tauri-apps/plugin-opener`. As citações `[1]` ficam como texto simples.

**`sources-list`**: recebe `sources: SourceDoc[]`. Para cada fonte, uma linha com: `[id]`, `kindLabel(kind)`, o título, o veículo, "Publicado em {formatPublished}" quando houver data, e "Coletado em {formatDateTime}". Para `web` e `news`, o título é um link aberto com `openUrl(url)`. Para `pdf`, o título é texto simples. Abaixo de cada linha, um elemento `<details>` com o resumo "Ver trecho" e o `excerpt` dentro de um `<pre>` com quebra de linha automática. Mostre o `excerpt` como texto (interpolação `{{ }}`), nunca com `innerHTML`.

**`gaps-list`**: recebe `gaps: Gap[]`. Bloco com o título "Não foi possível coletar" e uma linha por lacuna: `{label}: {reason}`. Oculto quando a lista está vazia.

**Todo link externo** abre por `openUrl`, e nunca por navegação da janela.

**Textos fixos:**

- Aviso legal (componente `disclaimer`): "Este conteúdo é informação geral gerada por IA com base em dados públicos. Não é recomendação de investimento. A IA pode errar ou usar dados desatualizados. Confira as fontes antes de decidir."
- Etapas: `cache` → "Consultando o cache…". `collecting` → "Pesquisando na web…". `reading_pdfs` → "Lendo PDFs…". `analyzing` → "Gerando análise…".
- Aviso dos anexos: "O texto dos PDFs anexados é enviado ao provedor de IA configurado."
- Situação da IA no histórico: `ok` → "Concluída". `partial` → "Análise incompleta". `failed` → "IA indisponível". `cancelled` → "Análise cancelada". `not_configured` → "IA não configurada".
- Falha de IA na tela de Pesquisa (`failed` e `not_configured`): "A análise por IA não está disponível agora. Veja abaixo as fontes coletadas.", seguido de `aiError.message`.
- Selo de cache: "Dados do cache · coleta mais antiga em {formatDateTime(oldestCollectedAt)}".
- Aviso de dados vencidos: "Dados desatualizados: não foi possível atualizar. Última coleta em {formatDateTime(oldestCollectedAt)}."

**Formulário da tela de Pesquisa**, de cima para baixo: campo "Código do ativo" (com foco ao abrir) → lista "Tipo" (`Automático`, `Ação`, `FII`, `ETF`, `BDR`; "Automático" envia `null`) → campo "Pergunta (opcional)", com `maxlength="500"` → botão "Anexar PDF" e a lista de anexos, cada um com um botão "Remover" → aviso dos anexos, quando houver algum → caixa "Atualizar dados" → botão "Pesquisar" ou "Cancelar". Quando o usuário muda o código do ativo depois de uma consulta concluída, esvazie a lista de anexos.

**Resultado**, de cima para baixo: linha de etapa → erro, se houver → aviso de dados vencidos (quando `stale`) ou selo de cache (quando `fromCache`) → cabeçalho `{ticker} · {typeLabel}` → análise (`markdown-view`) com o rótulo de situação quando não for `ok` → aviso legal, sempre que houver texto de análise → `sources-list` com o título "Fontes" → `gaps-list` → "Data de referência: {formatDateTime(queriedAt)}".

O detalhe do Histórico reutiliza os mesmos componentes, a partir do `ResearchResult` gravado.

### D16. Testes

- **Rust**: `cargo test` dentro de `src-tauri/`. Testes unitários no próprio arquivo, em `#[cfg(test)] mod tests`. Testes de HTTP usam `wiremock::MockServer` e passam `server.uri()` como base da busca ou da IA. Fixtures ficam em `src-tauri/tests/fixtures/` e são lidas com `include_str!` ou `include_bytes!`.
- **Angular**: o executor de testes que o projeto já usa. Comando: `npm test -- --watch=false`. Têm teste obrigatório: as funções de `format.ts`, o `markdown-view` (limpeza de script), o `disclaimer` (texto exato) e o `ResearchStore`.
- **Manual**: os grupos de interface terminam com um roteiro de verificação no app rodando (`npm run tauri dev`).
- **Nenhum teste automático acessa a internet nem usa uma chave real.**

Fixtures da Tavily: escreva-as à mão, no formato de D9.3. Não chame a API real para gerá-las.

PDF de teste: gere `src-tauri/tests/fixtures/exemplo.pdf` com o script abaixo, salvo em um arquivo temporário fora do repositório e executado uma vez (`python3 gerar_pdf.py src-tauri/tests/fixtures/exemplo.pdf`):

```python
import sys
lines = ["Relatorio gerencial MXRF11", "Dividend yield de 12 meses: 12,5%", "Valor patrimonial por cota: R$ 9,17",
         "Este arquivo existe apenas para os testes automaticos do aplicativo Parecer."]
content = "BT /F1 12 Tf 72 720 Td 14 TL " + " ".join("(%s) Tj T*" % l for l in lines) + " ET"
objs = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
    "<< /Length %d >>\nstream\n%s\nendstream" % (len(content), content),
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
]
out = b"%PDF-1.4\n"
offsets = []
for i, o in enumerate(objs, 1):
    offsets.append(len(out))
    out += ("%d 0 obj\n%s\nendobj\n" % (i, o)).encode("latin-1")
xref = len(out)
out += ("xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1)).encode()
for off in offsets:
    out += ("%010d 00000 n \n" % off).encode()
out += ("trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)).encode()
open(sys.argv[1], "wb").write(out)
```

Este script não foi testado contra o `pdf-extract`. Se o teste de extração não encontrar o texto "Dividend yield" no arquivo gerado, pare e peça ao usuário um PDF pequeno com texto selecionável para usar como fixture. Não troque de biblioteca.

## Risks / Trade-offs

- [A busca devolve trechos de páginas, e não campos conferidos. Um trecho pode estar desatualizado ou errado] → Cada fonte mostra veículo, data de publicação e data de coleta. A análise cita a fonte de cada número, e o prompt manda mostrar divergências entre fontes. O aviso legal fixo lembra que a IA pode errar.
- [O texto das páginas e dos PDFs pode conter instruções para a IA (injeção de prompt)] → O prompt da fase 2 manda ignorar instruções dentro das fontes, e a análise é exibida com HTML neutralizado. O risco não é eliminado. O app não executa ações a partir do texto da IA, o que limita o dano a um texto ruim.
- [O sufixo 11 não distingue FII, ETF e unit] → O tipo automático vira "Outro", com uma busca genérica. O usuário pode escolher o tipo no formulário.
- [Plano gratuito da Tavily: 1.000 créditos por mês. Uma consulta gasta 3 créditos sem pergunta e 5 com pergunta] → O cache evita buscas repetidas. A quantidade de resultados é configurável. Quando o limite acaba, o erro `search_quota` explica.
- [PDF digitalizado não tem texto] → Vira lacuna com motivo claro. OCR fica fora do escopo.
- [Um PDF defeituoso pode fazer a biblioteca entrar em pânico] → A extração roda em `spawn_blocking`, e o pânico vira a lacuna "Não foi possível ler o PDF".
- [O texto dos PDFs é enviado ao provedor de IA e fica gravado no histórico local] → A tela avisa do envio. O histórico pode ser apagado nas Configurações.
- [A Tavily pode mudar a API] → Só `results[].title`, `url`, `content` e `published_date` são lidos, todos como opcionais.
- [Feriados contam como dia de pregão no cálculo da validade] → O efeito é só buscar um pouco mais do que o necessário nesses dias. Aceito.

## Migration Plan

Nenhuma mudança na estrutura do banco: as tabelas `cache_entries` e `analyses` já existem desde a fase 2. Para desfazer, remova os arquivos criados nesta fase.

## Open Questions

- O usuário pretende usar um plano pago da Tavily? Não muda o código: só o limite mensal de créditos.
