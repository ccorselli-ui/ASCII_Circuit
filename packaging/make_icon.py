"""Draws the app icon (blue rounded square with a white resistor zigzag).

Usage: python3 -I packaging/make_icon.py <output-dir>
Writes icon-1024.png, icon-256.png and icon.ico into <output-dir>.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

SS = 4  # supersampling for smooth edges
SIZE = 1024


def draw(size: int) -> Image.Image:
    s = size * SS
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # macOS-style margins: the square fills ~80 % of the canvas.
    m = int(s * 0.10)
    r = int(s * 0.18)
    # Vertical gradient from a lighter to the accent blue.
    top, bottom = (0x4A, 0x8F, 0xF0), (0x23, 0x66, 0xC8)
    grad = Image.new("RGBA", (s, s))
    gd = ImageDraw.Draw(grad)
    for y in range(s):
        t = y / (s - 1)
        c = tuple(int(top[i] + (bottom[i] - top[i]) * t) for i in range(3)) + (255,)
        gd.line([(0, y), (s, y)], fill=c)
    mask = Image.new("L", (s, s), 0)
    ImageDraw.Draw(mask).rounded_rectangle([m, m, s - m, s - m], radius=r, fill=255)
    img.paste(grad, (0, 0), mask)
    # Hairline highlight along the top edge.
    d.rounded_rectangle([m, m, s - m, s - m], radius=r, outline=(255, 255, 255, 40), width=max(2, s // 256))

    # Resistor zigzag, as in the app's logo.
    x0, x1 = s * 0.24, s * 0.76
    y = s * 0.5
    w = x1 - x0
    h = w * 0.22
    pts = [
        (x0, y), (x0 + w * 0.2, y), (x0 + w * 0.3, y - h), (x0 + w * 0.43, y + h),
        (x0 + w * 0.57, y - h), (x0 + w * 0.7, y + h), (x0 + w * 0.8, y), (x1, y),
    ]
    lw = int(s * 0.045)
    d.line(pts, fill=(255, 255, 255, 255), width=lw, joint="curve")
    for p in (pts[0], pts[-1]):
        d.ellipse([p[0] - lw / 2, p[1] - lw / 2, p[0] + lw / 2, p[1] + lw / 2], fill=(255, 255, 255, 255))
    # Small ASCII hint: two dots like wire ends.
    dot = lw * 0.9
    for p in (pts[0], pts[-1]):
        cx = p[0] + (-1 if p is pts[0] else 1) * lw * 1.6
        d.ellipse([cx - dot / 2, y - dot / 2, cx + dot / 2, y + dot / 2], outline=(255, 255, 255, 220), width=max(2, lw // 3))
    return img.resize((size, size), Image.LANCZOS)


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    big = draw(SIZE)
    big.save(out / "icon-1024.png")
    big.resize((256, 256), Image.LANCZOS).save(out / "icon-256.png")
    big.save(out / "icon.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])


if __name__ == "__main__":
    main()
