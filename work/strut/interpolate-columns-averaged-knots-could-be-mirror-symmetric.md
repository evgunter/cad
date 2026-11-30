---
id: interpolate-columns-averaged-knots-could-be-mirror-symmetric
kind: issue
title: interpolate_columns' averaged knots could be minted mirror-symmetric when the parameters are
status: closed
opened: 2026-09-15
priority: P1
cost: H
pr: 7918
closed: 2026-11-30
branch: strut/surface-reversal-through-zero
---


## Finding

`crates/sweep/src/skin.rs` builds a lofted surface's v-direction
structure by handing its section parameters to
`geom::curves::fit::interpolate_columns`, whose averaged-knot
construction (`averaged_knots` in `crates/geom/src/curves/fit.rs`,
Book Eq. 9.8) computes each interior knot as
`(Σ params[j..j+degree]) / degree` — a left-to-right sum divided once.

When the parameter vector IS mirror-symmetric about `[0, 1]`, the
knot vector it produces need not be, because that sum is not evaluated
symmetrically: `params[j] + … + params[j+p-1]` and the mirror window's
sum accumulate different roundings. Averaging from BOTH ends — pairing
each window with its mirror and combining them so the two sides are the
same arithmetic — would mint a mirror-symmetric knot vector by
construction whenever the parameters are, at no cost to any other case.

## Evidence

`NurbsSurface::reversed_v` / `reversed_u` (SCALAR's VREV door,
`crates/geom/src/surfaces/nurbs.rs`) reverse a chart exactly when the
reversed direction's knot vector is its own reflection. On the kernel's
own producer — `k` equally spaced sections through
`sweep::loft_body` — that holds for `k ≤ 6` and FAILS at `k = 7` and
`k = 8`, although the chord parameters are symmetric in every one of
those cases:

- `k = 7`: `knots_v = [0, 0, 0, 0.25, 0.41666666666666663,
  0.5833333333333333, 0.75, 1, 1, 1]` — the two interior middles do not
  sum to 1 exactly (the door names indices 4 and 5).
- `k = 8`: `knots_v = [0, 0, 0, 0.21428571428571427,
  0.3571428571428571, 0.5, 0.6428571428571428, 0.7857142857142857, 1,
  1, 1]` — the outermost interior pair misses by one residual.

So a user who lofts seven equally spaced sections and asks for the
reversed wall gets a typed refusal from a door that is right to refuse:
the structure it was handed is asymmetric. The refusal is the door
reporting the producer's rounding, and fixing it upstream is what makes
the door say yes.

`crates/sweep/tests/vrev_acceptance_set.rs`'s
`a_lofted_walls_v_knots_are_symmetric_up_to_six_sections` pins the cut
as it stands; a lane that mints symmetric knots here moves that row's
boundary and should say so rather than restore it.

## Scope note

The construction is `geom`'s (PROPS' `crates/geom/src/curves/fit.rs`)
and the parameter choice is `skin.rs`'s (this program's). Whichever end
takes it, the claim to establish is the same: symmetric parameters in,
symmetric knots out, exactly.

## Was

Filed by SCALAR's VREV fix pass (PR 2627), which met the `k = 7`
refusal while writing the door's acceptance set down.

## What the triage and designers found (2026-11-30)

- **The parameters are not symmetric in floats.** A model of equally
  spaced parameters as `fl(j/(k−1))` in exact Fractions gives exact
  mirror symmetry only at k = 3, 5 and 9, the k where k−1 is a power
  of two. They fail at k = 4, 6, 7, 8 and 10–16. "Symmetric parameters
  in, symmetric knots out" would almost never fire.
- **The k ≤ 6 cut is an accident of rounding.** At degree 2 the knots
  pass at k = 3, 4, 5, 6 and 9. At degree 3 they fail from k = 6.
- **The door refuses because it keeps the chart's domain.**
  `reversed_v` maps `S′(u, v) = S(u, lo + hi − v)`, which needs every
  `lo + hi − k` exact. `KnotVector::negated` (`t ↦ −t`) is exact for
  every knot vector at every scalar. `geom_brep::reversed_column` has
  used it since PR 4479, and so do topo's edge carriers.
- **No production caller needs the domain kept.** The one production
  caller, step-import's `column_carrier`, reverses a whole net only to
  read one boundary column backwards. It turns the door's refusal into
  `Ok(None)`, so a foreign wall with asymmetric knots silently falls to
  later rungs.
- **Two open rows ask one question.** This row and
  `work/nurbs/two-reversal-policies-for-a-spline-net.md` describe the
  same flaw from its two ends.

## The question

Should `NurbsSurface::reversed_u` / `reversed_v` reflect through 0
(`KnotVector::negated`), so that they are total and exact on a chart on
`[−hi, −lo]`? Under that change:
- `KnotVector::mirror_symmetric` and `KnotMirrorError` are deleted.
- step-import reads `reversed_column` with an exact negated running
  coordinate.
- The loft's knot construction is left as it is.
- This row and the NURBS policy-split row close together.

The sub-choice: once step-import no longer calls the surface doors,
keep them (only tests call them) or delete them.

## Decided (Ev, PR 7902, 2026-11-30)

The surface doors `NurbsSurface::reversed_u` / `reversed_v` reflect
through 0 (`t ↦ −t`, `KnotVector::negated`). They are total and exact
at every scalar, on a chart over `[−hi, −lo]`, the policy
`geom_brep::reversed_column` already follows. This retires:
- `KnotVector::mirror_symmetric` and `KnotMirrorError`;
- the loft acceptance-set rows that pinned the k ≤ 6 cut;
- the `reversed_v` doc paragraphs about that cut and the rejected
  reflecting door.

The loft's knot construction is unchanged. step-import's
`column_carrier` reads `reversed_column` with an exact negated running
coordinate (`Running::Mirror` and its `held` clamp go). The surface
doors are kept, because they are a total map with no refusal to
maintain. This row and `work/nurbs/two-reversal-policies-for-a-spline-net.md`
close together.

## Closed

`NurbsSurface::reversed_u` / `reversed_v` reflect through 0: the net
reversed along the direction, the weights with it, the knots
`Knots::negated`. They return `Self` on `[−hi, −lo]` at every scalar.
`KnotVector::mirror_symmetric` and `KnotMirrorError` are deleted;
`KnotVector::is_reflection_of` carries the exact-sum argument. The
loft's knot construction is as it was.

step-import's `column_carrier` reads `geom_brep::reversed_column` of
the boundary column, and `Running::Mirror` is `−t`. The reversed
candidate is no longer withheld on a wall whose knots are not their own
reflection; `crates/step-import/tests/an_edge_against_a_decimal_knot_column_is_carried_on_the_column_run_back.rs`
is a file that refused for want of it.

`crates/sweep/tests/vrev_acceptance_set.rs` now pins the door total and
exact on decimal interior pairs and on lofts of 3 to 8 sections. The
rows that re-chart a wall onto a reversed chart
(`a_wall_seam_takes_the_column_it_lies_on.rs`,
`an_arc_rim_picks_the_row_it_lies_on.rs`,
`a_rim_covering_part_of_its_row_re_mints_the_rows_arc.rs`) state their
expectations on `[−1, 0]`.
