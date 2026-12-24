---
id: an-ops-decided-contact-record-is-built-inline-beside-the-root-constructor
kind: issue
title: An op's decided contact record is built inline at several sites beside the root constructor coincidence::decided_edge_pair / decided_vertex_on_face
status: open
opened: 2026-12-08
priority: P4
cost: E
---


Filed by `heldrecords/split-records` (PR 8743), from its review (S1/S2).

## What

PR 8743 gives the record an op decides one home: `crates/topo/src/coincidence.rs`
`decided_edge_pair` and `decided_vertex_on_face`, over one private
`decided_contact`, `Contact::new` cited `Cites::decided(row)`. The split
calls them, and `boolean/records.rs`' own `decided_edge_pair` is gone.
Other sites still spell the same construction inline:

- `crates/topo/src/boolean/slit.rs` `Contact::new(body, Cell::Vertex(..), Cell::Vertex/Edge(..))`
  near :3767, :3778, :4160, :4162, and `Cited::new(Contact::of(a, b)…, Cites::decided(row))` near :5947;
- `crates/topo/src/boolean/ops.rs` near :10518 and `crates/topo/src/census.rs`
  near :21922 test `Contact::new(…, Cell::Vertex(..), Cell::Face(..))` for
  whether a vertex–face pair is a record at all (a predicate, not a
  constructor: a sibling to weigh, not necessarily one to move).

## Owed

Route each decided record an op builds through the one constructor,
adding the kinds it lacks (vertex–vertex, vertex–edge) beside the two
there; leave a pure predicate where it is if it builds no record. Each
move from `boolean/` to the root lowers that file's counts in
`scripts/gates/engine-leaves.sh`.

Re-banded P2 → P4 (2026-12-24, tracker clean-up): the sites build the same record, so this is one constructor to share.
