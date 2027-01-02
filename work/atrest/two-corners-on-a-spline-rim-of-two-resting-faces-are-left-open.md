---
id: two-corners-on-a-spline-rim-of-two-resting-faces-are-left-open
kind: issue
title: Tier 3′ leaves two corners open where two resting faces share a spline rim, so a torus cut in two and assembled again is undecided there
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [the-census-cannot-record-a-curved-seat-between-two-solids]
---

Found by `censusread/edge-direction-error`, by running. The donut (radii 2 and
0.5) is cut by a plane tilted off its axis, and its two parts are assembled again
(`crates/sweep/tests/two_parts_of_a_cut_torus_meet_along_their_spline_rims.rs`).
At ε 1e-9, on main at `e5036646f6` and on that branch alike, tier 3′ finds that the
parts rest on each other over the cut's two discs, and leaves each of the four
pairs of corners on the discs' rims open:

> a touch of two faces' boundaries, the faces a pair the census decided, where
> it cannot read whether the touch lies in the closure of their overlap

The two faces are one disc, turned to each other. Each corner is where two spline
edges of its rim meet, and the two corners' edges run on the same curves, so the
closure holds the corner.

**Not traced**: which reading under `in_overlap_closure`
(`crates/topo/src/census.rs`) is the one that is not built.

**What it costs**: the pairs of curved faces and the two solids are open on this
body too, on the row in `refs`, so closing this alone passes no body.

**Closes when** the discs' rest answers for the four corners, and the row above
stops passing them over.
