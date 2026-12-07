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
        ├── tema + icon theme Roseus       identidade visual (gerados)
        ├── roseus-welcome                 app de primeiro boot (Rust/GTK4)
        ├── Flatpak + Flathub (sistema)    loja de aplicativos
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

Os artefatos de identidade têm geradores próprios, fora do `lb build`: os
geradores de tema e ícones em `scripts/` (o `make theme` roda por glob
`gen-theme*`/`gen-icons*` e aceita tema estático), o `.deb` do welcome sai de
`scripts/build-welcome-deb.sh`, e o slideshow vem de
`scripts/gen-slideshow.py`. Todos derivam da paleta de `gen-assets.py` e
escrevem em `overlay/`, então o build continua sendo "overlay é a fonte da
verdade" — o que muda é que parte do overlay é gerada em vez de escrita à mão.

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

### Tema e icon theme

A 0.3.0 deixa de herdar o visual do Cinnamon. O tema `Roseus` vive em
`/usr/share/themes/Roseus/` e o icon theme em `/usr/share/icons/Roseus/`, ambos
em `overlay/includes.chroot/`.

O tema é um metatheme (`index.theme` com `Type=X-GNOME-Metatheme`) que aponta
para quatro folhas separadas porque o Cinnamon e o GTK não compartilham uma:

- `cinnamon/cinnamon.css` — painel, menu, applets e diálogos do próprio Cinnamon;
- `gtk-3.0/gtk.css` — apps GTK3 (Nemo, terminal, evince);
- `gtk-4.0/gtk.css` — apps GTK4 (o `gnome-software` 48 e o próprio welcome);
- `metacity-1/metacity-theme-3.xml` — a decoração de janela.

Três decisões que parecem detalhe e não são:

- **`metacity-theme-3.xml` é obrigatório.** Sem ele, algumas versões do Cinnamon
  aceitam o tema na lista e caem para o tema padrão na moldura da janela: o
  resultado é um desktop com controles Roseus e barra de título do Mint-Y.
- **`gtk-4.0` é um arquivo à parte.** O GTK4 não lê o tema do GTK3. Sem ele, todo
  app libadwaita abre no Adwaita no meio de uma sessão Roseus, e a inconsistência
  aparece justamente nos apps que a distro empurra (loja, welcome).
- **O dconf fixa o tema, o `index.theme` é a fonte.** `org.cinnamon.theme`,
  `gtk-theme`, `icon-theme` e `wm.preferences theme` apontam para `Roseus` em
  `/etc/dconf/db/local.d/00-roseus`. Se o tema faltar, o Cinnamon cai no padrão
  em vez de abrir sem decoração — falha visível e reversível.

O icon theme é derivado do `mint-y-icons` (1.8.3-1 no trixie) por recoloração
para a paleta, com os SVGs mantidos editáveis, e declara
`Inherits=Adwaita,hicolor`. Cobrir 100% dos ícones do freedesktop é impossível:
sem herança, o primeiro ícone não desenhado vira quadrado branco. A herança
resolve o resto sem custo de manutenção. Os ícones próprios obrigatórios são os
que identificam a distro e os apps dela: `org.roseus.Welcome`,
`org.roseus.Calculator`, `com.flectar.mail`, `helium`, `roseus-logo`,
`distributor-logo`, `start-here`, `folder`, `user-home`, `computer` e
`network-workgroup`.

O cache de ícones é reconstruído em dois lugares: o hook `9950` no build (cobre a
imagem) e o `postinst` do pacote (cobre instalação avulsa do `.deb`). Um sem o
outro deixa metade dos casos quebrada.

A paleta vive em um lugar só, no topo de `scripts/gen-assets.py`. Tema, ícones,
wallpaper e slideshow derivam dela; não há hexadecimal solto em CSS de tema nem
em SVG de ícone. Trocar a cor da distro é editar sete valores e regerar.

### `roseus-welcome`

O app de boas-vindas é Rust com GTK4 e libadwaita, em `resources/welcome/`
(workspace cargo próprio, não submodule). Ele é o primeiro app da distro que
roda antes de o usuário saber que a distro existe, e por isso carrega três
regras de projeto:

- **Nenhum root implícito.** A aba Drivers lê `lspci -k`, `dkms status` e
  `fwupdmgr get-devices` por subprocesso, sem elevação. `pkexec` só é chamado no
  clique. Um app que pede senha ao abrir treina o usuário a digitar a senha em
  qualquer diálogo que apareça — o custo de esperar o clique é zero e o de
  ensinar o hábito errado não tem preço.
- **Aplicativos delega.** O botão abre o `gnome-software` pelo
  `gtk::UriLauncher`/GIO em vez de manter uma lista de pacotes própria. Uma
  lista embutida no app envelhece na primeira atualização do repositório e vira
  uma segunda fonte da verdade sobre o que a distro oferece.
- **Atalhos delega.** Ele lista os atalhos do Cinnamon e abre
  `cinnamon-settings keyboard`; uma tabela paralela divergiria da sessão real.

O empacotamento segue o padrão dos outros apps da distro: `.deb` versionado em
`overlay/packages.chroot/roseus-welcome_0.3.0_amd64.deb`, com `Depends` nas
versões do trixie (`libgtk-4-1 >= 4.10`, `libadwaita-1-0 >= 1.4`,
`libglib2.0-0t64 >= 2.80`). O `.desktop` é
`/usr/share/applications/org.roseus.Welcome.desktop`, com o ícone
`org.roseus.Welcome` no `hicolor`.

#### O autostart é só do live

`/etc/xdg/autostart/roseus-welcome.desktop` tem
`X-GNOME-Autostart-enabled=true` e `OnlyShowIn=X-Cinnamon;`. O Calamares o
remove no target pelo módulo `shellprocess`, que já apagava o atalho do
instalador:

```
- "rm -f /etc/xdg/autostart/roseus-welcome.desktop"
```

A remoção é do gatilho, não do pacote. No sistema instalado o app continua no
menu e nos favoritos do dconf; o que sai é a reabertura a cada login. Quem
instalou já viu a apresentação durante a instalação, e uma janela que reaparece
todo boot é o tipo de coisa que faz o usuário remover o pacote da distro na
primeira semana. O `shellprocess` foi escolhido em vez de um módulo novo do
Calamares porque já roda no target e já é o mecanismo que limpa o instalador —
mais um módulo seria mais uma coisa para quebrar na atualização do Calamares.

### Flatpak e a loja

A 0.3.0 registra o Flathub **no sistema** e coloca o `gnome-software` na imagem.

- `overlay/includes.chroot/etc/flatpak/remotes.d/flathub.flatpakrepo` é a cópia
  do arquivo oficial de `https://dl.flathub.org/repo/flathub.flatpakrepo`,
  incluindo a chave GPG do repositório;
- o hook `9940-roseus-flatpak.hook.chroot` roda
  `flatpak remote-add --if-not-exists --system flathub
  file:///etc/flatpak/remotes.d/flathub.flatpakrepo` antes de qualquer usuário
  existir;
- `roseus-desktop` passa a incluir `flatpak`, `gnome-software` e
  `gnome-software-plugin-flatpak`.

O remote é de sistema, e não por usuário, por três razões: o hook roda no
chroot, onde não há sessão nem `$HOME`; um remote `--user` dependeria de um
script de primeiro login que só roda se o usuário nunca tiver usado Flatpak; e é
o remote de sistema que o `gnome-software` consulta para montar a lista de
fontes. Registrar por usuário daria uma loja que funciona no primeiro login do
usuário criado pelo instalador e falha em silêncio para qualquer conta criada
depois.

O `org.gnome.Platform` é baixado no build quando o branch que o `gnome-software`
48 do trixie aceita está disponível; se não der, o primeiro uso baixa. O build
não pode depender de rede para um runtime de ~1 GB — um build que falha por
timeout do Flathub é pior que um primeiro uso que baixa 300 MB a mais.

### Slideshow do instalador

`overlay/includes.chroot/usr/share/calamares/branding/roseus/slides/` tem
`slide-01.png` a `slide-05.png` (1280×720), gerados por
`scripts/gen-slideshow.py` a partir das capturas em `resources/slideshow/src/`,
e o `show.qml` que o Calamares 3.3.14 carrega (`slideshowAPI: 1`).

O gerador reusa as funções de `gen-assets.py` para o fundo, a rosa e a moldura
de janela, então os slides ficam na mesma paleta do resto da distro sem uma
segunda implementação de gradiente e brilho. A legenda em pt-BR **não** entra no
PNG: ela vive no `show.qml`, em `Text` com contorno, para continuar nítida em
qualquer tamanho de janela. `--burn-captions` existe para prévia e produziria
texto duplicado quando o `show.qml` está em uso.

Duas decisões de honestidade:

- **captura ausente vira painel, não mockup.** Com `--allow-missing`, o gerador
  desenha "Captura pendente — <arquivo> ainda não foi capturado no sistema live"
  em vez de inventar uma interface. É melhor um slide que admite a falta do que
  uma imagem de marketing que não corresponde ao que a pessoa vai instalar.
- **a captura é a fonte, o slide é derivado.** Recapturar e rodar o gerador de
  novo é o fluxo inteiro; não se edita o PNG do slide.

Estado da 0.3.0: o pipeline e o `show.qml` estão prontos, mas as cinco capturas
de origem ainda não foram feitas, então os slides saem com o painel de
"Captura pendente". É o único item do slideshow que falta.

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
- `9940-roseus-flatpak.hook.chroot` registra o Flathub no sistema
  (`flatpak remote-add --system`) e tenta baixar o `org.gnome.Platform`.
- `9950-roseus-icons.hook.chroot` roda `gtk-update-icon-cache -f -t
  /usr/share/icons/Roseus`.
- `9990-roseus-cleanup.hook.chroot` limpa cache do apt, temporários e logs.

### Includes

`overlay/includes.chroot/` espelha o rootfs. Os pontos principais:

- `/etc/calamares/` — configuração do instalador;
- `/usr/share/calamares/branding/roseus/` — marca, imagens e slideshow;
- `/etc/lightdm/` — greeter e sessão Cinnamon;
- `/etc/dconf/` — tema, ícones e wallpaper padrão do usuário;
- `/etc/flatpak/remotes.d/flathub.flatpakrepo` — remote do Flathub;
- `/usr/share/themes/Roseus/` e `/usr/share/icons/Roseus/` — tema e ícones;
- `/usr/share/applications/install-roseus.desktop` — atalho do instalador.

O autostart do welcome **não** vive aqui: ele é instalado pelo `.deb` em
`/etc/xdg/autostart/roseus-welcome.desktop` e removido no target pelo
`shellprocess` do Calamares. Manter o gatilho dentro do pacote garante que
remover o pacote remova o autostart junto.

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

A versão fica em dois arquivos: `VERSION` (0.3.0) e `CODENAME` (Centifolia). O
`auto/config` injeta os valores nos templates `*.in`:

- `/usr/lib/os-release` e `/etc/lsb-release`;
- `/etc/issue` e `/etc/issue.net`;
- `branding.desc` do Calamares.

O ISO final é `dist/roseus-<VERSION>-amd64.iso`.

## Trade-offs atuais

- **amd64 apenas.** ARM64 exige outra pipeline de boot e está no roadmap.
- **Repositório próprio só com os pacotes da distro.** O `roseus-desktop` e
  companhia vêm do repo assinado em `docs/apt/`; o resto continua vindo do
  Debian trixie. Não há fork de pacotes: a curadoria é feita por listas.
- **`apt-recommends` ligado.** A imagem fica maior, mas o desktop e os drivers
  recebem dependências recomendadas que costumam importar.
- **Firmware não-livre incluído.** Necessário para Wi-Fi e GPUs comuns.
- **O tema é gerado, não desenhado.** Um gerador determinístico mantém a paleta
  coerente e o build reproduzível, ao custo de qualquer ajuste fino precisar
  entrar no gerador em vez de num CSS. É o trade-off certo enquanto o tema muda
  por cor; se um dia ele precisar de exceção por app, a exceção vira um arquivo
  separado no gerador, não um `!important` no CSS.
- **O icon theme herda do Adwaita.** Cobre 100% dos casos por herança em vez de
  por desenho. Os ícones próprios são os que identificam a distro; o resto é
  Adwaita recolorido ou não.
- **O Flathub é registrado no build, não no primeiro login.** O `.flatpakrepo`
  vai versionado em `overlay/`, então o hook não depende de rede para registrar
  o remote; só o `org.gnome.Platform` (quando baixado) usa rede.
- **O welcome só abre sozinho no live.** O app fica instalado no sistema
  instalado, mas sem autostart. É uma escolha de primeiro boot, não um serviço.

### Secure Boot: documentado, não automatizado

A mídia live inicia com Secure Boot ligado porque usa a cadeia assinada da Debian:
o `live-build` instala `shim-signed` e `grub-efi-amd64-signed` no chroot e grava
`shimx64.efi.signed` e `gcdx64.efi.signed` em `\EFI\boot` do ISO — os binários do
ISO são byte a byte os do pacote. No sistema instalado não há essa garantia: o
módulo `bootloader` do Calamares chama `grub-install` e não confere qual dos dois
caminhos foi gravado, e o `installEFIFallback: true` copia o GRUB (não o shim) para
`\EFI\BOOT\BOOTX64.EFI`, que o firmware recusa quando o Secure Boot está ligado.
Nenhum ISO da distro foi inicializado em hardware real até hoje, então o suporte é
"não testado" antes de ser "quebrado". O `efiBootloaderId: "debian"` existe porque
o `grubx64.efi` assinado tem `/EFI/debian` gravado como prefixo; instalar em
`\EFI\roseus\` cairia em prompt `grub>`.

A decisão da 0.3.0 é documentar, não automatizar. O guia completo — cadeia
shim→GRUB→kernel, o caminho recomendado (desligar o Secure Boot no firmware, com o
menu típico por fabricante), o caminho avançado com chave própria
(`/var/lib/shim-signed/mok/`, `mokutil --import`, a tela azul do shim, `sbsign`,
`sign-file`), a recuperação de um sistema que já não inicia e as armadilhas
(NVIDIA/DKMS, hibernação, MOK por máquina, atualização do shim) — está em
[SECURE-BOOT.md](SECURE-BOOT.md).

Automatizar MOK no instalador exigiria gerar e embutir uma chave privada no ISO:
a mesma chave em toda cópia publicada, e quem tem o ISO passa a poder assinar um
kernel que a sua máquina aceita, sem forma de revogar. É o mesmo argumento de
[A publicação é manual, de propósito](#a-publicação-é-manual-de-propósito): o que
exige sigilo fica na máquina do mantenedor, fora do CI e fora do repositório. Fazer
certo significa chave por instalação, gerada no primeiro boot e confirmada no
console, mais reassinatura de kernel e módulos a cada atualização — release
própria, e só depois de existir teste de boot com Secure Boot ligado na matriz de
QA. Enquanto isso, o roadmap continua com o item aberto e a documentação é o
entregável.
