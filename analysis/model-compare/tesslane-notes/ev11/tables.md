<details><summary>The count's tables (trace 7i; the README's first addition points here)</summary>

A throwaway hook after the chord pass, no cut built, debug builds of main. For every plane, cylinder or cone face it reads every pair of a chord and a boundary point of the same face that is not the chord's end. **Lens** is the test in the diff, read in space. **Nearest-point** is the test it replaced (the foot on the whole curve, inside the chord's span). Counts are pairs the test fires on, at eight pieces a turn and at five.

| body (δ) | what main does today | lens, at 8 | lens, at 5 | nearest-point, at 8 |
|---|---|---|---|---|
| shallow frustum, radii 0.95 and 1, height 0.01 (0.0728, 0.075) | refuses `FoldedTriangle` | 3 | 3 | 3 |
| the same frustum at height 0.0225, 0.0231 (0.0728) | refuses `FoldedTriangle` | 1 | not read | not read |
| the same at height 0.0240 (0.0728) | meshes clean | 0 | not read | not read |
| flat shoulder ring, the same radii (0.0728, 0.075) | refuses `Triangulation` | 3 | 3 | 3 |
| disc, hole of radius 0.01 at 0.97 (1e9, 1, 0.1) | `Ok` with the hole filled | 16 | 12 | 16 |
| the same (0.01) | meshes clean | 0 | 0 | 0 |
| disc, the hole at 0.90 (1e9) | clean at 8; hole filled at 5 | 0 | 12 | 0 |
| disc less a rod tangent inside its rim (1e9, 0.1) | refuses (`UnresolvedWinding` at 8) | 4, all ties | 4 at 1e9, all ties | not read |
| plain cylinder (1e9 to 0.01) | meshes clean | 0 | 0 | 0 |
| plate with a round hole (1e9, 0.1, 0.01) | meshes clean | 0 | 0 | 0 |
| plate with a dovetail slot (1e9, 0.1) | meshes clean | 0 | 0 | 8, on straight sides |
| the same, the slot's bottom an arc (1e9, 0.01) | meshes clean | 0 | 0 | 4 |
| **`mesh` ci set**: 2,018 meshings, 7,418 faces, 20.85 million pairs at 8; 1,916 meshings, 7,288 faces at 5 | | 4, all in a thin D prism its test holds to a refusal | 4, the same body | 157, among them a notched pipe that meshes clean |

- With their chords cut by hand where the lens test fires, the flat ring (at 135°, 180°, 225°) and the disc with its hole at 0.97 (at 22.5°) mesh clean at every δ that fails today, the hole present, and the test then reads zero. The frustum cut the same way meshes closed (trace 7f).
- On the frustum at height 0.0231 the fold is strict (dots −1.73e-4, −1.73e-4, +2.27e-4 against a bound of 1.2e-15) and the unrolled chords cross only below 0.0228 (computed).
- **Torus faces, where the rule is not asked** (read separately): over the ci set at five pieces a turn the lens test fires 1,369 times in 26 tests, nearly all on meshes that are right, many of them ties at a tube's top or bottom. It does not fire on the thin torus's own fold, which is a lattice node (rule 1's).
- Not read: the slow set, `sweep`, sphere faces (the hook read none), torus faces at eight, and curved edges that are not conics beyond 192 pairs (none firing).
- The disc less a tangent rod at δ 0.01 (and at 0.1 at five pieces a turn) returns `Ok` with an edge four faces meet, and the lens test reads zero there; whether that mesh is wrong is not settled and is filed on its own.

The full text is trace 7i in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`.

</details>
