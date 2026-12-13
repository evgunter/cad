---
id: a-spiric-or-spline-carriers-walk-charges-no-rounding-on-its-pieces-points
kind: issue
title: Curve3::eval_rounding reads zero on a spiric oval and a spline, so the carrier walk charges their pieces' points no rounding
status: open
opened: 2026-12-13
---


Filed by `conic/far-touch`, as the stated blind spot of its fix.

## Finding

`Curve3::eval_rounding` (`crates/geom/src/curves/on_carrier.rs`) bounds the rounding of `Curve3::eval` on a line, a circle and an ellipse, through `Conic::running_point` and the line's `origin + dir·t`. It returns zero on `Spiric`, `Nurbs` and `Periodic`, whose evaluations have no running bound. So the carrier walk (`walk_kept`, behind `Curve3::clear_of` / `clear_by` and the spline arm of `Foot::on_carrier`'s Off) still decides those kinds' pieces on an uncharged gap.

- A spline whose control points stand far from where it is read rounds its point at about `u·|P|`, through de Boor's convex combinations.
- A spiric oval rounds at about `u·|centre|` (`center + u_ref·offset + m·f + axis·(r·s)`).

Either can be many times the band at ε 1e-12, exactly as the far conic was. Not measured.

## Settles when

`eval_rounding` bounds each of the three kinds' evaluation (a running evaluation, or a stated bound at the carrier's coordinate scale argued in the doc), and a row on a far spline and a far spiric oval shows that the walk never reads the carrier clear of a ball of the point's own rounding about a point evaluated on it.
