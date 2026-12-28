---
id: questions-that-can-turn-between-a-leaf-and-its-witness-have-no-words
kind: issue
title: Questions whose answer can turn between a leaf and its witness have no words, so the flip names an unnamed decision
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**Found** by the review of PR 11908, which words the ones on its own ground (`EndRunRead::Throughout`, the answers of
`MeetRead`).

Where a leaf's verdict leaves its witness's, the refusal names the decision that turned
(`crates/editor-core/src/resolve/mod.rs`, `FlipSubject`), in the words of `topo::decision_words`
(`crates/topo/src/boolean/mod.rs`). One with no words reads "the margin of an unnamed decision". A question
that took the place of its readings on the record has to be worded where one of them was
(`ladder_question_rows::each_question_has_the_words_its_readings_had`), and that row lists its pairs by hand.

**Questions recorded with a verdict and not worded**, by a search of the callers of the reader doors and of
`k_stats::answered`. Not looked at: which of them can turn between a leaf and its witness.

- `topo`: `OneCarrierRead::Apart`, `ChartRegionRead::Shared`, `RowRead::Asked`, `RingPlaceRead::Outline`,
  `LoopTurnRead::{Turn, Carried}`, `DepthGapRead::Toward`, `CarrierTouchRead::OffFace`,
  `FaceReadingRead::BallClear`, `FateRead::RunStands`, `PieceHeldRead::Held`, `RingPathRead::Winds`,
  `StandsOnRead::Stands`.
- `geom-brep` and `geom`: `BesideRead::Clear`, `TorusPairRead::{NoCurve, NoTubeCircle}`, `WedgeChartRead::Span`,
  `PairWindowRead::HoldsOnly`, `EdgeFacePose::Clearance`, `CarrierRead::On`, `CylinderForm::Shown`,
  `FaceEndRead::Past`, `OneNetRead::Pair`, `WithinBandRead::Within`.

**Closes when** each of them that can turn has words, and a row finds the next one without a list kept by hand.
