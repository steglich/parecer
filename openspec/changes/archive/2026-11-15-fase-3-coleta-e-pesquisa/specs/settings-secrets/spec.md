# Spec Delta

## ADDED Requirements

### Requirement: Dados somente no computador do usuário
Configurações, cache e histórico MUST ficar apenas no computador do usuário. O aplicativo MUST enviar dados somente ao serviço de busca na web e ao provedor de IA configurado. O texto dos PDFs anexados MUST ser enviado somente ao provedor de IA.

#### Scenario: Destinos de rede de uma consulta
- **WHEN** o usuário faz uma consulta completa
- **THEN** as únicas conexões abertas pelo aplicativo são para `api.tavily.com` e para o domínio da URL base da IA

#### Scenario: PDF não vai para a busca
- **WHEN** o usuário faz uma consulta com um PDF anexado
- **THEN** nenhuma requisição ao serviço de busca contém texto do PDF
