---
id: the-containment-move-leaves-two-names-in-boolean
kind: issue
title: After the containment component left boolean/ for the crate root, boolean still hosts a structural reading the component reads (edge_join::is_conventional_vertex) and a namesake of one of its items (records::landings beside region::landings)
status: closed
opened: 2026-11-10
closed: 2026-12-24
priority: P3
cost: E
---


Found by step 2 of
`work/onecopy/the-census-sort-of-a-boolean-refusal-has-no-legal-home-under-topo-homes.md`
(`onecopy/contain-component`). That step moves the containment component
(`contain`, `region`, the region arms, `solid_contain`, `rim_wedge`,
`surface_group`) from `boolean/` to the crate root.

## What

- **`edge_join::is_conventional_vertex`** (`crates/topo/src/boolean/edge_join.rs:322`)
  is a structural reading of a body: a vertex whose only edge is one
  closed edge at both its ends. It names no boolean state.
  `solid_contain/curved_edges.rs` reads it, which was an engine-internal
  read before the move and is now a root file naming the engine. That is
  the one cited `names-boolean` site in
  `scripts/gates/engine-leaves.counts` for that file. `census.rs` and
  `census/curved.rs` read it too, inside their own pins.
- **`records::landings`** (`crates/topo/src/boolean/records.rs:747`), the
  carry's landings of a record's cells, shares its name with
  `region::landings` (`crates/topo/src/region.rs:299`), a path's
  crossings of a face's boundary. With `region` at the root the name is
  declared under an engine and outside it, so `engine-leaves` reads it as
  ambiguous. Its `ambiguous landings` line cites this row.

## The fix

Move `is_conventional_vertex` to the crate root, beside the vertex
readings that take a body. Rename one of the two `landings`, for what
each reads (the record's cell landings, the path's boundary landings), so
neither is a namesake. Both lines in the counts file fall with it.

## 2026-11-25 — `landings` no longer crate-visible (HELDRECORDS PR 7745)

`heldrecords/removed-members` made `records::landings` private to the
boolean engine (`pub(in crate::boolean)`): its callers are `records.rs`
and `ops.rs` alone. `engine-leaves` no longer reads it as a namesake of
`region::landings`, and the `ambiguous landings` line is gone from the
counts file. `is_conventional_vertex` remains.

## Closed (2026-12-24, tracker clean-up): merged into `the-census-sort-of-a-boolean-refusal-has-no-legal-home-under-topo-homes`

One of its two names is left, and it is one more reading of a body on the survivor's list.
