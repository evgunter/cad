---
id: curve3-nearest-reads-an-axis-points-parameter-as-its-seed-at-f64-and-a-whole-turn-at-an-enclosure
kind: issue
title: Curve3::nearest reads a point on a circle's axis as its seed at f64 and a whole turn at an enclosure, so chart_singularity's in-span reading parts the lanes; the Foot repair applied to it walks every axis point
status: closed
closed: 2026-12-14
pr: 9222
opened: 2026-12-13
priority: P1
cost: M
branch: conic/axis-nearest
---


Found by BOXFINISH's lane-partings unit and its review (PR 9112,
2026-12-13).

**The defect.** `Curve3::nearest` (`geom`'s `curves/on_carrier.rs`)
returns `param_near` for a line and a circle. For a point on a circle's
axis the angle is undefined:

- at `f64` it reads `near` exactly (`Azimuth::near` of a zero
  direction);
- at an enclosure it reads a whole turn about `near`.

PR 9112 repaired the same case at `Foot::nearest`, which is now `None`
there (the parameter is chosen and claims nothing). `Curve3::nearest`
was left as it was, and its doc now says where the two differ.

**What it parts.** `geom-brep`'s `chart_singularity::foot` is
`Curve3::nearest`, read by `nearest_on_edge`. On `die_composed`'s Fillet
it meets 11 points on a circle edge's axis. `f64` reads `t = t0`, the
box lane `[π, 3π]`, and `strictly_inside` logs
`chart_singularity_in_span` Zero against Positive. This is
`work/ovoid/a-chart-singularitys-in-span-order-is-zero-at-f64-and-positive-at-the-box-lane-on-die-composed.md`,
whose pin the parity test holds.

**The plain repair, measured and not kept.** With `Curve3::nearest`
returning `None` where the angle is undefined (the `Foot` test,
`!structure_nonzero(azimuth.length())`), `chart_singularity::foot` is
`None` for those points, and `nearest_on_edge` walks `sampled_near`
(64 spans and their halvings) for each one. On the merged tree
(`62d18318943`, local, opt 0):

- `die_composed` still parts, earlier: `chart_singularity_on_boundary`
  Positive against `chart_singularity_sampled_clear` Positive. It took
  108 s, against 3 s before;
- `die_fillet`, which recorded alike, parts on the same pair: 90 s
  against 66 s;
- every build still ends Ok.

The other reader, `sweep`'s `blend/reach.rs` `foot_on`, would refuse
`disagrees` where an edge's midpoint lies exactly on a trimline circle's
axis. No row was run for that case.

**A final state to weigh.** Every point of the circle is equally near a
point on its axis, so a reader asking which edge point is nearest
(`nearest_on_edge`) can decide On or Off on that one distance, at every
scalar, with no parameter and no walk. `Curve3::nearest` then returns
`None` there, as `Foot::nearest` does, and each reader says what an
equidistant carrier means to it.

## Closed (2026-12-14, PR 9222)

`Curve3::nearest(q, near) -> Nearest<T>` answers `Every { clearance }` on
a circle's axis, naming no parameter, at every scalar. `Azimuth::is_undirected`
(neither component held apart from zero, no square formed) is the one rule
within `geom`'s `Azimuth`. `chart_singularity`'s in-span reading reads the
one distance there, and tier 3 reports `Unread::EveryPoint` as
`Undecided::EveryPoint` rather than exempting it. What remains is filed:

- readers that spell the angle themselves: `a-point-direction-read-about-a-circles-centre-names-an-angle-on-its-axis-at-readers-that-spell-it-themselves` (CONIC, P2);
- the lanes parting on a tilted frame and at the subnormal floor: OVOID's `a-point-on-a-circles-axis-as-doubles-compute-it-parts-the-lanes-on-a-tilted-frame` (P2);
- the rest are filed on BAND, EXCH, MSOLVE and SHELL, each P3 and cost E, and each named on that program's log.

