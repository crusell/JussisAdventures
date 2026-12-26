# Architecture

Rust 2024, Bevy 0.20.1, `ron` 0.12, `serde` 1. Exact versions: `Cargo.lock`.

| Folder | Job |
|---|---|
| `src/core` | Game states, configuration loading, maths, own random numbers |
| `src/physics` | Ground height, colliders, camera clearance (no Bevy rendering) |
| `src/player` | Input → `Control` → `movement::step`, 120 steps a second |
| `src/camera` | Third-person camera, free camera |
| `src/characters` | Sculpting tools, dogs, cat, lineup stage, imported prototype, procedural animation |
| `src/collectibles` | Tennis balls, progress, victory |
| `src/environment` | Terrain, house, props, plants, grass, sky, butterflies |
| `src/rendering` | Mesh building, textures, foliage and fur materials, particles, presets |
| `src/ui` | HUD, menus; every text in `text.rs` |
| `src/debug` | Developer options, screenshots, the computer player |
| `assets` | `config/tuning.ron`, `worlds/garden.ron`, `shaders`, `models` |
| `tests` | Whole-garden tests that run without a window |

## Principles

- **Rules without graphics.** Movement, collision and collecting are plain
  functions, so tests and the computer player use the same rules as people.
- **Data over code.** Ball positions, props and movement feel live in RON files.
- **The world is generated** from code and a seed. The only binary assets are the
  optional 3D models of Jussi; `tools/blender` rebuilds version 2 in 15 seconds.
- **Automated runs draw to an image,** so screenshots do not depend on the window
  being visible.

## Foliage

`foliage.wesl` moves vertices in the wind (vertex alpha = how far) and presses
grass down around Jussi. `leaves.wesl` dissolves leaves between the camera and
Jussi; grass skips that because `discard` costs time.

## Animals

`sculpt.rs` melts simple shapes into one skin, paints it with a function and
weights it to the bones. Fur is a second mesh of 5–16 enlarged copies of the skin
(by preset); `fur.wesl` shows only the hairs tall enough to reach each copy. Low
has no fur. `prototype.rs` loads a GLB instead of the generated dog and runs `--compare`; player,
camera and colliders do not know the difference.

## Planned folders, created when needed

`src/animals`, `src/worlds`, `src/audio`, `src/save`,
`assets/audio`, `art/source`, `tools/blender`.

Decisions: [docs/decisions](docs/decisions).
