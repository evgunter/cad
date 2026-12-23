---
id: a-part-distance-rows-chord-reads-a-foots-seed-off-the-sources-list
kind: issue
title: Main red: geom's a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound finds a seed() read in part_distance.rs, off its list
status: closed
opened: 2026-12-23
priority: P2
cost: E
closed: 2026-12-23
pr: 10020
---


Found by SCALAR lane `scalar/a-foot-reads-its-carriers-scale-once` on 2026-12-23, on main `6fbcbd9ec`.

`geom`'s `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound` (`crates/geom/src/curves/on_carrier/rows.rs`) is red: its scan finds one read of `Foot::seed` in `topo/src/clearance/part_distance.rs` that its `READERS` list does not name. The read is a test's, in the row that builds a chord beside an edge: `edge.eval(q.seed())`, `q` an `Edge` foot taken by `foot_within`. The scan counts `#[cfg(test)]` code too.

The row is in the slow set, so the gate of the PR that added the read did not run it.

**Fix:** either take the chord's ends off a certificate (`Foot::on_carrier`'s `On`, or `Foot::nearest`), or list the read with its count and what it seeds. The list is a register of reasons, so the entry owes one.

Reproduce: `cargo nextest run -p geom --lib --ignore-default-filter -E 'test(a_foots_seed_is_read_only_where)'`.

## Closed by PR 10020 (2026-12-23)

The read is listed with its reason: the row's chord takes its ends at points of the edge near the places it asks for, and any point of the edge will do. Two reads that SCALAR's PR 9799 had added since (`curve_pair/span.rs`, `curve_face/store.rs`) are listed with it.
