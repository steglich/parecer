# Spec Delta

## ADDED Requirements

### Requirement: Formulário no rodapé da Pesquisa
Na tela de Pesquisa, o formulário MUST ficar em um painel fixo no rodapé da área central, visível em qualquer posição de rolagem do resultado. Os campos, os textos dos botões e as regras do formulário MUST continuar os mesmos.

#### Scenario: Nova pesquisa depois de ler o resultado
- **WHEN** o usuário rolou uma análise longa até o meio
- **THEN** o formulário continua visível no rodapé e aceita um novo código sem rolar a tela

#### Scenario: Muitos anexos em janela pequena
- **WHEN** a janela está em 800x560 e a consulta tem 5 PDFs anexados
- **THEN** o botão "Pesquisar" continua visível e a área do resultado ainda pode ser lida e rolada

### Requirement: Pedido exibido com o resultado
O pedido do usuário MUST aparecer em um balão acima do resultado, alinhado à direita, com o código do ativo e a pergunta feita. O balão MUST mostrar o pedido enviado, mesmo que o usuário altere o formulário depois. O texto do usuário MUST ser exibido como texto simples.

#### Scenario: Consulta com pergunta
- **WHEN** o usuário pesquisa "PETR4" com a pergunta "Como estão os dividendos?"
- **THEN** o balão aparece assim que a consulta começa, com "PETR4" e "Como estão os dividendos?"

#### Scenario: Consulta sem pergunta
- **WHEN** o usuário pesquisa "MXRF11" sem digitar uma pergunta
- **THEN** o balão mostra "MXRF11" e "Análise geral"

#### Scenario: Formulário alterado depois da consulta
- **WHEN** o resultado de "PETR4" está na tela e o usuário digita "VALE3" no campo do código
- **THEN** o balão continua mostrando "PETR4"

#### Scenario: Pesquisa aberta do histórico
- **WHEN** o usuário abre do histórico uma pesquisa de "PETR4"
- **THEN** o balão mostra "PETR4" e a pergunta gravada, acima da análise

### Requirement: Etapa sempre visível
Durante a consulta, o texto da etapa atual MUST aparecer junto do formulário e MUST continuar visível em qualquer posição de rolagem do resultado.

#### Scenario: Leitura durante a análise
- **WHEN** a análise está chegando e o usuário rola o resultado
- **THEN** "Gerando análise…" continua visível acima do formulário

### Requirement: Tela de Pesquisa sem resultado
Quando não houver consulta em andamento, resultado nem erro, a área central MUST orientar o usuário com o texto "Digite o código de um ativo para começar."

#### Scenario: Primeira abertura
- **WHEN** o usuário abre a tela de Pesquisa sem ter feito consultas
- **THEN** a área central mostra "Digite o código de um ativo para começar." e o campo do código está em foco

#### Scenario: Consulta cancelada antes das fontes
- **WHEN** o usuário cancela a consulta antes de as fontes aparecerem
- **THEN** o balão sai da tela e a orientação volta a aparecer
