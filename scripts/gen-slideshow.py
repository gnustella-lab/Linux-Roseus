#!/usr/bin/env python3
"""Gera os slides 1280x720 do instalador Calamares a partir de capturas reais.

Entrada:  resources/slideshow/src/*.png  (capturas feitas no sistema live/Xephyr)
Saida:    overlay/includes.chroot/usr/share/calamares/branding/roseus/slides/slide-0N.png

Cada slide e composto com:
  - fundo na paleta Roseus (gradiente, brilho, grade de pontos e rosa), desenhado
    pelas MESMAS funcoes de scripts/gen-assets.py (importado via importlib porque
    o caminho do repo tem espacos);
  - cabecalho: marca, "ROSEUS LINUX · CENTIFOLIA", titulo do slide e contador;
  - a captura dentro de uma moldura de janela (barra de titulo, botoes, sombra);
  - faixa inferior escura onde o show.qml desenha a legenda em Text.

A legenda em pt-BR NAO e queimada no PNG por padrao: ela vive no show.qml para
ficar nitida em qualquer tamanho de janela. `--burn-captions` desenha a legenda
tambem na imagem (util para previa/README), mas gera texto duplicado quando o
show.qml e usado - por isso o padrao e desligado.

Deterministico: mesma entrada -> mesmos bytes (sem data, sem metadados volateis,
compressao PNG fixa). Idempotente: sobrescreve o destino. Sem rede.

Uso:
    python3 scripts/gen-slideshow.py
    python3 scripts/gen-slideshow.py --allow-missing   # painel "captura pendente"
    python3 scripts/gen-slideshow.py --burn-captions   # previa com legenda no PNG
"""

from __future__ import annotations

import argparse
import importlib.util
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SRC = ROOT / "resources/slideshow/src"
DEFAULT_OUT = ROOT / "overlay/includes.chroot/usr/share/calamares/branding/roseus/slides"

WIDTH, HEIGHT = 1280, 720
SHOT_W, SHOT_H = 960, 540  # 16:9
PAD = 6
TITLEBAR = 30
FOOTER_H = 54


def _load_assets():
    """Importa scripts/gen-assets.py como modulo (o caminho tem espacos)."""
    path = ROOT / "scripts/gen-assets.py"
    spec = importlib.util.spec_from_file_location("roseus_gen_assets", path)
    if spec is None or spec.loader is None:  # pragma: no cover - ambiente quebrado
        raise SystemExit(f"nao consegui carregar {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


assets = _load_assets()
PLUM_DARK = assets.PLUM_DARK
PLUM = assets.PLUM
ROSE_DEEP = assets.ROSE_DEEP
ROSE = assets.ROSE
ROSE_LIGHT = assets.ROSE_LIGHT
CREAM = assets.CREAM
MUTED = assets.MUTED

# Ordem dos slides: arquivo de saida, captura de origem, titulo, legenda (pt-BR),
# rotulo da barra de titulo da moldura.
SLIDES = [
    {
        "file": "slide-01.png",
        "src": "01-desktop.png",
        "title": "Área de trabalho",
        "caption": "Cinnamon com o tema Roseus: papel de parede, painel e ícones próprios.",
        "window": "nemo — Área de trabalho",
        # Captura de tela inteira: nao levar barra de titulo.
        "fullscreen": True,
    },
    {
        "file": "slide-02.png",
        "src": "02-menu.png",
        "title": "Menu de aplicativos",
        "caption": "O menu do Cinnamon com os ícones do tema e os aplicativos do dia a dia.",
        "window": "cinnamon — Menu",
        # O menu abre a partir do painel: e uma tela, nao uma janela.
        "fullscreen": True,
    },
    {
        "file": "slide-03.png",
        "src": "03-welcome.png",
        "title": "Boas-vindas à Roseus",
        "caption": "Drivers, aplicativos, atalhos e informações da distro em um só lugar.",
        "window": "roseus-welcome — Início",
    },
    {
        "file": "slide-04.png",
        "src": "04-temas.png",
        "title": "Aparência do sistema",
        "caption": "O tema Roseus selecionado em Temas, com a paleta rosa em toda a interface.",
        "window": "cinnamon-settings — Temas",
    },
    {
        "file": "slide-05.png",
        "src": "05-arquivos.png",
        "title": "Arquivos",
        "caption": "O Nemo na pasta pessoal, com as pastas e os ícones do tema Roseus.",
        "window": "nemo — /home/roseus",
        # O Nemo ja esta desenhado DENTRO da captura do desktop.
        "fullscreen": True,
    },
]


def backdrop() -> Image.Image:
    """Fundo 1280x720 na paleta Roseus, no estilo de gen-assets.py."""
    img = assets.gradient((WIDTH, HEIGHT), PLUM_DARK, PLUM)
    assets.glow(img, (int(WIDTH * 0.72), int(HEIGHT * 0.42)), int(HEIGHT * 0.7), (96, 32, 66), 150)

    layer = Image.new("RGBA", (WIDTH, HEIGHT), (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)

    for x in range(0, WIDTH, 64):
        for y in range(0, HEIGHT, 64):
            draw.point((x, y), fill=(255, 255, 255, 14))

    for r in range(int(HEIGHT * 0.30), int(HEIGHT * 0.62), 44):
        draw.ellipse(
            [WIDTH - 120 - r, 40 - r, WIDTH - 120 + r, 40 + r],
            outline=(255, 255, 255, 14),
            width=1,
        )

    # Rosa grande e discreta no canto inferior direito.
    rose_layer = Image.new("RGBA", (WIDTH, HEIGHT), (0, 0, 0, 0))
    assets.draw_rose(ImageDraw.Draw(rose_layer), WIDTH - 46, HEIGHT - 30, 190)
    rose_layer.putalpha(Image.eval(rose_layer.getchannel("A"), lambda v: v // 4))
    layer = Image.alpha_composite(layer, rose_layer)

    # Faixa inferior: fundo liso para a legenda desenhada pelo show.qml.
    draw.rectangle([0, HEIGHT - FOOTER_H, WIDTH, HEIGHT], fill=PLUM_DARK + (235,))
    draw.line([(0, HEIGHT - FOOTER_H), (WIDTH, HEIGHT - FOOTER_H)], fill=ROSE_DEEP + (200,), width=2)

    return Image.alpha_composite(img.convert("RGBA"), layer).convert("RGB")


def missing_panel(width: int, height: int, name: str) -> Image.Image:
    """Painel explicito para captura ausente (nao simula interface)."""
    img = Image.new("RGB", (width, height), PLUM_DARK)
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, width - 1, height - 1], outline=ROSE_DEEP, width=2)
    f_big = assets.font(assets.FONT_BOLD, 26)
    f_small = assets.font(assets.FONT_REGULAR, 16)
    text = "Captura pendente"
    draw.text(((width - draw.textlength(text, font=f_big)) / 2, height / 2 - 34), text, font=f_big, fill=ROSE_LIGHT)
    sub = f"{name} ainda não foi capturado no sistema live"
    draw.text(((width - draw.textlength(sub, font=f_small)) / 2, height / 2 + 8), sub, font=f_small, fill=MUTED)
    return img


def fit_shot(path: Path) -> Image.Image:
    """Abre a captura, recorta o centro para 16:9 e reduz para 960x540."""
    shot = Image.open(path).convert("RGB")
    if shot.size != (SHOT_W, SHOT_H):
        target = SHOT_W / SHOT_H
        w, h = shot.size
        if w / h > target:
            new_w = round(h * target)
            left = (w - new_w) // 2
            shot = shot.crop((left, 0, left + new_w, h))
        else:
            new_h = round(w / target)
            top = (h - new_h) // 2
            shot = shot.crop((0, top, w, top + new_h))
        shot = shot.resize((SHOT_W, SHOT_H), Image.Resampling.LANCZOS)
    return shot


def frame_fullscreen(shot: Image.Image) -> Image.Image:
    """Moldura fina para uma captura de TELA INTEIRA (desktop).

    O slide 01 mostra o desktop com o painel do Cinnamon; vestir isso com uma
    barra de titulo de janela (como o `window_frame` faz) mente sobre o que a
    captura e: um desktop nao mora dentro de uma janela do Nemo. Aqui e so uma
    borda de 2px, sem barra de titulo e sem botoes.
    """
    frame_w = SHOT_W + PAD * 2
    frame_h = SHOT_H + PAD * 2
    frame = Image.new("RGBA", (frame_w, frame_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(frame)
    draw.rounded_rectangle([0, 0, frame_w - 1, frame_h - 1], radius=12, fill=PLUM_DARK + (255,))
    draw.rounded_rectangle(
        [0, 0, frame_w - 1, frame_h - 1], radius=12, outline=ROSE_DEEP + (255,), width=2
    )
    frame.paste(shot, (PAD, PAD))
    return frame


def window_frame(shot: Image.Image, label: str) -> Image.Image:
    """Moldura de janela: borda, barra de titulo com botoes e a captura."""
    frame_w = SHOT_W + PAD * 2
    frame_h = SHOT_H + PAD * 2 + TITLEBAR
    frame = Image.new("RGBA", (frame_w, frame_h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(frame)

    draw.rounded_rectangle([0, 0, frame_w - 1, frame_h - 1], radius=12, fill=PLUM_DARK + (255,))
    draw.rounded_rectangle([0, 0, frame_w - 1, frame_h - 1], radius=12, outline=ROSE_DEEP + (255,), width=2)

    draw.rounded_rectangle([0, 0, frame_w - 1, TITLEBAR + 12], radius=12, fill=PLUM + (255,))
    draw.rectangle([0, TITLEBAR, frame_w - 1, TITLEBAR + 11], fill=PLUM + (255,))
    draw.line([(0, TITLEBAR), (frame_w - 1, TITLEBAR)], fill=ROSE_DEEP + (255,), width=1)

    button_y = TITLEBAR // 2
    for i, color in enumerate((ROSE_DEEP, ROSE, ROSE_LIGHT)):
        cx = 20 + i * 20
        draw.ellipse([cx - 5, button_y - 5, cx + 5, button_y + 5], fill=color + (255,))

    label_font = assets.font(assets.FONT_REGULAR, 14)
    label_w = draw.textlength(label, font=label_font)
    draw.text(((frame_w - label_w) / 2, button_y - 9), label, font=label_font, fill=MUTED + (255,))

    frame.paste(shot, (PAD, TITLEBAR + PAD))
    draw.rectangle(
        [PAD - 1, TITLEBAR + PAD - 1, PAD + SHOT_W, TITLEBAR + PAD + SHOT_H],
        outline=ROSE_DEEP + (255,),
        width=1,
    )
    return frame


def compose(slide: dict, shot: Image.Image, index: int, burn_captions: bool) -> Image.Image:
    canvas = backdrop()
    draw = ImageDraw.Draw(canvas)

    # Cabecalho: marca, sobretitulo, titulo e contador.
    assets.draw_rose_filled(draw, 72, 50, 16)
    assets.spaced_text(
        draw, (100, 20), "ROSEUS LINUX · CENTIFOLIA", assets.font(assets.FONT_BOLD, 11), MUTED + (255,), spacing=2
    )
    draw.text((100, 36), slide["title"], font=assets.font(assets.FONT_BOLD, 30), fill=CREAM)

    counter_font = assets.font(assets.FONT_BOLD, 14)
    counter = f"{index + 1:02d} / {len(SLIDES):02d}"
    draw.text((WIDTH - 96 - draw.textlength(counter, font=counter_font), 46), counter, font=counter_font, fill=ROSE)

    # Janela com a captura, centralizada. O slide marcado com
    # "fullscreen": True e uma captura de tela inteira (desktop) e recebe so a
    # borda; os outros sao janelas de app e levam barra de titulo.
    if slide.get("fullscreen"):
        frame = frame_fullscreen(shot)
    else:
        frame = window_frame(shot, slide["window"])
    fx = (WIDTH - frame.width) // 2
    fy = 88 if not slide.get("fullscreen") else 92

    shadow = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle(
        [fx + 6, fy + 10, fx + frame.width + 6, fy + frame.height + 10], radius=14, fill=(0, 0, 0, 150)
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(16))
    canvas = Image.alpha_composite(canvas.convert("RGBA"), shadow).convert("RGB")
    canvas.paste(frame, (fx, fy), frame)
    draw = ImageDraw.Draw(canvas)

    # Rodape: marcador de rosa e assinatura. A legenda (show.qml) entra a esquerda.
    footer_y = HEIGHT - FOOTER_H
    assets.draw_rose_filled(draw, 100, footer_y + FOOTER_H // 2, 6)
    if burn_captions:
        draw.text(
            (118, footer_y + 14), slide["caption"], font=assets.font(assets.FONT_REGULAR, 17), fill=CREAM
        )
    else:
        draw.text(
            (118, footer_y + 18), "Roseus Linux 0.3.0 · Centifolia", font=assets.font(assets.FONT_REGULAR, 15), fill=MUTED
        )

    brand_font = assets.font(assets.FONT_REGULAR, 12)
    brand = "Debian trixie · Cinnamon"
    draw.text((WIDTH - 96 - draw.textlength(brand, font=brand_font), footer_y + 20), brand, font=brand_font, fill=ROSE_LIGHT)

    return canvas


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Gera os slides 1280x720 do instalador Roseus.")
    parser.add_argument("--src", type=Path, default=DEFAULT_SRC, help="diretorio das capturas")
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT, help="diretorio de saida")
    parser.add_argument(
        "--allow-missing",
        action="store_true",
        help="gera painel 'captura pendente' em vez de falhar quando falta um PNG",
    )
    parser.add_argument(
        "--burn-captions",
        action="store_true",
        help="desenha a legenda no PNG (previa); nao use junto com o show.qml",
    )
    args = parser.parse_args(argv)

    missing = [slide["src"] for slide in SLIDES if not (args.src / slide["src"]).is_file()]
    if missing and not args.allow_missing:
        print("faltam capturas em %s:" % args.src, file=sys.stderr)
        for name in missing:
            print("  - %s" % name, file=sys.stderr)
        print("capture de novo, ou use --allow-missing para ver o layout.", file=sys.stderr)
        return 1

    args.out.mkdir(parents=True, exist_ok=True)
    for index, slide in enumerate(SLIDES):
        source = args.src / slide["src"]
        shot = fit_shot(source) if source.is_file() else missing_panel(SHOT_W, SHOT_H, slide["src"])
        image = compose(slide, shot, index, args.burn_captions)
        image.save(args.out / slide["file"], format="PNG", optimize=True)
        print("ok    %s" % (args.out / slide["file"]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
