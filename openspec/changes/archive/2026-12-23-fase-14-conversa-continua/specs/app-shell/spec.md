# Spec Delta

## MODIFIED Requirements

### Requirement: Pesquisas recentes no menu
O menu MUST mostrar, sob o título "Recentes", até 20 conversas do histórico, da mais recente para a mais antiga, com o código do ativo e a data da última resposta. O bloco MUST ter rolagem própria, sem deslocar os itens do menu. Clicar em uma conversa MUST abrir suas perguntas e respostas gravadas, sem fazer uma nova consulta.

#### Scenario: Abrir uma pesquisa recente
- **WHEN** o usuário está em Configurações e clica em "PETR4" no bloco "Recentes"
- **THEN** a tela mostra a análise gravada de "PETR4" e o item fica marcado como ativo no menu

#### Scenario: Trocar de uma pesquisa para outra
- **WHEN** o usuário está vendo a pesquisa de "PETR4" e clica em "MXRF11" no bloco "Recentes"
- **THEN** a tela passa a mostrar a análise gravada de "MXRF11", sem restos do resultado anterior

#### Scenario: Muitas pesquisas
- **WHEN** o histórico tem 60 pesquisas
- **THEN** o bloco mostra as 20 mais recentes e a tela de Histórico continua dando acesso às demais que já lista

#### Scenario: Histórico vazio
- **WHEN** ainda não há pesquisas no histórico
- **THEN** o bloco mostra "Nenhuma pesquisa ainda"

#### Scenario: Falha ao ler o histórico
- **WHEN** o núcleo devolve um erro ao listar o histórico
- **THEN** o bloco mostra a mensagem do erro e os itens do menu continuam funcionando

#### Scenario: Conversa antiga continuada
- **WHEN** o usuário continua uma conversa que estava no fim da lista
- **THEN** ela passa para o topo do bloco, sem aparecer duas vezes
