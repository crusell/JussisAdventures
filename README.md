# Jussi's Adventures – The Quest for the Golden Tennis Ball

A father-and-son 3D game about Jussi, a Boxer who is completely obsessed with
tennis balls. Built in Rust with Bevy.

**Version 0.1.3 – First Playable Garden.** One garden, ten tennis balls.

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

Run into a tennis ball to collect it. To try the 3D models of Jussi (not
animated yet), add `--jussi-model prototype1` or `prototype2` when you start. Developer keys: F3 information,
F4 free camera, F12 photo.

## Compare models of Jussi

`./scripts/macos/play.sh --compare` starts the normal game with the Tripo model.
Keys: 1 animated, 2 Tripo 50k, 3 Tripo 25k, N fine relief, G paws levelled.
The Tripo files are not in the repository; put them in `assets/models/tripo/` as
`jussi_tripo_50k.glb` and `jussi_tripo_25k.glb`.

## Develop

Start with [CURRENT_STATUS.md](CURRENT_STATUS.md) and [CLAUDE.md](CLAUDE.md).
`cargo run -- --help` lists the developer options.
