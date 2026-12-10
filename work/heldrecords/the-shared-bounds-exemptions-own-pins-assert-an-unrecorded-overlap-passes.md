---
id: the-shared-bounds-exemptions-own-pins-assert-an-unrecorded-overlap-passes
kind: issue
title: Six rows pin the census's shared-bounds exemption, asserting a line overlap passes tier 3′ without its edge–edge record
status: closed
opened: 2026-12-07
priority: P1
cost: E
refs: [the-booleans-straight-slit-and-pinch-lanes-record-no-edge-edge-pair]
closed: 2026-12-07
---

Found by the `heldrecords/doubled-line` lane (PR 8679), running topo,
sweep and editor-core's `ci` profile with the census's shared-bounds
exemption off (`crates/topo/src/census.rs` `ee_collinear_lane`, the
`(low, high) == (Shared, Shared) ||` term dropped; scratch branch
`heldrecords/doubled-line-exemption-off`, probe run 47758959431).
The closed row `the-booleans-straight-slit-and-pinch-lanes-record-no-edge-edge-pair`
named these and left them to HELDRECORDS step 3; no open row held them.

## What

Each row asserts, on purpose, that a line overlap between two edges
sharing both bounds passes tier 3′ without its edge–edge record. With
the exemption off each refuses `UnrecordedContact { EdgeEdgeOverlap }`:

- `crates/topo/src/census.rs` `tests::a_tip_copy_on_its_own_bit_equal_point_is_an_unrecorded_contact`
  (:19723, "copies on one point are structural sharing"): the notched
  block's split half against no records, though the half holds the
  tip's record (`[34v3, 43v3] cites [Decided(2)]`);
- `crates/topo/tests/m3_pr6_tier3prime.rs` `tangent_edge_promoted`
  (:98, overlap `10v1`/`16v1` at `(1.0, 0.5, 1.0)`);
- `crates/topo/tests/union_flush_onto_edge_contact.rs`
  `a_pinch_without_its_edge_edge_row_reads_its_shared_ends` (:399);
- `crates/sweep/tests/common/touch_union.rs` (:262), through
  `review_4704_flush_round_oracle::a_same_side_tangent_touch_answers_every_op`,
  `verbs_cylcyl_r1_review_probes::externally_tangent_walls_touch_at_every_op`
  and `wedge_end_doors::two_discs_kissing_externally_touch_at_every_op`.

The touch_union message cites the shared-ends reading as ratified on
PR 4793 ("the records are the lint's evidence, not the census's"),
where `crates/topo/README.md`'s tier 3′ text says the census infers no
record from shared bounds.

Not measured: `interval::tier3prime_interval` (the closed row names it
beside `tangent_edge_promoted`; the probe ran default features), and
the slow set.

## Owed

The two texts reconciled with Ev before the exemption comes out; then
each pin inverts (the overlap refuses unrecorded, passes recorded) in
the PR that drops the exemption.

## 2026-12-07 — not a design question (HELDRECORDS orchestrator)

Ev has ruled on this: on PR 5967 (decision 3, recorded in `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`), "`census.rs` `ee_collinear_lane`'s shared-bounds exemption retires, once the split and the Boolean's pinch and slit lanes emit those records". A pin that asserts the exemption's behaviour therefore goes with it. In HELDRECORDS step 3, each of these six rows is re-pinned to what holds with the exemption out: refusing typed, or reading the record where the body holds one. PR 4793's reasoning was superseded by that ruling. `design: true` is removed.

## 2026-12-07 — closed by PR 8721 (`heldrecords/exemption-out`)

The exemption is out, and the six pins invert. The census row reads
the half's records. `tangent_edge_promoted` (and
`interval::tier3prime_interval`) asserts through `assert_keyed` that,
withheld, each edge–edge row's overlap refuses unrecorded and nothing
else does. `a_pinch_without_its_edge_edge_row_refuses_unrecorded` and
`touch_union`'s stripped records refuse exactly the union's
`EdgeEdgeOverlap`. The PR 4793 messages now cite Ev's PR 5967
decision 3 as superseding the shared-ends reading. PR 4793's vertex
sentence stands, and so do the vertex-kiss messages.
