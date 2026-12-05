---
id: a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line
kind: issue
title: A cell with a reflex vertex strictly inside it refuses at every depth: the walk should cut it at the vertex's line, not bisect
status: open
opened: 2026-12-04
priority: P1
cost: M
---


## Finding

From the reflex design pair (2026-12-04; probe branches
`embedchart/design-reflex-A` @ `c29d468d98`, `embedchart/design-reflex-B`),
on main `ac5aa95`.

The core unit (`embedchart/reflex-present`) presents a cell whose
**side** holds a reflex vertex V of face F. It does not reach a cell with V
strictly **inside** it: F's part is an L shape, both of V's lines clip the
cell, and the cell refuses at every depth. Bisection almost never puts V
on a side; the existing witnesses work only because V's coordinates sit on
the walk's dyadic grid (π/4 inside a 0..π/2 window).

Witness: the coaxial seam body of
`germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`
rebuilt with its sweep at 0.7 (and 0.9) instead of π/4. Designer A: 2 of
3 bodies refuse (A∪B, B−A) on main and under the core; designer B: 3 of
9 asks refused, at L-shaped cells straddling u = 0.7. The core unit pins
this body as a refusal. Sequencing: dispatch after the core unit lands; it builds on the core's atom reading.

## Design (both designers agreed after three rounds)

The walk cuts such a cell at V's coordinate line, on one axis, instead of
bisecting. The presentation carries the cut as a typed coordinate on
`Outcome::Split` (beside the existing `refine` hint); `clearance`'s split
stays ignorant of why. Every child then goes through `first_order`
unchanged: one atom (the core's reading) and one ordinary corner cell
read in the vertex path. The only new claim is the walk's own: the
children cover the parent cell.

- The cut value is the mid of V's stored enclosure; V then lies within
  ulps of the children's side, which the touch takes, as in the core.
- Cut only where the presentation names V as the straddling reflex corner
  (V's enclosure inside the cell); every other cell keeps bisection.
- Fall back to bisection where the cut does not strictly split the cell
  (`lo < mid < hi`).
- A split acts on one cell pair (`split_by` builds two child `CellPair`s),
  so no other pair's cells, verdicts or receipts change.
- Measure the 0.7 and 0.9 bodies before landing.

Rejected: a two-piece presentation (`Presentation::Pair`) in
`injective.rs`. It is sound under two conditions (the partner
re-presented against the same shared set as its piece; cut sides named no
zero), but it adds a standing per-piece-pair claim to `first_order` that
every later separator change must keep.

`clearance.rs` is EMBEDWALK's: note the unit in `work/embedwalk/log.md`.

Not this row: `a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero`
(its own small unit: a `Point` zero named by the touch at a corner no
clip makes; a one-axis cut neither serves nor multiplies it).
