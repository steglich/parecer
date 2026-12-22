# Spec Delta

## ADDED Requirements

### Requirement: Identidade visual
A interface MUST usar o laranja `#FF6200` como cor de destaque, o preto `#0F0F0F` na moldura e no texto, a areia `#EEEADE` no fundo das áreas de conteúdo e o creme `#FBF8F0` em blocos, campos e botões. O menu lateral MUST ter fundo escuro. As três telas MUST seguir a mesma paleta.

#### Scenario: Cores das telas
- **WHEN** o usuário navega por Pesquisa, Histórico e Configurações
- **THEN** as três telas têm fundo areia, blocos e campos em creme e texto preto, ao lado do menu escuro

#### Scenario: Ação principal
- **WHEN** a tela de Pesquisa mostra o botão "Pesquisar" habilitado
- **THEN** o botão tem fundo laranja, e os botões secundários da tela têm fundo creme

#### Scenario: Item ativo do menu
- **WHEN** o usuário está na tela de Configurações
- **THEN** o item "Configurações" do menu aparece com texto laranja sobre um fundo diferente do fundo dos demais itens

### Requirement: Fonte distribuída com o aplicativo
Todos os textos da interface MUST usar a fonte Chivo Mono, carregada dos arquivos do próprio aplicativo, sem depender da internet nem de fontes instaladas no sistema.

#### Scenario: Computador sem internet e sem a fonte instalada
- **WHEN** o usuário abre o build de release sem internet, em um computador que não tem a Chivo Mono
- **THEN** títulos, textos, campos e botões aparecem em Chivo Mono, com os acentos corretos

### Requirement: Aparência independente do tema do sistema
A interface MUST ter a mesma aparência com o sistema em tema claro ou escuro.

#### Scenario: Sistema em tema escuro
- **WHEN** o sistema operacional está em tema escuro e o usuário abre o aplicativo
- **THEN** as telas aparecem com as mesmas cores do tema claro, inclusive campos, listas de opções e barras de rolagem

### Requirement: Contraste e foco visíveis
Todo texto habilitado MUST ter contraste de pelo menos 4,5:1 com o fundo. O elemento com foco do teclado MUST ter um contorno com contraste de pelo menos 3:1 com o fundo. Situações de erro e de sucesso MUST ser informadas por texto, e não só pela cor.

#### Scenario: Texto sobre o laranja
- **WHEN** um texto aparece sobre o fundo laranja `#FF6200`
- **THEN** o texto é preto `#0F0F0F`, porque o branco teria contraste de apenas 3:1

#### Scenario: Navegação por teclado
- **WHEN** o usuário percorre o menu e o formulário com a tecla Tab
- **THEN** cada elemento focado mostra um contorno visível, tanto no menu escuro quanto nas áreas claras
