---
id: a-cells-depth-floor-is-read-off-its-own-area-not-one-count-per-pair
kind: unit
title: The walk's depth floor is read off each cell's own area (2⁻⁴⁰ of its window), not one 40-deep count shared by both cells of a pair
status: closed
pr: 8930
branch: embedcone/cell-floor
opened: 2026-12-10
priority: P1
cost: M
closed: 2026-12-11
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

## 2026-12-10 — built (PR 8930)

`crates/topo/src/clearance.rs`: one predicate, `below_floor` (a cell's
area against its window, read to the nearest halving, under
`2^-max_cell_depth`), called by `halves`, the one cut every split takes
(`split_by`, `split_self`, and so `split`), which answers `Uncut::Floor`
or `Uncut::Grid`; `Walk::split` hands its cut `Budgets::max_cell_depth`
and maps the two to `CellBudget::Depth` and `Resolution`. `probe_here`
probes where a halving of either cell would pass the floor, and where
the pair has been split `max_cell_depth` times in all (without that
probe the revolved notch's 0.03-band crossing went to `Budget(Pairs)`:
it was exhibited at the old floor). The pair's depth stays a count
(`CUSP_DEPTH`, `deepest`). editor-core's `0` still refuses every split
and `6` lets each cell be halved six times.

Measured on main `e64620a035` against the head, hosted `probe.yml`
with the gate-log harness (runs in PR 8930's body). Moved: the 80° cone
top, edge across, edge along 6/16/16 → 0; the virtual-apex box 4 → 0;
`r1_partial_windows` 24 → 0; `r2_partial_cones` 3 → 0,
`r2_partial_over_a_half_turn` 4 → 0; `r1_other_half_angles` and
`r1_apex_down` 4 → 4, now `Budget(Pairs)`; the millionth sliver's `10⁻⁵`
legs all `Embedded`, its `10⁻⁶` legs `Budget(Pairs)`; the bracket
turned → `Embedded`; the revolved notch's 0.3-band rows `Depth` →
`Pairs` and its tight-ε departures → crossings or `Embedded`. The 30°
apex plane and the thousandth sliver were already clear on current
main. Not moved: the needle and unit funnels, the guard rows' receipts.
Follow-ups filed: `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`,
`a-pair-budget-refusal-names-the-deepest-touching-pair-it-stopped`.

## 2026-12-10 — fix pass (PR 8930)

**The floor is read on the cell.** `at_floor` asks whether the cell's own area share is under `2^-d·√2`, that is, whether halving it would take it below `2^-d`. It is the one predicate that both `cut` (inside `halves`) and `probe_here` read.
- A cell above the floor is cut, even by a corner cut that leaves a sliver. Each part is then read by its own area.
- The floor is read before the grid.
- `share` is the one helper that `Cell::relative` and `at_floor` both read. An axis with zero span counts 0 in one and 1 in the other, and the code says why.
- Six direct rows (`clearance::floor_rows`) each go red under their mutant.

**Re-measured off the default ε against main `9007f10902`**, at `1e-6` and `1e-12` (and the default). The sets were the sweep self-intersection, reflex and cavity files, mesh, editor-core and topo. The head moves these rows, all re-pinned:
- the new apex pin under `1e-9` (departure on a cone and a plane);
- the coaxial seam's `A ∪ B` at Interval at `1e-6` (the self-intersection gap);
- the rounded cylinder at `1e-6` (now `Embedded`);
- the far 100° rod at every ε (now the pair budget).

**`LEAN`'s sentence** now states what was measured. Its re-derivation is filed as `work/embedwalk/lean-is-re-derived-under-the-per-cell-depth-floor.md`.

## Closed

2026-12-11 — PR 8930 merged (dual review, a concurrent pair on `e356b9a8db`, then one fix pass to `cf9ae8c984`). The floor is `clearance::at_floor`, one predicate on the cell, read before the grid by the split's cut and by `probe_here`; `clearance::floor_rows` pins it, each row red under its mutant. Off-default-ε readings measured against main at 1e-6 and 1e-12 over sweep, mesh, editor-core and topo, and re-pinned. Follow-ups: `a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget`, `a-pair-budget-refusal-names-the-deepest-touching-pair-it-stopped` (both P2), EMBEDWALK's `lean-is-re-derived-under-the-per-cell-depth-floor` (P3).
