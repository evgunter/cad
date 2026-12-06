---
id: certified-names-the-bridge-three-lane-constructors-and-a-range
kind: issue
title: certified names the scalar's bridge, three lanes' constructors and a range; Carries/carried/held sit beside Admits/admit/admitted
status: open
opened: 2026-12-03
priority: P2
parent: from-computed-claims-a-zero-tangent-at-a-dual
cost: E
---

A design row: names only, nothing renamed here. From the two reviews of PR 8168, as its fix list summarizes them (the reviewers' own lists are not on the PR), and from writing that PR's gate.

**`certified` is several things.**

- `Real::certified(half)`: the scalar's bridge to a certify half (DL5.3, PR 8168).
- The zero-argument constructors of three lanes (`FittedLane::<T>::certified()` in `geom-brep/src/fitted_lane.rs`, and the lane values in `topo/src/chart_region.rs` and `topo/src/clearance.rs`; `NurbsLane::certified` in `geom-brep/src/certify.rs` is the same pattern).
- `Range::certified(x)` in `geom-core`'s `spline::range`, a one-argument function of another type.
- `CurveGeom::certified(self)` in `topo/src/live.rs`, a reader.
- Beside them `CertifiedEnclosure::certified_bracket` and `Interval::from_certified`.

`scripts/gates/certify-half-refusals-propagate.sh` tells the bridge from the rest by its receiver (a scalar) and by argument count (a lane's constructor takes none). That is a spelling coincidence the gate leans on: a lane constructor that gained an argument, or a one-argument `certified` spelled on a path ending in `>`, would be read as a bridge call (the gate's stated gap 4).

**Two triples that read alike.** `Carries` / `carried` / `held` (a certificate's record) and `Admits` / `admit` / `admitted` (a proposal image): the type, its maker on `CertifiedEnclosure`, its reader. The readers are `CertifiedEnclosure::held` for one and `Real::admitted` for the other, on different traits, and `held` is also the usual name of the argument to both.

**To decide:** whether the bridge takes a name nothing else has (so the gate matches a name and not a shape), and whether the two triples take one pattern. A rename is tree-wide and mechanical; the choice of names is Ev's.
