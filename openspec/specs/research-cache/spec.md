# research-cache Specification

## Purpose
Guarda no computador do usuário os dados coletados e as análises geradas, para evitar coletas repetidas, permitir consulta offline e manter um histórico das pesquisas.

## Requirements

### Requirement: Banco criado e atualizado automaticamente
O sistema MUST criar o banco local na primeira abertura e MUST aplicar as mudanças de estrutura pendentes em cada abertura, sem perder os dados existentes.

#### Scenario: Primeira abertura
- **WHEN** o aplicativo abre pela primeira vez em um computador
- **THEN** o banco é criado na pasta de dados do aplicativo, com as estruturas de configurações, cache e histórico vazias

#### Scenario: Abertura seguinte
- **WHEN** o aplicativo abre de novo com o banco já criado
- **THEN** as configurações gravadas antes continuam disponíveis

### Requirement: Validade do cache por tipo de busca
O sistema MUST reutilizar os resultados de busca enquanto estiverem dentro da validade: busca de dados de Ação e BDR, 15 minutos durante o pregão e 12 horas fora dele; busca de dados de FII, ETF e Outro, 24 horas; busca de notícias, 30 minutos. O pregão vai de segunda a sexta, das 10:00 às 17:55, no horário de Brasília.

#### Scenario: Cache válido durante o pregão
- **WHEN** "PETR4" foi pesquisada às 11:00 de uma terça e o usuário a consulta de novo às 11:10
- **THEN** o sistema usa os resultados do cache e não faz a busca de dados

#### Scenario: Cache vencido durante o pregão
- **WHEN** "PETR4" foi pesquisada às 11:00 de uma terça e o usuário a consulta de novo às 11:20
- **THEN** o sistema busca de novo e substitui os resultados do cache

#### Scenario: Cache fora do pregão
- **WHEN** "PETR4" foi pesquisada às 19:00 de uma sexta e o usuário a consulta de novo às 23:00 do mesmo dia
- **THEN** o sistema usa os resultados do cache

#### Scenario: FII dentro de um dia
- **WHEN** "MXRF11" foi pesquisado como FII às 09:00 e o usuário o consulta de novo, como FII, às 20:00 do mesmo dia
- **THEN** o sistema usa os resultados do cache

#### Scenario: Mesmo código com outro tipo
- **WHEN** "MXRF11" foi pesquisado com o tipo Outro e o usuário o consulta de novo com o tipo FII
- **THEN** o sistema faz uma busca nova, pois a consulta de busca muda com o tipo

### Requirement: O que não entra no cache
O texto dos PDFs anexados e os resultados da busca dirigida pela pergunta MUST NOT ser reutilizados entre conversas. Dentro de uma conversa sobre o mesmo ativo, eles MAY ser reaproveitados como fontes da resposta anterior.

#### Scenario: PDF de uma consulta anterior
- **WHEN** o usuário consulta "PETR4" com um PDF e depois consulta "PETR4" em uma nova pesquisa, sem anexo
- **THEN** a segunda consulta não usa o texto do PDF da primeira

### Requirement: Data de coleta preservada
Toda fonte lida do cache MUST manter a data e hora da coleta original. O resultado MUST indicar que as buscas vieram do cache.

#### Scenario: Resultado vindo do cache
- **WHEN** uma consulta é atendida pelo cache
- **THEN** o resultado é marcado como "do cache" e cada fonte mostra a data da coleta original, não a data da consulta

### Requirement: Atualização forçada
O usuário MUST poder ignorar o cache em uma consulta, por um controle "Atualizar dados". Nesse caso o sistema MUST refazer todas as buscas escolhidas para o pedido e substituir as entradas do cache correspondentes.

#### Scenario: Forçar atualização
- **WHEN** o usuário marca "Atualizar dados" para um ativo com cache válido
- **THEN** o sistema refaz todas as buscas escolhidas e o resultado não é marcado como "do cache"

### Requirement: Consulta offline com dados vencidos
Quando a busca falhar e existir uma entrada no cache, mesmo vencida, o sistema MUST usar as fontes do cache e marcar o resultado como desatualizado.

#### Scenario: Sem rede e com cache vencido
- **WHEN** o usuário consulta "PETR4" sem internet e existe uma busca de 3 dias atrás
- **THEN** o resultado traz as fontes de 3 dias atrás, marcado como desatualizado, com a data de coleta de cada fonte

#### Scenario: Sem rede e sem cache
- **WHEN** o usuário consulta "VALE3" sem internet, sem PDF anexado e sem busca anterior
- **THEN** o sistema devolve o erro "Sem conexão com a internet e sem dados guardados para VALE3."

#### Scenario: Sem rede e com PDF
- **WHEN** o usuário consulta "VALE3" sem internet e com um PDF anexado
- **THEN** a coleta segue só com o PDF e registra as lacunas das buscas

### Requirement: Histórico de análises
O sistema MUST gravar cada consulta concluída no histórico, com código, tipo de ativo, pergunta, fontes usadas, texto da análise, modelo de IA, situação da análise e data. As consultas de uma conversa MUST formar um só item do histórico, com o ativo e a data da última resposta e o texto da primeira pergunta. O histórico MUST poder ser listado e aberto sem internet.

#### Scenario: Listar histórico
- **WHEN** o usuário abre a tela de Histórico após fazer 3 pesquisas separadas
- **THEN** a lista mostra as 3 conversas, da mais recente para a mais antiga, com código, tipo, pergunta e data

#### Scenario: Abrir item do histórico offline
- **WHEN** o usuário abre um item do histórico sem internet
- **THEN** a tela mostra a análise, as fontes numeradas com seus trechos e as datas de coleta daquela consulta, com o aviso legal

#### Scenario: Consulta com falha de IA no histórico
- **WHEN** uma consulta termina com falha na IA
- **THEN** o item é gravado no histórico com a situação "IA indisponível" e as fontes coletadas, sem texto de análise

#### Scenario: Lista vazia
- **WHEN** o usuário abre a tela de Histórico sem ter feito consultas
- **THEN** a tela mostra "Nenhuma pesquisa ainda"

#### Scenario: Falha ao gravar no histórico
- **WHEN** a consulta termina e a gravação no histórico falha
- **THEN** a tela mostra o resultado completo, com análise e fontes, e o aviso "Não foi possível gravar esta pesquisa no histórico."

#### Scenario: Conversa com várias perguntas
- **WHEN** o usuário faz 3 perguntas na mesma conversa
- **THEN** o histórico mostra um item, com a quantidade de perguntas, e abri-lo mostra as 3 perguntas e respostas em ordem

#### Scenario: Pesquisas feitas antes desta versão
- **WHEN** o aplicativo é atualizado com 10 pesquisas no histórico
- **THEN** as 10 continuam disponíveis, cada uma como uma conversa de uma pergunta

### Requirement: Limpeza dos dados locais
O usuário MUST poder apagar o cache e o histórico pela tela de Configurações, com confirmação antes de apagar. As configurações e as chaves MUST NOT ser apagadas por essa ação.

#### Scenario: Limpar dados
- **WHEN** o usuário clica em "Limpar cache e histórico" e confirma
- **THEN** o cache e o histórico ficam vazios, as configurações e chaves continuam gravadas e a tela mostra "Cache e histórico apagados"

#### Scenario: Cancelar a limpeza
- **WHEN** o usuário clica em "Limpar cache e histórico" e cancela a confirmação
- **THEN** nada é apagado

### Requirement: Busca vazia não entra no cache
Uma busca que não trouxe nenhum resultado MUST NOT ser gravada no cache nem substituir uma entrada existente. Uma entrada vazia gravada por uma versão anterior MUST ser ignorada.

#### Scenario: Repetir uma busca que voltou vazia
- **WHEN** a busca de notícias de "PETR4" volta vazia e o usuário consulta "PETR4" de novo 5 minutos depois
- **THEN** a busca de notícias é feita de novo

#### Scenario: Entrada vazia antiga
- **WHEN** o cache tem uma entrada válida, mas sem resultados, gravada por uma versão anterior
- **THEN** o sistema faz a busca como se a entrada não existisse

### Requirement: Falha ao abrir os dados locais
Quando o banco local não puder ser aberto, o aplicativo MUST mostrar uma mensagem antes de fechar, com a pasta dos dados, e MUST NOT apagar nem recriar o arquivo existente.

#### Scenario: Arquivo do banco danificado
- **WHEN** o aplicativo abre e o arquivo do banco está danificado ou sem permissão de leitura
- **THEN** uma janela mostra "Não foi possível abrir os dados do Parecer em <pasta>. Verifique o espaço em disco e as permissões da pasta.", o arquivo não é alterado e o aplicativo fecha quando o usuário confirma
