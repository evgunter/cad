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
[the row that this follows](a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md): `a` as there, `b` the box x 0.5–1,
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
