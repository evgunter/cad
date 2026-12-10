---
id: a-cells-depth-floor-is-read-off-its-own-area-not-one-count-per-pair
kind: unit
title: The walk's depth floor is read off each cell's own area (2⁻⁴⁰ of its window), not one 40-deep count shared by both cells of a pair
status: open
opened: 2026-12-10
priority: P1
cost: M
---

## The unit

Converged by a three-designer fork (2026-12-10; draws, first reports and round 1 on
`analysis/design-fork/a-cone-cell-beside-a-shared-ruling-never-halved-across`).
Shape A of the apex census row, and many of its neighbours, refuse because a
touching pair reaches `crates/topo/src/clearance.rs`'s depth floor
(`DEFAULT_MAX_CELL_DEPTH` = 40) with a cone cell still about 2⁻⁷ of its window
across its ruling: the floor counts both cells' halvings on all four axes as one
number per pair, while its doc gives 40 as a per-axis limit. A split is refused
once it would take one cell below 2⁻⁴⁰ of its window's area; the pair's depth
stays a count (for `CUSP_DEPTH` and receipts). Sites: `Walk::split`, `split_by`,
`split_self`, `probe_here`'s floor rule, the `Budgets` / `DEFAULT_MAX_CELL_DEPTH`
docs; `Budgets.max_cell_depth` threaded through (editor-core sets 0 and 6).

**Measured by the designers** (probe `embedcone/fork-rate-A-cellarea{,-mesh}`,
runs 48632457344 / 48632480591 against 48558073648 / 48558087217): the 30° apex
plane 2→0, `r1_partial_windows` 58→0, `r1_other_half_angles` 16→4 (`Pairs`), the
thousandth sliver 12→0, the virtual-apex box 12→0, the 80° cone / edge across /
edge along 6/16/16→0, `r2_partial_cones` 3→0, `r2_partial_over_a_half_turn` 4→0,
the bracket turned → `Embedded`; no passing row's split count moves (torus, ball,
rods, holed plate, notched rod, cone on a cylinder). Cost: asks no depth can
certify refuse later under the pair budget (cone face met on its axis 302k→1.19M
splits, its refusals now `Budget(Pairs)`). A per-axis floor was weighed and
dropped (the oblique-plane cone run 8 s → 449 s, run 48627532861).

**The unit also:** re-pins what moves (the thousandth and millionth sliver pins,
EMBEDSMOOTH's bracket); re-measures `LEAN`'s justification under the new floor;
checks the `Interval` census and the non-injectivity questions (`min_separation`,
`Within`) whose depth stops move; files the refusal-naming follow-up (a
`Budget(Pairs)` refusal carries the arm and shared cell of the deepest touching
pair it stopped) if not built here.

**Ground:** EMBEDWALK's (`clearance.rs`); asked 2026-12-10 whether EMBEDCONE builds
it. Its row `the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor`
names this mechanism.
