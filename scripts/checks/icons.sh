#!/usr/bin/env bash
# Fragmento de verificacao: icon theme Roseus.
# Executado por scripts/verify.sh a partir da raiz do repositorio.
# Contrato: sai 0 = ok; sai != 0 = falha. Escreve uma linha por checagem,
# comecando com "ok    " ou "FALHA " (mesmo estilo do verify.sh).
#
# Valida o que quebra a sessao de verdade:
#   - index.theme existe, declara Inherits=Adwaita,hicolor e lista so'
#     diretorios que existem (gtk-update-icon-cache falha ou o GTK ignora);
#   - os 12 icones proprios da distro existem em scalable/;
#   - cada contexto obrigatorio tem pelo menos um tamanho fixo;
#   - o cache compila sem warning (roda em copia, nao suja o repo);
#   - o icone do welcome existe tambem no hicolor (o .desktop aponta pra la).
set -uo pipefail

ICONS="overlay/includes.chroot/usr/share/icons/Roseus"
HICOLOR="overlay/includes.chroot/usr/share/icons/hicolor/scalable/apps/org.roseus.Welcome.svg"
GEN="resources/icons/generate.py"
SRC="resources/icons/src"
fail=0

erro() { printf 'FALHA %s\n' "$*"; fail=1; }

if [ -s "$ICONS/index.theme" ]; then
	printf 'ok    %s/index.theme\n' "$ICONS"
else
	erro "$ICONS/index.theme (ausente ou vazio: sem ele o GTK nao ve o tema)"
fi

if grep -q '^Inherits=Adwaita,hicolor$' "$ICONS/index.theme" 2>/dev/null; then
	printf 'ok    Inherits=Adwaita,hicolor\n'
else
	erro "Inherits=Adwaita,hicolor (sem heranca os icones nao cobertos viram quadrado com X)"
fi

# todo diretorio listado em Directories= precisa existir, senao
# gtk-update-icon-cache reclama e o build passa com o tema pela metade
faltando=""
dirs=$(sed -n 's/^Directories=//p' "$ICONS/index.theme" 2>/dev/null | tr ',' ' ')
for d in $dirs; do
	[ -d "$ICONS/$d" ] || faltando="$faltando $d"
done
if [ -z "$dirs" ]; then
	erro "$ICONS/index.theme sem Directories= (o tema nao carrega nenhum icone)"
elif [ -n "$faltando" ]; then
	erro "diretorios listados no index.theme e ausentes:$faltando"
else
	printf 'ok    index.theme lista %d diretorios, todos existentes\n' "$(echo "$dirs" | wc -w)"
fi

# os 12 icones proprios obrigatorios
proprios="org.roseus.Welcome:apps org.roseus.Calculator:apps org.roseus.Monitor:apps \
com.flectar.mail:apps helium:apps roseus-logo:apps distributor-logo:apps \
start-here:places folder:places user-home:places computer:devices \
network-workgroup:places"
ausentes=""
for par in $proprios; do
	nome=${par%%:*}
	ctx=${par##*:}
	[ -s "$ICONS/$ctx/scalable/$nome.svg" ] || ausentes="$ausentes $ctx/$nome"
done
if [ -n "$ausentes" ]; then
	erro "icones proprios ausentes em scalable/:$ausentes"
else
	printf 'ok    12 icones proprios em scalable/\n'
fi

# contextos minimos exigidos pela interface
faltam_ctx=""
for par in apps:48 places:48 actions:22 status:22 categories:48 devices:48 mimetypes:48; do
	ctx=${par%%:*}
	tam=${par##*:}
	[ -d "$ICONS/$ctx/$tam" ] || faltam_ctx="$faltam_ctx $ctx/$tam"
done
if [ -n "$faltam_ctx" ]; then
	erro "contextos obrigatorios sem o tamanho minimo:$faltam_ctx"
else
	printf 'ok    contextos apps/places/actions/status/categories/devices/mimetypes\n'
fi

# o cache precisa compilar limpo; roda numa copia pra nao escrever no repo
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
	tmp=$(mktemp -d "${TMPDIR:-/tmp}/roseus-icons-XXXXXX")
	cp -a "$ICONS" "$tmp/theme" 2>/dev/null
	if saida=$(gtk-update-icon-cache -f -t "$tmp/theme" 2>&1); then
		if printf '%s' "$saida" | grep -qi 'warning\|does not exist\|not a directory'; then
			erro "gtk-update-icon-cache emitiu aviso: $saida"
		else
			printf 'ok    gtk-update-icon-cache -f -t (%s)\n' "$saida"
		fi
	else
		erro "gtk-update-icon-cache falhou: $saida"
	fi
	rm -rf "$tmp"
else
	printf 'ok    gtk-update-icon-cache ausente (pulado: so acontece fora do Debian)\n'
fi

# o .desktop do welcome aponta para o hicolor, nao para o tema
if [ -s "$HICOLOR" ]; then
	printf 'ok    %s\n' "$HICOLOR"
else
	erro "$HICOLOR (o .desktop do roseus-welcome aponta pra ca; sem ele o menu mostra icone quebrado)"
fi

# o gerador e os SVGs-fonte ficam versionados: sem eles a arvore nao se reproduz
if [ -s "$GEN" ] && /usr/bin/python3 -c "import ast,sys; ast.parse(open(sys.argv[1]).read())" "$GEN" 2>/dev/null; then
	printf 'ok    %s (sintaxe valida)\n' "$GEN"
else
	erro "$GEN (ausente ou com erro de sintaxe: a arvore nao e reproduzivel)"
fi

qtd_src=$(find "$SRC" -name '*.svg' 2>/dev/null | wc -l)
if [ "$qtd_src" -ge 12 ]; then
	printf 'ok    %s com %d SVGs-fonte\n' "$SRC" "$qtd_src"
else
	erro "$SRC tem $qtd_src SVGs; esperados ao menos 12"
fi

# a camada Fluent: o mapa nao pode citar nome que o tema nao tem, nem alvo que
# o pacote Fluent nao tem. As duas coisas deixam icones sem substituicao em
# silencio, entao o check roda aqui e nao so na maquina de quem gerou.
FLUENT_GEN="resources/icons/generate-fluent.py"
FLUENT_VENDOR="vendor/fluent-svg-icons/icons"
if /usr/bin/python3 -c "import ast,sys; ast.parse(open(sys.argv[1]).read())" "$FLUENT_GEN" 2>/dev/null; then
	if [ -d "$FLUENT_VENDOR" ]; then
		if saida=$(/usr/bin/python3 "$FLUENT_GEN" --check 2>&1); then
			printf 'ok    %s (%s)\n' "$FLUENT_GEN" "$(printf '%s' "$saida" | tail -1)"
		else
			erro "$FLUENT_GEN --check: $(printf '%s' "$saida" | tail -3 | tr '\n' ' ')"
		fi
	else
		printf 'ok    %s (vendor/ do Fluent ausente: camada nao aplicavel)\n' "$FLUENT_GEN"
	fi
else
	erro "$FLUENT_GEN (ausente ou com erro de sintaxe)"
fi

# nenhum symlink quebrado: link morto = icone que o GTK ignora em silencio
quebrados=$(find "$ICONS" -xtype l 2>/dev/null | wc -l)
if [ "$quebrados" -eq 0 ]; then
	printf 'ok    nenhum symlink quebrado em %s\n' "$ICONS"
else
	erro "$quebrados symlinks quebrados em $ICONS: $(find "$ICONS" -xtype l | head -3 | tr '\n' ' ')"
fi

# nenhum diretorio vazio: gtk-update-icon-cache ignora, mas o index anuncia
vazios=""
for d in $dirs; do
	[ -d "$ICONS/$d" ] && [ -z "$(ls -A "$ICONS/$d" 2>/dev/null)" ] && vazios="$vazios $d"
done
if [ -z "$vazios" ]; then
	printf 'ok    nenhum diretorio vazio\n'
else
	erro "diretorios vazios no tema:$vazios"
fi

exit "$fail"
