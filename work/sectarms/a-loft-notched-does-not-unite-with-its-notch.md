---
id: a-loft-notched-does-not-unite-with-its-notch
kind: issue
title: A loft refuses the union with a notch cut out of it where the notch leaves a closed rim inside one wall
status: open
opened: 2026-12-26
priority: P1
---

## What

The brick x > 0.3, −0.4 < y < 0.35, 0.5 < z < 1.1 leaves **a closed rim inside
one wall** of the loft: it enters by that wall alone and stops below the top
cap.

The brick is subtracted from a loft and intersected with it, both of which
build, and the union of the two results refuses. A loft cut by one level or
upright plane unites
(`work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`, *What unites now*),
and this is the third of the cuts that row asks for.

The lofts have three stations at z 0, 1 and 2, degree 2: half widths 1, 1.2
and 1, square and with sides bulged by 0.2, and a square of half width 1
turned 0.2 rad a station. Measured 2026-12-26 with PR 10732 on main at 24ad2408ab, in
both orders:

| loft | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| square | `CurvedBooleanUnsupported` | the same | the same |
| bulged | `CurvedBooleanUnsupported` | the same | the same |
| turned | `CurvedBooleanUnsupported` | the same | see below |

- `CurvedBooleanUnsupported` names the notched body's spline face, whichever
  operand that body is. It is stop 1 below.
- The turned loft at 1.37e-12, notched body first: `Escalated`, at
  `PierceCurvature`, with a margin of `[1.1e-22, ∞]`.
- The turned loft at 1.37e-12, the piece first: `LineMaterialUnread`,
  `Contradicted`, which reads like stop 14 of the splice row and is not traced
  either.

## The stops

Traced 2026-12-26 on a local tree at 7220beec45 that steps past each stop in
turn, some of them unsoundly. With all four stepped past, 16 of the 18 unite to
the loft's volume, area, 6 faces, 12 edges and 8 vertices.

1. **Which way a ring winds on a spline wall, closed along an edge**, in
   `boolean::join::choose_roles` (`RingClosure::AlongEdge`). The segment runs
   along the rim's own edge, so there is no section to close by, and the arm for
   a curved face is not built. A carried chord's ring on a spline wall is read
   (`RoleLane::CarriedRing`). It is asked at each of the rim's four edges.
   Every one of the 16 sets of answers gives the square loft at 1e-9, so these
   poses do not pin the answer.
2. **Which loop of the cut face is inside**, in `boolean::join::loop_roles`
   (`SectionLoopUndecided`), on the piece. Its four plane walls are flush with
   the notch's and read no side. Its spline patch stands in the notch's mouth,
   off the notched body, but its corners and edges all lie on that body, and
   no witness is taken inside a curved face
   (`work/sectarms/the-uncut-shell-witness-reads-no-curved-face-interior.md`).
3. **The last edge of the rim, in the merge**, in `Body::plan_strut_prune`
   (`crates/topo/src/strut.rs`, `StrutRefusal::Curved`). Three of the four
   edges go, and the last has both ends free, which is pruned on a plane alone.
   The run is skipped as `PeriodClosure`, its edges stay between two faces of
   one record, and the union refuses `OutlivesMerge`.
4. **The bridge to the vertex that is left**, in `Body::delete_lone_ring`
   (`SplineChart`), as in
   `work/sectarms/a-round-spline-island-merges-or-is-skipped-by-listing-order.md`.

The turned loft's two at 1.37e-12 refuse before stop 1.

The splice row's
measurement of 2026-12-24 had most of its notches unite with four more PRs
in. PR 10907's notch, x > 0.5, −0.2 < y < 0.3, z > 0.6, runs out through the
top cap and leaves no such rim, so what it shows is not about this one.

## Done when

The three notched lofts unite with their pieces in both orders at 1e-6, 1e-9
and 1.37e-12, to the loft's volume, area and cells, with a row that holds
them.

- 2026-12-28 — on main at 0a429e6f53 all 18 refuse alike, one step further:
  `Join(BooleanJoin(SectionLoopUndecided))`, on the first operand's wall. The
  `CurvedBooleanUnsupported` of the table and the turned loft's two other
  refusals at 1.37e-12 are gone.

## What is left, 2026-12-28

**The merge**, stops 3 and 4, which PR 11417 takes. All 18 unions now refuse
there alone (`OneRecordUncertified`, `OutlivesMerge`), the turned loft's two at
1.37e-12 with them. On a branch that holds that PR, on main of 2026-12-26, the
other 16 united to the loft's volume, area, 6 faces, 12 edges and 8 vertices.

- Stop 1 needed no reading of the ring's way round: the two halves stand
  either side of the rim's own edge, and either order plans the one same chord.
- Stop 2 is a point inside the spline face
  (`work/sectarms/the-uncut-shell-witness-reads-no-curved-face-interior.md`).
  It also answers the notched loft less its piece, the piece less the notched
  loft, and their meet, which refused `CoincidentShell`.

Rows: `crates/sweep/tests/a_spline_face_shows_its_inside.rs`.
