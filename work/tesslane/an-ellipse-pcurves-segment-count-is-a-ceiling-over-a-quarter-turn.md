---
id: an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn
kind: issue
title: an ellipse pcurve's segment count is a ceiling over a quarter turn: a quarter arc read one ulp long takes two segments
status: open
opened: 2026-12-07
priority: P4
cost: C
---

Found by the angular-cap unit's sweep (`the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn`) for a constant at a round fraction of a turn that a window is counted against.

## What

`geom_brep::pcurve::ellipse_pcurve_on_plane` chains an ellipse arc `θ ∈ [t0, t1]` as rational quadratics of at most a quarter turn each: `segments = ⌈span / FRAC_PI_2⌉` (crates/geom-brep/src/pcurve.rs, the `segments` block). A quarter, a half or a whole turn is then a whole number of segments, and the last bit of `t1 − t0` decides between n and n + 1: a quarter arc whose stored span is π/2 + 1 ulp is two segments where its twin at π/2 is one. Both chains are exact images of the arc, so no mesh or bound is wrong; what differs is the stored representation (knots, control points) of one geometry across two builds. This is the class the mesh's angular cap had (`[mesh.sizing]`, "a constant that a window is compared with sits off the round fractions").

## Reach

No production caller in the tree: the function is public (`geom_brep` re-exports it) and its in-tree readers are `crates/geom-brep/tests/pcurve_conic.rs` and `pcurve_parameter_finding.rs`. The sweep's other hits of this shape are test fixtures (`topo::region::fixture_spline_of_arc`, `swap_rows`' `net` at a third of a turn) or not a count (`rotational::told_turns`' eighth, a width read for certification).

## What closing it takes

A segment width off the round fractions that still keeps every segment's weight `cos(Δ/2)` positive and its Book §7.3 shape (for example a third of a turn plus a margin, or the mesh's `turn·(N + 1)/N²` form at N = 4), or a decision that the function's representation need not agree across builds. Nothing reads it today, so the row is P3.

2026-12-24 (tracker clean-up): P3 to P4. No production code calls the function and both counts are exact images, so this is code improvement.
