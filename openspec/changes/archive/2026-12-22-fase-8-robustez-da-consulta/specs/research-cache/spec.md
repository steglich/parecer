# Spec Delta

## ADDED Requirements

### Requirement: Busca vazia não entra no cache
Uma busca que não trouxe nenhum resultado MUST NOT ser gravada no cache nem substituir uma entrada existente. Uma entrada vazia gravada por uma versão anterior MUST ser ignorada.

#### Scenario: Repetir uma busca que voltou vazia
- **WHEN** a busca de notícias de "PETR4" volta vazia e o usuário consulta "PETR4" de novo 5 minutos depois
- **THEN** a busca de notícias é feita de novo

#### Scenario: Entrada vazia antiga
- **WHEN** o cache tem uma entrada válida, mas sem resultados, gravada por uma versão anterior
- **THEN** o sistema faz a busca como se a entrada não existisse

### Requirement: Falha ao abrir os dados locais
Quando o banco local não puder ser aberto, o aplicativo MUST mostrar uma mensagem antes de fechar, com a pasta dos dados, e MUST NOT apagar nem recriar o arquivo existente.

#### Scenario: Arquivo do banco danificado
- **WHEN** o aplicativo abre e o arquivo do banco está danificado ou sem permissão de leitura
- **THEN** uma janela mostra "Não foi possível abrir os dados do Parecer em <pasta>. Verifique o espaço em disco e as permissões da pasta.", o arquivo não é alterado e o aplicativo fecha quando o usuário confirma

## MODIFIED Requirements

### Requirement: Histórico de análises
O sistema MUST gravar cada consulta concluída no histórico, com código, tipo de ativo, pergunta, fontes usadas, texto da análise, modelo de IA, situação da análise e data. O histórico MUST poder ser listado e aberto sem internet.

#### Scenario: Listar histórico
- **WHEN** o usuário abre a tela de Histórico após fazer 3 consultas
- **THEN** a lista mostra as 3 consultas, da mais recente para a mais antiga, com código, tipo, pergunta e data

#### Scenario: Abrir item do histórico offline
- **WHEN** o usuário abre um item do histórico sem internet
- **THEN** a tela mostra a análise, as fontes numeradas com seus trechos e as datas de coleta daquela consulta, com o aviso legal

#### Scenario: Consulta com falha de IA no histórico
- **WHEN** uma consulta termina com falha na IA
- **THEN** o item é gravado no histórico com a situação "IA indisponível" e as fontes coletadas, sem texto de análise

#### Scenario: Lista vazia
- **WHEN** o usuário abre a tela de Histórico sem ter feito consultas
- **THEN** a tela mostra "Nenhuma pesquisa ainda"

#### Scenario: Falha ao gravar no histórico
- **WHEN** a consulta termina e a gravação no histórico falha
- **THEN** a tela mostra o resultado completo, com análise e fontes, e o aviso "Não foi possível gravar esta pesquisa no histórico."
