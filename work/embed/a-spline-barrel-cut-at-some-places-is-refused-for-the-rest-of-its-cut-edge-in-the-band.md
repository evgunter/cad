---
id: a-spline-barrel-cut-at-some-places-is-refused-for-the-rest-of-its-cut-edge-in-the-band
kind: issue
title: A plain spline barrel cut at 0.135 and 0.594 of its turn is refused at 1e-9 for the rest of its cut edge, and cut at 0.14 and 0.6 is embedded
status: open
opened: 2026-12-29
priority: P2
---

## Finding

Found by the review of PR 12123, whose change it does not turn on: it is refused
with that PR and without it. Reproduced at ε 1e-9, `f64`, depth 40, 65,536 pairs,
by `clearance::embedded` on the closed walls of
`crates/topo/tests/a_face_across_its_walls_seam_is_embedded.rs` (`barrel(1.0, 0.0)`
and `straight_barrel()`, period 1), each a solid cut along two generators:

| cut at | on `U` and on `V`, either wall |
|---|---|
| 0.135, 0.594 | refused |
| 0.125, 0.594 | refused |
| 0.14, 0.6 | embedded |

Each refusal is `BracketBudget` at `ClearanceRead::SelfGap`, out of its 4,096
bracket pairs, for a rest (`Rest(EdgeKey(6v1))` off the shared edge 5v1 between
the bottom, 1v1, and the wall, 3v1, on the first). The rest's distance is
bracketed at `9.954e-9` to `1.0937e-8` m, about the band's edge, `10 ε`. Asked by
the pair, all of the first barrel's pairs of a bottom, a top and a wall, and of its
two walls, refuse so. The review also met `BandGap` there.

The edges are the generators the barrel is cut along, a metre long, and they
leave the rims' planes at a right angle on the straight wall. So nothing about the
solid is thin: what is in the band is the place the rest is asked from. Moving the
cuts by a hundredth of a turn frees it, so the answer turns on where the bracket
lands and not on the shape.

`work/embed/a-rests-head-on-a-finely-fitted-spline-stops-inside-the-band.md` is the
same reading refusing on a finely fitted edge at the least ε. Whether the cause is
one has not been traced.

## Done when

The three cuts give one verdict on both walls, `Embedded`, held by a row.
