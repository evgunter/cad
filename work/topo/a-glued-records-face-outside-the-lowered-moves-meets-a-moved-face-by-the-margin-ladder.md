---
id: a-glued-records-face-outside-the-lowered-moves-meets-a-moved-face-by-the-margin-ladder
kind: issue
title: Since the Boolean's glue no longer acts before its merge, a face wearing a glued record outside the lowered moves meets a moved face by the merge's margin ladder, not by the class
status: open
opened: 2026-12-10
priority: P2
cost: M
refs: [one-operation-compounds-its-acts-class-reads]
---

Filed from PR 8925's review (TOPO op-lineage lane). Not built: no scene reaches it yet.

Before PR 8925 the Boolean's glue acted first. A result face wearing the glued record but outside the lowered moves then wore the same record as the moved faces, and the merge continued across their shared edge by key. Since PR 8925 the merge reads the glue's classes before anything acts (`merge_coplanar_faces_staged`, `crates/topo/src/merge_faces.rs`, the `glued_at` match). Two faces of one glued class continue by the class's facing. Any other adjacent pair, including a face outside the moves that wears a glued record, beside a moved face of the other operand, is decided by `faces_continue`, the margin ladder.

The moved closure (`one_record::moved_closure`) takes in every face joined to a decided face across an edge where both wear one record. So the case needs a result face that wears the glued record, is not joined that way to the lowered faces, and still meets a moved face of the other side. A divided face whose pieces the lowering reaches only in part might do it. Where the ladder reads that pair in band, the merge refuses where the earlier order merged by key.

What would settle it: build such a scene, or show the lowering reaches every face of a glued record that meets a moved face, for example with a debug check in `GluedClasses::of_result` that every result face adjacent to a moved face and wearing a glued record is itself in the moves.
