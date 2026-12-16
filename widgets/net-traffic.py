#!/usr/bin/env python3
# Streams every incoming packet (loopback excluded) from tcpdump as compact ANSI lines.
import re
import subprocess
import sys
from typing import NamedTuple

TCPDUMP = ["sudo", "-n", "tcpdump", "-i", "any", "-Q", "in", "-nn", "-l", "-q",
           "not (net 127.0.0.0/8 or host ::1)"]
LINE = re.compile(r"^(\d\d:\d\d:\d\d)\.\d+ (\S+)\s+(?:In|B|M)\s+\S+ (\S+) > (\S+): (\w+)[, ]*(?:length )?(\d*)")

DIM, RESET = "\033[2m", "\033[0m"
PROTOCOL_COLORS = {"tcp": "\033[37m", "udp": "\033[36m", "icmp": "\033[33m", "icmp6": "\033[33m"}


class Packet(NamedTuple):
    time: str
    interface: str
    source: str
    port: str
    protocol: str
    size: str


def split_port(address: str) -> tuple[str, str]:
    host, _, port = address.rpartition(".")
    return (host, port) if port.isdigit() else (address, "")


def parse(line: str) -> Packet | None:
    match = LINE.match(line)
    if not match:
        return None
    time, interface, source, target, protocol, size = match.groups()
    host, source_port = split_port(source)
    _, target_port = split_port(target.rstrip(":"))
    return Packet(time, interface, f"{host}:{source_port}" if source_port else host,
                  target_port, protocol.lower(), size or "0")


def render(packet: Packet) -> str:
    color = PROTOCOL_COLORS.get(packet.protocol, DIM)
    port = f":{packet.port}" if packet.port else ""
    return (f" {DIM}{packet.time}{RESET}  {color}{packet.protocol:<5}{RESET} "
            f"{packet.source[:44]:<44} {DIM}→{RESET} {port:<6} {DIM}{packet.size:>5} B  {packet.interface}{RESET}")


def main() -> None:
    sys.stdout.write("\033[?25l")
    capture = subprocess.Popen(TCPDUMP, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    for line in capture.stdout:
        packet = parse(line)
        print(render(packet) if packet else f" {DIM}{line.rstrip()}{RESET}", flush=True)
    print(f"\n tcpdump exited ({capture.wait()}); needs passwordless sudo for tcpdump", flush=True)


main()
