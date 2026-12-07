#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail=0
check_file() {
	if [ -s "$1" ]; then
		printf 'ok    %s\n' "$1"
	else
		printf 'FALHA %s (ausente ou vazio)\n' "$1"
		fail=1
	fi
}

check_file VERSION
check_file CODENAME
check_file auto/config
check_file docker/Dockerfile

for f in overlay/package-lists/*.list.chroot; do
	check_file "$f"
done

# O Roseus Calculator entra na imagem como .deb local (config/packages.chroot).
# Sem ele a imagem fica sem calculadora nenhuma.
shopt -s nullglob
calc_debs=(overlay/packages.chroot/roseus-calculator_*.deb)
if [ ${#calc_debs[@]} -eq 1 ]; then
	printf 'ok    %s (deb do Roseus Calculator)\n' "${calc_debs[0]}"
	if dpkg-deb -f "${calc_debs[0]}" Package Conflicts Provides 2>/dev/null | grep -q 'roseus-calculator'; then
		printf 'ok    %s (control legivel)\n' "${calc_debs[0]}"
	else
		printf 'FALHA %s (control ilegivel)\n' "${calc_debs[0]}"
		fail=1
	fi
else
	printf 'FALHA overlay/packages.chroot/roseus-calculator_*.deb (%d arquivos; esperado 1)\n' "${#calc_debs[@]}"
	fail=1
fi

# O Flectar Mail e o cliente de email da imagem e entra pelo mesmo caminho:
# .deb local em packages.chroot. Sem ele a imagem fica sem cliente de email.
flectar_debs=(overlay/packages.chroot/flectar-mail_*.deb)
if [ ${#flectar_debs[@]} -eq 1 ]; then
	printf 'ok    %s (deb do Flectar Mail)\n' "${flectar_debs[0]}"
	if dpkg-deb -f "${flectar_debs[0]}" Package Version 2>/dev/null | grep -qx 'Package: flectar-mail'; then
		printf 'ok    %s (control legivel)\n' "${flectar_debs[0]}"
	else
		printf 'FALHA %s (control ilegivel ou pacote errado)\n' "${flectar_debs[0]}"
		fail=1
	fi
else
	printf 'FALHA overlay/packages.chroot/flectar-mail_*.deb (%d arquivos; esperado 1)\n' "${#flectar_debs[@]}"
	fail=1
fi

# Os metapacotes sao gerados por scripts/build-metapackages.sh e ignorados pelo
# git, entao precisam existir em disco antes do lb build. Gerar aqui (e barato e
# deterministico) em vez de exigir que o chamador rode na ordem certa: o
# workflow roda este verify ANTES do build.sh, que e quem os geraria.
if ./scripts/build-metapackages.sh >/dev/null 2>&1; then
	printf 'ok    metapacotes gerados\n'
else
	printf 'FALHA scripts/build-metapackages.sh (nao gerou os .deb)\n'
	fail=1
fi

for meta in desktop dev installer; do
	meta_debs=(overlay/packages.chroot/"roseus-${meta}"_*_all.deb)
	if [ ${#meta_debs[@]} -eq 1 ]; then
		if [ "$(dpkg-deb -f "${meta_debs[0]}" Package 2>/dev/null)" = "roseus-${meta}" ]; then
			printf 'ok    %s (metapacote)\n' "${meta_debs[0]}"
		else
			printf 'FALHA %s (control ilegivel ou pacote errado)\n' "${meta_debs[0]}"
			fail=1
		fi
	else
		printf 'FALHA overlay/packages.chroot/roseus-%s_*_all.deb (%d arquivos; esperado 1)\n' \
			"$meta" "${#meta_debs[@]}"
		fail=1
	fi
done

# Valida a estrutura dos metapacotes sem rede e sem escrever nada. Pega lista
# malformada antes de o lb build reclamar.
if ./scripts/build-metapackages.sh --check >/dev/null 2>&1; then
	printf 'ok    metapacotes consistentes com resources/metapackages/\n'
else
	printf 'FALHA metapacote invalido (rode ./scripts/build-metapackages.sh --check)\n'
	fail=1
fi

# O Thunderbird foi substituido pelo Flectar Mail. Se ele voltar para uma lista
# de pacotes, a imagem passa a ter dois clientes e o padrao fica ambiguo.
if grep -rqE '^thunderbird(-l10n-[a-z-]+)?$' overlay/package-lists/; then
	printf 'FALHA thunderbird ainda esta nas listas de pacotes\n'
	fail=1
else
	printf 'ok    thunderbird removido das listas\n'
fi

if grep -qE '^x-scheme-handler/mailto=com\.flectar\.mail\.desktop$' \
	overlay/includes.chroot/etc/xdg/mimeapps.list 2>/dev/null; then
	printf 'ok    mailto aponta para o Flectar Mail\n'
else
	printf 'FALHA mailto nao aponta para com.flectar.mail.desktop\n'
	fail=1
fi

# O Flectar so aceita mailto: na linha de comando (mailto_links::launch_links
# descarta caminhos) e nao importa .ics avulso. Declarar esses tipos faria o
# menu "Abrir com" oferecer o cliente e o clique nao fazer nada.
for unsupported in message/rfc822 text/calendar; do
	if grep -qE "^${unsupported}=com\.flectar\.mail\.desktop" \
		overlay/includes.chroot/etc/xdg/mimeapps.list 2>/dev/null; then
		printf 'FALHA %s declarado para o Flectar, que nao abre arquivo por argumento\n' "$unsupported"
		fail=1
	else
		printf 'ok    %s nao declarado (o app nao trata)\n' "$unsupported"
	fi
done

# O cache de aplicativos NAO precisa de hook: desktop-file-utils declara
# `interest-noawait /usr/share/applications` e o dpkg dispara o postinst dele
# quando um .desktop e instalado, rodando update-desktop-database. Verificado no
# desktop-file-utils 0.28-1 do trixie, que esta na imagem.
# Procura uma INVOCACAO, nao uma mencao em comentario: remove as linhas que
# comecam com # e depois procura o comando no que sobrou.
if grep -rhs 'update-desktop-database' overlay/hooks/normal/ 2>/dev/null |
	sed 's/#.*//' | grep -q 'update-desktop-database'; then
	printf 'FALHA hook rodando update-desktop-database (desktop-file-utils ja tem trigger)\n'
	fail=1
else
	printf 'ok    nenhum hook redundante de update-desktop-database\n'
fi

# O repositorio APT entra na imagem por overlay/archives e permanece no
# sistema instalado. O keyring tem de ser armored para o live-build copiar
# como .asc, e o signed-by tem de casar com esse nome.
if grep -q 'BEGIN PGP PUBLIC KEY BLOCK' overlay/archives/roseus.key 2>/dev/null; then
	printf 'ok    overlay/archives/roseus.key (chave pgp)\n'
else
	printf 'FALHA overlay/archives/roseus.key (chave pgp ausente)\n'
	fail=1
fi
if grep -q 'signed-by=/etc/apt/trusted.gpg.d/roseus.key.asc' \
	overlay/archives/roseus.list 2>/dev/null; then
	printf 'ok    overlay/archives/roseus.list (signed-by casa com a chave)\n'
else
	printf 'FALHA overlay/archives/roseus.list nao aponta para roseus.key.asc\n'
	fail=1
fi

# A versao do metapacote no .deb tem de casar com VERSION: o apt nao rebaixa,
# entao publicar o repo antes do bump deixa o sistema instalado para sempre
# atras, sem mensagem de erro.
ver="$(cat VERSION 2>/dev/null || true)"
for meta in desktop dev installer; do
	meta_deb=$(ls overlay/packages.chroot/roseus-${meta}_*_all.deb 2>/dev/null | head -1)
	[ -n "$meta_deb" ] || continue
	deb_ver="$(dpkg-deb -f "$meta_deb" Version 2>/dev/null || true)"
	if [ "$deb_ver" = "$ver" ]; then
		printf 'ok    roseus-%s %s == VERSION\n' "$meta" "$deb_ver"
	else
		printf 'FALHA roseus-%s: .deb em %s, VERSION em %s\n' "$meta" "$deb_ver" "$ver"
		fail=1
	fi
done

# Se o repo ja foi publicado, exige .nojekyll e a arvore assinada. Sem
# .nojekyll o Pages roda Jekyll e descarta caminhos com _ ou .
if [ -d docs/apt ]; then
	if [ -f docs/.nojekyll ]; then
		printf 'ok    docs/.nojekyll presente\n'
	else
		printf 'FALHA docs/apt existe mas docs/.nojekyll nao (Pages rodaria Jekyll)\n'
		fail=1
	fi
	if [ -f docs/apt/dists/roseus/InRelease ]; then
		printf 'ok    docs/apt/dists/roseus/InRelease presente\n'
	else
		printf 'FALHA docs/apt sem InRelease assinado\n'
		fail=1
	fi
fi

if grep -q 'packages.chroot' auto/config; then
	printf 'ok    auto/config copia packages.chroot\n'
else
	printf 'FALHA auto/config nao copia packages.chroot (o deb nunca chega ao chroot)\n'
	fail=1
fi

if grep -q "exec='roseus-calculator'" \
	overlay/includes.chroot/etc/dconf/db/local.d/00-roseus 2>/dev/null; then
	printf 'ok    dconf aponta o atalho para roseus-calculator\n'
else
	printf 'FALHA dconf nao aponta org.cinnamon.desktop.default-applications.calculator\n'
	fail=1
fi

for f in \
	overlay/includes.chroot/usr/share/calamares/branding/roseus/logo.png \
	overlay/includes.chroot/usr/share/calamares/branding/roseus/productIcon.png \
	overlay/includes.chroot/usr/share/calamares/branding/roseus/welcome.png \
	overlay/includes.chroot/usr/share/backgrounds/roseus/roseus-wallpaper.png \
	overlay/includes.chroot/etc/calamares/settings.conf \
	overlay/includes.chroot/etc/calamares/modules/unpackfs.conf \
	overlay/includes.chroot/etc/calamares/modules/packages.conf \
	overlay/includes.chroot/etc/xdg/mimeapps.list \
	overlay/archives/helium.list \
	overlay/archives/helium.key; do
	check_file "$f"
done

if grep -q 'BEGIN PGP PUBLIC KEY BLOCK' overlay/archives/helium.key; then
	printf 'ok    overlay/archives/helium.key (chave pgp)\n'
else
	printf 'FALHA overlay/archives/helium.key (chave pgp ausente)\n'
	fail=1
fi

if grep -q '^helium-bin$' overlay/package-lists/40-roseus-apps.list.chroot; then
	printf 'ok    helium-bin na lista de apps\n'
else
	printf 'FALHA helium-bin ausente da lista de apps\n'
	fail=1
fi

if grep -rq '^firefox-esr' overlay/package-lists/; then
	printf 'FALHA firefox-esr ainda esta nas listas\n'
	fail=1
else
	printf 'ok    firefox-esr removido\n'
fi

while IFS= read -r script; do
	if bash -n "$script"; then
		printf 'ok    %s (sintaxe)\n' "$script"
	else
		fail=1
	fi
done < <(find scripts auto -type f \( -name '*.sh' -o -path 'auto/config' \))

while IFS= read -r hook; do
	if sh -n "$hook"; then
		printf 'ok    %s (sintaxe sh)\n' "$hook"
	else
		fail=1
	fi
done < <(find overlay/hooks -type f -name '*.hook.chroot*')

if python3 -c 'import sys; compile(open(sys.argv[1]).read(), sys.argv[1], "exec")' scripts/gen-assets.py; then
	printf 'ok    scripts/gen-assets.py (sintaxe)\n'
else
	fail=1
fi

if python3 -c 'import yaml' >/dev/null 2>&1; then
	while IFS= read -r cfg; do
		if python3 -c 'import sys, yaml; yaml.safe_load(open(sys.argv[1]))' "$cfg" 2>/dev/null; then
			printf 'ok    %s (yaml)\n' "$cfg"
		else
			printf 'FALHA %s (yaml invalido)\n' "$cfg"
			fail=1
		fi
	done < <(find overlay/includes.chroot/etc/calamares overlay/includes.chroot/usr/share/calamares/branding -type f \( -name '*.conf' -o -name '*.desc.in' \))
else
	echo "aviso: PyYAML ausente; validacao YAML ignorada"
fi

if [ "$fail" -ne 0 ]; then
	echo "verificacao falhou" >&2
	exit 1
fi

echo "verificacao concluida"
