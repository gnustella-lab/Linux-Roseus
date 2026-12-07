#!/bin/sh
# Hook de assinatura do reprepro (SignWith: !).
#
# O reprepro chama:  sign.sh <Release.new> <InRelease.new> <Release.gpg.new>
# e renomeia os tres para os nomes finais depois que este script sai 0.
#
# Antes de assinar, acrescenta dois campos que o reprepro nao emite:
#
#   Acquire-By-Hash: yes  -- o Pages serve max-age=600; sem by-hash um cliente
#                            com InRelease em cache busca Packages novo e o apt
#                            recusa com "Hash Sum incorreto" (exit 100).
#   Valid-Until           -- sem ele um InRelease vazado vale para sempre.
#
# LC_ALL=C e obrigatorio: com locale pt_BR o campo sai "seg, 21 dez 2026" e o
# apt recusa o repositorio inteiro com "fornece apenas informacoes fracas de
# seguranca".
set -eu
export LC_ALL=C

REL="$1"
INR="$2"
DET="$3"
DIST="$(dirname "$REL")"

: "${ROSEUS_SIGN_KEY:?defina ROSEUS_SIGN_KEY com a fingerprint da chave}"

# Idempotente: se o reprepro reexportar sem mudanca, nao duplica os campos.
if ! grep -q '^Acquire-By-Hash:' "$REL"; then
	printf 'Acquire-By-Hash: yes\n' >>"$REL"
fi
if ! grep -q '^Valid-Until:' "$REL"; then
	printf 'Valid-Until: %s\n' \
		"$(date -u -d '+14 days' '+%a, %d %b %Y %H:%M:%S UTC')" >>"$REL"
fi

# by-hash: copia cada indice para <dir>/by-hash/<ALG>/<hash>. O reprepro nao
# apaga o que nao gerencia, entao a poda por idade e responsabilidade daqui.
# O arquivo recebido ainda se chama Packages.new (o rename vem depois), e e
# dele que o hash tem de sair.
awk '/^SHA256:/{f=1;next} /^[A-Za-z]/{f=0} f && NF>=3 {print $3}' "$REL" |
while read -r rel; do
	[ -n "$rel" ] || continue
	src="$DIST/${rel}.new"
	[ -f "$src" ] || src="$DIST/$rel"
	if [ ! -f "$src" ]; then
		printf 'by-hash: sem %s\n' "$rel" >&2
		continue
	fi
	for alg in SHA256 SHA512; do
		case $alg in
		SHA256) h=$(sha256sum "$src" | cut -d' ' -f1) ;;
		SHA512) h=$(sha512sum "$src" | cut -d' ' -f1) ;;
		esac
		dir="$DIST/$(dirname "$rel")/by-hash/$alg"
		mkdir -p "$dir"
		cp -f "$src" "$dir/$h"
	done
done

# Poda: by-hash so precisa cobrir a janela de cache do Pages (600 s). 24 h de
# folga evita crescer sem limite.
find "$DIST" -type f -path '*/by-hash/*' -mmin +1440 -delete 2>/dev/null || true

gpg --batch --yes --local-user "$ROSEUS_SIGN_KEY" --clearsign -o "$INR" "$REL"
gpg --batch --yes --local-user "$ROSEUS_SIGN_KEY" -abs -o "$DET" "$REL"
