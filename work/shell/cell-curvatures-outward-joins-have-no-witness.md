---
id: cell-curvatures-outward-joins-have-no-witness
kind: issue
title: cell_curvature's outward joins have no row that reverts red, and add_up's lower twin is spelled by hand
status: open
opened: 2026-12-10
priority: P3
cost: E
refs: [8869]
---


Found in the review of PR 8869, which made
`crates/geom-brep/src/offset_meters.rs` `cell_curvature` join its
certified ends outward (`add_up`, and `-add_up(-x, m)` for the four
lower ends).

- **No row goes red if a join reverts** to a to-nearest `+`/`-`. The
  error is half an ulp, so a witness needs a cell whose `h ± root` or
  Gershgorin sum rounds inward at to-nearest. One way is to hand
  `cell_curvature` a cell built from balls chosen so that one of those
  sums is inexact, then assert that the returned range holds the exact
  sum (computed in a wider type or with `two_sum`).
- **`-add_up(-x, m)` is spelled by hand four times.** `geom_core::interval`
  has `add_up`, `div_up` and `div_down`, but no `sub_down`/`add_down`.
  A `sub_down(a, b)` beside `add_up`, with the same refusal fallback,
  would name the lower end.
