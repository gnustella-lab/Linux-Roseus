#!/usr/bin/env bash
# Baixa o .deb do Flectar Mail (cliente de email em Rust) e o coloca em
# overlay/packages.chroot/, de onde o live-build o instala no chroot da imagem.
#
# O pacote é versionado como binário dentro do repositório (como o .deb do Roseus
# Calculator), então o build e o CI não dependem de rede para ele. Este script
# existe para trocar de versão: rode-o, revise o diff e commite o .deb novo.
#
# Duas origens, com nomes de arquivo diferentes:
#
#   release  asset oficial da release do projeto (flectar/mail). Versão Debian
#            sem revisão, ex.: flectar-mail_0.1.0.beta.1_amd64.deb.
#   artifact .deb produzido pelo CI do fork da Roseus (native-platforms.yml).
#            O empacotador usa `~` para pré-release, ex.:
#            flectar-mail_0.1.0~beta.1_amd64.deb. É a origem a usar quando o
#            pacote precisa de uma correção que ainda não foi publicada.
#
#   ./scripts/fetch-flectar-mail.sh
#   FLECTAR_VERSION=v0.1.0-beta.1 ./scripts/fetch-flectar-mail.sh
#   FLECTAR_SOURCE=artifact FLECTAR_RUN=47703954669 ./scripts/fetch-flectar-mail.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

REPO="${FLECTAR_REPO:-flectar/mail}"
SOURCE="${FLECTAR_SOURCE:-release}"
DEST="$ROOT/overlay/packages.chroot"

mkdir -p "$DEST"

if [ "$SOURCE" = "artifact" ]; then
	RUN="${FLECTAR_RUN:?defina FLECTAR_RUN com o id do run do GitHub Actions}"
	ARTIFACT="${FLECTAR_ARTIFACT:-flectar-mail-linux-x64}"
	echo "==> baixando o artefato ${ARTIFACT} do run ${RUN} de ${REPO}"
	tmp="$(mktemp -d)"
	trap 'rm -rf "$tmp"' EXIT
	gh run download "$RUN" --repo "$REPO" -n "$ARTIFACT" --dir "$tmp"
	deb="$(find "$tmp" -name 'flectar-mail_*_amd64.deb' -print -quit)"
	test -n "$deb" || {
		echo "erro: nenhum flectar-mail_*_amd64.deb no artefato ${ARTIFACT}" >&2
		exit 1
	}
	# O artefato vem em subdiretórios (deb/, appimage/). Copia para a raiz do
	# tmp para que o resto do script trate as duas origens igualmente.
	mv -f "$deb" "$tmp/"
	deb="$(basename "$deb")"
else
	RELEASE="${FLECTAR_VERSION:-v0.1.0-beta.1}"
	# Deriva a versão dpkg a partir da tag: v0.1.0-beta.1 -> 0.1.0.beta.1
	VERSION="$(printf '%s' "${RELEASE#v}" | tr '-' '.')"
	deb="flectar-mail_${VERSION}_amd64.deb"
	echo "==> baixando ${deb} da release ${RELEASE} de ${REPO}"
	tmp="$(mktemp -d)"
	trap 'rm -rf "$tmp"' EXIT
	gh release download "$RELEASE" --repo "$REPO" \
		--pattern "${deb}" --pattern "SHA256SUMS" --dir "$tmp"

	echo "==> conferindo o checksum contra o SHA256SUMS da release"
	(
		cd "$tmp"
		grep " ${deb}\$" SHA256SUMS > expected.txt
		test -s expected.txt || {
			echo "erro: ${deb} nao esta listado no SHA256SUMS da release" >&2
			exit 1
		}
		sha256sum -c expected.txt
	)
fi

# Não sobrescreve um .deb que já esteja ali com a mesma versão dpkg, mas sempre
# remove os de outras versões: o live-build publica todos como um repositório
# local e duas versões do mesmo pacote confundem o apt.
rm -f "$DEST"/flectar-mail_*.deb
cp "$tmp/$deb" "$DEST/$deb"

echo
echo "pacote pronto em $DEST:"
ls -1 "$DEST"/flectar-mail_*.deb
echo "checksum: $(sha256sum "$DEST/$deb" | cut -d' ' -f1)"
