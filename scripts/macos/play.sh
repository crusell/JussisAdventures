#!/bin/sh
# Builds if needed and starts the game. Options are passed on, e.g. --help.
cd "$(dirname "$0")/../.." || exit 1
exec cargo run --release -- "$@"
