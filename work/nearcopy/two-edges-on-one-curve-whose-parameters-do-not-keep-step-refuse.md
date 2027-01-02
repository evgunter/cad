---
id: two-edges-on-one-curve-whose-parameters-do-not-keep-step-refuse
kind: issue
title: Two edges on one curve whose parameters do not keep step are refused at the walk's budget
status: open
opened: 2026-12-29
priority: P3
cost: M
---

Two edges that run one curve are one run where one affine map keeps their
parameters in step (`crates/geom-brep/src/curve_pair/walk.rs`, `in_step_run`),
and where one spline carries both and they share parameters (`one_spline_run`).
Every other pair on one curve is refused `Unsettled::Exhausted`, at the walk's
budget or before it (`runs_on`). It is refused and never answered wrongly.

## What is left

- **One path run unevenly**: a straight cubic with poles at 0, 0.1, 0.8, 1 along
  a line (`in_step_rows::a_straight_spline_runs_with_a_line_where_it_runs_evenly`).
  It refuses at 30 zeros off the line too, where the two do not meet.
- **Two copies of one periodic cubic** (`Curve3::Periodic`): the parameters that
  two spans share are read modulo its period, which `walk::common` does not do,
  and `in_step_run` reads clamped nets alone.
- **A closed spline read with no ends** (its start is no vertex) against a span of
  it with ends, or against itself from another start: what is left beside the run
  passes through the start, where a cut would make an end that is none. Two
  copies with no ends and one start are read as one run.
- **A part of an edge on its own net, at `Interval`**: the feet of its ends are
  enclosures, and a net is cut only at a point (`NurbsCurve3::cut_to`). Whole
  copies are read there
  (`in_step_rows::a_whole_edge_on_its_own_net_runs_with_it_at_interval`).

Which of them a model makes was not looked for.

## Done when

Each is read as one run, or its refusal says that the two run together.
