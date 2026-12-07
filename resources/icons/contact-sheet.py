#!/usr/bin/python3
"""Monta uma folha de contato dos icones do tema, antes/depois do Fluent.

Uso:
    /usr/bin/python3 resources/icons/contact-sheet.py antes/ depois/ saida.png

Cada linha e um contexto, cada coluna um nome. Renderiza com rsvg-convert num
fundo escuro, do jeito que o Cinnamon escuro mostra, para o traco fino do
Fluent nao sumir no branco.
"""
import os
import subprocess
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFont

CELL = 64
PAD = 10
LABEL_H = 14
BG = (32, 30, 34)
FG = (235, 230, 240)

# um punhado de nomes que o usuario realmente ve no desktop
AMOSTRA = {
    "places": ["folder", "folder-open", "user-home", "user-trash", "user-desktop",
               "folder-download", "folder-documents", "folder-pictures",
               "folder-music", "folder-videos", "network-workgroup", "start-here"],
    "devices": ["computer", "drive-harddisk", "drive-cdrom", "printer",
                "audio-speakers", "camera", "network-wired", "network-wireless",
                "media-flash", "input-mouse", "video-display", "phone-symbolic"],
    "status": ["dialog-error", "dialog-warning", "dialog-information",
               "dialog-question", "dialog-password-symbolic",
               "battery-level-100-symbolic", "battery-level-50-symbolic",
               "battery-level-20-symbolic", "network-wireless-signal-excellent-symbolic",
               "network-offline", "audio-status-volume-high-symbolic",
               "audio-status-microphone-muted-symbolic"],
    "actions": ["system-shutdown", "system-reboot", "system-log-out",
                "system-lock-screen", "mail-send-receive", "mail-mark-junk",
                "window-minimize-symbolic", "window-maximize-symbolic", "stop"],
    "categories": ["applications-internet", "applications-multimedia",
                   "applications-graphics", "applications-office",
                   "applications-development", "applications-system",
                   "applications-utilities", "gnome-control-center",
                   "cs-network", "cs-printer", "cs-keyboard", "cs-fonts"],
}

TAM = 48


def acha(theme_dir, ctx, nome, tam=TAM):
    for d in (f"{ctx}/{tam}", f"{ctx}/scalable", f"{ctx}/24"):
        for ext in (".svg", ".png"):
            p = os.path.join(theme_dir, d, nome + ext)
            if os.path.isfile(p):
                return p
    return None


def render(caminho, tam=TAM):
    if caminho is None:
        return None
    if caminho.endswith(".png"):
        return Image.open(caminho).convert("RGBA").resize((tam, tam), Image.Resampling.LANCZOS)
    with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as tmp:
        out = tmp.name
    try:
        subprocess.run(["rsvg-convert", "-w", str(tam), "-h", str(tam),
                        "-b", "none", caminho, "-o", out],
                       check=True, capture_output=True)
        return Image.open(out).convert("RGBA")
    except Exception:
        return None
    finally:
        if os.path.exists(out):
            os.unlink(out)


def main():
    antes, depois, saida = sys.argv[1], sys.argv[2], sys.argv[3]
    linhas = [c for c in AMOSTRA if AMOSTRA[c]]
    cols = max(len(v) for v in AMOSTRA.values())

    W = PAD + cols * (CELL + PAD)
    H = PAD + len(linhas) * (CELL + LABEL_H + PAD)
    img = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(img)
    try:
        fonte = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 9)
    except Exception:
        fonte = ImageFont.load_default()

    for r, ctx in enumerate(linhas):
        for c, nome in enumerate(AMOSTRA[ctx]):
            x = PAD + c * (CELL + PAD)
            y = PAD + r * (CELL + LABEL_H + PAD)
            # metade esquerda do quadrado: antes; direita: depois
            # cada icone ocupa a SUA metade, reduzido a metade — desenhar os
            # dois em tamanho cheio no mesmo quadrado fazia um cobrir o outro
            # e a folha parecia ter celulas vazias.
            # acha() recebe o diretorio de tamanho como 4o argumento; passar o
            # tamanho do render como 2o posicional fazia acha() procurar
            # places/30/, que nao existe, e toda metade "depois" saia vazia.
            # acha() escolhe o diretorio pelo tamanho que RECEBE (4o arg), entao
            # passar o tamanho do render como 2o posicional fazia acha() procurar
            # places/30/ - inexistente - e toda metade "depois" saia vazia.
            # acha() fica no tamanho nativo (48) e o encolhimento e do render().
            meio = CELL // 2 - 2
            ia = render(acha(antes, ctx, nome), tam=meio)
            idp = render(acha(depois, ctx, nome), tam=meio)
            if ia:
                img.paste(ia, (x + 1, y + (CELL - meio) // 2), ia)
            if idp:
                img.paste(idp, (x + CELL // 2 + 1, y + (CELL - meio) // 2), idp)
            d.rectangle([x, y, x + CELL - 1, y + CELL - 1], outline=(70, 65, 75))
            d.line([x + CELL // 2, y, x + CELL // 2, y + CELL], fill=(70, 65, 75))
            d.text((x, y + CELL + 2), nome[:20], fill=FG, font=fonte)

    img.save(saida)
    print(f"{saida}  {W}x{H}  (esquerda=antes, direita=depois)")


if __name__ == "__main__":
    main()
