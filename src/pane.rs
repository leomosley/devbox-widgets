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

fn paint(title: &str, frame: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    write!(out, "\x1b]2;{title}\x1b\\{CLEAR}{frame}")?;
    out.flush()
}

fn error_frame(name: &str, error: &anyhow::Error) -> String {
    format!("\n  {BOLD}{name} unavailable{RESET}\n\n  {DIM}{error:#}{RESET}")
}

fn stale_frame(last_good: &str, error: &anyhow::Error) -> String {
    format!("{last_good}\n\n  {DIM}stale: {error:#}{RESET}")
}

#[derive(PartialEq, Eq)]
enum Wake {
    Elapsed,
    Resized,
}

fn wait(interval: Duration, resized: &AtomicBool) -> Wake {
    let deadline = Instant::now() + interval;
    while Instant::now() < deadline {
        if resized.swap(false, Ordering::Relaxed) {
            return Wake::Resized;
        }
        thread::sleep(POLL);
    }
    Wake::Elapsed
}

pub struct View<'a> {
    pub name: &'a str,
    pub interval: Duration,
    pub render: &'a dyn Fn(Size) -> anyhow::Result<String>,
}

// Repaints in one write so the pane never flickers, and repaints straight away on resize.
// A failed refresh keeps the last good frame on screen and marks it stale.
fn show(view: &View, last_good: &mut Option<String>, resized: &AtomicBool) -> io::Result<()> {
    loop {
        let before = size();
        let frame = match ((view.render)(before), &*last_good) {
            (Ok(frame), _) => last_good.insert(frame).clone(),
            (Err(error), Some(good)) => stale_frame(good, &error),
            (Err(error), None) => error_frame(view.name, &error),
        };
        paint(view.name, &frame)?;
        if size() == before && wait(view.interval, resized) == Wake::Elapsed {
            return Ok(());
        }
    }
}

pub fn run_rotation(views: &[View]) -> anyhow::Result<()> {
    let resized = Arc::new(AtomicBool::new(false));
    signal_hook::flag::register(SIGWINCH, Arc::clone(&resized))?;
    hide_cursor()?;
    let mut last_good: Vec<Option<String>> = vec![None; views.len()];
    loop {
        for (view, last_good) in views.iter().zip(&mut last_good) {
            show(view, last_good, &resized)?;
        }
    }
}

pub fn run_every(
    name: &str,
    interval: Duration,
    render: impl Fn(Size) -> anyhow::Result<String>,
) -> anyhow::Result<()> {
    run_rotation(&[View {
        name,
        interval,
        render: &render,
    }])
}
