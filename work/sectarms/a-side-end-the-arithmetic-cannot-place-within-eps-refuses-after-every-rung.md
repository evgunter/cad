---
id: a-side-end-the-arithmetic-cannot-place-within-eps-refuses-after-every-rung
kind: issue
title: Limb 3's one arc refuses a side end the arithmetic cannot place within eps, only after every rung of every ladder
status: closed
opened: 2026-12-22
priority: P1
cost: M
closed: 2026-12-23
refs: [a-spline-implicit-arc-is-carried-to-its-node]
---

Filed by the `sectarms/spline-node-at-rest-osculating` lane, from the
nearly osculating row's arm at ε 1e-12
(`pair_section::spline_implicit::node_rows::a_nearly_osculating_node_is_carried_to_and_certified_at_rest`).

## What

A 1 m sphere on `z = 0.505x² + 0.495y²` over `[−0.1, 0.1]²` is read and
carried, and its chords certify at rest, from ε 1e-7 down to 1e-11 and
at 5e-12, in 1 to 3 s (opt-level 1). At 7e-12, 6e-12, 4e-12, 3e-12,
2e-12 and 1e-12 the pair refuses `Unaccounted`, naming the end no
reading places (`OneArcRefusal::EndUndecided`), after about 80 s.

It is slower elsewhere, and at the default ε too. PR 9826's reviewer
measured, with the node 0.5% of the wall from a side: 310 s at the
default ε on a model 100 units across (curvatures 1e-4 apart), and 397
to 430 s at one unit and ε 1e-12.

A torus meets it at ε 1e-10: major radius 2 m, minor 0.5 m, its outer
equator on `z = 0.21x² + 0.99y²` over the same square. It certifies at
3e-10, 3e-11 and 1e-11, so what decides is where the rounding falls and
not ε alone.

Limb 3's tube is a graph there at every rung. Its one-arc proof is what
is not decided: `one_arc::reaches_end` asks whether the arc's solution
lies within ε of the carrier's end on the wall's side, and
`one_arc::near_end` answers `Unknown`. It bisects the slice through the
end and stops at the first midpoint whose `φ` holds no certified sign.

Measured at that end: `φ`'s certified width at a point is about 1.1e-15
and its slope across the arc about 2.4e-3 per metre. So `φ` has no
certified sign over a stretch about 5e-13 m long, half of ε at 1e-12,
and a proof needs a sign on each side within ε. The refusal is sound and
typed.

Rims at size 100 and ε 1e-9 that answer otherwise once turned are not
this: there the side's cover is past ε, and not an arc's end unplaced
(`a-rim-too-shallow-for-its-rounding-certifies-only-where-its-coordinates-are-exact`).

Two things are open:

- **The cost.** The stretch follows from the arithmetic at the end's
  point and not from the rung, yet every one of `SSI_TUBE_RUNGS` rungs,
  for both layouts, asks the end again. An end no rung can place could
  refuse after the first. A rung whose window straddles stops there
  (`ssi::certify::climb_tube`), which does not help here: every window is
  zero-free, and the one-arc walk is what costs.
- **The reach.** A proof that reads a sign on each side at ε in place of
  bisecting was tried (the slice drawn in until the wall over it lies
  within ε of the end). It did not decide this pose at 1e-12, and was
  not kept. Why it did not was not traced.

## Done when

An end no rung can place refuses without the whole ladder, or is placed.
The row's 1e-12 arm then pins that.

## Closed (2026-12-23): the end is placed

**The reach.** Three things kept a sign on each side at ε from deciding
the pose at 1e-12:

- `φ` at a point is about 3.8e-15 wide there as the proof read it, and
  not 1.1e-15, which is the form's own width at one point: the wall's
  point, found in double-double, was rounded to `f64` and put through
  `|d|² − r²` in intervals. That is 1.6e-12 m along the wall,
  past ε. `ImplicitForm::value_at` reads the form in the same
  double-double arithmetic.
- The boundary pass settled a side's crossing to a residual of ε/100,
  which over a sine of 2.4e-3 leaves the arc's end up to 4 ε from the
  crossing. `ssi::section::place_implicit_root` takes it to the root.
- `one_arc::near_end` read the slice through the end. It now reads the
  wall within ε of the end, along the steepest direction and along each
  side there.

**The cost.** The 80 s and more was that slice, drawn in about 1 100
times a rung when a coordinate of the end is exactly 0. An end that is
not placed is now asked first at each rung (`one_arc::refuses_an_end`),
and costs a few points of the wall; the narrowest rung alone is read
whole, to report.

The rows are named in the PR. What still refuses near a node at 1e-12
is not an end: `spline_node_box`, `spline_critical_value` and the tube's
transverse margin.
