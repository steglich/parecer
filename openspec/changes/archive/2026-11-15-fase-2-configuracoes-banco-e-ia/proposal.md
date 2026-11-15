# Proposal

## Why

Fase 2 de 4 do projeto "Parecer" (documento de origem: `openspec/Documentação Assistente de Pesquisa de Investimentos.md`). Com o esqueleto da fase 1 pronto, o app precisa das peças que não dependem de coleta de dados: onde guardar informação, como o usuário configura o provedor de IA e como o núcleo conversa com esse provedor.

## What Changes

- Criar os tipos de dados compartilhados entre núcleo e interface.
- Criar o banco SQLite local, com as tabelas de configurações, cache e histórico, e as funções de leitura e gravação de cada uma.
- Criar a tela de Configurações: URL base, modelo e tempo limite da IA, quantidade de resultados por busca na web e gravação das chaves.
- Guardar a chave da API de IA e a chave do serviço de busca na web (Tavily) no cofre do sistema operacional, sem expor o valor à interface nem aos logs.
- Criar o cliente da API de IA no formato chat completions, com streaming, tempo limite, cancelamento e mensagens de erro claras.
- Criar o botão "Testar conexão" com o provedor de IA.

Fora do escopo desta fase: busca na web, leitura de PDFs, fluxo de pesquisa e telas de Pesquisa e Histórico (fase 3). Nesta fase o cliente de IA é exercitado por testes automáticos e pelo botão "Testar conexão".

**Entrega ao fim da fase:** o usuário abre Configurações, salva URL, modelo e chave, fecha e reabre o app com os valores preservados, e "Testar conexão" informa se o provedor respondeu.

## Capabilities

### New Capabilities

- `settings-secrets`: configurações do usuário e guarda das chaves no cofre do sistema operacional.
- `ai-analysis`: chamada em streaming à API compatível com OpenAI, montagem do prompt e tratamento de falhas do provedor.
- `research-cache`: armazenamento local dos dados e das análises. Nesta fase, só a criação do banco.

### Modified Capabilities

- `app-shell`: acrescenta o requisito de erros com código estável e mensagem em português.

## Impact

- **Pré-requisito**: fase 1 (`fase-1-esqueleto-tauri-angular`) implementada. O projeto, as dependências e o comando `ping` já existem.
- **Código novo**: `src-tauri/src/models.rs`, `state.rs`, `secrets.rs`, `db/`, `ai/`, `commands/settings.rs`. Tela `src/app/features/settings`.
- **Dados locais**: cria `parecer.db` na pasta de dados do app e entradas no cofre do sistema operacional.
- **Rede**: o app passa a chamar o provedor de IA configurado, só pelo núcleo.
- **Fase seguinte**: a fase 3 usa os tipos, o banco e o cliente de IA criados aqui.
