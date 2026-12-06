---
id: a-path-swept-d-does-not-build-at-interval
kind: issue
title: path_sweep of the D (a line running tangent into an arc) along an L refuses at Interval: an edge's crossing description does not certify
status: open
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

The test sweeps the D section along an L (`line 2`, a quarter turn about
`x = 3`, `line 2`). The D is `d_section` in
`crates/sweep/tests/a_profile_swept_along_a_chain_is_one_body.rs`: the
unit square with a half disc on its `−x` side, its top edge running
tangent into the arc. At `f64` this builds, tier 3 clean, with Pappus's
volume. At `Interval` the same chain refuses. CI, PR 8475, run
47631738487, job "test (kernel)", default ε:

> an Euler operation refused: edge EdgeKey(16v1)'s description does
> not certify: the crossing angle (not a sampled check) escalated:
> enclosure [0e0, 1.2302348994867689e-12] cannot be classified against
> the ambiguity band (1e-12, 1e-11)

An edge is stated as a crossing intersection where its two faces meet at
an angle whose enclosure contains zero. The D's tangent joint (the top
line into the arc) is the likely edge. On the turn it becomes a strut
between a plane annulus and a torus, tangent along a latitude. Struts
rest through `swept::rest_join`, which goes through the interim
`rest_by_wedge`, and at a box scalar its wedge reading seems to take
that seam for a crossing.

Not yet known:
- which edge 16 is;
- whether `revolve` (partial) of the D at `Interval` refuses the same
  way, which would put this on the revolve rather than on the chain.

The suite's `Interval` joint row uses a square bowed into an arc at
corners instead, and cites this row.

Signed (PYDOOR chain-sweep lane, PR 8475).
