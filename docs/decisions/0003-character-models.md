# 3. Generated stand-ins until a rigged model is ready

**Decision:** The animated Jussi stays generated in code, now following the
approved turnaround. The family's models are loaded from `assets/models` as an
option. Fur is drawn as shells baked into the skinned mesh.

**Why:** The game must stay playable, and an unrigged model cannot walk. Baked
shells need no special vertex shader and follow the skeleton for free.

**Reconsider when** a model has passed idle and walk tests in the garden. Then
it replaces the generated body.
