#!/usr/bin/env bash
# Gera e assina o repositorio APT da Roseus Linux em docs/apt/, que o GitHub
# Pages publica em https://roseus.stella404.tech/apt.
#
# Requer (uma vez):
#   export GNUPGHOME="$HOME/.gnupg-roseus-archive"
#   export ROSEUS_SIGN_KEY=<fingerprint>
#
#   ./scripts/repo-publish.sh              # gera, assina e valida
#   REPREPRO=/caminho/reprepro ./scripts/repo-publish.sh
#
# O que NAO e versionado: apt/db (reconstruivel a partir do pool/) e o
# docs/apt/ inteiro e versionado, porque e ele que o Pages serve.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

: "${ROSEUS_SIGN_KEY:?defina ROSEUS_SIGN_KEY com a fingerprint (veja o topo deste script)}"
: "${GNUPGHOME:?defina GNUPGHOME apontando para o chaveiro do repositorio}"
export GNUPGHOME LC_ALL=C

BASE="$ROOT/apt"
OUT="$ROOT/docs/apt"
REPREPRO="${REPREPRO:-reprepro}"

if ! command -v "$REPREPRO" >/dev/null 2>&1; then
	printf 'erro: %s nao encontrado.\n' "$REPREPRO" >&2
	printf '  Debian trixie: sudo apt install reprepro\n' >&2
	printf '  Ou aponte REPREPRO para um binario extraido.\n' >&2
	exit 1
fi

# O reprepro resolve o comando de SignWith: a partir do cwd do processo, que
# difere entre `includedeb` e `export`, e o parser dele NAO aceita espacos no
# caminho (este repositorio fica em "Area de trabalho"). Por isso o hook e
# exposto por um caminho sem espacos em /tmp, apontando para o real. O template
# versionado e apt/conf/distributions.in; o gerado em apt/conf/distributions
# (ignorado pelo git) recebe esse caminho.
HOOK_LINK="${TMPDIR:-/tmp}/roseus-sign-hook.sh"
cat >"$HOOK_LINK" <<EOF
#!/bin/sh
exec "$ROOT/apt/hooks/sign.sh" "\$@"
EOF
chmod 755 "$HOOK_LINK"
rm -rf "$BASE/conf/estoque"
sed "s|@ROSEUS_SIGN_HOOK@|$HOOK_LINK|" \
	"$BASE/conf/distributions.in" >"$BASE/conf/distributions"

mkdir -p "$BASE/db" "$OUT"

# Publica todo o diretorio: roseus-desktop depende de roseus-calculator e
# flectar-mail, entao um subconjunto deixaria a instalacao irresolvivel.
shopt -s nullglob
debs=("$ROOT"/overlay/packages.chroot/*.deb)
if [ ${#debs[@]} -eq 0 ]; then
	printf 'erro: nenhum .deb em overlay/packages.chroot\n' >&2
	exit 1
fi

printf '==> publicando %d pacotes em %s\n' "${#debs[@]}" "$OUT"
for deb in "${debs[@]}"; do
	# includedeb e no-op quando o checksum ja esta no indice, entao rodar duas
	# vezes seguidas e seguro.
	"$REPREPRO" -b "$BASE" --outdir "$OUT" includedeb roseus "$deb"
done

# O keyring publico, que o usuario baixa e aponta no signed-by do sources.list.
gpg --export "$ROSEUS_SIGN_KEY" >"$OUT/roseus-archive-keyring.gpg"

printf '\n==> verificando a arvore assinada\n'
gpg --verify "$OUT/dists/roseus/InRelease"
printf '\nRelease:  %s bytes\n' "$(stat -c%s "$OUT/dists/roseus/Release")"
printf 'InRelease: %s bytes\n' "$(stat -c%s "$OUT/dists/roseus/InRelease")"
printf 'by-hash:   %s arquivos\n' \
	"$(find "$OUT/dists/roseus" -path '*/by-hash/*' -type f | wc -l)"

printf '\n==> pacotes no indice\n'
"$REPREPRO" -b "$BASE" list roseus

printf '\n==> campos que o hook acrescentou\n'
grep -E '^(Acquire-By-Hash|Valid-Until|Suite|Codename):' "$OUT/dists/roseus/Release"

if command -v apt-get >/dev/null 2>&1; then
	printf '\n==> teste com o apt, em sandbox (sem root)\n'
	S="$(mktemp -d)"
	trap 'rm -rf "$S"' EXIT
	mkdir -p "$S/lists/partial" "$S/etc/trusted.gpg.d" "$S/etc/sources.list.d" \
		"$S/cache/archives/partial" "$S/etc/preferences.d"
	cp "$OUT/roseus-archive-keyring.gpg" "$S/etc/trusted.gpg.d/"
	# O formato deb do sources.list nao escapa espacos no caminho, e este
	# repositorio fica em "Area de trabalho". O apt aceita %20 no file:.
	OUT_URL="$(python3 -c 'import pathlib,sys; print(pathlib.Path(sys.argv[1]).as_uri().replace(" ", "%20"))' "$OUT" 2>/dev/null || printf 'file://%s' "$OUT")"
	printf 'deb [signed-by=%s] %s roseus main\n' \
		"$S/etc/trusted.gpg.d/roseus-archive-keyring.gpg" "$OUT_URL" >"$S/etc/sources.list"
	: >"$S/status"
	apt_opts=(
		-o "Dir::Etc::sourcelist=$S/etc/sources.list"
		-o "Dir::Etc::sourceparts=$S/etc/sources.list.d"
		-o "Dir::Etc::trusted=/dev/null"
		-o "Dir::Etc::trustedparts=$S/etc/trusted.gpg.d"
		-o "Dir::State=$S" -o "Dir::Cache=$S/cache"
		-o "Dir::State::status=$S/status"
		-o "APT::Sandbox::User=root" -o "Debug::NoLocking=1"
	)
	apt-get "${apt_opts[@]}" update
	apt-cache "${apt_opts[@]}" policy roseus-desktop roseus-dev roseus-installer |
		grep -E 'roseus-(desktop|dev|installer)|Candidato|Candidate'
fi

printf '\npronto. revise com: git status docs/apt | head\n'
