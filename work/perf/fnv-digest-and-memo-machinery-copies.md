---
id: fnv-digest-and-memo-machinery-copies
kind: issue
title: the FNV-1a digest, the goldens' mesh digest and the picture-counter memo machinery exist in many copies
status: open
opened: 2026-09-12
priority: P4
cost: M
---


## The residue

Three things are spelled more than once, each copy correct and none
shared. PERF-5 added the last copies and cites this item from both
memo types rather than consolidating in a perf unit.

**The FNV-1a offset basis `0xcbf29ce484222325` (with the prime),
hand-rolled at each site:** `crates/editor-core/src/eval/memo.rs:59`
(the content key), `crates/editor-core/src/stackup.rs:794`,
`crates/mesh/src/memo.rs:82` (the patch digest),
`crates/topo/src/seqgen.rs:1684`, `crates/test-utils/src/fuzz.rs:242`,
and in tests `crates/mesh/tests/d9_mesh_goldens.rs:102`,
`mesh10r1_digest.rs:35,82`, `mesh10r2_digest.rs:19`, `r1_probe_hash.rs:35`,
`r2_bytes.rs:61`, `review_m2_pr6_determinism.rs:22`, `probe_review.rs:237`,
`patch_memo.rs:47`, `crates/viewer/tests/index_memo.rs:62`,
`crates/editor-core/tests/fixture/digest.rs`, `asm2b_multisolid.rs:382`,
`perf2_name_keying_differential.rs:62`, `crates/sweep/tests/blend4_r1_probes.rs:289`,
`crates/step-import/tests/inst_review_probes.rs:330`,
`crates/stl/tests/export.rs:13`.

**The goldens' whole-`Mesh` digest** (positions by bits, patches by
face key and triangles, boundaries by edge key, ids and vertex keys):
`d9_mesh_goldens.rs:101`, `patch_memo.rs:45`, `index_memo.rs:66`, and
the reviewer's probe files derive from it. One `mesh::validate`-side
`digest(&Mesh) -> u128` (or a `test-utils` helper taking the goldens'
form) would make "the goldens' way" one function rather than a phrase.

**The picture counter machinery** — a `picture` stamp, an `open`
that zeroes counters on the first use after a close, `end_picture`
retaining stamped entries, a `keep` that re-stamps without a lookup —
is written three times: `mesh::PatchMemo` (`crates/mesh/src/memo.rs`),
`editor_core::PickMemo`'s node level
(`crates/editor-core/src/resolve/pick.rs`, `PickEntry.picture`,
`open`, `end_picture`'s `nodes.retain`), and — added by PERF-9, one
unit after this item named the pair — the same memo's table level
(`TableEntry.picture`; `PickMemo::table` is the hit/miss half,
`keep_tables` the `keep`, `end_picture`'s `tables.retain` the
eviction; PERF-10 renamed that level from `tree` to `table` and
re-keyed it, leaving the machinery it copies untouched). The third copy shares the node level's `picture` and
`closed` fields but repeats the entry shape, the hit/miss counters
and the three verbs. A generic `Generational<K, V>` in one crate all
three depend on (`geom-core` is the only common ancestor with no
persistence) would hold it once.

`pick.rs` now holds three separable things in ~1200 lines — the
hit-test service (`pick_face`, `ray_triangle`, the target/hit types),
the geometric index (`MeshPick`, `PickPatch`, the merged candidate
walk) and a three-level generational memo (`PickMemo`) — and that is
the shape a `Generational<K, V>` would fold: the memo's own text
shrinks to its keys and its levels, and the file to the first two.

## What a fix is

One consolidation unit, no behaviour change: a `test-utils` FNV/digest
helper for the tests, a `pub` digest beside `mesh::validate` for the
two production consumers that hash meshes, and the generational map
lifted out of the two memos. Not scheduled by PERF; filed so the
copies are named where the next one would otherwise be added.

## Re-read (2026-12-24)

- In `src/` the FNV-1a constants stand in `editor-core/src/eval/memo.rs`,
  `mesh/src/memo.rs`, `geom-core/src/sym.rs` (`Hash128`, whose doc argues
  that it is deliberately not shared), `topo/src/seqgen.rs` (a test) and
  `test-utils/src/fuzz.rs`. `stackup.rs` holds none now. The rest, about
  thirty, are in test files.
- The picture-counter machinery is still spelled in `mesh/src/memo.rs` and
  twice in `editor-core/src/resolve/pick.rs`.
- **Re-banded P1 to P4.** Each copy is correct, none is a stored format that
  another change builds on, and folding them later costs what it costs now: a
  code improvement that is not architectural.

## Merged from `mesh-tests-carry-eight-private-fnv-digests` (2026-12-24, tracker clean-up)

On `crates/mesh/tests`' eight copies:

- They fold different things (positions; positions and triangles; boundaries and keys), so their constants are not interchangeable. The shared digest names what it folds, and a constant that moves with the fold is re-pinned in the same change.
- Two of them assert nothing: `r1_probe_hash.rs` prints its digests, and `r2_bytes.rs` asserts only how many lines it printed. Each gets a pinned digest or goes.

The digest helper for tests can land without the memo half.
