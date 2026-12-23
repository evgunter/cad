---
id: a-part-distance-rows-chord-reads-a-foots-seed-off-the-sources-list
kind: issue
title: Main red: geom's a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound finds a seed() read in part_distance.rs, off its list
status: closed
opened: 2026-12-23
priority: P2
cost: E
closed: 2026-12-23
---


Found by SCALAR lane `scalar/a-foot-reads-its-carriers-scale-once` on 2026-12-23, on main `6fbcbd9ec`.

`geom`'s `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound` (`crates/geom/src/curves/on_carrier/rows.rs`) is red: its scan finds one read of `Foot::seed` in `topo/src/clearance/part_distance.rs` that its `READERS` list does not name. The read is a test's, in the row that builds a chord beside an edge: `edge.eval(q.seed())`, `q` an `Edge` foot taken by `foot_within`. The scan counts `#[cfg(test)]` code too.

The row is in the slow set, so the gate of the PR that added the read did not run it.

**Fix:** either take the chord's ends off a certificate (`Foot::on_carrier`'s `On`, or `Foot::nearest`), or list the read with its count and what it seeds. The list is a register of reasons, so the entry owes one.

Reproduce: `cargo nextest run -p geom --lib --ignore-default-filter -E 'test(a_foots_seed_is_read_only_where)'`.

**Closed 2026-12-23** by PR 9959: the read is listed with its reason. The
chord's ends are the edge's points at the feet, and any two points of the edge
nearby would do. `Foot::on_carrier` refuses there, since the points whose feet
are taken stand off the edge by more than the band, and `Foot::nearest` is
`None` on an ellipse and a spline.

Main had by then two more reads off the list, from other merges, and they are
listed too: `Span::beside`'s, which seeds a polish
(`geom-brep/src/curve_pair/span.rs`), and `stored_beside`'s, where a stored
crossing's derivative is read (`geom-brep/src/curve_face/store.rs`).
