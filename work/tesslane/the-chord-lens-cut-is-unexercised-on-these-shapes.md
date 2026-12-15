---
id: the-chord-lens-cut-is-unexercised-on-these-shapes
kind: issue
title: The chord lens cut is unexercised on these shapes: non-ellipse carriers, torus and spline faces, a foot that is not a proved root, a body far from the origin
status: open
opened: 2026-12-15
priority: P3
cost: M
refs: [a-shallow-frustum-walks-into-a-fold, 9312, 8761]
---


The chord pass's lens cut (`crates/mesh/src/lens.rs`, PR 9312) was reviewed over 1,980 readings through `tessellate` and a set of mutants. This row holds what that review and its two delta reads say they did not reach, so that the next change to the cut knows where no row stands. Each line says whose statement it is; none is a known wrong mesh.

## No row reds (the reviewer's mutants, each run against `lens::tests` and its probe readings)

- **A non-circle foot that is not a proved root.** `lens::foot_on` counts only `FootSearch::Root` from `geom::one_foot::search`. Letting `Unproved` and `Farthest` count as feet reds nothing: no row has a non-circle carrier whose search ends anywhere but a proved root.
- **The cull region's rounding allowance.** `lens_region` widens its box by k·(s + r)/(1 − k). Setting the allowance to zero reds nothing in the unit rows or the 1,980 readings: it is a term at the scale of 1e-16 on a body near the origin, and no row has a body far from it.
- **The surface list seen from outside.** `lens::reads` answers plane, cylinder and cone. Mutants "add sphere" and "read every surface" change no unit row and none of the readings: the read in space finds nothing on the sphere bodies tried. Removing cone or cylinder is pinned.

## Not exercised at all

- **A carrier that is neither a circle nor an ellipse** (a spline or spiric rim). The sagitta there comes from `cover_over_at`'s enclosure, which the review took on trust; the first review estimated its under-estimate at up to about 0.1% and an under-estimate is the missed-cut side.
- **A torus, spindle or spline face with a boundary point in a chord's lens.** `lens::reads` leaves those faces out on a count taken before the sagitta's condition existed (the README says so); nobody has counted them with the three conditions.
- **A sphere face with a pocket in a rim chord's lens**: 43 of 125 readings refuse typed (36 `ChordedLoopsDoNotBoundFace`, 7 `Triangulation`), the same at the PR's base, none silently wrong. Widening `lens::reads` does not close them (the mutants above). One of these is a typed-refusal row in the suite.
- **A chamfer chain chased across faces, twin edges cut unequally (`TieChainsApart`), and a permutation of the face order.** The first review lists all three as not run.
- **`sweep`'s slow set and `pncad-py`'s tests at the landed head.** The implementer ran `sweep` in a release build at an earlier head (`dc7151ffdb`) and the reds it saw there fail the same way at the PR's base; neither was run at `24f45829cb`.

## One disagreement between two containers, not settled

The implementer reported `UnresolvedWinding` on a hole whose tip lies on a chord at 10° (its probe `M-tip-on-chord10`). The reviewer does not reproduce it: all six tips at four δ mesh right in its container at each of the PR's three heads. If the implementer's re-run still shows it, the body, δ, ε and profile belong here.

## Taste, recorded and not acted on

`lens::foot_on` passes the session box as the search's rounding reach, because the lens holds only the routes' band; `tessellate` is handed a `Tol` upstream whose `rounding_reach` is the door `one_foot`'s doc names first (the reviewer: unsure).

## What would close this

A row for each of the three mutants (a non-circle carrier whose foot search ends unproved; a lens body translated far from the origin; a body that needs the surface list as it is), and a count of the three-condition read over torus and spline faces. The rest closes when a body turns up.
