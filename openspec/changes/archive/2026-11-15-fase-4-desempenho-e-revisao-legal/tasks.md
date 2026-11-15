# Tasks

> **Regras para quem implementa**
>
> 1. Esta é a fase 4 de 4. Pré-requisito: as fases 1, 2 e 3 estão implementadas e a pesquisa de `PETR4` funciona em `npm run tauri dev`. Se não funcionar, pare e avise o usuário.
> 2. Faça as tarefas na ordem.
> 3. Leia `design.md` (D18 e D19) antes de começar.
> 4. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 5. Se uma meta medida não for atingida, registre os números e avise o usuário. Não mude a meta nem reescreva partes do app por conta própria.
> 6. Não altere versões de dependências. Nunca escreva uma chave ou token real em arquivo algum.
> 7. Rode os comandos a partir da raiz do repositório, salvo quando a tarefa indicar `src-tauri/`.
> 8. Marque a caixa da tarefa (`- [x]`) logo depois de concluir cada uma.

## 1. Desempenho e tamanho do instalador (spec app-shell)

- [x] 1.1 Gerar o build de release com `npm run tauri build`. Verificar: o comando termina sem erro e existe um arquivo `.deb` em `src-tauri/target/release/bundle/deb/`.
- [x] 1.2 Medir o instalador com `ls -l src-tauri/target/release/bundle/deb/*.deb` e registrar o tamanho em `docs/medicoes.md`. Verificar: o arquivo tem menos de 20 MB. Se tiver mais, conferir o bloco `[profile.release]` e o tamanho de `dist/` antes de qualquer outra mudança, e relatar ao usuário se continuar acima.
- [x] 1.3 Medir a abertura conforme o design D18: adicionar em `lib.rs` um `log::info!` com o tempo decorrido desde o início de `run()` no momento em que a interface chama um comando novo `app_ready` (sem argumentos, chamado uma vez no `ngOnInit` do componente raiz). Abrir o binário de release 5 vezes e registrar as 5 medições e a mediana em `docs/medicoes.md`, com a descrição da máquina. Verificar: a mediana é menor que 2 segundos. Se não for, relatar ao usuário com os números, sem alterar a meta.
- [x] 1.4 Verificar a resposta da interface durante uma consulta no build de release: iniciar uma pesquisa e navegar entre as três telas. Registrar em `docs/medicoes.md` se alguma troca de tela teve atraso perceptível. Verificar: nenhuma troca de tela trava enquanto a coleta ou a análise roda.
- [x] 1.5 Rodar o conjunto completo de testes: `cargo test` em `src-tauri/` e `npm test -- --watch=false` na raiz. Verificar: os dois terminam sem falhas.

## 2. Segurança e avisos legais (specs settings-secrets, ai-analysis, asset-research e data-collection, já arquivadas em `openspec/specs/`)

- [x] 2.1 Conferir a regra "rede somente pelo núcleo": `grep -rn "fetch(\|XMLHttpRequest\|HttpClient" src/app` não encontra nenhum uso, e a `csp` de `tauri.conf.json` tem `connect-src` apenas com `ipc:` e `http://ipc.localhost`. Verificar: o `grep` não devolve linhas.
- [x] 2.2 Conferir que nenhuma chave vai para disco ou log: `grep -rn "api_key=\|token=" src-tauri/src` não encontra URL montada com chave; nenhuma chamada a `log::` em `src-tauri/src` inclui chave, cabeçalho `Authorization`, corpo de requisição ou texto de PDF; o campo `url` de uma fonte PDF guarda só o nome do arquivo. Verificar: revisão registrada em `docs/revisao-seguranca.md`, com o resultado de cada um dos três itens.
- [x] 2.3 Conferir o aviso legal: o componente `disclaimer` aparece na tela de Pesquisa e no detalhe do Histórico sempre que há análise, parcial ou completa, e o texto é idêntico ao da spec `ai-analysis`. Verificar: `grep -rn "app-disclaimer\|<app-disclaimer" src/app` (ou o seletor gerado) mostra o uso nas duas telas.
- [x] 2.4 Revisar os termos de uso da Tavily e registrar em `docs/fontes.md`: endereço dos termos, data da leitura, o que permitem e o que restringem (uso comercial, limites, exibição dos trechos, atribuição). Registrar também que o conteúdo mostrado vem de sites de terceiros, citados por endereço em cada consulta. Verificar: o arquivo existe com esses pontos. Se os termos não permitirem o uso feito pelo app, pare e relate ao usuário antes de qualquer mudança.
- [x] 2.5 Completar o `README.md` com: como obter e gravar a chave da Tavily, o limite do plano gratuito e quantos créditos uma consulta gasta, como configurar o provedor de IA, como anexar PDFs e seus limites, o aviso de que o texto dos PDFs é enviado ao provedor de IA, onde ficam os dados locais e como apagá-los, o aviso de que os números vêm de páginas da web e devem ser conferidos nas fontes, e o aviso de que o app não é recomendação de investimento. Verificar: cada um desses oito itens tem uma seção ou parágrafo no README.

## 3. Fechamento da fase

- [x] 3.1 Conferir que os três documentos existem e estão preenchidos: `docs/medicoes.md`, `docs/revisao-seguranca.md` e `docs/fontes.md`. Verificar: `ls docs/` lista os três, e nenhum tem seção vazia.
- [x] 3.2 Validar a change com `openspec validate fase-4-desempenho-e-revisao-legal --strict`. Verificar: o comando termina sem erros.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` depois que o usuário revisar as medições e as revisões.
- Abrir uma change futura para builds de Windows e macOS, se o usuário decidir distribuir nesses sistemas.
- Abrir uma change futura para uma segunda fonte de dados (ações no exterior ou dados abertos da CVM), se o usuário quiser.
