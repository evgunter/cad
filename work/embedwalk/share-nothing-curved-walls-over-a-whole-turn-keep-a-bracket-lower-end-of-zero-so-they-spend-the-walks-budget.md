---
id: share-nothing-curved-walls-over-a-whole-turn-keep-a-bracket-lower-end-of-zero-so-they-spend-the-walks-budget
kind: issue
title: Two curved walls that share nothing, each over a whole turn, keep their bracket's lower end at zero until it stalls, so the bracket decides nothing and a pair in the band spends the walk's pair budget
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk]
---


## Finding

From the review of PR 9445 (`embedwalk/slab-caps`). The bracket of two
faces that share nothing (`crates/topo/src/clearance.rs`,
`least_distance`) parts a pair only when its lower end rises past the
band, and stops on `geom_brep::descent`'s stall after two levels that
do not narrow it. A cylinder wall's window is its whole turn
(`u = (-5e-324, 2π)` measured), so the root cells of two coaxial walls
overlap, and their boxes' separation and supports' gap are both zero
for the first levels. The stall fires with the lower end still at zero,
and the bracket reads `Least::Open`. The pair goes to the bound
question's walk, as on main, and spends its pair budget there.

The reviewers measured 80 coaxial-wall cases, all `Open`: radii 1 to
1e-6, gaps 1.1–30 K·ε, arcs 3e-4 to 1.2 rad (review runs 49720831305,
49722797565, 49724886560). The row
`clearance::bracket_rows::coaxial_walls_are_left_to_the_walk_at_any_gap`
pins this reading at a gap in the band and at 30 K·ε.

So the slab row's closure holds for the plane pairs and the revolved
notch it was built on, not for share-nothing curved walls. No built
body is known to refuse on this today. It is the shape a curved slab,
or a tube wall's inside against its outside, would reach.

## What a fix needs

A lower end that rises on curved cells before the stall: windows cut at
the seam so no root cell spans the whole turn, a stall that waits for
the cells to reach a size where the supports read, or a stall measured
on the lower end alone. Each changes what a stall is evidence of, so
weigh it against `[tolerance.measure]`.
