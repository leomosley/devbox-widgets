#!/usr/bin/env bash
# Usage: every.sh SECONDS COMMAND [ARGS...]
# Reruns COMMAND every SECONDS and repaints the pane in one write, so it never flickers.
# A pane resize triggers an immediate repaint.
set -u

interval=$1
shift

pane_size() { stty size </dev/tty; }

tput civis
sleeper=""
trap 'kill "$sleeper" 2>/dev/null' WINCH

while true; do
  size=$(pane_size)
  read -r LINES COLUMNS <<<"$size"
  export LINES COLUMNS
  output=$("$@" 2>&1)
  printf '\e[H\e[2J%s' "$output"
  [ "$size" != "$(pane_size)" ] && continue
  sleep "$interval" &
  sleeper=$!
  wait "$sleeper"
done
