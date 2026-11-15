# Revisão de segurança

Data: 15/11/2026. Revisão do código da versão 0.1.0.

## 1. Rede somente pelo núcleo

Comando:

```bash
grep -rn "fetch(\|XMLHttpRequest\|HttpClient" src/app
```

Resultado: nenhuma linha. A interface não faz requisições de rede por conta própria.
Ela só chama o núcleo por `invoke`, no serviço `Backend` (`src/app/core/backend.ts`).

A política de segurança de conteúdo em `src-tauri/tauri.conf.json` é:

```
default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self' data:; connect-src ipc: http://ipc.localhost
```

`connect-src` libera só `ipc:` e `http://ipc.localhost`, ou seja, o canal IPC do Tauri.
Links externos abrem no navegador do sistema por `openUrl`, e não na janela do app.

## 2. Chaves fora de disco e de log

Comandos:

```bash
grep -rn "api_key=\|token=" src-tauri/src
grep -rn "log::" src-tauri/src
```

Resultado:

- **Nenhuma URL montada com chave.** O primeiro `grep` não devolve linhas. A chave da IA vai
  só no cabeçalho `Authorization` (`ai/client.rs`, `bearer_auth`), e a da Tavily também
  (`collector/tavily.rs`). Um teste com servidor falso confere que a chave da Tavily não
  aparece na URL nem no corpo da requisição.
- **Nenhum log com chave, cabeçalho, corpo ou texto de PDF.** Revisei as chamadas a `log::`
  uma a uma:
  - registram só o tipo da chave (`ai_api_key`), o erro do cofre, o status HTTP, a mensagem
    de erro da busca e erros de rede sem a URL (`without_url()`);
  - `collector/pdf.rs` registra só a mensagem de erro da biblioteca, sem o texto extraído;
  - `db/mod.rs` registra o erro do SQLite, que não inclui os valores gravados.
- **Chave fora do disco.** As chaves ficam no cofre do sistema. Quando o cofre não existe
  (por exemplo, no WSL2), ficam só na memória da sessão (`session_secrets`), nunca no
  `parecer.db`. Na fase 2, conferi que `sk-teste-123` não aparece no banco nem no log
  depois de ser gravada.
- **URL da fonte PDF.** `collector/pdf.rs` grava em `url` e `title` só o nome do arquivo
  (`Path::file_name`), sem a pasta. Isso é coberto pelo teste `pdf::tests::le_exemplo`.

## 3. Aviso legal presente

Comando:

```bash
grep -rn "app-disclaimer" src/app
grep -rn "app-result-view" src/app --include=*.html
```

Resultado: `<app-disclaimer />` é usado em `shared/result-view/result-view.html` e aparece
sempre que há texto de análise, parcial ou completo. O `result-view` é usado nas duas telas:

- tela de Pesquisa: `features/research/research.html`
- detalhe do Histórico: `features/history/history-detail/history-detail.html`

O texto do componente é idêntico ao da spec `ai-analysis`, e o teste
`disclaimer.spec.ts` confere o texto exato:

> Este conteúdo é informação geral gerada por IA com base em dados públicos. Não é
> recomendação de investimento. A IA pode errar ou usar dados desatualizados. Confira as
> fontes antes de decidir.
