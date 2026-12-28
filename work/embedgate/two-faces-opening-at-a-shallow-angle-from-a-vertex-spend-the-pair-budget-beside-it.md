---
id: two-faces-opening-at-a-shallow-angle-from-a-vertex-spend-the-pair-budget-beside-it
kind: issue
title: "Two faces opening at a shallow angle from a vertex they share alone can spend the whole pair budget beside it, in a wide band"
status: open
opened: 2026-12-24
priority: P3
---

## Finding

Two faces stuck together at a vertex they share alone are split where a narrow
cell there parts them (`injective::parted_in_a_smaller`). The cells that hold
the vertex are then certified, once they are narrow enough. **The cells beside
the vertex, which do not hold it, are read by nothing but distance.**

Where the two open at an angle `ω` and one face's edge bends away from the
other at a curvature `κ`, the two stand `κ·sin ω·t²/2` apart at a distance `t`
from the vertex. That is in the band out to about `√(2Kε/(κ·sin ω))`. The cells
at the vertex certify out to about `sin ω/κ`. Where the first is the farther,
cells between the two are neither certified nor cleared at any depth, and the
walk splits them until its pair budget is spent. For `κ = 1` the two are equal at
`sin ω = (2Kε)^⅓`: 0.027 at ε 1e-6, 0.0027 at 1e-9.

**Posed** (`presentation_rows::stuck_at_a_vertex_rows`,
`a_shallow_opening_in_a_wide_band_spends_the_pair_budget`): a unit disc whose rim
touches a unit cylinder along its ruling, the gate's own walk run over the pair.
At ε 1e-6, of six placements of the walk's cuts about the vertex:

| `ω`, rad | hold |
|---|---|
| 0.026 and less | none |
| 0.028 to 0.042 | one: the vertex on the cuts |
| 0.05 | three |
| 0.07 | five |

Those that hold take at most 179 splits. The rest did not end in 40 s; the four
run to their end spent all 65,535 splits, in 155 to 175 s each in a test build
with four running at once. At ε 1e-9 and 1e-12 every placement run from 0.5 to
0.01 rad holds, in at most 247 splits, and below about 0.0085 rad no narrow cell
certifies and the pair is refused at once.

**No real body is known to do it.** Two leaning bosses and two leaning holes on a
plate, opening at 5°, 2.8° and 0.5°, hold at 1e-6 in at most 199 splits. The wall
and the oblique floor of a rod less a crossing one, cut off at 5° and 2.8°, hold
too.

**A wider narrow cell trades one cost for the other.** The ask reaches the band's
width from the vertex. Reaching 0.027 instead, at ε 1e-6, the posed pairs at
0.026, 0.018 and 0.01 rad are refused within one split, and those at 0.5 and
0.0873 rad and all the leaning bosses and holes still hold. But it would refuse
a valid pair that the walk does part: the wall and the oblique floor of that rod
read no at 0.018 (ε 1e-6) and at 0.027 (ε 1e-9). So the band's width stays: it
spends time on pairs that are refused in any case, and refuses none that hold.

## What a fix needs

A reading of the cells beside the vertex. One that would serve: certify the pair
on the two cells grown to hold the vertex, as `injective::strip` grows a pair to a
shared edge. A certificate is a claim about the two rectangles' points, so one on
the grown rectangles holds on the cells. It would read every cell within the
distance the cells at the vertex certify to, wherever the cuts fall, but not the
stretch beyond that where `sin ω` is under the bound above.
