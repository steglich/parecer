# Proposal

## Why

As fontes aparecem no fim do resultado, depois de toda a análise. Para conferir uma citação como "[2]", o usuário rola a tela e perde o ponto da leitura.

## What Changes

- Mostrar as fontes de cada resultado em um painel "Referências" à direita, ao lado da análise.
- Permitir esconder e mostrar o painel. Escondido, ele vira uma faixa estreita com o botão e a quantidade de fontes.
- Lembrar a escolha entre telas e entre aberturas do aplicativo.
- Abrir o painel quando não houver análise por falha ou falta de configuração da IA, pois as fontes são tudo o que há para ver.
- Ajustar o aviso de IA indisponível, que hoje diz "Veja abaixo as fontes coletadas".

O painel vale para a tela de Pesquisa e para as pesquisas abertas do histórico. As lacunas, o aviso legal e a data de referência continuam junto da análise, para não sumirem quando o painel for escondido.

Fora do escopo: clicar em "[2]" para ir até a fonte, redimensionar o painel e os blocos "Connections" e "Skills" da referência, que não têm equivalente no app.

**Entrega ao fim da fase:** o usuário lê a análise e confere as fontes lado a lado, e esconde o painel quando quiser mais espaço.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `asset-research`: painel de referências, opção de esconder, ordem do resultado e fontes visíveis durante a análise.
- `ai-analysis`: aviso e exibição das fontes quando a IA falha.

## Impact

- **Pré-requisito**: fase 10 implementada.
- **Código**: `src/app/shared/`, `src/app/features/research/`, `src/app/features/history/history-detail/` e `src/app/core/`. Nenhuma mudança no núcleo nem no banco.
- **Dependências**: nenhuma nova.
