---
id: a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle
kind: issue
title: A whole spline patch whose collapsed side has no null edge is presented to the departure as a plain rectangle, a possible false certificate no run has read
status: review
branch: embedchart/collapsed-patch-rectangle
opened: 2026-12-07
priority: P1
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

**No false certificate: the case is not reached by a built body, and
the pairs the walk reaches at the side all split.** The guard now reads
the one list.

**The walk past the self-pair.** On
`embedchart/collapsed-patch-rectangle-measure` (MEASUREMENT ONLY),
`CPR_SKIP_SELF` lets `certify_self` go past its `CollapsedChart`
refusal, and `CPR_TRACE` stamps every two-face `certify_pair_in` pair
with a collapsed vertex in `near`. On the f64 pinned corner as built,
1,489 such pairs were read before the debug run was stopped. Every one
split, and none was certified:

| pair | near | presentations | outcome | count |
|---|---|---|---|---|
| wall 3 against wall 6 | `V` alone | both `Zero::None` | `Split`, vertex | 1,113 |
| cap 1 or 2 against wall 3 or 6 | a cap edge and `V` | wall `None` or `Side(edge)`; cap `Side`, `Point(V)` or `Local` | `Split`, edge | 376 |

Every wall piece was `whole = false`. The pinned corner's walls are
trimmed faces, so the whole-patch branch never reads them.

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

`tied_apart` and the pencil were not read line by line. That is why the
guard below closes the row, rather than this argument alone.

**The guard.** `present_chart_in` refuses `Unpresented::Collapsed` on a
whole patch at any vertex of `Boundary::collapsed` its cell holds, the
list PR 8720 made the one list, in place of a local null edge alone.
For a null edge this is the same rule (`Local::of` reaches a null edge
exactly where it reaches one of its ends). The guard moves no built
body. The pin is
`presentation_rows::a_whole_patch_is_not_presented_at_its_placed_collapsed_side`.
