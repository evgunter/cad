---
id: the-face-pair-doors-reading-is-declared-in-the-boolean-engine-while-the-merge-takes-its-verdict
kind: issue
title: The face-pair door's reading (SameCarrier, PairVerdict, carrier_pair_decided, PairUnread) is declared in the boolean engine, while the coplanar merge at the crate root takes its verdict
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Found by TOPO's lane `topo/merge-face-pair-door` (PR 8935), whose
merge now proposes a run only on the face-pair door's aligned verdict
(`work/topo/the-merge-reads-two-planes-beside-the-face-pair-door-and-acts-on-a-bare-relation.md`).

## What

`crates/topo/src/boolean/carrier_pair.rs` and `carrier_pair/verdict.rs`
declare the one face-pair reading: `carrier_pair_decided`,
`seated_pair_decided`, `PairVerdict`, `SameCarrier`, `PairUnread`,
`pair_extent`. Readers at the crate root take it through the engine:
the coplanar merge (`merge_faces.rs`, `Continuation`, `pair_continues`),
and the census (`census.rs`, `carrier_pair_relation`). `[topo.homes]` (crates/topo/README.md)
says what a root reader needs belongs at the root or below, and
`scripts/gates/engine-leaves.sh` pins `merge_faces.rs`'s
`names-boolean` sites, raised from 23 to 28 by PR 8935 on this row's
citation.

## What has to stay in the engine

The glue's use of the verdict is the engine's own: `SameCarrier::used_on`
returns a `CarrierUse` (pub in `crate::boolean` only, by ONEROUND's
design: no code outside the Boolean engine acts on a use), and the
reading over the faces a glue moves (`Over::Moved`, `glue_extent`) takes
the engine's `Operand`. So the move splits the module: the reading and
its verdict types go to the root (or `geom-brep`, for what takes no
body), and the use, `OneCarrierGlue` and the moved-faces extent stay in
`boolean/`, reaching the verdict through an accessor that leaves its
fields private.

## Done when

`merge_faces.rs`'s `names-boolean` pin falls back below 23, and no
`// engine-leaves` marker citing this row is left in `census.rs` (PR
9767 cited 15 of the census's sites to it, raising its pin from 184,
for the census's door reading: `door_one`, the `Two` re-read through
`carrier_pair_faces_parted`, `FacesParted`, `UnpartedReading` and
`PairUnread`). No new `pub(crate)` in the engine, and the
`compile_fail` doctests on `SameCarrier` still hold.
