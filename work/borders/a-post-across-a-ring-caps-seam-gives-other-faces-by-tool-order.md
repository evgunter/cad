---
id: a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order
kind: issue
title: A block less a ring's cap and a post across the cap's seam has other faces and names when its tools are listed the other way round
status: open
opened: 2026-12-25
priority: P1
cost: M
---


## Witness

The cap is `tube(1, 0.3)`, its seam at y = 0, less a block x < 0.8. A block x
from 0.5 to 3, y from -2 to 2, z from -1 to 0.05, less that cap and a post x
from 0.9 to 1, y from -0.2 to 0.2, z from -2 to 2. Measured at `f64` and the
default ε, through Python:

| Tools listed | Faces, edges, vertices | Tied names |
|---|---|---|
| cap, post | 12, 27, 18 | 0 |
| post, cap | 13, 35, 25 | 5 |

The volume is the same. A post x 0.9..1.1, y ±0.5, one x 1.05..1.15, y ±0.2, and
one with its top at z = 0 do the same. A post at y 0.1..0.4, clear of the seam,
gives one result in both orders, as does the first post with the ring's seam at
30 or 60. Main before PR 10527 (`61e3382bf6`) gave the second line for both
orders. Both bodies are sound and named, and a name saved from one order may
have no counterpart in the other. A result that turns on the order of the tools is against
`docs/DESIGN.md` `[operations.operators]`.

Of 402 subtracts of two tools (a ring, its cap, a strip of it, a rod, a cone or
half a rod, beside a post or a slab), 13 give other counts by order, and none
did on that main, where 14 built in one order only. Beside the cap and a post
they are:

- the cap or the whole ring and a slab x 0.6..1.4, y ±0.9, z -0.1..0.02, whose
  top lies just under the block's: 18 faces against 19 and 13 against 14, with
  the ring's seam at 0 or 30, and for the whole ring at 90 and 180 too;
- the first three posts with the block's top at z = -0.1: 12 faces in both
  orders, 27 edges against 30.

With the cap as the body the same happens, and so with a round post and with
three tools in a list.

## Why

The merge holds a ring's cap back (`Body::held_cap` in
`crates/topo/src/merge_faces.rs`), so the cap keeps its seam. What is glued
later depends on the step:

- **Cap first.** Beside the block the pieces of the cap's wall meet round no
  hole, so they glue, and the seam goes. The post then cuts one face.
- **Post first.** The post's hole crosses the seam before the glue. The wall's
  four pieces then go round the hole, the last edge between them would join the
  hole to the outline, and on a torus the merge refuses that run whole
  (`Doubled::PeriodCut`, `MergeCoplanarError::PeriodClosure`), since the edge
  might be the one that keeps the face's period open.

Here it is not: the wall winds round nothing. The glue has the reading that
tells the two apart, for the parts of a run that a wrap edge divides
(`Doubled::RoundAHole`): the survivor's own lift places each loop. It is not
asked of a whole run.

## Done

When both orders of the four posts give one result, and a wall that does wind
still keeps the edge that holds its period open.
`a_block_less_a_ring_cap_and_a_post_builds_in_both_tool_orders` in `editor-core`
then compares the names of the post across the seam too.

## What PR 11252 tried (2026-12-26)

That PR states where a curved wall keeps a seam (`crates/topo/README.md`,
`[topo.seams]`) and builds it on cylinders and cones. Three forms of the rule
were built and measured on a torus against main `de775e13e`. Each gave the
witness above one result in both orders, and each lost something main has:

| On a torus | What it lost |
|---|---|
| a wall that does not wind is glued whole | a cap with a notch, a slot or a hole in it is not cut again: the second section crosses no edge |
| the authors' cuts stay, the tube's wrap edges go | the cap x > 0.8 of a ring whose bands meet at the tube's top and bottom (`circle_split`, phase 90°) is not cut again at x = 1.2, which main builds where the ring's seam stands at 0 or 10 degrees; nor is `tube()`'s cap, seam at 30, cut again at z = 0 |
| no edge goes | no model. More names are tied than on main, in 19 of 36 orders of the nine scenes that the second form had made worse |

So a torus is left as main has it, and this row is open. What has to come first:

1. A section that lies inside a face on a torus and crosses no edge of it
   (`work/secttorus/a-cut-round-a-torus-cap-crosses-no-edge-and-refuses.md`).
   No edge then has to stay for a later cut, and a cap can be one face.
2. Until that, an edge that stays divides a wall into pieces that one cut can
   part again, and two such pieces tie where the names cite only the cut
   (`work/borders/two-pieces-one-curved-face-divides-tie-though-a-members-own-wall-tells-them-apart.md`).

The names have one more cause. A corner that a fold step ties keeps the step's
own spelling (`cite_member_edges` in
`crates/editor-core/src/names/emit_union.rs`, `Entry::Tied`), where N2 reads it
off the finished body. An edge that crosses one face four times ties so. The
witness is `tube(1, 0.3)`, x > 0.8, y > -0.6 and -0.1 < z < 0.25, as one
intersection. With such a row read as the others are where only seams meet, and
no edge going on the torus, the 16 of its 24 orders that build had one set of
names; before both, three.

## Read 2026-12-26 (nothing run)

Confirmed in `crates/topo/src/merge_faces.rs`: `Body::doubled` picks
`Doubled::PeriodCut` for a whole curved run from the kind and the surface alone
(`simply_connected`). It takes the survivor and reads neither the run's loops
nor its other faces. `Doubled::RoundAHole` is built in one place,
`Body::adopt_part`, for a part of a skipped run (`Body::wrap_parts`,
`Body::one_face_parts` since PR 11252).
`Body::held_cap` also calls `absorption` with `PeriodCut`, so a change to the
whole-run reading has that second caller to consider.

## The row's test runs out of time at the least ε (GREEN, 2026-12-28)

`editor-core::all a_ring_through_a_wall_unites_and_names::a_block_less_a_ring_cap_and_a_post_builds_in_both_tool_orders`
was killed after 760 s at the least ε in the nightly of 2026-12-28 (run
52231440220, main `2d867c8eb8`, shard least 5 of 5), one of the reds new
since the nightly of 2026-12-27. It passes at 1e-9 and 1e-6 there. A time-out is
held here, on the row that owns the test, and not pinned (GREEN, lane C, round
14). Which merge made it slow, and whether the post-first order is the one
that runs long, were not looked into.
