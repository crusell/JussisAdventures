# Character quality plan

How the family's drawings become living animals in the game. Tool facts were
checked on 2026-12-26; prices and terms change, so check again before buying.

## Where we are

| | Shape | Coat | Skeleton | Used in |
|---|---|---|---|---|
| Jussi, animated stand-in | Generated in code from the turnaround | Painted markings, shell fur | Yes, procedural | The game (default) |
| Jussi, family prototype v1 | `assets/models/jussi_prototype_v1.glb` | Vertex colours | **Missing** | `--jussi-model prototype1` |
| Jussi, version 2 | `assets/models/jussi_prototype_v2.glb`, one surface | Colour and relief textures | **Missing** | `--jussi-model prototype2` |
| Jussi, Tripo H3.5 (50k, 25k) | One detailed surface, the closest to the drawings | Three 4K textures | **Missing**, prepared by the family | `--compare` |
| Selma | Generated stand-in | As above | Jussi's, not animated | `lineup` views only |
| Mjauritz | Generated stand-in | Long shell fur | **Missing** | `lineup` views only |

None of these is a finished character.

## The drawings compared with the game

| Area | Drawings | Game now | What closes the gap |
|---|---|---|---|
| Anatomy | Real bones and muscles, wrinkles, wet lips | Right proportions, soft simplified forms | A sculpted model |
| Fur | Single hairs, clear hair direction | Shell fur; direction only "back and down" | Groomed direction map, texture, fur cards for ruff and tail |
| Movement | Six clear poses with weight | Walk, trot, gallop, jump, sit with planted paws | Skinned model, authored clips blended with our paw placement |
| Faces | Seven readable expressions | Blink, look, pant, ears | Shape keys for brows, lips, lids, cheeks |
| Plants | Layered leaves, textured bark | Real shapes, diamond leaves, plain bark | Leaf and bark textures, more undergrowth |
| Light | Low golden sun, glowing edges, dappled shade | Low warm sun, haze, long shadows; sky a little dull | Light shafts, better sky colour, more shade over the lawn |

## Recommended workflow

1. **Shape.** Continue the family's `Jussi.blend`: refine it against the
   turnaround and expression sheet.
2. **One clean surface.** Join the separate, intersecting parts and rebuild the
   surface with edge loops around eyes, mouth, shoulders and hips. Target
   25,000–40,000 triangles. Skinning must wait for this step.
3. **UV and textures.** Colour, normal, roughness and fur length/direction,
   2048 px. Bake detail from the sculpt.
4. **Skeleton.** Rigify includes a wolf and a cat but no dog; start from the
   wolf. Export only the deforming bones. Keep the names in `Bone`
   (`src/characters/boxer.rs`) where possible.
5. **Skin and test.** Idle and walk first. Nothing replaces the animated Jussi
   until both look right in the garden.
6. **Animation.** Clips for idle, walk, trot, gallop, jump, sit, dig, sniff,
   fetch and zoomies; shape keys for the seven expressions.
7. **Export.** One GLB per animal: +Z nose, Y up, paws at 0, metres, at most four
   bones per vertex. Bevy 0.20.1 loads skeletons, shape keys and clips from GLB,
   and can blend clips.
8. **Review.** `lineup`, `jussi_front`, `jussi_side` and `gameplay` screenshots
   beside the drawings.

Do Jussi completely before starting Selma (same skeleton) and Mjauritz (own
skeleton, long fur).

## Tools

| Tool | For | Cost and conditions |
|---|---|---|
| Blender 5.2 LTS | Steps 1–7; can be run by scripts | Free (GPL). Installed 2026-12-26 (5.2.6); opens and exports `Jussi.blend` |
| Meshy Pro | Draft model from several images; four-legged rig with walk and run | About 200 kr/month. Uploads the drawings. Terms allow training on uploads unless you opt out by e-mail. Its animation library may only be used on Meshy characters |
| Tripo | The same | Pay per model through its developer site; only one four-legged clip (walk) documented |
| Hyper3D Rodin | Draft model, cleaner surfaces | From $24–30/month; rigging not documented |
| Hunyuan3D 2.1 | Draft model on own computer | **Licence excludes the EU: do not use** |
| TRELLIS / TRELLIS.2 | Draft model on own computer | Open (MIT) but needs a large NVIDIA card; not documented for Mac |
| A 3D artist | The best chance of the drawings' quality | Ask for quotes: rigged GLB, .blend source, full rights |

Nothing has been bought or uploaded.

## Honest limits

- An AI writing code or Blender scripts can do proportions, markings, clean-up,
  rigging, export and testing. It is weak at sculpting a face that feels like
  *your* dog. That needs a human eye, preferably a human hand.
- Image-to-3D tools guess the hidden sides, often paint light into the colours
  and seldom give a surface that bends well. Treat results as drafts.
- Real-time fur will be simpler than the painted fur in the drawings.
- **Recommendation:** Blender plus the family's own model, and an artist for
  Jussi's final sculpt if his face does not feel right after two rounds.

## Notes on prototype v1

Works: size (0.59 m at the shoulder, like the stand-in), direction, paws on the
ground, markings, camera clearance. For v2, most useful first:

1. Head: jowls read as two balls, and the mask ends in a hard, jagged edge.
2. One continuous surface at shoulders, hips and paws (it is 14 separate parts
   now); thicker forelegs.
3. Deeper red-brown coat with a darker back; now it looks orange in evening sun.

Until it has a skeleton it glides, and does not lean on slopes.

## Version 2

Built by `tools/blender/jussi_v2.py`; the working files are private, in
`art/references/jussi-3d-v2/`. To rebuild, then copy the GLB to `assets/models`:

```
blender --background --factory-startup --python-exit-code 1 \
    --python tools/blender/jussi_v2.py -- art/references/jussi-3d-v2
```

- One watertight body of 36,264 triangles (four-sided faces before export) plus
  two eyeballs. Two 2048 px textures. Steps 2 and 3 above are done as a draft.
- Trunk, hind legs and tail start from version 1; head, ears, forelegs and paws
  are measured on the drawings.
- Still simpler than the drawings: soft muscles, plain lips with no open mouth,
  no eyelids that can close, no real fur, no harness. The edge loops follow the
  shape but are not placed by hand around eyes and mouth.
- For the family to judge: does the face feel like him?

## Tripo model, tested 2026-12-26

The family's Tripo H3.5 model is the main visual candidate; 50k is the primary.

| Check | Result |
|---|---|
| Scale | Right at 1.0: 0.59 m from forepaws to shoulder, like the animated Jussi |
| Direction | Nose +Z; turned half a circle in the game |
| Ground | Forepaws float 18–19 mm. The game leans him 1.64° forward so that all four paws stand; the files are unchanged. Flat ground only |
| Textures | All three load. The files have no tangents (Bevy makes them) and no smaller texture copies (the game makes them) |
| Fine relief | Adds hair on neck and jowls. No broken seams seen in our eight views |
| Light | Casts and receives shadows. Low sun turns the coat more orange than the drawings |
| Camera | The normal game camera fits; the first ball is visible |

Frame times at 1920×1080, two runs each, other programs running:

| Model | High | Low |
|---|---|---|
| Animated | 22.9 / 24.4 ms (44 / 41 fps) | 10.3 / 11.2 ms (97 / 90 fps) |
| Tripo 50k | 22.9 / 22.2 ms (44 / 45 fps) | 12.0 / 12.3 ms (83 / 81 fps) |
| Tripo 25k | 23.8 / 21.6 ms (42 / 46 fps) | 11.6 / 12.1 ms (86 / 82 fps) |

On High the garden decides the speed. On Low, 50k costs about 0.3 ms more than
25k, so keep 50k. The textures are the bigger cost: about 256 MB of graphics
memory (calculated). For the animated version: 2K textures, compressed.

Wishes for the animation-ready file: all paws at 0, tangents included, four
bones per vertex at most, 2K textures, mouth and eyelids that can move.
