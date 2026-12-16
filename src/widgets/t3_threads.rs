use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, bail};
use jiff::Timestamp;
use rusqlite::{Connection, OpenFlags};
use serde::Deserialize;

use crate::{
    pane::Size,
    style::{BOLD, CYAN, DIM, GRAY, GREEN, RESET, YELLOW, fit, indented, updated_footer},
    time,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawThread {
    title: String,
    model: String,
    status: String,
    settled: bool,
    waiting_for_input: bool,
    blocked_on_thread_wait: bool,
    pending_background_tasks: Vec<serde_json::Value>,
    updated_at: Timestamp,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Status {
    NeedsInput,
    Running,
    Waiting,
    Idle,
}

impl Status {
    fn of(raw: &RawThread) -> Self {
        if raw.waiting_for_input {
            return Self::NeedsInput;
        }
        if raw.status == "running" {
            return Self::Running;
        }
        if raw.blocked_on_thread_wait || !raw.pending_background_tasks.is_empty() {
            return Self::Waiting;
        }
        Self::Idle
    }

    fn color(self) -> &'static str {
        match self {
            Self::NeedsInput => YELLOW,
            Self::Running => GREEN,
            Self::Waiting => CYAN,
            Self::Idle => GRAY,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::NeedsInput => "needs input",
            Self::Running => "running",
            Self::Waiting => "waiting",
            Self::Idle => "idle",
        }
    }
}

struct Thread {
    title: String,
    project: String,
    model: String,
    status: Status,
    updated: Timestamp,
}

struct Project {
    id: String,
    title: String,
}

fn home() -> anyhow::Result<PathBuf> {
    Ok(PathBuf::from(
        env::var_os("HOME").context("HOME is not set")?,
    ))
}

fn projects() -> anyhow::Result<Vec<Project>> {
    let db = Connection::open_with_flags(
        home()?.join(".t3/userdata/statev2.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    let mut query = db.prepare(
        "select project_id, title from projection_projects \
         where deleted_at is null and archived_at is null",
    )?;
    let rows = query.query_map([], |row| {
        Ok(Project {
            id: row.get(0)?,
            title: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn t3_binary() -> anyhow::Result<PathBuf> {
    let on_path = env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| env::split_paths(&paths).collect::<Vec<_>>())
        .map(|dir| dir.join("t3"));
    let fallback = home()?.join(".local/bin/t3");
    on_path
        .chain([fallback])
        .find(|candidate| candidate.is_file())
        .context("t3 is not installed")
}

fn list_threads(t3: &Path, project: &Project) -> anyhow::Result<Vec<Thread>> {
    let output = Command::new(t3)
        .args(["thread", "list", "--project", &project.id, "--json"])
        .output()?;
    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
    }
    let raw: Vec<RawThread> = serde_json::from_slice(&output.stdout)?;
    Ok(raw
        .into_iter()
        .filter(|thread| !thread.settled)
        .map(|thread| Thread {
            status: Status::of(&thread),
            project: project.title.clone(),
            model: thread.model.trim_start_matches("claude-").to_owned(),
            updated: thread.updated_at,
            title: thread.title,
        })
        .collect())
}

fn render_thread(thread: &Thread, columns: usize) -> [String; 3] {
    let status = format!(
        "{}● {}{RESET}",
        thread.status.color(),
        thread.status.label()
    );
    let meta = format!(
        "{} · {} · {}",
        thread.project,
        thread.model,
        time::ago(thread.updated)
    );
    [
        format!(
            "{BOLD}{}{RESET}",
            fit(&thread.title, columns.saturating_sub(6))
        ),
        format!(
            "  {status}  {DIM}{}{RESET}",
            fit(&meta, columns.saturating_sub(22))
        ),
        String::new(),
    ]
}

pub fn render(size: Size) -> anyhow::Result<String> {
    let t3 = t3_binary()?;
    let mut threads = projects()?
        .iter()
        .map(|project| list_threads(&t3, project))
        .collect::<anyhow::Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
    threads.sort_by_key(|thread| (thread.status, std::cmp::Reverse(thread.updated)));

    let running = threads
        .iter()
        .filter(|t| t.status == Status::Running)
        .count();
    let header = format!(
        "{BOLD}{}{RESET} open  {DIM}·{RESET}  {GREEN}{running} running{RESET}",
        threads.len()
    );
    let empty = threads
        .is_empty()
        .then(|| format!("{DIM}no open threads{RESET}"));
    let lines: Vec<String> = [String::new(), header, String::new()]
        .into_iter()
        .chain(
            threads
                .iter()
                .flat_map(|thread| render_thread(thread, size.columns)),
        )
        .chain(empty)
        .chain([updated_footer()])
        .collect();
    Ok(indented(&lines))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(status: &str, waiting_for_input: bool) -> RawThread {
        RawThread {
            title: "thread".into(),
            model: "claude-opus-5-5".into(),
            status: status.into(),
            settled: false,
            waiting_for_input,
            blocked_on_thread_wait: false,
            pending_background_tasks: vec![],
            updated_at: Timestamp::UNIX_EPOCH,
        }
    }

    #[test]
    fn status_prefers_needs_input_over_running() {
        assert_eq!(Status::of(&raw("running", true)), Status::NeedsInput);
    }

    #[test]
    fn status_is_idle_for_completed_thread() {
        assert_eq!(Status::of(&raw("completed", false)), Status::Idle);
    }
}
