#!/usr/bin/env python3
"""Draw the app icon: the Daedalus Labyrinth Tile.

The shapes come from the brand kit (DaedalusIDEs/media/brand/build.py, also
web/site/src/lib/labyrinth.ts): a rounded tile, the one path through the
maze, and its centre. Sizes of 32 px and below use the kit's small cut (one
ring, bigger centre). Colours follow media/brand/kit/BRAND.md:
  default (all languages)  Night tile, Stone path, Gold centre
  an edition               tile in the edition accent; path and centre in Ink,
                           or #F5F1E8 when the accent is dark (the kit's
                           products/ set; no badges, colour tells them apart)

Outputs are committed so packaging needs no image tools; only Pillow is
needed to run it (the packaging scripts call it with `python3 -I`).

  make-icons.py                       products/default/icons (Night/Stone/Gold)
  make-icons.py --editions            products/<slug>/icons for every row of
                                      products/products.tsv, plus
                                      platform/daedalus-ui/assets/icons/editions/<slug>.svg
  make-icons.py --tools DIR           DIR/<slug>/ (daedalus.svg, -<n>.png, .ico)
                                      for each tool in TOOLS (not editions:
                                      they have no products.tsv row)
  make-icons.py ACCENT DIR [SLUG]     daedalus.svg, daedalus-<n>.png, daedalus.ico
                                      for one accent into DIR (packaging)
  make-icons.py --brand ACCENT DIR    the brand/ layout: icon.svg, icon-<n>.png,
                                      icon.png (1024), icon.ico
ACCENT may be `default` for the Night/Stone/Gold tile.
"""
import re
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "products" / "default" / "icons"

# ---- the mark (viewBox 0 0 256 256), copied from the brand kit -------------
TILE = (16, 16, 240, 240, 52)  # x0, y0, x1, y1, corner radius
TILE_D = "M68 16 H188 A52 52 0 0 1 240 68 V188 A52 52 0 0 1 188 240 H68 A52 52 0 0 1 16 188 V68 A52 52 0 0 1 68 16 Z"
MAZE = "M187 69 L187 187 L105 187 L105 105 L151 105 L151 151 L128 151 L119 151 L119 169 L169 169 L169 87 L87 87 L87 205 L205 205 L205 51 L51 51 L51 196 L51 205 L69 205 L69 69 Z"
MAZE_SMALL = "M170 86 L170 170 L124 170 L110 170 L110 198 L198 198 L198 58 L58 58 L58 184 L58 198 L86 198 L86 86 Z"
DOT, DOT_SMALL = ((128, 128), 11), ((128, 128), 19)
SMALL_MAX = 32  # the small cut is for 32 px and smaller

NIGHT, STONE, GOLD = "#0B1120", "#ECE6D8", "#E8B04B"
INK, LIGHT = "#0E1622", "#F5F1E8"

# Current colours: tile, path, centre.
COLOURS = (NIGHT, STONE, GOLD)
SIZES = [16, 32, 48, 64, 128, 256, 512, 1024]


def ink_on(hex_: str) -> str:
    """The kit's rule for the path on an app tile (same as the site's inkOn())."""
    n = int(hex_[1:], 16)
    r, g, b = n >> 16 & 255, n >> 8 & 255, n & 255
    return INK if 0.2126 * r + 0.7152 * g + 0.0722 * b > 140 else LIGHT


def set_accent(hex_: str) -> None:
    """`default` (or empty) selects the master tile; otherwise an app tile."""
    global COLOURS
    if not hex_ or hex_.lower() == "default":
        COLOURS = (NIGHT, STONE, GOLD)
    else:
        hex_ = hex_.upper()
        COLOURS = (hex_, ink_on(hex_), ink_on(hex_))


def polygon(d: str) -> list[tuple[float, float]]:
    """Vertices of an M/L/Z path."""
    nums = [float(v) for v in re.findall(r"-?\d+(?:\.\d+)?", d)]
    return list(zip(nums[0::2], nums[1::2]))


def rgba(hex_: str) -> tuple[int, int, int, int]:
    return (int(hex_[1:3], 16), int(hex_[3:5], 16), int(hex_[5:7], 16), 255)


def draw(size: int) -> Image.Image:
    small = size <= SMALL_MAX
    ss = 8 if size <= 64 else 4  # supersample for smooth edges
    s = size * ss
    k = s / 256
    tile, path, centre = (rgba(c) for c in COLOURS)
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    x0, y0, x1, y1, r = TILE
    d.rounded_rectangle([x0 * k, y0 * k, x1 * k, y1 * k], radius=r * k, fill=tile)
    d.polygon([(x * k, y * k) for x, y in polygon(MAZE_SMALL if small else MAZE)], fill=path)
    (cx, cy), cr = DOT_SMALL if small else DOT
    d.ellipse([(cx - cr) * k, (cy - cr) * k, (cx + cr) * k, (cy + cr) * k], fill=centre)
    return img.resize((size, size), Image.LANCZOS)


def svg(small: bool = False, title: str = "Daedalus") -> str:
    from html import escape

    title = escape(title)
    tile, path, centre = COLOURS
    (cx, cy), r = DOT_SMALL if small else DOT
    dot = f"M{cx - r} {cy} A{r} {r} 0 1 0 {cx + r} {cy} A{r} {r} 0 1 0 {cx - r} {cy} Z"
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="512" height="512"'
        f' role="img" aria-label="{title}"><title>{title}</title>'
        f'<path fill="{tile}" d="{TILE_D}"/>'
        f'<path fill="{path}" d="{MAZE_SMALL if small else MAZE}"/>'
        f'<path fill="{centre}" d="{dot}"/></svg>\n'
    )


def write_ico(images: dict[int, Image.Image], path: Path) -> None:
    """ICO with each size drawn on its own (16/32 get the small cut)."""
    sizes = [n for n in (16, 32, 48, 64, 128, 256) if n in images]
    big = images[256]
    big.save(path, format="ICO", sizes=[(n, n) for n in sizes],
             append_images=[images[n] for n in sizes if n != 256])


def write_set(out: Path, name: str = "daedalus", title: str = "Daedalus") -> None:
    out.mkdir(parents=True, exist_ok=True)
    (out / f"{name}.svg").write_text(svg(title=title))
    images = {n: draw(n) for n in SIZES}
    for n, im in images.items():
        im.save(out / f"{name}-{n}.png")
    write_ico(images, out / f"{name}.ico")


def write_brand(out: Path, title: str = "Daedalus") -> None:
    """The release repos' brand/ layout."""
    out.mkdir(parents=True, exist_ok=True)
    (out / "icon.svg").write_text(svg(title=title))
    (out / "icon-small.svg").write_text(svg(small=True, title=title))
    images = {n: draw(n) for n in sorted(set(SIZES + [24]))}
    for n, im in images.items():
        im.save(out / f"icon-{n}.png")
    images[1024].save(out / "icon.png")
    write_ico(images, out / "icon.ico")


# Daedalus tools outside products.tsv: slug -> (product, accent). Accents
# come from media/brand/kit/palette.json; the 6.0 ones were picked for
# distance from every other accent (media/brand/kit/BRAND.md).
TOOLS = {
    "hub": ("Daedalus HUB", "#E58BB0"),
    "pad": ("Daedalus Pad", "#E8B04B"),
    "api": ("Daedalus API", "#FF6A3D"),
    "diff": ("Daedalus Diff", "#B9BC2E"),
    "workspace": ("Daedalus Workspace", "#7D8794"),
}


def tools(out: Path) -> None:
    for slug, (product, accent) in TOOLS.items():
        set_accent(accent)
        write_set(out / slug, title=product)
    print(f"tool icons written to {out}/<slug>")


def tsv_rows():
    for line in (ROOT / "products/products.tsv").read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        f = line.split("\t")
        yield f[1], f[2], f[4]  # slug, product, accent


def editions() -> None:
    assets = ROOT / "platform/daedalus-ui/assets/icons/editions"
    assets.mkdir(parents=True, exist_ok=True)
    for slug, product, accent in tsv_rows():
        set_accent(accent)
        (assets / f"{slug}.svg").write_text(svg(title=product))
        write_set(ROOT / "products" / slug / "icons", title=product)
    print(f"edition icons written to {assets} and products/<slug>/icons")


def main() -> None:
    args = sys.argv[1:]
    if args == ["--editions"]:
        return editions()
    if args[:1] == ["--tools"] and len(args) == 2:
        return tools(Path(args[1]))
    if args[:1] == ["--brand"] and len(args) in (3, 4):
        set_accent(args[1])
        write_brand(Path(args[2]), args[3] if len(args) == 4 else "Daedalus")
        return print(f"brand icons ({COLOURS[0]}) written to {args[2]}")
    if len(args) in (2, 3):  # ACCENT DIR [SLUG]
        set_accent(args[0])
        write_set(Path(args[1]))
        return print(f"icons ({COLOURS[0]}) written to {args[1]}")
    set_accent("default")
    write_set(OUT)
    print(f"icons written to {OUT}")


if __name__ == "__main__":
    main()
