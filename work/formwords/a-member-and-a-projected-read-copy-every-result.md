---
id: a-member-and-a-projected-read-copy-every-result
kind: issue
title: A member's results and a projected read's results copy every entry of the map they stand over
status: closed
opened: 2026-12-06
priority: P2
cost: M
refs: [a-member-views-back-pointer-clones-its-family]
branch: formwords/a-reader-stands-over-its-results
closed: 2026-12-06
pr: 8516
---


Found closing `a-member-views-back-pointer-clones-its-family`, which made
`NodeResult::Members` hold one shared `Arc<FamilyResult>` (no family is
copied any more) and left this, its larger half, for its own unit.

**What.** Two doors build a reader's results as a fresh
`BTreeMap<RecipeNodeId, NodeResult<T>>` holding a copy of every entry
of the map they stand over:

- `overlay` (`crates/editor-core/src/eval/members.rs`) builds one map
  per member of every family: every `NodeResult::Ok` is
  `value.clone()`d, a `Failed` becomes a `Poisoned`, and only the
  families its member binds are replaced. A family of N members over a
  document of K results copies N·K entries to change at most a few.
- `with_replaced` (`crates/editor-core/src/eval/wire.rs`) builds one map
  per projected operand read (`xs[i]`, a split's half), cloning every
  standing value to replace one.

A `NodeValue` clone is shallow (its logs, tables and geometry are
`Arc`s, its payload holds `Arc`'d bodies), so the cost is refcount
traffic and map allocation per entry, not geometry; it grows with the
document times the members, which is what a large family of a large
document pays.

**Why it is not done in the item that found it.** Standing a reader
over its base results without copying them means every reader takes a
layered view (the base map, plus the entries a member or a projection
replaces, plus the failed-reads-as-poisoned rule) instead of
`&BTreeMap`: the `Results<T>` alias in `wire.rs` and the ~70 signatures
that take `&Results<T>` or `&BTreeMap<RecipeNodeId, NodeResult<T>>`
across `eval/`, and `eval_family`'s `eval_member` closure.

**Done when** neither `overlay` nor `with_replaced` copies an entry it
does not replace.

## Closed (2026-12-06)

PR 8516. Every reader reads through `eval::results::Results`: a map,
or another reader's results with a few entries standing in. A member's
results (`members::Overlay`) hold the failed-as-poisoned layer once per
family and the member's own families per member; a projected read's
(`wire::with_replaced`) hold its replaced values alone over the
standing entries. Pinned by
`members::tests::a_member_reads_every_entry_it_does_not_replace_where_it_stands`
and
`wire::with_replaced_tests::a_projected_read_reads_every_entry_it_does_not_replace_where_it_stands`,
each reading every unreplaced entry as the base's own (pointer-equal).
