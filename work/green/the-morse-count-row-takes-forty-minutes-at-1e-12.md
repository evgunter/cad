---
id: the-morse-count-row-takes-forty-minutes-at-1e-12
kind: issue
title: The Morse count row takes forty minutes at ε 1e-12
status: open
opened: 2026-12-23
---

`pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height`
(`crates/geom-brep/tests/pair_section.rs:1341`, slow set) passes at
ε 1e-12, but takes 2421 s on main at 2013e66a69 (opt 1, a shared 4-core
box, other rows running beside it). The PR that filed this takes 2516 s
beside the same load. At 1e-9 it takes 641 s among the whole slow set.

Two rows beside it in the same file took 135 s and 256 s at 1e-12 in the
same run: `one_loop_keeps_its_order_near_the_node` and
`near_the_node_no_site_reads_on_the_other_sheets_loop`.

One test cannot be split over the nightly's shards, so this row is the
floor of whichever 1e-12 shard holds it. It reads 594 poses in both
orders in one loop. *Not measured*: which poses take the time.
