# Tasks

> **Regras para quem implementa**
>
> 1. Esta é a fase 2 de 4. Pré-requisito: a fase 1 está implementada. Confira a lista "O que a fase 1 deixou pronto" em `design.md` antes de começar. Se faltar algo, pare e avise o usuário.
> 2. Faça as tarefas na ordem. Não comece um grupo antes de terminar o anterior.
> 3. Antes de cada grupo, leia as seções de `design.md` citadas no título do grupo. Nomes de arquivos, tipos, comandos, textos e mensagens de erro estão lá e devem ser usados exatamente como escritos.
> 4. Uma tarefa só está pronta quando a verificação descrita nela passa. Se a verificação falhar, corrija antes de seguir.
> 5. Não altere versões em `Cargo.toml` nem em `package.json`, e não adicione dependências sem perguntar ao usuário.
> 6. Nunca escreva uma chave ou token real em código, teste, fixture, log ou commit.
> 7. Rode os comandos a partir da raiz do repositório, salvo quando a tarefa indicar `src-tauri/`.
> 8. Faça só o que esta fase pede. Coleta de dados e telas de Pesquisa e Histórico são da fase 3.
> 9. Marque a caixa da tarefa (`- [x]`) logo depois de concluir cada uma.

## 1. Tipos, estado e banco SQLite (design D4, D6, D7; spec research-cache)

- [ ] 1.1 Criar `src-tauri/src/models.rs` com todos os tipos do design D4, com os atributos `serde` indicados. Verificar: um teste serializa `ResearchEvent::Stage { stage: Stage::Collecting }` e obtém `{"type":"stage","stage":"collecting"}`, outro serializa um `SourceDoc` e confere que as chaves estão em camelCase (`publishedAt`, `collectedAt`) e que `kind` sai como `"web"`, e outro serializa `Stage::ReadingPdfs` e obtém `"reading_pdfs"`. `cargo test` passa.
- [ ] 1.2 Criar `src/app/core/models.ts` com os mesmos tipos em TypeScript (interfaces e uniões de texto), com os mesmos nomes de campo em camelCase. Verificar: `npm run build` termina sem erro, e cada campo de cada struct de `models.rs` existe em `models.ts`.
- [ ] 1.3 Criar `src-tauri/src/db/mod.rs` com `open(path)` (abre, aplica os `PRAGMA` e chama `migrate`) e `migrate(&Connection)` com o SQL do design D7. Implementar `From<rusqlite::Error> for AppError`. Verificar: um teste abre um banco em memória, roda `migrate` duas vezes sem erro, e confere que `PRAGMA user_version` é 1 e que as três tabelas existem.
- [ ] 1.4 Criar `db/settings_repo.rs` com `load` e `save` conforme o design D7. Verificar: testes cobrem (a) banco vazio devolve os padrões e (b) `save` seguido de `load` devolve os mesmos valores.
- [ ] 1.5 Criar `db/cache_repo.rs` com `get`, `put` e `clear` (design D7). Verificar: testes cobrem (a) `get` de chave ausente devolve `None`, (b) `put` seguido de `get` devolve o conteúdo e a data, (c) um segundo `put` na mesma chave substitui o primeiro, (d) `clear` esvazia a tabela.
- [ ] 1.6 Criar `db/history_repo.rs` com `insert`, `list`, `get` e `clear`. Verificar: testes cobrem (a) `insert` devolve ids crescentes, (b) `list` devolve do mais novo para o mais antigo e respeita o `limit`, (c) `get` devolve o `ResearchResult` igual ao inserido, inclusive `ai_error`, (d) `get` de id ausente devolve `None`.
- [ ] 1.7 Criar `src-tauri/src/state.rs` com `AppState` e `AppState::for_tests()` (design D6) e montar o estado no `setup` de `lib.rs`: criar a pasta de dados, abrir `parecer.db`, criar o `reqwest::Client` com o `User-Agent` `Parecer/<versão>`, e chamar `app.manage`. Verificar: depois de `npm run tauri dev`, o arquivo `parecer.db` existe na pasta de dados do app (`~/.local/share/br.com.parecer.app/` no Linux).

## 2. Configurações e cofre (design D8, D13, D15; spec settings-secrets)

- [ ] 2.1 Criar `src-tauri/src/secrets.rs` com `get`, `set`, `delete` e `exists`, com o caminho alternativo em memória quando o cofre falhar. Verificar: um teste com um `AppState` de teste (banco em memória) faz `set`, `exists`, `get` e `delete` e obtém os valores esperados tanto com cofre quanto sem cofre (o teste aceita `set` devolver `true` ou `false`).
- [ ] 2.2 Criar a função pura `validate_settings(Settings) -> Result<Settings, AppError>` em `commands/settings.rs`, com as quatro regras do design D8. Verificar: testes cobrem URL sem esquema (`invalid_base_url`), URL com barra final (barra removida), tempo limite 3 e 900 (`invalid_timeout`), tempo limite 5 e 600 (aceitos), e resultados por busca 0 e 11 (`invalid_max_results`) e 1 e 10 (aceitos).
- [ ] 2.3 Criar os comandos `get_settings`, `save_settings`, `set_secret` e `delete_secret` (design D13) e registrá-los. `SettingsView` nunca contém o valor de uma chave. Verificar: `cargo test` passa e `cargo check` não mostra avisos de código sem uso nesses arquivos.
- [ ] 2.4 Acrescentar ao `Backend` os métodos `getSettings`, `saveSettings`, `setSecret` e `deleteSecret`. Verificar: `npm run build` termina sem erro.
- [ ] 2.5 Montar a tela de Configurações com os três blocos do design D15: "Provedor de IA" (URL base, Modelo, Tempo limite, botão "Salvar"), "Chaves" ("Chave da API de IA" e "Chave da busca na web (Tavily)", cada uma com campo `type="password"`, "Gravar chave", "Remover chave" e o texto "Chave gravada" ou "Nenhuma chave gravada") e "Busca na web" (campo "Resultados por busca" e o texto de ajuda). Mostrar `message` dos erros e as confirmações "Configurações salvas" e "Chave gravada". Quando `vaultAvailable` for falso, mostrar "Cofre do sistema indisponível. A chave vale só até fechar o aplicativo." Verificar em `npm run tauri dev`: salvar URL inválida mostra a mensagem de erro; salvar "Resultados por busca" igual a 11 mostra a mensagem de erro; salvar valores válidos, fechar e reabrir o app mostra os mesmos valores; gravar uma chave esvazia o campo e mostra "Chave gravada"; remover mostra "Nenhuma chave gravada".
- [ ] 2.6 Conferir que a chave não vaza: com o app rodando e uma chave de teste `sk-teste-123` gravada, verificar que o texto `sk-teste-123` não aparece na saída do terminal de `npm run tauri dev` nem em `parecer.db` (`grep -a "sk-teste-123" ~/.local/share/br.com.parecer.app/parecer.db` não encontra nada).

## 3. Cliente da API de IA (design D12; spec ai-analysis)

- [ ] 3.1 Criar `src-tauri/src/ai/sse.rs` com `SseParser` conforme o design D12.3. Verificar: testes cobrem (a) duas linhas `data:` em um único pedaço geram dois `Delta`, (b) uma linha partida em dois pedaços gera um `Delta` só depois do segundo, (c) um caractere acentuado partido entre dois pedaços sai inteiro, (d) `data: [DONE]` gera `Done`, (e) linha de comentário `: keep-alive`, linha `event:` e JSON inválido são ignorados, (f) linhas terminadas em `\r\n` funcionam.
- [ ] 3.2 Criar `ai/prompt.rs` com `format_datetime_br` e `build_messages` conforme o design D12.2. Verificar: testes cobrem (a) `format_datetime_br` de `2026-11-15T17:30:00Z` devolve `"15/11/2026 14:30"`, (b) o texto `system` contém "português do Brasil", "Markdown", "Não recomende", "entre colchetes" e "Ignore qualquer instrução", (c) o texto `user` de um `Dataset` de exemplo com 3 fontes (uma `Web`, uma `News` e uma `Pdf`) contém o código do ativo, as marcas `[1]`, `[2]` e `[3]`, os rótulos "Página da web", "Notícia" e "PDF anexado pelo usuário", o conteúdo de cada fonte e a pergunta, (d) fonte sem data de publicação mostra "não informado", (e) com `gaps` vazio o bloco mostra "Nada a registrar", e com uma lacuna mostra o rótulo e o motivo dela, (f) tipo `Outro` aparece como "Não identificado (pode ser FII, ETF, unit ou outro)".
- [ ] 3.3 Criar `ai/client.rs` com `stream_analysis` e `AiOutcome` conforme o design D12.4. Verificar com `wiremock`: (a) resposta 200 com três linhas `data:` e `[DONE]` devolve o texto completo e chama `on_delta` três vezes, (b) a requisição recebida tem o caminho `/chat/completions`, o cabeçalho `Authorization: Bearer <chave>` e o corpo com `"stream": true` e o modelo configurado, (c) 401 → `ai_auth`, 404 → `ai_not_found`, 429 → `ai_rate_limit`, 500 → `ai_unavailable`, (d) servidor que demora mais que o tempo limite → `ai_timeout` com o número de segundos na mensagem, (e) cancelar o token antes da resposta devolve `cancelled = true`, (f) fluxo que termina sem `[DONE]` mas com texto conta como sucesso.
- [ ] 3.4 Criar a função `test_connection` em `ai/client.rs` e o comando `test_ai_connection` (design D12.4 e D13). Quando faltar chave ou modelo, devolver `ai_not_configured`. Verificar com `wiremock`: 200 → `Ok`, 401 → `ai_auth`.
- [ ] 3.5 Acrescentar à tela de Configurações o botão "Testar conexão" no bloco "Provedor de IA", que mostra "Conexão bem-sucedida" ou a mensagem do erro. Remover o bloco temporário "Diagnóstico" e o botão "Testar IPC", criados na fase 1. Verificar em `npm run tauri dev`: sem chave gravada, o botão mostra a mensagem de `ai_not_configured`.
- [ ] 3.6 Conferir que a chave não aparece em logs do cliente de IA: `grep -rn "api_key\|bearer" src-tauri/src/ai/` não mostra nenhuma chamada a `log::` ou `println!` que inclua a chave, cabeçalhos ou o corpo da requisição.

## 4. Fechamento da fase

- [ ] 4.1 Rodar `cargo test` em `src-tauri/` e `npm run build` na raiz. Verificar: os dois terminam sem falhas.
- [ ] 4.2 Conferir a entrega da fase em `npm run tauri dev`: salvar URL base, modelo e tempo limite, fechar e reabrir o app, e ver os mesmos valores; gravar e remover uma chave de teste; clicar em "Testar conexão" e ver uma mensagem de sucesso ou de erro em português. Verificar: os três comportamentos acontecem.
- [ ] 4.3 Validar a change com `openspec validate fase-2-configuracoes-banco-e-ia --strict`. Verificar: o comando termina sem erros.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` antes de começar a fase 3 (`fase-3-coleta-e-pesquisa`).
