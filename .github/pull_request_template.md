## O que muda

<!-- Em uma ou duas frases, o que muda para quem joga ou para quem administra. -->

Closes #

## Como testei

- [ ] `cargo test` do(s) plugin(s) que mudei
- [ ] Teste com bots (`tests/bots/...`), passando no binário novo e falhando no antigo, quando é correção
- [ ] Testei no jogo, num servidor local

## Antes de pedir revisão

- [ ] Código de terceiros mudado está marcado com `// MINEVATES PATCH: ...`
- [ ] `plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md` ou `pumpkin-patch/README.md` atualizado, se mudei um plugin ou o Pumpkin
- [ ] Opção nova tem valor padrão que não muda nada e está no config de `server/`
- [ ] Nenhuma chave, webhook, IP ou dado de jogador no diff
- [ ] Mudou algo para quem joga: item no bloco "Próxima atualização" das Novidades do `site/index.html`
