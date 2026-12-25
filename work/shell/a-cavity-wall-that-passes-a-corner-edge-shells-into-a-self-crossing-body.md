---
id: a-cavity-wall-that-passes-a-corner-edge-shells-into-a-self-crossing-body
kind: issue
title: A cavity wall that passes a corner edge over part of its height shells into a body that crosses itself
status: open
opened: 2026-12-24
priority: P0
cost: M
---

`topo::shell` returns `Ok` with a cavity whose own face crosses itself.

**The pose.** The block `[0,4] × [0,3] × [0,2]`, joined to a square post
over `z` 1 to 3 that is turned 45° about `(3.5, 1.5)`, with corners at
`(4.05, 1.5)`, `(3.5, 2.05)`, `(2.95, 1.5)` and `(3.5, 0.95)`. One corner
edge stands 0.05 out of the block's `x = 4` wall. That wall leans out by
1° from its foot (`topo::draft_faces` by −1° from `z = 0`, which serves).
Then `topo::shell(body, t)`:

| `t` | answer |
|---|---|
| 0.03 and less | `Ok`, and sound |
| 0.04 to 0.075 | `Ok`, **and two sides of the cavity's leaning wall cross** |
| 0.08 and more | refuses, an edge has lost its length |

At 0.8° the wrong range is 0.06 to 0.08, and at 1.1° it is 0.03 to 0.06.
Measured on `newverbs/draft-kernel` at `f64` and the default ε, with the
segment-against-segment oracle of `crates/sweep/tests/draft_fuzz.rs`
(`Polyhedron::sides_cross`).

**Why.** The post's faces are oblique to the wall, so its corner edge
moves in by `t·√2` while the wall moves in by `t`, and near the top of the
wall the corner ends up behind it. No edge loses its length, because the
wall still meets the post lower down. The two cross along the one line
that their planes share, on both sides of their common edge.
`moved_walls_cross` (`crates/topo/src/shell.rs`, `walls_cross`) cuts each
face by that line and takes the common edge out of the overlap. The
wall's boundary crosses itself on that very line, so its cut there is not
what the face covers, and the crossing is written off with the joint.

## What was found on main, 2026-12-24

**No wrong body was served any more, and the refusal did not help.** Since
the row was measured, tier 3 reads a planar face's loops against
themselves (`crates/topo/src/loop_crossing.rs`), so the shell's closing
gate threw the assembled body away: "the assembled thin solid is not a
finished body ... a face's boundary crosses itself", four times over. The
thicker walls refused with "edge 14v3's description does not certify: this
edge's parameter interval runs backwards". Neither tells a person what to
change.

**The reading is now asked where the cavity is made**, of every face the
offset moved, by one function for all three offset doors and
`topo::draft_faces` (`crates/topo/src/edges_apart.rs`). Until then only the
general door asked it (`ReplaceFaceError::MovedEdgesMeet`), and the door
for flat solids and the door for solids about one axis let it through. Each
moved edge is read against every other edge of its two faces, in one loop
or two, on any carrier. So:

| face | what it gets |
|---|---|
| a plane, whatever its edges | the reading |
| a cylinder, cone, sphere, torus or fitted face | the reading, the same one |
| two edges the reader gives no answer for | a refusal: `MovedEdgesUnread`, or `Escalated` in the band |

| `t` at a lean of 1° | main | now |
|---|---|---|
| 0.03 and less | `Ok`, sound | the same |
| 0.04 to 0.075 | `NotValid`, with no recourse | `MovedEdgesMeet`: use a thinner wall |
| 0.08 and more | a raw certificate reading | `MovedCornersPass`: use a thinner wall |

At 0.8° the crossing range is 0.06 to 0.08, and at 1.1° it is 0.03 to 0.07.
With the foot or the top opened, each pose reads as it does closed.

**One sound body refused on the way.** At ε = 1e-6 a quarter-turned
vessel with a torus wall came back `MovedEdgesUnread` from the axial door:
a rim and the section arc that leaves it at a corner. The walk of two
curves stops cutting a piece at a floor, and where the floor lay between
the band's two widths (7.7 µm there) no piece was ever decided to be
within it, so the walk cut one down to no length until its budget was
spent (`stops`, `crates/geom-brep/src/curve_pair/walk.rs`). It now stops
at a piece that is within the band.

**What the reading does not see** is a hole carried whole past its face's
outline, which meets no edge of it. Tier 3 refuses that body (its check 9).

The random row is `crates/sweep/tests/shell_flat_parts.rs`.
