# data-collection Specification

## Purpose
Reúne o material de uma consulta sobre um ativo: páginas e notícias encontradas por uma busca na web e o texto dos PDFs que o usuário anexa. Registra a origem e a data de cada item coletado.

## Requirements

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

### Requirement: Leitura de PDFs anexados
O sistema MUST extrair o texto de cada PDF anexado à consulta e usá-lo como fonte do tipo PDF, identificada pelo nome do arquivo. O sistema MUST aceitar no máximo 5 PDFs por consulta, de até 20 MB cada. A leitura de cada PDF MUST ser abandonada depois de 60 segundos.

#### Scenario: PDF com texto
- **WHEN** o usuário anexa "relatorio.pdf" com texto selecionável
- **THEN** o texto extraído vira uma fonte do tipo PDF com o título "relatorio.pdf"

#### Scenario: PDF digitalizado
- **WHEN** o usuário anexa um PDF que só contém imagens
- **THEN** a consulta continua e registra "O PDF <nome> não tem texto legível (pode ser um documento digitalizado)"

#### Scenario: Arquivo grande demais
- **WHEN** o usuário anexa um PDF de 25 MB
- **THEN** a consulta continua sem esse arquivo e registra "O PDF <nome> passa do limite de 20 MB"

#### Scenario: PDFs demais
- **WHEN** a consulta chega ao núcleo com 6 PDFs
- **THEN** a consulta é recusada com o erro "Anexe no máximo 5 PDFs."

#### Scenario: PDF longo
- **WHEN** o texto de um PDF passa do limite de tamanho por documento
- **THEN** o texto é cortado no limite e termina com a marca "[texto cortado]"

#### Scenario: PDF que não termina de ser lido
- **WHEN** a leitura de um PDF passa de 60 segundos
- **THEN** a consulta continua sem esse arquivo e registra "A leitura do PDF <nome> passou do limite de 60 segundos"

### Requirement: Fonte e data em cada item
Cada fonte coletada MUST guardar o tipo (Página da web, Notícia ou PDF), o título, a origem (endereço ou nome do arquivo), o veículo e a data e hora da coleta. A origem MUST NOT conter chave de acesso.

#### Scenario: Fonte da web
- **WHEN** uma página de `https://www.exemplo.com.br/petr4` é coletada em 15/11/2026 às 14:30
- **THEN** a fonte guarda o endereço completo, o veículo "exemplo.com.br" e a data de coleta 15/11/2026 14:30

#### Scenario: Fonte em PDF
- **WHEN** o arquivo `/home/usuario/docs/relatorio.pdf` é lido
- **THEN** a fonte guarda a origem "relatorio.pdf", sem o caminho da pasta, e o veículo "PDF anexado"

### Requirement: Falha parcial é registrada
Quando uma parte da coleta falhar, o sistema MUST continuar com as outras partes e MUST registrar a falha em uma lista de lacunas, com o nome da parte e o motivo. O sistema MUST NOT inventar conteúdo para a parte que falhou.

#### Scenario: Busca de notícias falha
- **WHEN** a busca de dados funciona e a busca de notícias falha
- **THEN** a consulta continua com as fontes de dados e registra a lacuna "Notícias" com o motivo da falha

#### Scenario: Nenhuma fonte
- **WHEN** todas as buscas funcionam mas voltam vazias, e não há PDF nem dados guardados
- **THEN** o sistema devolve o erro "Nenhuma fonte foi encontrada para <código>. Confira o código do ativo."

#### Scenario: Serviço de busca fora do ar
- **WHEN** o serviço de busca responde 503 em todas as tentativas, ou aceita a conexão e não responde no tempo limite, e não há PDF nem dados guardados
- **THEN** o sistema devolve o erro "O serviço de busca não respondeu. Tente de novo em alguns minutos."

#### Scenario: Nenhuma fonte e PDF ilegível
- **WHEN** nenhuma fonte foi obtida e pelo menos um PDF anexado não pôde ser usado
- **THEN** o erro começa com "Nenhuma fonte disponível para <código>." e traz o nome e o motivo de cada parte que falhou, inclusive o de cada PDF

#### Scenario: Dados guardados usados no lugar da busca
- **WHEN** a busca de notícias falha e as notícias vencidas do cache são usadas
- **THEN** a lacuna "Notícias" é registrada com o motivo da falha seguido de " Foram usados dados guardados."

### Requirement: Chave do serviço de busca
O sistema MUST enviar a chave do serviço de busca em cabeçalho de autorização. Sem chave gravada, o sistema MUST seguir só com os PDFs anexados e os dados guardados, e MUST orientar o usuário quando não houver nenhum dos dois.

#### Scenario: Sem chave e com PDF
- **WHEN** o usuário consulta "PETR4" sem chave de busca gravada e com um PDF anexado
- **THEN** a consulta usa só o PDF e registra as lacunas das buscas com o motivo "Chave da Tavily não gravada"

#### Scenario: Sem chave e sem PDF
- **WHEN** o usuário consulta "PETR4" sem chave de busca, sem PDF e sem dados guardados
- **THEN** o sistema devolve o erro "Grave a chave da Tavily nas Configurações para pesquisar na web, ou anexe um PDF."

#### Scenario: Chave recusada
- **WHEN** o serviço de busca responde 401
- **THEN** a falha registrada é "A chave da Tavily foi recusada. Confira a chave nas Configurações."

#### Scenario: Sem chave e com dados guardados vencidos
- **WHEN** o usuário consulta "PETR4" sem chave de busca gravada e com buscas vencidas no cache
- **THEN** a consulta usa os dados guardados, marcados como desatualizados, e registra as lacunas com o motivo "Chave da Tavily não gravada. Foram usados dados guardados."

### Requirement: Limite de requisições por domínio
O sistema MUST fazer no máximo uma requisição por segundo para cada domínio. Em erro de rede, resposta 429 ou resposta 5xx, o sistema MUST repetir a requisição até 3 vezes, com espera de 1, 2 e 4 segundos, ou com a espera indicada pelo cabeçalho `Retry-After` quando presente.

#### Scenario: Duas buscas seguidas
- **WHEN** a coleta faz a busca de dados e a busca de notícias no mesmo serviço
- **THEN** a segunda começa pelo menos 1 segundo depois do início da primeira

#### Scenario: Erro temporário
- **WHEN** o serviço responde 503 na primeira tentativa e 200 na segunda
- **THEN** o sistema espera 1 segundo, repete e usa a resposta da segunda tentativa

#### Scenario: Erro persistente
- **WHEN** o serviço responde 503 em 4 tentativas seguidas
- **THEN** o sistema desiste e trata a parte como falha de coleta

#### Scenario: Erro que não se repete
- **WHEN** o serviço responde 400, 401, 432 ou 433
- **THEN** o sistema não repete a requisição

### Requirement: Somente serviço de busca com API
O sistema MUST obter conteúdo da web apenas pela API do serviço de busca. O sistema MUST NOT baixar páginas HTML diretamente, e MUST identificar-se em cada requisição com o cabeçalho `User-Agent` no formato `Parecer/<versão>`.

#### Scenario: Identificação nas requisições
- **WHEN** o sistema faz qualquer requisição de coleta
- **THEN** o cabeçalho `User-Agent` enviado é `Parecer/` seguido da versão do aplicativo

#### Scenario: Único destino de coleta
- **WHEN** uma consulta completa é feita
- **THEN** todas as requisições de coleta vão para o domínio do serviço de busca, e nenhuma vai para os sites das fontes
