# Build e testes

## Pré-requisitos

O `live-build` precisa rodar em Debian. O host de desenvolvimento pode ser qualquer
sistema com Docker ou Podman.

Para build nativo, use Debian trixie com:

```sh
sudo apt install live-build debootstrap cpio apt-utils bzip2 file xorriso \
  squashfs-tools mtools dosfstools syslinux syslinux-common syslinux-utils \
  isolinux grub-common grub-pc-bin grub-efi-amd64-bin gnupg \
  debian-archive-keyring ca-certificates rsync wget
```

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
dist/roseus-0.1.2-amd64.iso
dist/roseus-0.1.2-amd64.iso.sha256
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

**ISO não inicia em UEFI**
Confirme que o build incluiu `grub-efi` e que o host do build tem
`grub-efi-amd64-bin`. Com Secure Boot, use a cadeia assinada da Debian.

## Verificação estática

```sh
make verify
```

Valida existência dos assets, sintaxe dos scripts, listas de pacotes não vazias e
YAML do Calamares (quando PyYAML está disponível).
