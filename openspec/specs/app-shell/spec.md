# app-shell Specification

## Purpose
Define a casca do aplicativo desktop Parecer: a janela, a navegação entre telas, a ponte entre interface e núcleo, o idioma e as metas de desempenho.

## Requirements

### Requirement: Janela desktop com três telas
O aplicativo MUST abrir uma única janela nativa com o título "Parecer" e oferecer navegação entre três telas: Pesquisa, Histórico e Configurações. A tela inicial MUST ser a Pesquisa.

#### Scenario: Abertura do aplicativo
- **WHEN** o usuário abre o aplicativo
- **THEN** a janela mostra a tela de Pesquisa e um menu com os itens "Pesquisa", "Histórico" e "Configurações"

#### Scenario: Navegação pelo menu
- **WHEN** o usuário clica em "Configurações" no menu
- **THEN** a tela de Configurações aparece sem recarregar a janela e o item do menu fica marcado como ativo

### Requirement: Rede somente pelo núcleo
A interface MUST NOT fazer nenhuma requisição de rede a servidores externos. Toda chamada à internet e à API de IA MUST ser feita pelo núcleo, acionado pela interface por comandos IPC.

#### Scenario: Interface bloqueada para rede externa
- **WHEN** o código da interface tenta abrir uma conexão HTTP para um domínio externo
- **THEN** a política de segurança de conteúdo da janela bloqueia a conexão

#### Scenario: Comando IPC de teste
- **WHEN** a interface chama o comando de teste `ping` com a mensagem "olá"
- **THEN** o núcleo responde com o texto "pong: olá"

### Requirement: Erros em linguagem clara
Toda falha devolvida pelo núcleo MUST chegar à interface com um código estável e uma mensagem em português, e a interface MUST mostrar essa mensagem ao usuário. Mensagens de erro MUST NOT conter chaves de API ou tokens.

#### Scenario: Erro de validação mostrado ao usuário
- **WHEN** o usuário salva as Configurações com a URL base `api.exemplo.com`
- **THEN** a interface mostra a mensagem "A URL base deve começar com http:// ou https://" recebida do núcleo

#### Scenario: Mensagem sem dados sensíveis
- **WHEN** o teste de conexão falha porque o provedor recusou a chave
- **THEN** a mensagem mostrada não contém a chave nem parte dela

### Requirement: Interface em português do Brasil
Todos os textos fixos da interface MUST estar em português do Brasil. Datas com hora MUST usar o formato `dd/MM/aaaa HH:mm` no fuso de Brasília, e datas sem hora MUST usar `dd/MM/aaaa`.

#### Scenario: Formatação de data de coleta
- **WHEN** a interface exibe a data de coleta `2026-11-15T17:30:00Z`
- **THEN** o texto mostrado é "15/11/2026 14:30"

#### Scenario: Data de publicação reconhecida
- **WHEN** a fonte informa a data de publicação "Mon, 09 Nov 2026 12:00:00 GMT"
- **THEN** o texto mostrado é "09/11/2026"

#### Scenario: Data de publicação em formato desconhecido
- **WHEN** a fonte informa a data de publicação em um texto que não pode ser interpretado como data
- **THEN** a interface mostra o texto como veio da fonte

### Requirement: Interface nunca bloqueada
Busca na web, leitura de PDF, acesso ao banco e chamada de IA MUST rodar em tarefas assíncronas no núcleo. A interface MUST reagir a cada ação do usuário em até 100 ms, mesmo durante uma consulta em andamento.

#### Scenario: Navegação durante uma consulta
- **WHEN** uma consulta está em andamento e o usuário clica em "Histórico"
- **THEN** a tela de Histórico aparece em até 100 ms e a consulta continua em segundo plano

#### Scenario: PDF grande
- **WHEN** o núcleo está extraindo o texto de um PDF de 20 MB
- **THEN** a interface continua respondendo a cliques e à navegação

### Requirement: Abertura rápida e instalador leve
O aplicativo MUST mostrar a tela inicial em menos de 2 segundos após ser aberto em um computador comum, e o instalador MUST ter menos de 20 MB.

#### Scenario: Medição de abertura
- **WHEN** o build de release é aberto e o tempo até a tela de Pesquisa ficar visível é medido em 5 execuções
- **THEN** a mediana das medições é menor que 2 segundos

#### Scenario: Medição do instalador
- **WHEN** o instalador é gerado pelo build de release
- **THEN** o arquivo do instalador tem menos de 20 MB

### Requirement: Aparência igual na versão instalada
A versão gerada pelo build de release MUST aplicar todos os estilos da interface, com a mesma aparência da versão de desenvolvimento, sem relaxar a política de segurança de conteúdo da janela.

#### Scenario: Tela de Pesquisa no build de release
- **WHEN** o usuário abre o aplicativo gerado pelo build de release
- **THEN** o menu aparece como coluna lateral com um item por linha e os campos do formulário aparecem alinhados e com espaçamento, como em desenvolvimento

#### Scenario: Demais telas no build de release
- **WHEN** o usuário navega para "Histórico" e "Configurações" no build de release
- **THEN** as duas telas aparecem com seus estilos aplicados
