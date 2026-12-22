# Proposal

## Why

Não há, neste computador, registro de uma pesquisa concluída com Tavily e IA reais: o banco local nunca gravou uma análise. Os testes automáticos usam servidores falsos e não provam que o app funciona com os provedores de verdade.

## What Changes

- Executar um roteiro de ponta a ponta no build de release, com as chaves do usuário.
- Registrar o resultado de cada passo em `docs/validacao-ponta-a-ponta.md`.
- Conferir uma amostra de números da análise com as fontes citadas.

Fora do escopo: corrigir o que o roteiro encontrar. Cada defeito vira uma change própria ou uma tarefa em uma change ainda aberta, com a aprovação do usuário.

**Entrega ao fim da fase:** documento com o que funcionou, o que falhou e o que não foi testado.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

Nenhuma. A change só valida e documenta, e por isso declara `skip_specs: true`.

## Impact

- **Pré-requisito**: fases 5 e 6 implementadas, uma chave da Tavily e uma chave de um provedor de IA.
- **Participação do usuário**: só ele digita as chaves, na tela de Configurações.
- **Custo**: créditos da Tavily (3 por consulta sem pergunta e 5 com pergunta, segundo o README) e tokens do provedor de IA.
- **Código**: nenhum.
- **Documentos**: `docs/validacao-ponta-a-ponta.md` (novo) e, se preciso, `README.md`.
