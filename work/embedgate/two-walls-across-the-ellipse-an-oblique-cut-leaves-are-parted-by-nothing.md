---
id: two-walls-across-the-ellipse-an-oblique-cut-leaves-are-parted-by-nothing
kind: issue
title: "Two cylinder walls across the ellipse arc an oblique cut leaves are parted by nothing where one wall's seam ends at the node: the pair budget at 1e-6, minutes, and Departure at 1e-9"
status: open
opened: 2026-12-24
priority: P1
---

## Finding

A unit rod about `z`, less a unit rod about `y` that is first cut off by the
plane through the ruling at `(1, 0, 0)`, opening at `ω` from the wall there. The
construction is `less_a_rod_cut_off_at` in
`crates/sweep/tests/two_curved_rims_tangent_at_a_vertex_alone.rs`. The result is
refused at the gate, `f64`, on the first rod's wall 2v1 against each of the two
walls the second leaves, 5v5 and 6v3. Each pair is two cylinders across one
shared ellipse arc. Asked alone:

| ε | `ω` | answer | cost |
|---|---|---|---|
| 1e-6 | 5°, 2.8° | `Budget::Pairs` | 4,096 pairs in 17 to 20 s; at the gate's 65,536 the whole body had not ended in 280 s |
| 1e-9 | 5°, 2.8°, 0.5° | `Uncertified { Edge, Departure }` | 519 to 815 splits, 2 to 4 s |

At 0.5° and ε 1e-6 the boolean refuses first (`PierceCurvature`).

**PR 10363 did not cause it, and shows it.** Before that PR the body was refused
at once, in under a second, for another pair: wall 2v1 and the oblique floor 8v1,
stuck together at the vertex they share alone. That pair is parted now, and the
question goes on to these two. They spend the same with that PR's reading off.

## Narrowed to the seam (2026-12-24)

They are the shape of the tees' `A less B`: two walls tangent at a node they
share one arc of. PR 10175's reading of that node (`injective::arc_pencil`), and
its call where one of the two faces is not presented
(`embedgate/pencil-beside-an-unread-face`, not merged), were run on this body,
each pair of walls asked alone within 2,048 pairs of cells:

| the first rod's seam | 1e-9, `ω` = 5°, 2.8°, 0.5° | 1e-6, `ω` = 5°, 2.8° |
|---|---|---|
| at the node, as in `less_a_rod_cut_off_at` | both pairs refused, `Departure`, about 30 s a body | both `Budget::Pairs`, about 25 s |
| 0.3, −0.3 or 3 rad round from it | all embedded, under 1 s | all embedded, under 1 s |

So what is left is the seam. The pencil's reading asks for two edges of each face
at the node (`injective::one_arc_node`), and a wall whose seam ends there has four
edge ends. Tier 3 does keep the side, of the wall's corner between the seam and
the shared arc.

**Done when**, at both ε, this body, its seam at the node, ends embedded, or
refused within seconds.
