# Parecer

Aplicativo desktop (Tauri 2 + Angular) que reúne informações públicas sobre ativos
da bolsa e gera, com ajuda de IA, um parecer de pesquisa. Toda a rede passa pelo
núcleo em Rust; a interface só conversa com ele por IPC.


## Pré-requisitos (Linux / WSL2 Ubuntu 24.04)

- Node 24 e npm.
- Rust:

  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  . "$HOME/.cargo/env"
  ```

- Bibliotecas de sistema do Tauri:

  ```bash
  sudo apt update && sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev libsecret-1-dev
  ```

No WSL2 a janela aparece pelo WSLg.

## Como pesquisar

Digite o código do ativo (por exemplo PETR4, MXRF11, BOVA11 ou AAPL), escolha o tipo se
souber, escreva uma pergunta opcional e clique em "Pesquisar". O app junta as fontes
encontradas, mostra a análise da IA com citações numeradas e guarda a consulta no Histórico.

As fontes ficam no painel "Referências", à direita da análise. O botão no canto do painel
esconde e mostra a lista, e o app lembra a escolha na próxima abertura.

Para haver fontes é preciso **uma chave da Tavily ou PDFs anexados**. Sem nenhum dos dois,
o app não tem o que analisar.

**Tipos de ativo:** Ação, FII, ETF e BDR. Com o tipo "Automático", o app deduz o tipo pelo
código:

- final 3 a 8: ação;
- final 31 a 39: BDR;
- final 11: "Tipo não identificado", porque pode ser FII, ETF ou unit.

Escolha o tipo para uma busca mais precisa.

### Chave da Tavily (busca na web)

1. Crie uma conta gratuita em [tavily.com](https://tavily.com) e copie a chave da API no
   painel.
2. No app, abra **Configurações → Chaves**, cole a chave em "Chave da busca na web
   (Tavily)" e clique em "Gravar chave".

A chave fica no cofre do sistema operacional e nunca é mostrada de volta. Sem cofre (por
exemplo, no WSL2 sem um serviço de cofre ativo), ela vale só até fechar o app. O aviso
aparece assim que você abre as Configurações, antes mesmo de gravar uma chave.

### Limite do plano gratuito

O plano gratuito da Tavily dá 1.000 créditos por mês. Gasto por consulta:

- **sem pergunta:** 2 buscas, 3 créditos (dados: 2; notícias: 1);
- **com pergunta:** 3 buscas, 5 créditos.

Resultados recentes ficam em cache e não gastam créditos:

- dados de ações e BDRs: 15 minutos durante o pregão e 12 horas fora dele;
- dados de FIIs, ETFs e outros: 24 horas;
- notícias: 30 minutos.

Marque "Atualizar dados" para ignorar o cache. Em Configurações → Busca na web, "Resultados
por busca" (de 1 a 10) define quantas páginas cada busca traz.

### Provedor de IA

Em **Configurações → Provedor de IA**, informe:

- **URL base** de um provedor compatível com a API de chat completions (por exemplo
  `https://api.openai.com/v1`);
- **Modelo**;
- **Tempo limite** em segundos, de 5 a 600. Modelos de raciocínio podem demorar a enviar o
  primeiro trecho: se aparecer "A IA demorou demais para responder", aumente esse valor.

Grave a chave em "Chave da API de IA" e use "Testar conexão" para conferir. Sem IA
configurada, a pesquisa mostra só as fontes coletadas.

### PDFs anexados

Use "Anexar PDF" na tela de Pesquisa para incluir relatórios gerenciais, fatos relevantes
ou demonstrações. Limites:

- no máximo **5 PDFs** por consulta, de até **20 MB** cada;
- a leitura de cada PDF é abandonada depois de **60 segundos**, e a consulta segue sem ele;
- **PDFs digitalizados (só imagem) não são lidos**, porque o app não faz OCR. Eles aparecem
  em "Não foi possível coletar".

**O texto dos PDFs anexados é enviado ao provedor de IA configurado** e fica guardado no
histórico local.

### Dados locais

Tudo fica na máquina, na pasta de dados do app:

- Linux: `~/.local/share/br.com.parecer.app/`
- Windows: `%APPDATA%\br.com.parecer.app\`
- macOS: `~/Library/Application Support/br.com.parecer.app/`

O arquivo `parecer.db` guarda as configurações, o cache das buscas e o histórico. As chaves
não ficam nele: ficam no cofre do sistema.

Para apagar o cache e o histórico, use **Configurações → Dados locais → "Limpar cache e
histórico"**. As configurações e as chaves continuam gravadas. Para apagar tudo, feche o
app e remova a pasta acima.

### Confira os números nas fontes

Os números e fatos vêm de **páginas da web de terceiros** e dos PDFs anexados, e não de
uma base de cotações conferida. Uma página pode estar desatualizada ou errada, e a IA pode
interpretar mal um trecho. Cada número na análise traz a fonte entre colchetes, como [1].
Procure o mesmo número no painel "Referências", abra a fonte e confira antes de usar o dado.

### Não é recomendação de investimento

O Parecer organiza informação pública e gera um texto de apoio à pesquisa. **Não é
recomendação de compra, venda ou manutenção de ativos**, nem substitui a análise de um
profissional habilitado. A IA pode errar ou usar dados desatualizados.

## Comandos

Instalar dependências:

```bash
npm install
```

Rodar em desenvolvimento (abre a janela):

```bash
npm run tauri dev
```

Gerar o instalador `.deb`:

```bash
npm run tauri build
```

Testes do núcleo (dentro de `src-tauri/`):

```bash
cd src-tauri && cargo test
```

Testes da interface:

```bash
npm test -- --watch=false
```
