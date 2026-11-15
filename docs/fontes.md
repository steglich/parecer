# Fontes de dados e termos de uso

## Tavily (busca na web)

- **Termos de uso:** https://www.tavily.com/terms (versão "Last updated: May 4, 2026")
- **Data da leitura:** 15/11/2026
- **Como o app usa:** cada pessoa cria a própria conta e grava a própria chave no app. O app
  chama `POST /search` com essa chave e mostra os resultados (título, endereço, trecho e
  data de publicação) só para essa pessoa, na máquina dela. Nada é revendido nem
  redistribuído.

O resumo abaixo é uma leitura técnica, não um parecer jurídico.

### O que os termos permitem

- Usar a API integrada às aplicações do cliente ("Customer Applications"). A seção 3.2 diz
  que essa integração não viola as restrições.
- Uso pago ou gratuito conforme o plano contratado. O plano gratuito tem 1.000 créditos
  por mês.

### O que os termos restringem

- **Uso comercial:** a licença é para os "fins internos do negócio" do cliente. O acesso à
  API não pode ser transferido, compartilhado nem disponibilizado a terceiros, e o serviço
  não pode ser revendido. No app, a chave é pessoal e fica na máquina de quem a criou, o que
  é compatível. Distribuir o app com uma chave embutida, compartilhada entre usuários, não
  seria.
- **Limites:** o consumo é limitado pelo plano. Acima de 30 milhões de créditos em 12 meses
  podem valer cobranças e termos adicionais, e a Tavily pode impor limites de taxa.
- **Exibição dos trechos:** os termos não proíbem mostrar os resultados ao usuário, nem
  tratam de armazenamento ou cache. Proíbem usar os resultados para treinar modelos
  concorrentes, distribuí-los para causar dano e apresentar conteúdo gerado por IA como se
  fosse humano. O app guarda os trechos só no cache e no histórico locais.
- **Decisões automatizadas:** é proibido usar o serviço para decisões automatizadas com
  efeito adverso significativo em áreas de alto risco sem supervisão humana. O app não
  toma decisões: ele mostra informações para a pessoa ler, com o aviso de que não é
  recomendação de investimento.
- **Atribuição:** os termos não exigem atribuição à Tavily nos resultados exibidos.
- **Responsabilidade:** a Tavily não responde pelo conteúdo de terceiros e diz que o cliente
  é o único responsável por conferir e avaliar os resultados. O app reforça isso no aviso
  legal e pede que cada número seja conferido na fonte.

### Ponto em aberto

Os termos falam em "fins internos do negócio" e não tratam explicitamente de uma pessoa
física usando a API para a própria pesquisa. Como cada usuário cria a própria conta e
aceita os termos ao criar a chave, o uso do app parece compatível. Se o app for distribuído
comercialmente, vale confirmar com a Tavily.

## Conteúdo de terceiros

O conteúdo mostrado nas consultas vem de **sites de terceiros** encontrados pela busca. O
app não produz esse conteúdo nem o confere. Em cada consulta, toda fonte é numerada e
citada pelo endereço da página, com o veículo, a data de publicação (quando informada) e a
data de coleta. Os links abrem no navegador do sistema, e a análise da IA cita as fontes
como [1], [2] e assim por diante.

PDFs anexados são lidos só na máquina do usuário. O texto deles é enviado ao provedor de
IA configurado, e a tela avisa disso.
