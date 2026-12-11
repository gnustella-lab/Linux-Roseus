# Build e testes

## Pré-requisitos

O `live-build` precisa rodar em Debian. O host de desenvolvimento pode ser qualquer
sistema com Docker ou Podman.

Para build nativo, use Debian trixie com:

```sh
sudo apt install live-build debootstrap cpio apt-utils bzip2 file xorriso \
  squashfs-tools mtools dosfstools syslinux syslinux-common syslinux-utils \
  isolinux grub-common grub-pc-bin grub-efi-amd64-bin gnupg \
  debian-archive-keyring ca-certificates rsync wget python3-pil fonts-inter librsvg2-bin
```

### Toolchain dos artefatos próprios

Três artefatos da imagem não vêm do Debian e são construídos no repositório, cada
um com o seu pré-requisito:

| Artefato | Precisa de | Comando |
| --- | --- | --- |
| `roseus-welcome` (.deb) | `cargo`/`rustc`, `pkg-config` e os headers de GTK4 + libadwaita (`libgtk-4-dev`, `libadwaita-1-dev`) | `make welcome` |
| Tema e ícones | `python3` com `Pillow`; `librsvg2-bin` (`rsvg-convert`) se o gerador rasterizar SVG para PNG | `make theme` |
| Slideshow | as capturas em `resources/slideshow/src/` e `python3` com `Pillow` | `python3 scripts/gen-slideshow.py` |

O `roseus-welcome` é o único que exige compilação: o workspace cargo fica em
`resources/welcome/` e o `.deb` sai em
`overlay/packages.chroot/roseus-welcome_0.3.0_amd64.deb`. Compile com
`CARGO_BUILD_JOBS=2` em máquina de 2 núcleos — o build do GTK4 consome memória e
o paralelismo padrão do cargo estoura a RAM antes de terminar.

`scripts/build.sh` chama o build do welcome sozinho quando o `.deb` está ausente
ou mais velho que `resources/welcome/`, então o build completo não depende de
você lembrar do `make welcome`. O `make config` **não** faz isso de propósito:
compilar Rust leva minutos e `make config` é o atalho de quem só quer rodar
`lb config`.

Tema, ícones e slideshow são **gerados**, não desenhados à mão: os scripts em
`scripts/` leem a paleta de `scripts/gen-assets.py`, escrevem os arquivos em
`overlay/includes.chroot/` e são determinísticos — rodar duas vezes produz o
mesmo byte. Se você editar um CSS ou um SVG gerado à mão, a próxima execução
sobrescreve; a mudança precisa entrar no gerador.

O alvo `make theme` procura `scripts/gen-theme*.py`, `scripts/gen-icons*.py` e
`resources/icons/generate*.py` por glob e roda todos que encontrar. Se não houver
gerador nenhum e o tema já estiver versionado em
`overlay/includes.chroot/usr/share/themes/Roseus/`, ele avisa que o tema é
estático e não falha. Se não houver nem gerador nem tema, ele falha — um "ok"
falso aqui esconderia um gerador que sumiu.

## Build em container (recomendado)

```sh
./scripts/docker-build.sh
# ou
CONTAINER_ENGINE=podman ./scripts/docker-build.sh
```

O script:

1. constrói a imagem `roseus-builder` a partir de `docker/Dockerfile`;
2. copia o repositório para dentro do container, sem `.git` e sem artefatos;
3. roda `scripts/build.sh` como root;
4. copia apenas o ISO e o SHA256 para `dist/` e ajusta o dono dos arquivos.

O repositório no host é montado somente leitura, então o build não contamina a
árvore de trabalho.

## Build nativo

```sh
make assets
sudo ./scripts/build.sh
```

`lb build` exige root. O script falha com mensagem clara se for chamado sem
privilégios. Os assets são gerados como usuário comum para evitar arquivos
pertencentes ao root em `overlay/`.

Para rodar apenas a configuração:

```sh
make config
```

## Saída

```
dist/roseus-0.3.0-amd64.iso
dist/roseus-0.3.0-amd64.iso.sha256
```

O ISO é híbrido: funciona em CD/DVD, em pendrive (`dd`) e em máquina virtual.

## Build incremental e limpeza

O live-build mantém cache entre execuções em `cache/`, `chroot/` e `binary/`. Para
forçar reconstrução total:

```sh
make clean
```

Isso remove `config/`, `chroot/`, `binary/`, `cache/`, `dist/` e logs. O `overlay/`
não é tocado.

## Regerar tema, ícones e welcome

Os três artefatos de identidade da 0.3.0 têm ciclos próprios e não precisam de um
`lb build` para serem testados:

```sh
make theme      # roda os geradores de tema/ícones que existirem (pode ser estático)
make welcome    # compila resources/welcome e escreve o .deb em overlay/packages.chroot
make assets     # wallpaper, logos e imagens do Calamares (gen-assets.py)
```

- **`make theme`** roda os geradores e produz (ou confirma) `index.theme`,
  `cinnamon/cinnamon.css`, `gtk-3.0/`, `gtk-4.0/`,
  `metacity-1/metacity-theme-3.xml` e `thumbnail.png` em
  `overlay/includes.chroot/usr/share/themes/Roseus/`, mais o icon theme em
  `usr/share/icons/Roseus/`. Para conferir sem instalar, aponte `XDG_DATA_DIRS`
  para `overlay/includes.chroot/usr/share` numa sessão Xephyr.
- **`make welcome`** compila o workspace cargo e monta o `.deb` determinístico
  com `dpkg-deb` (mesmo padrão de `scripts/build-metapackages.sh`: dono root,
  mtime fixo, `SOURCE_DATE_EPOCH`). O binário precisa de GTK4 e libadwaita em
  tempo de link; sem `libgtk-4-dev` o build falha no `pkg-config`, não no Rust.
- **`make assets`** continua sendo o gerador da marca. Ele não toca no tema nem
  nos ícones — são scripts separados porque o tema muda com muito mais
  frequência que o wallpaper.

Para validar o tema sem gerar ISO, inicie um Cinnamon num display Xephyr e
aponte o tema pelo `gsettings`:

```sh
Xephyr :7 -screen 1366x768 -noreset &
DISPLAY=:7 dbus-run-session -- cinnamon --replace &
DISPLAY=:7 gsettings set org.cinnamon.theme name 'Roseus'
DISPLAY=:7 gsettings set org.gnome.desktop.interface gtk-theme 'Roseus'
DISPLAY=:7 gsettings set org.gnome.desktop.interface icon-theme 'Roseus'
```

Se o tema tiver erro de CSS, o Cinnamon não falha: ele ignora a folha e cai no
padrão. A prova está em `~/.xsession-errors` e no visual, não no código de saída.

## Teste em QEMU

```sh
./scripts/test-qemu.sh
# ou um ISO específico
./scripts/test-qemu.sh /caminho/roseus.iso
```

O script usa KVM quando `/dev/kvm` está disponível, 4 GB de RAM, rede NAT e display
GTK.

No live:

- usuário `roseus`, senha `live`, sudo sem senha;
- instalador no menu de aplicativos como **Install Roseus**;
- log do instalador: `pkexec calamares -d` e `/var/log/calamares.log`.

## Matriz de teste sugerida

| Cenário | O que validar |
| --- | --- |
| BIOS legado | boot pelo syslinux e instalação do GRUB em `/dev/sda` |
| UEFI | boot pelo GRUB EFI e entrada `Roseus` no firmware |
| Disco inteiro (ext4) | instalação, reboot e login no Cinnamon |
| Btrfs | subvolumes `@`, `@home`, `@cache`, `@log` e swap |
| LUKS | senha na inicialização e boot do sistema cifrado |
| Instalação ao lado | detecção do sistema existente e `os-prober` |
| pt_BR/ABNT2 | locale, teclado e fuso no instalado |
| Wi-Fi | firmware carregado e conexão pelo NetworkManager |
| Áudio | PipeWire/WirePlumber e `pavucontrol` |
| Containers | `docker run hello-world` e `podman run hello-world` |
| Virtualização | `virt-manager` e rede libvirt `default` |
| Boas-vindas no live | `roseus-welcome` abre sozinho na sessão live; drivers listam hardware real; nenhum pedido de senha ao abrir |
| Boas-vindas no instalado | depois de instalar e logar, `roseus-welcome` **não** abre sozinho; continua no menu e nos favoritos |
| Tema aplicado | após instalar, `gsettings get org.cinnamon.theme name` devolve `'Roseus'`; janelas Nemo/terminal com a decoração e as cores da distro |
| Ícones aplicados | `gsettings get org.gnome.desktop.interface icon-theme` devolve `'Roseus'`; menu, pastas e applets sem ícone quebrado |
| Loja com Flathub | `gnome-software` abre com o Flathub listado em "Fontes"; `flatpak remote-list --system` mostra `flathub` |
| Slideshow do instalador | as cinco capturas aparecem durante a instalação, sem imagem faltando nem texto cortado |

## Problemas comuns

**Pacote não encontrado durante o `lb build`**
Confira o nome no Debian trixie e se o componente correto está habilitado. Firmware
não-livre exige `non-free-firmware` em `--archive-areas`.

**Calamares não abre**
Rode `pkexec calamares -d`. Se o erro citar módulo inexistente, confira se ele existe
em `/usr/lib/calamares/modules`. A sequência usa apenas módulos do Calamares 3.3.14.

**Instalador falha no unpackfs**
Verifique se o caminho do squashfs é `/run/live/medium/live/filesystem.squashfs`.
Em builds antigos do live-boot o caminho era `/lib/live/mount/medium/...`.

**Sem sessão gráfica**
Verifique `slick-greeter` e `lightdm` instalados e os logs
`/var/log/lightdm/lightdm.log` e `~/.xsession-errors`. A sessão configurada é
`cinnamon`.

**Wi-Fi não aparece**
Confirme `firmware-iwlwifi`, `firmware-realtek` ou `firmware-atheros` na lista de
firmware e se o módulo foi carregado com `dmesg`.

**O tema Roseus não aparece em cinnamon-settings**
Confira se `overlay/includes.chroot/usr/share/themes/Roseus/index.theme` existe e
se `GtkTheme`/`MetacityTheme`/`IconTheme` valem `Roseus`. Sem
`metacity-1/metacity-theme-3.xml` o Cinnamon aceita o tema na lista mas cai para o
padrão na decoração de janela — a lista de temas não prova nada, olhe a janela.
Erro de sintaxe no `cinnamon.css` também é silencioso: apareça em
`~/.xsession-errors`.

**O icon theme abre com ícones em branco**
Falta o `Inherits=Adwaita,hicolor` no `index.theme`, ou o cache não foi
reconstruído: rode `gtk-update-icon-cache -f -t /usr/share/icons/Roseus`. O hook
`9950` faz isso no build; instalar o `.deb` à mão depende do `postinst`.

**`roseus-welcome` não abre no live**
Veja se `/etc/xdg/autostart/roseus-welcome.desktop` existe na imagem e se
`OnlyShowIn=X-Cinnamon;` casa com a sessão. O app não roda fora do Cinnamon por
desenho; para testar manualmente, execute `roseus-welcome` num terminal do live.

**`roseus-welcome` reaparece no sistema instalado**
O `shellprocess.conf` do Calamares precisa conter a remoção de
`/etc/xdg/autostart/roseus-welcome.desktop` no target. Se o arquivo foi editado e
a linha saiu, a janela volta a cada login — o pacote continua instalado de
propósito, mas o gatilho não.

**A loja não lista o Flathub**
Confira `/etc/flatpak/remotes.d/flathub.flatpakrepo` na imagem e se o hook `9940`
rodou (`flatpak remote-list --system`). O `gnome-software` só mostra a fonte se o
remote estiver registrado; um remote `--user` não serve para o primeiro boot,
porque ainda não existe usuário quando o hook roda.

**ISO não inicia em UEFI**
Confirme que o build incluiu `grub-efi` e que o host do build tem
`grub-efi-amd64-bin`. Com Secure Boot, use a cadeia assinada da Debian.

## Verificação estática

```sh
make verify
```

Valida existência dos assets, sintaxe dos scripts, listas de pacotes não vazias e
YAML do Calamares (quando PyYAML está disponível).
