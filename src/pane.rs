use std::{
    io::{self, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use signal_hook::consts::SIGWINCH;
use terminal_size::{Height, Width, terminal_size};

use crate::style::{BOLD, DIM, RESET};

const POLL: Duration = Duration::from_millis(100);
const HIDE_CURSOR: &str = "\x1b[?25l";
const CLEAR: &str = "\x1b[H\x1b[2J";

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub columns: usize,
    pub rows: usize,
}

pub fn size() -> Size {
    terminal_size()
        .map(|(Width(columns), Height(rows))| Size {
            columns: columns.into(),
            rows: rows.into(),
        })
        .unwrap_or(Size {
            columns: 80,
            rows: 24,
        })
}

pub fn hide_cursor() -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(HIDE_CURSOR.as_bytes())?;
    out.flush()
}

fn paint(frame: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    write!(out, "{CLEAR}{frame}")?;
    out.flush()
}

fn error_frame(name: &str, error: &anyhow::Error) -> String {
    format!("\n  {BOLD}{name} unavailable{RESET}\n\n  {DIM}{error:#}{RESET}")
}

fn stale_frame(last_good: &str, error: &anyhow::Error) -> String {
    format!("{last_good}\n\n  {DIM}stale: {error:#}{RESET}")
}

fn wait(interval: Duration, resized: &AtomicBool) {
    let deadline = Instant::now() + interval;
    while Instant::now() < deadline && !resized.swap(false, Ordering::Relaxed) {
        thread::sleep(POLL);
    }
}

// Repaints in one write so the pane never flickers, and repaints straight away on resize.
// A failed refresh keeps the last good frame on screen and marks it stale.
pub fn run_every(
    name: &str,
    interval: Duration,
    render: impl Fn(Size) -> anyhow::Result<String>,
) -> anyhow::Result<()> {
    let resized = Arc::new(AtomicBool::new(false));
    signal_hook::flag::register(SIGWINCH, Arc::clone(&resized))?;
    hide_cursor()?;
    let mut last_good: Option<String> = None;
    loop {
        let before = size();
        let frame = match (render(before), &last_good) {
            (Ok(frame), _) => last_good.insert(frame).clone(),
            (Err(error), Some(good)) => stale_frame(good, &error),
            (Err(error), None) => error_frame(name, &error),
        };
        paint(&frame)?;
        if size() == before {
            wait(interval, &resized);
        }
    }
}
