# Spec Delta

## MODIFIED Requirements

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
- **WHEN** uma consulta com anexos mostra as fontes
- **THEN** a lista de anexos do formulário fica vazia, e os PDFs seguem como fontes da conversa

#### Scenario: PDF anexado para a próxima consulta
- **WHEN** uma consulta com "a.pdf" termina com resultado, o usuário anexa "b.pdf" e depois altera o texto do pedido
- **THEN** a lista de anexos mostra só "b.pdf"

#### Scenario: Consulta cancelada antes do resultado
- **WHEN** uma consulta com anexos é cancelada durante a coleta
- **THEN** os anexos voltam ao formulário junto com o texto

#### Scenario: Ativo não identificado
- **WHEN** uma consulta com anexos termina sem identificar o ativo e o usuário corrige o texto
- **THEN** os anexos continuam na lista

### Requirement: Uma consulta por vez
O sistema MUST executar apenas uma consulta por vez. Enquanto uma consulta estiver em andamento, o botão "Pesquisar" MUST ser substituído por "Cancelar".

#### Scenario: Consulta em andamento
- **WHEN** uma consulta está em andamento
- **THEN** o botão mostra "Cancelar" e o campo de texto, os anexos e "Atualizar dados" ficam desabilitados

#### Scenario: Fim da consulta
- **WHEN** a consulta termina, falha ou é cancelada
- **THEN** os campos do formulário voltam a ficar habilitados, vazios se as fontes foram mostradas, ou com o texto e os anexos enviados se não foram

### Requirement: Pedido exibido com o resultado
Cada pedido da conversa MUST aparecer em um balão acima da sua resposta, alinhado à direita, com o texto enviado. Assim que o pedido for interpretado, o balão MUST mostrar também o código, o tipo e as buscas escolhidas. O balão MUST mostrar o pedido enviado, mesmo que o usuário altere o formulário depois. O texto do usuário MUST ser exibido como texto simples.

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

#### Scenario: Conversa com três perguntas
- **WHEN** a conversa tem três perguntas
- **THEN** a tela mostra três balões, cada um seguido da sua resposta, na ordem em que foram enviados

### Requirement: Painel de referências
Quando houver um resultado na tela, as fontes MUST aparecer em um painel "Referências" à direita da análise, com a quantidade de fontes. Em uma conversa, o painel MUST mostrar as fontes de uma resposta por vez, começando pela mais recente, e indicar de qual pergunta são. O painel MUST ter rolagem própria e MUST aparecer tanto na tela de Pesquisa quanto em uma pesquisa aberta do histórico. Sem resultado na tela, o painel MUST NOT aparecer.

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

#### Scenario: Fontes de uma resposta anterior
- **WHEN** a conversa tem duas respostas e o usuário aciona "Ver referências" na primeira
- **THEN** o painel abre, se estiver escondido, com as fontes e os números citados na primeira resposta

#### Scenario: Nova resposta
- **WHEN** as fontes de uma nova pergunta chegam
- **THEN** o painel passa a mostrar as fontes da nova resposta
