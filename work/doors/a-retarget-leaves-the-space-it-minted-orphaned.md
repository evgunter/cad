---
id: a-retarget-leaves-the-space-it-minted-orphaned
kind: issue
title: Re-targeting a placement out of a space the viewer minted for it leaves that space orphaned
status: open
opened: 2026-12-06
priority: P3
design: true
cost: E
---


Found by GRAPH (PR 8567, which makes every `new_space()` a recipe graph box).

`PlaceTarget::NewSpace` mints a `new_space()` for a placement inside
`retarget` (`crates/viewer/src/session.rs`, `retarget`: `run.insert(Node::Space)`).
That happens through `SessionOp::IntoOwnSpace` (`DocSession::own_space`) and
through a `SetBundle` whose target is `NewSpace` (`DocSession::set_bundle` →
`bundle_run`). When the placement is later re-targeted, for example by a mate
committed into the shelf's space, `retarget` re-points the target seat and
leaves the space it minted behind. Nothing reads that space any more.

One door already cleans this up: `DocSession::add_to_product`'s
`ProductDoor::IntoWorld` arm deletes the space the placement leaves, but only
when `minted_together(space, placement)` holds, which means the same history
step minted both (an "Add part…" insert). A space minted by an earlier
`IntoOwnSpace` or `NewSpace` bundle fails that test, and the mate path and
`set_bundle` have no cleanup at all.

Witness: `crates/viewer/tests/assembly_walk.rs` `the_exit_demo_walk`. Stage 5
unpins post_b (`common::asm::unpin`, a `SetBundle` into `NewSpace`). Stage 6
mates it into the shelf's space (`common::into_to_space`). After the reopen,
`tree_rows` holds five rows, and the fifth is that orphaned space. The test
now pins that count.

Open question for the owner: is a viewer-minted space the person never named
theirs to keep, or does it go with the re-target that empties it, as the
`IntoWorld` door already decides for a space minted with its placement?
