---
id: two-crossing-lofts-refuse-every-boolean
kind: issue
title: Two lofted bodies whose spline walls cross refuse every boolean: the join has no frame for a spline pair
status: open
opened: 2026-12-24
priority: P0
cost: H
branch: sectarms/two-spline-faces-one-surface
---

Two lofted cylinders crossing (two poses), a lofted cylinder through a
barrel, a barrel into a barrel (two poses) and a prism across a prism, under
union, subtract and intersect: 18 of 18 refuse on main `49fc53cc56` at 1e-9,
each with

```
GermFrameUnsupported { a_kind: Nurbs, b_kind: Nurbs, .. }
```

Joining two curved parts is everyday authoring, so the row is P0.

## Where it stops

On main, a pair of two spline walls was held by no section table
(`pair_section::builds` answered false for it), so a germ inside a face of
each solid fell to the straight-chord test (`join::face_pair_straight`,
`crates/topo/src/boolean/join.rs`), which has no arm for the pair.

*Lifted* for a crossing that no edge or corner of the two walls meets
at once: the pair is carried on its cells, the table holds it with what the
walls share handed in, and the join reads it
(`crates/sweep/tests/two_crossing_lofts_build.rs`). Stops 4 and 5 below are
what is left.

## The stops behind it

Traced on main `51bf6355a1` at 1e-9, 1e-6 and 1.37e-12, stepping past each
in a scratch build that is not on any branch.

1. **No carried section** (above). *Lifted* 2026-12-25: the pair is
   carried on its cells.
2. **The guard refuses a held pair.** *Lifted* 2026-12-25: the rows and
   corners two walls share are facts of the walls, so the section table
   (`crates/topo/src/boolean/section_table.rs`, `hold_splines`) gathers
   them over every face pair on the two and keeps its key, the surfaces.
   The guard and the join read the one section.
3. **A held side is read as wide as its wall.** `ssi::enclose`'s `inside`
   (`crates/geom-brep/src/ssi/enclose.rs`) leaves a window of zero width
   uncut, so a side's derivative is hulled over the whole span, no root on
   it isolates, and a clean crossing refuses `PairTangency::Boundary`. Seen
   on the tilted barrel pair and the prism pair, at every ε. The guard's
   own reading meets it on main. *Lifted* 2026-12-25 (PR 10921).
4. **A crossing on a side of each wall at once refuses**
   `PairTangency::Boundary`: no face of the product isolates it. Two equal
   sketch planes put the walls' bottom rims in one plane, so two lofts drawn
   on one plane refuse (three poses of three, at 1e-9), and so does a pipe
   drilled square through a pipe with their seams in line (at every ε).
   What is behind it is below.
5. **A tube box cut through its own edge.** Two charts that run at one rate
   along the section get boxes with equal pads, so the section leaves each
   box through the edge of two of its faces, and the at-rest certificate
   refuses `TubeNotOneArc`. Seen on the shifted barrel pair at 1.37e-12
   only, among the poses that do not meet at 4. The same refusal stands at
   1e-9 on the carry rows' bulged wall against a flat sheet that leans by
   5e-4, for another cause, which is
   [a row of its own](an-arcs-end-at-a-shallow-crossing-stops-short-of-where-the-end-check-looks.md).
   **Two barrels, and two round lofts, turned off the axes meet it at 1e-9**
   (2026-12-29, 51 to 56 s in release): half-widths, or radii, 1, 1.3 and 1 at
   heights 0, 0.5 and 1, the second turned 0.7 rad about the first's axis at
   `(0.9, 0.6, 0.2)`, and both then turned 0.7 rad about `(0.3, −0.5, 0.81)`.
   As drawn, both pairs build. Seven other pairs, turned alike, build
   under every operation: the square rod, the cylinders, the cubic rod, the rod
   through a corner, the thin rod, the cylinder across the other's seams, and
   the cone and rod.

### Behind stop 4

Stepped past in the scratch build at 1e-9 by handing the meeting to the
boundary pass as a shared corner is, its cell read by the section's
direction in the two held coordinates alone (the free ones may turn there:
on the square drill the section runs level at the seams).

- **The branch's own certificate refuses the end**
  (`Shortfall::EndOnSides`, `crates/geom-brep/src/ssi/four.rs`): its walk
  of the end box meets the same root on two sides at once. It needs the
  same meeting, with the same cell. Unequal pads (stop 5) were stepped past
  with it, since two upright walls run at one rate.
- With both past, **the square drill builds** under all three operations
  and the results add up. **Two lofted cylinders on one plane** build as a
  union and a subtract at the closed form (7.6619759 against 7.6619755, and
  4.5832149 against 4.5832147), and the other two pairs as a subtract.
- **Their intersections refused `CarryRefused { DivisionUnread }`**, which
  PR 10867 has since cured
  ([its row](a-cap-rim-and-the-section-edge-on-it-read-as-no-one-path-refuses-the-common-part.md)).
- **The union of the two barrels** passes the carry with 10867 and then
  answers `ResultInvalid`: `RowInterval` and `ResidualExceeded { MapResidual }`
  on four half-edges. Stale rows on a re-described edge are one reading of
  it, not checked: TOPO's `topo/described-rows-stay-current` is about those.
- **The union of cylinders of two heights refuses `RingIslandUnread`**,
  which is `re-homing-a-ring-on-a-spline-wall-refuses-where-the-new-face-holds-a-rim-edge`
  by its text (not checked at the site).

At 1e-6 three of those poses refuse in the crossing stage, before any
section is asked: the tilted cylinder pair (`CurvedSectorSideUnsupported`,
margin 2.8e-7), a shallow graze-through (`PierceCurvature`, 6.0e-6) and a
rod near a barrel's rim (`VertexOnFace`, 7.5e-6). The last two are in the
band.

With 1 to 3 lifted, 20 crossing poses build under union, intersect and
subtract at 1e-9, the six reported ones among them. Eleven intersections
agree with a sampled volume to within its spread (at most 3e-4 of the
volume). `two_crossing_lofts_build.rs` pins seven poses against closed forms
and quadratures.

Two walls that share a side **and** cross elsewhere still refuse at the join
([their own row](two-walls-that-share-a-side-and-cross-elsewhere-refuse-at-the-join.md)).

## Stop 4, measured on the search alone (2026-12-26)

Two half-round walls crossing at 90°, 60° and 25°, radii 0.3 to 0.95 against
1, all standing on one plane (`Section::all`, 1e-9): 12 of 12 refuse
`PairBoundaryUnresolved` in every placement. With the second raised by 0.07
all 12 read, as drawn and turned.
