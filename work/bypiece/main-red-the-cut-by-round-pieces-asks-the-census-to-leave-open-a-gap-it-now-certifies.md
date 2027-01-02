---
id: main-red-the-cut-by-round-pieces-asks-the-census-to-leave-open-a-gap-it-now-certifies
kind: issue
title: Main red (slow set): the cut by two round pieces 20ε apart expects the census to leave them undecided, and it certifies them apart now
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`crates/sweep/tests/a_boolean_of_overlapping_drums.rs:174`,
`a_cut_by_round_pieces_near_each_other_leaves_a_cavity_each_unless_they_kiss`,
fails on main at `b6f9bca5af7` at ε = 1e-9: "two balls, 2e-8 apart: the census
decides it". It is in the slow set, so no PR's gate runs it.

The row wants pieces that the census leaves undecided, and takes them 20ε
apart. **Likely cause, by reading and not bisected:** PR 11797, merged a
quarter of an hour after the row's commit (`fd282b4e8cc`), takes the faces' own
error off a gap in place of the sweep's box pad, so two solids are certified
apart past 14ε and no longer past 34ε. Nothing is wrong in the cut.

Done when the row takes a gap that the census does leave undecided, and passes
at each ε.
