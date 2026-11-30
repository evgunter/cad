---
id: the-spline-face-arms-box-floor-hand-writes-the-tangency-floor
kind: issue
title: spline_face's box floor writes tangency_floor's formula by hand, over a length that is no parting radius
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Found by `splice/seam-on-edge`'s second sweep pass (PR 7876), which a
"callers of `tangency_floor`" search cannot see.

## What

`geom_brep::curve_face::spline_face` (`crates/geom-brep/src/curve_face/spline_face.rs:875`)
writes `let floor = (rho * band.escalate()).sqrt() / 8.0;`, the formula of
`geom_core::bisect::tangency_floor` (`crates/geom-core/src/bisect.rs:163`),
and its comment says so ("`tangency_floor`'s form"). Its `rho` is the
shorter of the span's length and the chart's, which the comment says is
no parting radius, and a box at the floor that no meeting holds refuses,
so no answer rests on it. It is no defect of the answer. It is a second
home for one formula, with an argument for why it means something other
than what the first home's doc says.

## Owed

Either call `tangency_floor` with a doc of its own that covers a length
which is no parting radius, or give the box floor a name and a formula of
its own; and say which of the two the curve-pair walk's floor
(`cpair/the-curve-pair-walks-tangency-floor-assumes-a-quadratic-parting`)
should follow.
