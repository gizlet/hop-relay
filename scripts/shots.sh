#!/usr/bin/env bash
# Captures Store screenshots at 1280x960 directly from the running game in hidden-window mode.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release
scale=1
if [[ $(uname) == Darwin ]] && system_profiler SPDisplaysDataType 2>/dev/null | grep -q Retina; then scale=2; fi
save=$(mktemp -d)
shot() { # file scene level width height [lang]
  rm -rf "$save"/*
  GIZLET_LANG=${6:-zh} GIZLET_SAVE_DIR="$save" HOP_RELAY_UNLOCK=1 HOP_RELAY_WINDOW="$(($4 / scale))x$(($5 / scale))" \
    HOP_RELAY_CAPTURE="$PWD/store/$1" HOP_RELAY_SCENE="$2" HOP_RELAY_LEVEL="$3" ./target/release/hop-relay
}
shot level1.png level 1 1280 960
shot dash.png dash 3 1280 960
shot relay.png relay 4 1280 960
shot clear.png clear 1 1280 960
shot title.png title 1 1280 960
rm -rf "$save"
