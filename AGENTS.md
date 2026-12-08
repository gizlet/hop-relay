# Hop Relay (`io.gizlet.hop-relay`) — Agent Guide

- Single binary Rust + raylib 6.0 game using `gizlet-device-input v1.4.2`, pure-Rust LDtk v1.5.3 loader (`src/ldtk.rs`), and deterministic 60 Hz platformer simulation (`src/sim.rs`).
- Keep `src/ldtk.rs`, `src/sim.rs`, and `src/save.rs` free of raylib FFI calls so `./scripts/dev.sh test` runs headlessly in CI.
- Whenever UI text changes in `src/*.rs` or `assets/world.ldtk`, re-run `uv run --with fonttools scripts/fonts.py` to keep `assets/fonts/*-subset.ttf` complete.
- Never increase per-frame vertex counts above 3,500 (`HOP_RELAY_PROFILE=1` / `./scripts/dev.sh shots` logs vertex count per scene).
- Keep `gizlet.toml` and `Cargo.toml` versions aligned; pushing to `main` publishes a dev release, pushing tag `vX.Y.Z` publishes a stable release via `.github/workflows/ci.yml`.
