---
id: kept-readings-of-a-body-are-known-by-the-cell
kind: issue
title: What a finished body and a certificate keep is known in the count by the cell that holds it and not by its content
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [11000]
---

`docs/DESIGN.md` `[failure]` has a kept result charged once in a question, known by its content.
The count (`geom_core::work`) does that for the memos and for what curves and surfaces keep. Five
readings that can outlive an operation are known by the cell or the derivation that made them:

- a finished body's face boxes, `HeldBoxes` in `crates/topo/src/face_boxes.rs`, and the ring
  boxes in them, `FaceBoxes::ringed`;
- an edge's certificate, `Proof::recorded` in `crates/geom-brep/src/locus_certificate.rs`, and a
  pcurve row's (`run_replayable` in `crates/geom-brep/src/pcurve_cache.rs`);
- a `⊔`'s gate, `Gated::run` in `crates/topo/src/finish.rs`;
- the extent of a cover's meet or hull, `Operands::extent` in `crates/geom/src/cover.rs`, whose
  covers a finished body's boxes hold.

Each is charged, once in a question, at what it costs from nothing. What is wrong is only which
two are one: a question that reads two equal bodies pays twice where they were built apart, and
once where the evaluator shared one. So its count can turn on what was kept before. By reading;
no such question has been measured.

**Done when** each is known by its content, or it is shown that no question reads two equal ones,
before the count refuses anything. A certificate's support is its content already.
