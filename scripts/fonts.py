#!/usr/bin/env python3
"""Subsets NotoSansSC-Bold.ttf and ZCOOLKuaiLe-Regular.ttf to the exact glyphs
used across src/*.rs and assets/world.ldtk plus ASCII + common punctuation."""
import pathlib
import sys
from fontTools.subset import Options, Subsetter, load_font, save_font

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "fonts"

BODY_SRC = pathlib.Path("/Users/idy/Claude/.local/repos/github.com/idy/gizos/libs/ui/fonts/noto_sans_sc/NotoSansSC-Bold.ttf")
FUN_SRC = pathlib.Path("/Users/idy/Claude/.local/repos/github.com/idy/math-puzzle/assets/fonts/ZCOOLKuaiLe-Regular.ttf")

def collect_chars() -> set[str]:
    chars = set(chr(c) for c in range(32, 127))
    chars.update("·—–…！？，。、：；（）「」『』★☆✓×•")
    for p in list((ROOT / "src").glob("*.rs")) + [ROOT / "assets" / "world.ldtk"]:
        chars.update(p.read_text(encoding="utf-8"))
    return {c for c in chars if ord(c) >= 32}

def subset_font(src: pathlib.Path, dst: pathlib.Path, chars: set[str]):
    font = load_font(str(src), Options())
    cmap = font.getBestCmap()
    present = {c for c in chars if ord(c) in cmap}
    missing = sorted(c for c in chars if ord(c) not in cmap and ord(c) > 127)
    opts = Options()
    opts.layout_features = ["*"]
    opts.hinting = True
    subsetter = Subsetter(options=opts)
    subsetter.populate(unicodes=[ord(c) for c in present])
    subsetter.subset(font)
    save_font(font, str(dst), opts)
    print(f"{dst.name}: {len(present)} glyphs ({dst.stat().st_size:,} bytes), missing={''.join(missing) or 'none'}")

def main():
    chars = collect_chars()
    OUT.mkdir(parents=True, exist_ok=True)
    subset_font(BODY_SRC, OUT / "NotoSansSC-Bold-subset.ttf", chars)
    subset_font(FUN_SRC, OUT / "ZCOOLKuaiLe-subset.ttf", chars)

if __name__ == "__main__":
    main()
