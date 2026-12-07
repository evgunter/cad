---
id: the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two faces of one solid against each other, and refuses SelfContactUnread (FaceFace)
status: open
opened: 2026-12-07
priority: P2
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). A face–face record inside one solid refuses `SelfContactUnread { kind: FaceFace }`. An area contact inside one shell refuses already (`TouchesItself`). A tangency along a line or at a point between two faces of one solid is what reaches this kind.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census on `embedgate/gate` saw 1 in `sweep::all` outside its sample, uncounted.
