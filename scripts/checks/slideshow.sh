#!/usr/bin/env bash
# Fragmento de verificacao: slideshow do instalador Calamares.
# Executado por scripts/verify.sh a partir da raiz do repositorio.
# Contrato: sai 0 = ok; sai != 0 = falha. Escreve uma linha por checagem,
# comecando com "ok    " ou "FALHA " (mesmo estilo do verify.sh).
#
# Valida:
#   1. slides/ tem >= 5 PNGs, todos 1280x720, nomeados slide-NN.png em sequencia;
#   2. show.qml referencia cada slide e mantem Presentation + Timer de 8 s;
#   3. branding.desc.in e YAML valido, com slideshow: show.qml e slideshowAPI: 1;
#   4. as fontes usadas no QML existem no Debian trixie (DejaVu/Cantarell).
set -uo pipefail

BRANDING="overlay/includes.chroot/usr/share/calamares/branding/roseus"
SLIDES="$BRANDING/slides"
QML="$BRANDING/show.qml"
DESC="$BRANDING/branding.desc.in"
fail=0

# O python3 do PATH pode ser um venv sem PIL/PyYAML; procura um que tenha os dois.
PYTHON=""
for candidate in python3 /usr/bin/python3; do
	if command -v "$candidate" >/dev/null 2>&1 &&
		"$candidate" -c 'import PIL, yaml' >/dev/null 2>&1; then
		PYTHON="$candidate"
		break
	fi
done
if [ -z "$PYTHON" ]; then
	printf 'FALHA nenhum python3 com PIL e PyYAML (necessario para validar os slides)\n'
	exit 1
fi

if [ ! -d "$SLIDES" ]; then
	printf 'FALHA %s (diretorio dos slides ausente)\n' "$SLIDES"
	exit 1
fi

# 1) PNGs e dimensoes. Usa PIL; sem PIL a checagem falha alto e claro em vez de passar.
if ! "$PYTHON" - "$SLIDES" <<'PY'
import sys
from pathlib import Path

try:
    from PIL import Image
except ImportError:
    print("FALHA python3-PIL ausente (necessario para validar os slides)")
    raise SystemExit(1)

slides = sorted(Path(sys.argv[1]).glob("slide-*.png"))
fail = 0
if len(slides) < 5:
    print("FALHA %s (%d PNGs; esperado >= 5)" % (sys.argv[1], len(slides)))
    fail = 1

esperados = ["slide-%02d.png" % n for n in range(1, 6)]
achados = [p.name for p in slides]
for nome in esperados:
    if nome not in achados:
        print("FALHA %s/%s (slide faltando)" % (sys.argv[1], nome))
        fail = 1

for path in slides:
    with Image.open(path) as img:
        size = img.size
        fmt = img.format
    if size != (1280, 720):
        print("FALHA %s (%dx%d; esperado 1280x720)" % (path, size[0], size[1]))
        fail = 1
    elif fmt != "PNG":
        print("FALHA %s (formato %s; esperado PNG)" % (path, fmt))
        fail = 1
    else:
        print("ok    %s (1280x720 PNG)" % path)

raise SystemExit(fail)
PY
then
	fail=1
fi

# 2) show.qml: cada slide referenciado, Presentation preservado, timer de 8 s.
if [ ! -s "$QML" ]; then
	printf 'FALHA %s (ausente ou vazio)\n' "$QML"
	fail=1
else
	missing=0
	for n in 01 02 03 04 05; do
		if grep -q "slides/slide-$n.png" "$QML"; then
			printf 'ok    %s referencia slides/slide-%s.png\n' "$QML" "$n"
		else
			printf 'FALHA %s nao referencia slides/slide-%s.png\n' "$QML" "$n"
			missing=1
		fi
	done
	[ "$missing" -eq 1 ] && fail=1

	if grep -q 'presentation.goToNextSlide()' "$QML" && grep -q 'interval: 8000' "$QML"; then
		printf 'ok    %s tem Timer de 8000 ms chamando goToNextSlide()\n' "$QML"
	else
		printf 'FALHA %s sem Timer de 8000 ms / goToNextSlide()\n' "$QML"
		fail=1
	fi

	if grep -q 'Presentation {' "$QML" && grep -q 'id: presentation' "$QML"; then
		printf 'ok    %s preserva Presentation { id: presentation }\n' "$QML"
	else
		printf 'FALHA %s sem Presentation { id: presentation }\n' "$QML"
		fail=1
	fi

	slides_qml=$(grep -c '^\s*Slide {' "$QML" || true)
	if [ "$slides_qml" -ge 5 ]; then
		printf 'ok    %s tem %s blocos Slide\n' "$QML" "$slides_qml"
	else
		printf 'FALHA %s tem %s blocos Slide (esperado >= 5)\n' "$QML" "$slides_qml"
		fail=1
	fi

	if grep -q 'import QtQuick 2.0' "$QML" && grep -q 'import calamares.slideshow 1.0' "$QML"; then
		printf 'ok    %s usa os imports da API 1 do Calamares 3.3\n' "$QML"
	else
		printf 'FALHA %s sem import QtQuick 2.0 / calamares.slideshow 1.0\n' "$QML"
		fail=1
	fi

	# Fontes proibidas: nao existem na imagem trixie.
	if grep -Eqi 'font\.family:\s*"(Inter|Roboto|Montserrat|Poppins)"' "$QML"; then
		printf 'FALHA %s usa fonte que nao existe no trixie (Inter/Roboto/Montserrat/Poppins)\n' "$QML"
		fail=1
	else
		printf 'ok    %s nao usa fonte indisponivel no trixie\n' "$QML"
	fi
fi

# 3) branding.desc.in: YAML valido e slideshowAPI 1.
if [ ! -s "$DESC" ]; then
	printf 'FALHA %s (ausente ou vazio)\n' "$DESC"
	fail=1
else
	if ! "$PYTHON" - "$DESC" <<'PY'
import sys

try:
    import yaml
except ImportError:
    print("FALHA PyYAML ausente (necessario para validar branding.desc.in)")
    raise SystemExit(1)

path = sys.argv[1]
try:
    with open(path, encoding="utf-8") as handle:
        data = yaml.safe_load(handle)
except Exception as exc:  # noqa: BLE001 - queremos a mensagem crua
    print("FALHA %s nao e YAML valido: %s" % (path, exc))
    raise SystemExit(1)

fail = 0
if not isinstance(data, dict):
    print("FALHA %s nao e um mapa YAML" % path)
    raise SystemExit(1)
print("ok    %s e YAML valido" % path)

api = data.get("slideshowAPI")
if api == 1:
    print("ok    %s slideshowAPI: 1" % path)
else:
    print("FALHA %s slideshowAPI=%r (esperado 1)" % (path, api))
    fail = 1

if data.get("slideshow") == "show.qml":
    print("ok    %s slideshow: show.qml" % path)
else:
    print("FALHA %s slideshow=%r (esperado show.qml)" % (path, data.get("slideshow")))
    fail = 1

raise SystemExit(fail)
PY
	then
		fail=1
	fi
fi

exit "$fail"
