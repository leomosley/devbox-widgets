# devbox-widgets

Turns a GNOME (Wayland) machine into a status display: solid black desktop, no dock, icons or pointer, and one fullscreen [foot](https://codeberg.org/dnkl/foot) window running a tiled tmux layout of terminal widgets.

![devbox-widgets running on a 1280x1024 display](docs/screenshot.png)

```
+-------------+------------------+
| fastfetch   |                  |
+-------------+  btop            |
| r6 stats    |                  |
+-------------+------------------+
| claude      +------------------+
|             |  t3 threads      |
|             +------------------+
|             |  network in      |
+-------------+------------------+
```

| Widget | Source | Refresh |
| --- | --- | --- |
| fastfetch | `fastfetch` with `config/fastfetch.jsonc` | 5 min |
| r6 stats | `curl r6fetch.cc/$R6_PLATFORM/$R6_PLAYER` from `.env` | 10 min |
| claude usage | Claude OAuth usage API, token from `~/.claude/.credentials.json` | 1 min |
| btop | `btop` with `config/btop.conf` | live |
| t3 threads | `t3 thread list` for every T3 Code project, unsettled threads only | 5 s |
| network in | `sudo tcpdump -Q in` on all interfaces, loopback excluded | live |

## Install

```sh
git clone <this repo> ~/devbox-widgets
~/devbox-widgets/install.sh
```

The first run copies `.env.example` to `.env`; set `R6_PLAYER` (and `R6_PLATFORM` if not `pc`) there, then run `bin/devbox-widgets`.

`install.sh` installs the packages, runs `desktop/setup.sh` and adds a login autostart entry. Log out and back in once so GNOME loads the hide-cursor extension.

## Layout

- `bin/devbox-widgets` restarts the fullscreen window; run it after changing anything.
- `bin/layout` builds the tmux panes; edit it to change tiling.
- `widgets/every.sh SECONDS CMD` reruns a command and repaints its pane without flicker.
- `desktop/setup.sh` applies the GNOME tweaks (black background, no blanking or lock, no welcome wizard, no dock or desktop icons, hidden pointer).

## Notes

- The Claude widget only reads the OAuth token. Claude Code refreshes it whenever it runs, so if Claude Code is unused for a long time the widget shows "token expired" until it next runs.
- The network pane runs `sudo -n tcpdump`, so it needs passwordless sudo for tcpdump.
- To get the pointer back: `gnome-extensions disable hide-cursor@local`.
