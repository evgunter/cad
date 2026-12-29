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
  operand that body is. The door that raises it is not traced.
- The turned loft at 1.37e-12, notched body first: `Escalated`, at
  `PierceCurvature`, with a margin of `[1.1e-22, ∞]`.
- The turned loft at 1.37e-12, the piece first: `LineMaterialUnread`,
  `Contradicted`, which reads like stop 14 of the splice row and is not traced
  either.

What stops the union behind each of these is not known. The splice row's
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
