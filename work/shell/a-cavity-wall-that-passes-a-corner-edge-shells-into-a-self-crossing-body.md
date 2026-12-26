---
id: a-cavity-wall-that-passes-a-corner-edge-shells-into-a-self-crossing-body
kind: issue
title: A cavity wall that passes a corner edge over part of its height shells into a body that crosses itself
status: review
opened: 2026-12-24
priority: P0
cost: M
branch: shell/cavity-face-simple
pr: 10916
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

**A caller has a check today.** `validate_geometric` accepts every one of
these bodies and `validate_pseudomanifold` refuses every one. So the
census is a second place that a fix could take its reading from.

**What is missing** is the reading that a moved face's boundary is simple.
`topo::draft_faces` had the same fault and asks it first:
`crate::validate::loop_own_contact` reads one loop against itself, and
`draft.rs` (`loops_stand_apart`) drives it over every changed face. With
that asked, the pair reading is exact. A shell also has cavity faces that
are no plane, whose boundaries `loop_own_contact` reads only where the
edges are lines and circles.

Done when the poses above refuse, and a random row shells flat-faced
parts against an oracle that is not the shell's own.
