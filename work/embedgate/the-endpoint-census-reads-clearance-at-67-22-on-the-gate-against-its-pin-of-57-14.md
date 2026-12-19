---
id: the-endpoint-census-reads-clearance-at-67-22-on-the-gate-against-its-pin-of-57-14
kind: issue
title: The certified-endpoint census reads topo's clearance.rs at (67, 22) on the gate against its pin of (57, 14)
status: closed
opened: 2026-12-17
priority: P1
cost: E
pr: 9561
closed: 2026-12-17
---


## Finding

`geom-core`
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs:1329`) is a
slow-set row, and it is red on `embedgate/gate`. The run was
`--profile ci --ignore-default-filter` at default ε, on PR 9542's branch
merged with the gate, 2026-12-17. Two files differ from their pins:

- `crates/topo/src/clearance.rs` reads (67, 22) against its pin of
  (57, 14) (`certified_endpoint_census.rs:853`). Main's pin is (60, 18),
  and the merge base `2bc8597ba0` pins (57, 14). The gate's own
  merges since that base have edited `clearance.rs` (since the last main merge, PRs
  9545, 9539 and 9542), and none has moved the pin. So at least
  part of the difference is the gate's own reads. Which reads, and
  which merge added each, has not been traced.
- `crates/topo/src/injective.rs` reads (427, 176) against its pin of
  (417, 176). This is
  `work/embedchart/main-red-the-endpoint-census-reads-421-in-injective-against-a-pin-of-417-after-pr-9422.md`'s
  row, and main has since re-pinned it at (427, 176) (`939cc3d357`).

Two other geom-core slow-set census reds in the same run are main's
reds at the gate's merge base, and main has fixed both since:
- `recourse_roster::every_decided_name_is_read_and_every_site_is_listed`,
  four indirect sites in `exact/ring.rs`, fixed on main by `3e2d80001e`;
- `sym_rule_f_rows::the_copysign_mint_sites_the_tree_holds_are_these`,
  whose table main replaced with site markers in `fc55f50c7b`
  (`work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md`).

Neither main fix is on the gate yet. Both arrive with its next merge of
main.

## Fix

Name the new endpoint reads in `clearance.rs` and disposition each: say
whether it asks `is_certified()` by name or is argued safe at its site.
Then re-pin the row. Do this after the gate's next merge of main, so
that main's (60, 18) is counted in once.

## Closed (2026-12-17, PR 9561)

The gate's merge of main `2c4601fa37` re-pins `clearance.rs` at (70, 26)
against main's (60, 18). The reads named in that pin's roster note:
- **`PointTies::cuts`' 8.** Each cut's parameter is read once its
  `inside` test has asked `is_certified()`: the span test's 4, the sort's
  2 and the apart test's 2.
- **`blocking_width`'s 2.** A lifted vertex coordinate's width is read
  against the band's escalation, only to name which width blocked a
  refusal.
- **`embedded_asking`'s 3.** These are `embedded`'s three, moved with its
  body.

The `injective.rs` pin came in with main's (427, 176).

