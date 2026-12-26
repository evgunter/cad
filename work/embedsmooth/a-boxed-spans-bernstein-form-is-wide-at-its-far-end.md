---
id: a-boxed-spans-bernstein-form-is-wide-at-its-far-end
kind: issue
title: A boxed row's Bernstein form is wide at its far end, so a crease that closes there is unread over a wide box and read at its start
status: open
opened: 2026-12-24
priority: P2
cost: E
---


The contact reader takes each knot span of a wall's row in Bernstein form from `geom_core::spline::pieces::span_row`. Over a box, the form's first coefficient is the control value it stands for, and its last is wider than that. A row whose values run from `[0.95, 1.05]` to exactly 0 reads its last as `[-0.1, 0.1]`. The blossom steps by `a + (b − a)·x`, and at `x = 1` an interval `a` does not cancel against itself.

**What it costs.** A crease that closes at an end of its edge is read one order down there, once what the sine carries at that end is decided within ε. Measured on a flat wall against one that climbs from the edge's end, over a box a tenth of the climb wide, at degree 1 to 3 and with no knot inside:

| closes at | `f64` | a box of no width | the box |
|---|---|---|---|
| the start | the crease | the crease | the crease |
| the end | the crease | the crease | unread |

So the same body turned round reads otherwise over the box. It is never a wrong class. The step is on main too, in the same function.

**No document was found that loses a leaf to it** (2026-12-24, hosted, default ε). A loft of three squares, the last one's corner drawn out to `(1.3 ± h, 1.3 ± h)`, has two rims that close at one end each, one at its start and one at its end. At h = 0.1, 1e-3 and 1e-7, smooth over the three sections and in slabs, main certifies no leaf of it, and beside the edge rule every leaf certifies. So nothing that certified before is unread for this.

**What would close it.** Stepping by `a·(1 − x) + b·x`, which is exact at both ends. `Bern::split_at` and `Bern::over` (`crates/geom-brep/src/contact.rs`) step the same way, and are asked at an end less often. It moves the last digit of every form read at `f64`, so it wants the recorded values run beside it.

**Done when** the box row of `a_breakpoint_within_the_band_of_an_end_is_the_vertexs` (`crates/geom-brep/src/contact/two_walls_rows.rs`) is asserted at the finish as at the start.
