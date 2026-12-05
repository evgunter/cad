# EMBEDCHART — a cell in the quadrant opposite a reflex chart corner names no zero (implementer brief)

- **Branch**: `embedchart/opposite-quadrant`, from main `2fa6bcd4ef9ceebda79ec8e6818508dae85ec308`.
- **Review tier: dual.**
- **Row**: `work/embedchart/a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero.md` (P1). Read it whole, including its "Raised to P1" note.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds.

## The shape

A curved face's cell lies in the quadrant opposite a reflex corner V of
the face's chart. The face holds the whole cell, and V is the cell
rectangle's corner `(XHi, YHi)`, on no clip: both edges at V leave
along the cell's other sides' continuations, so neither is a clip of the
cell. As a result:
- `zero_of` names no zero (`Zero::None`);
- `sign_on` reads the face by `ψ`'s value over the whole rectangle;
- every separator vanishes at V, which the rectangle holds;
- the cell is split to the depth floor.

PR 8309 (grid-on-line, just merged) makes this shape more common. It
cuts a cell holding a reflex corner strictly inside at the corner's
stored line, so a later halving that lands on V's other line puts V at
a child's corner. The design pair measured the π/4 coaxial seam going
from 0/10 to 10/10 refused here when every stored line is cut.

## What a fix needs (from the row)

The corner point as the zero: `Zero::Point` at `(XHi, YHi)` when V's
chart point is the rectangle's corner. That has to **decide** V is at
the corner:
- at `f64`, the cell's sides are cut at V's stored lines (K), so this
  may be exact;
- at `Interval`, V is an enclosure. Use the touch's few ulps, as
  `vacuous` and `present_chart` decide a line touching a side.

Argue what reading V at the corner costs when V is a rounding inside the
rectangle. It must be the refusing direction, or sound by the touch's
existing concession. **Add no new ε concession.**

Also read before choosing:
- `Zero::Point` and how `sign_on` reads it;
- `corner_cut` and `on_cell_side`;
- the three existing corner notions: `corners()`, `convex_corners`,
  and `corner_cut`'s;
- the P3 row `the-windows-lines-and-corner-cuts-corner-and-reflex-test-are-further-spellings`.

Prefer reading V through an existing corner notion over minting a
fourth.

**If you reach a design fork**, stop and report it to "@parent" with the
options and their measurements. For example: there is more than one
sound way to decide V is at the corner, or the zero must change a
separator's contract. Do not choose.

## Witnesses

Measure each on main first:
- `sweep::all contact11_torus_chart_l::a_notched_half_donut_answers_its_volume`.
  Since `embedchart/unparted-vertex` it may not reach this cell; say
  whether it does now, after K.
- A unit row that reaches the shape directly: a cell whose corner is a
  reflex V, with the face holding the whole rectangle.
- The π/4 coaxial seam, with every stored line cut (the design pair's
  probe on `embedchart/design-gridline-B`) or under main's K. Say
  whether main's K now produces the shape anywhere.
- The box edge's residual 8/78: it is
  `a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero`,
  a sibling. Say whether your zero reaches it too.

## Siblings

`embedchart/clip-end-k` (in flight) changes `boundary_of`'s image ends
and `Lift::corner`, and adds a corner helper on `Boundary`. Test-merge
with it if its branch has moved, and note any conflicts.

Hosted CI's per-PR gate selects only the slow tests the diff names or
whose files it edits, so run the moved rows yourself. Two known
main-reds are not yours:
- `a_flush_union_at_the_session_boxs_wall_holds` at eps 1e-12;
- `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`.

Open a PR, and do not merge it. Report via send_message to "@parent".
