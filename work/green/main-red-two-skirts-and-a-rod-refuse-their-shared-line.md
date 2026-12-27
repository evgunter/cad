---
id: main-red-two-skirts-and-a-rod-refuse-their-shared-line
kind: issue
title: Main red: two skirts and a rod refuse to unite along the line they share
status: closed
opened: 2026-12-26
closed: 2026-12-26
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

## Closed (GREEN, lane B, round 11)

Red at every ε on main `586a3724ca6` (run locally at 1e-9, 1e-6 and 1.37e-12), and green in the 12-26 nightly. Bisected locally, with hosted probes beside, to ATTEMPTS's PR 10991 (`7fea6952022`, "A long edge across two blocks that touch within the band is named as it is across flush ones"; green at `14920fd1f99` just before it). The skirts-and-rod row and the half turn's kept plane turned at the same merge. Both are pinned at every ε at main's reading on ATTEMPTS's `two-editor-rows-refuse-or-fail-a-naming-since-pr-10991-reads-a-reference-no-farther-than-both-sheets-run` (P2). None of it traces to nearpoint.
