---
id: main-red-two-skirts-and-a-rod-refuse-their-shared-line
kind: issue
title: Main red: two skirts and a rod refuse to unite along the line they share
status: open
opened: 2026-12-26
---


`an_arc_two_skirts_share_with_a_rod_loses_no_row_in_any_order` fails on
main at `409277171f5` and at `4096b502387`, at the panic of
`crates/editor-core/tests/a_ring_through_a_wall_unites_and_names.rs:327`:
"the Boolean op refused: one line runs along the boundary of both solids at
a point where they meet, and one solid's faces about it lie within ε_input
of each other or of the other solid's".

To reproduce, in under a second once built:

```text
cargo nextest run --tests -p editor-core -E 'test(an_arc_two_skirts_share)'
```

The commit that turned it red is not known: only those two were run.
