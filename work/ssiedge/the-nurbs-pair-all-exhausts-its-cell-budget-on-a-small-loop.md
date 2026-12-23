---
id: the-nurbs-pair-all-exhausts-its-cell-budget-on-a-small-loop
kind: issue
title: Section::all refuses CellBudget on a closed loop of radius 1e-2 m after ~33 s debug; the 4-D accounting sweep's cost grows past its budget as the loop shrinks
status: closed
priority: P3
cost: M
opened: 2026-10-11
closed: 2026-12-14
pr: 9281
refs: [a-wall-seam-between-two-fits-has-no-section]
---

Found by SHELL's NURBS × NURBS section unit (`a-wall-seam-between-two-fits-has-no-section`,
PR 4597), at its dual review, and re-measured 2026-10-11 on a scratch
row of `crates/geom-brep/tests/nurbs_nurbs_section.rs` (debug build,
default ε): the paraboloid `z = (x − ½)² + (y − ½)²` over the unit
square (the file's `graph` helper) against the plane `z = r²` over
`[−0.2, 1.2]²`, a closed loop of radius `r` inside both rectangles,
through `Section::of(..).all()`:

| r | answer | time |
|---|---|---|
| 1e-1 | one loop | 7.2 s |
| 3e-2 | one loop | 14.3 s |
| 1e-2 | `CellBudget { budget: 200000 }` | 32.8 s |

The cost is `all()`'s 4-D sweep (`exhaust::seed_pair` and
`account_pair` over `PairCell`s, chart lane at the fastest of the
four speeds): a small loop needs fine cells to be seeded and its tube
is small, so the cells the accounting must resolve around it grow past
the budget. The refusal is typed and loud, not wrong; the offset door
never reaches it (it calls `branch_at`).

Owed before the boolean leans on `all()`: a sweep whose cost does not
grow this way as a loop shrinks — exclusion by a sharper enclosure, a
seeding rule for small loops (critical points of the distance, as
the plane lane's seeding reads), or the C10 tree in place of the
linear scan over tubes.

## Closed by the restricted net hull (2026-12-14)

PR 9281 (site 1 of
`sectarms/enclosures-read-a-weaker-bound-where-a-stronger-one-exists`)
meets each chart's first-order box with the hull of its net restricted
to the cell, where the first-order box does not exclude it. The 4-D
sweep's residual reads those boxes, so the cells about a small loop
are cleared at the loop's own scale. The same scratch row, debug,
default ε, one row per process against main `ca36d3589a` on the same
box:

| r | main | PR 9281 |
|---|---|---|
| 1e-1 | one loop, 16.9 s | one loop, 7.6 s |
| 3e-2 | one loop, 42.8 s | one loop, 4.6 s |
| 1e-2 | `CellBudget`, 109 s | one loop, 5.0 s |
| 3e-3 | `CellBudget`, 105 s | one loop, 4.4 s |
| 1e-3 | `CellBudget`, 117 s | one loop, 4.8 s |

The cost no longer grows as the loop shrinks, which is what this row
owed before the boolean leans on `all()`. The four-coordinate
mean-value exclusion (site 3 of the same unit) is measured on its own
PR against the pair rows.

The guard row is
`nurbs_nurbs_section::a_millimetre_loop_is_read_within_a_few_thousand_cells`,
at `r = 10⁻³`. It asserts one closed loop and a ceiling of 4 000
examined cells; the row reads 1 959 to 2 007 at the three ε.
