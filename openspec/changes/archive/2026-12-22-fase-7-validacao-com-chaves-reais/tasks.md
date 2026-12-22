# Tasks

> **Regras para quem executa**
>
> 1. Pré-requisito: fases 5 e 6 implementadas.
> 2. O usuário digita as chaves na tela de Configurações. Nunca peça uma chave no chat nem a escreva em arquivo algum.
> 3. Uma tarefa está pronta quando o resultado está registrado em `docs/validacao-ponta-a-ponta.md`, mesmo que seja uma falha. Não marque como "passou" o que não foi executado.
> 4. Não corrija defeitos nesta change. Registre e relate ao usuário.

## 1. Preparação

- [x] 1.1 Gerar o release com `npm run tauri build` e criar `docs/validacao-ponta-a-ponta.md` com a estrutura de D30. Verificar: o binário e o `.deb` existem e o documento traz data, versão e sistema.
- [x] 1.2 Perguntar ao usuário se autoriza instalar um serviço de cofre no WSL2 (D29). Verificar: a decisão está no documento; se foi autorizada, uma chave gravada continua disponível depois de fechar e reabrir o app, e o `README.md` descreve os passos que funcionaram.
- [ ] 1.3 O usuário grava as duas chaves, define o modelo e clica em "Testar conexão". Verificar: a tela mostra "Conexão bem-sucedida", ou a mensagem obtida está registrada.

## 2. Consultas

- [ ] 2.1 Consultar "PETR4" sem pergunta. Verificar: as fontes aparecem antes da análise, o texto chega aos poucos, o aviso legal aparece e o item está no Histórico.
- [ ] 2.2 Conferir cinco números da análise nas fontes citadas. Verificar: o documento diz, para cada um, se a fonte citada traz o mesmo valor.
- [ ] 2.3 Repetir "PETR4" em até 15 minutos. Verificar: aparece "Dados do cache" e `collected_at` das entradas de "PETR4" em `cache_entries` não muda entre as duas consultas. O log não serve de prova: o app só registra buscas com erro.
- [ ] 2.4 Consultar "MXRF11" com o tipo FII e uma pergunta. Verificar: a análise responde à pergunta e cita as fontes.
- [ ] 2.5 Consultar um ativo com um PDF de texto e um PDF digitalizado. Verificar: o primeiro aparece como fonte e o segundo em "Não foi possível coletar".
- [ ] 2.6 Cancelar uma consulta enquanto o texto chega. Verificar: o texto para, aparece "Análise cancelada" e as fontes continuam na tela.
- [ ] 2.7 Trocar de tela durante a coleta e durante a análise. Verificar: a troca não trava e a consulta continua.

## 3. Falhas e modo offline

- [ ] 3.1 O usuário troca a chave de IA por um valor inválido e consulta de novo. Verificar: as fontes aparecem com a mensagem de chave recusada; depois, a chave correta é regravada.
- [ ] 3.2 Desligar a rede e abrir um item do Histórico. Verificar: análise, fontes e datas aparecem.
- [ ] 3.3 Ainda sem rede, consultar um ativo sem cache. Verificar: aparece "Sem conexão com a internet e sem dados guardados para <código>."
- [ ] 3.4 Clicar no título de uma fonte. Verificar: o endereço abre no navegador e a janela do app não muda.

## 4. Fechamento da fase

- [ ] 4.1 Procurar as chaves nos dados do app: o usuário roda uma busca local por um trecho de cada chave na pasta de dados e na de logs. Verificar: nenhuma ocorrência, com o resultado registrado sem o trecho.
- [ ] 4.2 Relatar ao usuário cada falha, com proposta de destino (change nova ou tarefa na fase 8). Verificar: toda linha "falhou" do documento tem um destino decidido.
- [ ] 4.3 Rodar `openspec validate fase-7-validacao-com-chaves-reais --strict`. Verificar: o comando termina sem erros.

## Workflow follow-up

- Arquivar esta change com `/opsx:archive` depois que o usuário revisar o documento.
