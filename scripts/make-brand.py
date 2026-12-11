#!/usr/bin/env python3
"""Build a release repo's brand/ folder from the Daedalus brand kit.

A developer tool (not used by packaging). Needs Pillow, cairosvg and
fontTools (with brotli, for the woff2 font), plus the brand kit in
DaedalusIDEs/media/brand/kit (made by media/brand/build.py).

  make-brand.py OUT --slug rust            an edition from packaging/editions.tsv
  make-brand.py OUT --slug default         the all-languages build (Night tile)
  make-brand.py OUT --accent '#E58BB0' --name 'Daedalus HUB' [--summary TEXT]

Writes into OUT:
  icon.svg, icon-small.svg, icon-<16..1024>.png, icon.png, icon.ico  (make-icons.py)
  mark.svg        the tile in the edition colour (same as icon.svg)
  mark-mono.svg   one colour, the path cut out (the kit's symbol-black.svg)
  logo.svg/.png   mark + "Daedalus" for dark backgrounds
  logo-light.svg/.png  the same for light backgrounds
  banner.png      1280x640 README banner (the edition image, when there is one)
  README.md       how to use the files
"""
import sys

sys.dont_write_bytecode = True  # importing make-icons.py must not leave __pycache__ in scripts/

import argparse
import importlib.util
import io
import re
import tempfile
from pathlib import Path

import cairosvg
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
KIT = ROOT.parents[1] / "media" / "brand" / "kit"
if not KIT.is_dir():  # running from a worktree: IDEs/DaedalusIDEA/.claude/worktrees/<name>
    KIT = Path(__file__).resolve().parents[6] / "media" / "brand" / "kit"
FONT = KIT.parents[1] / "5.0-beta2" / "src" / "fonts" / "fe68a48bcbeff111-s.p.1jake7ccbq8_p.woff2"

spec = importlib.util.spec_from_file_location("make_icons", Path(__file__).with_name("make-icons.py"))
icons = importlib.util.module_from_spec(spec)
spec.loader.exec_module(icons)

NIGHT, STONE, GOLD = "#0b1120", "#ece6d8", "#e8b04b"


def recolour_symbol(svg: str, tile: str, path: str, centre: str) -> str:
    """The kit's lockups start with the tile, path and centre paths; recolour those three."""
    n = 0

    def sub(m):
        nonlocal n
        n += 1
        colour = {1: tile, 2: path, 3: centre}.get(n)
        return f'<path fill="{colour}"' if colour else m.group(0)

    return re.sub(r'<path fill="#[0-9a-fA-F]{6}"', sub, svg)


def font(weight: int, size: int) -> ImageFont.FreeTypeFont:
    from fontTools.ttLib import TTFont
    from fontTools.varLib.instancer import instantiateVariableFont

    cache = Path(tempfile.gettempdir()) / f"daedalus-bricolage-{weight}.ttf"
    if not cache.is_file():
        f = instantiateVariableFont(TTFont(FONT), {"wght": weight, "opsz": 96, "wdth": 100})
        f.flavor = None
        f.save(cache)
    return ImageFont.truetype(str(cache), size)


def png(svg: str, height: int) -> Image.Image:
    return Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg.encode(), output_height=height))).convert("RGBA")


def banner(out: Path, name: str, summary: str, hero: Path | None, tile_svg: str) -> None:
    W, H = 1280, 640
    img = Image.new("RGBA", (W, H), NIGHT)
    if hero and hero.is_file():
        h = Image.open(hero).convert("RGBA")
        h = h.resize((round(h.width * H / h.height), H), Image.LANCZOS)
        img.alpha_composite(h, (0, 0))
        # fade the image into Night towards the text column
        fade = Image.new("L", (W, 1))
        for x in range(W):
            fade.putpixel((x, 0), max(0, min(255, round((x - 420) / 300 * 255))))
        img.paste(Image.new("RGBA", (W, H), NIGHT), (0, 0), fade.resize((W, H)))
        x0 = 700
    else:
        x0 = 120
    tile = png(tile_svg, 120)
    img.alpha_composite(tile, (x0 - 8, 150))  # the tile's own clear space sits inside its 256 box
    d = ImageDraw.Draw(img)
    word = png((KIT / "wordmark-stone.svg").read_text(), 40)
    img.alpha_composite(word, (x0, 300))
    product = name.removeprefix("Daedalus ").strip() or "Daedalus"
    big = font(700, 72 if len(product) <= 12 else 48)
    d.text((x0 - 4, 360), product, font=big, fill=STONE)
    if summary:
        small = font(400, 26)
        lines, line = [], ""
        for w in summary.split():
            t = f"{line} {w}".strip()
            if d.textlength(t, font=small) > W - x0 - 60 and line:
                lines.append(line)
                line = w
            else:
                line = t
        lines.append(line)
        y = 360 + big.size + 30
        for ln in lines[:3]:
            d.text((x0, y), ln, font=small, fill="#b9b3a6")
            y += 36
    img.convert("RGB").save(out / "banner.png", optimize=True)


README = """# {name}: brand

The **Labyrinth Tile**, the Daedalus mark: a rounded tile holding a maze with
one clear path to the centre. Daedalus built the labyrinth; the IDEs are the
one way through it to your code. The master kit (lockups, one-colour marks,
wordmark, favicons, rules) is in the Daedalus brand kit
(`DaedalusIDEs/media/brand/kit`, `BRAND.md`), also downloadable from the
website. These files were made from it by `scripts/make-brand.py` in
DaedalusIDEA; don't edit them by hand.

![banner](banner.png)

| File | Use |
|---|---|
| `icon.svg`, `icon-<n>.png`, `icon.png` (1024), `icon.ico` | app icon (the 16 to 32 px files use the small cut) |
| `icon-small.svg` | the small cut as SVG (32 px and smaller) |
| `mark.svg` | the tile on its own, in this app's colour |
| `mark-mono.svg` | one colour, the path cut out (print, engraving) |
| `logo.svg` / `logo.png` | mark + name, for dark backgrounds |
| `logo-light.svg` / `logo-light.png` | mark + name, for light backgrounds |
| `banner.png` | README and social banner, 1280×640 |
| `source.jpg` (where present) | the edition image behind the banner |

## Colour

| Role | Hex |
|---|---|
| Tile (this app's colour, `packaging/editions.tsv`) | `{tile}` |
| Path and centre on this tile | `{path}` |
| Night / Stone / Gold (the master mark) | `#0b1120` / `#ece6d8` / `#e8b04b` |

## Rules (from BRAND.md)

- Clear space: a quarter of the tile's width on every side.
- Minimum size 24 px; below 32 px use the small cut (`icon-small.svg`).
- Don't rotate or mirror the maze, add or remove rings, recolour the centre
  (Gold, or the path colour on app tiles), or add shadows, outlines or gradients.
- The name is set in Bricolage Grotesque Bold, as outlines in the SVGs.
"""


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("out", type=Path)
    ap.add_argument("--slug")
    ap.add_argument("--accent")
    ap.add_argument("--name")
    ap.add_argument("--summary", default="")
    a = ap.parse_args()
    hero = None
    if a.slug == "default":
        accent, name, summary = "default", "Daedalus IDEA", "The shared platform of the Daedalus IDEs"
        hero = ROOT / "editions/default/hero.png"
    elif a.slug:
        row = next(r for r in icons.tsv_rows() if r[0] == a.slug)
        accent, name = row[2], row[1]
        summary = next(
            ln.split("\t")[7] for ln in (ROOT / "packaging/editions.tsv").read_text().splitlines()
            if ln.split("\t")[1:2] == [a.slug]
        )
        hero = ROOT / f"editions/{a.slug}/hero.png"
    else:
        accent, name, summary = a.accent, a.name or "Daedalus", a.summary
    out = a.out
    out.mkdir(parents=True, exist_ok=True)
    icons.set_accent(accent)
    tile, path, centre = icons.COLOURS
    icons.write_brand(out, name)
    tile_svg = icons.svg(title=name)
    (out / "mark.svg").write_text(tile_svg)
    (out / "mark-mono.svg").write_text((KIT / "symbol-black.svg").read_text())
    for kit_name, ours in (("lockup-on-dark.svg", "logo"), ("lockup-on-light.svg", "logo-light")):
        svg = (KIT / kit_name).read_text()
        if accent != "default":
            svg = recolour_symbol(svg, tile, path, centre)
        (out / f"{ours}.svg").write_text(svg)
        png(svg, 196).save(out / f"{ours}.png")
    banner(out, name, summary, hero, tile_svg)
    (out / "README.md").write_text(README.format(name=name, tile=tile, path=path))
    print(f"brand for {name} ({tile}) written to {out}")


if __name__ == "__main__":
    main()
