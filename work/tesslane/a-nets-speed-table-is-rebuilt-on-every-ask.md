---
id: a-nets-speed-table-is-rebuilt-on-every-ask
kind: issue
title: a projected net's per-span speed table is rebuilt on every ask, where the second order's is memoised
status: open
opened: 2026-12-05
priority: P3
cost: M
---

Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033, from its delta review).

## What

`geom_brep`'s `pcurve_cache::speed::net_stretches`
(`crates/geom-brep/src/pcurve_cache/speed.rs`) maps the whole net to
`Interval` and calls `geom::NurbsCurve3::span_speed_upper_bounds` on every
ask, whatever span is asked: the whole net's interval speed pieces are
rebuilt each time. The second order's twin,
`NurbsCurve3::accel_upper_bound_over`, reads a table memoised on the net
(`accel_spans`).

## Measured (release, one ask of a whole edge)

About 10 ms at 184 controls, 22 ms at the corpus median (about 450), 50 ms
at 1,100 and 170 ms at 2,937, linear in the controls; the restriction of
the parts adds about a quarter. A mesh asks once per half-edge, so a body
with a 2,937-control section pays about a third of a second for its two
half-edges at each tessellation.

## What a fix owes

The per-span table held on the net as `accel_spans` is (or on the image),
at the certification scalar, with a row that an ask of a short span of a
long net costs what its parts cost.

