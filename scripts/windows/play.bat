@echo off
rem Builds if needed and starts the game. Options are passed on, e.g. --help.
cd /d "%~dp0..\.."
cargo run --release -- %*
