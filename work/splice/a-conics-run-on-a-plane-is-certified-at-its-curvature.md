---
id: a-conics-run-on-a-plane-is-certified-at-its-curvature
kind: issue
title: a conic's run on a plane is certified at the conic's curvature, so a long shallow run spends the run budget and its root refuses
status: open
opened: 2026-12-22
priority: P2
cost: M
refs: [an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out]
---


Filed by SPLICE's gap-end lane, 2026-12-22, from its own unit (`splice/gap-end-escalates`).

## The finding

`carrier_distance::run_within_reading` bounds the distance's second derivative along the carrier by `piece_curl`: on a plane, whose level sets are flat, by the carrier's curvature alone (`curvature_hi_over`). For a conic against a plane the distance is `n·(C(t) − o)`, whose second derivative is `n·C''`: the curvature times the cosine between the plane's normal and the conic's principal normal, which is small where the conic's plane is nearly the plane's.

So a long run of a circle nearly parallel to a plane, on it throughout, needs about `ℓ ≤ √(2ε/κ)` per piece and spends `RUN_BUDGET` (256 pieces) past about `256·√(8ε/κ)` metres. Since every run reader is three-valued (C5, PR 9733's ruling: a run whose certificate did not finish joins neither way), a root whose place turns on such a run refuses where the plane door used to read it as not joined.

The witness: `topo/tests/a_trace_reads_a_piece_against_its_carrier.rs`, `an_arcs_crossing_is_levered_at_its_reach_from_the_crossing`: a circle of radius 10 tilted 1.2e-9 off the floor, its start 0.02 rad (0.2 m) from its crossing and 2.4e-10 m off the floor. The run from the crossing to the start is within 0.24ε throughout, but the curvature bound (0.1 m⁻¹) wants pieces of 1.4e-4 m at ε 1e-9, about 1,400 of them, and the arc refuses on the meter `curve_face_end_run_budget` (the run's certificate ran out, `carrier_distance::uncertified`). Main answered the crossing `Inside`, which C5 does not give (the start owns it by its run).

## What would close it

The plane's own bound for a conic, `|n·C''| ≤ κ·|n·N|` read over the piece (an enclosure of the principal normal's component along `n`), or the conic's offset to the plane in closed form (`a + b cos θ + c sin θ`, whose maximum over the run is exact): either certifies these runs in a few pieces.
