#!/usr/bin/env bash
# Installs dependencies, applies the desktop tweaks and starts the widgets on every login.
set -eu

ROOT=$(cd "$(dirname "$(readlink -f "$0")")" && pwd)
AUTOSTART="$HOME/.config/autostart"

[ -f "$ROOT/.env" ] || cp "$ROOT/.env.example" "$ROOT/.env"

sudo apt-get install -y foot tmux btop fastfetch tcpdump build-essential
command -v cargo >/dev/null || sudo apt-get install -y cargo
cargo build --release --manifest-path "$ROOT/Cargo.toml"

"$ROOT/desktop/setup.sh"

mkdir -p "$AUTOSTART"
sed "s|@ROOT@|$ROOT|" "$ROOT/config/devbox-widgets.desktop" > "$AUTOSTART/devbox-widgets.desktop"

"$ROOT/bin/devbox-widgets"
echo "widgets running; log out and back in once to load the hide-cursor extension"
