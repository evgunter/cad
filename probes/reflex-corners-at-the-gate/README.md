# Reflex corners on curved charts at the gate, diagnosed

Measurement only, for EMBEDGATE (2026-12-23). Tree: `embedgate/merge-main-2`
at `3e8f99a675` with PR 10100 (`97eea442b8`), PR 9967 (`e4dca70fb7`) and PR
10028 (`4df73ac156`) merged in, `f64`, default ε. Neither 1e-6 nor 1e-12 was
run, nor `Interval`.

`trace-and-switches.patch` applies to that merge. Its `CAD_PROTO` is a sum of
trial switches. **They are trials, not fixes**: no soundness argument and no
must-refuse rows. The `probe_*`, `ps_*`, `pc*` and `pa*` tests ask one
operation each.

- 16: a cone's convex corner at a vertex alone as a quadrant (from
  `embedgate/cones-measure`).
- 128, 256: PR 10100's cut on a cylinder, on a cone.
- 512: `held_to_ties` takes tier 3's side of an edge along a face
  (`Tier3Facts::edges_along`) where the edge has no tie.
- 1024: a pair stuck together is not refused where cells the band's width
  about the vertex certify it.
- 2048: `arc_pencil` takes the same fact for a tie, and is asked though the
  face whose surface is the separator is not presented.
- 4096: `present_notch` read on a cylinder, a cone and a plane.

`runs.tsv` has what each switch sum did. `stopped` is a run cut off, with no
verdict.

## The cap's corner of a line and a tangent rim (reading F)

Two unit rods crossed at right angles, each capped flat at the node. `A ∖ B` leaves half of `B`'s cap: a flat face whose corner at the node is a straight edge going into `A` and a rim that leaves along `A`'s ruling, tangent to its wall, and bends inward. The two meet at the node alone.

**The corner is presented, and its presentation reaches outside the wall.** A quadrant's axis beside a curved edge leans past the edge's tangent, by 1/16 of the other axis at the least (`LEANS`). Here the tangent lies in the wall, so the leaned axis leaves it: the sine across it is 0.0624 to the wall's outer side, and across the other axis 1 to its inner side. Order one reads two sides. Order two (`tangent_at`) wants the edge's bend, and the leaned axis is a straight line off the edge. The lean is a share of the axis and no length, so it is the same in every cell: read from half-width 1e-9 to 0.6, the pair splits at each.

| cell's half-width | across the rim's axis | across the line's axis | `tangent_at` |
|---|---|---|---|
| 1e-9 | outer, 0.06238 | inner, 1.000 | none |
| 1e-3 | outer, 0.0623 to 0.0624 | inner, 0.999 to 1.001 | none |
| 0.1 | outer, 0.055 to 0.070 | inner, 0.88 to 1.13 | none |
| 0.6 | outer, 0.019 to 0.179 | inner, 0.30 to 2.86 | none |

`cap-corner/cap_rows.rs.txt` is the pose, for `presentation_rows` on `embedgate/stuck-asks-a-smaller-cell`.

**What would read it (inferred, not built).** The rim read on past the vertex along its own circle. The line goes to the face's side of that circle, so the face lies on one side of it, and the whole disc is a larger face than the half. The same fixture with the whole disc is certified at order two in cells up to half-width 0.3 (`stuck_at_a_vertex_rows`). It needs the other edge decided strictly to the face's side of the continued rim, and the rim's own fact alone, since the continuation is no edge.

**Must refuse:** a line that leaves to the circle's other side; a rim that bends outward; the rim's fact absent or on the other side; a cap in the wall's tangent plane.

**Not every capped pose is this one.** The bore with the half rod stops on a cap that is a whole disc. Its rim is read at order two and a side is found, but tier 3 keeps no fact of the edge there. That is the tangency outside the other face's corner (reading E). Whether F's corner is on that body too is not known.

**All six poses with both rods capped** (`A ∖ B` and `B ∖ A` at 60°, 90° and 120°) stop at a cap against a cylinder at a vertex shared alone, none with a verdict in 400 s. The pose above is 90°. What they would stop at next is not known.
