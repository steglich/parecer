# Spec Delta

## ADDED Requirements

### Requirement: Análise exige configuração completa
Uma consulta MUST chamar a IA somente quando houver chave de IA gravada e modelo definido. Sem isso, o sistema MUST devolver as fontes coletadas com a orientação de configurar a IA, e MUST NOT tratar a situação como falha da consulta.

#### Scenario: Consulta sem chave ou sem modelo
- **WHEN** o usuário faz uma consulta sem chave de IA gravada ou sem modelo definido
- **THEN** nenhuma chamada à IA é feita, as fontes coletadas são mostradas e a mensagem é "Configure a URL, o modelo e a chave da API de IA nas Configurações para receber a análise."

### Requirement: Falha da IA devolve as fontes coletadas
Quando a chamada à IA falhar por qualquer motivo, o sistema MUST devolver as fontes coletadas, com seus trechos e datas, junto com a mensagem do erro. A falha da IA MUST NOT apagar nem esconder as fontes coletadas.

#### Scenario: Provedor fora do ar
- **WHEN** a coleta termina com sucesso e o provedor de IA responde 500
- **THEN** a interface mostra as fontes coletadas com seus trechos e datas, e o aviso "A análise por IA não está disponível agora. Veja abaixo as fontes coletadas."

#### Scenario: Falha no meio do streaming
- **WHEN** a conexão cai depois de parte do texto já ter chegado
- **THEN** a interface mantém o texto parcial marcado como "Análise incompleta", mostra as fontes coletadas e a mensagem do erro

### Requirement: Aviso legal em toda análise
Toda análise mostrada, completa, parcial ou vinda do histórico, MUST vir acompanhada do aviso: "Este conteúdo é informação geral gerada por IA com base em dados públicos. Não é recomendação de investimento. A IA pode errar ou usar dados desatualizados. Confira as fontes antes de decidir." O aviso MUST ser exibido pelo aplicativo, e não depender do texto gerado pela IA.

#### Scenario: Aviso junto da análise
- **WHEN** uma análise é exibida na tela de Pesquisa ou de Histórico
- **THEN** o aviso legal aparece logo abaixo do texto da análise, com o texto exato definido

### Requirement: Cancelamento
O usuário MUST poder cancelar uma análise em andamento. Ao cancelar, o sistema MUST encerrar a chamada ao provedor e manter as fontes coletadas na tela.

#### Scenario: Cancelar durante o streaming
- **WHEN** o usuário clica em "Cancelar" enquanto o texto está chegando
- **THEN** o texto para de chegar em até 1 segundo, o trecho já recebido fica marcado como "Análise cancelada" e as fontes coletadas continuam visíveis
