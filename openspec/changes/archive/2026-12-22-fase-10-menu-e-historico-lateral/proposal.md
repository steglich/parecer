# Proposal

## Why

Para rever uma pesquisa, o usuário precisa sair da tela atual, abrir o Histórico e procurar na lista. Na referência escolhida, a navegação fica em uma coluna fixa à esquerda, e é ali que as pesquisas anteriores devem estar.

## What Changes

- Organizar a janela em painéis arredondados sobre uma moldura escura, com o menu em uma coluna fixa à esquerda.
- Dar um ícone a cada item do menu: Pesquisa, Histórico e Configurações.
- Mostrar no menu as 20 pesquisas mais recentes, que abrem com um clique.
- Atualizar essa lista ao fim de cada consulta e ao limpar os dados.
- Dar a cada tela um cabeçalho fixo com o título, com rolagem só no conteúdo.

A tela de Histórico continua existindo, com a lista completa que já mostra hoje.

Fora do escopo: itens da referência sem função equivalente no app (Dashboard, Tools, Scheduled, Profile, Analytics, Usage, Share), busca, renomear ou apagar itens do histórico e esconder o menu.

**Entrega ao fim da fase:** o usuário abre qualquer pesquisa recente a partir de qualquer tela, com um clique.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `app-shell`: organização em painéis, ícones do menu e pesquisas recentes.

## Impact

- **Pré-requisito**: fase 9 implementada.
- **Código**: `src/app/app.*`, `src/app/core/`, `src/app/features/`, `src/styles.scss` e o tamanho inicial da janela em `src-tauri/tauri.conf.json`. Os comandos do núcleo não mudam.
- **Dependências**: nenhuma nova.
