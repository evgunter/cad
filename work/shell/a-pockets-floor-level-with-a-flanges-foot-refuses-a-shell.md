---
id: a-pockets-floor-level-with-a-flanges-foot-refuses-a-shell
kind: issue
title: A pocket's floor level with the underside of a flange, or a little above it, refuses a shell: the two faces' boxes face each other and the faces do not
status: open
opened: 2026-12-29
priority: P1
cost: M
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
