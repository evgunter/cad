---
id: two-parts-of-a-spline-wall-a-few-tolerances-apart-refuse
kind: issue
title: Two parts of a loft 0.9 to 11 ε apart along one spline wall refuse their union
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## What

A loft is cut into the part below z = 0.7 and the part above 0.7 + g. The
union of the two, plain or n-ary, in either order, at ε 1e-6, 1e-9 and
1.37e-12:

| g | square barrel (half widths 1, 1.2, 1) | square turned 0.2 rad a station |
|---|---|---|
| 0, 0.3, 0.5 ε | one solid | one solid |
| 0.9 ε | `JoinUndecided` (`EdgeJoinRead::OnePlace`, margin −1.03 ε) | one solid |
| 1.1, 3, 9 ε | `CurvedPierceEscalated` (`BoundaryMeeting`) | the same |
| 11 ε | `Escalated` (containment) | the same |
| 30 ε | two solids, and at 1.37e-12 `Escalated` (containment) | the same |
| 100 ε | two solids | two solids |

Every answer that builds has the right volume, area and mesh. Every refusal
is typed and carries its margin and band. So this is a precision limit and
no wrong body.

## Where it stops

The parts' walls are read apart past 12 ε, the band's 10 and one for each part
(`crates/topo/src/census/spline_apart.rs`), and the glue door leaves a pair in
between undecided. The refusals come later:

- **0.9 ε**: the merge asks whether a corner seam's two ends are in one
  place, and the barrel's slope there makes 0.9 ε of height 1.03 ε of way.
- **1.1 to 9 ε**: the crossing layer meets an end's cut edge with the other
  end's wall, whose whole surface runs on past its trim, and the margin to the
  trim is in band. A gap in that range is neither a touch nor clear.
- **11 ε**: the spline trim's own band ends at 11 ε (`SplineTrimRead`), so the
  gap is on its edge.
- **30 ε at 1.37e-12**: the point is read against the carrier
  (`SplineRegionRead::Carrier`), 8.6 ε off.

`two_ends_a_few_tolerances_apart_refuse`
(`crates/sweep/tests/a_loft_cut_twice_unites_again.rs`) pins them.

**A cut close beside a parting line reads the same way** (2026-12-30). A closed
spline wall held as two faces that meet on its seam
(`topo::test_support::barrel_solid`, `straight_barrel()` and two walls more, cut
at 0 and 0.5), and an upright half space whose face runs beside that seam 20 ε
off: all three operations refuse at `SplineRegionRead::Carrier`, margins 3.7 ε at
1e-9 and 3.1 ε at 1.37e-12, and 4.3 ε at 1e-6. 1e-3 off, it builds. On a wall
parted elsewhere the cut 20 ε off the seam builds.

## Done when

It is ruled whether a gap of 1.1 to 10 ε is to refuse, as any reading in band
does, and the ones past it build at every ε.
