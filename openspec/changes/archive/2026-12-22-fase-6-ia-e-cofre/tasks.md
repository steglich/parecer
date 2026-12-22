# Tasks

> **Regras para quem implementa**
>
> 1. Pré-requisito: fase 5 implementada. `AppState` deve ter o campo `vault`; se não tiver, pare e avise o usuário.
> 2. Faça as tarefas na ordem e leia `design.md` (D23 a D27) antes de começar.
> 3. Uma tarefa só está pronta quando a verificação descrita nela passa.
> 4. Os testes usam servidor falso e cofre em memória. Nenhum teste acessa a internet. Nunca escreva uma chave real em arquivo algum.

## 1. Chamada à IA (spec ai-analysis)

- [x] 1.1 Remover `temperature` e `max_tokens` conforme D23. Verificar: testes conferem que o corpo da análise e o do teste de conexão têm só `model`, `stream` e `messages`.
- [x] 1.2 Traduzir 400, 402 e 413 conforme D26. Verificar: testes cobrem os quatro cenários novos da spec e um corpo de erro 400 que repete a chave falsa, que não aparece na mensagem.

## 2. Fim da análise (spec ai-analysis)

- [x] 2.1 Ampliar `SseParser` com `Finish`, `Error` e `finish()` conforme D24. Verificar: testes cobrem texto e motivo na mesma linha, evento `error` como objeto e como texto, `error: null` ignorado e última linha sem quebra.
- [x] 2.2 Aplicar em `stream_analysis` a tabela de D25. Verificar: há um teste para cada linha da tabela e um para queda de rede depois do motivo `stop`; o teste `fim_sem_done_com_texto` passa a esperar `ai_incomplete`.
- [x] 2.3 Cobrir em `research/tests.rs` uma consulta com erro no meio da resposta. Verificar: o resultado é `Partial`, com o texto recebido, e está gravado no histórico.

## 3. Chaves e cofre (spec settings-secrets)

- [x] 3.1 Atualizar `secrets.rs` conforme D27. Verificar: testes cobrem cofre indisponível detectado só pela leitura, cofre que volta a responder, remoção com e sem chave na memória, chave com espaços nas pontas e chave vazia sem apagar a anterior.
- [x] 3.2 Acrescentar `role` aos avisos em `settings.html` e testar a tela com um `Backend` falso. Verificar: testes cobrem o aviso de cofre ao abrir sem chave gravada, a mensagem de chave vazia e o campo esvaziado depois de gravar.
- [x] 3.3 Atualizar o `README.md`: aviso do cofre ao abrir as Configurações e aumento do tempo limite para modelos de raciocínio. Verificar: os dois pontos estão nas seções "Chave da Tavily" e "Provedor de IA".

## 4. Fechamento da fase

- [x] 4.1 Abrir o app sem serviço de cofre e entrar em Configurações sem gravar chave. Verificar: o aviso de cofre indisponível aparece junto de "Nenhuma chave gravada".
- [x] 4.2 Rodar `cargo test` em `src-tauri/`, `npm test -- --watch=false` na raiz e `openspec validate fase-6-ia-e-cofre --strict`. Verificar: os três terminam sem falhas.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive`. O teste com provedores reais fica na fase 7.
