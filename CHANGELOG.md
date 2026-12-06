# Changelog

Todas as mudanças relevantes desta distribuição. O formato segue
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa
[Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.1.2] - 2026-12-06

Release de correção: troca o cliente de email padrão do Thunderbird por um app
nativo em Rust e corrige a configuração de MIME da imagem.

### Alterado

- **Flectar Mail substitui o Thunderbird** como cliente de email da imagem.
  O app é escrito em Rust (UI Slint, HTML renderizado por Blitz, sem WebView) e
  entra como `.deb` local em `overlay/packages.chroot/`, o mesmo caminho do
  Roseus Calculator — não existe no Debian trixie. `scripts/fetch-flectar-mail.sh`
  (ou `make flectar`) baixa o pacote: da release oficial por padrão, ou de um
  run do CI do fork com `FLECTAR_SOURCE=artifact`.
- O `.deb` em uso (`flectar-mail_0.1.0~beta.1_amd64.deb`, sha256
  `5caa662d…`) foi construído pelo workflow `native-platforms` do fork, não pela
  release: carrega as correções de empacotamento dos PRs #622 e #623, que ainda
  não estão publicadas. Quando forem merged, `make flectar` volta a ser o caminho
  (a release trará os mesmos scripts de manutenção).
- `/etc/xdg/mimeapps.list` passa a definir `x-scheme-handler/mailto` para o
  Flectar Mail.
- `org.cinnamon.desktop.applications/office/calendar` em
  `/etc/dconf/db/local.d/00-roseus` aponta para `flectar-mail`, e o app entra
  nos favoritos do menu. Antes a chave apontava para `evolution -c calendar`,
  um binário que não existe na imagem.
- README passa a declarar a prioridade por Rust como proposta da distro.

### Removido

- `thunderbird` e `thunderbird-l10n-pt-br` saem de
  `40-roseus-apps.list.chroot`. A distro instala o pacote `cinnamon`, que não
  recomenda cliente de email; quem recomenda `thunderbird | evolution | geary`
  é o meta-pacote `cinnamon-desktop-environment`, que não entra na imagem.

### Adicionado

- `9930-roseus-default-mail.hook.chroot`, que roda `update-desktop-database` no
  chroot. O `.deb` do Flectar não traz `postinst`, então sem isso o cache de
  aplicativos fica sem o handler de `mailto:`.
- `verify.sh` e o workflow do CI passam a exigir o Flectar Mail na imagem e a
  ausência do Thunderbird.

## [0.1.1] - 2026-12-05

Release de correção: conserta o build automatizado, que nunca havia produzido uma
ISO, e traz o Roseus Calculator como calculadora padrão da imagem.

### Adicionado

- **Roseus Calculator** na imagem, como calculadora padrão. O pacote entra por
  `overlay/packages.chroot/` (repositório local do live-build, pin 1001) e declara
  `Conflicts`/`Replaces`/`Provides: gnome-calculator`.
- Atalho do Cinnamon apontando para `roseus-calculator`
  (`org.cinnamon.desktop.default-applications.calculator`), com o app nos
  favoritos do menu.
- `scripts/build-calculator-deb.sh` e `make calculator` para regerar o `.deb` a
  partir do repositório do aplicativo.
- Passo de verificação no CI que extrai `live/filesystem.packages` do ISO e falha
  o job se o Roseus Calculator não estiver na imagem.
- Artefato `image-packages` (manifesto de pacotes, poucos KB) em cada build.
- Passo de publicação de release a partir de tags `v*`, com o ISO dividido em
  partes por causa do limite de 2 GiB por asset do GitHub.
- Este CHANGELOG.

### Corrigido

- **O build no GitHub Actions nunca funcionava.** As 17 execuções anteriores
  falhavam no checkout: o repositório usa SHA-256 e o `actions/checkout@v4`
  inicializa um repositório SHA-1, o que produz
  `mismatched algorithms: client sha1; server sha256`. O checkout passou a ser
  manual, com `git init --object-format=sha256`.
- `dubious ownership` no checkout: o `git init` roda como root e o workspace
  pertence ao runner; adicionado `safe.directory`.
- `verify.sh` agora falha se o `.deb` do Roseus Calculator estiver ausente, se o
  `control` estiver ilegível, se `auto/config` não copiar `packages.chroot` ou se
  o dconf não apontar para o binário novo.

### Notas

- O `gnome-calculator` aparecia na imagem apenas como *Suggests* do
  `cinnamon-settings-daemon`, que não é instalado — ou seja, a 0.1.0 saía sem
  calculadora nenhuma. Esta release corrige essa lacuna.

## [0.1.0] - 2026-12-03

Primeira release.

### Adicionado

- Debian 13 (trixie) amd64, kernel 6.12, firmware não-livre e microcode Intel/AMD.
- Cinnamon + LightDM (slick-greeter) com identidade visual Roseus.
- Calamares 3.3.14 com LUKS, LVM, btrfs e remoção dos pacotes live no target.
- Helium 0.22.5.1 como navegador padrão, via repositório APT oficial assinado.
- Thunderbird, LibreOffice, VLC e mpv.
- Toolchain: GCC/Clang/LLVM, Python, Node.js, Go, Rust, Java, Docker, Podman,
  Buildah, QEMU e libvirt.
- pt_BR, teclado ABNT2 e fuso America/Sao_Paulo por padrão.
- ISO híbrida: BIOS e UEFI, com Secure Boot na mídia live.
