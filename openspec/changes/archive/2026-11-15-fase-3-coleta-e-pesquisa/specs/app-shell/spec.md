# Spec Delta

## ADDED Requirements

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
