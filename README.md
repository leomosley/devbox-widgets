# devbox-widgets

Turns a GNOME (Wayland) machine into a status display: solid black desktop, no dock, icons or pointer, and one fullscreen [foot](https://codeberg.org/dnkl/foot) window running a tiled tmux layout of terminal widgets. The widgets are a single Rust binary, `widget`, with one subcommand each.

![devbox-widgets running on a 1280x1024 display](docs/screenshot.png)

| Widget | Source | Refresh |
| --- | --- | --- |
| fastfetch | `widget every` running `fastfetch` with `config/fastfetch.jsonc` | 5 min |
| r6 stats | `widget r6`, r6fetch.cc for `$R6_PLATFORM/$R6_PLAYER` from `.env` | 10 min |
| claude usage | `widget claude-usage`, Claude OAuth usage API with the token from `~/.claude/.credentials.json` | 2 min |
| t3 status | shares the claude usage pane for 20 s of every 2 min, service state and daily history from [status.t3.codes](https://status.t3.codes) | 2 min |
| btop | `btop` with `config/btop.conf` | live |
| t3 threads | `widget t3-threads`, `t3 thread list` for every T3 Code project, unsettled threads only | 5 s |
| network in | `widget net-traffic`, `sudo tcpdump -Q in` on all interfaces, loopback excluded | live |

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
- `src/widgets/` holds one module per widget; `src/pane.rs` handles refresh, resize and flicker-free repaints.
- After changing Rust code run `cargo build --release`, then `bin/devbox-widgets`.
- `desktop/setup.sh` applies the GNOME tweaks (black background, no blanking or lock, no welcome wizard, no dock or desktop icons, hidden pointer).

## Notes

- The Claude widget only reads the OAuth token. Claude Code refreshes it whenever it runs, so if Claude Code is unused for a long time the widget shows "token expired" until it next runs.
- The network pane runs `sudo -n tcpdump`, so it needs passwordless sudo for tcpdump.
- To get the pointer back: `gnome-extensions disable hide-cursor@local`.
