# EMBEDCORNER coordinate-line-corner — measurement (never merged)

Harness: `short-shared-edge-measure`'s census door (`TMP_GATE`), ported,
plus `TMP_FIXTURE` (run one fixture of the window cut), `TMPASK` (each
split's label) and `TMP_PC` (prints at `sheets`, `curved_walls` and the
line corner's refusals). Debug builds, `f64` asks. Before: main
`842cb9990` + harness. After: that tree with the unit branch merged.
`*.refusals`: the refusal lines and the labels (`Embedded` asks dropped).

| witness | before | after |
|---|---|---|
| window cut, rounded cylinder | 108 E 28 R | 120 E 16 R |
| window cut, the other five fixtures | 518 E 36 R | 518 E 36 R (no ask moves) |
| window cut, whole | 626 E 64 R | 638 E 52 R |

The 16 torus `4v1` × cylinder asks across the parallel `7v1` all move:
12 to `Embedded`, 4 to the cylinder × cut plane across the ellipse
(`split:unparted`, an exit the before run already has 3 of).

Tour walk (`embed_walk`, release): 82 of 85 both times, the benches
`Crosses (1v1, 8v1)` both times; fewer splits in `tiltedcut_above`
472 → 430, `tiltedcut_below` 66 → 24, `cutaway_above` 1054 → 986,
`cutaway_below` 2099 → 1974.

Mutants: `mutants.py`, over topo's `injective::` rows (table in PR 8159).
