"""Draws the background of the macOS disk image (the "drag to Applications" window).

A light canvas with the app's dot grid, an ASCII arrow in the accent blue
between the two icon positions, and a short caption. Finder draws the icon
labels in black, so the background stays light in both macOS themes.

Usage: python3 -I packaging/macos/make_dmg_background.py <fonts-dir> <output-dir>
Writes dmg-background.png (640 x 400) and dmg-background@2x.png (1280 x 800).
Combine them for Retina screens with:
  tiffutil -cathidpicheck dmg-background.png dmg-background@2x.png -out dmg-background.tiff

The layout must match packaging/macos/dmg-settings.py (window size, icon positions).
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

W, H = 640, 400                 # window content size in points
APP_X, APPS_X, ICON_Y = 170, 470, 185   # icon centres, same as dmg-settings.py

BG = (0xF5, 0xF7, 0xFA)
DOT = (0xD3, 0xD9, 0xE1)
ACCENT = (0x2F, 0x7C, 0xEB)
MUTED = (0x5B, 0x64, 0x72)


def draw(scale: int, fonts: Path) -> Image.Image:
    img = Image.new("RGB", (W * scale, H * scale), BG)
    d = ImageDraw.Draw(img)
    mono = ImageFont.truetype(str(fonts / "JetBrainsMono-Regular.ttf"), 30 * scale)
    sans = ImageFont.truetype(str(fonts / "Inter-SemiBold.ttf"), 15 * scale)

    # Text placed centred on a point; its box (in points, with a margin) keeps the grid clear.
    texts = [
        ("------>", mono, ACCENT, (APP_X + APPS_X) / 2, ICON_Y),
        ("Drag ASCII Circuit into Applications", sans, MUTED, W / 2, 330),
    ]
    placed, keep_clear = [], []
    for text, font, fill, cx, cy in texts:
        box = d.textbbox((0, 0), text, font=font)
        tw, th = box[2] - box[0], box[3] - box[1]
        x, y = cx * scale - tw / 2 - box[0], cy * scale - th / 2 - box[1]
        placed.append((x, y, text, font, fill))
        m = 8
        keep_clear.append((cx - tw / scale / 2 - m, cy - th / scale / 2 - m, cx + tw / scale / 2 + m, cy + th / scale / 2 + m))

    # Dot grid, like the drawing canvas; whole dots are left out around the text.
    step = 20
    r = 1.1 * scale
    for y in range(step // 2, H, step):
        for x in range(step // 2, W, step):
            if any(x0 <= x <= x1 and y0 <= y <= y1 for x0, y0, x1, y1 in keep_clear):
                continue
            cx, cy = x * scale, y * scale
            d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=DOT)

    for x, y, text, font, fill in placed:
        d.text((x, y), text, font=font, fill=fill)
    return img


def main() -> None:
    fonts, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    draw(1, fonts).save(out / "dmg-background.png")
    draw(2, fonts).save(out / "dmg-background@2x.png")


if __name__ == "__main__":
    main()
