#!/usr/bin/env bash
# Turns a GNOME desktop into a bare display surface for the widgets.
set -eu

ROOT=$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)
EXTENSIONS="$HOME/.local/share/gnome-shell/extensions"

# solid black background on desktop and lock screen
gsettings set org.gnome.desktop.background picture-uri-dark ''
for schema in org.gnome.desktop.background org.gnome.desktop.screensaver; do
  gsettings set "$schema" picture-uri ''
  gsettings set "$schema" picture-options 'none'
  gsettings set "$schema" color-shading-type 'solid'
  gsettings set "$schema" primary-color '#000000'
done

# never blank or lock the screen
gsettings set org.gnome.desktop.session idle-delay 0
gsettings set org.gnome.desktop.screensaver lock-enabled false
gsettings set org.gnome.settings-daemon.plugins.power sleep-inactive-ac-type 'nothing'

# no welcome wizard, first login or post upgrade
mkdir -p "$HOME/.config/gnome-initial-setup"
printf yes > "$HOME/.config/gnome-initial-setup-done"
systemctl --user mask gnome-initial-setup-first-login.service gnome-initial-setup-upgrade-login.service

# no desktop icons or dock, pointer hidden (extension loads on next login)
mkdir -p "$EXTENSIONS"
ln -sfn "$ROOT/desktop/hide-cursor@local" "$EXTENSIONS/hide-cursor@local"
gsettings set org.gnome.shell disabled-extensions "['ding@rastersoft.com', 'ubuntu-dock@ubuntu.com']"
gsettings set org.gnome.shell enabled-extensions "['hide-cursor@local']"
