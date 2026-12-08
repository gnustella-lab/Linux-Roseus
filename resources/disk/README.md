# roseus-disk

Analisador de uso de disco da Roseus Linux, em Rust + GTK4/libadwaita.
Substitui o `baobab` no metapacote `roseus-desktop`.

Mostra a ocupação de cada disco montado e, para a pasta que o usuário escolher,
as maiores pastas e arquivos abaixo dela, até 4 níveis.

## Decisões que não são óbvias

- **Varredura em thread, UI na main loop.** Varrer uma árvore grande leva
  minutos; fazer isso na main loop congela a janela. A thread manda `Mensagem`
  por `async-channel` e a main loop consome com `glib::spawn_future_local`.

  Widgets GTK **não são `Send`**: tentar capturá-los no closure da thread não
  compila (`*mut c_void cannot be sent between threads safely`). A thread só
  transporta dados.
- **Symlink não é seguido.** Um link para `/` transformaria uma varredura de
  100 MB na do disco inteiro, e um link circular nunca terminaria.
  `symlink_metadata` (que é `lstat`) resolve.
- **Hardlink é contado uma vez.** O cargo cria hardlink do binário para
  `target/release/` e `target/release/build/…/out/`. Somar os dois conta o
  mesmo arquivo duas vezes: num `target/` de Rust a diferença passa de 20 MB.
  A varredura deduplica por inode e bate **byte a byte** com o `du -sb`.
- **Erro de permissão não aborta.** Rodando como usuário comum, `/root` e
  `/proc/*/root` dão EACCES. O certo é pular e somar o que deu.

## Como construir

```sh
./scripts/build-disk-deb.sh              # compila e grava em overlay/packages.chroot
./scripts/build-disk-deb.sh --skip-build # reaproveita o binário
```

Mesmo padrão determinístico do monitor e do welcome. O CI compila os três
(`welcome`, `monitor`, `disk`) antes do verify.
