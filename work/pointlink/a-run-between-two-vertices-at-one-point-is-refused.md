---
id: a-run-between-two-vertices-at-one-point-is-refused
kind: issue
title: A section's run that comes in at one vertex and goes out at another at the same point has no null edge to ride
status: parked
opened: 2026-12-27
priority: P1
cost: H
blocked_on: [a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations]
---

Where a face touches itself at a point, its loop has two vertices there, and a
section may come in along an edge of one and go out along an edge of the other.
The result's corner has to be at one vertex, and minting a null edge at each of
the two does not give that. The pose, seed 1 of
[the row that this follows](../boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md): `a` as there, `b` the box x 0.5–1,
y 1.25–1.5, z 0.5–1.25, operation `a ∩ b`. Today it is the crossing records
that come out odd.

The design is decided: `probe/briefs/design/what-a-point-holds-decision.md` on
`boxfinish/briefs` at 606c565d19e, with the two designers' reports beside it.

**What to do** (its step 4): join the two vertices across the face, inside the
arc that the run passes through, and contract the null edge, before the plans
are minted. `splitting::section_cones` does this for the split with
`fuse::fuse`. Open, and to be settled by building it: a run that passes between
the two vertices in two arcs; the rings of a face that `mef` divides; and
whether `a − b` on the least document needs the same step at its output, on
which the two designers' hand traces differ.

**Done when** seed 1 builds in all six operations with its right volume, and
the typed limit that the first steps leave here is gone.

## Measured (2026-12-27)

Of the 194 drawn documents with a face that touches itself:

- **19 refuse `RunBetweenVertices`** in `b ∪ a`, `a ∩ b` and `a − b`. Seed 1 is
  the least one kept, as a row of `a_boolean_where_a_face_touches_itself`.
- **21 build `a − b` and are refused at rest**, `PinchCornerCrossed`. Read by
  hand on seed 212: nothing is recorded wrongly. In `a` the face's edge runs
  through the point with no vertex there. The cut ends an edge of `b` on it, so
  the result has a vertex on each of the two, and the face's 297° corner at one
  holds the edges of the other. The two vertices have to become one at the
  output, or the face two.

**How the limit is told from a broken invariant.** A run along an edge at each
vertex leaves each of two pairs an odd count of crossings. The one left at
either is of the face across the edge, and not of the face that touches itself:
the two are found by the edges that one of its arcs ends at
(`Pinches::run`). An odd count with no such arc stays an invariant's error.

## Measured (2026-12-29)

A boolean divides a planar face that its boundary cuts apart at a point, at its output
(`crates/topo/src/boolean/cut_apart.rs`), so `a` has two faces there and one vertex. Seed
1 builds in all six operations with its right volume
(`a_boolean_where_a_face_touches_itself::a_run_from_one_face_to_the_other_builds`), and
so do the kept corner turned over and two solids that both had such a face. The 194
documents are not measured again.

What is left of the limit is an operand that no boolean made. The gate admits one until
[its row](../borders/the-gate-admits-a-face-of-two-regions-that-meet-at-a-recorded-point.md)
is done. If it then refuses, `RunBetweenVertices` has no planar pose, and whether a curved
face reaches it says what of this row stands.

## A pose with no face that touches itself (2026-12-28, BOXFINISH)

Two solids of one operand touch along a circle, and each has a seam that ends at one point of it. So two vertices of that
operand stand at one point of a plain face of the other.

**The document**, `f64`, ε 1e-9, with the code of PR 11982 (6ba8b882678): a plate `[-2, 2] × [0, 1] × [-2, 2]` met with a
wider one, `[-3, 3] × [0, 1] × [-3, 3]` less the full turn about `y` of (1, 1), (0.85, -0.5), (1.15, -0.5). The ring cuts a
disc free. The ringed one met with the plate builds 2 solids. The other order escalates, `GermOrderRead::Order`, as do the
plate less the ringed one and the ringed one united with the plate.

- **Two pierces at one point.** The disc's seam and the outer solid's end there. Each has one run, its germs the circle's
  tangent both ways: (−t, +t) and (+t, −t), of one bend.
- **Each tie rests on the other.** `vtxfac::tie_breaks_after` orders two tied germs by their runs' other germs, and
  those are the other tie.
- **The other order never asks.** The ringed solid's flat sector in the shared plane reads `Out` as B and `In` as A, so
  as A neither vertex has a run.
- **The tie is not the cause.** Answered by hand, one way all three operations refuse in the join, `LoopTurn`, two edges
  together: the one circle twice. The other way they escalate there. PR 11973 and PR 11970 merged in change none of it.
- **How common**: of 250 drawn plates with such rings, 121 refused so in their first meet. In the first 50 or so drawings
  every refusal, 137 of them, had this pose. The rest were not looked at.

**Done, for this pose, when** the plate met with the ringed one builds in both orders, at the volume `16 − 0.2π`, and the
less and the united answer in both orders too.
