#!/usr/bin/env python3
"""Gera a identidade visual da Roseus Linux."""

from __future__ import annotations

import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
BRANDING = ROOT / "overlay/includes.chroot/usr/share/calamares/branding/roseus"
BACKGROUNDS = ROOT / "overlay/includes.chroot/usr/share/backgrounds/roseus"
PIXMAPS = ROOT / "overlay/includes.chroot/usr/share/pixmaps"
ICONS = ROOT / "overlay/includes.chroot/usr/share/icons/hicolor/256x256/apps"
# Splash de boot: o live-build copia config/bootloaders/* para a ISO e, se o
# destino nao traz splash.png, o estagio binary_bootloader_splash desenha o do
# Debian por cima.
GRUB_PC = ROOT / "overlay/bootloaders/grub-pc"
SYSLINUX_COMMON = ROOT / "overlay/bootloaders/syslinux_common"
GRUB_INSTALLED = ROOT / "overlay/includes.chroot/boot/grub"

PLUM_DARK = (26, 15, 22)
PLUM = (58, 29, 45)
ROSE_DEEP = (142, 47, 90)
ROSE = (233, 120, 160)
ROSE_LIGHT = (255, 196, 214)
CREAM = (247, 240, 242)
MUTED = (196, 160, 178)

FONT_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
FONT_REGULAR = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"


def font(path: str, size: int) -> ImageFont.FreeTypeFont:
    try:
        return ImageFont.truetype(path, size)
    except OSError:
        return ImageFont.load_default(size=size)


def mix(a: tuple[int, int, int], b: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))  # type: ignore[return-value]


def gradient(size: tuple[int, int], top: tuple[int, int, int], bottom: tuple[int, int, int]) -> Image.Image:
    width, height = size
    img = Image.new("RGB", size)
    draw = ImageDraw.Draw(img)
    for y in range(height):
        t = (y / max(height - 1, 1)) ** 0.9
        draw.line([(0, y), (width, y)], fill=mix(top, bottom, t))
    return img


def glow(img: Image.Image, center: tuple[int, int], radius: int, color: tuple[int, int, int], strength: int) -> None:
    mask = Image.new("L", img.size, 0)
    ImageDraw.Draw(mask).ellipse(
        [center[0] - radius, center[1] - radius, center[0] + radius, center[1] + radius],
        fill=strength,
    )
    mask = mask.filter(ImageFilter.GaussianBlur(radius / 2.2))
    img.paste(Image.new("RGB", img.size, color), (0, 0), mask)


def draw_rose(draw: ImageDraw.ImageDraw, cx: float, cy: float, radius: float, petals: int = 5, rings: int = 9) -> None:
    steps = 720
    for i in range(rings):
        scale = 1.0 - i * 0.09
        phase = i * 0.22
        color = mix(ROSE_DEEP, ROSE_LIGHT, i / max(rings - 1, 1))
        width = max(1, round(5 * (1 - i / (rings + 2))))
        points = []
        for s in range(steps + 1):
            theta = 2 * math.pi * s / steps
            r = radius * scale * math.cos(petals * theta + phase)
            points.append((cx + r * math.cos(theta), cy + r * math.sin(theta)))
        draw.line(points, fill=color + (255,), width=width, joint="curve")
    dot = max(2, round(radius * 0.06))
    draw.ellipse([cx - dot, cy - dot, cx + dot, cy + dot], fill=ROSE_LIGHT + (255,))


def draw_rose_filled(draw: ImageDraw.ImageDraw, cx: float, cy: float, radius: float, petals: int = 5, layers: int = 4) -> None:
    steps = 720
    for i in range(layers):
        scale = 1.0 - i * 0.22
        color = mix(ROSE_DEEP, ROSE_LIGHT, i / max(layers - 1, 1))
        points = []
        for s in range(steps + 1):
            theta = 2 * math.pi * s / steps
            r = radius * scale * abs(math.cos(petals * theta / 2))
            points.append((cx + r * math.cos(theta), cy + r * math.sin(theta)))
        draw.polygon(points, fill=color + (255,))
    dot = max(2, round(radius * 0.07))
    draw.ellipse([cx - dot, cy - dot, cx + dot, cy + dot], fill=ROSE_LIGHT + (255,))


def spaced_text(
    draw: ImageDraw.ImageDraw,
    xy: tuple[float, float],
    text: str,
    fnt: ImageFont.FreeTypeFont,
    fill: tuple[int, int, int, int],
    spacing: float = 0,
) -> None:
    x, y = xy
    for char in text:
        draw.text((x, y), char, font=fnt, fill=fill)
        x += draw.textlength(char, font=fnt) + spacing


def make_wallpaper(size: tuple[int, int] = (1920, 1080)) -> Image.Image:
    width, height = size
    img = gradient(size, PLUM_DARK, PLUM)
    glow(img, (int(width * 0.74), int(height * 0.5)), int(height * 0.58), (96, 32, 66), 150)

    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)

    for x in range(0, width, 64):
        for y in range(0, height, 64):
            draw.point((x, y), fill=(255, 255, 255, 14))

    cx, cy = int(width * 0.74), int(height * 0.5)
    for r in range(int(height * 0.3), int(height * 0.56), 44):
        draw.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(255, 255, 255, 16), width=1)

    draw_rose(draw, cx, cy, height * 0.36)

    margin = int(width * 0.078)
    title_font = font(FONT_BOLD, int(height * 0.155))
    eyebrow_font = font(FONT_BOLD, int(height * 0.028))
    tagline_font = font(FONT_REGULAR, int(height * 0.043))
    small_font = font(FONT_REGULAR, int(height * 0.024))

    spaced_text(draw, (margin, height * 0.3), "ROSEUS LINUX", eyebrow_font, ROSE + (255,), spacing=int(height * 0.012))
    draw.text((margin, height * 0.35), "Roseus", font=title_font, fill=CREAM + (255,))
    draw.text((margin, height * 0.55), "Linux para quem constrói.", font=tagline_font, fill=MUTED + (255,))
    draw.line([(margin, height * 0.68), (margin + width * 0.1, height * 0.68)], fill=ROSE + (255,), width=3)
    draw.text((margin, height * 0.71), "Debian trixie · Cinnamon · desenvolvimento", font=small_font, fill=ROSE_LIGHT + (255,))

    return Image.alpha_composite(img.convert("RGBA"), layer).convert("RGB")


def make_welcome(size: tuple[int, int] = (800, 450)) -> Image.Image:
    width, height = size
    img = gradient(size, PLUM_DARK, PLUM)
    glow(img, (int(width * 0.76), int(height * 0.5)), int(height * 0.6), (96, 32, 66), 150)

    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    cx, cy = int(width * 0.76), int(height * 0.5)
    draw_rose(draw, cx, cy, height * 0.33)

    margin = int(width * 0.07)
    draw.text((margin, height * 0.31), "Roseus", font=font(FONT_BOLD, int(height * 0.16)), fill=CREAM + (255,))
    draw.text((margin, height * 0.53), "Linux para quem constrói.", font=font(FONT_REGULAR, int(height * 0.045)), fill=MUTED + (255,))
    draw.text((margin, height * 0.64), "Debian trixie · Cinnamon", font=font(FONT_REGULAR, int(height * 0.032)), fill=ROSE_LIGHT + (255,))

    return Image.alpha_composite(img.convert("RGBA"), layer).convert("RGB")


def make_mark(size: int) -> Image.Image:
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    pad = max(2, size // 32)
    draw.ellipse([pad, pad, size - pad, size - pad], fill=PLUM_DARK + (255,))
    draw.ellipse([pad, pad, size - pad, size - pad], outline=ROSE_DEEP + (255,), width=max(1, size // 40))
    draw_rose_filled(draw, size / 2, size / 2, size * 0.36)
    return img


def main() -> None:
    for directory in (BRANDING, BACKGROUNDS, PIXMAPS, ICONS, GRUB_PC, SYSLINUX_COMMON, GRUB_INSTALLED):
        directory.mkdir(parents=True, exist_ok=True)

    wallpaper = make_wallpaper()
    wallpaper.save(BACKGROUNDS / "roseus-wallpaper.png", optimize=True)
    wallpaper.save(BRANDING / "wallpaper.png", optimize=True)

    # A mesma arte do desktop, nas resolucoes que o GRUB e o syslinux esperam,
    # e uma copia em /boot/grub para o GRUB do sistema instalado.
    make_wallpaper((800, 600)).save(GRUB_PC / "splash.png", optimize=True)
    make_wallpaper((640, 480)).save(SYSLINUX_COMMON / "splash.png", optimize=True)
    wallpaper.save(GRUB_INSTALLED / "roseus-wallpaper.png", optimize=True)

    make_welcome().save(BRANDING / "welcome.png", optimize=True)

    logo = make_mark(256)
    logo.save(BRANDING / "logo.png", optimize=True)
    logo.save(PIXMAPS / "roseus-logo.png", optimize=True)
    logo.save(ICONS / "roseus.png", optimize=True)
    make_mark(128).save(BRANDING / "productIcon.png", optimize=True)

    print(f"assets gerados em {BRANDING.parent}")


if __name__ == "__main__":
    main()
