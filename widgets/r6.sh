#!/usr/bin/env bash
# Prints R6 stats for the configured player from r6fetch.cc.
set -u
: "${R6_PLAYER:?set R6_PLAYER in .env}"
curl -s --max-time 20 "r6fetch.cc/${R6_PLATFORM:-pc}/$R6_PLAYER" || echo "r6fetch.cc unreachable"
