# Spec Delta

## ADDED Requirements

### Requirement: Validação da chave digitada
O sistema MUST remover espaços e quebras de linha das pontas da chave antes de guardá-la e MUST recusar uma chave vazia com uma mensagem própria.

#### Scenario: Chave colada com espaços
- **WHEN** o usuário cola uma chave com espaço no início e quebra de linha no fim e clica em "Gravar chave"
- **THEN** a chave é guardada sem esses caracteres

#### Scenario: Chave vazia
- **WHEN** o usuário clica em "Gravar chave" com o campo vazio ou só com espaços
- **THEN** nada é gravado, uma chave gravada antes continua valendo e a tela mostra "Digite a chave antes de gravar."

## MODIFIED Requirements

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
