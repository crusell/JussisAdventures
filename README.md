# Jussi's Adventures – The Quest for the Golden Tennis Ball

A father-and-son 3D game about Jussi, a Boxer who is completely obsessed with
tennis balls. Built in Rust with Bevy.

**Version 0.1.1 – First Playable Garden.** One garden, ten tennis balls.

![Jussi in his garden](docs/art/v0.1.1-gameplay.jpg)

## Play

You need [Rust](https://rustup.rs) 1.97 or newer. The first start takes a few
minutes because everything is compiled; after that it takes seconds.

| | |
|---|---|
| macOS | `./scripts/macos/play.sh` |
| Windows | `scripts\windows\play.bat` (written, not yet tested on Windows) |

## Controls

| Action | Keyboard and mouse | Gamepad |
|---|---|---|
| Move | W A S D | Left stick |
| Look | Mouse | Right stick |
| Sprint | Shift | Right trigger |
| Jump | Space | A / Cross |
| Sit | C | B / Circle |
| Pause | Escape | Start |

Run into a tennis ball to collect it. To try the family's own 3D model of Jussi
(not animated yet), add `--jussi-model prototype` when you start the game. Developer keys: F3 information,
F4 free camera, F12 photo.

## Develop

Start with [CURRENT_STATUS.md](CURRENT_STATUS.md) and [CLAUDE.md](CLAUDE.md).
`cargo run -- --help` lists the developer options.
