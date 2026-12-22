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

### Requirement: Identidade visual
A interface MUST usar o laranja `#FF6200` como cor de destaque, o preto `#0F0F0F` na moldura e no texto, a areia `#EEEADE` no fundo das áreas de conteúdo e o creme `#FBF8F0` em blocos, campos e botões. O menu lateral MUST ter fundo escuro. As três telas MUST seguir a mesma paleta.

#### Scenario: Cores das telas
- **WHEN** o usuário navega por Pesquisa, Histórico e Configurações
- **THEN** as três telas têm fundo areia, blocos e campos em creme e texto preto, ao lado do menu escuro

#### Scenario: Ação principal
- **WHEN** a tela de Pesquisa mostra o botão "Pesquisar" habilitado
- **THEN** o botão tem fundo laranja, e os botões secundários da tela têm fundo creme

#### Scenario: Item ativo do menu
- **WHEN** o usuário está na tela de Configurações
- **THEN** o item "Configurações" do menu aparece com texto laranja sobre um fundo diferente do fundo dos demais itens

### Requirement: Fonte distribuída com o aplicativo
Todos os textos da interface MUST usar a fonte Chivo Mono, carregada dos arquivos do próprio aplicativo, sem depender da internet nem de fontes instaladas no sistema.

#### Scenario: Computador sem internet e sem a fonte instalada
- **WHEN** o usuário abre o build de release sem internet, em um computador que não tem a Chivo Mono
- **THEN** títulos, textos, campos e botões aparecem em Chivo Mono, com os acentos corretos

### Requirement: Aparência independente do tema do sistema
A interface MUST ter a mesma aparência com o sistema em tema claro ou escuro.

#### Scenario: Sistema em tema escuro
- **WHEN** o sistema operacional está em tema escuro e o usuário abre o aplicativo
- **THEN** as telas aparecem com as mesmas cores do tema claro, inclusive campos, listas de opções e barras de rolagem

### Requirement: Contraste e foco visíveis
Todo texto habilitado MUST ter contraste de pelo menos 4,5:1 com o fundo. O elemento com foco do teclado MUST ter um contorno com contraste de pelo menos 3:1 com o fundo. Situações de erro e de sucesso MUST ser informadas por texto, e não só pela cor.

#### Scenario: Texto sobre o laranja
- **WHEN** um texto aparece sobre o fundo laranja `#FF6200`
- **THEN** o texto é preto `#0F0F0F`, porque o branco teria contraste de apenas 3:1

#### Scenario: Navegação por teclado
- **WHEN** o usuário percorre o menu e o formulário com a tecla Tab
- **THEN** cada elemento focado mostra um contorno visível, tanto no menu escuro quanto nas áreas claras
