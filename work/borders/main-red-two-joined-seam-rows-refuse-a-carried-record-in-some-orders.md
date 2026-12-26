---
id: main-red-two-joined-seam-rows-refuse-a-carried-record-in-some-orders
kind: issue
title: Main red: two slow rows of a corner on a joined seam refuse CarryRefused in 2 of 24 and 6 of 120 member orders
status: open
opened: 2026-12-26
priority: P1
cost: M
---

## What is red

Two rows of `crates/editor-core/tests/emit_union_borders.rs`, both in the slow set, fail at
`emit_union_borders.rs:2893`:

- `an_obstacle_on_a_joined_seam_is_cited_by_the_half_it_touches`: 2 of 24 orders, the
  first `[1, 3, 2, 0]`;
- `a_corner_on_the_near_half_of_a_seam_joined_twice_is_part_of_the_divider`: 6 of 120
  orders, the first `[1, 2, 4, 3, 0]`.

Each of those orders refuses at a fold step with `CarryRefused { row: Carried(A), refusal:
Unread { record: 0, cells: [an edge, a face] } }`. The other orders agree.

They fail the same way on `main` at `f712fcddd85` and on the head of PR 11316, whose
hosted slow set is red for both. A pull
request whose slow selection picks the file up meets them.

## Not traced

The commit that made them red is not known. PR 10872 (2026-12-24) closed
`a-union-over-a-stepped-plate-refuses-in-the-orders-that-fold-the-plate-early` with both
rows as its proof, so begin with what `main` took in since then about carried records.

## Done when

Both rows pass in every order.
