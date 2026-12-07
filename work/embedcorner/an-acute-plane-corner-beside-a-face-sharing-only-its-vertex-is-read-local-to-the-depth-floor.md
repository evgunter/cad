---
id: an-acute-plane-corner-beside-a-face-sharing-only-its-vertex-is-read-local-to-the-depth-floor
kind: issue
title: a plane face's 1e-3 rad corner, against a face that shares only that vertex, is presented Local down to the depth floor in the pose traced, and the pair refuses in every pose
status: open
opened: 2026-12-06
priority: P2
---


## Finding (embed/wedge-clears, 2026-12-05)

The vertex taper B1t of `work/embed/a-pair-past-the-band-beside-a-shallow-wedge-refuses-on-its-budget.md`
(probe `crates/topo/src/run_probe_embed.rs` on commit `76c60cd198`,
a = 1e-3), built by Euler ops in nine poses at `f64` and `Interval`,
all of which build. Face S (corners P0, P1, S2, S3, S4) has a corner
at P0 between its edges P0→P1 (along x) and P0→S4 (to `(1, 1e-3,
5e-8)`): about 1e-3 rad. Face end0 (the wall `x = 0`) shares only P0
with it.

On main, `embedded` on the whole body refuses on S × end0 in every
pose and both scalars: `Budget { Depth 40 }` in six poses,
`Uncertified { Departure, shared: Vertex(P0) }` in three. The pair is
near P0 at every depth. Trace, pose `z 1.1`, depth 40: S's cell
(`u ∈ [1.19942, 1.20040]`, `v ∈ [0.39807, 0.39856]` of its chart) holds
S's two edges at P0 (`Local { edges: [0, 4], vertices: [] }`) and is
presented `Err(Local)` (`present` in `crates/topo/src/injective.rs`);
end0's is presented with `Zero::Point`, and the carrier arm on S signs
one of its two pieces only. The walk refines S toward the corner
(`refine: Some(First)`) to the floor.

So a plane face's corner that narrow is read by no presentation in
any cell short of the depth floor, beside a face that shares only the
corner's vertex. The body is valid: S and end0 meet at P0 alone.

Measured beside it: routing vertex-only pairs (embed/wedge-clears,
not landed) makes the body `Embedded` in four poses of nine at both
scalars and leaves this pair refusing in the other five, so the
taper's verdict rests on this corner, not on the routing.
