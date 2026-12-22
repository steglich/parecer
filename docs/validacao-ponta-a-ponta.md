# Validação de ponta a ponta

Roteiro com chaves reais no build de release, no perfil normal do usuário. Este documento não
contém chaves, texto de PDF nem trechos longos das fontes.

**Situação em 22/12/2026: validação aceita pelo usuário.** Ele informou que validou o que faltava e
que está tudo certo, sem detalhar cada passo. O banco local confirma uma consulta completa com
Tavily e IA reais. O passo 1.2 continua sem teste, porque não há serviço de cofre.

A change `fase-7-validacao-com-chaves-reais` foi arquivada em 22/12/2026 com 15 das 17 tarefas em
aberto, por decisão do usuário. Este documento é o registro da validação.

## Ambiente

| Item | Valor |
| --- | --- |
| Data da preparação | 22/12/2026 |
| Data da execução | 22/12/2026 |
| Execução vista pelo agente | `npm run tauri dev` (build de desenvolvimento), commit `27aedce` |
| Versão preparada | 0.1.0, código do commit `8038b81` |
| Binário | `src-tauri/target/release/parecer` (10.931.368 bytes) |
| Instalador | `src-tauri/target/release/bundle/deb/Parecer_0.1.0_amd64.deb` (5.066.280 bytes) |
| Sistema | Ubuntu 24.04 no WSL2, janela pelo WSLg |
| Serviço de cofre | nenhum |
| URL base e modelo de IA | `https://api.deepseek.com`, `deepseek-flash` |

## Decisões

- **Cofre (22/12/2026):** o usuário decidiu não instalar um serviço de cofre no WSL2. As chaves
  valem só até fechar o app, então os passos com chave são feitos em uma única sessão.
- **Custo:** cerca de seis consultas com busca. Cada uma gasta 3 créditos da Tavily sem pergunta e
  5 com pergunta, além dos tokens do provedor de IA. O usuário confirma antes de começar.

## Roteiro

Situações possíveis: "passou" (há registro no app), "aceito" (vale o relato geral do usuário, sem
registro do passo), "falhou" e "não testado".

| Passo | Resultado esperado | Resultado obtido | Situação |
| --- | --- | --- | --- |
| 1.2 Reabrir o app com chave gravada | A chave continua gravada | Não executado: sem serviço de cofre, por decisão do usuário | não testado |
| 1.3 Gravar as chaves e testar a conexão | "Conexão bem-sucedida" | As duas chaves foram aceitas: a consulta de "RECV3" trouxe fontes e análise | passou |
| 2.1 "PETR4" sem pergunta | Fontes antes da análise, texto aos poucos, aviso legal e item no Histórico | Relato do usuário. O banco não tem consulta de "PETR4" | aceito |
| 2.2 Cinco números da análise | A fonte citada traz o mesmo valor | Relato do usuário | aceito |
| 2.3 Repetir "PETR4" em até 15 minutos | "Dados do cache" e `collected_at` do cache sem mudança | Relato do usuário. O banco não tem consulta de "PETR4" | aceito |
| 2.4 "MXRF11", tipo FII, com pergunta | A análise responde à pergunta e cita as fontes | Feito com "RECV3", tipo Ação, e pergunta: análise concluída sem erro e gravada no Histórico. Sem registro de "MXRF11" | aceito |
| 2.5 Um PDF de texto e um digitalizado | O primeiro vira fonte; o segundo vai para "Não foi possível coletar" | Relato do usuário | aceito |
| 2.6 Cancelar enquanto o texto chega | O texto para, "Análise cancelada" e fontes na tela | Relato do usuário | aceito |
| 2.7 Trocar de tela na coleta e na análise | A troca não trava e a consulta continua | Relato do usuário | aceito |
| 3.1 Chave de IA inválida | Fontes na tela e mensagem de chave recusada | Relato do usuário | aceito |
| 3.2 Sem rede, abrir item do Histórico | Análise, fontes e datas aparecem | Relato do usuário | aceito |
| 3.3 Sem rede, ativo sem cache | "Sem conexão com a internet e sem dados guardados para <código>." | Relato do usuário | aceito |
| 3.4 Clicar no título de uma fonte | Abre no navegador e a janela do app não muda | Relato do usuário | aceito |
| 4.1 Procurar as chaves nos dados e no log | Nenhuma ocorrência | Relato do usuário | aceito |

## Conferência dos números (passo 2.2)

| Número na análise | Fonte citada | Valor na fonte | Confere? |
| --- | --- | --- | --- |
| Não anotados | | | Relato do usuário |

## Como repetir

Abrir o app:

```bash
src-tauri/target/release/parecer
```

Passo 2.3, antes e depois da segunda consulta (só leitura):

```bash
python3 -c "import sqlite3,os; [print(r) for r in sqlite3.connect('file:'+os.path.expanduser('~/.local/share/br.com.parecer.app/parecer.db')+'?mode=ro',uri=True).execute(\"select cache_key, collected_at from cache_entries where ticker='PETR4'\")]"
```

Passo 2.5: `src-tauri/tests/fixtures/exemplo.pdf` serve como PDF de texto. O digitalizado precisa
ter só imagem.

Passo 4.1, uma vez para cada chave. Digite um trecho da chave, que não aparece na tela, e Enter. A
pasta inclui o banco e o log:

```bash
read -rs T && [ -n "$T" ] && { grep -rlaF -- "$T" ~/.local/share/br.com.parecer.app || echo "nenhuma ocorrência"; }; unset T
```

## Falhas e destino

Nenhuma falha relatada pelo usuário.
