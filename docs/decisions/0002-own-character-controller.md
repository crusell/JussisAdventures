# 2. Our own character controller

**Decision:** No physics engine yet. Terrain is a height function; obstacles are
cylinders and boxes (`src/physics`).

**Why:** A dog that feels good is easier to tune directly than through a rigid
body. It is fast, deterministic, and testable without a window.

**Reconsider when** balls must roll and bounce or objects must be pushed. Avian
is the first candidate.
