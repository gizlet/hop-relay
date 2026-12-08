# Hop Relay · 弹跳信使

A 2D side-scrolling pixel platformer built with **[LDtk](https://ldtk.io/)** and **Rust + raylib** for **Gizlet** handhelds, macOS, Windows, and the Web.

## Play & Build

```bash
./scripts/dev.sh run        # Play locally (desktop window, live assets/world.ldtk hot-reload)
./scripts/dev.sh test       # Validate LDtk schema + run 6-level 3-star deterministic replays
./scripts/dev.sh shots      # Capture Store screenshots into store/
./scripts/dev.sh package    # Package .gzl for aarch64-unknown-linux-gnu (or pass target)
```

### Editing Levels in LDtk
1. Open `assets/world.ldtk` in **LDtk v1.5.3**.
2. Paint IntGrid cells (`Solid`, `OneWay`, `Spike`, `Crumbly`, `Water`) or move entities (`Spring`, `DashCrystal`, `Switch → Gate`, `Badge`, `Npc`).
3. Press **⌘S / Ctrl+S** in LDtk while `./scripts/dev.sh run` is open — the desktop build watches `assets/world.ldtk` and hot-reloads your level automatically (or press **F5**).
4. Run `./scripts/dev.sh test` to verify all schema invariants and 3-star replay checks before committing.

## Controls

| Action | Handheld | Keyboard (default) |
| --- | --- | --- |
| Move / Navigate | D-Pad / Stick | Arrow keys / `WASD` |
| Jump / Confirm | `A` | `Space` / `K` / `Enter` |
| Air-Dash / Back | `B` | `J` / `Shift` |
| Quick Checkpoint Retry | `X` | `U` / `R` |
| Pause | `Start` | `P` / `Enter` |
| Switch Language (Title) | `Select` | `O` |

## License

Code and original artwork are released under the [MIT License](LICENSE). Third-party CC0 sprites and OFL fonts are credited in [ASSETS.md](ASSETS.md).
