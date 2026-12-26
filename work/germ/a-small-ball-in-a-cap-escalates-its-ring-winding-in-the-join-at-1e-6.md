---
id: a-small-ball-in-a-cap-escalates-its-ring-winding-in-the-join-at-1e-6
kind: issue
title: A small ball cut from a sphere cap escalates its ring's winding in the join at 1e-6, at some places and not others
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by QUAD, 2026-12-26, beside its own row on small rings
(`work/quad/a-ring-undecided-at-a-windows-last-round-refuses-a-sign-walk.md`),
at `CAD_TOLERANCE_EPS=1e-6`.

**The pose**, which
`crates/sweep/tests/a_small_ring_in_a_spline_bounded_cap_is_measured.rs`
builds: `core()` is what a cylinder of radius 0.5, off the centre, keeps of the
unit ball, and `bead(r, place)` is a small ball about a point of its sphere
face. Of `topo::subtract(core, bead)` at the twelve places:

| `r` | 1e-6 | 1e-9 |
|---|---|---|
| 0.12 | all build | all build |
| 0.05 | places 0 and 2 refuse | all build |
| 0.02 | places 0, 2, 3 and 10 refuse the same way; 6 escalates `Coincidence(SectorSide, Moot)`; 9 refuses `Join(BooleanJoin(SectionInvariant))` | not run |

    Escalated { decision: SelfCheck(RingWinding), margin: 2.03e-6 (at 0.05),
    1.72e-6 (at 0.02), band: (1e-6, 1e-5), predicate: "EdgeFacePose::BellyGraze" }

It is not only the coarse ε: of balls of radius 1e-3 at the same places, the one
at place 3 escalates the same way at 1e-9 (the review of PR 11587).

The ball is fifty thousand times ε wide and stands well inside the face, so
nothing about the pose is near a coincidence. The margin has the size of the
one in `a-ball-in-a-cone-escalates-on-a-ring-paths-lean-at-1e-9-and-1e-6`
(2.04e-6), which the same check refuses through another predicate: look at the
two together. That it is the same cause is a guess.

**Done when** the twelve places build at 1e-6 for 0.05, and the ring test runs
that radius at every ε.
