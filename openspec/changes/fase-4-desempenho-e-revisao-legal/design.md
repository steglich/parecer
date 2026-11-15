# Design

> **Como usar este documento.** Ele é a referência técnica da fase 4. Esta fase quase não muda código: ela mede, revisa e documenta. Se algo aqui contradisser uma spec em `specs/`, a spec vale, e a contradição deve ser relatada ao usuário.
>
> **Esta fase é independente no papel, mas não no código.** Tudo o que é preciso saber está nesta pasta e no código já existente. Não é preciso ler as changes das fases anteriores, que podem já estar arquivadas.

## Context

Motivação e escopo: ver `proposal.md`. Requisitos: ver `specs/app-shell/spec.md`.

O que as fases 1 a 3 deixaram pronto: o app completo. O usuário pesquisa um ativo, vê dados, análise, fontes e histórico, e configura o provedor de IA. `cargo test` (em `src-tauri/`) e `npm test -- --watch=false` passam.

Se a pesquisa de `PETR4` não funcionar em `npm run tauri dev`, pare e avise o usuário: a fase 3 não foi concluída.

## Goals / Non-Goals

**Goals:**

- Números medidos, e não estimados, para abertura, tamanho do instalador e resposta da interface.
- Revisões de segurança e de termos de uso registradas em arquivos que o usuário possa ler.

**Non-Goals:**

- Otimizar às cegas. Se uma meta não for atingida, o resultado é relatado ao usuário com os números antes de qualquer mudança maior.
- Builds para Windows e macOS.
## Decisions

### D18. Como medir

**Instalador.** O alvo é o `.deb` gerado por `npm run tauri build`, em `src-tauri/target/release/bundle/deb/`. O AppImage não é usado, porque embute o WebKit e passa de 70 MB. O perfil de release em `src-tauri/Cargo.toml` já tem `opt-level = "s"`, `lto = true`, `codegen-units = 1` e `strip = true`. Não acrescente `panic = "abort"`: a leitura de PDFs depende de conter pânicos. Se o instalador passar de 20 MB, confira esse bloco e o tamanho da pasta `dist/` antes de qualquer outra mudança.

**Abertura.** Crie o comando `app_ready` em `src-tauri/src/commands/system.rs`, sem argumentos e com retorno `null`. Guarde um `std::time::Instant` no início de `run()` em `lib.rs` (em um `std::sync::OnceLock<Instant>` estático). Quando `app_ready` for chamado, registre com `log::info!("abertura: {} ms", ...)` o tempo desde esse instante. Na interface, acrescente `appReady()` ao serviço `Backend` e chame-o uma única vez no `ngOnInit` do componente raiz. Abra o binário de release (`src-tauri/target/release/parecer`) 5 vezes, leia o valor no terminal e calcule a mediana.

**Resposta da interface.** Verificação manual no build de release: iniciar uma pesquisa e trocar de tela durante a coleta e durante a análise.

**Registro.** `docs/medicoes.md` com a data, a descrição da máquina (sistema, processador, memória), o tamanho do instalador em MB, as 5 medições de abertura e a mediana, e a observação sobre a resposta da interface.

### D19. Como revisar

Três arquivos em `docs/`:

- `docs/revisao-seguranca.md`: uma seção para cada item conferido (rede só pelo núcleo, chaves fora de disco e log, aviso legal presente), com o comando usado e o resultado.
- `docs/fontes.md`: para a Tavily, o endereço dos termos de uso, a data da leitura, o que permitem e o que restringem (uso comercial, limites, exibição dos trechos, atribuição).
- `README.md`: completado com as informações para o usuário final.

Mudança de requisito só com aprovação: se a revisão dos termos reprovar o uso feito pelo app, pare e relate ao usuário. Qualquer mudança de comportamento exige um delta de spec nesta change, e só é feita com a aprovação dele.

## Risks / Trade-offs

- [Meta de 2 segundos de abertura medida em WSL2 pode não refletir um computador comum] → A medição é registrada com a descrição da máquina. Se passar de 2 segundos só no WSL2, o resultado é relatado ao usuário em vez de mexer no código.
- [Os termos de uso da Tavily podem restringir o uso feito pelo app] → A tarefa de revisão manda parar e relatar ao usuário antes de qualquer mudança.
- [O instalador `.deb` mede só o Linux] → Aceito. Outros sistemas ficam para uma change futura.

## Open Questions

- Para quais sistemas operacionais o instalador será distribuído (Windows, macOS)? Não muda esta fase: o build verificado é o `.deb` no Linux.
