# Medições de desempenho

Data: 22/12/2026. Build de release gerado com `npm run tauri build` (versão 0.1.0).

As medições anteriores, de 15/11/2026, foram feitas com a interface sem layout: o build de
release bloqueava os estilos dos componentes. O instalador e a abertura foram medidos de novo
depois da correção, e os valores abaixo substituem os antigos (instalador de 5.063.484 bytes e
mediana de 197 ms).

## Máquina

- Sistema: Ubuntu 24.04.4 LTS no WSL2 (kernel 6.18.58.1-microsoft-standard-WSL2), janela pelo WSLg
- Processador: Intel Core i7-14700K (28 threads visíveis no WSL2)
- Memória: 15 GiB disponíveis para o WSL2

## Instalador

| Arquivo | Tamanho | Meta |
| --- | --- | --- |
| `src-tauri/target/release/bundle/deb/Parecer_0.1.0_amd64.deb` | 5.063.526 bytes (4,83 MiB) | < 20 MB ✓ |

A interface compilada (`dist/parecer/browser`) ocupa 444 KB.

## Abertura

Tempo entre o início de `run()` no núcleo e a chamada de `app_ready` pela interface
(no `ngOnInit` do componente raiz), lido no log `abertura: N ms` do binário
`src-tauri/target/release/parecer`. Cinco aberturas seguidas:

| Execução | Tempo |
| --- | --- |
| 1 | 369 ms |
| 2 | 199 ms |
| 3 | 204 ms |
| 4 | 200 ms |
| 5 | 203 ms |

**Mediana: 203 ms** (meta: < 2 s ✓). A primeira abertura é mais lenta por causa do cache
de disco frio.

## Resposta da interface durante uma consulta

Verificação manual de 15/11/2026, ainda com a interface sem layout e não repetida depois da
correção, no build de release: uma pesquisa foi iniciada e o menu foi usado para
trocar entre Pesquisa, Histórico e Configurações durante a coleta e durante a análise.

Resultado: nenhuma troca de tela travou nem teve atraso perceptível, nem durante a coleta nem durante a análise. A consulta continuou rodando ao voltar para a tela de Pesquisa.
