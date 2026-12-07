# Changelog

Todas as mudanças relevantes desta distribuição. O formato segue
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa
[Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.2.0] - 2026-12-06

Marco "Repositório e metapacotes": a distro passa a ter os três metapacotes e um
repositório APT próprio, assinado, publicado pelo GitHub Pages.

### Adicionado

- **Repositório APT assinado** em `docs/apt/`, servido em
  `https://roseus.stella404.tech/apt` pelo Pages que já publica a landing.
  Suite `roseus`, componente `main`, arch `amd64`, gerado por `reprepro` e
  assinado por `apt/hooks/sign.sh` (chave offline ed25519,
  fingerprint `59059ED0…`).
- **`scripts/repo-publish.sh`** publica todo o `overlay/packages.chroot/`,
  exporta o keyring público e valida a árvore com o apt num sandbox sem root.
  Testado: o apt resolve `roseus-desktop`, `roseus-dev` e `roseus-installer`
  em 0.1.2 a partir do `InRelease` assinado.
- **by-hash e `Valid-Until`** via hook de assinatura. O reprepro não emite
  nenhum dos dois, e os dois são necessários: o Pages responde
  `cache-control: max-age=600` (sem by-hash o apt recusa com
  `Hash Sum incorreto`), e sem `Valid-Until` um `InRelease` vazado vale para
  sempre. O hook usa `LC_ALL=C` porque nome de mês localizado derruba o repo.
- **`docs/.nojekyll`** — sem ele o Pages roda Jekyll e descarta caminhos com
  `_` ou `.`.
- **`overlay/archives/roseus.list` + `roseus.key`** levam o repositório à
  imagem e ao sistema instalado, com `signed-by` casando com
  `/etc/apt/trusted.gpg.d/roseus.key.asc`.
- `paths-ignore: ["docs/apt/**"]` no trigger de push: publicar o repo não
  rebuilda a ISO (20-25 min de runner por nada).

### Notas

- **A publicação do repositório é manual, por decisão.** A chave privada não vai
  para o GitHub: `./scripts/repo-publish.sh` roda na máquina do mantenedor e o
  que é commitado já está assinado. O CI não tem secret de GPG e não publica o
  repo. Ver `docs/ARCHITECTURE.md`.

### Corrigido

- O workflow instalava as dependências sem `reprepro` e `zsync`, então o CI não
  conseguiria publicar o repo nem gerar os `.zsync`.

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

- `verify.sh` e o workflow do CI passam a exigir o Flectar Mail na imagem e a
  ausência do Thunderbird.

### Corrigido

- Removido o hook `9930-roseus-default-mail`, que rodava
  `update-desktop-database` sem necessidade. O `desktop-file-utils` tem o
  trigger `interest-noawait /usr/share/applications`, então o dpkg já reconstrói
  o cache ao instalar o `.desktop` do Flectar. O mantenedor do Flectar apontou o
  engano no PR #622, fechado por isso.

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
