# Spec Delta

## ADDED Requirements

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
- **WHEN** uma consulta com anexos termina e o usuário altera o código do ativo
- **THEN** a lista de anexos fica vazia

#### Scenario: Consulta cancelada antes do resultado
- **WHEN** uma consulta com anexos é cancelada durante a coleta e o usuário altera o código do ativo
- **THEN** a lista de anexos fica vazia

### Requirement: Uma consulta por vez
O sistema MUST executar apenas uma consulta por vez. Enquanto uma consulta estiver em andamento, o botão "Pesquisar" MUST ser substituído por "Cancelar".

#### Scenario: Consulta em andamento
- **WHEN** uma consulta está em andamento
- **THEN** o botão mostra "Cancelar" e o código, o tipo, a pergunta, os anexos e "Atualizar dados" ficam desabilitados

#### Scenario: Fim da consulta
- **WHEN** a consulta termina, falha ou é cancelada
- **THEN** os campos do formulário voltam a ficar habilitados, com os valores digitados
