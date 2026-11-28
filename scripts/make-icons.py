#!/usr/bin/env python3
"""Draw the app icon (the in-app logo from ui/icons.rs on a dark tile).

Writes packaging/icons/daedalus.svg, daedalus-{16..1024}.png and
daedalus.ico. Run again only when the logo changes; the outputs are
committed so packaging needs no image tools. Needs Pillow.
"""
from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "packaging" / "icons"
BG = (30, 31, 34, 255)        # theme BG_EDITOR-like dark tile
ACCENT = (224, 164, 88, 255)  # theme::ACCENT #E0A458
FAINT = (224, 164, 88, 128)


def quad(p0, p1, p2, n=24):
    """Points of a quadratic Bezier."""
    return [
        (
            (1 - t) ** 2 * p0[0] + 2 * (1 - t) * t * p1[0] + t * t * p2[0],
            (1 - t) ** 2 * p0[1] + 2 * (1 - t) * t * p1[1] + t * t * p2[1],
        )
        for t in (i / n for i in range(n + 1))
    ]


# The logo in its 24-unit box (same coordinates as icons.rs).
D_PATH = (
    [(6, 17), (6, 7), (14, 7)]
    + quad((14, 7), (18, 7), (18, 11))[1:]
    + quad((18, 11), (18, 15), (14, 15))[1:]
    + [(10, 15), (10, 11)]
)


def draw(size: int) -> Image.Image:
    ss = 4  # supersample for smooth edges
    s = size * ss
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    pad = s * 0.06
    d.rounded_rectangle([pad, pad, s - pad, s - pad], radius=s * 0.2, fill=BG)
    # Map the 24-unit logo box into the tile with a margin.
    box0, box = s * 0.16, s * 0.68 / 20  # logo spans units 2..22
    pt = lambda x, y: (box0 + (x - 2) * box, box0 + (y - 2) * box)
    w = lambda units: max(1, round(units * box))
    d.rounded_rectangle([pt(2, 2), pt(22, 22)], radius=4 * box, outline=ACCENT, width=w(1.4))
    pts = [pt(*p) for p in D_PATH]
    r = w(1.8) / 2
    d.line(pts, fill=ACCENT, width=w(1.8))
    for x, y in pts:  # round joints and caps
        d.ellipse([x - r, y - r, x + r, y + r], fill=ACCENT)
    for a, b in (((4, 4), (9, 9)), ((20, 4), (15, 9))):
        d.line([pt(*a), pt(*b)], fill=FAINT, width=w(1.0))
    return img.resize((size, size), Image.LANCZOS)


def svg() -> str:
    path = " ".join(
        ("M" if i == 0 else "L") + f"{x:.2f} {y:.2f}" for i, (x, y) in enumerate(D_PATH)
    )
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="512" height="512">
  <rect x="-1.5" y="-1.5" width="27" height="27" rx="5.5" fill="#1E1F22"/>
  <g fill="none" stroke="#E0A458" stroke-linecap="round" stroke-linejoin="round">
    <rect x="2" y="2" width="20" height="20" rx="4" stroke-width="1.4"/>
    <path d="{path}" stroke-width="1.8"/>
    <path d="M4 4 L9 9 M20 4 L15 9" stroke-width="1" stroke-opacity="0.5"/>
  </g>
</svg>
"""


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "daedalus.svg").write_text(svg())
    sizes = [16, 32, 48, 64, 128, 256, 512, 1024]
    images = {n: draw(n) for n in sizes}
    for n, im in images.items():
        im.save(OUT / f"daedalus-{n}.png")
    images[256].save(OUT / "daedalus.ico", sizes=[(n, n) for n in (16, 32, 48, 64, 128, 256)])
    print(f"icons written to {OUT}")


if __name__ == "__main__":
    main()
