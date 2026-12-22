# Spec Delta

## MODIFIED Requirements

### Requirement: Falha da IA devolve as fontes coletadas
Quando a chamada à IA falhar por qualquer motivo, o sistema MUST devolver as fontes coletadas, com seus trechos e datas, junto com a mensagem do erro. A falha da IA MUST NOT apagar nem esconder as fontes coletadas. Quando não houver análise por falha ou falta de configuração da IA, o painel "Referências" MUST abrir, mesmo que o usuário o tenha escondido antes, sem alterar a escolha gravada.

#### Scenario: Provedor fora do ar
- **WHEN** a coleta termina com sucesso e o provedor de IA responde 500
- **THEN** a interface mostra as fontes coletadas com seus trechos e datas, e o aviso "A análise por IA não está disponível agora. Veja as fontes coletadas no painel Referências."

#### Scenario: Falha no meio do streaming
- **WHEN** a conexão cai depois de parte do texto já ter chegado
- **THEN** a interface mantém o texto parcial marcado como "Análise incompleta", mostra a mensagem do erro e mantém as fontes coletadas no painel "Referências"

#### Scenario: Painel escondido e IA indisponível
- **WHEN** o usuário tinha escondido o painel e uma consulta termina sem análise por falha da IA
- **THEN** o painel abre com as fontes, o usuário pode escondê-lo de novo, e no próximo resultado com análise ele volta a aparecer escondido
