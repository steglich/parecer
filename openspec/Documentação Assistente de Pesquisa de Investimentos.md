# Documentação: Assistente de Pesquisa de Investimentos

Nov 15, 2026 · @Marlon

## Visão geral e escopo

O sistema é um assistente de pesquisa de investimentos. O usuário faz uma pergunta sobre um ativo, como uma ação, um FII ou um ETF, e o aplicativo busca informações atualizadas na internet. Em seguida, envia esse material a uma API de IA compatível com o padrão da OpenAI, que devolve uma análise em linguagem natural.

O sistema cobre:

- Ações negociadas na B3 e no exterior
- Fundos imobiliários (FIIs)
- ETFs
- Outros ativos listados, como BDRs e fundos de investimento, quando houver fonte disponível

O sistema não executa ordens nem substitui recomendação profissional. Ele reúne dados, resume e explica. Cada resposta deve indicar as fontes consultadas e a data da consulta.

## Arquitetura e stack

O Angular roda dentro da janela do Tauri. Toda chamada à internet e à API de IA é feita pelo núcleo em Rust, nunca pelo navegador da interface.

&#91;embedded content: Arquitetura · 3 camadas e 2 conexões externas\]

| Camada | Tecnologia | Função |
| --- | --- | --- |
| Interface | Angular | Telas, formulários e exibição dos resultados |
| Núcleo | Tauri 2 com Rust | Janela nativa, comandos IPC, coleta e chamadas de rede |
| Cache | SQLite | Guarda respostas e as fontes consultadas |
| Ponte | Comandos do Tauri (invoke) | Liga o Angular ao Rust |

## Fluxo de uma consulta

Cada pergunta passa pelos mesmos passos:

1. O usuário digita o ativo, por exemplo PETR4, MXRF11 ou BOVA11.
2. O Angular envia o pedido ao núcleo Tauri por um comando IPC.
3. O núcleo identifica o tipo de ativo (ação, FII ou ETF) e consulta o cache. Se houver resultado válido, pula para o passo 6.
4. O coletor busca as fontes públicas e extrai os dados relevantes.
5. O núcleo grava o resultado no cache, com a data da coleta.
6. O cliente de IA monta o prompt com os dados e as fontes e chama a API.
7. A resposta volta ao Angular, que exibe a análise, as fontes e a data de referência.

Se a API falhar, o núcleo devolve os dados brutos coletados, para que o usuário ainda veja as informações.

## Integração com a API de IA

O cliente usa o formato de requisição de chat completions, o padrão das APIs compatíveis com a OpenAI. Assim, o mesmo código serve para qualquer provedor que siga esse formato, bastando trocar a configuração.

| Configuração | Exemplo | Observação |
| --- | --- | --- |
| URL base | https://api.exemplo.com/v1 | Pode ser alterada pelo usuário |
| Chave de API | sk-... | Guardada no cofre do sistema operacional, nunca no código |
| Modelo | nome-do-modelo | Escolhido na tela de configurações |
| Tempo limite | 60 segundos | Evita que a interface fique presa |

A resposta deve ser pedida em streaming, para que o texto apareça conforme é gerado.

## Coleta de dados na web

Antes de integrar qualquer fonte, verifique os termos de uso e o arquivo robots.txt do site. Fontes com API oficial têm prioridade sobre a leitura de páginas.

| Tipo de ativo | Dados buscados | Fonte preferida | Validade do cache |
| --- | --- | --- | --- |
| Ação | Cotação, P/L, dividend yield, balanço | API oficial ou dados públicos da CVM | 15 minutos no pregão |
| FII | Cotação, P/VP, dividend yield, últimos rendimentos | Informes públicos dos fundos (CVM) | 1 dia |
| ETF | Cotação, composição, taxa de administração | Regulamento e informes (CVM) | 1 dia |
| Notícias | Manchetes e datas | Feeds RSS com uso permitido | 30 minutos |

Cada item guarda a URL de origem e a data da coleta, para aparecer nas fontes da resposta. Os valores de validade são ponto de partida e devem ser ajustados nos testes.

Limite de requisições: no máximo uma requisição por segundo para cada domínio, com espera crescente em caso de erro.

## Requisitos não funcionais

O app deve abrir rápido e ocupar pouca memória, por isso o Tauri é a base. As metas abaixo são ponto de partida.

- Abertura do app até a tela inicial em menos de 2 segundos em computador comum
- Resposta da tela para cada ação do usuário em até 100 ms, sem bloquear a interface
- Coleta e chamada de IA feitas em tarefas assíncronas no núcleo, nunca na thread da tela
- Instalador leve, com o binário final bem menor que um aplicativo baseado em navegador completo
- Funciona offline para consultar o cache, com aviso de data em cada dado
- Dados e chaves de API ficam apenas no computador do usuário
- Interface em português do Brasil, com formato de data e números brasileiro

As metas de tempo devem ser medidas com ferramentas de perfil antes de cada entrega.

## Segurança, limites e aviso legal

A chave da API fica no cofre do sistema operacional. A interface nunca recebe a chave em texto puro, e ela não aparece em logs.

Toda resposta da IA deve trazer, junto ao texto, o aviso de que se trata de informação geral e não de recomendação de investimento. O sistema não tem acesso à carteira do usuário e não envia ordens.

A IA pode errar ou citar dados desatualizados. Por isso, cada número deve mostrar a fonte e a data de coleta, e a resposta deve dizer quando um dado não foi encontrado.

## Próximos passos

- [ ] Fase 1: criar o projeto Tauri 2 com Angular e abrir uma janela vazia
- [ ] Fase 1: configurar o comando IPC de teste entre Angular e Rust
- [ ] Fase 2: montar o cliente da API compatível com OpenAI, com URL e chave configuráveis
- [ ] Fase 2: implementar o cache local em SQLite
- [ ] Fase 3: criar o coletor para ações, FIIs e ETFs, começando por uma fonte
- [ ] Fase 3: montar a resposta com fontes e data de coleta
- [ ] Fase 4: medir desempenho e tamanho do instalador
- [ ] Fase 4: revisar os avisos legais antes da primeira versão
