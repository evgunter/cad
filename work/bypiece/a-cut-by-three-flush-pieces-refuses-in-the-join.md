---
id: a-cut-by-three-flush-pieces-refuses-in-the-join
kind: issue
title: "A cut by three flush pieces refuses in the join (NotSameFace), and a cut by each in turn builds"
status: open
opened: 2026-12-26
priority: P2
---

Drawn by `a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs`), seed `0x100035` at
effort 2. The target is `[2, 4] × [0, 3] × [2, 3]`; the tool assembles

- `[3, 4] × [3, 4] × [0, 4]`,
- `[2, 3] × [1, 3] × [1, 4]`,
- `[0, 4] × [2, 3] × [3, 4]`.

| How it is cut | Answer |
|---|---|
| `topo::boolean_op_with`, in every order of the three | `Join(BooleanJoin(Euler(NotSameFace { .. })))` |
| `topo::boolean_by_solid` | the same: the target is one solid, so it is one run |
| the three united first, then the cut | the same |
| by each of the three in turn | builds: one solid, volume 4, which is right |

The assembly's cut refused before pieces were united too (`VertexReadTwice`), and
the united tool's refused as it does now. So the defect is the join's, on a tool
whose one solid is flush with the target along several faces. Not traced further.

The row above lets a cut refuse `Join` for this draw (`FLUSH_REFUSALS`).

**Not the germ on a flanker that lies on the crossed face.** An edge-edge germ
beside such a flanker goes on the edge's other one (`recl::crossing_beside`), which
ends one `Join(NotSameFace)` of a face that holds the other solid's line. By run,
this cut refuses the same with that rule and without it, its tool assembled or
united first.

## Done when

The cut builds, and `Join` comes off that list for cuts.
