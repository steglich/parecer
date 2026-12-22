# Medições de desempenho

Data: 22/12/2026. Build de release gerado com `npm run tauri build` (versão 0.1.0).

As medições anteriores, de 15/11/2026, foram feitas com a interface sem layout: o build de
release bloqueava os estilos dos componentes. O instalador e a abertura foram medidos de novo
depois da correção, e os valores abaixo substituem os antigos (instalador de 5.063.484 bytes e
mediana de 197 ms).

O instalador e a abertura foram medidos mais uma vez depois da fase 9, que incluiu a fonte
Chivo Mono no aplicativo. As tabelas trazem esses valores. Antes dela, eram 5.063.526 bytes e
mediana de 203 ms.

## Máquina

- Sistema: Ubuntu 24.04.4 LTS no WSL2 (kernel 6.18.58.1-microsoft-standard-WSL2), janela pelo WSLg
- Processador: Intel Core i7-14700K (28 threads visíveis no WSL2)
- Memória: 15 GiB disponíveis para o WSL2

## Instalador

| Arquivo | Tamanho | Meta |
| --- | --- | --- |
| `src-tauri/target/release/bundle/deb/Parecer_0.1.0_amd64.deb` | 5.198.978 bytes (4,96 MiB) | < 20 MB ✓ |

A interface compilada (`dist/parecer/browser`) ocupa 584 KB.

## Abertura

Tempo entre o início de `run()` no núcleo e a chamada de `app_ready` pela interface
(no `ngOnInit` do componente raiz), lido no log `abertura: N ms` do binário
`src-tauri/target/release/parecer`. Cinco aberturas seguidas:

| Execução | Tempo |
| --- | --- |
| 1 | 382 ms |
| 2 | 198 ms |
| 3 | 193 ms |
| 4 | 197 ms |
| 5 | 193 ms |

**Mediana: 197 ms** (meta: < 2 s ✓). A primeira abertura é mais lenta por causa do cache
de disco frio.

Meça em uma sessão normal. Sem `DBUS_SESSION_BUS_ADDRESS` e `XDG_RUNTIME_DIR` no ambiente, o mesmo
binário levou 18,7 s para abrir.

## Leitura de PDF grande

Medido em 22/12/2026, na mesma máquina, em modo release, com dois PDFs de texto gerados para o
teste. O app abandona a leitura de cada PDF depois de 60 segundos.

| Arquivo | Tamanho | Páginas | Tempo |
| --- | --- | --- | --- |
| Texto sem compressão | 20.258.679 bytes | 4.329 | 1,5 s |
| Texto comprimido (Flate) | 20.597.158 bytes | 15.746 | 5,8 s |

Uma execução de cada. PDFs reais, com fontes e imagens variadas, podem se comportar de outra forma.
Para repetir, em `src-tauri/`:

```bash
PARECER_PDF=/caminho/arquivo.pdf cargo test --release mede_pdf_grande -- --ignored --nocapture
```

## Resposta da interface durante uma consulta

Verificação manual de 15/11/2026, ainda com a interface sem layout e não repetida depois da
correção, no build de release: uma pesquisa foi iniciada e o menu foi usado para
trocar entre Pesquisa, Histórico e Configurações durante a coleta e durante a análise.

Resultado: nenhuma troca de tela travou nem teve atraso perceptível, nem durante a coleta nem durante a análise. A consulta continuou rodando ao voltar para a tela de Pesquisa.
