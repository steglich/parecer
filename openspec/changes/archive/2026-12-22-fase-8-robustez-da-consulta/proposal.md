# Proposal

## Why

A consulta funciona no caminho feliz, mas responde mal quando algo falha: "Cancelar" pode levar minutos, um PDF pode prender o app até reiniciar, mensagens apontam a causa errada e uma falha no histórico descarta uma análise pronta.

## What Changes

- Interromper a consulta em até 1 segundo, em qualquer etapa.
- Abandonar a leitura de um PDF depois de 60 segundos.
- Não guardar buscas vazias no cache.
- Corrigir as mensagens de serviço de busca fora do ar, tempo esgotado e PDF ilegível sem outra fonte.
- Registrar o motivo quando dados vencidos do cache substituem uma busca.
- Mostrar o resultado mesmo se a gravação no histórico falhar.
- Mostrar uma mensagem quando o banco local não abrir.
- Desabilitar os campos do formulário durante a consulta e esvaziar os anexos também depois de um cancelamento.

Fora do escopo: paginação e remoção individual no histórico, corte automático do conteúdo enviado à IA, reparo de banco danificado e distribuição (CI, licença, outros sistemas).

**Entrega ao fim da fase:** toda falha conhecida da consulta termina rápido, com a causa certa na tela e sem perder o que já foi obtido.

## Capabilities

### New Capabilities

Nenhuma.

### Modified Capabilities

- `asset-research`: cancelamento em qualquer etapa, campos desabilitados e anexos depois de cancelar.
- `data-collection`: tempo limite por PDF, erros sem fonte e lacunas quando dados guardados são usados.
- `research-cache`: buscas vazias, falha ao gravar o histórico e falha ao abrir o banco.

## Impact

- **Pré-requisito**: fase 5 implementada. Não depende do código das fases 6 e 7, mas é melhor vir depois da 7, que pode acrescentar correções.
- **Código**: `src-tauri/src/research.rs`, `collector/pdf.rs`, `collector/http.rs`, `collector/tavily.rs`, `models.rs`, `db/history_repo.rs`, `lib.rs`, `src/app/features/research/`, `src/app/shared/result-view/` e `src/app/core/`.
- **Dados existentes**: sem migração. Entradas vazias antigas do cache são ignoradas.
- **Dependências**: nenhuma nova.
