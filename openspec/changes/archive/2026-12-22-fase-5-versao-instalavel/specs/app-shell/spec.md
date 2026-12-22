# Spec Delta

## ADDED Requirements

### Requirement: Aparência igual na versão instalada
A versão gerada pelo build de release MUST aplicar todos os estilos da interface, com a mesma aparência da versão de desenvolvimento, sem relaxar a política de segurança de conteúdo da janela.

#### Scenario: Tela de Pesquisa no build de release
- **WHEN** o usuário abre o aplicativo gerado pelo build de release
- **THEN** o menu aparece como coluna lateral com um item por linha e os campos do formulário aparecem alinhados e com espaçamento, como em desenvolvimento

#### Scenario: Demais telas no build de release
- **WHEN** o usuário navega para "Histórico" e "Configurações" no build de release
- **THEN** as duas telas aparecem com seus estilos aplicados
