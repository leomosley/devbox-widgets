use std::str::FromStr;

use anyhow::{Context, bail};
use regex::Regex;

use crate::{
    http,
    pane::Size,
    style::{BOLD, DIM, GRAY, GREEN, RED, RESET, YELLOW, fit, indented, updated_footer},
};

const STATUS_URL: &str = "https://status.t3.codes";
const BANNER: &str = r#"(?s)<h1 class="banner ([a-z]+)">.*?<span>(.*?)</span>"#;
const SERVICE: &str = r#"(?s)<section class="service">\s*<h2>([^<]+)<span><svg class="mark ([a-z]+)".*?aria-label="[^"]*days: ([^"]+)">(.*?)</div>"#;
const DAY: &str = r#"<i class="([a-z]+)""#;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Working,
    Problems,
    Down,
    Unknown,
}

impl FromStr for State {
    type Err = anyhow::Error;

    fn from_str(name: &str) -> anyhow::Result<Self> {
        match name {
            "working" => Ok(Self::Working),
            "problems" => Ok(Self::Problems),
            "down" => Ok(Self::Down),
            "unknown" => Ok(Self::Unknown),
            _ => bail!("unexpected t3 status {name:?}"),
        }
    }
}

impl State {
    fn color(self) -> &'static str {
        match self {
            Self::Working => GREEN,
            Self::Problems => YELLOW,
            Self::Down => RED,
            Self::Unknown => GRAY,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Problems => "problems",
            Self::Down => "down",
            Self::Unknown => "not checked",
        }
    }

    fn day(self) -> String {
        match self {
            Self::Working => format!("{BOLD}█{RESET}"),
            Self::Problems | Self::Down => format!("{}█{RESET}", self.color()),
            Self::Unknown => format!("{DIM}░{RESET}"),
        }
    }
}

#[derive(PartialEq, Eq, Debug)]
struct Banner {
    state: State,
    text: String,
}

#[derive(PartialEq, Eq, Debug)]
struct Service {
    name: String,
    state: State,
    uptime: String,
    days: Vec<State>,
}

struct Status {
    headline: Banner,
    other_incidents: usize,
    services: Vec<Service>,
}

fn unescape(html: &str) -> String {
    html.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn parse_days(bars: &str) -> anyhow::Result<Vec<State>> {
    Regex::new(DAY)?
        .captures_iter(bars)
        .map(|day| day[1].parse())
        .collect()
}

fn parse_status(html: &str) -> anyhow::Result<Status> {
    let mut banners = Regex::new(BANNER)?
        .captures_iter(html)
        .map(|banner| {
            Ok(Banner {
                state: banner[1].parse()?,
                text: unescape(&banner[2]),
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?
        .into_iter();
    let services = Regex::new(SERVICE)?
        .captures_iter(html)
        .map(|service| {
            Ok(Service {
                name: unescape(&service[1]),
                state: service[2].parse()?,
                uptime: unescape(&service[3]),
                days: parse_days(&service[4])?,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok(Status {
        headline: banners.next().context("no t3 status on the page")?,
        other_incidents: banners.len(),
        services,
    })
}

fn fetch_status() -> anyhow::Result<Status> {
    parse_status(
        &http::agent()
            .get(STATUS_URL)
            .call()?
            .body_mut()
            .read_to_string()?,
    )
}

fn render_headline(status: &Status, width: usize) -> String {
    let Banner { state, text } = &status.headline;
    let more = match status.other_incidents {
        0 => String::new(),
        count => format!("  +{count} more"),
    };
    let text = fit(text, width.saturating_sub(2 + more.len()));
    format!(
        "{}●{RESET} {BOLD}{text}{RESET}{DIM}{more}{RESET}",
        state.color()
    )
}

fn render_service(service: &Service, width: usize) -> [String; 4] {
    let shown = &service.days[service.days.len().saturating_sub(width)..];
    let bar: String = shown.iter().map(|day| day.day()).collect();
    [
        format!(
            "{BOLD}{}{RESET}  {}{}{RESET}",
            service.name,
            service.state.color(),
            service.state.label()
        ),
        bar,
        format!(
            "{DIM}last {} days  ·  {}{RESET}",
            shown.len(),
            service.uptime.replacen("Since", "since", 1)
        ),
        String::new(),
    ]
}

pub fn render(size: Size) -> anyhow::Result<String> {
    let status = fetch_status()?;
    let width = size.columns.saturating_sub(4).max(10);
    let lines: Vec<String> = [
        String::new(),
        render_headline(&status, width),
        String::new(),
    ]
    .into_iter()
    .chain(
        status
            .services
            .iter()
            .flat_map(|service| render_service(service, width)),
    )
    .chain([updated_footer()])
    .collect();
    Ok(indented(&lines))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INCIDENT_PAGE: &str = r#"
        <h1 class="banner down"><svg class="mark down"></svg><span>Can&#39;t connect</span></h1>
        <h1 class="banner problems"><svg class="mark problems"></svg><span>Slow site</span></h1>
        <section class="service">
          <h2>T3 Connect<span><svg class="mark down"></svg>Down</span></h2>
          <div class="bars" role="img" aria-label="T3 Connect, last 90 days: Since 4 Oct">
            <i class="unknown" title="1 Oct: not checked"></i><i class="working" title="4 Oct: working"></i>
          </div>
        </section>
        <section class="service">
          <h2>Website<span><svg class="mark working"></svg>Working</span></h2>
          <div class="bars" role="img" aria-label="Website, last 90 days: 99.9% uptime over 90 days">
            <i class="problems" title="1 Oct: problems for 2 min"></i>
          </div>
        </section>"#;

    #[test]
    fn headline_is_the_first_incident() {
        let status = parse_status(INCIDENT_PAGE).unwrap();
        assert_eq!(
            (status.headline, status.other_incidents),
            (
                Banner {
                    state: State::Down,
                    text: "Can't connect".into()
                },
                1
            )
        );
    }

    #[test]
    fn services_keep_their_own_state_and_history() {
        assert_eq!(
            parse_status(INCIDENT_PAGE).unwrap().services,
            [
                Service {
                    name: "T3 Connect".into(),
                    state: State::Down,
                    uptime: "Since 4 Oct".into(),
                    days: vec![State::Unknown, State::Working],
                },
                Service {
                    name: "Website".into(),
                    state: State::Working,
                    uptime: "99.9% uptime over 90 days".into(),
                    days: vec![State::Problems],
                },
            ]
        );
    }

    #[test]
    fn page_without_a_banner_is_an_error() {
        assert!(parse_status("<main></main>").is_err());
    }
}
