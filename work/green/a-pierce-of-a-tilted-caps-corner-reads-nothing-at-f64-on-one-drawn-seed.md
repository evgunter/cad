---
id: a-pierce-of-a-tilted-caps-corner-reads-nothing-at-f64-on-one-drawn-seed
kind: issue
title: A drawn pose of a grazing edge across a tilted cap reads nothing at f64, where it stands a thousand epsilon inside
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`topo`'s `census::pierce_fuzz::tilted::a_grazing_edge_across_a_tilted_non_convex_cap_is_read_pierced_where_it_pierces`
draws a new seed each run. One reading of `CAD_FUZZ_SEED=0xf1664eefc445a865 CAD_FUZZ_EFFORT=1` is wrong:
at ε 1e-12 the edge pierces 1.327e-9 inside the cap (width 1.016e-5, `kind: 3`), `f64` reads `Nothing` and
`Interval` refuses. Run on two trees at main of 2026-12-27, one of them with PR 11851 alone: the same.
`Nothing` is the wrong answer of the two, since it drops a pierce.

Not looked into. Done when the pose reads pierced or refuses, and stands as a fixed row.
