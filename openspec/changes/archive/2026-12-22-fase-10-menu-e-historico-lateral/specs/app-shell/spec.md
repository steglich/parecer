# Spec Delta

## ADDED Requirements

### Requirement: Janela organizada em painéis
A janela MUST mostrar o menu em uma coluna fixa à esquerda e a tela atual em um painel ao lado, sobre uma moldura escura. Cada tela MUST ter um cabeçalho com seu título, que continua visível enquanto o conteúdo rola. A janela MUST NOT ter rolagem horizontal em nenhum tamanho a partir de 800x560.

#### Scenario: Conteúdo longo
- **WHEN** o usuário rola uma análise longa
- **THEN** o menu e o cabeçalho da tela continuam no lugar e só o conteúdo se move

#### Scenario: Janela no tamanho mínimo
- **WHEN** a janela está em 800x560
- **THEN** o menu e a tela atual aparecem lado a lado, sem conteúdo cortado e sem rolagem horizontal

### Requirement: Ícones no menu
Cada item do menu MUST mostrar um ícone ao lado do nome. O ícone MUST NOT substituir o nome nem ser anunciado por leitores de tela.

#### Scenario: Itens do menu
- **WHEN** o usuário abre o aplicativo
- **THEN** "Pesquisa", "Histórico" e "Configurações" aparecem no menu, cada um com seu ícone e seu nome

### Requirement: Pesquisas recentes no menu
O menu MUST mostrar, sob o título "Recentes", até 20 pesquisas do histórico, da mais recente para a mais antiga, com o código do ativo e a data. O bloco MUST ter rolagem própria, sem deslocar os itens do menu. Clicar em uma pesquisa MUST abrir seu resultado gravado, sem fazer uma nova consulta.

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

### Requirement: Pesquisas recentes sempre atualizadas
O bloco "Recentes" MUST refletir o histórico sem que o usuário precise reabrir o aplicativo ou trocar de tela.

#### Scenario: Fim de uma consulta
- **WHEN** uma consulta termina e é gravada no histórico, com o usuário em qualquer tela
- **THEN** ela aparece no topo do bloco "Recentes"

#### Scenario: Limpeza dos dados
- **WHEN** o usuário limpa o cache e o histórico nas Configurações
- **THEN** o bloco passa a mostrar "Nenhuma pesquisa ainda"
