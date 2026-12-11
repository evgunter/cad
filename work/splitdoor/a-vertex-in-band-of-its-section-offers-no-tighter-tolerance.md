---
id: a-vertex-in-band-of-its-section-offers-no-tighter-tolerance
kind: issue
title: The split's SliverSection quotes an in-band section reading but offers only moving the geometry, not the tighter tolerance that decides it
status: open
opened: 2026-12-11
priority: P3
cost: E
---

Found by `oneround/sine-pose` (PR below), whose vertex-section reading
is now the input's wherever its sine is posed apart.

## The refusal

`SplitReduceError::SliverSection` (`crates/topo/src/splitting/mod.rs`,
its `Display` arm) renders through `diag.lever_ending(SPLIT_COINCIDENCE_RECOURSE)`,
which names only the levers. A body:

- the unit cylinder `0 ≤ z ≤ 1`, turned `φ = 2.2` about `z`;
- split by the plane through its seam vertex `v = (cos φ, sin φ, 0)`
  with normal `(cos φ cos ψ, sin φ cos ψ, sin ψ)`, `ψ = 1e-5`;
- the plane stated by the origin `v + 175·(−sin φ, cos φ, 0)`.

At ε = 1e-9 it reads:

> whether a vertex on the split plane lies on the section that plane cuts
> in a face at the vertex is undecided: margin 1.3771115516578446e-9 lies
> inside the ambiguity band (1e-9, 1e-8). Recourse: move the split plane
> or the geometry

## Against `[tolerance.recourse]`

`docs/DESIGN.md`, `[tolerance.recourse]`, and its application in
`crates/geom-core/README.md` ("The recourse rules at each door") offer
*tighten the tolerance* on the band-decided arms of a decision that
passes on a nonzero sign, phrased conditionally with the value the
margin gives. `vertex_section_side` passes on every sign: Zero is ON,
and a side puts the vertex off the plane. Its in-band arm quotes a size
the user may intend, and a smaller ε decides it: below
`m/K ≈ 1.38e-10` the vertex reads off the plane. That ε does not build
this body, though: it refuses `Join(UnpairedLooseEnds { count: 2 })`, the
rim touch the join has no rule for. So the offer, made as the clause
words it, would point at a tolerance that refuses elsewhere. Not traced:
whether `SliverVertex`, which shares the ending, has the same gap.

