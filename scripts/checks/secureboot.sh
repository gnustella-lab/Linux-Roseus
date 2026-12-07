#!/usr/bin/env bash
# Fragmento de verificacao: documentacao de Secure Boot e MOK.
# Executado por scripts/verify.sh a partir da raiz do repositorio.
# Contrato: sai 0 = ok; sai != 0 = falha. Escreve uma linha por checagem,
# comecando com "ok    " ou "FALHA " (mesmo estilo do verify.sh).
set -uo pipefail

DOC=docs/SECURE-BOOT.md
falhou=0

falha() {
	printf 'FALHA %s\n' "$1"
	falhou=1
}

# 1. O documento existe e nao esta vazio.
if [ -s "$DOC" ]; then
	printf 'ok    %s existe (%s linhas)\n' "$DOC" "$(wc -l < "$DOC" | tr -d ' ')"
else
	falha "$DOC (ausente ou vazio) - e o guia que alguem com o boot quebrado le"
	exit 1
fi

# 2. Secoes obrigatorias. Cada titulo so vale se estiver como heading (## ou
#    ###), para um "Secure Boot" solto no meio de um paragrafo nao passar.
while IFS='|' read -r rotulo titulo; do
	[ -n "$titulo" ] || continue
	if grep -qE "^#{2,3} .*${titulo}" "$DOC"; then
		printf 'ok    secao "%s"\n' "$rotulo"
	else
		falha "$DOC sem a secao \"$rotulo\" - quem le precisa dela para decidir o que fazer"
	fi
done <<'SECOES'
O que e Secure Boot|O que o Secure Boot verifica
Cadeia shim/GRUB/kernel|A cadeia de boot
ISO assinada vs sistema instalado|Por que a ISO d.*boot assinado
Caminho recomendado|Caminho recomendado
Caminho avancado MOK|Caminho avan
Recuperacao|Consertar um sistema
Verificacao|Como verificar
Limitacoes|Limit.*armadilhas
SECOES

# 3. Comandos-chave. Sem eles o doc nao resolve o problema que promete resolver.
while IFS='|' read -r rotulo padrao; do
	[ -n "$padrao" ] || continue
	if grep -qF -- "$padrao" "$DOC"; then
		printf 'ok    cita %s\n' "$rotulo"
	else
		printf 'FALHA %s nao cita %s ("%s") - e o comando que a secao promete\n' \
			"$DOC" "$rotulo" "$padrao"
		falhou=1
	fi
done <<'COMANDOS'
mokutil --import|mokutil --import
mokutil --sb-state|mokutil --sb-state
sbsign|sbsign --key
sign-file|scripts/sign-file
caminho MOK do Debian|/var/lib/shim-signed/mok/
efibootmgr -v|efibootmgr -v
bootctl status|bootctl status
COMANDOS

# 4. O README aponta para o doc, no formato da lista de Documentacao.
if grep -qxF -- '- [Secure Boot](docs/SECURE-BOOT.md)' README.md; then
	printf 'ok    README.md lista docs/SECURE-BOOT.md\n'
else
	falha "README.md sem a linha '- [Secure Boot](docs/SECURE-BOOT.md)' - o guia fica inalcancavel"
fi

# 5. O ARCHITECTURE aponta para o guia em vez de repetir que "e so desativar".
if grep -qF -- '[SECURE-BOOT.md](SECURE-BOOT.md)' docs/ARCHITECTURE.md; then
	printf 'ok    docs/ARCHITECTURE.md aponta para SECURE-BOOT.md\n'
else
	falha "docs/ARCHITECTURE.md nao aponta para SECURE-BOOT.md - a decisao fica sem o porque"
fi

exit "$falhou"
