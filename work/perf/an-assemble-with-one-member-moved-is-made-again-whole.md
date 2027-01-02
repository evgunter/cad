---
id: an-assemble-with-one-member-moved-is-made-again-whole
kind: issue
title: An Assemble whose one member moved is grafted and censused again whole: 0.22 s beside the tour's die
status: open
opened: 2026-12-28
priority: P2
cost: H
refs: [a-placement-trial-re-assembles-the-product-on-the-window-thread]
---


## Finding

Beside the tour's composed die (the corpus `die_composed_tour.pncad`) with two
tubes placed into the world, a scratch run over the document's kept results,
in which one tube's bundle changed, recomputes two nodes of 38: the tube's
placement, and the world's `Assemble`, which takes 223 of the run's 227 ms
(release build; traced node by node with a telling `RunWatch`, the measurement
at commit 929c9fa0bc87, `crates/viewer/src/session/lag.rs`). Every other
member of the `Assemble` (the die's copy among them) is unchanged, yet the
node grafts every member again and runs its census between every arrival
(`crates/editor-core/src/eval/wire.rs`, the `Node::Assemble` arm, into
`wire/distribute.rs`'s `assembled` and `topo::record_at_rest`). How the 223 ms
splits between the graft and the census was not measured.

Who pays it: the placement editor's door (each press of a placement draft, and
the offer of one mate for two refused) on the window's thread, and the landing
run after it (0.53 s with no trial before it, 0.31 s after one)
(`work/ux/a-placement-trial-re-assembles-the-product-on-the-window-thread.md`).

## Fix

Make again only what a moved member changes: keep the graft of the members
that did not move, and decide again only the census pairs with the moved one.
Measure the split first.
