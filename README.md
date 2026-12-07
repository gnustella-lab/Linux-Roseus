<img width="150" height="150" alt="roseus-mark" src="https://github.com/gnustella-lab/Linux-Roseus/blob/main/roseus-mark.svg" />

# Roseus Linux

Uma distribuição Linux baseada no Debian trixie, com Cinnamon e uma toolchain de
desenvolvimento pronta para usar. O objetivo é simples: instalar, abrir o terminal e
programar sem passar uma tarde configurando ambiente.

**Versão:** 0.1.2 (Rosalia) · **Base:** Debian 13 trixie · **Arquitetura:** amd64

## Rust em primeiro lugar

A Roseus prioriza Rust onde há escolha. Não é uma promessa de reescrever o
desktop: é uma preferência declarada que decide o que entra na imagem e em que
linguagem os apps da distro são escritos.

- **Toolchain pronta na imagem:** `rustc` e `cargo` vêm instalados, junto de
  GCC/Clang/LLVM, para quem quer comparar ou portar código.
- **Aplicativos próprios em Rust:** o Roseus Calculator é escrito em Rust
  (workspace com `gcalc-core`, `roseus-calculator` e `gcalccmd`).
- **Escolha de apps de terceiros:** quando existe um cliente nativo em Rust que
  cobre o caso de uso, ele tem precedência sobre o equivalente em C++ ou
  Electron. É o motivo de o Flectar Mail ocupar o lugar do Thunderbird.

Portar um app para Rust não é objetivo em si. O critério é o resultado: menos
memória em repouso, abertura instantânea e menos superfície de ataque — coisas
que a stack Rust entrega de forma mensurável.

## O que vem na imagem

- Debian trixie com kernel, firmware não-livre e microcode (Intel/AMD).
- Cinnamon + LightDM (slick-greeter) com identidade visual própria.
- Calamares como instalador gráfico, com branding Roseus.
- Helium como navegador padrão, além de Flectar Mail, LibreOffice, VLC e mpv.
- Flectar Mail como cliente de email padrão (`mailto:`), escrito em Rust com UI
  Slint e renderização de HTML própria (Blitz), sem WebView. No lugar do
  Thunderbird, que não faz parte da imagem.
- Roseus Calculator como calculadora padrão (substitui o gnome-calculator).
- Toolchain: GCC/Clang/LLVM, Python, Node.js, Go, Rust, Java, CMake/Meson,
  Docker, Podman, Buildah, Skopeo, QEMU e libvirt.
- Ferramentas de terminal: git, neovim, tmux, ripgrep, fd, fzf, btop, jq e afins.
- Repositório APT próprio, assinado, em `https://roseus.stella404.tech/apt`.
  Um `apt upgrade` no sistema instalado recebe as atualizações da distro sem
  reinstalar a ISO. Publicado pelo mantenedor com `./scripts/repo-publish.sh`.
- pt_BR, teclado ABNT2 e fuso America/Sao_Paulo por padrão.
- ISO híbrida: inicia em BIOS e UEFI, inclusive a partir de pendrive.

## Estrutura

```
.
├── auto/config              configura o live-build e aplica o overlay
├── VERSION / CODENAME       versão e codinome da distro
├── Makefile                 atalhos de build, verificação e teste
├── docker/Dockerfile        ambiente Debian trixie para build reproduzível
├── scripts/
│   ├── build.sh             executa lb build e empacota o ISO em dist/
│   ├── docker-build.sh      build completo dentro de container
│   ├── gen-assets.py        gera wallpaper, logos e imagens do Calamares
│   ├── test-qemu.sh         inicializa o ISO no QEMU
│   └── verify.sh            valida scripts, assets e YAML
├── overlay/
│   ├── package-lists/       listas de pacotes por domínio
│   ├── hooks/normal/        hooks executados no chroot
│   └── includes.chroot/     arquivos copiados para o rootfs
│       ├── etc/calamares/   settings e módulos do instalador
│       ├── etc/lightdm/     autologin/sessão e greeter
│       ├── etc/dconf/       wallpaper padrão do Cinnamon
│       └── usr/share/       branding, wallpapers e launcher do instalador
└── docs/                    arquitetura, build, customização e roadmap
```

O diretório `config/` é gerado pelo `lb config` e está no `.gitignore`. A fonte da
verdade é `overlay/`; assim um `lb clean --all` nunca apaga a customização da distro.

## Build

O caminho recomendado é container, porque `live-build` precisa rodar em Debian:

```sh
./scripts/docker-build.sh
```

Isso gera:

```
dist/roseus-0.1.2-amd64.iso
dist/roseus-0.1.2-amd64.iso.sha256
```

No host é preciso ter Docker ou Podman. O script aceita `CONTAINER_ENGINE=podman`.

Build nativo em um Debian trixie:

```sh
sudo apt install live-build debootstrap cpio apt-utils bzip2 file xorriso \
  squashfs-tools mtools dosfstools syslinux syslinux-common syslinux-utils \
  isolinux grub-common grub-pc-bin grub-efi-amd64-bin gnupg \
  debian-archive-keyring ca-certificates rsync
make assets
sudo ./scripts/build.sh
```

## Testar

```sh
./scripts/test-qemu.sh
```

No sistema live:

- usuário: `roseus`
- senha: `live`
- `sudo` sem senha
- instalador: menu de aplicativos → **Install Roseus**, ou `pkexec calamares`

Para depurar o instalador, abra um terminal e rode `pkexec calamares -d`; o log fica
em `/var/log/calamares.log`.

## Comandos

| Comando | O que faz |
| --- | --- |
| `make assets` | Regenera wallpaper, logos e imagens do instalador |
| `make calculator` | Compila o Roseus Calculator e gera o `.deb` da imagem |
| `make config` | Roda `lb config` e aplica o overlay |
| `make build` | Gera o ISO (precisa de root) |
| `make verify` | Valida scripts, assets e YAML |
| `make test` | Inicializa o ISO existente no QEMU |
| `make clean` | Remove artefatos de build |

## Customização rápida

- **Pacotes:** adicione linhas em `overlay/package-lists/*.list.chroot`.
- **Arquivos:** coloque no caminho correspondente em `overlay/includes.chroot/`.
- **Scripts de build:** use `overlay/hooks/normal/*.hook.chroot`.
- **Instalador:** `overlay/includes.chroot/etc/calamares/`.
- **Marca:** edite `scripts/gen-assets.py` e `branding.desc.in`, depois `make assets`.
- **Versão:** altere `VERSION` e `CODENAME`; o build propaga para os-release e Calamares.

Detalhes em [docs/CUSTOMIZING.md](docs/CUSTOMIZING.md).

## Documentação

- [Site do projeto](https://roseus.stella404.tech/)
- [Changelog](CHANGELOG.md)
- [Arquitetura](docs/ARCHITECTURE.md)
- [Build e testes](docs/BUILDING.md)
- [Customização](docs/CUSTOMIZING.md)
- [Roadmap](docs/ROADMAP.md)

## Licença

MIT. Veja [LICENSE](LICENSE).
