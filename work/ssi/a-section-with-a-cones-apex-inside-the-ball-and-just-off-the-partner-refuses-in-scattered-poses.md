---
id: a-section-with-a-cones-apex-inside-the-ball-and-just-off-the-partner-refuses-in-scattered-poses
kind: issue
title: A section with a cone's apex inside the region's ball and a little off the partner refuses TubeProbeSilent in scattered poses
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Found by the review of PR 12458. That PR grades the march's steps beside every
cone's apex, and closed
`a-section-that-passes-a-cones-apex-within-microns-refuses-in-scattered-poses`,
where the apex is just outside the ball. This is what is left, on main before it
as well.

Poses of `probes/r12458_cube.rs` (`review/PR-12458/` on
`importgate/review-region-bounds`), each refused `TubeProbeSilent`:

| ε | pose | the apex off the partner by |
|---|---|---|
| 1e-9 | `kc 18`, `kc 84`, `kc 9`, each `1 1 0 2` | 4e-8 to 2e-7 m |
| 1.37e-12 | `kk 29 1 1 0 2` | 2.5e-8 m |

Of 4,786 reads drawn beside an apex at the three ε, 110 refuse this way: 30 with
the apex inside the ball, 73 with it outside within 1e-6 m of the sphere, 7
further out.

The poses tried refuse alike with the grading's floor at zero and with its factor
at 2, so neither is the cause. What is was not read.

## Done when

The poses above are carried, or refuse by a reading that names what the geometry
leaves undecided.
