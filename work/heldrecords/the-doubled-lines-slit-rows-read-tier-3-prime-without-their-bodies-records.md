---
id: the-doubled-lines-slit-rows-read-tier-3-prime-without-their-bodies-records
kind: issue
title: a_doubled_line_does_not_revert's slit rows read tier 3′ with no records, so three go red when the shared-bounds exemption comes out
status: open
opened: 2026-12-07
priority: P1
cost: E
refs: [the-notched-cone-fixture-holds-its-ruling-slit-unrecorded]
---


Found by the `heldrecords/notched-cone` lane, sweeping for the notched
cone's siblings: PR 8628's exemption-off run names this file's three
rows beside the cone's, and no open row holds them.

## What

With the census's shared-bounds exemption off (`crates/topo/src/census.rs`
`ee_collinear_lane`, the `(low, high) == (Shared, Shared)` term dropped;
a local patch, not committed), three rows of
`crates/topo/tests/a_doubled_line_does_not_revert.rs` refuse
`UnrecordedContact { EdgeEdgeOverlap }` on the keel's two edges
(witness `(2.75, 1.0, 1.0)` at the identity pose), measured on main
`35edaedac4`:

- `the_split_slit_body_is_legal_and_refuses_to_revert` (`:122`):
  `slit_body` is built by the doors (subtract, then split), but the row
  reads tier 3′ against `ContactRecords::default()`, not the body's own
  `records()`.
- `the_slit_body_reverted_unpaired_refuses_its_wedges_at_tier_3_prime`
  (`wedges_refuse`, `:469`) and
  `the_slit_body_reverted_and_recorded_refuses_its_wedges_at_the_gate`
  (`:702`): `slit_reverted` grafts the slit body through
  `topo::test_support::grafted_reverted_unrefused`, which takes a `Body`
  and drops its records, and each row first reads tier 3′ with none,
  expecting the wedges' overlap alone.

The other ten rows of the file pass with the exemption off.

## Owed (before HELDRECORDS step 3 removes the exemption)

Each row reads the records its body holds: the split row its side's
`records()`; the two reverted rows the slit's record carried across
the graft (re-keyed by the test, or by a graft helper that takes the
finished body's records), so tier 3′ refuses on the wedges' overlap
and not on a missing record. Unlike the notched cone, no fixture here
is hand-built: since PR 7481 the split records the coincident edges it
builds, so the record is expected on `slit_body`'s result and lost in
the test's reading (not checked by the filing lane: read
`slit_body(..).records()` first).
