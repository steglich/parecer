# asset-research Specification

## Purpose
Define o fluxo completo de uma consulta sobre um ativo, do código digitado e dos PDFs anexados até a exibição da análise com citações, fontes e data de referência, e o que o usuário vê em cada etapa.

## Requirements

### Requirement: Formulário de pesquisa
A tela de Pesquisa MUST ter um campo de código do ativo obrigatório, uma lista de tipo com as opções "Automático", "Ação", "FII", "ETF" e "BDR", um campo de pergunta opcional com até 500 caracteres, um controle para anexar PDFs e um botão "Pesquisar". A tecla Enter no campo do código MUST iniciar a pesquisa.

#### Scenario: Foco ao abrir
- **WHEN** o usuário abre a tela de Pesquisa
- **THEN** o campo do código está em foco, pronto para digitação, e o tipo está em "Automático"

#### Scenario: Pesquisa só com o código
- **WHEN** o usuário digita "MXRF11" e pressiona Enter
- **THEN** a consulta começa com a pergunta padrão de análise geral

#### Scenario: Código vazio
- **WHEN** o campo do código está vazio
- **THEN** o botão "Pesquisar" fica desabilitado

#### Scenario: Pesquisa com pergunta
- **WHEN** o usuário digita "PETR4" e a pergunta "Como estão os dividendos?" e clica em "Pesquisar"
- **THEN** a consulta começa e a pergunta digitada é enviada à IA junto com as fontes

### Requirement: Anexos em PDF
O usuário MUST poder anexar até 5 arquivos PDF à consulta por um botão "Anexar PDF", que abre o seletor de arquivos do sistema, e MUST poder remover cada anexo antes de pesquisar. A tela MUST avisar que o texto dos PDFs é enviado ao provedor de IA configurado.

#### Scenario: Anexar e remover
- **WHEN** o usuário anexa "relatorio.pdf" e "fato.pdf" e depois remove "fato.pdf"
- **THEN** a lista de anexos mostra só "relatorio.pdf"

#### Scenario: Limite de anexos
- **WHEN** a consulta já tem 5 PDFs anexados
- **THEN** o botão "Anexar PDF" fica desabilitado

#### Scenario: Aviso de envio
- **WHEN** há pelo menos um PDF anexado
- **THEN** a tela mostra "O texto dos PDFs anexados é enviado ao provedor de IA configurado."

#### Scenario: Anexos não ficam para a próxima consulta
- **WHEN** uma consulta com anexos termina e o usuário altera o código do ativo
- **THEN** a lista de anexos fica vazia

#### Scenario: Consulta cancelada antes do resultado
- **WHEN** uma consulta com anexos é cancelada durante a coleta e o usuário altera o código do ativo
- **THEN** a lista de anexos fica vazia

### Requirement: Etapas da consulta em ordem fixa
Cada consulta MUST seguir esta ordem: validar o código, identificar o tipo, ler o cache, buscar na web o que faltar ou estiver vencido, gravar a coleta no cache, ler os PDFs anexados, chamar a IA e gravar o resultado no histórico. Quando as buscas estiverem válidas no cache, a etapa de busca MUST ser pulada.

#### Scenario: Consulta sem cache
- **WHEN** o usuário consulta um ativo pela primeira vez
- **THEN** o sistema busca na web, grava no cache, chama a IA e grava no histórico, nessa ordem

#### Scenario: Consulta com cache válido
- **WHEN** o usuário consulta, sem pergunta, um ativo com as buscas válidas no cache
- **THEN** nenhuma requisição de busca é feita e a IA é chamada com as fontes do cache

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

### Requirement: Citações numeradas e lista de fontes
Cada fonte MUST receber um número, e a análise MUST citar as fontes por esse número entre colchetes. A lista de fontes MUST mostrar, para cada uma: o número, o tipo, o título, o veículo, a data de publicação quando houver, a data de coleta e o trecho usado. Links MUST abrir no navegador padrão do sistema, fora da janela do aplicativo.

#### Scenario: Número citado na análise
- **WHEN** a análise informa a cotação do ativo com base na segunda fonte
- **THEN** o texto traz a citação "[2]" junto ao número, e a fonte 2 aparece na lista com endereço e data de coleta

#### Scenario: Item da lista de fontes
- **WHEN** a fonte 1 é uma página de "exemplo.com.br" coletada em 15/11/2026 às 14:30
- **THEN** o item mostra "[1]", "Página da web", o título como link, "exemplo.com.br" e "Coletado em 15/11/2026 14:30"

#### Scenario: Fonte em PDF
- **WHEN** a fonte 3 é o arquivo "relatorio.pdf"
- **THEN** o item mostra "[3]", "PDF anexado" e o nome do arquivo, sem link

#### Scenario: Clique em uma fonte
- **WHEN** o usuário clica no título de uma fonte da web
- **THEN** o endereço abre no navegador padrão do sistema e a janela do aplicativo continua na mesma tela

#### Scenario: Ver o trecho usado
- **WHEN** o usuário expande uma fonte da lista
- **THEN** o trecho de texto coletado daquela fonte aparece

### Requirement: Lacunas da coleta visíveis
Quando houver lacunas, a tela MUST listá-las em um bloco "Não foi possível coletar", com o nome de cada parte e o motivo.

#### Scenario: Notícias indisponíveis
- **WHEN** a busca de notícias falhou
- **THEN** o bloco "Não foi possível coletar" lista "Notícias" com o motivo

### Requirement: Aviso de dados do cache e desatualizados
Quando as buscas vierem do cache, a tela MUST mostrar o selo "Dados do cache" com a data da coleta mais antiga. Quando estiverem vencidas, a tela MUST mostrar o aviso "Dados desatualizados: não foi possível atualizar. Última coleta em <data>."

#### Scenario: Dados vencidos sem rede
- **WHEN** a consulta devolve buscas vencidas do cache por falta de rede
- **THEN** o aviso de dados desatualizados aparece no topo do resultado, com a data da última coleta

### Requirement: Uma consulta por vez
O sistema MUST executar apenas uma consulta por vez. Enquanto uma consulta estiver em andamento, o botão "Pesquisar" MUST ser substituído por "Cancelar".

#### Scenario: Consulta em andamento
- **WHEN** uma consulta está em andamento
- **THEN** o botão mostra "Cancelar" e o código, o tipo, a pergunta, os anexos e "Atualizar dados" ficam desabilitados

#### Scenario: Fim da consulta
- **WHEN** a consulta termina, falha ou é cancelada
- **THEN** os campos do formulário voltam a ficar habilitados, com os valores digitados

### Requirement: Análise exibida com segurança
O texto da análise MUST ser exibido como Markdown formatado. Qualquer HTML ou script presente no texto recebido MUST ser neutralizado antes da exibição.

#### Scenario: Script no texto da IA
- **WHEN** o texto recebido da IA contém `<script>alert(1)</script>`
- **THEN** nenhum script é executado e o trecho não aparece como elemento ativo na página

### Requirement: Sem ordens e sem carteira
O aplicativo MUST NOT oferecer nenhuma função de envio de ordens, e MUST NOT pedir nem armazenar dados da carteira do usuário.

#### Scenario: Pergunta pedindo recomendação
- **WHEN** o usuário pergunta "Devo comprar PETR4?"
- **THEN** a análise apresenta os dados e os pontos a considerar, sem recomendar compra, venda ou manutenção, e o aviso legal aparece abaixo

### Requirement: Cancelamento em qualquer etapa
O usuário MUST poder cancelar a consulta em qualquer etapa, inclusive durante uma busca na web, uma espera entre tentativas ou a leitura de um PDF. O sistema MUST encerrar a consulta em até 1 segundo e MUST aceitar uma nova consulta em seguida. Uma consulta cancelada antes da exibição das fontes MUST NOT ser gravada no histórico.

#### Scenario: Cancelar durante a busca
- **WHEN** o serviço de busca não responde e o usuário clica em "Cancelar"
- **THEN** em até 1 segundo o botão volta a ser "Pesquisar" e nenhuma nova tentativa de busca é feita

#### Scenario: Cancelar durante a leitura de PDF
- **WHEN** um PDF está sendo lido e o usuário clica em "Cancelar"
- **THEN** em até 1 segundo o botão volta a ser "Pesquisar" e uma nova consulta pode ser iniciada

#### Scenario: Buscas já concluídas
- **WHEN** a busca de dados terminou e o usuário cancela durante a busca de notícias
- **THEN** o resultado da busca de dados continua no cache e a consulta não aparece no histórico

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

### Requirement: Formulário no rodapé da Pesquisa
Na tela de Pesquisa, o formulário MUST ficar em um painel fixo no rodapé da área central, visível em qualquer posição de rolagem do resultado. Os campos, os textos dos botões e as regras do formulário MUST continuar os mesmos.

#### Scenario: Nova pesquisa depois de ler o resultado
- **WHEN** o usuário rolou uma análise longa até o meio
- **THEN** o formulário continua visível no rodapé e aceita um novo código sem rolar a tela

#### Scenario: Muitos anexos em janela pequena
- **WHEN** a janela está em 800x560 e a consulta tem 5 PDFs anexados
- **THEN** o botão "Pesquisar" continua visível e a área do resultado ainda pode ser lida e rolada

### Requirement: Pedido exibido com o resultado
O pedido do usuário MUST aparecer em um balão acima do resultado, alinhado à direita, com o código do ativo e a pergunta feita. O balão MUST mostrar o pedido enviado, mesmo que o usuário altere o formulário depois. O texto do usuário MUST ser exibido como texto simples.

#### Scenario: Consulta com pergunta
- **WHEN** o usuário pesquisa "PETR4" com a pergunta "Como estão os dividendos?"
- **THEN** o balão aparece assim que a consulta começa, com "PETR4" e "Como estão os dividendos?"

#### Scenario: Consulta sem pergunta
- **WHEN** o usuário pesquisa "MXRF11" sem digitar uma pergunta
- **THEN** o balão mostra "MXRF11" e "Análise geral"

#### Scenario: Formulário alterado depois da consulta
- **WHEN** o resultado de "PETR4" está na tela e o usuário digita "VALE3" no campo do código
- **THEN** o balão continua mostrando "PETR4"

#### Scenario: Pesquisa aberta do histórico
- **WHEN** o usuário abre do histórico uma pesquisa de "PETR4"
- **THEN** o balão mostra "PETR4" e a pergunta gravada, acima da análise

### Requirement: Etapa sempre visível
Durante a consulta, o texto da etapa atual MUST aparecer junto do formulário e MUST continuar visível em qualquer posição de rolagem do resultado.

#### Scenario: Leitura durante a análise
- **WHEN** a análise está chegando e o usuário rola o resultado
- **THEN** "Gerando análise…" continua visível acima do formulário

### Requirement: Tela de Pesquisa sem resultado
Quando não houver consulta em andamento, resultado nem erro, a área central MUST orientar o usuário com o texto "Digite o código de um ativo para começar."

#### Scenario: Primeira abertura
- **WHEN** o usuário abre a tela de Pesquisa sem ter feito consultas
- **THEN** a área central mostra "Digite o código de um ativo para começar." e o campo do código está em foco

#### Scenario: Consulta cancelada antes das fontes
- **WHEN** o usuário cancela a consulta antes de as fontes aparecerem
- **THEN** o balão sai da tela e a orientação volta a aparecer
