---
id: a-level-split-thirty-eps-below-an-eggs-pole-does-not-answer
kind: issue
title: A level split 30 ε below an egg's pole gives no answer in fifteen minutes
status: dispatched
opened: 2026-12-30
priority: P1
cost: M
branch: ssi/egg-pole-split
---

Found by the review of PR 12336, in release, at f64, ε 1e-9. That PR did not
cause it.

An egg of four walls, 2.3 tall and unweighted, split level 3e-8 below its
pole, had not answered in fifteen minutes, when it was stopped. Three stacks
sampled in it stood in `ssi::exhaust::sweep`. The body is the egg of `sweep`'s
`a_wall_cut_clear_of_its_collapsed_side` with every weight 1.

A refusal would be a right answer so near the pole. A search with no answer is
not: a user cannot tell it from a hang. Whether it ends at all is not known.

`splice/a-plane-a-few-bands-off-a-spline-walls-pole-refuses-to-split` has the
planes along the axis, which do answer, in up to 40 s.

**Done when** the split answers in seconds, built or refused.

## Traced, 2027-01-02

Release, ε 1e-9, main `f0d4041628`, four unweighted walls, other builds on the
box, each run stopped at 300 s.

| below the pole | cells of the regularity sweep, a wall | its time, a wall | the split |
|---|---|---|---|
| 1e-2 m | 187 | 0.35 s | 4.9 s, builds |
| 1e-3 m | 763 | 1.3 s | 6.5 s, refuses |
| 1e-4 m | 1,531 | 3.2 s | 13 s, refuses |
| 1e-5 m | 6,139 | 12 s | 48 s, refuses |
| 1e-6 m | 24,571 | 39 to 48 s | 181 s, refuses |
| 3e-7 m | 49,147 | 97 to 109 s | stopped on the third wall |
| 1e-7 m | 49,147 | 83 to 98 s | stopped on the fourth wall |
| 3e-8 m | not known | over 299 s | stopped in the first wall's sweep |

No loop starts a sweep again: each wall is swept once for regularity, once for
seeds and once for the accounting. At 3e-8 m the sweep has its 200,000 cells
(`REGULARITY_CELLS`) at about 1.8 ms each, so the split would end in some 25
minutes. That is worked out, and was not waited for.

`UvRect::split` halves a cell's longer side in chart units, so cells stay
square. Near the pole the plane's height varies along `v` alone, and the strip
where a cell is neither regular nor excluded is as wide as the wall and thin in
`v`. So the count grows as one over the root of the distance. This is read from
the code and the counts; no other rule was run.
`sectarms/a-cylinder-a-little-into-a-flat-loft-wall-takes-two-minutes-an-operation`
is the same strip along a flat wall.

The refusals from 1e-3 to 1e-5 m are `Finish(WedgeEscalated)` on the arm, which
is `splice/a-split-or-a-cut-beside-a-spline-walls-collapsed-side-reads-no-arm`.
At 1e-6 m the split refuses `Join`, `DescriptionUncertified` at an edge's start.
