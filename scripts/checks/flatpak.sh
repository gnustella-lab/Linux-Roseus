#!/usr/bin/env bash
# Fragmento de verificacao: Flatpak (remote Flathub) e loja de aplicativos.
# Executado por scripts/verify.sh a partir da raiz do repositorio.
# Contrato: sai 0 = ok; sai != 0 = falha. Escreve uma linha por checagem,
# comecando com "ok    " ou "FALHA " (mesmo estilo do verify.sh).
set -uo pipefail

fail=0

REPO_FILE=overlay/includes.chroot/etc/flatpak/remotes.d/flathub.flatpakrepo
HOOK=overlay/hooks/normal/9940-roseus-flatpak.hook.chroot
META=resources/metapackages/roseus-desktop/packages

# 1. O .flatpakrepo precisa existir, ser o arquivo do Flathub e trazer a chave
#    GPG. Sem a GPGKey o `flatpak remote-add` falha no build (ou, pior, aceita o
#    remote sem verificar assinatura).
if [ -s "$REPO_FILE" ]; then
	printf 'ok    %s\n' "$REPO_FILE"
else
	printf 'FALHA %s (ausente ou vazio)\n' "$REPO_FILE"
	fail=1
fi

if [ -s "$REPO_FILE" ]; then
	if grep -qiE '^[[:space:]]*GPGKey[[:space:]]*=[[:space:]]*[A-Za-z0-9+/=]+' "$REPO_FILE"; then
		printf 'ok    %s (GPGKey presente)\n' "$REPO_FILE"
	else
		printf 'FALHA %s (sem GPGKey; o remote nao verifica assinatura)\n' "$REPO_FILE"
		fail=1
	fi
	# O Url tem de apontar para o Flathub: um .flatpakrepo de outro repo passaria
	# no teste da chave e a loja entregaria apps de origem errada.
	if grep -qiE '^[[:space:]]*Url[[:space:]]*=[[:space:]]*https://dl\.flathub\.org/repo/?[[:space:]]*$' "$REPO_FILE"; then
		printf 'ok    %s (Url do Flathub)\n' "$REPO_FILE"
	else
		printf 'FALHA %s (Url nao aponta para https://dl.flathub.org/repo/)\n' "$REPO_FILE"
		fail=1
	fi
fi

# 2. O hook precisa existir, ser sh valido e registrar o remote com --system.
#    Grep nas linhas que NAO sao comentario: o cabecalho do hook cita os comandos
#    em prosa e um grep ingenuo passaria sem o comando existir de verdade.
if [ -s "$HOOK" ]; then
	printf 'ok    %s\n' "$HOOK"
else
	printf 'FALHA %s (ausente ou vazio)\n' "$HOOK"
	fail=1
fi

if [ -f "$HOOK" ]; then
	if sh -n "$HOOK" 2>/dev/null; then
		printf 'ok    %s (sintaxe sh)\n' "$HOOK"
	else
		printf 'FALHA %s (sintaxe sh invalida)\n' "$HOOK"
		fail=1
	fi

	hook_cmds="$(sed 's/#.*//' "$HOOK")"

	if printf '%s\n' "$hook_cmds" | grep -q 'remote-add'; then
		printf 'ok    %s (chama remote-add)\n' "$HOOK"
	else
		printf 'FALHA %s (nao chama flatpak remote-add)\n' "$HOOK"
		fail=1
	fi

	if printf '%s\n' "$hook_cmds" | grep -q -- '--system'; then
		printf 'ok    %s (registra o remote --system)\n' "$HOOK"
	else
		printf 'FALHA %s (sem --system: o remote ficaria so para um usuario)\n' "$HOOK"
		fail=1
	fi

	# Um remote por usuario (sem --system) e o erro que esta checagem existe para
	# pegar: a loja abriria vazia no primeiro boot da conta criada pelo Calamares.
	if printf '%s\n' "$hook_cmds" | awk '/remote-add/ && !/--system/ {found=1} END {exit !found}'; then
		printf 'FALHA %s (ha um remote-add sem --system)\n' "$HOOK"
		fail=1
	else
		printf 'ok    %s (nenhum remote-add sem --system)\n' "$HOOK"
	fi
fi

# 3. O metapacote e quem manda na imagem: se a loja nao estiver nele, o
#    gnome-software nao entra no chroot e o Flatpak fica sem interface.
check_meta() {
	local pkg="$1"
	if [ ! -f "$META" ]; then
		printf 'FALHA %s (ausente; %s nao entra na imagem)\n' "$META" "$pkg"
		fail=1
		return
	fi
	if grep -qxF -- "$pkg" <(sed 's/#.*//' "$META" | tr -d ' \r' | grep -v '^$'); then
		printf 'ok    %s (lista %s)\n' "$META" "$pkg"
	else
		printf 'FALHA %s nao lista %s\n' "$META" "$pkg"
		fail=1
	fi
}

check_meta flatpak
check_meta gnome-software
check_meta gnome-software-plugin-flatpak
check_meta gnome-software-plugin-fwupd

# O gnome-software 48 tem dependencia dura de um plugin (-deb ou -flatpak).
# Pedir o -flatpak e o que garante que o app abre com o Flathub listado; sem
# nenhum plugin o apt nao resolve o metapacote no chroot.
if [ -f "$META" ]; then
	if grep -qxF -- 'gnome-software-plugin-flatpak' <(sed 's/#.*//' "$META" | tr -d ' \r' | grep -v '^$'); then
		printf 'ok    %s (plugin flatpak satisfaz a dep do gnome-software)\n' "$META"
	else
		printf 'FALHA %s sem gnome-software-plugin-flatpak (gnome-software 48 exige um plugin)\n' "$META"
		fail=1
	fi
fi

if [ "$fail" -ne 0 ]; then
	exit 1
fi
