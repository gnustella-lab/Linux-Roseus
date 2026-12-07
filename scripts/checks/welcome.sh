#!/usr/bin/env bash
# Fragmento de verificacao: app de boas-vindas roseus-welcome.
# Executado por scripts/verify.sh a partir da raiz do repositorio.
# Contrato: sai 0 = ok; sai != 0 = falha. Escreve uma linha por checagem,
# comecando com "ok    " ou "FALHA " (mesmo estilo do verify.sh).
#
# Cobre o que quebra a imagem sem aviso: o .deb sumir, o control sair com
# versao/arch/depends errados, o binario nao existir dentro do pacote, ou o
# autostart perder o OnlyShowIn (que faria a janela abrir em qualquer sessao).
set -uo pipefail

fail=0
# A versao sai do VERSION, nao de um literal: com o nome fixo, subir a versao
# da distro fazia este check procurar um .deb que ja nao existe e falhar por
# motivo errado — o pacote certo estava la, com outro nome.
VER="$(cat VERSION)"
DEB="overlay/packages.chroot/roseus-welcome_${VER}_amd64.deb"

if [ ! -s "$DEB" ]; then
	printf 'FALHA %s (ausente; rode scripts/build-welcome-deb.sh)\n' "$DEB"
	exit 1
fi
printf 'ok    %s\n' "$DEB"

# control: nome, versao e arch sao a interface do pacote. O dpkg-deb -f
# imprime "Campo: valor", entao comparar o valor exige cortar o prefixo.
got="$(dpkg-deb -f "$DEB" Package Version Architecture 2>/dev/null | awk '{print $2}' | tr '\n' ' ')"
if [ "$got" = "roseus-welcome ${VER} amd64 " ]; then
	printf 'ok    %s (control: roseus-welcome %s amd64)\n' "$DEB" "$VER"
else
	printf 'FALHA %s (control inesperado: %s)\n' "$DEB" "$got"
	fail=1
fi

# Depends e a lista literal do INTERFACES.md; comparar nome a nome pega
# versao errada de piso e nome trocado.
want_deps='libc6 (>= 2.34), libglib2.0-0t64 (>= 2.80), libgtk-4-1 (>= 4.10), libadwaita-1-0 (>= 1.4)'
got_deps="$(dpkg-deb -f "$DEB" Depends 2>/dev/null | tr -d '\n' | sed 's/  */ /g')"
if [ "$got_deps" = "$want_deps" ]; then
	printf 'ok    %s (Depends do INTERFACES.md)\n' "$DEB"
else
	printf 'FALHA %s (Depends: %s)\n' "$DEB" "$got_deps"
	fail=1
fi

# Conteudo obrigatorio dentro do .deb: binario, .desktop e icone.
listing="$(dpkg-deb -c "$DEB" 2>/dev/null)"
for path in \
	./usr/bin/roseus-welcome \
	./usr/share/applications/org.roseus.Welcome.desktop \
	./usr/share/icons/hicolor/scalable/apps/org.roseus.Welcome.svg \
	./etc/xdg/autostart/roseus-welcome.desktop; do
	if printf '%s\n' "$listing" | grep -qF " $path"; then
		printf 'ok    %s contem %s\n' "$(basename "$DEB")" "$path"
	else
		printf 'FALHA %s sem %s\n' "$DEB" "$path"
		fail=1
	fi
done

# O autostart e so da sessao live: sem OnlyShowIn, a janela abre em qualquer
# desktop; sem X-GNOME-Autostart-enabled=true, nao abre em nenhum.
AUTOSTART="$(mktemp)"
trap 'rm -f "$AUTOSTART"' EXIT
dpkg-deb --fsys-tarfile "$DEB" 2>/dev/null |
	tar -xO ./etc/xdg/autostart/roseus-welcome.desktop >"$AUTOSTART" 2>/dev/null || true
for key in 'OnlyShowIn=X-Cinnamon;' 'X-GNOME-Autostart-enabled=true' 'Exec=roseus-welcome'; do
	if grep -qxF "$key" "$AUTOSTART"; then
		printf 'ok    autostart: %s\n' "$key"
	else
		printf 'FALHA autostart sem %s\n' "$key"
		fail=1
	fi
done

# Fonte presente: o .deb sem o fonte nao pode ser reconstruido, e a distro
# exige que o app venha do que esta versionado.
for f in resources/welcome/Cargo.toml resources/welcome/Cargo.lock \
	resources/welcome/src/main.rs resources/welcome/src/theme.rs \
	resources/welcome/src/system.rs resources/welcome/src/pages/mod.rs \
	scripts/build-welcome-deb.sh; do
	if [ -s "$f" ]; then
		printf 'ok    %s\n' "$f"
	else
		printf 'FALHA %s (ausente ou vazio)\n' "$f"
		fail=1
	fi
done

[ "$fail" -eq 0 ] || exit 1
