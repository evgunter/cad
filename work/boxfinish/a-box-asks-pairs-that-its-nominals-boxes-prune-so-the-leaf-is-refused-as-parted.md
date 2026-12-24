---
id: a-box-asks-pairs-that-its-nominals-boxes-prune-so-the-leaf-is-refused-as-parted
kind: issue
title: A box asks pairs that its nominal's bounding boxes prune, so the two records part and the leaf is refused at once, though both answer rightly
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by the certification draws (`probe/leaf-draws` on
`boxfinish/probe-section-line-leaf-draws` at 622e7de6d9, never merge): 1,600
random splits, unions and subtracts of prisms over a box, judged by the
drive's own rule. On main d87b462692, eps 1e-9, 1,355 succeed over the box
and 1,282 of those certify. This row is 23 of the other 73. A draw is named
`<seed> #<index>`.

**What happens.** A query hands on the pairs whose bounding boxes meet. Over
a parameter box the bounding boxes are wider, so it hands on pairs that the
nominal's prune. Each extra pair is decided, and decided rightly, but its
decisions are on the box's record and not on the nominal's. The records part
with nothing open, and the drive refuses such a leaf at once
(`classify_replay`, `crates/editor-core/src/drive.rs`). A smaller box might
prune the pair, and is not tried.

**By the query that first hands on another candidate:**

| query | draws | the first decisions that differ |
|---|---|---|
| `census_collinear_edges` (`census.rs`) | 11 | `EdgesParallel` (9), `CarrierTouchRead::EdgeClear` against `SpanRead::EndChord` (2) |
| `bool_glue_pairs` (`boolean/glue.rs`) | 5 | `PlaneEqRead::Parallel` |
| `bool_reduce_edge_faces` (`boolean/reduce.rs`) | 2 | `SpanRead::EndSide`, `ReduceRead::VertexFaceSide` |
| none: the marks agree | 5 | `EdgeClear` against `VertexFaceSide` |

**Measured and inferred.** The marks were read on 12 draws. The rest are
placed by the decisions that differ, which are the same. In the last line
both draws read have the same marks and one more `EdgeClear` over the box,
so what steers is a filter that writes no mark: inferred to be
`edge_clear_of_ball`'s own box test (`boolean/carrier_touch.rs`), which
`work/doctail/hand-written-box-filters-steer-the-first-turn-unmarked.md`
lists.

**Pose, the narrowest box: 4 #17.** A union, the first prism turned about z by
+-7e-5: 348 marks at the nominal and 350 over the box, first at
`census_collinear_edges`, where the box hands on one more edge.

**What may cure it**, not weighed: the drive reads a parting at a query's
candidates as a cue to divide and not as a refusal, or the pairs that a
query's own reader answers "apart" leave no decision on the record.

**Done** when 4 #17 certifies, or its leaf is divided and its parts certify.
