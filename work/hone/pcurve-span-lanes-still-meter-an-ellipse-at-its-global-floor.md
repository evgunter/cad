---
id: pcurve-span-lanes-still-meter-an-ellipse-at-its-global-floor
kind: issue
title: The projected and fitted pcurve lanes' span check still meters an ellipse arc at the carrier's global speed floor
status: open
opened: 2026-12-10
priority: P2
cost: E
---


Found by the review of PR 8886 (`an-ellipse-arcs-span-is-levered-by-its-global-speed-floor`),
which moved the harmonic and focal-section lanes' check 2 onto
`pcurve_cache::span_rate` (`geom::carrier_speed::speed_inf_between` over the
span).

## What

Two more lanes decide `pcurve_interval_forward` at
`param_rate_gate(carrier, band)`, which is `param_rate`: an ellipse's
global speed floor, its minor semi-axis. A short arc on a steep
ellipse's flank there reads up to the aspect `k` times short, and
escalates or refuses `IntervalNotForward` where it is many bands long:

- `pcurve_cache::projected`'s check 2 (`crates/geom-brep/src/pcurve_cache/projected.rs`,
  ~:4091-4096), which can carry a conic;
- `fitted_defects` (`crates/geom-brep/src/pcurve_cache.rs`, ~:9680, the
  fitted lane), through the same gate.

`run_iso_checks`' check 2 (~:10432) reads the same gate. Check whether an
iso lane can carry an ellipse; if it can, it is the same row.

## The shape of a fix

Keep `param_rate_gate`'s collapse gate (a NURBS net's bound can be
poison), and meter the span at `span_rate(carrier, t0, t1)`, which
equals `param_rate` on every carrier but a circle or an ellipse. A row
per lane pins a flank arc a few bands long on a `k ≥ 10` ellipse.

## Read 2026-12-26 (nothing run)

**The iso lane cannot certify an ellipse**, so it is not the same row.
`run_iso_checks` admits a spline chart only (`surface.spline_chart()`), and
its check 4 (`iso_envelope`, then `seam_envelope`) takes a line, or a
`Curve3::Nurbs`, and refuses any other carrier `IsoUnsupported` ("a
seam-class iso line over a non-spline carrier"). An ellipse there is
refused whatever check 2's meter reads.

The other two sites stand: `run_projected_checks` (`projected.rs`), whose
check 1 admits `Curve3::Circle | Curve3::Ellipse` on a conic image, and
`fitted_defects` (`pcurve_cache.rs`). Both still meter check 2 with
`param_rate_gate(carrier, band)`. So the fix is those two.
