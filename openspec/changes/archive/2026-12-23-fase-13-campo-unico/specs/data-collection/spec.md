# Spec Delta

## MODIFIED Requirements

### Requirement: Validação e normalização do código do ativo
O sistema MUST remover espaços das pontas e converter o código do ativo para maiúsculas antes de usá-lo. O código MUST ter de 1 a 12 caracteres, começar com letra e conter só letras, dígitos, ponto ou hífen.

#### Scenario: Código em minúsculas com espaços
- **WHEN** o usuário informa " petr4 "
- **THEN** o sistema usa o código "PETR4"

#### Scenario: Código de ativo do exterior
- **WHEN** o usuário informa "aapl" ou "brk.b"
- **THEN** o sistema aceita e usa "AAPL" ou "BRK.B"

#### Scenario: Código com formato inválido
- **WHEN** a interpretação devolve "PETR 4", "4PETR", "PETR4$" ou um código com 13 caracteres, e o texto do usuário não traz um código
- **THEN** o código é descartado, nenhuma busca é feita e a consulta termina com a mensagem de ativo não identificado

### Requirement: Identificação do tipo de ativo
O sistema MUST classificar cada consulta em um dos tipos: Ação, FII, ETF, BDR ou Outro. Quando o formato do código da B3 revelar o tipo, ele MUST prevalecer. Nos demais casos, o sistema MUST usar o tipo dado pela interpretação do pedido e, sem ela, deduzir pelo formato.

#### Scenario: Ação da B3 pelo sufixo
- **WHEN** o usuário consulta "PETR4" ou "VALE3"
- **THEN** o tipo identificado é Ação

#### Scenario: BDR pelo sufixo
- **WHEN** o usuário consulta "AAPL34"
- **THEN** o tipo identificado é BDR

#### Scenario: Sufixo 11 é ambíguo
- **WHEN** o usuário consulta "MXRF11" e a interpretação não está disponível
- **THEN** o tipo identificado é Outro, pois o sufixo 11 serve a FIIs, ETFs e units

#### Scenario: Tipo escolhido pelo usuário
- **WHEN** o usuário envia "rendimentos do FII MXRF11" e a interpretação devolve FII
- **THEN** o tipo usado é FII

#### Scenario: Ativo do exterior
- **WHEN** o usuário consulta "AAPL" e a interpretação não está disponível
- **THEN** o tipo identificado é Ação

### Requirement: Busca de dados na web por tipo de ativo
Quando a busca de dados estiver entre as escolhidas, o sistema MUST buscar na web os dados do ativo com uma consulta própria para cada tipo: Ação e BDR (cotação, P/L, dividend yield, balanço), FII (cotação, P/VP, dividend yield, últimos rendimentos), ETF (cotação, composição, taxa de administração). Cada resultado MUST virar uma fonte com título, endereço, veículo e trecho de texto.

#### Scenario: Busca para FII
- **WHEN** o usuário consulta "MXRF11" com o tipo FII
- **THEN** a consulta enviada ao serviço de busca contém "MXRF11", "P/VP", "dividend yield" e "rendimentos"

#### Scenario: Quantidade de resultados
- **WHEN** a configuração de resultados por busca é 5 e o serviço devolve 5 resultados
- **THEN** a coleta produz no máximo 5 fontes de dados, sem endereços repetidos

#### Scenario: Resultado sem conteúdo
- **WHEN** o serviço devolve um resultado sem endereço ou sem texto
- **THEN** esse resultado é descartado

### Requirement: Busca de notícias
Quando a busca de notícias estiver entre as escolhidas, o sistema MUST buscar notícias sobre o ativo publicadas no último mês e registrar, para cada uma, título, endereço, veículo, data de publicação quando informada e trecho de texto.

#### Scenario: Notícias encontradas
- **WHEN** a consulta de "PETR4" inclui notícias e o serviço devolve notícias do último mês
- **THEN** cada notícia vira uma fonte do tipo Notícia, com a data de publicação informada pelo serviço

### Requirement: Busca dirigida pela pergunta
Quando a busca da pergunta estiver entre as escolhidas, o sistema MUST fazer uma busca adicional com o código do ativo e o texto do pedido, e acrescentar os resultados às fontes.

#### Scenario: Pergunta específica
- **WHEN** o usuário envia "Como estão os dividendos de PETR4?" e a busca da pergunta é escolhida
- **THEN** uma busca com o texto "PETR4 Como estão os dividendos de PETR4?" é feita e seus resultados entram nas fontes

#### Scenario: Sem pergunta
- **WHEN** o usuário envia só o código
- **THEN** a busca dirigida não é feita
