# Proposal

## Why

A interface usa cores genéricas e a fonte do sistema, sem identidade própria. O usuário escolheu uma referência visual com paleta e tipografia definidas, e as fases seguintes precisam dessa base pronta para reorganizar as telas.

## What Changes

- Adotar a paleta da referência: laranja `#FF6200`, preto `#0F0F0F`, areia `#EEEADE` e creme `#FBF8F0`, com menu lateral escuro.
- Usar a fonte Chivo Mono em toda a interface, distribuída com o aplicativo.
- Padronizar botões, campos, blocos, selos e avisos com essa paleta e cantos arredondados.
- Usar a mesma aparência com o sistema em tema claro ou escuro. O tema escuro automático atual deixa de existir.

Fora do escopo: mudar a posição dos elementos (fases 10 a 12), seletor de tema, novo ícone do aplicativo e logotipo.

**Entrega ao fim da fase:** as três telas funcionam como antes, com as cores e a fonte da referência.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `app-shell`: identidade visual, aparência única e contraste mínimo.

## Impact

- **Pré-requisito**: nenhum além do código atual. As fases 10, 11 e 12 dependem desta.
- **Código**: `src/styles.scss`, os arquivos `.scss` de `src/app/` e `package.json`. Nenhuma mudança no núcleo.
- **Dependências**: `@fontsource-variable/chivo-mono` (licença OFL 1.1, cerca de 150 kB).
