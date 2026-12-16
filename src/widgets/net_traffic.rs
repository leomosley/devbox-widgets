use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
    sync::LazyLock,
};

use anyhow::Context;
use regex::Regex;

use crate::{
    pane,
    style::{CYAN, DIM, RESET, WHITE, YELLOW},
};

const TCPDUMP: [&str; 10] = [
    "-n",
    "tcpdump",
    "-i",
    "any",
    "-Q",
    "in",
    "-nn",
    "-l",
    "-q",
    "not (net 127.0.0.0/8 or host ::1)",
];

static LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(\d\d:\d\d:\d\d)\.\d+ (\S+)\s+(?:In|B|M)\s+\S+ (\S+) > (\S+): (\w+)[, ]*(?:length )?(\d*)",
    )
    .unwrap_or_else(|error| unreachable!("static regex is valid: {error}"))
});

#[derive(Debug, PartialEq)]
struct Packet<'a> {
    time: &'a str,
    interface: &'a str,
    source: String,
    port: &'a str,
    protocol: String,
    size: &'a str,
}

// tcpdump appends ports with a dot, so an IPv4 address with a port has four dots and IPv6 has colons.
fn has_port(host: &str, port: &str) -> bool {
    let numeric = port.chars().all(|c| c.is_ascii_digit());
    numeric && (host.contains(':') || host.matches('.').count() == 3)
}

fn split_port(address: &str) -> (&str, &str) {
    match address.rsplit_once('.') {
        Some((host, port)) if has_port(host, port) => (host, port),
        _ => (address, ""),
    }
}

fn parse(line: &str) -> Option<Packet<'_>> {
    let captures = LINE.captures(line)?;
    let field = |index| captures.get(index).map_or("", |m| m.as_str());
    let (host, source_port) = split_port(field(3));
    let (_, port) = split_port(field(4).trim_end_matches(':'));
    let size = field(6);
    Some(Packet {
        time: field(1),
        interface: field(2),
        source: match source_port {
            "" => host.to_owned(),
            port => format!("{host}:{port}"),
        },
        port,
        protocol: field(5).to_lowercase(),
        size: if size.is_empty() { "0" } else { size },
    })
}

fn protocol_color(protocol: &str) -> &'static str {
    match protocol {
        "tcp" => WHITE,
        "udp" => CYAN,
        "icmp" | "icmp6" => YELLOW,
        _ => DIM,
    }
}

fn render(packet: &Packet) -> String {
    let port = if packet.port.is_empty() {
        String::new()
    } else {
        format!(":{}", packet.port)
    };
    let source: String = packet.source.chars().take(44).collect();
    format!(
        " {DIM}{}{RESET}  {}{:<5}{RESET} {source:<44} {DIM}→{RESET} {port:<6} {DIM}{:>5} B  {}{RESET}",
        packet.time,
        protocol_color(&packet.protocol),
        packet.protocol,
        packet.size,
        packet.interface,
    )
}

pub fn run() -> anyhow::Result<()> {
    pane::hide_cursor()?;
    let mut capture = Command::new("sudo")
        .args(TCPDUMP)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("could not start tcpdump")?;
    let stdout = capture.stdout.take().context("tcpdump has no stdout")?;
    let mut out = std::io::stdout().lock();
    for line in BufReader::new(stdout).lines() {
        let line = line?;
        let rendered = parse(&line).map_or_else(|| format!(" {DIM}{line}{RESET}"), |p| render(&p));
        writeln!(out, "{rendered}")?;
        out.flush()?;
    }
    writeln!(
        out,
        "\n tcpdump exited ({}); needs passwordless sudo for tcpdump",
        capture.wait()?
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_udp_packet() {
        let line = "13:38:35.670149 enp7s0 In  IP6 2606:4700:a8::4.7844 > 2a0e::d957.42224: UDP, length 42";
        assert_eq!(
            parse(line),
            Some(Packet {
                time: "13:38:35",
                interface: "enp7s0",
                source: "2606:4700:a8::4:7844".into(),
                port: "42224",
                protocol: "udp".into(),
                size: "42",
            })
        );
    }

    #[test]
    fn parse_reads_tcp_packet_size() {
        let line = "13:38:35.667783 enp7s0 In  IP 34.199.192.122.443 > 10.0.0.2.49526: tcp 52";
        assert_eq!(parse(line).map(|p| p.size), Some("52"));
    }

    #[test]
    fn parse_keeps_full_ipv4_address_without_port() {
        let line = "13:53:10.100000 enp7s0 M   IP 10.206.1.181 > 224.0.0.251: igmp";
        assert_eq!(parse(line).map(|p| p.source), Some("10.206.1.181".into()));
    }

    #[test]
    fn parse_skips_arp() {
        let line = "13:42:47.988604 enp7s0 B   ARP, Request who-has 10.206.1.34 tell 10.206.1.1, length 46";
        assert_eq!(parse(line), None);
    }
}
