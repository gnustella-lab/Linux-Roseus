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

if [ ! -f "$ROOT/overlay/includes.chroot/usr/share/calamares/branding/roseus/logo.png" ]; then
	python3 scripts/gen-assets.py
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

printf 'ISO: %s\nSHA256: %s\n' "$OUT" "${OUT}.sha256"
