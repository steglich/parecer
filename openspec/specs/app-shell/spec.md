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
