---
id: a-booleans-own-searches-ask-pairs-over-a-box-that-the-nominal-prunes-so-the-leaf-is-refused
kind: issue
title: A boolean's own searches ask pairs over a box that the nominal's bounding boxes prune, so the records part and the leaf is refused at once, though both answer rightly
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10503
priority: P1
cost: M
refs: [10267, the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door]
parent: the-booleans-pair-walk-leaves-its-route-on-the-record-so-a-decided-leaf-parts
branch: attempts/pair-walk
---

Found by the certification draws (`probe/leaf-draws` on
`boxfinish/probe-section-line-leaf-draws` at 622e7de6d9, never merge): 1,600
random splits, unions and subtracts of prisms over a box, judged by the
drive's own rule. On main d87b462692, eps 1e-9, 1,355 succeed over the box
and 1,282 of those certify. This row is 14 of the other 73. A draw is named
`<seed> #<index>`.

**What happens.** A search asks the pairs whose bounding boxes meet. Over a
parameter box the bounding boxes are wider, so it asks pairs that the
nominal's prune. Each extra pair is decided, and decided rightly, but its
decisions are on the box's record and not on the nominal's. The records part
with nothing open, and the drive refuses such a leaf at once
(`classify_replay`, `crates/editor-core/src/drive.rs`). A smaller box might
prune the pair, and is not tried.

PR 10267 cures this where the search is a validation's: a pair read apart
leaves no record. With it, 9 draws more certify and none is lost, all nine
from the census's `census_collinear_edges`. These 14 stay, and their searches
steer what the boolean builds:

| search | draws | the first decisions that differ, box against nominal |
|---|---|---|
| `edge_clear_of_ball`'s box test (`crates/topo/src/boolean/carrier_touch.rs`), which writes no mark | 7: 1 #63, 1 #196, 1 #246, 2 #187, 2 #218, 2 #328, 4 #343 | `CarrierTouchRead::EdgeClear` against `ReduceRead::VertexFaceSide` (5) or `SpanRead::EndChord` (2) |
| `bool_glue_pairs` (`crates/topo/src/boolean/glue.rs`) | 5: 1 #18, 2 #48, 3 #147, 3 #356, 4 #221 | `PlaneEqRead::Parallel` against `ReduceRead::VertexFaceSide` (4) or another pair's `Parallel` (1) |
| `bool_reduce_edge_faces` (`crates/topo/src/boolean/reduce.rs`) | 2: 1 #131, 2 #195 | `SpanRead::EndSide`, `ReduceRead::VertexFaceSide`, each against another face's |

**Measured and inferred.** For `bool_reduce_edge_faces` both draws' query
marks were read, and for `bool_glue_pairs` two draws' (3 #147, 3 #356): the
box's query hands on a candidate that the nominal's does not. The other three
are placed by the same decisions. `edge_clear_of_ball` is inferred: in 1 #246
and 2 #328 all marks agree, and the box has an `EdgeClear` the nominal has
not, which is what that function decides behind an unmarked box test
(`work/doctail/hand-written-box-filters-steer-the-first-turn-unmarked.md`).

**Pose, the narrowest box: 1 #246.** A subtract, the first prism turned about
z by +-1.4e-4: `EdgeClear` reads 0.0034 to 0.027 over the box, and is not
asked at the nominal.

**What may cure it**, not weighed: the same rule as PR 10267's, where a pair
read apart steers nothing the boolean builds; or the drive divides a leaf
that parts at a search's candidates, and does not refuse it.

**Done** when 1 #246, 3 #147 and 1 #131 certify, or their leaves are divided
and the parts certify.

- 2026-12-24 — claimed from BOXFINISH: it is the ground of `the-booleans-pair-walk-leaves-its-route-on-the-record-so-a-decided-leaf-parts`, whose lane closes both. (ATTEMPTS orchestrator)
