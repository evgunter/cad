---
id: a-pinched-union-whose-side-reads-in-band-is-refused-at-the-ops-own-gate
kind: issue
title: The gate refuses a union that main returns, where the side of the solid's touch with itself reads in band
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## Finding

`near_tangent_pierce_poses`, pose `Lbot nt e0 a12 d-ε`, both orders of the
union, at ε 1e-9 (tilt `-1e-9`) and at ε 1e-6 (tilt `-1e-6`). The prism's edge
leaves the cube's corner along the cube's face, ε off it at the edge's far
vertex a metre out, and past the band over the face's two metres. The union
builds, pinched at that corner.

- **On main** the operation returns the body, sound at tier 3, and tier 3′ at
  rest reads the side of its self-touch in band
  (`BoundaryCrossesItselfUndecided`). The poses' test counts it unread.
- **On the gate** the operation asks tier 3′ before it returns, so the same
  reading refuses the union, `ResultInvalid`, `NotFinished`: `PieceInBand` at
  `(2, 1, 0)`, a planar face's piece there that does not build.

The refusal is typed and says nothing false. Two unions that main builds are
turned away.
Main returns both with tier 3′ undecided, so they go on the list of known
losses of the PR that lands the gate.

Pinned at `crates/sweep/tests/near_tangent_pierce_poses.rs`,
`UNION_SIDE_IN_BAND`.

## Done when

The side reads, or the refusal is settled as the answer at a tilt of ε
exactly. The other four runs of each pose build. At 1e-9 that rests on
`geom_brep::newell_plane` taking the centroid sum first, which puts the
vertex inside the band.
