# Spec Delta

## ADDED Requirements

### Requirement: Painel de referências
Quando houver um resultado na tela, as fontes MUST aparecer em um painel "Referências" à direita da análise, com a quantidade de fontes. O painel MUST ter rolagem própria e MUST aparecer tanto na tela de Pesquisa quanto em uma pesquisa aberta do histórico. Sem resultado na tela, o painel MUST NOT aparecer.

#### Scenario: Conferir uma fonte durante a leitura
- **WHEN** o usuário está no meio de uma análise longa e rola o painel "Referências"
- **THEN** a lista de fontes se move e o texto da análise continua na mesma posição

#### Scenario: Pesquisa aberta do histórico
- **WHEN** o usuário abre do histórico uma pesquisa com 6 fontes
- **THEN** o painel mostra as 6 fontes daquela pesquisa e a quantidade 6

#### Scenario: Tela de Pesquisa sem resultado
- **WHEN** o usuário abre a tela de Pesquisa sem ter feito nenhuma consulta
- **THEN** nem o painel nem o botão para mostrá-lo aparecem

#### Scenario: Janela no tamanho mínimo
- **WHEN** a janela está em 800x560 com o painel aberto
- **THEN** o menu, a análise e o painel aparecem lado a lado, sem rolagem horizontal na janela

### Requirement: Esconder e mostrar as referências
O usuário MUST poder esconder e mostrar o painel "Referências" por um botão, com mouse ou teclado. Escondido, o painel MUST ceder seu espaço à análise e deixar visíveis o botão para mostrá-lo e a quantidade de fontes. A escolha MUST valer para os próximos resultados e continuar depois de fechar o aplicativo. Na primeira abertura, o painel MUST estar visível.

#### Scenario: Esconder
- **WHEN** o usuário clica em "Esconder referências"
- **THEN** a lista de fontes some, a análise ocupa o espaço liberado e o botão passa a ser "Mostrar referências", com a quantidade de fontes

#### Scenario: Mostrar pelo teclado
- **WHEN** o painel está escondido e o usuário aciona "Mostrar referências" pelo teclado
- **THEN** a lista de fontes reaparece e o foco continua no botão

#### Scenario: Escolha mantida
- **WHEN** o usuário esconde o painel, fecha o aplicativo, abre de novo e vê um resultado
- **THEN** o painel começa escondido

## MODIFIED Requirements

### Requirement: Progresso visível
Durante a consulta, a interface MUST mostrar a etapa atual com um destes textos: "Consultando o cache…", "Pesquisando na web…", "Lendo PDFs…", "Gerando análise…". As fontes coletadas MUST estar disponíveis no painel "Referências" antes de a análise começar a chegar.

#### Scenario: Fontes antes da análise
- **WHEN** a coleta termina e a chamada à IA começa
- **THEN** o painel "Referências" já mostra a lista de fontes enquanto a etapa mostra "Gerando análise…"

#### Scenario: Painel escondido durante a consulta
- **WHEN** a coleta termina com 6 fontes e o usuário tinha escondido o painel
- **THEN** o painel continua escondido e a quantidade 6 aparece junto do botão "Mostrar referências"

### Requirement: Exibição do resultado
O resultado MUST mostrar, nesta ordem: cabeçalho com código e tipo do ativo; análise da IA com o aviso legal; lista de lacunas da coleta; data de referência da consulta. A lista de fontes numeradas MUST ficar no painel "Referências", ao lado do resultado.

#### Scenario: Resultado completo
- **WHEN** uma consulta de "PETR4" termina com sucesso
- **THEN** a tela mostra o cabeçalho "PETR4 · Ação", a análise, o aviso legal e a data de referência, com as fontes numeradas no painel "Referências"

#### Scenario: Lacunas com o painel escondido
- **WHEN** a busca de notícias falhou e o painel "Referências" está escondido
- **THEN** o bloco "Não foi possível coletar" continua visível abaixo da análise
