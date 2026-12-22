# settings-secrets Specification

## Purpose
Permite ao usuário configurar o provedor de IA e a busca na web, e guarda as chaves de acesso no cofre do sistema operacional, fora do alcance da interface e dos logs.

## Requirements

### Requirement: Configurações do provedor de IA
O usuário MUST poder definir e salvar a URL base da API de IA, o nome do modelo e o tempo limite em segundos. Os valores padrão MUST ser: URL base `https://api.openai.com/v1`, modelo vazio e tempo limite de 60 segundos.

#### Scenario: Salvar configurações válidas
- **WHEN** o usuário informa a URL base `https://api.exemplo.com/v1`, o modelo `modelo-x` e o tempo limite 90, e clica em "Salvar"
- **THEN** os valores são gravados, a tela mostra "Configurações salvas" e os mesmos valores aparecem ao reabrir o aplicativo

#### Scenario: URL base inválida
- **WHEN** o usuário informa a URL base `api.exemplo.com` (sem `http://` ou `https://`) e clica em "Salvar"
- **THEN** nada é gravado e a tela mostra "A URL base deve começar com http:// ou https://"

#### Scenario: Tempo limite fora da faixa
- **WHEN** o usuário informa o tempo limite 3 ou 900 e clica em "Salvar"
- **THEN** nada é gravado e a tela mostra "O tempo limite deve ficar entre 5 e 600 segundos"

#### Scenario: Barra no fim da URL
- **WHEN** o usuário salva a URL base `https://api.exemplo.com/v1/`
- **THEN** o valor gravado é `https://api.exemplo.com/v1`, sem a barra final

### Requirement: Chaves no cofre do sistema operacional
A chave da API de IA e a chave do serviço de busca na web (Tavily) MUST ser guardados no cofre do sistema operacional. As chaves MUST NOT ser gravadas em arquivo, no banco de dados ou no código.

#### Scenario: Gravar a chave da IA
- **WHEN** o usuário digita uma chave no campo "Chave da API de IA" e clica em "Gravar chave"
- **THEN** a chave é guardada no cofre do sistema operacional, o campo é esvaziado e a tela mostra "Chave gravada"

#### Scenario: Remover a chave
- **WHEN** o usuário clica em "Remover chave" ao lado de uma chave gravada
- **THEN** a chave é apagada do cofre e a tela passa a mostrar "Nenhuma chave gravada"

### Requirement: Chave nunca exposta
A interface MUST NOT receber uma chave gravada em texto puro. A interface só MUST receber a informação de que a chave existe ou não. Chaves MUST NOT aparecer em logs nem em mensagens de erro.

#### Scenario: Tela de configurações com chave gravada
- **WHEN** o usuário abre a tela de Configurações com uma chave de IA já gravada
- **THEN** o campo da chave aparece vazio e a tela mostra "Chave gravada" sem nenhum trecho da chave

#### Scenario: Erro de autenticação no provedor
- **WHEN** o provedor de IA responde com erro de autenticação
- **THEN** a mensagem mostrada e o log não contêm a chave

### Requirement: Cofre indisponível
Quando o cofre do sistema operacional não estiver disponível, o aplicativo MUST avisar o usuário assim que a tela de Configurações for aberta, mesmo antes de uma chave ser gravada, e MUST manter a chave apenas na memória até o aplicativo ser fechado, sem gravá-la em disco.

#### Scenario: Gravar chave sem cofre
- **WHEN** o usuário grava uma chave em um sistema sem serviço de cofre ativo
- **THEN** a tela mostra "Cofre do sistema indisponível. A chave vale só até fechar o aplicativo." e o teste de conexão usa essa chave até o aplicativo fechar

#### Scenario: Abrir as Configurações sem cofre
- **WHEN** o usuário abre a tela de Configurações em um sistema sem serviço de cofre ativo, sem ter gravado chave desde a abertura do aplicativo
- **THEN** a tela mostra "Cofre do sistema indisponível. A chave vale só até fechar o aplicativo." junto do estado "Nenhuma chave gravada"

#### Scenario: Cofre volta a funcionar
- **WHEN** o cofre passa a responder e o usuário abre de novo a tela de Configurações
- **THEN** o aviso de cofre indisponível não aparece

#### Scenario: Remover chave que pode estar no cofre
- **WHEN** o cofre não responde, não há chave na memória e o usuário clica em "Remover chave"
- **THEN** a tela mostra "Não foi possível acessar o cofre do sistema." em vez de indicar que a chave foi removida

### Requirement: Teste de conexão com a IA
O usuário MUST poder testar a configuração de IA por um botão "Testar conexão", que faz uma chamada mínima ao provedor e informa o resultado.

#### Scenario: Conexão bem-sucedida
- **WHEN** o usuário clica em "Testar conexão" com URL, modelo e chave válidos
- **THEN** a tela mostra "Conexão bem-sucedida"

#### Scenario: Chave recusada
- **WHEN** o usuário clica em "Testar conexão" e o provedor responde 401
- **THEN** a tela mostra "A chave da API foi recusada pelo provedor. Confira a chave nas Configurações."

### Requirement: Quantidade de resultados por busca
O usuário MUST poder definir quantos resultados cada busca na web traz, entre 1 e 10. O valor padrão MUST ser 5.

#### Scenario: Valor padrão
- **WHEN** o usuário abre a tela de Configurações pela primeira vez
- **THEN** o campo "Resultados por busca" mostra 5

#### Scenario: Valor fora da faixa
- **WHEN** o usuário informa 0 ou 11 e clica em "Salvar"
- **THEN** nada é gravado e a tela mostra "A quantidade de resultados deve ficar entre 1 e 10"

### Requirement: Dados somente no computador do usuário
Configurações, cache e histórico MUST ficar apenas no computador do usuário. O aplicativo MUST enviar dados somente ao serviço de busca na web e ao provedor de IA configurado. O texto dos PDFs anexados MUST ser enviado somente ao provedor de IA.

#### Scenario: Destinos de rede de uma consulta
- **WHEN** o usuário faz uma consulta completa
- **THEN** as únicas conexões abertas pelo aplicativo são para `api.tavily.com` e para o domínio da URL base da IA

#### Scenario: PDF não vai para a busca
- **WHEN** o usuário faz uma consulta com um PDF anexado
- **THEN** nenhuma requisição ao serviço de busca contém texto do PDF

### Requirement: Validação da chave digitada
O sistema MUST remover espaços e quebras de linha das pontas da chave antes de guardá-la e MUST recusar uma chave vazia com uma mensagem própria.

#### Scenario: Chave colada com espaços
- **WHEN** o usuário cola uma chave com espaço no início e quebra de linha no fim e clica em "Gravar chave"
- **THEN** a chave é guardada sem esses caracteres

#### Scenario: Chave vazia
- **WHEN** o usuário clica em "Gravar chave" com o campo vazio ou só com espaços
- **THEN** nada é gravado, uma chave gravada antes continua valendo e a tela mostra "Digite a chave antes de gravar."
