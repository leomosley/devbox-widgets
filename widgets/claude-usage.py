#!/usr/bin/env python3
# Prints Claude plan usage (5 hour and weekly windows) as black and white ANSI text.
import json
import os
import urllib.request
from datetime import datetime, timezone
from pathlib import Path
from typing import NamedTuple

CREDENTIALS = Path.home() / ".claude" / ".credentials.json"
USAGE_URL = "https://api.anthropic.com/api/oauth/usage"

BOLD, DIM, RESET = "\033[1m", "\033[2m", "\033[0m"


class Window(NamedTuple):
    label: str
    used: float
    resets_at: datetime


def read_token() -> str:
    oauth = json.loads(CREDENTIALS.read_text())["claudeAiOauth"]
    expired = oauth["expiresAt"] / 1000 < datetime.now().timestamp()
    if expired:
        raise RuntimeError("oauth token expired, run claude once to refresh it")
    return oauth["accessToken"]


def fetch_usage(token: str) -> dict:
    request = urllib.request.Request(
        USAGE_URL,
        headers={"Authorization": f"Bearer {token}", "anthropic-beta": "oauth-2025-04-20"},
    )
    with urllib.request.urlopen(request, timeout=10) as response:
        return json.load(response)


def to_window(label: str, raw: dict) -> Window:
    return Window(label, float(raw["utilization"]), datetime.fromisoformat(raw["resets_at"]))


def human_delta(until: datetime) -> str:
    minutes = max(0, int((until - datetime.now(timezone.utc)).total_seconds() // 60))
    days, rem = divmod(minutes, 60 * 24)
    hours, mins = divmod(rem, 60)
    parts = [f"{days}d"] * bool(days) + [f"{hours}h"] * bool(days or hours) + [f"{mins}m"]
    return " ".join(parts)


def bar(used: float, width: int) -> str:
    filled = round(width * min(used, 100) / 100)
    return f"{BOLD}{'█' * filled}{RESET}{DIM}{'░' * (width - filled)}{RESET}"


def render_window(window: Window, width: int) -> list[str]:
    left = max(0.0, 100 - window.used)
    reset_local = window.resets_at.astimezone().strftime("%a %d %b %H:%M")
    return [
        f"{BOLD}{window.label}{RESET}",
        "",
        f"{BOLD}{left:>3.0f}%{RESET} left   {DIM}{window.used:.0f}% used{RESET}",
        bar(window.used, width),
        f"{DIM}resets in {human_delta(window.resets_at)}  ·  {reset_local}{RESET}",
    ]


def render(windows: list[Window], columns: int) -> str:
    width = max(10, columns - 4)
    sections = [render_window(w, width) for w in windows]
    body = [line for section in sections for line in [*section, "", ""]]
    footer = f"{DIM}updated {datetime.now().strftime('%H:%M:%S')}{RESET}"
    return "\n".join(f"  {line}" for line in ["", *body, footer])


def main() -> None:
    columns = int(os.environ.get("COLUMNS", 60))
    try:
        usage = fetch_usage(read_token())
        windows = [
            to_window("5 hour session", usage["five_hour"]),
            to_window("weekly", usage["seven_day"]),
        ]
        print(render(windows, columns), end="")
    except Exception as error:
        print(f"\n  {BOLD}claude usage unavailable{RESET}\n\n  {DIM}{error}{RESET}", end="")


main()
