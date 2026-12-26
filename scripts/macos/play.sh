#!/bin/sh
# Builds if needed and starts the game. Options are passed on, e.g. --help.
cd "$(dirname "$0")/../.." || exit 1
# Rust's usual place, in case the terminal does not know it.
PATH="$PATH:$HOME/.cargo/bin"
exec cargo run --release -- "$@"
