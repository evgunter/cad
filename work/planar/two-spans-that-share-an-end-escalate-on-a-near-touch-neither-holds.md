---
id: two-spans-that-share-an-end-escalate-on-a-near-touch-neither-holds
kind: issue
title: Two spans that share an end still escalate on a near touch of their whole curves that neither span holds
status: parked
opened: 2026-12-24
priority: P2
blocked_on: [two-curves-in-one-plane-meet-by-the-in-plane-arms]
---

Found in the review of PR 10340 (`ovoid/spans-apart`), and refused before
that PR as well.

## What

Two curves in one plane share a point, where a span of each ends, and
come within the band's gap of touching at another place that neither span
holds. The pair has its one meeting, the shared end, and `meet` refuses
on `EdgePairPose::CoplanarSubSide`. Consecutive edges of one loop are
such a pair.

**The witness**, at bands of `10⁻⁶` and `10⁻⁹`: the ellipse of semi-axes
2 and 1, and the circle of radius 2.590 that goes through the ellipse's
point at 2.5 rad and stands `5.5 ε` inside it at 0.5 rad. Each span runs
0.3 rad from the shared point, either way. With the circle touching
exactly, the pair answers its one meeting. `review_k7_shared_end` in
`crates/geom-brep/src/curve_pair/review_k7_probe.rs` on the branch
`ovoid/review-spans-apart-k7` (commit `cc3974a8d0`) builds it, with
three more like it.

## Why the proof that parts two spans does not reach it

`EdgePairPose::SpanClear` proves two spans apart from a lower bound on
the distance between them. Here that distance is zero, so no bound can
pass the band, and the pose does not ask where the ends met
(`crates/geom-brep/src/curve_pair/pose.rs`, "Two spans apart").

## What would

The question is of the rest of each span: that past the found meeting,
which its own window clears, the two stand apart. A cover of each span
less that window can be asked the same way.

It waits on `two-curves-in-one-plane-meet-by-the-in-plane-arms`, which
settles in the same arms where each candidate lies on each span.

**P2 and not the P1 of a disclosed gap**: the refusal needs the two whole
curves to stand within the band's gap of a touch, `z` to `10 z`, and no
built body is known to reach it. The witness was placed there by hand.

## Done when

The witness answers its one meeting at both bands and both scalars, and
the *Not yet* beside the rule in `crates/geom-brep/README.md` is gone.
