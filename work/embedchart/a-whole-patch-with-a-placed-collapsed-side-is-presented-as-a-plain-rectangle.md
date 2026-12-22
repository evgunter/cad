---
id: a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle
kind: issue
title: A whole spline patch whose collapsed side has no null edge is presented to the departure as a plain rectangle, a possible false certificate no run has read
status: closed
opened: 2026-12-07
closed: 2026-12-07
pr: 8731
priority: P3
cost: M
refs: [a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
---

## Finding

Swept by `embedchart/pinned-corner-loft-walls` (PR 8720; §5, the shape
"a face's collapse read from null edges alone"). It is pre-existing:
PR 8720 did not widen it.

`present_chart_in` (`crates/topo/src/injective.rs`) refuses
`Unpresented::Collapsed` on a whole patch (`piece.whole`) only where a
local edge is null (`e.arc.is_none()`). A spline wall whose collapsed
side tier 3 placed at a vertex (`Facts::singular`) holds no null edge
there. Its singular-vertex loop reads the placed vertex, but
`singular_ends` returns `Some([None; 2])` for a NURBS surface, so no side
is clipped there. A whole patch at `V` therefore reaches the departure's
separators, for two-face pairs, as a plain rectangle whose image
collapses a side.

**Never observed.** On the f64 pinned corner through the gate, the walk
ends at the self-pair's refusal (PR 8720's review A,
`review_a_probe_the_walk_ends_at_the_self_pair_refusal` on
`embedchart/pinned-corner-loft-walls-review-a`: 92 cell pairs
abandoned). So the two-face pairs at the side were never read, on main or
on the gate. EMBED's certificate
(`work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`)
is what would let the walk reach them, so this row has to be traced
before that certificate lands. The trace has to settle whether a
rectangle presentation of a patch whose side is one point signs its
separators soundly, or refuses `Collapsed` the way a null edge does
(`Boundary::collapsed` is the one list).

## Traced (2026-12-07, `embedchart/collapsed-patch-rectangle`)

**No false certificate; the guard moved to the one list.** Whole ∧
placed collapse is unreachable, because `iso_bounded_domain` needs the
loop to pass every side. The one unproven part is named below: an edge
with a certified curve whose image is the point `V`.

Re-banded P1 → P3: the P1 was for the suspicion of a soundness hole,
which the trace settles. What remains is a guard that no built body can
take red, which the bands put at P3 ("a guard does not inherit the band
of what it guards").

**The walk past the self-pair.** On
`embedchart/collapsed-patch-rectangle-measure` (MEASUREMENT ONLY),
`CPR_SKIP_SELF` lets `certify_self` go past its `CollapsedChart`
refusal, and `CPR_TRACE` stamps every two-face `certify_pair_in` pair
with a collapsed vertex in `near`. Each body, in the program's five
poses at f64, walked to the pair budget. All 21,019 traced pairs split
under `Departure`, and none was certified:

| body / pose (f64) | pair budget | wall vs wall at `V` | cap vs wall | certified |
|---|---|---|---|---|
| pinned / as built | 65,536 | 4,321 | 808 | 0 |
| pinned / turned about a generic axis | 65,536 | 4,405 | 808 | 0 |
| pinned / mirrored across a generic plane | 65,536 | 4,405 | 808 | 0 |
| pinned / a hundred units out | 16,384 | 1,113 | 376 | 0 |
| pinned / on non-dyadic coordinates | 16,384 | 1,113 | 376 | 0 |
| lune / as built | 16,384 | — | 542 | 0 |
| lune / turned about a generic axis | 16,384 | — | 430 | 0 |
| lune / a hundred units out | 16,384 | — | 542 | 0 |
| lune / on non-dyadic coordinates | 16,384 | — | 542 | 0 |
| lune / mirrored across a generic plane | 16,384 | — | 430 | 0 |

The wall-against-wall pairs share `V` alone, and both walls are
presented with `Zero::None`, so they are signed by value, with
`ψ(V) = 0` in both enclosures. Each cap-against-wall pair holds a cap
edge and `V`. The lune is one wall between two caps, so it has no
wall-against-wall pair. Seven poses walked to 16,384 pairs instead of
the door's 65,536: at the full budget a probe held past 5 GB, and the
container's memory limit killed it.

Every wall piece was `whole = false`. The walls are trimmed faces, so the whole-patch branch never reads them.

**Why no built whole patch has a placed collapsed side.** `piece.whole`
is `Region::Whole`, which `iso_bounded_domain` (`clearance.rs`) grants
only where the outer loop's iso images chain into one closed curve on
the knot domain's boundary that winds once. Such a curve passes every
side, a collapsed one included, so an edge's image lies on that side.
That edge's locus is the vertex. `boundary_of` lifts every edge with a
certified carrier (`arc: Some`), so no lifted body carries a null edge.
The null-edge refusal this row names was therefore reached by fixtures
only. A side with no edge on it leaves a gap in the chain (the corners
`(0, 1)` and `(0, 0)` of a side `u = 0`), so the face is not whole. Two
things this rests on and does not show: the edge validator admitting no
edge with a certified curve whose image is one point, and `Lift::read`
holding one row per half-edge.

**Were it reached, the separators sign soundly.** Each sign is an
enclosure over the rectangle's jet or image ([`sign_on`]):
- A side next to the collapse is read by its departure across the side.
  `Φ` is constant along the collapsed side, so the across-derivative
  is `0` on it and its enclosure holds `0`. The sine quotient is
  unsigned there.
- `Zero::None` is read by `ψ`'s value, and a plane through the shared
  cell holds `ψ(V) = 0` in both enclosures.
- The premises that read a collapse (`Zero::Corner`'s limit,
  `Along::at`, the past side's injectivity by kind) are built from
  `singular_ends` or for analytic faces only, never for a NURBS chart.

- `tied_apart` reads each face's zero at `V` as a corner
  (`Zero::Point`) or a side through `V` (`Zero::Through`), and nothing
  else (`tied_side`). Each must leave the tie's plane at a sine decided
  one strict sign over the rectangle, and each tied side's arms must
  have a run along the ray decided one strict sign. A NURBS face at a
  collapsed `V` is presented with `Zero::None` on the trimmed path, so
  `tied_side` returns `None`. On a whole patch no clip lies on the
  collapsed side (no edge does), so it is no corner's side. Were it one,
  its arm's run along the ray is `Φ`'s derivative along the side, `0`,
  so the run is not decided and no bend is read.
- The lens needs two shared crease edges meeting at `V` (`lens`); two
  walls at a collapsed `V` share `V` alone, and a cap shares one edge.
  The pencil reads two cylinder carriers only (`Implicit::Cylinder` on
  both). A NURBS face has no implicit, so it gives `Pencil::Unread`,
  which refuses and never certifies.

**The guard.** `present_chart_in` refuses `Unpresented::Collapsed` on a
whole patch at any vertex of `Boundary::collapsed` its cell holds, the
list PR 8720 made the one list, in place of a local null edge alone.
For a null edge this is the same rule (`Local::of` reaches a null edge
exactly where it reaches one of its ends). The guard moves no built
body, as measured with a `CPR_GUARD` stamp at every firing past the
null-edge rule and at every whole piece presented:
- **Tour `embed_walk`:** 79 of 83 hold, as on main. 33,260 whole
  pieces, none with a collapsed vertex. 0 firings.
- **Census door over `sweep::all`'s loft tests** (stopped partway):
  95 asks, 94 `Embedded`, and 1 `Uncertified` on a ball across two
  close arcs, a shared edge, not a collapse. 0 firings.

The guard returns early only where it fires, so no verdict differs from
main's. The pin is
`presentation_rows::a_whole_patch_is_not_presented_at_its_placed_collapsed_side`.
Its fixture is a state production does not reach today: a whole patch
whose collapsed side carries no edge. It is a guard that holds if
`iso_bounded_domain` or the lift ever admits one.

## Closed (2026-12-07, PR 8731)

No false certificate was found. A whole patch with a placed collapsed side is unreachable: `iso_bounded_domain` grants Whole only to a loop whose iso images pass every side. The guard in `present_chart_in` now reads `collapsed()` against the cell's own reach (`piece.holds`), and its comment says it is defensive. The row pins it with no shared vertex, so the M1-M4 mutants each go red.

Review: APPROVE-WITH-FIXES. Both MINORs landed.

Not taken: three spellings of "at a collapse" remain, at `certify_self`, at the guard, and in `Along::collapsed`. The "null edge" wording in `Boundary::collapsed`'s doc is fixture-only now, and there is no assertion at the `Region::Whole` grant. All three are logged for EMBED.

## Stale since PR 8893 (2026-12-20, EMBED, `embed/collapsed-side-certificate`)

The "walk past the self-pair" table above was read before PR 8893
(`embedsmooth/spline-pole`), which gave `singular_ends` its spline arm, so
the departure now presents a wall's collapsed side at `V` as a side of the
chart. The trace's premise "the premises that read a collapse … never for a
NURBS chart" no longer holds. Re-read on main with the self-pair let
through (an env-gated probe at `certify_pair_in`, f64, every pose; run
locally on `embed/p1-remeasure` at `7051ca621e`, main plus PR 9630's rows,
and never pushed; its diff is in the lane's scratch only): on the
pinned corner all five two-face pairs at `V`, wall against wall (3, 6)
included, certify at the root; on the lune each cap-against-wall pair at
each `V` certifies at once or one level down. None is split to the budget.
The guard this row closed is unchanged and was not reached: every
`CollapsedChart` on the three sweep pins was raised by `certify_self`,
with every piece trimmed (`whole = false`).
