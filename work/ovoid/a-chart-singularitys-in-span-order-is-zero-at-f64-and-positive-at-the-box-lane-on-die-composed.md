---
id: a-chart-singularitys-in-span-order-is-zero-at-f64-and-positive-at-the-box-lane-on-die-composed
kind: issue
title: chart_singularity_in_span decides an edge's end gap Zero at f64 and Positive at the box lane on die_composed's Fillet, so the lanes part there once the Fillet builds at the box lane
status: open
opened: 2026-12-13
priority: P1
cost: E
---


Found by BOXFINISH's lane-partings unit (PR 9112, 2026-12-13); the
cause was traced by that PR's review with a probe at `nearest_on_edge`.

`die_composed`'s witness and its replay on the zero-width box at the
nominal part in the Fillet's row. `f64` logs `chart_singularity_in_span`
Zero (Check), and the box lane logs it Positive. The parity test
(`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`)
pins `die_composed` here.

**The cause.** `chart_singularity::nearest_on_edge` reads its foot
through `chart_singularity::foot`, which is `Curve3::nearest` (`geom`'s
`curves/on_carrier.rs`, conic and onecopy ground). In this row, 11
points lie on a circle edge's axis, where the angle is undefined:

- at `f64`, `Curve3::nearest` reads the seed, `t = t0` exactly
  (`Azimuth::near` reads the zero direction as `from`). The
  `strictly_inside` read of that edge's start gap (`prove` on
  `Span::end_gap`) is then Zero;
- at the box lane it reads the whole turn, `[π, 3π]`, so the gap is
  Positive.

Both lanes then answer Off. So the parting comes from a parameter one
lane reads exactly at the edge's end and the other as a whole turn.
`strictly_inside` itself reads each answer correctly. This is the class
PR 9112 repaired at `Foot::nearest`, at a sibling reader that the PR
left as it was:
`work/conic/curve3-nearest-reads-an-axis-points-parameter-as-its-seed-at-f64-and-a-whole-turn-at-an-enclosure.md`.

**What this row owes once that one lands:** none of the reading here is
wrong. The row closes when `die_composed` records alike, or it carries
whatever difference stands next.

## 2026-12-14: closes with `conic/axis-nearest` (CONIC lane)

`Curve3::nearest` is `None` where every point of a circle is equally
near the point (`Curve3::equidistant`, the test `Foot::nearest` uses),
at every scalar. `chart_singularity::nearest_on_edge` reads such an
edge on that one distance (`Curve3::distance_within`, `√(r² + h²)` at
an axis point), deciding `chart_singularity_on_boundary` and reading no
end gap, so no `chart_singularity_in_span` is logged for those 11
points at either lane. The parity test reads `die_composed` alike at
the nominal (its pin is struck), and `die_fillet` stays alike. Nothing
in this row's reading was wrong: the end gap was read at a parameter
one lane took exactly at the edge's end and the other as a whole turn,
and that parameter is no longer named. The row closes.
