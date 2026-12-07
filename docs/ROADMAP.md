# Roadmap

## 0.1.2 — Rosalia (atual)

- [x] Troca do cliente de email padrão: Thunderbird sai, Flectar Mail (Rust,
      Slint, Blitz, sem WebView) entra via `.deb` em `overlay/packages.chroot/`
- [x] `x-scheme-handler/mailto` aponta para o Flectar em `/etc/xdg/mimeapps.list`
- [x] Calendário do Cinnamon deixa de apontar para `evolution -c calendar`
      (binário inexistente na imagem) e passa a abrir o Flectar
- [x] Ordem de precedência por Rust declarada no README como proposta da distro
- [x] Corrigido: `message/rfc822` e `text/calendar` não são declarados para o
      Flectar, que ignora caminhos na linha de comando e não importa `.ics`
      avulso — declarar faria o menu "Abrir com" prometer o que não funciona
- [x] CI falha se o Flectar faltar na imagem ou se o Thunderbird voltar

## 0.1.1 — Rosalia

- [x] Estrutura de build com live-build e overlay versionado
- [x] Base Debian trixie, amd64, ISO híbrida BIOS/UEFI
- [x] Cinnamon + LightDM com identidade Roseus
- [x] Calamares com branding, LUKS, LVM e btrfs
- [x] Toolchain de desenvolvimento e firmware não-livre
- [x] Build em container e workflow de CI
- [x] Primeiro ISO publicado — [v0.1.0](https://github.com/gnustella-lab/Linux-Roseus/releases/tag/v0.1.0),
      com o ISO dividido em partes e o `.sha256` nos assets
- [x] ISO da v0.1.1 nos assets da [release](https://github.com/gnustella-lab/Linux-Roseus/releases/tag/v0.1.1) —
      2 partes (3,4 GiB), `join.sh`, `COMO-JUNTAR.txt` e `.sha256`
- [ ] Matriz de teste completa (boot automatizado em QEMU — ver 0.4.0)
- [x] Roseus Calculator integrado e publicado na imagem
  - [x] App GTK4/libadwaita reescrito em Rust, sem código Vala
  - [x] `.deb` em `overlay/packages.chroot/` com
        `Conflicts`/`Replaces`/`Provides: gnome-calculator`
  - [x] Atalho do Cinnamon apontando para `roseus-calculator`
  - [x] CI falha se o app não estiver no manifesto da imagem
  - [x] Verificado no manifesto de `v0.1.1`: `roseus-calculator 51.1.0`
        presente, `gnome-calculator` ausente

## 0.2.0 — Repositório e metapacotes (atual)

- [x] Repositório APT próprio (assinado) para os pacotes Roseus
  - [x] Gerado por `reprepro` em `docs/apt/`, servido pelo Pages em
        `https://roseus.stella404.tech/apt`
  - [x] Chave offline ed25519 (`59059ED0…`); privada fora do git
  - [x] by-hash e `Valid-Until` via hook (o reprepro não emite os dois)
  - [x] `scripts/repo-publish.sh` valida com o apt num sandbox sem root
- [x] Metapacotes `roseus-desktop`, `roseus-dev`, `roseus-installer`
  - [x] Gerados por `scripts/build-metapackages.sh`, determinísticos
  - [x] `calamares`/`live-*` em `Recommends`: em `Depends` o `try_remove` do
        Calamares cascatearia e o `autoremove` purgaria kernel e GRUB
- [x] Migrar listas de pacotes para dependências dos metapacotes
- [ ] Release automatizada com zsync e checksums no CI
  - [x] `.zsync` por parte, gerado no workflow; `paths-ignore` no repo
  - [x] Publicação do repo **manual por decisão** (chave privada não vai ao
        CI); documentado em `docs/ARCHITECTURE.md`
  - [x] Limitação documentada: o `zsync` 0.6.2 do trixie não linka TLS e o
        GitHub só serve HTTPS, então o `.zsync` só serve a clientes com TLS
- [ ] Página de download e notas de release
  - [x] Seção de download corrigida (tamanho e hash da 0.1.2, etapa de zsync)
  - [ ] Ordem de instalação do repo e política de retenção na página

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

## Problemas conhecidos

### A v0.1.1 foi tagueada antes de a release existir — corrigido

O passo "Publicar release" só fazia upload dos assets; não criava a release.
Quando a tag `v0.1.1` rodou pela primeira vez, `gh release view v0.1.1` falhou, o
`||` engoliu o erro, e o job terminou verde com a mensagem
`sem release v0.1.1; envie o asset e crie a release depois` — deixando a release
com zero assets e o ISO apenas como artefato de CI.

Três causas, todas corrigidas no workflow:

- o passo não criava a release — agora usa `gh release create --verify-tag`
  quando ela não existe;
- o container não instalava o `gh` — agora está na lista de dependências
  (`gh` 2.46.0-3 existe no trixie);
- o `GITHUB_TOKEN` só tinha `Contents: read` — o job agora declara
  `permissions: contents: write`.

O passo também passou a falhar em vez de avisar: recusa tag que não casa com
`VERSION`, exige o `.sha256`, e ao final lê os assets publicados e sai com erro
se a parte 00 ou o checksum não estiverem na release.

A tag `v0.1.1` foi movida para o commit com o workflow corrigido e o run
47583990027 republicou tudo. A release tem agora 5 assets.

### O `join.sh` da 0.1.1 não validava o checksum — corrigido

Encontrado ao testar a release baixando e rodando o próprio `join.sh`. Ele
juntava as partes como `roseus-merged.iso`, mas o `.sha256` referencia
`roseus-0.1.1-amd64.iso`, então o `sha256sum -c` final falhava sempre com
`Arquivo ou diretório inexistente` — quem baixasse e seguisse as instruções
recebia um erro de verificação sem ter feito nada errado.

Agora o `join.sh` lê o nome do ISO de dentro do `.sha256` e junta com esse nome.
O `COMO-JUNTAR.txt` passou a recomendar o `join.sh` e a listar as partes reais,
em vez de um `roseus.iso` genérico.

Verificado de ponta a ponta: baixadas as duas partes (3,4 GiB) da release
republicada (run 47591295376), `sh join.sh` devolveu `SUCESSO` exit 0, o arquivo
saiu como `ISO 9660 ... 'ROSEUS_0_1_1' (bootable)` e o manifesto
`live/filesystem.packages` traz `roseus-calculator 51.1.0` com zero ocorrências
de `gnome-calculator`.

### A release v0.1.1 estava em rascunho — corrigido

`isDraft=true` e `publishedAt` zerado desde a criação. Os assets subiam e o job
ficava verde, mas a página da release só abria para quem estava logado como
dono: um visitante anônimo recebia 404 e não baixava nada. "Publicar release"
publicava os arquivos, não a release.

O passo agora desmarca o rascunho (`gh release edit --draft=false --latest`)
quando encontra `isDraft=true`, e a verificação final exige `isDraft=false` —
rascunho não passa mais. A v0.1.1 foi publicada manualmente e a API responde
200 sem autenticação.

### Pendente: matriz de teste

O ISO nunca foi bootado. Toda a verificação acima é estática — arquivo, vírgula
de boot, manifesto de pacotes, checksums. Nenhum teste de instalação ou de
primeiro boot em hardware ou QEMU foi feito.
