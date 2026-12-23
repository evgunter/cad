---
id: a-rests-piece-runs-to-every-stop-of-the-trim-however-far-off-it-is
kind: issue
title: A piece of a rest starts a near run to every stop of the face's trim, however far off the stop is, which is most of a rest's time beside a curved trim
status: open
opened: 2026-12-23
priority: P1
cost: M
branch: embed/a-piece-reads-the-stops-near-it
---

**Review tier: single, full, letter M** (EMBED orchestrator, 2026-12-23,
before any draw): a stop dropped wrongly is a silent wrong side, on a short
argument by a certified bound.

**What happens.** `by_feet` (`crates/topo/src/clearance/part_distance.rs`)
cuts the rest of an edge into pieces and asks of each whether a set of the
face's carrier about it lies on one side of the trim. For that,
`clears_every_stop` (`crates/topo/src/cell_region.rs`) starts a near run
(`geom_brep::NearRun::of`) from the piece to every stop of the trim, its edges
and its vertices, however far off each is.

**Measured** by the rest ask's lane, on a tree with every lane's head
(`embed/rest-ask-scratch`, 8456a444b4):

| | ellipse beside a cylinder (`cutaway_above`, 1 of 16) | spline beside a cylinder (a drum pair's union, 1 of 32) |
|---|---|---|
| the rest | 0.171 s, `Clear` | 2.40 s, `Clear` |
| its run to the trim as a whole, first | 130 cuts, 0.017 s | 66 cuts, 0.21 s |
| `by_feet` | 83 pieces, 0.153 s | 45 pieces, 2.14 s |
| cells of the face | none | none |

By stack samples of the drum, `clears_every_stop` is 68%: the runs' starts 44%
and their steps 24%. Only the end that a rest leaves from is near the face: 1
place of 33 along these is within ten bands.
