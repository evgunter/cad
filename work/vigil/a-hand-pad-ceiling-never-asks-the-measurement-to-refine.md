---
id: a-hand-pad-ceiling-never-asks-the-measurement-to-refine
kind: issue
title: Sweep rows judge a closed form against a hand pad ceiling, under which differential never re-measures finer, so the enclosure is held to a guess rather than what ε certifies
status: open
opened: 2026-12-21
priority: P3
cost: M
---


Found by the review of PR 9711 (`honejoin/ellipse-edge-chord`), which
fixed one instance.

## What

`crates/sweep/tests/common/differential.rs` `claimed` re-measures a
body at a finer resolution only when its pinned measurement (at
`1024ε`) is wider than the ceiling the row judges it against, at
`len = max(2·ceiling/A_body, ε)`. A row that names a wide hand ceiling
therefore never asks for the finer measurement: its enclosure is held
to the guess, and the width it reports is the pinned resolution's, not
what ε can certify. `crossing_equal_rods.rs` held its rods to
`PAD_CEILING = 1e-3` and read half-widths up to `1.1e-5` at ε 1e-9;
judged against `1e-7`, the same bodies measure at most `9.1e-8`
(PR 9711, now `differential::finest_pad(tol, AREA)`).

Siblings, not converted there:
- `continuation_pose.rs` `PAD_CEILING = 1e-4` (same PR 5940 as the
  fixed one), asserted by hand on `volume_pad`.
- `band_apart_partners_on_a_steep_ellipse.rs` `pad_ceiling`, a step:
  `1e-4` at ε ≥ 1e-6, `1e-6` below.
- `parallel_cylinder_join.rs` `judged_within(…, 1.0)`, a ceiling that
  bounds nothing.
- `a_closed_conic_in_the_partners_face.rs`, a per-row `pad` passed to
  `judged_within`.
- Near the shape, each needs reading: `a_cone_with_a_ball_or_a_cone_in_every_order.rs`
  `pad_ceiling` (a step `5e-6`/`1e-6`) and `band_planar_cut_off.rs`
  `pad_ceiling` (`max(1e3·ε, 1e-6)`), and `parallel_cylinder_join.rs`'s
  per-pose `built_at_coarse` ceilings at ε 1e-6.

**Three rules for one question.** `cylinder_sphere_frame::pad_ceiling(area)`
is `resolution_pad(tol, area).max(VOLUME_PAD_BUDGET)`, the pinned
resolution's width (`1024ε·area/2`); `differential::finest_pad(tol,
area)` is `max(VOLUME_PAD_BUDGET, ε·area/2)`, the finest `claimed` can
ask; the step functions above are measured guesses. The rule belongs
in `differential`, once.

## Direction

Route each sibling through `differential::finest_pad` over its
operands' summed area (or a `Budget` that floors on the body's own
measured `surface_area`, so no row states an area), and decide
whether `cylinder_sphere_frame`'s pinned-resolution ceiling is a
different question (a round that only just meets the pinned
resolution, `judged_at_resolution`) or the same one. A row whose
bodies do not reach `finest_pad` at some ε names the measured reason
at its site. Sibling, the opposite shape:
`a-closed-form-read-through-an-unbounded-volume-pad-passes-as-the-pad-widens`
(no ceiling at all).

Shape grep: `PAD_CEILING`, `fn pad_ceiling`, and `judged_within(` with
a literal ceiling across `crates/sweep/tests`. It cannot see a ceiling
compared by hand under another name, or rows in `crates/topo/tests`.
