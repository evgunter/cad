---
id: a-pockets-floor-level-with-a-flanges-foot-refuses-a-shell
kind: issue
title: A pocket's floor level with the underside of a flange, or a little above it, refuses a shell: the two faces' boxes face each other and the faces do not
status: closed
opened: 2026-12-29
closed: 2026-12-30
priority: P1
cost: M
pr: 12362
branch: shell/facing-walls-are-read-by-their-faces
---

A cup of 6 by 6 by 3 with a pocket of 2 by 2, 2 deep, and a flange round its
top half: the outside is cut back by 1 all round, up to the height `h`. Shelled
by 0.2 (every wall is 1 thick or more):

| `h` | the pocket's floor, at 1.0 | shells |
|---|---|---|
| 1.01 | below the flange's foot, air between the planes | yes, to its volume |
| 1.0 | level with it | no: "face each other across 0 m of material" |
| 0.99 | above it by 0.01 | no: "across 0.01 m of material" |

*Why.* `wall_clearance` (`crates/topo/src/shell.rs`) reads whether two flat
faces lie over each other on their boxes (`footprints_may_overlap`). The foot of
the flange is a ring round the pocket, so its box holds the floor's box and the
faces share no point in plan. Its doc says that the gate may refuse so.

*What closes it.* Not tried: whether the two faces' regions, each grown by the
wall, meet in plan, in place of the boxes. Level planes need that reading as
well. `lies_outside` cannot clear them, since to the band the two sides of a
sheet thinner than it are level too, and those would pass through each other.

Found on `shell/a-slots-air-is-no-wall`. In that unit's random blocks with one
to four cuts, 6 of 548 refusals for walls too near were of this kind.

*Closed so.* Two faces nearer than two walls are refused at once only where a
point is shown that lies in both. Any other pair is read on the moved cavity by
its edges: each two of them have to be shown apart, and a corner of each outside
the other (`crates/topo/src/shell/in_plan.rs`). The moved faces already reach as
far as the corner solve took them, so nothing is grown there. Where a pair
passes so, every solid of the body with a round wall is asked for its cavity at
every scalar, as beside a slot.

*Left.* Two faces that only touch in plan, a pocket as wide as the housing over
it, still refuse. So does a slot that comes out over a foot level with its
floor, `a-corner-of-four-flat-faces-whose-moved-planes-part-refuses-a-shell`.
