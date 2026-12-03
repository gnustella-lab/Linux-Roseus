# Customização

## Pacotes

Adicione uma linha por pacote em uma das listas em `overlay/package-lists/`:

```
# overlay/package-lists/40-roseus-apps.list.chroot
gimp
inkscape
```

Regras:

- o arquivo precisa terminar em `.list.chroot`;
- use nomes exatos do Debian trixie;
- para remover algo do sistema instalado, use `overlay/includes.chroot/etc/calamares/modules/packages.conf`;
- pacotes só do live (instalador, live-boot) ficam em `20-roseus-live.list.chroot`.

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

## Trocar o ambiente gráfico

Para trocar Cinnamon por outro desktop:

1. substitua os pacotes em `00-roseus-desktop.list.chroot`;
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
