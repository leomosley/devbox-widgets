#!/usr/bin/env python3
# Prints the T3 Code threads on this machine that are not settled yet, as ANSI text.
import json
import os
import shutil
import sqlite3
import subprocess
from datetime import datetime, timezone
from pathlib import Path
from typing import NamedTuple

STATE_DB = Path.home() / ".t3" / "userdata" / "statev2.sqlite"
T3 = shutil.which("t3") or str(Path.home() / ".local" / "bin" / "t3")

BOLD, DIM, RESET = "\033[1m", "\033[2m", "\033[0m"
GREEN, YELLOW, CYAN, GRAY = "\033[32m", "\033[33m", "\033[36m", "\033[90m"


class Status(NamedTuple):
    rank: int
    color: str
    label: str


class Thread(NamedTuple):
    title: str
    project: str
    model: str
    status: Status
    updated: datetime


def project_rows() -> list[tuple[str, str]]:
    with sqlite3.connect(f"file:{STATE_DB}?mode=ro", uri=True) as db:
        return db.execute(
            "select project_id, title from projection_projects"
            " where deleted_at is null and archived_at is null"
        ).fetchall()


def list_threads(project_id: str) -> list[dict]:
    result = subprocess.run(
        [T3, "thread", "list", "--project", project_id, "--json"],
        capture_output=True, text=True, timeout=20, check=True,
    )
    return json.loads(result.stdout)


def status_of(raw: dict) -> Status:
    if raw["waitingForInput"]:
        return Status(0, YELLOW, "needs input")
    if raw["status"] == "running":
        return Status(1, GREEN, "running")
    if raw["pendingBackgroundTasks"] or raw["blockedOnThreadWait"]:
        return Status(2, CYAN, "waiting")
    return Status(3, GRAY, "idle")


def to_thread(raw: dict, project: str) -> Thread:
    return Thread(
        title=raw["title"],
        project=project,
        model=raw["model"].removeprefix("claude-"),
        status=status_of(raw),
        updated=datetime.fromisoformat(raw["updatedAt"].replace("Z", "+00:00")),
    )


def ago(moment: datetime) -> str:
    seconds = int((datetime.now(timezone.utc) - moment).total_seconds())
    units = [(86400, "d"), (3600, "h"), (60, "m"), (1, "s")]
    size, suffix = next((size, suffix) for size, suffix in units if seconds >= size or size == 1)
    return f"{seconds // size}{suffix} ago"


def fit(text: str, width: int) -> str:
    return text if len(text) <= width else text[: max(0, width - 1)] + "…"


def render_thread(thread: Thread, columns: int) -> list[str]:
    status = f"{thread.status.color}● {thread.status.label}{RESET}"
    meta = f"{thread.project} · {thread.model} · {ago(thread.updated)}"
    return [
        f"{BOLD}{fit(thread.title, columns - 6)}{RESET}",
        f"  {status}  {DIM}{fit(meta, columns - 22)}{RESET}",
        "",
    ]


def render(threads: list[Thread], columns: int) -> str:
    active = sorted(threads, key=lambda t: (t.status.rank, -t.updated.timestamp()))
    running = sum(t.status.label == "running" for t in active)
    header = f"{BOLD}{len(active)}{RESET} open  {DIM}·{RESET}  {GREEN}{running} running{RESET}"
    body = [line for thread in active for line in render_thread(thread, columns)]
    empty = [f"{DIM}no open threads{RESET}"] * (not active)
    footer = f"{DIM}updated {datetime.now().strftime('%H:%M:%S')}{RESET}"
    return "\n".join(f"  {line}" for line in ["", header, "", *body, *empty, footer])


def main() -> None:
    columns = int(os.environ.get("COLUMNS", 80))
    try:
        threads = [
            to_thread(raw, project)
            for project_id, project in project_rows()
            for raw in list_threads(project_id)
            if not raw["settled"]
        ]
        print(render(threads, columns), end="")
    except Exception as error:
        print(f"\n  {BOLD}t3 threads unavailable{RESET}\n\n  {DIM}{error}{RESET}", end="")


main()
