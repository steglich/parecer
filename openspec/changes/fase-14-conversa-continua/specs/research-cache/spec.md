# Spec Delta

## MODIFIED Requirements

### Requirement: O que não entra no cache
O texto dos PDFs anexados e os resultados da busca dirigida pela pergunta MUST NOT ser reutilizados entre conversas. Dentro de uma conversa sobre o mesmo ativo, eles MAY ser reaproveitados como fontes da resposta anterior.

#### Scenario: PDF de uma consulta anterior
- **WHEN** o usuário consulta "PETR4" com um PDF e depois consulta "PETR4" em uma nova pesquisa, sem anexo
- **THEN** a segunda consulta não usa o texto do PDF da primeira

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
