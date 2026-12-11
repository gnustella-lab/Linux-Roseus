# Migração dos utilitários para Rust

O que a distro usa hoje, o que dá para trocar por software Rust já existente,
o que exigiria escrita própria, e o que **não** vale a pena. Cada linha tem o
motivo, não só o veredito.

Última revisão: 0.3.3 (2026-12-08).

## Contexto: por que não reescrevemos coreutils

A ideia de "tudo em Rust" tropeça no mesmo lugar: o pacote existe, mas a versão
que o **trixie** tem é velha.

| Versão | Onde | Estado |
|---|---|---|
| `rust-coreutils` **0.0.30-2** | trixie (stable) | 2024; **45 CVEs abertos** no tracker do Debian |
| `rust-coreutils` **0.13.0-1** | testing (forky) | CVEs corrigidos |

Entre os 45 abertos na 0.0.30:

- **CVE-2026-35349** — `rm --preserve-root` é checado por string de caminho, não
  por inode. Um symlink apontando para `/` escapa da proteção e `rm -rf` apaga o
  sistema.
- **CVE-2026-35355** — TOCTOU em `install`: entre o unlink e a criação, um
  atacante troca o caminho por um symlink e redireciona escrita privilegiada.
- **CVE-2026-35352** — TOCTOU em `mkfifo` com chmod por caminho.
- **CVE-2026-35368** — escape de chroot via carregamento de módulo NSS.

O Ubuntu 25.10 trouxe uutils como padrão, mas no **26.04 LTS manteve `cp`, `mv`
e `rm` em GNU** por causa de oito TOCTOU ainda abertos, com plano de 100% só no
26.10. Trocar no trixie com a 0.0.30 seria entregar aos usuários exatamente o que
o Ubuntu considerou inseguro.

**Veredito: coreutils fica em GNU até o trixie (ou um backport) trazer 0.13+.**

Se a decisão mudar, o caminho correto é backportar a 0.13.0 do forky — trabalho
de empacotamento, que é onde o projeto já tem prática — e **manter `rm`, `cp` e
`mv` em GNU** mesmo assim.

## Inventário

### 1. Já existe em Rust maduro — só instalar

| Hoje | Substituto | Nota |
|---|---|---|
| `gnome-terminal` (C, VTE) | **Ptyxis** (Rust, GTK4, GNOME) | Terminal padrão do GNOME 48. Precisa entrar no `xdg-terminal-exec`. |
| | ou **WezTerm** / **Rio** | GPU, configuráveis; pesam mais e trazem identidade própria, não a da distro. |

Substituir o terminal é a troca de maior impacto visual e a de menor risco:
Ptyxis é mantido dentro do próprio GNOME e usa VTE, então integração e
compatibilidade de terminal são as mesmas.

### 2. Não existe substituto Rust maduro — escrita própria necessária

| Hoje | Complexidade | Observação |
|---|---|---|
| `gnome-system-monitor` | **feito: `roseus-monitor`** | 0.3.4. `sysinfo` + GTK4: tela de recursos completa (CPU por núcleo, memória e swap, rede, discos) e lista de processos com busca e encerrar. |
| `baobab` (uso de disco) | **feito: `roseus-disk`** | 0.3.3. Varredura em thread com cancelamento, dedupe de hardlink (bate com `du -sb`). Sem treemap: lista ordenada por tamanho. |
| `file-roller` (arquivos) | alta | Formatos, senhas, arrastar-e-soltar, integração com Nemo. Não é um fim de semana. |
| `gufw` (firewall) | baixa | É uma GUI sobre `ufw`; o custo é o polkit, não a lógica. |
| `blueman` (bluetooth) | média | Depende de D-Bus do BlueZ; reescrever a GUI é possível, o daemon não. |

### 3. Não vale reescrever

| Hoje | Por quê |
|---|---|
| `evince` (PDF) | Renderização é Poppler (C). Uma GUI Rust não elimina a dependência C; some só a parte visível. |
| `eog` (imagens) | Mesmo caso: gdk-pixbuf e librsvg fazem o trabalho. |
| `simple-scan` | Fala SANE, que é C. |
| `gparted` | Particionamento é `libparted`; a GUI é a parte fácil e a perigosa é a C. |
| `synaptic` | GUI sobre libapt. O valor está no APT, não na janela. |
| `timeshift` | Usa `rsync`/`btrfs`; a GUI é fina. |
| `xdg-utils`, `x11-xserver-utils` | Scripts shell pequenos; reescrever ganha nada. |

Regra geral: **reescrever a GUI de um app cujo trabalho real é feito por uma
biblioteca C não torna a distro "Rust"** — só muda a camada que ninguém tinha
problema.

### 4. Candidatos para as próximas versões

Em ordem de valor por esforço:

1. **Ptyxis** como terminal padrão (troca de pacote, não escrita).
2. **`roseus-firewall`** — GUI sobre `ufw`, com polkit. Alto valor para quem sai
   do Mint esperando o `gufw`.
3. **Treemap no `roseus-disk`** — a lista ordenada responde "qual pasta está
   grande"; o treemap responde "onde dentro dela". É incremento, não reescrita.
4. **Backport do `rust-coreutils` 0.13** — só depois de auditoria, e com
   `rm`/`cp`/`mv` ainda em GNU.

## Dívida conhecida: o calculator carrega código de outra versão

**Estado em 0.3.4, sem rodeio:** o `.deb` publicado é rotulado `1:0.3.4` e
contém o binário **0.3.3**. O binário em si é válido para o trixie (exige no
máximo `GLIBC_2.39`, e o trixie tem 2.41) — o errado é o rótulo, não o código.

Como aconteceu: o `mkdeb.py` empacota o que estiver em `target/release/` **sem
verificar se o `cargo build` deu certo**. O build falhou (SDK do Flatpak
atualizado para glibc 2.43) e o script carimbou a versão nova num binário
velho. O CI só olhava o `control`.

Agora o `.deb` carrega `usr/share/roseus-calculator/version` com a versão que o
app **realmente** compilou, e o `verify.sh` compara com o `VERSION`. Enquanto o
binário não for recompilado, o verify fica **vermelho de propósito** com:

```
FALHA calc: o app dentro do .deb declara 0.3.3, VERSION em 0.3.4
```

Não dá para ler a versão do ELF: o app compila com `strip = true` e o linker
descarta a string de `env!("CARGO_PKG_VERSION")`. É por isso que existe um
arquivo separado.

## Dívida conhecida: o calculator não compila no CI

O `roseus-calculator` depende de `gtk4 0.11` e `libadwaita 0.9`, que exigem
**rustc 1.92**. O trixie tem **1.85.1**. Consequência prática: o calculator não
é compilado no workflow — o `.deb` versionado em `overlay/packages.chroot/` é a
fonte, e o CI só confere que ele existe e casa com o `VERSION`.

Os outros três apps (`welcome`, `monitor`, `disk`) compilam normalmente no CI
porque usam `gtk4 0.10.3`, cujo piso é 1.85.

Saídas, quando valer a pena:

1. **Migrar o app para `gtk4 0.10`** — rebaixar ~15 crates e ajustar a API.
   Trabalho no repo do calculator, não neste.
2. **Compilar num container com Rust recente** — um step separado usando
   `rust:1.92` e um sysroot trixie. Funciona, mas cria duas cadeias de build.
3. **Esperar o trixie** — o Rust do stable sobe a cada release do Debian.

Até lá, todo bump de versão exige reconstruir o `.deb` do calculator à mão num
host com rustc ≥ 1.92, e `scripts/build-calculator-deb.sh` sincroniza a versão
do `Cargo.toml` do app com o `VERSION` antes de empacotar.

## Como este documento é verificado

O `roseus-monitor` tem quatro checagens no `verify.sh`, incluindo uma que falha
se o metapacote voltar a puxar o `gnome-system-monitor`. O inventário acima não
é verificado automaticamente: ele envelhece, e a data no topo diz quando foi
revisado. Antes de agir sobre uma linha, confira a versão no tracker do Debian.
