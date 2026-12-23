# Spec Delta

## MODIFIED Requirements

### Requirement: Atualização forçada
O usuário MUST poder ignorar o cache em uma consulta, por um controle "Atualizar dados". Nesse caso o sistema MUST refazer todas as buscas escolhidas para o pedido e substituir as entradas do cache correspondentes.

#### Scenario: Forçar atualização
- **WHEN** o usuário marca "Atualizar dados" para um ativo com cache válido
- **THEN** o sistema refaz todas as buscas escolhidas e o resultado não é marcado como "do cache"
