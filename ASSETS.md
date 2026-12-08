# Assets & Attributions

All assets bundled in **Hop Relay (`io.gizlet.hop-relay`)** are redistributable under open licenses or created originally for this project.

## Pixel Art Tiles & Sprites
- **Pixel Adventure 1** by **Pixel Frog** (`https://pixelfrog-assets.itch.io/pixel-adventure-1`)
  - License: **CC0 1.0 Universal (Public Domain Dedication)**
  - Files: `assets/tiles/terrain.png`, `assets/sprites/*.png` (Ninja Frog, Mask Dude, Virtual Guy, terrain tiles, traps, trampoline, saw, moving platforms, checkpoints, goal trophy, fruits, tiled backgrounds).

## Character Portraits & Store Artwork
- Original illustrated portraits, title sky-islands backdrop, store icon, cover key art, and pattern (`assets/portraits/cast-atlas.png`, `assets/portraits/hop-cutout.png`, `assets/portraits/title-bg.png`, `store/icon.png`, `store/cover.png`, `store/pattern.png`)
  - Created for Hop Relay with AI-assisted illustration and manual compositing/color-keying (prompts documented in `store/art-src/prompts.md`).
  - License: MIT (same as repository).

## Fonts
- **Noto Sans SC Bold** (`assets/fonts/NotoSansSC-Bold-subset.ttf`) — SIL Open Font License 1.1 (`assets/licenses/NotoSansSC-OFL.txt`). Subsetted by `scripts/fonts.py`. On Gizlet OS, the runtime font `$GIZLET_FONT_DIR/GizletSans-Bold.ttf` is loaded when present.
- **ZCOOL KuaiLe** (`assets/fonts/ZCOOLKuaiLe-subset.ttf`) — SIL Open Font License 1.1 (`assets/licenses/ZCOOLKuaiLe-OFL.txt`). Subsetted by `scripts/fonts.py`.
- **DSEG7 Classic Bold** (`assets/fonts/DSEG7Classic-Bold.ttf`) — SIL Open Font License 1.1 (`assets/licenses/DSEG7-OFL.txt`).

## Audio
- All sound effects are procedurally synthesized at startup in `src/sound.rs` (zero external audio files).

## Code Scaffolding
- Input wrapper (`src/input.rs`), ShapeAtlas & dynamic glyph atlas (`src/gfx.rs`), build/packaging scripts (`scripts/package.sh`, `scripts/pack.py`, `scripts/web.sh`, `web/*`) adapted from `gizlet/overeaten` and `gizlet/lights-on` under the **MIT License**.
