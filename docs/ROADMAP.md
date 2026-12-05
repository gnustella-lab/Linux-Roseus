# Roadmap

## 0.1.1 — Rosalia (atual)

- [x] Estrutura de build com live-build e overlay versionado
- [x] Base Debian trixie, amd64, ISO híbrida BIOS/UEFI
- [x] Cinnamon + LightDM com identidade Roseus
- [x] Calamares com branding, LUKS, LVM e btrfs
- [x] Toolchain de desenvolvimento e firmware não-livre
- [x] Build em container e workflow de CI
- [x] Primeiro ISO publicado — [v0.1.0](https://github.com/gnustella-lab/Linux-Roseus/releases/tag/v0.1.0)
      e [v0.1.1](https://github.com/gnustella-lab/Linux-Roseus/releases/tag/v0.1.1)
- [ ] Matriz de teste completa (boot automatizado em QEMU — ver 0.4.0)
- [x] Roseus Calculator integrado e publicado na imagem
  - [x] App GTK4/libadwaita reescrito em Rust, sem código Vala
  - [x] `.deb` em `overlay/packages.chroot/` com
        `Conflicts`/`Replaces`/`Provides: gnome-calculator`
  - [x] Atalho do Cinnamon apontando para `roseus-calculator`
  - [x] CI falha se o app não estiver no manifesto da imagem
  - [x] Verificado no manifesto de `v0.1.1`: `roseus-calculator 51.1.0`
        presente, `gnome-calculator` ausente

## 0.2.0 — Repositório e metapacotes

- [ ] Repositório APT próprio (assinado) para os pacotes Roseus
- [ ] Metapacotes `roseus-desktop`, `roseus-dev`, `roseus-installer`
- [ ] Migrar listas de pacotes para dependências dos metapacotes
- [ ] Release automatizada com zsync e checksums no CI
- [ ] Página de download e notas de release

## 0.3.0 — Experiência de primeiro boot

- [ ] Aplicativo `roseus-welcome` (boas-vindas, drivers, atalhos)
- [ ] Tema Cinnamon e ícones próprios
- [ ] Slideshow do instalador com capturas reais
- [ ] Integração com Flatpak e loja de aplicativos
- [ ] Documentação de Secure Boot e MOK

## 0.4.0 — Outras arquiteturas

- [ ] Build arm64 (ISO e imagens para SBC)
- [ ] Pipeline de CI multi-arquitetura
- [ ] Testes automatizados de boot em QEMU headless

## 1.0.0

- [ ] Matriz de QA em hardware real (Intel, AMD, NVIDIA, Wi-Fi)
- [ ] Upgrade path entre releases
- [ ] Traduções do instalador e do welcome
- [ ] Site, fórum e política de suporte
- [ ] Repositório de pacotes com builds reprodutíveis

## Fora de escopo por enquanto

- Fork de pacotes do Debian sem necessidade
- Suporte a arquiteturas sem pipeline de teste
- Instalador próprio fora do Calamares
