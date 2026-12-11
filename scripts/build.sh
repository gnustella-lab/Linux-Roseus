#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(cat VERSION)"
OUT="$ROOT/dist/roseus-${VERSION}-amd64.iso"

if ! command -v lb >/dev/null 2>&1; then
	echo "erro: live-build (lb) nao encontrado." >&2
	echo "use scripts/docker-build.sh ou rode em um Debian trixie com live-build." >&2
	exit 1
fi

if [ "$(id -u)" -ne 0 ]; then
	echo "erro: lb build precisa de root." >&2
	echo "rode: make assets && sudo ./scripts/build.sh" >&2
	exit 1
fi

# O overlay inclui PNGs de builds anteriores. Sempre renderizar as fontes
# atuais antes de auto/config copiar os fundos, a marca e os splashes.
python3 scripts/gen-assets.py

# Os metapacotes são gerados, não versionados (ver resources/metapackages/).
# auto/config copia overlay/packages.chroot para config/ antes do lb build, então
# eles precisam existir aqui. O script é determinístico e não usa rede: rodar
# sempre custa milissegundos e evita um build com metapacote velho.
./scripts/build-metapackages.sh

# O .deb do roseus-welcome tambem tem de existir antes do auto/config: o
# metapacote roseus-desktop depende dele e o live-build publica
# overlay/packages.chroot como repositorio local no mesmo passo em que instala o
# metapacote. Sem isto a imagem sai sem o app de boas-vindas.
#
# Diferente dos metapacotes, compilar Rust leva minutos: so roda quando o .deb
# esta ausente ou mais velho que a fonte em resources/welcome/. A comparacao e
# por mtime do arquivo mais novo da arvore, sem hash -- suficiente para o caso
# "editei o fonte e rodei de novo" e barato o bastante para rodar sempre.
#
# Falha aqui e fatal de proposito: sem o .deb o apt do chroot nao resolve
# roseus-welcome e o lb build para (ou, pior, sai com a imagem sem o app).
WELCOME_DEB="$ROOT/overlay/packages.chroot/roseus-welcome_${VERSION}_amd64.deb"
WELCOME_SRC="$ROOT/resources/welcome"
needs_welcome=1
if [ -f "$WELCOME_DEB" ]; then
	needs_welcome=0
	if [ -d "$WELCOME_SRC" ]; then
		newest_src="$(find "$WELCOME_SRC" \
			\( -name target -o -name .git \) -prune -o \
			-type f -newer "$WELCOME_DEB" -print -quit)"
		if [ -n "$newest_src" ]; then
			needs_welcome=1
			echo "welcome: $newest_src e mais novo que o .deb"
		fi
	fi
else
	echo "welcome: .deb ausente ($WELCOME_DEB)"
fi
if [ "$needs_welcome" -eq 1 ]; then
	if [ ! -x "$ROOT/scripts/build-welcome-deb.sh" ]; then
		echo "erro: scripts/build-welcome-deb.sh nao existe ou nao e executavel." >&2
		echo "ele gera $WELCOME_DEB, de que o metapacote roseus-desktop depende." >&2
		echo "sem esse .deb a imagem sai sem o roseus-welcome." >&2
		exit 1
	fi
	echo "==> gerando o .deb do roseus-welcome"
	if ! "$ROOT/scripts/build-welcome-deb.sh"; then
		echo "erro: scripts/build-welcome-deb.sh falhou." >&2
		echo "o roseus-welcome e o app de primeiro boot; a imagem nao pode sair sem ele." >&2
		exit 1
	fi
	if [ ! -f "$WELCOME_DEB" ]; then
		echo "erro: o script do welcome terminou mas $WELCOME_DEB nao existe." >&2
		echo "confira o nome/versao que scripts/build-welcome-deb.sh grava." >&2
		exit 1
	fi
fi

# O .deb do roseus-monitor segue o mesmo caminho e a mesma regra do welcome:
# o metapacote roseus-desktop depende dele (no lugar do gnome-system-monitor) e
# o live-build publica overlay/packages.chroot como repositorio local no mesmo
# passo em que instala o metapacote. Sem isto a imagem sai sem monitor de
# sistema — e com a janela do gnome-system-monitor, que foi removido.
#
# Compilar Rust leva minutos: so roda quando o .deb esta ausente ou mais velho
# que a fonte em resources/monitor/ (target/ e .git ficam de fora da comparacao).
#
# Falha aqui e fatal de proposito: sem o .deb o apt do chroot nao resolve
# roseus-monitor e o lb build para (ou, pior, sai com a imagem sem o app).
MONITOR_DEB="$ROOT/overlay/packages.chroot/roseus-monitor_${VERSION}_amd64.deb"
MONITOR_SRC="$ROOT/resources/monitor"
needs_monitor=1
if [ -f "$MONITOR_DEB" ]; then
	needs_monitor=0
	if [ -d "$MONITOR_SRC" ]; then
		newest_src="$(find "$MONITOR_SRC" \
			\( -name target -o -name .git \) -prune -o \
			-type f -newer "$MONITOR_DEB" -print -quit)"
		if [ -n "$newest_src" ]; then
			needs_monitor=1
			echo "monitor: $newest_src e mais novo que o .deb"
		fi
	fi
else
	echo "monitor: .deb ausente ($MONITOR_DEB)"
fi
if [ "$needs_monitor" -eq 1 ]; then
	if [ ! -x "$ROOT/scripts/build-monitor-deb.sh" ]; then
		echo "erro: scripts/build-monitor-deb.sh nao existe ou nao e executavel." >&2
		echo "ele gera $MONITOR_DEB, de que o metapacote roseus-desktop depende." >&2
		echo "sem esse .deb a imagem sai sem o roseus-monitor." >&2
		exit 1
	fi
	echo "==> gerando o .deb do roseus-monitor"
	if ! "$ROOT/scripts/build-monitor-deb.sh"; then
		echo "erro: scripts/build-monitor-deb.sh falhou." >&2
		echo "o roseus-monitor substitui o gnome-system-monitor; a imagem nao pode sair sem ele." >&2
		exit 1
	fi
	if [ ! -f "$MONITOR_DEB" ]; then
		echo "erro: o script do monitor terminou mas $MONITOR_DEB nao existe." >&2
		echo "confira o nome/versao que scripts/build-monitor-deb.sh grava." >&2
		exit 1
	fi
fi

./auto/config
lb build

shopt -s nullglob
isos=("$ROOT"/*.iso)
if [ ${#isos[@]} -eq 0 ]; then
	echo "erro: nenhum ISO foi gerado." >&2
	exit 1
fi
if [ ${#isos[@]} -gt 1 ]; then
	echo "erro: mais de um ISO encontrado em $ROOT:" >&2
	printf '  %s\n' "${isos[@]}" >&2
	exit 1
fi

mkdir -p "$ROOT/dist"
mv -f "${isos[0]}" "$OUT"
rm -f "$ROOT"/*.contents "$ROOT"/*.files "$ROOT"/*.packages "$ROOT"/*.log

(
	cd "$ROOT/dist"
	sha256sum "$(basename "$OUT")" > "$(basename "$OUT").sha256"
)

# O .zsync permite que quem ja tem uma versao anterior baixe so os blocos que
# mudaram. E opcional: sem zsyncmake o build segue, so avisa.
#
# Um .zsync cobre UM arquivo inteiro. O ISO inteiro so e util para quem
# espelha o arquivo completo; como a release publica o ISO em partes de
# 1800M, o .zsync que o usuario final aproveita e o de cada parte — esse e
# gerado no workflow, depois do split, com scripts/make-zsync.sh.
# ROSEUS_ZSYNC_URL_BASE define o prefixo das URLs gravadas no .zsync.
# Nada disso pode derrubar o build: make-zsync.sh sempre sai com 0.
zsync_args=()
if [ -n "${ROSEUS_ZSYNC_URL_BASE:-}" ]; then
	zsync_args=(--url-base "$ROSEUS_ZSYNC_URL_BASE")
elif [ -n "${ROSEUS_ZSYNC_URL:-}" ]; then
	zsync_args=("$ROSEUS_ZSYNC_URL")
fi
"$ROOT/scripts/make-zsync.sh" ${zsync_args[@]+"${zsync_args[@]}"} "$OUT" || true

printf 'ISO: %s\nSHA256: %s\n' "$OUT" "${OUT}.sha256"
if [ -f "${OUT}.zsync" ]; then
	printf 'ZSYNC: %s\n' "${OUT}.zsync"
fi

