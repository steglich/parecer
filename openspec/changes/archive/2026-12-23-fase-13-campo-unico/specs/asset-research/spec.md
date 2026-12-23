# Spec Delta

## MODIFIED Requirements

### Requirement: Formulário de pesquisa
A tela de Pesquisa MUST ter um único campo de texto obrigatório, "O que você quer saber?", com até 500 caracteres, um controle para anexar PDFs, a opção "Atualizar dados" e um botão "Pesquisar". Enter MUST iniciar a pesquisa e Shift+Enter MUST inserir uma linha.

#### Scenario: Foco ao abrir
- **WHEN** o usuário abre a tela de Pesquisa
- **THEN** o campo de texto está em foco, pronto para digitação

#### Scenario: Pesquisa só com o código
- **WHEN** o usuário digita "MXRF11" e pressiona Enter
- **THEN** a consulta começa com a pergunta padrão de análise geral para MXRF11

#### Scenario: Código vazio
- **WHEN** o campo está vazio ou só tem espaços
- **THEN** o botão "Pesquisar" fica desabilitado

#### Scenario: Pesquisa com pergunta
- **WHEN** o usuário digita "Como estão os dividendos de PETR4?" e clica em "Pesquisar"
- **THEN** a consulta começa e o texto digitado é enviado à IA junto com as fontes

#### Scenario: Texto em mais de uma linha
- **WHEN** o usuário pressiona Shift+Enter no campo
- **THEN** uma linha é inserida e a consulta não começa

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
- **WHEN** uma consulta com anexos termina com resultado e o usuário altera o texto do pedido
- **THEN** a lista de anexos fica vazia

#### Scenario: PDF anexado para a próxima consulta
- **WHEN** uma consulta com "a.pdf" termina com resultado, o usuário anexa "b.pdf" e depois altera o texto do pedido
- **THEN** a lista de anexos mostra só "b.pdf"

#### Scenario: Consulta cancelada antes do resultado
- **WHEN** uma consulta com anexos é cancelada durante a coleta e o usuário altera o texto do pedido
- **THEN** a lista de anexos fica vazia

#### Scenario: Ativo não identificado
- **WHEN** uma consulta com anexos termina sem identificar o ativo e o usuário corrige o texto
- **THEN** os anexos continuam na lista

### Requirement: Etapas da consulta em ordem fixa
Cada consulta MUST seguir esta ordem: interpretar o pedido, validar o código, ler o cache das buscas escolhidas, buscar na web o que faltar ou estiver vencido, gravar a coleta no cache, ler os PDFs anexados, chamar a IA e gravar o resultado no histórico. Quando as buscas estiverem válidas no cache, a etapa de busca MUST ser pulada.

#### Scenario: Consulta sem cache
- **WHEN** o usuário consulta um ativo pela primeira vez
- **THEN** o sistema interpreta o pedido, busca na web, grava no cache, chama a IA e grava no histórico, nessa ordem

#### Scenario: Consulta com cache válido
- **WHEN** o usuário consulta, sem pergunta, um ativo com as buscas válidas no cache
- **THEN** nenhuma requisição de busca é feita e a IA é chamada com as fontes do cache

### Requirement: Progresso visível
Durante a consulta, a interface MUST mostrar a etapa atual com um destes textos: "Entendendo o pedido…", "Consultando o cache…", "Pesquisando na web…", "Lendo PDFs…", "Gerando análise…". As fontes coletadas MUST estar disponíveis no painel "Referências" antes de a análise começar a chegar.

#### Scenario: Fontes antes da análise
- **WHEN** a coleta termina e a chamada à IA começa
- **THEN** o painel "Referências" já mostra a lista de fontes enquanto a etapa mostra "Gerando análise…"

#### Scenario: Painel escondido durante a consulta
- **WHEN** a coleta termina com 6 fontes e o usuário tinha escondido o painel
- **THEN** o painel continua escondido e a quantidade 6 aparece junto do botão "Mostrar referências"

### Requirement: Uma consulta por vez
O sistema MUST executar apenas uma consulta por vez. Enquanto uma consulta estiver em andamento, o botão "Pesquisar" MUST ser substituído por "Cancelar".

#### Scenario: Consulta em andamento
- **WHEN** uma consulta está em andamento
- **THEN** o botão mostra "Cancelar" e o campo de texto, os anexos e "Atualizar dados" ficam desabilitados

#### Scenario: Fim da consulta
- **WHEN** a consulta termina, falha ou é cancelada
- **THEN** os campos do formulário voltam a ficar habilitados, com os valores digitados

### Requirement: Formulário no rodapé da Pesquisa
Na tela de Pesquisa, o formulário MUST ficar em um painel fixo no rodapé da área central, visível em qualquer posição de rolagem do resultado.

#### Scenario: Nova pesquisa depois de ler o resultado
- **WHEN** o usuário rolou uma análise longa até o meio
- **THEN** o formulário continua visível no rodapé e aceita um novo pedido sem rolar a tela

#### Scenario: Muitos anexos em janela pequena
- **WHEN** a janela está em 800x560 e a consulta tem 5 PDFs anexados
- **THEN** o botão "Pesquisar" continua visível e a área do resultado ainda pode ser lida e rolada

### Requirement: Pedido exibido com o resultado
O pedido do usuário MUST aparecer em um balão acima do resultado, alinhado à direita, com o texto enviado. Assim que o pedido for interpretado, o balão MUST mostrar também o código, o tipo e as buscas escolhidas. O balão MUST mostrar o pedido enviado, mesmo que o usuário altere o formulário depois. O texto do usuário MUST ser exibido como texto simples.

#### Scenario: Consulta com pergunta
- **WHEN** o usuário envia "Como estão os dividendos de PETR4?"
- **THEN** o balão aparece assim que a consulta começa, com esse texto, e depois da interpretação mostra também "PETR4 · Ação · dados e pergunta", conforme as buscas escolhidas

#### Scenario: Consulta sem pergunta
- **WHEN** o usuário envia só "MXRF11"
- **THEN** o balão mostra "MXRF11" e, depois da interpretação, "MXRF11 · FII · dados e notícias"

#### Scenario: Formulário alterado depois da consulta
- **WHEN** o resultado de "PETR4" está na tela e o usuário digita "VALE3" no campo
- **THEN** o balão continua mostrando o pedido de "PETR4"

#### Scenario: Pesquisa aberta do histórico
- **WHEN** o usuário abre do histórico uma pesquisa de "PETR4"
- **THEN** o balão mostra a pergunta gravada, o código, o tipo e as buscas daquela pesquisa, acima da análise

#### Scenario: Pesquisa gravada antes desta versão
- **WHEN** o usuário abre uma pesquisa antiga, sem registro das buscas escolhidas
- **THEN** o balão mostra a pergunta, o código e o tipo, sem citar buscas

### Requirement: Tela de Pesquisa sem resultado
Quando não houver consulta em andamento, resultado nem erro, a área central MUST orientar o usuário com o texto "Digite o código de um ativo ou faça uma pergunta sobre ele."

#### Scenario: Primeira abertura
- **WHEN** o usuário abre a tela de Pesquisa sem ter feito consultas
- **THEN** a área central mostra "Digite o código de um ativo ou faça uma pergunta sobre ele." e o campo de texto está em foco

#### Scenario: Consulta cancelada antes das fontes
- **WHEN** o usuário cancela a consulta antes de as fontes aparecerem
- **THEN** o balão sai da tela e a orientação volta a aparecer
