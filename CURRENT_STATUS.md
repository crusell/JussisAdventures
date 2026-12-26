# Current status

**Version 0.1.3 – playable from start to victory, now after the family's drawings.**
Updated 2026-12-26.

## Verified on macOS 27.0.1, Apple M4 Pro

- 20 automated tests: every ball reachable, no duplicate counting, movement,
  sprint, jump, fences and house solid, keyboard and mouse mapping, camera never
  inside large objects, options, shoulder heights 1.00 / 0.93 / 0.43.
- The computer player finished the real game with the animated Jussi and with the
  3D models (prototype 1, 2 and Tripo 50k): ten balls and victory; restart and pause checked.
- Screenshots of 19 garden views and 2 lineup views inspected, and 4 views of each
  3D model. Low graphics starts and draws.
- Comparison mode: all keys tried in the running game; only one model is in
  memory at a time. The Tripo Jussi photographed from eight angles.
- 1920×1080, release build, other programs running: High 41–46 fps, whichever
  Jussi is shown; Low 81–97 fps. Details in the character plan. Earlier figures
  (52 and 60 fps) were distorted because background windows were slowed down.

## Not verified

- Windows: never built or run. Gamepad: written, never tried.
- Nobody has played it by hand yet; how it *feels* is unknown.
- Performance on an idle or a slower computer.

## Known limitations

- Every animal is a stand-in; see [the character plan](docs/CHARACTER_PIPELINE.md).
  **Missing:** a finished, rigged Jussi; any final model of Selma or Mjauritz; a
  skeleton for Mjauritz.
- The 3D models have no skeleton: they glide and do not lean on slopes.
- The animated Jussi's sitting pose still hides his hind legs under him. He has
  no digging, fetching, sniffing or zoomies, and few facial expressions.
- High does not reach 60 fps: the garden, not Jussi, is the reason.
- No sound, main menu, settings menu or saves.
- E, Q, F, B, R and Tab do nothing yet.
- Leaves look like diamonds up close; the sky is a little dull.
- The interface font depends on what the computer has installed.

## Next

1. Family: play it, and decide whether the Tripo model may be public.
2. Import the animation-ready Jussi when the family delivers it.
3. Version 0.2: steady 60 fps on High, ambient sound, settings menu.
