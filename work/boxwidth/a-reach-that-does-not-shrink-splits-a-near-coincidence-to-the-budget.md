---
id: a-reach-that-does-not-shrink-splits-a-near-coincidence-to-the-budget
kind: issue
title: A reach that a smaller box does not shrink splits a near-coincidence by the band's edge to the budget, and one wider than half the band every near-coincidence
status: open
opened: 2026-12-26
priority: P2
cost: M
---

A refusal under a `solved::Reach` ends a leaf only where every reading within
the reach lies in one side of the band
(`crates/geom-core/src/predicate.rs`, `TwoEnds::reaching` and
`Allowance::no_smaller_bound_decides`). Where the reach shrinks with the box
that is met after a few splits. A reach that has a floor, as a shallow
crossing's bracket has, never meets it where the reading lies nearer an edge
of the band than the floor, and one of `(K − 1)·ε / 2` or more meets it
nowhere. The leaf is then split to the drive's budget. The answer is right, and
the splits buy nothing.

**Measured** in PR 11677, on a foot on a line read against a feature
(ε = 1e-9, `K` = 10), the box cut in halves at most ten deep, the reach the
foot's own and a floor added to it. Leaves, of 1024 at most; under the rule
before, which held the place to stay, each box was one leaf:

| Box (ε past the feature) | no floor | 0.01 ε | 0.1 ε | 1 ε | 5 ε |
|---|---|---|---|---|---|
| 4.5 to 5.5 | 1 | 1 | 1 | 1 | 1024 |
| 8 to 9 | 2 | 2 | 2 | 20 | 1024 |
| 9.5 to 9.9 | 3 | 3 | 11 | 1024 | 1024 |
| 9.9 to 9.99 | 4 | 11 | 1024 | 1024 | 1024 |

No corpus document is known to meet it. Each of the 35, its first three
continuous variables boxed alone by 1 mm and its box read as one leaf, but for
`cut_cylinder`'s first, which ran out of time: only `revolves_on_one_axis`
refuses a reading under a reach over a box. Split to 16 leaves at 0.1 mm it reads
5336 of them and refuses 364, and neither rule calls one of them final.

**What would end such a leaf.** A decision wants both ends of the reach on one
side, and they are never nearer than twice the floor. So with a reach that said
which part of it no box shrinks, a refusal would be final wherever the range,
less that part at each end, lies in one side of the band. At a floor that is the
whole reach that is the one reading, as before. Who knows the floor is the
search that made the bracket, so it would be minted there.

Done when such a leaf ends where nothing can decide it, or when the row says
why no document can reach one.
