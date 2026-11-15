# Spec Delta

## ADDED Requirements

### Requirement: Erros em linguagem clara
Toda falha devolvida pelo núcleo MUST chegar à interface com um código estável e uma mensagem em português, e a interface MUST mostrar essa mensagem ao usuário. Mensagens de erro MUST NOT conter chaves de API ou tokens.

#### Scenario: Erro de validação mostrado ao usuário
- **WHEN** o usuário salva as Configurações com a URL base `api.exemplo.com`
- **THEN** a interface mostra a mensagem "A URL base deve começar com http:// ou https://" recebida do núcleo

#### Scenario: Mensagem sem dados sensíveis
- **WHEN** o teste de conexão falha porque o provedor recusou a chave
- **THEN** a mensagem mostrada não contém a chave nem parte dela
