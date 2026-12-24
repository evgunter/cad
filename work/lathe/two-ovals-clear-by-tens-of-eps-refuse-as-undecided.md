---
id: two-ovals-clear-by-tens-of-eps-refuse-as-undecided
kind: issue
title: Two walls on parallel axes, one elliptic, refuse as undecided from 10 ε clear to thousands of ε where they are flat
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the delta review of PR 10460. A valid body whose oval void stands
clear of its oval post refuses at the at-rest gate ("the kernel read this
contact and could not decide it"). The round twin builds. At ε 1e-9 a void was
refused at gaps up to:

| semi-axes | gap, sampled |
| --- | --- |
| 1.4 : 1 | 15 nm |
| 3 : 1 | 30 nm |
| 10 : 1 and 30 : 1 | 100 nm |
| 100 : 1 | 1 µm |
| 1000 : 1 | 10 µm |
| round | builds at 15 nm |

`crates/step-import/tests/fixtures/elliptic-wall/clear_by_30nm_oval.stp` is
one, pinned as a refusal in `tier_gate.rs` beside its round twin.

## Why

`elliptic_walls_locus` (`crates/geom-brep/src/locus.rs`) asks
`geom_brep::curve_pair::meet` where the two sections meet. For two conics that
nearly touch it answers `MeetFault::Unsettled(Unsettled::Tangency)`: near a
double root its quartic does not say that the two are apart, and it gives no
margin. The locus arm passes that on as `Unread`.

The arm keeps no `Pending`, so the faces' extents never settle such a pair as
they can a round one's. That is not what this body needs: its two walls face
each other all round, and the round twin is cleared by
`CcDecision::ParallelGap` and `LocusRead::InternalGap`, the closed-form gap of
two circles. Two ellipses have none.

## What would close it

A gap to read before the meetings are sought:

- **One outside the other**: along any direction `n` the two stand apart by at
  least `c·n − h₁(n) − h₂(n)`, `c` the centres' offset and `h` a section's
  support, `√(a²(û·n)² + b²(v̂·n)²)`. Taken along the nearest points' normal
  it is the distance.
- **One inside the other**, as in the body here: the distance is the least of
  `h₁(n) − h₂(n) − c·n` over every `n`, so it needs a bound over the turn and
  not one direction.

The faces' extents, for two walls whose carriers touch where the faces do not
reach, want a `Pending` for the arm, and with it a clearance off the locus.

## Done when

The table's bodies build at 15 ε clear, as the round one does, and one in the
band still refuses.
