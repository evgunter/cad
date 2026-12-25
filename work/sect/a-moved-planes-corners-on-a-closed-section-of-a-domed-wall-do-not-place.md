---
id: a-moved-planes-corners-on-a-closed-section-of-a-domed-wall-do-not-place
kind: issue
title: topo: a moved plane whose new section with a domed wall is a closed loop does not place its corners
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by the review of PR 11177. A roof of two planes over a domed loft wall:
each plane meets the dome in one closed loop, and the roof's edges hold an arc
of each. Moving one roof plane or both refuses in all ten poses tried, on main
and on PR 11177. The poses are the family `dome` of
`review-probes/corner-root-11177/src/main.rs` on branch `sect/review-11177`.

What refuses, with PR 11177: `MovedCornersPass` in seven of the ten
(`crates/topo/src/replace_face.rs`), `CornerSection` with `NoRoot` in the two
where one plane goes up and the other down, and `ReanchorPastCarrierEnd` where
one plane goes up alone.

From the code, and not measured: the first is an edge read the wrong way
round. A new section that is a loop is
kept over one turn from wherever the march opened it (`derive_edge`), and
`read_ends` reads the edge's two ends as two feet on that turn. Where the arc
runs over the loop's opening, the second foot stands before the first. A loop
that the general rung marches is read in the turn about the old edge
(`section_marched`); a plane's section with a spline wall is not.

What to settle: a plane and spline-wall section that closes is a periodic
carrier, or is opened away from the old edge, so that the arc is one interval.
The other two refusals are to be read again once it is.
