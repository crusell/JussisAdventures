# Current status

**Version 0.1, First Playable Garden – playable from start to victory.**
Updated 2026-12-26.

## Verified on macOS 27.0.1, Apple M4 Pro

- 17 automated tests: every ball reachable, no duplicate counting, movement,
  sprint, jump, fences and house solid, keyboard and mouse mapping, camera never
  inside large objects.
- The computer player finished the real game: ten balls, victory, restart, pause.
- Screenshots of 17 views inspected; selection in `docs/art`.
- 1920×1080, release build, while other programs kept the computer busy:

| Preset | Average | Slowest 1 % |
|---|---|---|
| High (default), final build | 70 fps | 25 ms |
| Medium, before the last grass optimisation | 72 fps | 28 ms |
| Low, before the last grass optimisation | 109 fps | 19 ms |

## Not verified

- Windows: never built or run. Gamepad: written, never tried.
- Nobody has played it by hand yet; how it *feels* is unknown.
- Performance on an idle or a slower computer.

## Known limitations

- Jussi is a generated stand-in, not a finished character: simple face, no
  individual toes or mouth detail. Version 0.3 needs photos and a sculpted model.
- No sound, main menu, settings menu or saves.
- E, Q, F, B, R and Tab do nothing yet.
- Occasional long frames; High does not hold a steady 60 fps on a busy computer.
- Spruces look layered up close; leaves look like diamonds at very short range.
- The interface font depends on what the computer has installed.

## Next

1. Play it and collect opinions on speed, camera and ball hiding places.
2. Version 0.2: ambient sound, settings menu, steadier frame times, nicer trees.
3. Collect reference photos (see `art/references/README.md`) for version 0.3.
