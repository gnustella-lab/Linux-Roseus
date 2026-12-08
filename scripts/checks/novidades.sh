#!/usr/bin/env bash
# Fragmento de verificacao: changelog para usuarios finais (docs/NOVIDADES.md).
# Executado por scripts/verify.sh a partir da raiz do repositorio.
# Contrato: sai 0 = ok; sai != 0 = falha. Escreve uma linha por checagem,
# comecando com "ok    " ou "FALHA " (mesmo estilo do verify.sh).
#
# O que quebra de verdade neste arquivo:
#   - uma versao do CHANGELOG.md sem entrada em NOVIDADES.md: o usuario final
#     fica sem saber o que mudou, e ninguem percebe porque o changelog tecnico
#     continua completo;
#   - jargao que o publico deste arquivo nao entende — o texto continua
#     "correto" e vira inutil;
#   - uma versao a mais em NOVIDADES.md que nao existe no CHANGELOG.md
#     (secao inventada, ou resto de uma versao que foi renumerada).
set -uo pipefail

TEC="CHANGELOG.md"
POP="docs/NOVIDADES.md"
fail=0

erro() { printf 'FALHA %s\n' "$*"; fail=1; }

if [ ! -s "$POP" ]; then
	erro "$POP (ausente: o changelog para usuarios finais nao existe)"
	exit 1
fi
printf 'ok    %s\n' "$POP"

# versoes do changelog tecnico: linhas "## [x.y.z]" (a do topo nao tem [ ])
versoes_tec=$(sed -n 's/^## \[\([0-9][0-9.]*\)\].*/\1/p' "$TEC")

# versoes do changelog popular: "## x.y.z " ou "## x.y.z —" (sem colchetes)
versoes_pop=$(sed -n 's/^## \([0-9][0-9.]*\).*/\1/p' "$POP")

faltando=""
for v in $versoes_tec; do
	printf '%s\n' "$versoes_pop" | grep -qx "$v" || faltando="$faltando $v"
done
if [ -n "$faltando" ]; then
	erro "$POP sem secao para:$faltando (toda versao de $TEC precisa de uma)"
else
	printf 'ok    toda versao de %s tem secao em %s (%d versoes)\n' \
		"$TEC" "$POP" "$(printf '%s\n' "$versoes_tec" | wc -l)"
fi

sobrando=""
for v in $versoes_pop; do
	printf '%s\n' "$versoes_tec" | grep -qx "$v" || sobrando="$sobrando $v"
done
if [ -n "$sobrando" ]; then
	erro "$POP cita versao que nao esta em $TEC:$sobrando (secao inventada?)"
else
	printf 'ok    %s nao cita versao inexistente\n' "$POP"
fi

# jargao proibido. A lista vive no SOUL.md do bot e aqui; se divergirem, o bot
# escreve algo que o check reprova — e o check e o que vale.
# `Cinnamon` fica de fora de proposito: e o nome da area de trabalho, o usuario
# ve essa palavra na tela.
# GNOME e kernel entraram depois: o bot trocou "calculadora do GNOME" por
# "calculadora padrao" e "kernel 6.12" por uma descricao do efeito, mas o check
# nao pegava nenhuma das duas — a lista do SOUL era mais larga que a do script,
# e a diferenca passou batida. Agora as duas listas sao a mesma, e o script e
# quem manda.
proibidos='metapacote|squashfs|epoch|pipefail|SIGPIPE|dconf|crate|cargo|GTK4|libadwaita|meson|reprepro|Calamares|zsync|sha256|libparted|libapt|polkit|GNOME|gnome|kernel|systemd|X11|Wayland|dpkg|APT|backport|upstream'
achados=$(grep -inE "^[^#]*\b($proibidos)\b" "$POP" 2>/dev/null | head -5)
if [ -n "$achados" ]; then
	printf 'FALHA %s usa jargao que o publico do arquivo nao entende:\n' "$POP"
	printf '%s\n' "$achados" | sed 's/^/       /'
	fail=1
else
	printf 'ok    %s sem jargao proibido\n' "$POP"
fi

# cada secao precisa da linha "Em uma frase": e o resumo que orienta quem le
if grep -q '^\*\*Em uma frase:\*\*' "$POP"; then
	qtd_resumo=$(grep -c '^\*\*Em uma frase:\*\*' "$POP")
	qtd_secoes=$(printf '%s\n' "$versoes_pop" | wc -l)
	if [ "$qtd_resumo" -eq "$qtd_secoes" ]; then
		printf 'ok    todas as %d secoes tem "Em uma frase"\n' "$qtd_secoes"
	else
		erro "$POP tem $qtd_secoes secoes mas $qtd_resumo linhas \"Em uma frase\""
	fi
else
	erro "$POP sem nenhuma linha \"**Em uma frase:**\" (o resumo que orienta o leitor)"
fi

exit "$fail"
