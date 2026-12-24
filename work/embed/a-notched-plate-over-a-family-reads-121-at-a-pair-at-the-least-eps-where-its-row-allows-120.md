---
id: a-notched-plate-over-a-family-reads-121-at-a-pair-at-the-least-eps-where-its-row-allows-120
kind: issue
title: crossing_search_rows: a notched plate over a family reads 121 pieces at two pairs of faces at ε 1.37e-12, where its row allows 120
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

`crates/topo/src/injective/crossing_search_rows.rs`,
`a_notched_plate_over_a_family_ends_at_its_verdict`, on main `e9cd8c59b6`
(2026-12-24), opt level 1, at `CAD_TOLERANCE_EPS=1.37e-12`:

    a pair of faces read 121 pieces: [9, 31, 9, 36, 25, 22, 36, 9, 9, 9,
    32, 121, 29, 29, 121, 31, ...]

Two pairs read 121 and no other reads more than 36. The row allows 120.
It passes at 1e-12, 1e-9 and 1e-6. 1.37e-12 is the least ε that the
admission floor (PR 9580) admits, so once that lands it is a row that CI
runs.

    CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p topo \
      --ignore-default-filter -E 'test(a_notched_plate_over_a_family_ends_at_its_verdict)'

The verdict is not what fails: the count is taken after `embedding` has
answered `Embedded` over the base. What the row guards against is a search
that reads on past the family's width, which its doc puts at about 180 a
pair. So 121 looks like the bound measured one short and not that defect.
That is a reading of the doc, and the two pairs were not traced.

## Done when

It is known why the count moves by one between two ε, and the bound is
stated so that it holds at every ε and is still red at about 180.
