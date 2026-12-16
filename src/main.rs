mod http;
mod pane;
mod style;
mod time;
mod widgets;

use std::time::Duration;

use clap::{Parser, Subcommand};

use widgets::{claude_usage, every, net_traffic, r6, t3_threads};

#[derive(Parser)]
#[command(about = "Terminal widgets for the devbox status display")]
struct Cli {
    #[command(subcommand)]
    widget: Widget,
}

#[derive(Subcommand)]
enum Widget {
    #[command(about = "Rerun a command and repaint its output")]
    Every {
        #[arg(long, default_value_t = 60)]
        seconds: u64,
        #[arg(trailing_var_arg = true, required = true)]
        command: Vec<String>,
    },
    #[command(about = "R6 Siege stats from r6fetch.cc")]
    R6 {
        #[arg(long, env = "R6_PLAYER")]
        player: String,
        #[arg(long, env = "R6_PLATFORM", default_value = "pc")]
        platform: String,
    },
    #[command(about = "Claude plan usage for the 5 hour and weekly windows")]
    ClaudeUsage,
    #[command(about = "T3 Code threads that are not settled")]
    T3Threads,
    #[command(about = "Live incoming packets from tcpdump")]
    NetTraffic,
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().widget {
        Widget::Every { seconds, command } => {
            pane::run_every("command", Duration::from_secs(seconds), |_| {
                every::render(&command)
            })
        }
        Widget::R6 { player, platform } => {
            let focus = std::cell::Cell::new(r6::Focus::Flex);
            pane::run_every("r6 stats", Duration::from_secs(600), |_| {
                let current = focus.get();
                focus.set(current.next());
                r6::render(&platform, &player, current)
            })
        }
        Widget::ClaudeUsage => pane::run_every(
            "claude usage",
            Duration::from_secs(120),
            claude_usage::render,
        ),
        Widget::T3Threads => {
            pane::run_every("t3 threads", Duration::from_secs(5), t3_threads::render)
        }
        Widget::NetTraffic => net_traffic::run(),
    }
}
