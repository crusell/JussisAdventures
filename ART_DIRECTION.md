# Art direction

**Stylised realism** – the feeling of a high-end animated family film, strongly
Scandinavian, seen from a dog's height. Long summer evenings, red houses with
white trim, birches, pines, wildflowers, meadows, wooden fences, granite, lakes
and jetties.

**Avoid:** grey environments, permanent placeholder cubes, angular low-poly
looks, flat light, empty landscapes, heavy bloom, oversaturation, uncanny animal
faces, mismatched styles.

## Scale and proportions

1 unit = 1 metre. Jussi is about 0.6 m at the shoulder; his head is 18 % larger
than life for appeal. Tennis balls are larger than real ones so they read well.

## The animals

From the family's art package v1 (private, in `art/references/`). When drawings
disagree, trust this order: lineup for size, turnarounds for shape and markings,
expression and movement sheets for poses. Small differences between angles are
drawing variation. Turnarounds show left and right as the viewer sees them.

| | Jussi | Selma | Mjauritz |
|---|---|---|---|
| Animal | Adult male Boxer, athletic | Female Boxer, slimmer | Long-haired brown tabby cat |
| Shoulder height | 1.00 | 0.93 | 0.43 |
| Coat | Deep red-brown, darker back | Lighter golden fawn | Warm brown, dark bands |
| Face | Black mask, silver-flecked heavy jowls, pale chin, leaf-shaped white blaze, amber-brown eyes | Clean dark mask, fine white forehead stripe, small pale chin, slight underbite with teeth covered, dark brown eyes | Tabby M, golden-green eyes, brick-pink nose, white chin |
| Chest | White bib, larger lobe on the viewer's left, two fawn specks | Narrow, central white bib | Wavy pale ruff |
| Ears | Dark brown, folded, hanging | Medium brown, folded | Tall with pale tufts |
| Feet and tail | White toes; curled tail with white tip | The same | Banded legs; big plume, pale tip |
| Extra | Black harness that can always come off | – | Long white whiskers |

Heights exclude ears, fur and tail, are provisional, and are set in
`assets/config/tuning.ron`. Selma's body and Mjauritz's rear markings are
provisional too. Mjauritz's outline must stay readable from the game camera.

## World 1: Jussi's Garden

| Element | Direction |
|---|---|
| Light | Low golden sun (17:30), long soft shadows, warm haze, glowing edges |
| View | The path and the next ball are visible ahead of Jussi; lake beyond the fence |
| Wild flowers | Drifts of purple and pink lupins, daisies and clover |
| Lawn | Warm yellow-green, darker between the blades, taller at obstacles |
| Meadow | Dry gold-green with poppies, lupins, bluebells, daisies |
| House | Falu red boards, white trim, red tiles, green door, granite footing; white climbing roses and geranium pots on the porch |
| Tennis balls | The most vivid yellow-green on screen; nothing else uses it |
| Forest | Mostly broadleaf trees and birch, some spruce, fading into haze |

## Materials

Rough natural surfaces, subtle painted variation, soft contact shading stored in
vertex colours. Shine is reserved for eyes, nose and window glass.

## Interface

Cream panels, barn-red buttons, dark brown text, round corners, rounded type.

## Character pipeline

See [docs/CHARACTER_PIPELINE.md](docs/CHARACTER_PIPELINE.md).
