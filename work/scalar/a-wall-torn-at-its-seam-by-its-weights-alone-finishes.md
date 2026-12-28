---
id: a-wall-torn-at-its-seam-by-its-weights-alone-finishes
kind: issue
title: A spline wall whose two seam rows agree in points and not in weights is torn open there, and the body passes tier 3, finishes and is given a volume
status: closed
opened: 2026-12-26
priority: P0
cost: M
closed: 2026-12-26
pr: 11332
refs: [chart-u-period-folds-an-in-band-net-closure-into-no-period, a-tube-whose-ends-are-one-curve-on-two-nets-reads-as-open]
---

**A STEP file torn at its seam by one weight imports as a solid**: a sound
barrel's file, the middle weight of its wall's last column times 3, and times
1.0001 (`step-import`'s row `a_wall_torn_by_its_weights_does_not_import`, run
at ε 1e-9 under the rule below).

At `82437cb1326`, `geom_brep::spline_net_closes`
(`crates/geom-brep/src/pcurve_cache.rs`) called a channel of a spline chart
closed where every control point of its first boundary row was at zero distance
from the matching one of its last, and compared no weights. Two rows with the same points and other
weights, not in one proportion, are two curves.

**Measured** (2026-12-26, at `82437cb1326`, ε 1e-9, `f64`; the program is
`notes/torn_wall.rs` on `scalar/what-is-left-of-the-bounds-fixes`). The barrel
wall of `test_support::barrel`, closed in `u`, with one weight of its last
column changed, the middle row's. One wall face over the whole ring, its seam
one edge that the face uses twice, and two planar caps, built through the raw
Euler doors. The seam stated at `u = 0` and at `u = 1` answers the same.

| weight | the rows part at `v = 0.5` | `validate_geometric` | finishes | volume |
|---|---|---|---|---|
| 1 | 0 | `Ok` | yes | 3.80837194, the closed form |
| 3 | 7.5e-2 m | **`Ok`** | **yes** | 3.81356857 ± 2.4e-6 |
| 1.0001 | 7.5e-6 m | **`Ok`** | **yes** | 3.80837205 ± 3.5e-6 |
| 1.0000001 | 7.5e-9 m | `SliverDihedral` on the seam | no | |

The seam's edge lies on one of the two rows, and nothing asks whether the row
of its other use is there too. The joint of a loop that crosses the seam closes
over the tear as well (PR 11299's review).

**Not known:** whether an op or an import makes such a net. The likely way in
is a rational surface from a STEP file. The fault is older than PR 11299, which
does not touch the rule; that is by reading.

`chart_cover::laps` charged the same distance between control points as the
distance between the rows, so its charge was short by the same amount.

Done when two rows close a channel only where they are one curve within the
band, read as a length, and each body above but the first is refused.

## Read 2026-12-26 (nothing run)

Whether an import can make such a net: the STEP reader does not stop one.
`rational_bspline_surface` (`crates/step-import/src/entities.rs`) takes the
control net and the weight net as the file writes them, and drops the
`B_SPLINE_SURFACE` fields after the net, the closed flags among them.
`nurbs_surface` then asks only `NurbsSurface::new`, whose refusal there is
worded for counts and positive weights. Neither compares the first row's
weights with the last's. Not read: whether `recognize.rs`, `build.rs` or
`adopt.rs` refuses the face later, and whether any op makes such a net. The
next step is an import row: the barrel at weight 3, written as a rational
STEP surface.

## Closed by PR 11332 (2026-12-26)

Two rows close a channel only where a bound on their distance as curves is
decided zero (`pcurve_cache::sides_apart`): the control points' gaps and the
share that weights out of proportion part them by. `spline_net_closes`,
`chart_cover::laps` and `dihedral_side::chart_station_jets` read the one bound.
Each body of the table but the first is refused, as is the torn STEP file, by
the joint that does not meet (`PcurveMintError::LoopDiscontinuity`).

No builder of ours stores two seam rows whose weights differ, by a count over
the fast sets of the seven crates that build or read bodies. A STEP file can.

The bound can be several times the distance, and an in-band answer folds to
"open": both are
[the fold's row](../pcert/chart-u-period-folds-an-in-band-net-closure-into-no-period.md).
