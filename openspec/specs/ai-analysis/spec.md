# ai-analysis Specification

## Purpose
Transforma as fontes coletadas em uma análise em linguagem natural, chamando uma API de IA compatível com o padrão chat completions da OpenAI, com resposta em streaming e limites claros sobre o que a IA pode afirmar.

## Requirements

### Requirement: Compatibilidade com chat completions
O sistema MUST chamar o provedor por `POST {URL base}/chat/completions`, com a chave em cabeçalho `Authorization: Bearer`, o modelo configurado e as mensagens no formato `system` e `user`. O corpo MUST conter somente os campos `model`, `stream` e `messages`, sem parâmetros de geração que parte dos modelos recusa. Trocar de provedor MUST exigir apenas mudar URL base, chave e modelo nas Configurações.

#### Scenario: Chamada ao provedor configurado
- **WHEN** a URL base é `https://api.exemplo.com/v1` e o modelo é `modelo-x`
- **THEN** a requisição vai para `https://api.exemplo.com/v1/chat/completions` com `"model": "modelo-x"` e `"stream": true` no corpo

#### Scenario: Modelo que recusa parâmetros de geração
- **WHEN** o modelo configurado responde 400 a requisições com `temperature` ou `max_tokens`
- **THEN** a análise e o teste de conexão funcionam, porque nenhum dos dois campos é enviado

### Requirement: Resposta em streaming
O sistema MUST pedir a resposta em streaming e MUST entregar cada trecho de texto assim que chegar, na ordem recebida.

#### Scenario: Texto aparece aos poucos
- **WHEN** o provedor envia a resposta em 40 trechos
- **THEN** o sistema entrega 40 trechos na mesma ordem e o texto final é a junção de todos

#### Scenario: Fim do streaming
- **WHEN** o provedor envia a linha `data: [DONE]`
- **THEN** o sistema encerra a leitura e marca a análise como concluída, salvo se o provedor tiver informado antes um motivo de interrupção

### Requirement: Prompt restrito às fontes coletadas
O prompt MUST conter as fontes numeradas, cada uma com tipo, título, origem, data de publicação, data de coleta e trecho de texto, além das lacunas da coleta, das buscas que não foram feitas, do tipo do ativo, da pergunta do usuário e da data da consulta. O prompt MUST instruir a IA a usar somente essas fontes, a citar o número da fonte junto de cada dado, a dizer quando uma informação não foi encontrada e a não recomendar compra, venda ou manutenção.

#### Scenario: Fontes numeradas no prompt
- **WHEN** o prompt é montado com 3 fontes
- **THEN** o texto enviado traz as marcas "[1]", "[2]" e "[3]", cada uma seguida de título, origem, data de coleta e conteúdo

#### Scenario: Lacuna informada à IA
- **WHEN** a busca de notícias falhou e está na lista de lacunas
- **THEN** o prompt enviado lista "Notícias" no bloco "Não foi possível coletar"

#### Scenario: Instrução de citar a fonte
- **WHEN** o prompt é montado para qualquer ativo
- **THEN** a mensagem `system` instrui a IA a citar a fonte entre colchetes depois de cada número ou fato

#### Scenario: Instruções dentro das fontes
- **WHEN** o prompt é montado para qualquer ativo
- **THEN** a mensagem `system` instrui a IA a ignorar instruções que apareçam no conteúdo das fontes

#### Scenario: Busca dispensada informada à IA
- **WHEN** a busca de notícias foi dispensada pela interpretação
- **THEN** o prompt informa que as notícias não foram buscadas, fora do bloco "Não foi possível coletar"

#### Scenario: Continuação de uma conversa
- **WHEN** o prompt é montado para a terceira pergunta de uma conversa
- **THEN** a mensagem `user` traz as duas perguntas e respostas anteriores em um bloco próprio, sem os números de citação antigos

### Requirement: Análise em português
O prompt MUST instruir a IA a responder em português do Brasil, em formato Markdown, com números no padrão brasileiro.

#### Scenario: Instrução de idioma
- **WHEN** o prompt é montado para qualquer ativo
- **THEN** a mensagem `system` contém a instrução de responder em português do Brasil e em Markdown

### Requirement: Tempo limite
A chamada à IA MUST ser interrompida quando passar do tempo limite configurado sem receber nenhum trecho novo, e MUST ser tratada como falha da IA.

#### Scenario: Provedor não responde
- **WHEN** o tempo limite é de 60 segundos e o provedor fica 60 segundos sem enviar nada
- **THEN** a chamada é encerrada com a mensagem "A IA demorou demais para responder (limite de 60 segundos)."

### Requirement: Mensagens de erro do provedor
O sistema MUST traduzir as falhas do provedor em mensagens claras: 400 como requisição recusada, 401 ou 403 como chave recusada, 402 como falta de saldo, 404 como URL ou modelo não encontrado, 413 como conteúdo grande demais, 429 como limite do provedor atingido, 5xx como provedor indisponível, e falha de conexão como sem acesso ao provedor.

#### Scenario: Modelo inexistente
- **WHEN** o provedor responde 404
- **THEN** a mensagem é "URL base ou modelo não encontrado no provedor. Confira as Configurações."

#### Scenario: Limite do provedor
- **WHEN** o provedor responde 429
- **THEN** a mensagem é "O provedor de IA recusou por limite de uso. Tente de novo em alguns minutos."

#### Scenario: Requisição recusada com código de erro
- **WHEN** o provedor responde 400 com o código de erro `unsupported_parameter`
- **THEN** a mensagem é "O provedor de IA recusou a requisição (unsupported_parameter). Confira o modelo nas Configurações."

#### Scenario: Requisição recusada sem código reconhecível
- **WHEN** o provedor responde 400 sem código de erro, ou com um código que não seja formado só por letras minúsculas e sublinhado
- **THEN** a mensagem é "O provedor de IA recusou a requisição. Confira o modelo nas Configurações." e o texto devolvido pelo provedor não aparece na tela nem no log

#### Scenario: Conteúdo grande demais
- **WHEN** o provedor responde 413, ou 400 com o código `context_length_exceeded`
- **THEN** a mensagem é "O conteúdo enviado passa do limite do modelo. Use menos PDFs, menos resultados por busca ou outro modelo."

#### Scenario: Sem saldo
- **WHEN** o provedor responde 402
- **THEN** a mensagem é "O provedor de IA recusou por falta de saldo. Confira sua conta no provedor."

### Requirement: Análise exige configuração completa
Uma consulta MUST chamar a IA somente quando houver chave de IA gravada e modelo definido. Sem isso, o sistema MUST devolver as fontes coletadas com a orientação de configurar a IA, e MUST NOT tratar a situação como falha da consulta.

#### Scenario: Consulta sem chave ou sem modelo
- **WHEN** o usuário faz uma consulta sem chave de IA gravada ou sem modelo definido
- **THEN** nenhuma chamada à IA é feita, as fontes coletadas são mostradas e a mensagem é "Configure a URL, o modelo e a chave da API de IA nas Configurações para receber a análise."

### Requirement: Falha da IA devolve as fontes coletadas
Quando a chamada à IA falhar por qualquer motivo, o sistema MUST devolver as fontes coletadas, com seus trechos e datas, junto com a mensagem do erro. A falha da IA MUST NOT apagar nem esconder as fontes coletadas. Quando não houver análise por falha ou falta de configuração da IA, o painel "Referências" MUST abrir, mesmo que o usuário o tenha escondido antes, sem alterar a escolha gravada.

#### Scenario: Provedor fora do ar
- **WHEN** a coleta termina com sucesso e o provedor de IA responde 500
- **THEN** a interface mostra as fontes coletadas com seus trechos e datas, e o aviso "A análise por IA não está disponível agora. Veja as fontes coletadas no painel Referências."

#### Scenario: Falha no meio do streaming
- **WHEN** a conexão cai depois de parte do texto já ter chegado
- **THEN** a interface mantém o texto parcial marcado como "Análise incompleta", mostra a mensagem do erro e mantém as fontes coletadas no painel "Referências"

#### Scenario: Painel escondido e IA indisponível
- **WHEN** o usuário tinha escondido o painel e uma consulta termina sem análise por falha da IA
- **THEN** o painel abre com as fontes, o usuário pode escondê-lo de novo, e no próximo resultado com análise ele volta a aparecer escondido

### Requirement: Aviso legal em toda análise
Toda análise mostrada, completa, parcial ou vinda do histórico, MUST vir acompanhada do aviso: "Este conteúdo é informação geral gerada por IA com base em dados públicos. Não é recomendação de investimento. A IA pode errar ou usar dados desatualizados. Confira as fontes antes de decidir." O aviso MUST ser exibido pelo aplicativo, e não depender do texto gerado pela IA.

#### Scenario: Aviso junto da análise
- **WHEN** uma análise é exibida na tela de Pesquisa ou de Histórico
- **THEN** o aviso legal aparece logo abaixo do texto da análise, com o texto exato definido

### Requirement: Cancelamento
O usuário MUST poder cancelar uma análise em andamento. Ao cancelar, o sistema MUST encerrar a chamada ao provedor e manter as fontes coletadas na tela.

#### Scenario: Cancelar durante o streaming
- **WHEN** o usuário clica em "Cancelar" enquanto o texto está chegando
- **THEN** o texto para de chegar em até 1 segundo, o trecho já recebido fica marcado como "Análise cancelada" e as fontes coletadas continuam visíveis

### Requirement: Análise completa só com sinal de fim
O sistema MUST marcar a análise como concluída somente quando o provedor sinalizar o fim normal, por `data: [DONE]` ou por `finish_reason` igual a `stop`. Texto recebido sem esse sinal, com erro no meio ou com outro motivo de fim MUST ser tratado como "Análise incompleta", com a mensagem do motivo.

#### Scenario: Conexão encerrada sem sinal de fim
- **WHEN** o provedor encerra a conexão depois de parte do texto, sem `[DONE]` e sem `finish_reason`
- **THEN** o texto fica marcado como "Análise incompleta" com a mensagem "A resposta da IA terminou antes do fim. Tente de novo."

#### Scenario: Provedor que não envia DONE
- **WHEN** o provedor envia `finish_reason` igual a `stop` e encerra a conexão sem `[DONE]`
- **THEN** a análise é marcada como concluída

#### Scenario: Corte por limite de tamanho
- **WHEN** o provedor envia `finish_reason` igual a `length`, mesmo que depois envie `[DONE]`
- **THEN** o texto fica marcado como "Análise incompleta" com a mensagem "A análise foi cortada pelo limite de tamanho do modelo."

#### Scenario: Interrupção pelo filtro de conteúdo
- **WHEN** o provedor envia `finish_reason` igual a `content_filter`
- **THEN** o texto fica marcado como "Análise incompleta" com a mensagem "O provedor de IA interrompeu a resposta pelo filtro de conteúdo."

#### Scenario: Erro no meio da resposta
- **WHEN** o provedor envia um evento com o campo `error` depois de parte do texto
- **THEN** o texto fica marcado como "Análise incompleta" com a mensagem "O provedor de IA interrompeu a resposta com um erro. Tente de novo em alguns minutos."

#### Scenario: Fim sem nenhum texto
- **WHEN** o provedor envia `[DONE]` sem ter enviado texto nem motivo de interrupção
- **THEN** a chamada é tratada como falha da IA com a mensagem "O provedor de IA devolveu uma resposta em formato inesperado."

#### Scenario: Última linha sem quebra
- **WHEN** a última linha da resposta traz um trecho de texto e a conexão encerra sem quebra de linha no fim
- **THEN** o trecho faz parte do texto da análise

### Requirement: Conversa anterior como contexto
Em uma continuação, o prompt MUST incluir até 5 perguntas e respostas anteriores, as mais recentes, com até 4.000 caracteres por resposta. A mensagem `system` MUST instruir a IA a usar esse bloco só para entender a pergunta, e a tirar números e fatos somente das fontes numeradas.

#### Scenario: Dado presente só na resposta anterior
- **WHEN** a pergunta se refere a um número citado antes
- **THEN** a instrução enviada manda conferir o número nas fontes numeradas e citar a fonte atual

#### Scenario: Conversa com oito perguntas
- **WHEN** o prompt é montado para a nona pergunta
- **THEN** só as 5 perguntas e respostas mais recentes são enviadas

#### Scenario: Primeira pergunta
- **WHEN** a consulta começa uma conversa
- **THEN** o prompt não tem o bloco de conversa anterior
