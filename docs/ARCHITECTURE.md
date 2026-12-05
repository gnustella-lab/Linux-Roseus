# Arquitetura

## Visão geral

A Roseus é uma remasterização do Debian trixie construída com `live-build`. Não há
fork de pacotes: a distro é a base Debian + uma camada de curadoria, configuração e
marca.

```
Debian trixie (main contrib non-free non-free-firmware)
        │
        ├── live-boot / live-config        inicialização como sistema live
        ├── Cinnamon + LightDM             sessão gráfica
        ├── toolchain de desenvolvimento   pacotes curados
        ├── Calamares + branding Roseus    instalador para disco
        └── os-release / dconf / motd      identidade do sistema
```

## Pipeline de build

1. `make assets` executa `scripts/gen-assets.py` e gera wallpaper, logos e imagens
   do Calamares em `overlay/`.
2. `auto/config` remove a configuração gerada anterior, roda `lb config` com as
   opções da distro e copia `overlay/` para `config/`.
3. Arquivos `*.in` são renderizados com `@VERSION@` e `@CODENAME@`.
4. Hooks recebem permissão de execução.
5. `lb build` executa os estágios do live-build:
   - **bootstrap:** `debootstrap` do Debian trixie;
   - **chroot:** instala os pacotes das `package-lists` e roda os hooks;
   - **binary:** gera o squashfs, os menus BIOS (syslinux) e UEFI (GRUB), e monta
     a ISO híbrida.
6. `scripts/build.sh` move o ISO para `dist/` e grava o SHA256.

O diretório `config/` é descartável. O `overlay/` é a fonte da verdade, o que
protege a customização de um `lb clean --all`.

## Camadas de customização

### Pacotes

Divididos por domínio em `overlay/package-lists/`:

| Arquivo | Conteúdo |
| --- | --- |
| `00-roseus-desktop.list.chroot` | Cinnamon, LightDM, áudio, rede, impressão, utilitários |
| `10-roseus-dev.list.chroot` | compiladores, runtimes, containers, virtualização, CLI |
| `20-roseus-live.list.chroot` | suporte a live, Calamares, GRUB, LUKS/LVM, kernel |
| `30-roseus-firmware.list.chroot` | firmware não-livre e microcode |
| `40-roseus-apps.list.chroot` | Helium, Thunderbird, LibreOffice, VLC |

Além das listas, `overlay/packages.chroot/` guarda `.deb` locais que o
`live-build` instala no chroot como um repositório `file:` próprio (origin
`config/packages.chroot`, pin 1001). É assim que o **Roseus Calculator** entra na
imagem: `scripts/build-calculator-deb.sh` (ou `make calculator`) compila o app a
partir do repositório dele e deposita `roseus-calculator_<ver>_amd64.deb` ali.
O pacote declara `Conflicts`/`Replaces`/`Provides: gnome-calculator`, então
qualquer calculadora do Debian que viesse por dependência é substituída pelo app
da distro.

O atalho do Cinnamon (`org.cinnamon.desktop.default-applications.calculator`) é
apontado para `roseus-calculator` em `/etc/dconf/db/local.d/00-roseus`, e o app
entra nos favoritos do menu.

### Hooks

Executados dentro do chroot, em ordem alfabética:

- `9900-roseus-branding.hook.chroot` define `/usr/lib/os-release`, `/etc/lsb-release`,
  `/etc/issue`, `/etc/motd`, locale pt_BR, teclado ABNT2, fuso e recompila o dconf.
- `9920-roseus-default-browser.hook.chroot` registra o Helium em `x-www-browser`.
- `9990-roseus-cleanup.hook.chroot` limpa cache do apt, temporários e logs.

### Includes

`overlay/includes.chroot/` espelha o rootfs. Os pontos principais:

- `/etc/calamares/` — configuração do instalador;
- `/usr/share/calamares/branding/roseus/` — marca, imagens e slideshow;
- `/etc/lightdm/` — greeter e sessão Cinnamon;
- `/etc/dconf/` — wallpaper padrão do usuário;
- `/usr/share/applications/install-roseus.desktop` — atalho do instalador.

### Navegador padrão

O Firefox foi removido da lista de apps. O Helium (`helium-bin`) vem do
repositório APT oficial do projeto, que é adicionado ao live e permanece no
sistema instalado para atualizações:

- `overlay/archives/helium.list` — linha `deb` com `signed-by`;
- `overlay/archives/helium.key` — chave pública em ASCII;
- o live-build copia a chave para `/etc/apt/trusted.gpg.d/helium.key.asc` antes
  do `apt update`, e a linha do repositório aponta para esse caminho;
- `/etc/xdg/mimeapps.list` define o Helium para `http`, `https`, HTML e XML;
- `9920-roseus-default-browser.hook.chroot` registra o binário em
  `x-www-browser` e atualiza o cache de aplicativos.

O Thunderbird e o LibreOffice não dependem do Firefox; o LibreOffice apenas o
sugere, e sugestões não são instaladas pelo build.

## Inicialização live

Parâmetros definidos em `auto/config`:

```
boot=live components quiet splash
username=roseus hostname=roseus
locales=pt_BR.UTF-8 timezone=America/Sao_Paulo
keyboard-layouts=br keyboard-variants=abnt2
```

O componente `user-setup` do live-config cria o usuário `roseus`; o componente
`lightdm` configura o autologin na sessão live. A senha do usuário live é `live` e o
`sudo` é liberado sem senha pelo componente `sudo`.

No sistema instalado não há autologin (`doAutologin: false` no Calamares).

## Instalador Calamares

Versão de referência: Calamares 3.3.14 (Debian trixie).

Sequência em `/etc/calamares/settings.conf`:

| Fase | Módulo | Função |
| --- | --- | --- |
| show | `welcome` | requisitos e links da distro |
| show | `locale` | idioma e fuso |
| show | `keyboard` | layout de teclado |
| show | `partition` | particionamento e LUKS/LVM |
| show | `users` | usuário, hostname e senha |
| show | `summary` | revisão |
| exec | `partition` | grava tabela de partições |
| exec | `mount` | monta o target e filesystems extras |
| exec | `unpackfs` | descompacta o squashfs no target |
| exec | `machineid` | gera machine-id e entropia |
| exec | `fstab` | escreve fstab/crypttab |
| exec | `locale` / `keyboard` | aplica idioma e teclado |
| exec | `localecfg` | gera locales no target |
| exec | `users` | cria usuário e grupos |
| exec | `displaymanager` | configura LightDM |
| exec | `networkcfg` | copia configuração de rede |
| exec | `hwclock` | relógio em UTC |
| exec | `grubcfg` | parâmetros do GRUB |
| exec | `bootloader` | instala GRUB BIOS/UEFI |
| exec | `packages` | remove pacotes exclusivos do live |
| exec | `luksbootkeyfile` / `luksopenswaphookcfg` | suporte a LUKS |
| exec | `initramfscfg` / `initramfs` | regenera initramfs |
| exec | `umount` | desmonta o target |

Decisões deliberadas:

- **Sem `bootloader-config` nem `sources-media`.** Esses módulos vêm do
  `calamares-extensions` e não do Calamares base 3.3.14. A sequência usa apenas
  módulos garantidos no pacote Debian.
- **`unpackfs` lê `/run/live/medium/live/filesystem.squashfs`**, caminho usado pelo
  live-boot no Debian 13.
- **LUKS1** (`luksGeneration: luks1`) para compatibilidade com o GRUB do Debian.
- **`efiBootloaderId: "debian"`** porque os pacotes assinados do GRUB Debian usam
  esse diretório no ESP.
- **`packages` remove** `calamares`, `calamares-settings-debian` e os pacotes
  `live-*` do sistema instalado.

## Identidade

A versão fica em dois arquivos: `VERSION` (0.1.0) e `CODENAME` (Rosalia). O
`auto/config` injeta os valores nos templates `*.in`:

- `/usr/lib/os-release` e `/etc/lsb-release`;
- `/etc/issue` e `/etc/issue.net`;
- `branding.desc` do Calamares.

O ISO final é `dist/roseus-<VERSION>-amd64.iso`.

## Trade-offs atuais

- **amd64 apenas.** ARM64 exige outra pipeline de boot e está no roadmap.
- **Sem repositório próprio.** Atualizações vêm do Debian trixie; a curadoria é
  feita por listas de pacotes.
- **`apt-recommends` ligado.** A imagem fica maior, mas o desktop e os drivers
  recebem dependências recomendadas que costumam importar.
- **Firmware não-livre incluído.** Necessário para Wi-Fi e GPUs comuns.
- **Secure Boot herdado da Debian na ISO.** A mídia live usa shim/GRUB assinados
  pela Debian. No sistema instalado, o módulo `bootloader` instala o GRUB comum;
  nesta versão é necessário desativar o Secure Boot no firmware para bootar o
  sistema instalado. Suporte completo a Secure Boot está no roadmap.
