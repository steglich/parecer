# Design

## Context

Motivação: ver `proposal.md`. O roteiro confere requisitos que já estão em `openspec/specs/`.

Neste WSL2 não há serviço de cofre, então as chaves valem só até fechar o app.

## Goals / Non-Goals

**Goals:**

- Provar o caminho completo no mesmo binário que vai para o instalador.
- Deixar um registro que outra pessoa consiga repetir.

**Non-Goals:**

- Comparar modelos ou provedores.
- Avaliar a qualidade da análise além da conferência das citações.

## Decisions

### D28. Quem faz o quê

O usuário digita as chaves e opera a janela. O agente prepara o build, acompanha o log e o banco e escreve o documento. As chaves não passam pelo chat, por arquivos nem por variáveis de ambiente.

O app roda com o perfil normal do usuário. O banco é consultado só para leitura.

### D29. Cofre no WSL2

Instalar um serviço de cofre muda o sistema do usuário, então depende da autorização dele. Sem a instalação, o roteiro é feito em uma única sessão do app, e o item "a chave continua gravada depois de reabrir" fica registrado como não testado. As instruções só entram no README se funcionarem nesta máquina.

### D30. Registro

`docs/validacao-ponta-a-ponta.md` traz data, versão do app, sistema, URL base e modelo usados, e uma tabela com passo, resultado esperado, resultado obtido e situação ("passou", "falhou" ou "não testado"). O documento não contém chave, texto de PDF nem trechos longos das fontes.

Um passo que falhar não impede os seguintes, salvo se eles dependerem dele. A tarefa é concluída quando o resultado está registrado, inclusive se for uma falha.

## Risks / Trade-offs

- [Respostas da IA e da busca variam] → O roteiro confere comportamento e citações, e não o texto exato.
- [Só um provedor de IA será testado] → O documento diz qual foi; os outros ficam como não testados.
- [O roteiro gasta créditos] → São cerca de seis consultas com busca. O usuário é avisado antes de começar.
