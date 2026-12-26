# Current status

**Version 0.1.1 – playable from start to victory, now after the family's drawings.**
Updated 2026-12-26.

## Verified on macOS 27.0.1, Apple M4 Pro

- 18 automated tests: every ball reachable, no duplicate counting, movement,
  sprint, jump, fences and house solid, keyboard and mouse mapping, camera never
  inside large objects, options, shoulder heights 1.00 / 0.93 / 0.43.
- The computer player finished the real game twice, with the animated Jussi and
  with the family's prototype: ten balls and victory; restart and pause checked.
- Screenshots of 19 garden views and 2 lineup views inspected, and 4 views of the
  prototype. Low graphics starts and draws.
- 1920×1080, release build, busy computer, measured one after another:

| Build | Average | Slowest 1 % |
|---|---|---|
| Version 0.1, High | 60 fps | 18 ms |
| Now, High (default) | 52 fps | 29 ms |
| Now, Medium | 60 fps | 19 ms |

## Not verified

- Windows: never built or run. Gamepad: written, never tried.
- Nobody has played it by hand yet; how it *feels* is unknown.
- Performance on an idle or a slower computer.

## Known limitations

- Every animal is a stand-in; see [the character plan](docs/CHARACTER_PIPELINE.md).
  **Missing:** a finished, rigged Jussi; any final model of Selma or Mjauritz; a
  skeleton for Mjauritz.
- The prototype has no skeleton: it glides and does not lean on slopes.
- The animated Jussi's sitting pose still hides his hind legs under him. He has
  no digging, fetching, sniffing or zoomies, and few facial expressions.
- High is slower than version 0.1 because of the new trees and the fur.
- No sound, main menu, settings menu or saves.
- E, Q, F, B, R and Tab do nothing yet.
- Leaves look like diamonds up close; the sky is a little dull.
- The interface font depends on what the computer has installed.

## Next

1. Family: play it, and compare the two Jussis.
2. Prototype v2: see the three wishes in the character plan.
3. Version 0.2: steady 60 fps on High, ambient sound, settings menu.
