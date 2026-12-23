# request-interpretation Specification

## Purpose
Transforma o texto livre digitado pelo usuário em um pedido de pesquisa: qual é o ativo, de que tipo ele é e quais buscas são necessárias para responder.

## Requirements

### Requirement: Interpretação do pedido pela IA
Com a IA configurada, o sistema MUST enviar o texto do pedido à IA antes da coleta para identificar o ativo, o tipo e as buscas necessárias. A chamada MUST levar só o texto do pedido, a data e a quantidade de PDFs anexados, nunca o conteúdo dos PDFs.

#### Scenario: Pergunta com o código no texto
- **WHEN** o usuário envia "como estão os dividendos do MXRF11?"
- **THEN** a consulta segue com o ativo MXRF11 e o tipo FII

#### Scenario: Ativo citado pelo nome
- **WHEN** o usuário envia "o fundo Maxi Renda está pagando bem?" e a IA identifica MXRF11
- **THEN** a consulta segue com o ativo MXRF11, sem pedir o código

#### Scenario: Pedido com PDF
- **WHEN** o usuário envia "resuma o relatório do MXRF11" com um PDF anexado
- **THEN** a chamada de interpretação informa que há 1 PDF e não contém o texto dele

### Requirement: Código sozinho sem interpretação
Quando o texto for só um código da B3 cujo formato revela o tipo, o sistema MUST NOT chamar a IA para interpretar o pedido. Quando o texto for só um código, com ou sem interpretação, a consulta MUST ser uma análise geral com as buscas de dados e de notícias.

#### Scenario: Código de ação
- **WHEN** o usuário envia "petr4"
- **THEN** a única chamada à IA é a da análise, e a consulta usa PETR4, Ação, dados e notícias

#### Scenario: Código com sufixo 11
- **WHEN** o usuário envia "BOVA11" com a IA configurada
- **THEN** a IA é chamada para identificar o tipo, e a consulta usa ETF, dados e notícias

### Requirement: Código digitado prevalece
Quando o texto trouxer um único código da B3, o sistema MUST usar esse código, mesmo que a IA devolva outro.

#### Scenario: IA devolve outro código
- **WHEN** o usuário envia "vale a pena olhar PETR3?" e a IA devolve PETR4
- **THEN** a consulta usa PETR3

### Requirement: Escolha das buscas
O sistema MUST fazer só as buscas indicadas pela interpretação, entre dados, notícias e busca da pergunta. A IA MUST ser instruída a incluir a busca quando houver dúvida. Sem PDF anexado, ao menos a busca de dados ou a de notícias MUST ser feita. Se a indicação faltar ou for inválida, todas MUST ser feitas.

#### Scenario: Notícias dispensadas
- **WHEN** o usuário envia "qual é o P/VP do MXRF11?" e a interpretação indica só dados
- **THEN** a busca de notícias não é feita e não aparece como lacuna

#### Scenario: Pergunta sobre um acontecimento
- **WHEN** o usuário envia "por que PETR4 caiu hoje?" e a interpretação indica dados, notícias e pergunta
- **THEN** as três buscas são feitas

#### Scenario: Só o PDF
- **WHEN** o usuário anexa um PDF, envia "resuma este relatório do MXRF11" e a interpretação não indica nenhuma busca
- **THEN** nenhuma busca na web é feita e a análise usa só o PDF

#### Scenario: Nenhuma busca indicada e nenhum PDF
- **WHEN** a interpretação não indica nenhuma busca e não há PDF anexado
- **THEN** a busca de dados é feita

### Requirement: Escolha do ativo pelo usuário
Quando o pedido puder se referir a mais de um ativo, o sistema MUST NOT escolher por conta própria. A tela MUST mostrar "Qual destes ativos você quer pesquisar?" com um botão por código, até 5. Escolher um MUST refazer o mesmo pedido, com os mesmos anexos, para aquele ativo.

#### Scenario: Empresa com mais de um código
- **WHEN** o usuário envia "como estão os dividendos da Petrobras?" e a interpretação devolve PETR3 e PETR4
- **THEN** a tela mostra os botões "PETR3" e "PETR4", nenhuma busca é feita e nada é gravado no histórico

#### Scenario: Escolher uma opção
- **WHEN** o usuário clica em "PETR4"
- **THEN** a consulta "como estão os dividendos da Petrobras?" começa para PETR4

#### Scenario: Dois códigos no texto
- **WHEN** o usuário envia "PETR4 ou VALE3?"
- **THEN** a tela mostra os botões "PETR4" e "VALE3"

### Requirement: Pedido sem ativo
Quando nenhum ativo puder ser identificado, a consulta MUST terminar sem buscas, com a mensagem "Não identifiquei o ativo. Inclua o código ou o nome, como PETR4 ou Maxi Renda." O texto e os anexos MUST continuar no formulário.

#### Scenario: Pergunta genérica
- **WHEN** o usuário envia "o que é dividend yield?"
- **THEN** a mensagem aparece, nenhuma busca é feita e o texto continua no campo para ser corrigido

### Requirement: Interpretação indisponível
Sem IA configurada, ou se a interpretação falhar, passar de 30 segundos ou vier em formato inválido, o sistema MUST procurar um código no texto e fazer todas as buscas. Se não houver código, a mensagem MUST ser "Não foi possível identificar o ativo sem a IA. Inclua o código no texto, como PETR4."

#### Scenario: Sem IA configurada
- **WHEN** o usuário envia "como estão os dividendos de PETR4?" sem chave de IA gravada
- **THEN** as três buscas são feitas para PETR4 e as fontes são mostradas

#### Scenario: Provedor fora do ar
- **WHEN** a chamada de interpretação responde 500 e o texto contém "PETR4"
- **THEN** a consulta segue para PETR4 com todas as buscas

#### Scenario: Nome sem código e sem IA
- **WHEN** o usuário envia "dividendos da Petrobras" sem chave de IA gravada
- **THEN** a consulta termina com a mensagem que pede o código, sem nenhuma busca

#### Scenario: Código do exterior sem IA
- **WHEN** o usuário envia só "AAPL" sem chave de IA gravada
- **THEN** a consulta segue para AAPL
