# Customização

## Pacotes

O desktop, a toolchain e o sistema live vêm de **metapacotes**, não de listas
nominais. Para adicionar um pacote a uma dessas áreas, edite a lista do
metapacote e regenere:

```
# resources/metapackages/roseus-dev/packages
gimp
```

```sh
make metapackages
```

`scripts/build-metapackages.sh` monta o `.deb` a partir dessa lista,
determinístico, e o live-build o instala via `overlay/packages.chroot/`. O
`verify.sh` gera os metapacotes sozinho antes de checá-los, então não há ordem
de chamada a respeitar.

As listas em `overlay/package-lists/` que correspondem a um metapacote têm uma
linha só (`roseus-desktop`, `roseus-dev`, `roseus-installer`): elas instalam o
metapacote, não nomes soltos. Editar essas listas para adicionar um pacote não
funciona como esperado — o conteúdo real está em `resources/metapackages/`.

Duas listas continuam nominais, porque não têm metapacote por decisão do
roadmap:

- `30-roseus-firmware.list.chroot` — firmware não-livre e microcode;
- `40-roseus-apps.list.chroot` — Helium, Flectar Mail, LibreOffice, VLC e mpv.

Regras:

- o arquivo precisa terminar em `.list.chroot`;
- use nomes exatos do Debian trixie. `./scripts/build-metapackages.sh
  --verify-index <dir>` falha se um nome não existir no índice;
- para remover algo do sistema instalado, use `overlay/includes.chroot/etc/calamares/modules/packages.conf`;
- `./scripts/build-metapackages.sh --audit-lists` compara o metapacote com a
  lista antiga e aponta divergência;
- pacotes de sessão live (calamares, live-boot) ficam em `Recommends` do
  `roseus-installer`, não em `Depends`: o `try_remove` do Calamares os remove no
  sistema instalado, e em `Depends` o `autoremove` seguinte purgaria kernel e
  GRUB junto.

## Repositórios de terceiros

Para pacotes fora do Debian, use `overlay/archives/`:

- `nome.list` — linha `deb` do repositório; fica no sistema instalado;
- `nome.list.chroot` — apenas durante o build/live;
- `nome.key` — chave pública; fica no sistema instalado;
- `nome.key.chroot` — apenas durante o build.

O live-build copia chaves ASCII para `/etc/apt/trusted.gpg.d/nome.key.asc`
antes do `apt update`. Exemplo atual, o Helium:

```
# overlay/archives/helium.list
deb [arch=amd64 signed-by=/etc/apt/trusted.gpg.d/helium.key.asc] https://pkg.helium.computer/deb stable main
```

```sh
# overlay/package-lists/40-roseus-apps.list.chroot
helium-bin
```

O repositório da própria distro usa o mesmo mecanismo, com a diferença de que a
árvore é gerada por `reprepro` e servida pelo GitHub Pages:

```
# overlay/archives/roseus.list
deb [arch=amd64 signed-by=/etc/apt/trusted.gpg.d/roseus.key.asc] https://roseus.stella404.tech/apt roseus main
```

`overlay/archives/roseus.key` é `gpg --armor --export <fingerprint>`. Para
publicar ou atualizar a árvore, veja `scripts/repo-publish.sh` e a seção
"Repositório APT" em [ARCHITECTURE.md](ARCHITECTURE.md).

## Navegador padrão

O Helium é o navegador padrão por três mecanismos:

1. `/etc/xdg/mimeapps.list` define `helium.desktop` para `http`, `https`,
   HTML e XML — é o que `xdg-open` e o Cinnamon usam;
2. `overlay/hooks/normal/9920-roseus-default-browser.hook.chroot` registra o
   binário em `x-www-browser` via `update-alternatives`;
3. o pacote `helium-bin` instala `/usr/share/applications/helium.desktop`.

Para trocar o navegador, ajuste o `mimeapps.list`, o hook e a lista de pacotes.
Para adicionar um navegador do Debian, basta trocar o pacote e o nome do
`.desktop`; não use `update-alternatives` para algo que o pacote já registra.


## Arquivos no rootfs

Coloque o arquivo no caminho espelhado em `overlay/includes.chroot/`:

```
overlay/includes.chroot/etc/skel/.config/minha-config
overlay/includes.chroot/usr/local/bin/minha-ferramenta
```

Permissões são preservadas. Para arquivos que dependem da versão, use a extensão
`.in` e os placeholders `@VERSION@` e `@CODENAME@`; o `auto/config` renderiza o
arquivo no `config/` final.

## Hooks

Hooks rodam no chroot, em ordem alfabética, durante o estágio `chroot`:

```
overlay/hooks/normal/0200-meu-hook.hook.chroot
```

```sh
#!/bin/sh
set -e

# exemplo: habilitar um serviço
systemctl enable meu-servico.service
```

Mantenha `set -e` para que uma falha interrompa o build. Hooks só do live usam
`overlay/hooks/live/*.hook.binary`, executados no estágio binário.

## Tema e ícones

A 0.3.0 traz tema Cinnamon e icon theme próprios. Nenhum dos dois é editado à
mão: ambos são **gerados** a partir de uma paleta, e o gerador sobrescreve o que
estiver em `overlay/`.

### Onde ficam

```
overlay/includes.chroot/usr/share/themes/Roseus/
├── index.theme                 metatheme (GtkTheme, MetacityTheme, IconTheme…)
├── cinnamon/cinnamon.css       painel, menu, applets, diálogos
├── gtk-3.0/gtk.css             apps GTK3 (Nemo, terminal, evince)
├── gtk-3.0/gtk-dark.css
├── gtk-4.0/gtk.css             apps GTK4 (gnome-software, welcome)
├── metacity-1/metacity-theme-3.xml   decoração de janela
└── thumbnail.png               512×288, o que o cinnamon-settings mostra

overlay/includes.chroot/usr/share/icons/Roseus/
├── index.theme                 Inherits=Adwaita,hicolor
├── apps/  places/  actions/  status/  categories/  devices/  mimetypes/
└── ...
```

O dconf (`/etc/dconf/db/local.d/00-roseus`) aponta o Cinnamon para os dois:

```
[org/cinnamon/theme]
name='Roseus'

[org/gnome/desktop/interface]
gtk-theme='Roseus'
icon-theme='Roseus'

[org/gnome/desktop/wm/preferences]
theme='Roseus'
button-layout=':minimize,maximize,close'
```

### Como regenerar

```sh
make theme
```

O alvo procura `scripts/gen-theme*.py`, `scripts/gen-icons*.py` e
`resources/icons/generate*.py` por glob e roda todos que encontrar — assim o nome
do gerador pode variar sem quebrar o `make`. Se não houver gerador nenhum e o
tema já estiver versionado no `overlay/`, ele avisa que o tema é estático e sai
com sucesso; se não houver gerador **nem** tema, ele falha. Um "ok" falso aqui
esconderia um gerador que sumiu.

`make verify` roda os fragmentos de `scripts/checks/` — as checagens de tema e
ícones estão lá (`theme.sh` e `icons.sh`) e falham se um arquivo obrigatório do
tema ou do icon theme estiver ausente.

Para testar sem gerar ISO, aponte um Cinnamon em Xephyr para o tema:

```sh
Xephyr :7 -screen 1366x768 -noreset &
DISPLAY=:7 dbus-run-session -- cinnamon --replace &
DISPLAY=:7 gsettings set org.cinnamon.theme name 'Roseus'
DISPLAY=:7 gsettings set org.gnome.desktop.interface gtk-theme 'Roseus'
```

O Cinnamon **não falha** com CSS inválido: ignora a folha e cai no padrão. Testar
é olhar a janela e o `~/.xsession-errors`, não o código de saída do comando.

### Como trocar a paleta

A paleta vive em um lugar só, no topo de `scripts/gen-assets.py`:

```python
PLUM_DARK  = (26, 15, 22)      # #1a0f16  fundo
PLUM       = (58, 29, 45)      # #3a1d2d  fundo elevado
ROSE_DEEP  = (142, 47, 90)     # #8e2f5a  acento escuro
ROSE       = (233, 120, 160)   # #e978a0  acento
ROSE_LIGHT = (255, 196, 214)   # #ffc4d6  acento claro
CREAM      = (247, 240, 242)   # #f7f0f2  texto
MUTED      = (196, 160, 178)   # #c4a0b2  texto secundário
```

O fluxo é: **editar a paleta → `make theme` → conferir em Xephyr → `make verify`**.
Tema, ícones, wallpaper e slideshow derivam todos desses sete valores; não há
hexadecimal solto em CSS de tema nem em SVG de ícone. Se precisar de uma variação
(um hover, uma borda), derive por mistura — `mix(ROSE, PLUM, 0.4)` — em vez de
inventar um oitavo tom, senão o tema perde a coerência na primeira tela que você
não olhou.

O site (`docs/`) tem a própria cópia da paleta em `docs/assets/tokens.css`,
convertida para OKLCH. Ela não é gerada pelo script: ao mudar a paleta da distro,
atualize os tokens à mão e confira o contraste.

### Trocar o tema por outro

Se a ideia é usar um tema pronto em vez do Roseus:

1. remova (ou ignore) `overlay/includes.chroot/usr/share/themes/Roseus/`;
2. troque as chaves de tema no `00-roseus` do dconf;
3. ajuste `IconTheme` no `index.theme` se o tema trouxer o próprio ícone;
4. rode `make verify` — as checagens de tema vão falhar de propósito, então
   remova `scripts/checks/theme.sh` junto com o tema.

Manter o dconf apontando para um tema que não existe não quebra a sessão: o
Cinnamon cai no padrão. O problema é silencioso, e é por isso que o `verify.sh`
checa o `index.theme`.

## Boas-vindas

O `roseus-welcome` é o app de primeiro contato da distro. Fonte em
`resources/welcome/` (workspace cargo próprio, Rust + GTK4 + libadwaita); o `.deb`
é versionado em `overlay/packages.chroot/roseus-welcome_0.3.0_amd64.deb` e o
`.desktop` instalado é `/usr/share/applications/org.roseus.Welcome.desktop`.

### As páginas

| Área | O que mostra | De onde vem o conteúdo |
| --- | --- | --- |
| Início | o que é a distro e o que já está instalado | texto do app + checagem de presença |
| Drivers | hardware e drivers detectados | `lspci -k`, `dkms status`, `fwupdmgr get-devices` |
| Aplicativos | abre a loja para instalar mais | `gtk::UriLauncher` → `gnome-software` |
| Atalhos | atalhos do Cinnamon | abre `cinnamon-settings keyboard` |
| Sobre | versão, base, links | lê `os-release` |

Para editar texto, ícone ou ordem das páginas, mexa em `resources/welcome/` e
rode `make welcome`. Não edite o `.deb` nem o binário: o `.deb` é gerado.

Duas regras que o app segue e que uma alteração não deve quebrar:

- **nada de root implícito.** A detecção de drivers é somente leitura; elevação
  só acontece no clique do usuário, por `pkexec`. Um app que pede senha ao abrir
  ensina o usuário a digitar a senha em qualquer coisa;
- **não duplicar a loja.** A aba Aplicativos abre o `gnome-software` em vez de
  manter uma lista de pacotes própria, que envelheceria a cada atualização do
  repositório.

### O autostart e a remoção pelo Calamares

O app abre sozinho **apenas na sessão live**. O gatilho é
`/etc/xdg/autostart/roseus-welcome.desktop`:

```
[Desktop Entry]
Type=Application
Name=Boas-vindas à Roseus
Exec=roseus-welcome
Icon=org.roseus.Welcome
OnlyShowIn=X-Cinnamon;
X-GNOME-Autostart-enabled=true
```

No sistema instalado, o módulo `shellprocess` do Calamares remove o arquivo no
target (`overlay/includes.chroot/etc/calamares/modules/shellprocess.conf`), junto
com o atalho do instalador. O pacote **continua instalado** — o app fica no menu e
nos favoritos do dconf — mas não reabre a cada login.

Para desligar o autostart no live também, remova o `.desktop` do caminho
`/etc/xdg/autostart/` na imagem (pacote do welcome ou arquivo de overlay, seja
qual for o que o build usar) e a linha `rm -f` do `shellprocess.conf` deixa de
ter efeito — sem quebrar nada. Para fazer o app reaparecer no instalado, é o
contrário: tire a linha `rm -f` do `shellprocess.conf`, e aceite que o usuário
vai ver a janela em todo login.

O caminho é `XDG_CONFIG_DIRS`, não `~/.config/autostart`: o autostart vale para
qualquer usuário criado no live, inclusive o do instalador, sem depender de
`skel` nem de primeiro login.

## Trocar o ambiente gráfico

Para trocar Cinnamon por outro desktop:

1. substitua os pacotes em `resources/metapackages/roseus-desktop/packages`
   (a lista `00-roseus-desktop.list.chroot` só instala o metapacote);
2. ajuste `overlay/includes.chroot/etc/lightdm/lightdm.conf.d/60-roseus.conf`
   (`user-session=...`);
3. ajuste `displaymanager.conf` do Calamares (`defaultDesktopEnvironment` com o
   binário e o `.desktop` corretos);
4. ajuste o dconf do wallpaper, se o desktop usar outro schema;
5. rode `make verify` e teste a sessão live antes de gerar o ISO final.

## Marca e imagens

Todas as imagens vêm de `scripts/gen-assets.py`:

- wallpaper 1920x1080;
- `logo.png` (Calamares, 256x256);
- `productIcon.png` (128x128);
- `welcome.png` (800x450);
- `roseus-logo.png` e ícone em `hicolor`.

As capturas do slideshow do instalador (`branding/roseus/slides/`) não vêm do
`gen-assets.py`: `scripts/gen-slideshow.py` monta cada slide a partir de uma
captura em `resources/slideshow/src/` (`01-desktop.png` … `05-arquivos.png`),
desenha a moldura de janela e a faixa de legenda com as mesmas funções de
`gen-assets.py`, e grava `slide-01.png` … `slide-05.png` em 1280×720. A legenda
em pt-BR **não** é queimada no PNG: ela vive no `show.qml`, para ficar nítida em
qualquer tamanho de janela (`--burn-captions` existe só para prévia).

Sem a captura de origem, o gerador falha e diz qual arquivo falta;
`--allow-missing` desenha um painel "Captura pendente" em vez de simular uma
interface que não foi capturada. `welcome.png` é a arte do Calamares, não uma
captura — não troque uma pela outra. O `show.qml` referencia os slides por nome
e precisa continuar válido para o Calamares 3.3.14 (`slideshowAPI: 1`).

Para mudar textos, cores ou o desenho da rosa, edite o script e rode:

```sh
make assets
```

Os textos do instalador ficam em
`overlay/includes.chroot/usr/share/calamares/branding/roseus/branding.desc.in`.
Links de suporte, URLs e nome do produto vivem ali.

## Instalador

- Sequência de telas: `overlay/includes.chroot/etc/calamares/settings.conf`.
- Configuração por módulo: `overlay/includes.chroot/etc/calamares/modules/`.
- Branding: `overlay/includes.chroot/usr/share/calamares/branding/roseus/`.

Só referencie módulos que existem em `/usr/lib/calamares/modules` no Debian
trixie. Módulos do `calamares-extensions` (como `sources-media` e
`bootloader-config`) não fazem parte do Calamares 3.3.14 e quebrariam o instalador.

Para testar uma mudança no instalador sem rebuild completo, edite o arquivo no live
em execução e rode:

```sh
pkexec calamares -d
```

## Parâmetros de boot

Ficam em `auto/config`, na opção `--bootappend-live`. Opções do live-config são
aplicadas na sessão live, não no sistema instalado:

```
username=roseus
hostname=roseus
locales=pt_BR.UTF-8
timezone=America/Sao_Paulo
keyboard-layouts=br
keyboard-variants=abnt2
```

O locale também é gerado no chroot pelo hook de branding, para que o instalador e o
target tenham pt_BR disponível.

## Versão e codinome

Checklist para um novo release:

1. atualize `VERSION`;
2. atualize `CODENAME`, se houver;
3. ajuste `shortVersion` em `branding.desc.in`, se necessário;
4. rode `make verify`;
5. gere o ISO e valide o nome final em `dist/`;
6. teste a matriz mínima: BIOS, UEFI, disco inteiro e LUKS.

O `VERSION` propaga para o nome do ISO, `os-release`, `lsb-release`, `/etc/issue`,
`/etc/motd` e Calamares.

## Kernel, backports e espelhos

- Kernel padrão: `linux-image-amd64` + `linux-headers-amd64`.
- Espelhos e componentes: opções `--mirror-*` e `--archive-areas` em `auto/config`.
- Para backports, habilite `--backports true` e adicione os pacotes desejados com
  cuidado: backports não substituem automaticamente os pacotes da base.

## Integração contínua

`.github/workflows/build-iso.yml` builda a ISO em um container Debian trixie
privilegiado, roda `scripts/verify.sh` e publica `dist/*` como artefato. O job tem
timeout de 6 horas e não publica releases automaticamente.
