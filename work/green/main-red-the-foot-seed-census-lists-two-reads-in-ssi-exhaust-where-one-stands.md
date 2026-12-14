---
id: main-red-the-foot-seed-census-lists-two-reads-in-ssi-exhaust-where-one-stands
kind: issue
title: main red: the foot-seed census row lists two reads in ssi/exhaust.rs where main now has one
status: open
opened: 2026-12-14
priority: P2
---

Found by `conic/poly-torus` (PR 9167) in its hosted slow-set job: run https://github.com/evgunter/cad/actions/runs/49232561392, job "slow set (the tests this diff adds or edits)". That PR's diff does not touch either file.

Row: `geom` `curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound` (`crates/geom/src/curves/on_carrier/rows.rs:636`), slow set.

```
cargo nextest run -p geom --profile ci --ignore-default-filter \
  -E 'test(=curves::on_carrier::rows::a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound)'
```

It fails with "a foot's seed read outside its list, or a listed count moved". The one entry that differs: `geom-brep/src/ssi/exhaust.rs` found 1, listed 2. The last change to `ssi/exhaust.rs` on main is 333d76d4da ("sweep: decide a held cluster again as its cells double…"). The row runs only in the slow set, so a merge that removes a seed read leaves it red until the list is lowered.
