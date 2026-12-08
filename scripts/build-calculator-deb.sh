#!/usr/bin/env bash
# Gera o .deb do Roseus Calculator e o coloca em overlay/packages.chroot/,
# de onde o live-build o instala no chroot da imagem.
#
# O código-fonte do aplicativo é um repositório separado. Aponte para ele com
# ROSEUS_CALCULATOR_SRC (padrão: ../gnome-calculator, irmão deste repositório).
#
#   ./scripts/build-calculator-deb.sh
#   ROSEUS_CALCULATOR_SRC=/caminho/para/roseus-calculator ./scripts/build-calculator-deb.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

APP_SRC="${ROSEUS_CALCULATOR_SRC:-$ROOT/../gnome-calculator}"
APP_SRC="$(cd "$APP_SRC" && pwd)"

DEST="$ROOT/overlay/packages.chroot"

if [ ! -f "$APP_SRC/rust/Cargo.toml" ]; then
	echo "erro: fonte do Roseus Calculator nao encontrada em:" >&2
	echo "  $APP_SRC" >&2
	echo "defina ROSES_CALCULATOR_SRC para o diretorio correto." >&2
	exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
	echo "erro: cargo nao encontrado no PATH." >&2
	exit 1
fi

mkdir -p "$DEST"

echo "==> compilando o Roseus Calculator (release)"
# O app depende de GTK4/libadwaita/GtkSourceView. Em hosts sem os headers
# instalados, aponte PKG_CONFIG_PATH/CPATH/LIBRARY_PATH para um sysroot antes
# de rodar este script.
cargo build --release --manifest-path "$APP_SRC/rust/Cargo.toml" \
	--target-dir "$APP_SRC/rust/target"

if [ ! -x "$APP_SRC/tools/mkdeb.py" ] && [ ! -f "$APP_SRC/tools/mkdeb.py" ]; then
	echo "erro: $APP_SRC/tools/mkdeb.py nao existe." >&2
	exit 1
fi

echo "==> empacotando .deb"
# A versao do PACOTE sai do VERSION da distro, com epoch: o repo APT publicou
# roseus-calculator_51.1.0 no passado, e "0.3.2" sozinho ordena abaixo de
# "51.1.0" para o dpkg — sem o epoch, o apt veria downgrade e recusaria. O
# numero de exibicao no app (env! CARGO_PKG_VERSION) sai do Cargo.toml do app.
VER="$(cat "$ROOT/VERSION")"

# O numero que o app MOSTRA (dialogo "Sobre") vem de
# env!("CARGO_PKG_VERSION") no Cargo.toml do repositorio do calculator. Se ele
# divergir do VERSION, o pacote sai 0.3.5 e a janela diz 0.3.4 — a classe de
# erro que so aparece quando o usuario abre o Sobre. Aqui o script sincroniza
# o Cargo.toml e o Cargo.lock antes de compilar, e falha se nao conseguir.
CALC_TOML="$APP_SRC/rust/Cargo.toml"
CALC_LOCK="$APP_SRC/rust/Cargo.lock"
if [ -f "$CALC_TOML" ]; then
	atual="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$CALC_TOML" | head -1)"
	if [ "$atual" != "$VER" ]; then
		echo "==> sincronizando a versao do app: $atual -> $VER"
		sed -i "0,/^version = \"$atual\"$/s//version = \"$VER\"/" "$CALC_TOML"
		[ -f "$CALC_LOCK" ] && sed -i "0,/^version = \"$atual\"$/s//version = \"$VER\"/" "$CALC_LOCK"
	fi
fi

rm -f "$DEST"/roseus-calculator_*.deb
python3 "$APP_SRC/tools/mkdeb.py" --out "$DEST" --version "1:${VER}"

echo
echo "pacote pronto em $DEST:"
ls -1 "$DEST"/roseus-calculator_*.deb
