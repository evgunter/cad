---
id: no-row-needs-a-path-on-a-spline-face-led-on-now-that-its-stops-carry-errors
kind: issue
title: No row needs a path on a spline face led on, now that its stops carry errors
status: closed
opened: 2026-12-23
closed: 2026-12-24
pr: 10484
priority: P4
cost: E
---

`path_on_face` (`crates/topo/src/cell_region.rs`) leads a path on, up to
`LEADS` times, where neither of its ends is placed: on a spline chart that
runs unevenly, the point door's margin fell short of the trim's distance,
and at the whole band a path beside a side was placed nowhere.

A spline face whose stops all carry an error is now placed off the trim by
the door's rounding alone (`chart_clearance`), so an end that has cleared
the stops is placed as it stands. With no lead at all every head row of
`crates/topo/src/clearance/path_rows.rs` stays green, the slanted chart's
among them, which took four before (2026-12-23, a local switch, at ε 1e-9).

What still can need one is a spline face placed at the band: one with a
collapsed side, an edge used twice, or an edge whose row gives no error. No
row reads a head on such a face. Either give one a row, or take the leads
out.

**Closed (2026-12-24): a path beside a side that is a point needs them**, and
more than eight.
`path_rows::a_head_from_a_side_that_is_a_point_ends_at_its_leave` is red with
eight leads. The leads run on in a chain now, as far as the chart's domain.
