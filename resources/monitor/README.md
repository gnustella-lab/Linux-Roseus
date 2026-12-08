# roseus-monitor

Monitor de recursos da Roseus Linux, em Rust + GTK4/libadwaita. Substitui o
`gnome-system-monitor` no metapacote `roseus-desktop`.

## O que mostra

CPU total, RAM, swap, ocupação de cada ponto de montagem e os oito processos
que mais consomem CPU agora. Atualiza a cada 2 segundos.

## Decisões que não são óbvias

- **`sysinfo` em vez de ler `/proc`.** O parser de `/proc` é fácil de errar
  (campos que mudam entre kernels, `cpuN` esparso, memória em `kB` mas
  `MemAvailable` calculado diferente). A crate já trata isso e é usada em
  produção por vários projetos.
- **Timer na main loop, não thread.** Uma thread de amostragem exigiria
  sincronizar o estado com a UI; `glib::timeout_add_seconds_local` roda na
  própria main loop, sem lock.
- **O primeiro tick descarta a CPU.** `sysinfo` calcula uso por delta entre
  duas leituras; na primeira não há delta e o valor seria 0% ou lixo.
- **As features do `sysinfo` são explícitas** (`system`, `disk`). Com
  `default-features = false`, `Disks` fica "configurado fora" e o erro que o
  compilador dá é `no Disks in the root` — não óbvio.
- **`gtk` e `adw` são alias de crate** no `Cargo.toml`
  (`gtk = { package = "gtk4" }`). Sem o alias, o código que escreve `adw::` não
  compila, porque a crate se chama `libadwaita`.
- **`glib` vem de `gtk::glib`**, re-exportado. Declarar `glib` direto no
  `Cargo.toml` arrisca fixar uma versão diferente da que o `gtk4` usa.

## Como construir

```sh
./scripts/build-monitor-deb.sh              # compila e grava em overlay/packages.chroot
./scripts/build-monitor-deb.sh --skip-build # reaproveita o binário
./scripts/build-monitor-deb.sh --check      # só valida o .deb existente
```

O `.deb` é determinístico: duas execuções com o mesmo binário dão o mesmo
sha256 (verificado).

Dependências de build no host: `cargo rustc build-essential pkg-config
libgtk-4-dev libadwaita-1-dev`.
