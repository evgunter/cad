---
id: the-census-holds-its-face-pairs-in-both-orders
kind: issue
title: the census holds five sets of face pairs in both orders, each mirrored by hand
status: open
opened: 2026-12-23
priority: P4
cost: E
---

Filed by PR 10154's fix pass, from its review (S5).

`crates/topo/src/census.rs` keeps sets of unordered face pairs as
`BTreeSet<(FaceKey, FaceKey)>`, and each writer puts both orders in by
hand so that a reader may ask in either:

- `Declared::faces` and `Declared::confirmed` (`:1306` inserts the two);
- `FacePairs::apart` (`:8391`, `:8405`);
- arm 1's `decided` and the pairs of `decided_meetings` (`:12476`,
  `:12326`).

A writer that forgot one order would make a reader's answer depend on
which face it names first, and no type says otherwise. Nothing is known
to be wrong today.

**What a fix is.** One type for an unordered pair of faces, which sorts
its two keys where it is made, held by all five sets. Readers that walk
`Declared::faces` with `a < b` to see each pair once lose that filter.
