# Roadmap

## 0.1.0 — Rosalia (atual)

- [x] Estrutura de build com live-build e overlay versionado
- [x] Base Debian trixie, amd64, ISO híbrida BIOS/UEFI
- [x] Cinnamon + LightDM com identidade Roseus
- [x] Calamares com branding, LUKS, LVM e btrfs
- [x] Toolchain de desenvolvimento e firmware não-livre
- [x] Build em container e workflow de CI
- [ ] Primeiro ISO publicado e matriz de teste completa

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
