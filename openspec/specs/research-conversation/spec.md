# research-conversation Specification

## Purpose
Permite continuar uma pesquisa com novas perguntas, mantendo o ativo, as fontes e as respostas anteriores como contexto.

## Requirements

### Requirement: Continuar a conversa
Com um resultado gravado na tela de Pesquisa, um novo envio MUST continuar a mesma conversa. A pergunta e a resposta novas MUST aparecer abaixo das anteriores, que MUST continuar na tela.

#### Scenario: Segunda pergunta
- **WHEN** o resultado de "PETR4" está na tela e o usuário envia "e os dividendos?"
- **THEN** a nova pergunta aparece abaixo da primeira análise, que continua visível ao rolar

#### Scenario: Troca de tela
- **WHEN** o usuário vai a Configurações e volta para a Pesquisa
- **THEN** a conversa continua na tela e pode ser continuada

#### Scenario: Primeira resposta não gravada
- **WHEN** a gravação da primeira resposta no histórico falhou e o usuário envia outra pergunta
- **THEN** o envio começa uma conversa nova

### Requirement: Ativo herdado da conversa
Quando a pergunta não citar um ativo, o sistema MUST usar o ativo da última resposta da conversa, sem pedir que o usuário escolha. Quando citar outro, a resposta MUST ser sobre o ativo citado, que passa a ser o da conversa.

#### Scenario: Ativo omitido
- **WHEN** a última resposta foi sobre PETR4 e o usuário envia "por que caiu este mês?"
- **THEN** a consulta usa PETR4 e o balão mostra "PETR4"

#### Scenario: Troca de ativo
- **WHEN** a última resposta foi sobre PETR4 e o usuário envia "e a VALE3?"
- **THEN** a consulta usa VALE3, e a pergunta seguinte sem ativo também usa VALE3

#### Scenario: Interpretação indisponível
- **WHEN** a interpretação falha e a pergunta não traz um código
- **THEN** a consulta segue com o ativo da conversa e com todas as buscas

### Requirement: Fontes reaproveitadas
Enquanto o ativo for o mesmo, as fontes da última resposta MUST fazer parte da nova. O sistema MUST poder responder sem nenhuma busca quando a interpretação indicar que elas bastam. As fontes de uma busca refeita MUST substituir as anteriores do mesmo tipo.

#### Scenario: Pergunta respondida com o que já existe
- **WHEN** o usuário envia "explique melhor o segundo ponto" e a interpretação não indica buscas
- **THEN** nenhuma requisição de busca é feita e a resposta usa as fontes da resposta anterior, com a data de coleta original

#### Scenario: Notícias refeitas
- **WHEN** a nova pergunta exige notícias
- **THEN** as notícias anteriores dão lugar às novas e as demais fontes continuam

#### Scenario: PDF da primeira pergunta
- **WHEN** o usuário anexou "relatorio.pdf" na primeira pergunta e faz outra sobre o mesmo ativo
- **THEN** o texto de "relatorio.pdf" continua entre as fontes, sem anexar de novo

#### Scenario: Outro ativo
- **WHEN** a pergunta troca o ativo da conversa
- **THEN** nenhuma fonte do ativo anterior é usada e as buscas de dados são feitas

#### Scenario: Busca refeita que falha
- **WHEN** a busca de notícias é refeita e falha
- **THEN** as notícias anteriores continuam entre as fontes e a falha aparece como lacuna

### Requirement: Limite de fontes por resposta
Cada resposta MUST usar no máximo 30 fontes. Acima disso, o sistema MUST descartar primeiro as fontes reaproveitadas mais antigas da web e de notícias, mantendo as novas e os PDFs.

#### Scenario: Conversa longa
- **WHEN** a resposta anterior tem 28 fontes e a nova busca traz 5 fontes diferentes
- **THEN** a resposta usa 30 fontes, com as 5 novas e todos os PDFs

### Requirement: Busca com a pergunta completa
Em uma continuação, a busca da pergunta MUST usar um texto que faça sentido sozinho, escrito pela interpretação a partir da conversa. O balão e o histórico MUST manter o texto do usuário.

#### Scenario: Pergunta que depende do contexto
- **WHEN** a conversa trata dos dividendos de PETR4 e o usuário envia "e no ano passado?"
- **THEN** a busca enviada contém PETR4 e o assunto dividendos, e o balão mostra "e no ano passado?"

### Requirement: Nova pesquisa
A tela de Pesquisa MUST ter um botão "Nova pesquisa" quando houver uma conversa na tela. Ele MUST esvaziar a tela, os anexos e o campo, sem apagar nada do histórico, e MUST ficar desabilitado durante uma consulta.

#### Scenario: Começar de novo
- **WHEN** o usuário clica em "Nova pesquisa" e envia "dividendos"
- **THEN** o ativo da conversa anterior não é usado e a tela pede o ativo

#### Scenario: Conversa anterior preservada
- **WHEN** o usuário clica em "Nova pesquisa"
- **THEN** a conversa anterior continua no bloco "Recentes"

### Requirement: Continuar uma conversa gravada
Uma conversa aberta do histórico MUST ter um botão "Continuar conversa", que a leva para a tela de Pesquisa com o campo em foco. Durante uma consulta, o botão MUST ficar desabilitado.

#### Scenario: Retomar no dia seguinte
- **WHEN** o usuário abre uma conversa de ontem, clica em "Continuar conversa" e envia "e a cotação de hoje?"
- **THEN** a resposta entra na mesma conversa, e a interpretação recebe a data da coleta anterior para decidir se busca de novo

### Requirement: Falha ou cancelamento em uma continuação
Quando uma continuação falhar ou for cancelada antes de mostrar as fontes, as respostas anteriores MUST continuar na tela, e o texto e os anexos MUST voltar ao formulário.

#### Scenario: Cancelar a segunda pergunta
- **WHEN** o usuário cancela a segunda pergunta durante a busca
- **THEN** a primeira resposta continua na tela, o balão da segunda sai e o texto dela volta ao campo

#### Scenario: Conversa apagada
- **WHEN** o usuário limpa o cache e o histórico nas Configurações e volta para a Pesquisa
- **THEN** a tela está vazia e o próximo envio começa uma conversa nova
