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
| `00-roseus-desktop.list.chroot` | instala o metapacote `roseus-desktop` (Cinnamon, LightDM, áudio, rede, impressão, utilitários) |
| `10-roseus-dev.list.chroot` | instala o metapacote `roseus-dev` (compiladores, runtimes, containers, virtualização, CLI) |
| `20-roseus-live.list.chroot` | instala o metapacote `roseus-installer` (live, Calamares, GRUB, LUKS/LVM, kernel) |
| `30-roseus-firmware.list.chroot` | firmware não-livre e microcode (nominal, sem metapacote) |
| `40-roseus-apps.list.chroot` | Helium, Flectar Mail, LibreOffice, VLC e mpv (nominal, sem metapacote) |

As três primeiras listas têm uma linha só: o conteúdo real está em
`resources/metapackages/<pacote>/packages`, e `scripts/build-metapackages.sh`
gera o `.deb` que a lista instala.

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

### Cliente de email: Flectar Mail

O **Flectar Mail** substitui o Thunderbird como cliente de email da imagem. Não
está no Debian: só é publicado como release de terceiro no GitHub
(`flectar/mail`), então entra pelo mesmo caminho do Calculator — `.deb` em
`overlay/packages.chroot/`, versionado como binário. Para trocar de versão:

```sh
./scripts/fetch-flectar-mail.sh
```

O script tem duas origens. `FLECTAR_SOURCE=release` (o padrão) baixa o asset
oficial e confere o `SHA256SUMS` publicado junto. `FLECTAR_SOURCE=artifact`
baixa o `.deb` de um run do CI do fork:

```sh
FLECTAR_REPO=gnustella-lab/mail FLECTAR_SOURCE=artifact FLECTAR_RUN=<id> \
  ./scripts/fetch-flectar-mail.sh
```

A segunda origem existe porque o pacote da imagem carrega duas correções de
empacotamento que ainda não estão numa release: PR #622 (`postinst`/`postrm` que
reconstroem o cache de aplicativos) e PR #623 (`%post`/`%postun` do RPM). O
`.deb` em uso veio de um build do fork e tem o mesmo conteúdo do que a release
terá quando os PRs forem merged. Nome do arquivo difere entre as origens: a
release publica `flectar-mail_0.1.0.beta.1_amd64.deb`, o CI gera
`flectar-mail_0.1.0~beta.1_amd64.deb` (o empacotador usa `~` para pré-release).

O app é Rust com UI Slint e renderiza HTML com Blitz, sem WebView.

### Repositório APT

`docs/apt/` é um repositório APT assinado, servido pelo GitHub Pages que já
publica a landing em `https://roseus.stella404.tech`. Suite única `roseus`,
componente `main`, arch `amd64`.

```sh
export GNUPGHOME="$HOME/.gnupg-roseus-archive"
export ROSEUS_SIGN_KEY=59059ED0B14311617C52D9BD93C70133829DD6B8
./scripts/repo-publish.sh
```

O script publica todo o `overlay/packages.chroot/` (nunca um subconjunto: o
`roseus-desktop` depende de `roseus-calculator` e `flectar-mail`, então um
índice parcial deixa a instalação irresolvível), exporta o keyring público e
valida a árvore com o próprio apt num sandbox sem root.

Quatro detalhes que não são opcionais:

- **`docs/.nojekyll`** — sem ele o Pages roda Jekyll na árvore e descarta
  caminhos com `_` ou `.`.
- **by-hash** — o Pages responde `cache-control: max-age=600`; sem by-hash um
  cliente com `InRelease` em cache busca o `Packages` novo e o apt recusa com
  `Hash Sum incorreto`. O hook `apt/hooks/sign.sh` gera os arquivos e poda os
  com mais de 24 h (o reprepro não apaga o que não gerencia).
- **`Valid-Until` com `LC_ALL=C`** — em locale pt_BR o campo sai
  `seg, 21 dez 2026` e o apt recusa o repositório inteiro com "fornece apenas
  informações fracas de segurança".
- **`apt/db/` fora do git** — é reconstruível a partir do `pool/`.

O repositório entra na imagem por `overlay/archives/roseus.list` + `roseus.key`
(sufixo `.list`, não `.list.chroot`: só o `.list` permanece no sistema
instalado). O `verify.sh` exige a chave PGP, o `signed-by` casando com
`roseus.key.asc`, a versão dos metapacotes igual ao `VERSION` e a presença do
`InRelease`.

No cliente instalado:

```sh
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSL https://roseus.stella404.tech/apt/roseus-archive-keyring.gpg \
  -o /etc/apt/keyrings/roseus-archive-keyring.gpg
echo 'deb [arch=amd64 signed-by=/etc/apt/keyrings/roseus-archive-keyring.gpg] https://roseus.stella404.tech/apt roseus main' \
  | sudo tee /etc/apt/sources.list.d/roseus.list
sudo apt update && sudo apt install roseus-desktop
```

A chave privada fica em `~/.gnupg-roseus-archive` (chmod 700) na máquina do
mantenedor e **nunca** entra no repositório. O backup
`~/roseus-archive-secret.asc` precisa estar fora da máquina: sem ele, perder o
chaveiro significa nunca mais publicar atualização para quem já instalou.

#### A publicação é manual, de propósito

O CI **não** publica o repositório e não tem nenhum secret de GPG. A árvore é
gerada e assinada na máquina do mantenedor, e o que vai para o git já está
assinado. Rodar `./scripts/repo-publish.sh` e commitar `docs/apt/` é o último
passo de um release, depois do bump de `VERSION`.

Isso é uma escolha, não uma lacuna. Com cinco pacotes e um publish por release,
um job de CI só trocaria um comando local por: a chave privada guardada no
GitHub, qualquer admin do repositório capaz de assinar em nome do projeto, e um
workflow malicioso aprovado por engano com o mesmo poder. O ganho não paga o
risco.

Duas consequências práticas:

- **Ordem importa.** Publique depois do bump: o apt não rebaixa, então um repo
  com versão menor que a da ISO deixa o metapacote do sistema instalado travado
  para sempre, sem mensagem de erro. O `verify.sh` falha se o `.deb` do
  metapacote divergir do `VERSION`.
- **O Pages tem cache de 10 minutos.** Depois do push, espere antes de anunciar
  a release; o by-hash cobre a janela para quem já tem o índice antigo.

Se um dia a publicação precisar ser automática, o caminho é um secret
`ROSEUS_GPG_KEY` (a chave armored) mais `ROSEUS_GPG_FPR` numa variable, com o
job protegido por `environment:` exigindo aprovação — para que assinar não seja
silencioso.


Três arquivos decidem o comportamento:

- `/etc/xdg/mimeapps.list` — `x-scheme-handler/mailto` aponta para
  `com.flectar.mail.desktop`. É `XDG_CONFIG_DIRS`, o único caminho em que o GLib
  respeita `[Default Applications]`; o `x-cinnamon-mimeapps.list` que vem no
  pacote `cinnamon` fica em `/usr/share/applications/` (`XDG_DATA_DIRS`) e é
  ignorado para esse fim.
- Nenhum hook para o cache de aplicativos. O `desktop-file-utils` declara
  `interest-noawait /usr/share/applications`, então o dpkg dispara o `postinst`
  dele ao instalar o `.desktop` do Flectar e roda `update-desktop-database`.
  Verificado no `desktop-file-utils` 0.28-1 do trixie, que está na imagem. Um
  hook que repetisse isso seria redundante — e foi removido depois que o
  mantenedor do Flectar apontou o engano no PR #622.
- `/etc/dconf/db/local.d/00-roseus` — `org.cinnamon.desktop.applications.office.calendar`
  aponta para `flectar-mail` (antes apontava para `evolution -c calendar`, um
  binário que não existe na imagem) e o app entra nos favoritos do menu.

O `.desktop` do pacote declara só `x-scheme-handler/mailto`, e isso é tudo que o
app aceita: `mailto_links::launch_links` descarta qualquer argumento que não seja
`mailto:`, e não há import de `.ics` avulso (o `.ics` só é reconhecido como
anexo dentro de uma mensagem). Por isso a distro **não** declara
`message/rfc822` nem `text/calendar`: faria o menu "Abrir com" oferecer o cliente
e o clique não faria nada. Esses tipos voltam a ser declarados quando o app
souber abrir arquivo pela linha de comando.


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

O LibreOffice não depende do Firefox; ele apenas o sugere, e sugestões não são
instaladas pelo build.

O Thunderbird **não** faz parte da imagem: o cliente de email é o Flectar Mail
(ver a seção acima). O `cinnamon` recomenda `cinnamon-core` mas não um cliente de
email — quem recomenda `thunderbird | evolution | geary | mail-reader` é o
meta-pacote `cinnamon-desktop-environment`, que a distro não instala. Por isso a
remoção não é revertida por dependência.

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

A versão fica em dois arquivos: `VERSION` (0.2.0) e `CODENAME` (Rosalia). O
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
