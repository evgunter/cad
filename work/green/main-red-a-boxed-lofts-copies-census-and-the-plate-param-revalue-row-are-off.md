---
id: main-red-a-boxed-lofts-copies-census-and-the-plate-param-revalue-row-are-off
kind: issue
title: "Main red: a boxed loft's copies census otherwise than at the nominal, and plate_param's revalue row pairs 5425 checks where 5433 is pinned"
status: open
opened: 2026-12-24
---

Two `editor-core` rows of the slow set are red on main at `e0ee0e3b82`
(2026-12-24, default ε, an unoptimised build), with the same failure text on
`attempts/found-roads`, whose lane found them. The first was red at
`f9f9bd4f37` too. No open row holds either text.

- `a_boxed_lofts_copies_census_as_at_the_nominal::a_boxed_lofts_copies_census_as_at_the_nominal`
  (`crates/editor-core/tests/a_boxed_lofts_copies_census_as_at_the_nominal.rs:77`):
  the same rails overlap over the box, but the census lists 37 findings
  there against 33 at the nominal, the four more `CensusEscalated`, among the
  `UnrecordedContact`s.
- `revalue_corpus::revalue_plate_param_apart_to_its_parting`
  (`crates/editor-core/tests/revalue_corpus.rs:639`): `(4471, 5425)` where
  `(4471, 5433)` is pinned.

`revalue_boss_union_apart_to_its_parting` is red beside it, at `(3014, 2205)`, and
is `boss-unions-checks-pair-to-another-count-at-each-eps`'s, whose table has
`(3014, 2211)` at this ε.

**Not traced**: which merges moved them.

Done when each is green on main, with the reading that moved it named.
