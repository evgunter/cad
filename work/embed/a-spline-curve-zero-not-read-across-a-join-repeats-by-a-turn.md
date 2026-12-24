---
id: a-spline-curve-zero-not-read-across-a-join-repeats-by-a-turn
kind: issue
title: Every curve zero is built periodic, so Params::nearest moves a spline's parameters by a turn, which names another point of the edge
status: open
opened: 2026-12-20
priority: P2
cost: E
---


Filed by the PR 9679 fix pass (both reviews: R1 n3, R2 n2). Pre-existing,
not that PR's change.

`crates/topo/src/injective.rs`: every curve zero is built with
`periodic: true` whatever its carrier — `Params::of_curve` (the curve
zero in `present_curved_as`) and the notch's first piece, the
`periodic: true` literals near `present_curved_as`' `GraphRun::Notch`
arm and the two in the curve readers after it (grep `periodic: true`).
`Params::nearest` then moves a zero with no lap width by a turn
(`turns`) either way. On a conic that is the same point; on a spline
edge it is a different parameter, and so a different point, of the
edge. A spline zero is given a lap width only where it is read on
across a closed edge's join (`Params::of_curve`).

**Probe** (unit level, run on the fix pass's head and not kept): an
`Along { whole: true, params: Some(Params { t: (1.0, 1.0), periodic:
true, lap_width: None }), .. }` reads `under_graph((1 + 2π − 0.01,
1 + 2π + 0.01), None) == true`. On a spline edge whose span is wider
than a turn, that counts a zero as under a graph piece it is not on.

**Not reached:** a wrong verdict. That needs a body whose curve zero is
on a spline edge with a span wider than 2π, and a graph piece a turn off
the zero. The ring's span is 1. Hence P2.

**Fix shape:** `periodic` from the carrier (`is_conic`), and a spline
zero that is not continued gets no period at all.

## Merged from `a-splines-parameters-are-moved-by-a-turn-to-the-nearest-piece` (2026-12-24)

Found again by PR 10029's review. That PR's own growth refuses the case
(`Curved::misses_by_a_rounding` asks that the parameters be the curve's own);
`Along::under_graph` does not. It matters only where a spline's side stands
more than π from the piece in parameter, so a row needs an edge whose carrier
runs over more than that.
