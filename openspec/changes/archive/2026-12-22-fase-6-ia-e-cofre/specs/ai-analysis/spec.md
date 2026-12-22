# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
