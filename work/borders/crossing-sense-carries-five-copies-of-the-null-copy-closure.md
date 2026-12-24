---
id: crossing-sense-carries-five-copies-of-the-null-copy-closure
kind: issue
title: The null-copy closure is walked by several readers of one reduction, and cited_whole restates WholeMemberEdges by hand
status: open
opened: 2026-10-06
priority: P3
cost: M
---

Style findings from the re-review of PR 4203, none blocking, re-read
2026-12-24.

**The null-copy closure is walked in several places.** The kernel ships raw
pairs, and each reader closes them again:
- `NullCopies::of` and `of_operand`, `null_copy_rows` and `with_copies`
  (`crates/topo/src/boolean/mod.rs`);
- `Descendants::null_copies` (`boolean/ops.rs`);
- `BooleanReduction.copies` (`crate::lineage::VertexCopies`), a directed view
  of the same pairs that refuses a non-fresh copy where it is recorded;
- `BooleanNaming.null_copies`, which the emitter reads.

One closure, built once per reduction and read by all of them, retires the
copies. `BooleanNaming.null_copies` is also set beside `edge_classes` by hand at
each construction, and a fallback's `..Default` would drop it.

**`Flush::cited_whole` (`crates/editor-core/src/names/emit_union.rs`) restates
`WholeMemberEdges::name` by hand.** A drift between the two on the `least_at`
path would pass the tests.

**A claim nothing checks:** that every null edge comes from `mev_null`, which is
what makes its two ends one point by construction.

Gone since filing: `canonical::flip_senses` (PR 5758), `plane_side_code` and
`ops::uncopied`.
