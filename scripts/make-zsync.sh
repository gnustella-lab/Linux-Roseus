#!/usr/bin/env bash
#
# Gera arquivos .zsync para atualizacao incremental de ISOs e suas partes.
#
# Uso:
#   scripts/make-zsync.sh dist/roseus-0.2.0-amd64.iso
#   scripts/make-zsync.sh dist/*.iso.part*
#   scripts/make-zsync.sh dist/roseus-0.2.0-amd64.iso https://host/iso/roseus-0.2.0-amd64.iso
#   ROSEUS_ZSYNC_URL_BASE=https://host/iso scripts/make-zsync.sh dist/*.iso.part*
#
# Um .zsync aponta para UM arquivo, servido por HTTP com Range. Por isso a
# release, que publica o ISO em partes de 1800M, precisa de um .zsync por
# parte — e nao de um .zsync do ISO inteiro, que so serviria se houvesse um
# espelho servindo o arquivo completo. E por isso o workflow chama este script
# com --url-base depois do split.
#
#   ROSEUS_ZSYNC_URL_BASE  prefixo; a URL de cada arquivo vira
#                          "$base/<nome-do-arquivo>". Use quando os assets
#                          ficam todos no mesmo diretorio (uma release).
#   Segundo argumento      URL completa, so faz sentido com um unico arquivo.
#
# Sem nenhuma das duas, o .zsync fica com URL relativa ao nome do arquivo, que
# so funciona se ele for publicado no mesmo diretorio do .zsync.
#
# A URL gravada tem que ser alcancavel pelo cliente. Atencao: o zsync 0.6.2 do
# Debian trixie nao linka TLS, entao https:// nao funciona nele. As URLs de
# asset do GitHub sao https e redirecionam (302) para outro host; quem publica
# precisa saber disso antes de prometer zsync a usuarios do trixie.
#
# zsyncmake e opcional. Sem ele o script avisa e sai com 0: o .zsync e um
# extra para quem atualiza de uma versao anterior, nunca um requisito para
# gerar ou gravar o ISO. O build nao pode parar por causa disso.
set -uo pipefail

PROG="$(basename "$0")"

usage() {
	printf 'uso: %s [--url-base URL] <arquivo>...\n' "$PROG" >&2
	printf '     %s <arquivo> <url-completa>\n' "$PROG" >&2
	exit 2
}

URL_BASE="${ROSEUS_ZSYNC_URL_BASE:-}"
FULL_URL=""
files=()

while [ $# -gt 0 ]; do
	case "$1" in
		--url-base)
			[ $# -ge 2 ] || usage
			URL_BASE="$2"
			shift 2
			;;
		--url-base=*)
			URL_BASE="${1#--url-base=}"
			shift
			;;
		-h|--help)
			usage
			;;
		-*)
			printf 'erro: opcao desconhecida: %s\n' "$1" >&2
			usage
			;;
		*)
			files+=("$1")
			shift
			;;
	esac
done

# Dois argumentos com o segundo parecendo URL: o primeiro e o arquivo, o
# segundo a URL completa dele.
if [ ${#files[@]} -eq 2 ] && [[ "${files[1]}" =~ ^https?:// ]]; then
	FULL_URL="${files[1]}"
	files=("${files[0]}")
elif [ ${#files[@]} -gt 2 ] && [[ "${files[-1]}" =~ ^https?:// ]]; then
	printf 'erro: URL completa so vale para um arquivo; use --url-base para varios.\n' >&2
	exit 2
fi

# Uma URL no lugar de arquivo quase sempre e a ordem trocada dos argumentos.
for f in ${files[@]+"${files[@]}"}; do
	if [[ "$f" =~ ^https?:// ]]; then
		printf 'erro: %s parece URL, nao arquivo. A ordem e: <arquivo> [url].\n' "$f" >&2
		usage
	fi
done

[ ${#files[@]} -ge 1 ] || usage

for f in "${files[@]}"; do
	if [ ! -f "$f" ]; then
		printf 'erro: arquivo nao encontrado: %s\n' "$f" >&2
		exit 2
	fi
done

if ! command -v zsyncmake >/dev/null 2>&1; then
	printf 'aviso: zsyncmake nao encontrado; nenhum .zsync foi gerado.\n' >&2
	printf '       instale com: apt install zsync (trixie tem 0.6.2)\n' >&2
	exit 0
fi

made=0
failed=0

for f in "${files[@]}"; do
	out="${f}.zsync"
	name="$(basename "$f")"

	if [ -n "$FULL_URL" ]; then
		url="$FULL_URL"
	elif [ -n "$URL_BASE" ]; then
		url="${URL_BASE%/}/$name"
	else
		# Sem URL o zsyncmake gravaria o caminho exatamente como foi passado
		# (no build.sh, um caminho absoluto do host) — inutil para quem baixa.
		url="$name"
	fi

	# -C: o ISO ja e comprimido (squashfs); sem isso o cliente tentaria
	# recomprimir o que baixou.
	if ! zs_out=$(zsyncmake -C -o "$out" -u "$url" "$f" 2>&1); then
		# Falha do zsyncmake nao invalida o arquivo nem o .sha256.
		printf 'aviso: zsyncmake falhou em %s; seguindo sem .zsync.\n' "$name" >&2
		printf '%s\n' "$zs_out" | tail -3 >&2
		rm -f "$out"
		failed=$((failed + 1))
		continue
	fi

	# Conferir o que foi gravado: um .zsync com Length errado faria o cliente
	# baixar o arquivo errado e falhar no fim do download, nao no inicio.
	size=$(stat -c %s "$f")
	zs_length=$(sed -n 's/^Length: //p' "$out" | head -1)
	zs_url=$(sed -n 's/^URL: //p' "$out" | head -1)

	if [ "$zs_length" != "$size" ]; then
		printf 'aviso: %s declara Length %s, mas %s tem %s bytes; descartando.\n' \
			"$(basename "$out")" "${zs_length:-?}" "$name" "$size" >&2
		rm -f "$out"
		failed=$((failed + 1))
		continue
	fi

	printf 'ZSYNC: %s (%s bytes) -> %s\n' "$out" "$(stat -c %s "$out")" "$zs_url"
	made=$((made + 1))
done

if [ "$made" -eq 0 ] && [ "$failed" -gt 0 ]; then
	printf 'aviso: nenhum .zsync gerado; o build segue sem eles.\n' >&2
fi

# Sempre 0: a ausencia de .zsync nunca deve derrubar o build.
exit 0
