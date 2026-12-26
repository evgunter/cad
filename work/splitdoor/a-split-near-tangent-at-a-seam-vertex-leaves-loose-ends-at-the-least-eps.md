---
id: a-split-near-tangent-at-a-seam-vertex-leaves-loose-ends-at-the-least-eps
kind: issue
title: At the least ε a split through a cylinder's seam vertex, tilted 1e-7 to 1e-6 off the wall, refuses UnpairedLooseEnds in 40 of 60 poses
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `oneround/least-eps-rows` on main `a88a77a320` (2026-12-24, one
local run at opt-level 1), reading
`crates/sweep/tests/split_seam_vanishing_tilt.rs`,
`a_split_through_a_seam_vertex_returns_no_side_tier_three_refuses`, at the
least admitted ε, 1.37e-12.

**One pose.** The unit cylinder `0 ≤ z ≤ 1` turned `φ = 2.2` about its axis,
its seam vertex at `v = (cos 2.2, sin 2.2, 0) = (−0.588501, 0.808496, 0)`.
The plane has normal `(cos φ·cos ψ, sin φ·cos ψ, sin ψ)` with `ψ = 1e-7`, and
its stored origin is `v + 0.02·(−sin φ, cos φ, 0)`, which lies in the plane
through `v`. `topo::splitting::split` answers
`Join(UnpairedLooseEnds { count: 2 })`
(`crates/topo/src/splitting/join.rs`). The tilt is 1e-7 over the 1 m
cylinder, four orders and more past the escalation band (1.37e-11).

**The 80 poses at that ε** (φ 2.2 and 0.9; ψ 1e-7, 1.1e-7, 1e-6 and 1e-3;
`L` 0, 0.02, 0.1, 0.18, 0.5; both signs of the normal):

| answer | poses |
|---|---|
| builds, tier 3 and π held | 20, all at ψ = 1e-3 |
| `Join(UnpairedLooseEnds { count: 2 })` | 40, all with `L ≠ 0` |
| `Join(SectionUnresolved { miss: Past { check: EndpointStart } })` | 12, all six `L = 0` poses of each φ |
| `Reduce(SliverSection)` | 8 |

**Over ε.** `UnpairedLooseEnds`: 40 at 1.37e-12 and 2e-12, 16 at 5e-12, none
at 1e-11 and 3e-11, 2 at 1e-10, none at 3e-10, 1e-9 and 1e-8. Where it is
absent the poses refuse in band (`SliverSection`, `SliverSector`,
`SectionUnresolved`). No ε returned a side that tier 3 refuses.

**Not traced.** The error's own doc (`JoinError::UnpairedLooseEnds`) lists an
edge tangent at a vertex, a coincidence without a rule, a corrupt reduction
and a kernel defect, and which of them this is was not read. A guess only:
the section ellipse's semi-axis is `1/sin ψ`, 1e7, so a coordinate's last
place reads as about 1e-9 along it (the `L = 0` poses miss by 3e-10 to 2e-9), and
where that is past ε two readings of one vertex can disagree.

## Done when

The cause is read, and the pose above either splits or refuses by a reading
that names what it could not decide.
