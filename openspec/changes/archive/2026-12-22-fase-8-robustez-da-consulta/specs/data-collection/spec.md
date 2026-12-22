# Spec Delta

## MODIFIED Requirements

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
