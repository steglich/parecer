# Proposal

## Why

Fase 3 de 4 do projeto "Parecer" (documento de origem: `openspec/Documentação Assistente de Pesquisa de Investimentos.md`). As fases 1 e 2 entregaram a janela, as configurações, o banco e o cliente de IA. Falta o que o usuário veio buscar: digitar um ativo e receber uma análise atualizada, com fontes e datas.

O material da análise vem de dois lugares, por decisão do usuário: uma **pesquisa na web** e os **PDFs que ele anexa à consulta**. Não há API de cotações.

## What Changes

- Criar a pesquisa na web pela API da Tavily, com uma busca de dados própria para cada tipo de ativo, uma busca de notícias e uma busca dirigida pela pergunta do usuário.
- Criar a leitura de PDFs anexados à consulta (até 5 arquivos de até 20 MB), com extração de texto no computador do usuário.
- Deduzir o tipo do ativo pelo formato do código, com escolha manual no formulário. Aceitar códigos da B3 e do exterior.
- Aplicar o limite de 1 requisição por segundo por domínio, com espera crescente em erro.
- Aplicar a validade do cache por tipo de busca e o uso de resultados vencidos quando não houver rede.
- Criar o fluxo completo da consulta: validar, ler cache, buscar, gravar, ler PDFs, chamar a IA e gravar no histórico.
- Criar a tela de Pesquisa, com anexos, progresso, análise em streaming com citações numeradas, aviso legal, lista de fontes com veículo e datas, e lacunas da coleta.
- Criar a tela de Histórico e a limpeza de cache e histórico.
- Mostrar as fontes coletadas quando a IA falhar, e permitir cancelar uma análise.

Fora do escopo desta fase: execução de ordens, acesso à carteira, tabela de indicadores estruturada, download direto de páginas HTML, leitura de PDFs digitalizados (OCR), conversa com várias mensagens e medições de desempenho (fase 4).

**Entrega ao fim da fase:** o usuário pesquisa PETR4, MXRF11, BOVA11 ou AAPL, com ou sem PDFs, e vê a análise com citações e as fontes, inclusive sem internet quando já houver buscas guardadas ou PDFs anexados.

## Capabilities

### New Capabilities

- `data-collection`: identificação do tipo de ativo, busca na web, leitura de PDFs anexados, rastreio de origem e data, limite de requisições.
- `asset-research`: fluxo completo de uma consulta e apresentação do resultado.

### Modified Capabilities

- `research-cache`: acrescenta validade por tipo de busca, o que não entra no cache, atualização forçada, consulta offline, histórico e limpeza.
- `ai-analysis`: acrescenta o comportamento dentro de uma consulta: configuração incompleta, falha que devolve as fontes coletadas, aviso legal e cancelamento.
- `app-shell`: acrescenta os formatos brasileiros de data e a interface que não trava durante a consulta.
- `settings-secrets`: acrescenta a garantia de que os dados só saem para o serviço de busca e para o provedor de IA.

## Impact

- **Pré-requisito**: fases 1 e 2 implementadas. Os tipos (`models.rs`), o banco (`db/`), o cofre (`secrets.rs`) e o cliente de IA (`ai/`) já existem.
- **Código novo**: `src-tauri/src/collector/`, `research.rs`, `commands/research.rs`, `commands/history.rs`. Telas `features/research` e `features/history`, e componentes em `shared/`.
- **Dependências externas em tempo de execução**:
  - Tavily (`api.tavily.com`). Exige uma chave do usuário. O plano gratuito dá 1.000 créditos por mês, e cada consulta gasta de 3 a 5.
  - O provedor de IA configurado, que passa a receber os trechos das páginas e o texto dos PDFs anexados.
- **Privacidade**: o texto dos PDFs é enviado ao provedor de IA e fica gravado no histórico local. A tela avisa do envio.
- **Qualidade dos dados**: os números vêm de trechos de páginas da web, e não de uma base conferida. Cada número é citado com a fonte, para o usuário conferir.
- **Fase seguinte**: a fase 4 mede e revisa o que esta fase entrega.
