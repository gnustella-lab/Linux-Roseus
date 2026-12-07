VERSION := $(shell cat VERSION)
ISO := dist/roseus-$(VERSION)-amd64.iso
PYTHON ?= python3

.PHONY: all assets config build verify test clean distclean help calculator flectar metapackages

all: build

assets:
	$(PYTHON) scripts/gen-assets.py

metapackages:
	./scripts/build-metapackages.sh

calculator:
	./scripts/build-calculator-deb.sh

flectar:
	./scripts/fetch-flectar-mail.sh

# auto/config copia overlay/packages.chroot para config/. As listas migradas
# vão depender dos metapacotes, então eles precisam existir antes da cópia —
# sem isso `make config && lb build` falharia com "pacote não encontrado".
config: metapackages
	./auto/config

build:
	./scripts/build.sh

verify: assets
	./scripts/verify.sh

test:
	./scripts/test-qemu.sh

clean:
	rm -rf config chroot binary cache .build dist
	rm -f *.iso *.iso.zsync *.sha256 *.contents *.files *.packages *.log

distclean: clean

help:
	@printf '%s\n' \
		'make assets    Gera wallpaper, logos e branding' \
		'make metapackages Gera os metapacotes roseus-desktop/dev/installer' \
		'make calculator Gera o .deb do Roseus Calculator para a imagem' \
		'make flectar   Baixa o .deb do Flectar Mail (cliente de email)' \
		'make config    Configura o live-build e aplica o overlay' \
		'make build     Gera o ISO em dist/' \
		'make verify    Valida scripts e arquivos de configuracao' \
		'make test      Inicializa o ISO no QEMU' \
		'make clean     Remove artefatos de build'
