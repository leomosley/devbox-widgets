use std::{env, fs, path::PathBuf};

use anyhow::{Context, bail};
use jiff::Timestamp;
use serde::Deserialize;

use crate::{
    http,
    pane::Size,
    style::{BOLD, DIM, RESET, indented, updated_footer},
    time,
};

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";

#[derive(Deserialize)]
struct Credentials {
    #[serde(rename = "claudeAiOauth")]
    oauth: OAuth,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OAuth {
    access_token: String,
    expires_at: i64,
}

#[derive(Deserialize)]
struct Usage {
    five_hour: Window,
    seven_day: Window,
}

#[derive(Deserialize)]
struct Window {
    utilization: f64,
    resets_at: Timestamp,
}

fn credentials_path() -> anyhow::Result<PathBuf> {
    let home = env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".claude/.credentials.json"))
}

fn read_token() -> anyhow::Result<String> {
    let raw = fs::read_to_string(credentials_path()?).context("no claude credentials")?;
    let Credentials { oauth } = serde_json::from_str(&raw)?;
    if oauth.expires_at < Timestamp::now().as_millisecond() {
        bail!("oauth token expired, run claude once to refresh it");
    }
    Ok(oauth.access_token)
}

fn fetch_usage(token: &str) -> anyhow::Result<Usage> {
    Ok(http::agent()
        .get(USAGE_URL)
        .header("Authorization", format!("Bearer {token}"))
        .header("anthropic-beta", "oauth-2025-04-20")
        .call()?
        .body_mut()
        .read_json()?)
}

fn bar(used: f64, width: usize) -> String {
    let filled = ((width as f64) * used.clamp(0.0, 100.0) / 100.0).round() as usize;
    format!(
        "{BOLD}{}{RESET}{DIM}{}{RESET}",
        "█".repeat(filled),
        "░".repeat(width - filled)
    )
}

fn render_window(label: &str, window: &Window, width: usize) -> Vec<String> {
    let left = (100.0 - window.utilization).max(0.0);
    vec![
        format!("{BOLD}{label}{RESET}"),
        String::new(),
        format!(
            "{BOLD}{left:>3.0}%{RESET} left   {DIM}{:.0}% used{RESET}",
            window.utilization
        ),
        bar(window.utilization, width),
        format!(
            "{DIM}resets in {}  ·  {}{RESET}",
            time::until(window.resets_at),
            time::local(window.resets_at, "%a %d %b %H:%M")
        ),
        String::new(),
        String::new(),
    ]
}

pub fn render(size: Size) -> anyhow::Result<String> {
    let usage = fetch_usage(&read_token()?)?;
    let width = size.columns.saturating_sub(4).max(10);
    let lines: Vec<String> = [String::new()]
        .into_iter()
        .chain(render_window("5 hour session", &usage.five_hour, width))
        .chain(render_window("weekly", &usage.seven_day, width))
        .chain([updated_footer()])
        .collect();
    Ok(indented(&lines))
}
