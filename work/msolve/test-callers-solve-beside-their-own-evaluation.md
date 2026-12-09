---
id: test-callers-solve-beside-their-own-evaluation
kind: issue
title: Test callers solve a document beside the evaluation they already ran, and no Python or edit-door caller can read the solve off one
status: open
opened: 2026-12-09
priority: P3
cost: D
---


## Finding

Disclosed by the `msolve6-part-reach-double-evaluation` sweep (branch
`msolve/solve-off-the-evaluation`), which read the solve off the
caller's own evaluation at every non-test site (`demos/tour/src/assembly.rs`)
and left three residues outside its fence.

`solve_document(doc, opts, cancel, tol)` is a whole nominal `evaluate`
followed by `SolvedPoses::of(doc, &evaluation)`
(`crates/editor-core/src/eval/mod.rs`, `solve_document_at`). A caller
that also evaluates the same document under the same options pays the
evaluation twice. Cost, not a defect: both evaluations answer the same
bits.

### 1. Rust test callers (cost: suite time)

About 50 test sites solve through `fixture::solve`
(`crates/editor-core/tests/fixture/mod.rs`), the viewer's
`common::solve` (`crates/viewer/tests/common/mod.rs`) or
`solve_document` directly, beside an evaluation of the same document
under the same options in the same fn. Read-only classification
(per-site; each wants checking before conversion, line numbers as of
`8e00108378`):

- editor-core: `asm_r2a_mate_solve.rs` (271, 824, 1259),
  `asm_r2b_assembly.rs` (831; 1543 and 1590 through the file's local
  `pinned_where_solved`), `docm2_part.rs` 285 (primed by a prior run),
  `intent_s3_d_placements.rs` (219, 299, 318: the evaluation is thrown
  away inside `vertices`), `mate1_member_vocab.rs` 289,
  `mate1_r1_probes.rs` 206, `mate1r2_probes.rs` 337,
  `msolve1_transform_aware.rs` (`assert_green_and_seated`; 586, 687,
  825, 931, 990, 1344), `msolve2_member_chain.rs` (`assert_placed`;
  538), `msolve3_placer_refused.rs` 250 (inside `mated_refusal_of`),
  `msolve4_mate_memo.rs` (307, 364, 404, 424, 431: primed evaluations,
  which the tests may mean to keep apart), `msolve5_operand_refusals.rs`
  (`solve_fault_free`), `msolve6_part_extent.rs` (227, 926),
  `msolve8_levered_clash.rs` 165, `msolve9_from_face.rs` (268, 294,
  716), `msolve13_read_at_operand.rs` (`assert_placed`,
  `seated_through`), `p2_face.rs` (538, `origin_of`),
  `p2_gauge_offsets_and_spaces.rs` 416, `p2_gauge_poses_and_doors.rs`
  316, `p2_gauges.rs` (429, 820, 1098), `place_mate_frame_offset.rs`
  (`assert_placed`).
- pncad: `crates/pncad/tests/all.rs` `asm_r2a_child_mated_probe`
  (solve, then `asm2a_eval` under the same workspace).
- viewer: sites that take `let (doc, _) = session.landed_pair()` and
  solve `doc` under `session.eval_options()`, discarding the landed
  evaluation the session already holds — `bundle_editor.rs` (311,
  `turn_of`), `placement_editor.rs` (527, 855, 1131, 1189, 1294, 1474),
  `review_bundle_r1.rs` `pose`, `review_recheck_6300.rs` `rotation`,
  `review_gui4_r2.rs` 112, `story_assembly.rs` (783, 871),
  `product_door.rs` 85 (if the landed doc is the committed one there).
  These pay one evaluation in the test, not two in the kernel, but the
  landed one answers already.

The conversion is `SolvedPoses::of(doc, &ev)` at each; check tol
(`fixture::run` is `Tol::witness()`), priors and mutations between
before each one.

### 2. Python has no door from an evaluation to its poses

`crates/pncad-py/src/py/mate.rs` `solve_document` evaluates once and
keeps the evaluation inside the returned `SolvedPoses`, but neither
`SolvedPoses` nor `Evaluation` (`crates/pncad-py/pncad.pyi`) lets a
Python caller that already ran `evaluate(doc, resolver=)` read the
poses off it, or reuse the solve's evaluation. Four test sites pay
twice (`test_assembly_author.py` 365, `test_face_frame.py` 669 and
713, `test_world_pins.py` 115); a user script shaped the same way
does too. A fix is new API (an `Evaluation`-taking reading, or
`SolvedPoses.evaluation`), so it was out of the sweep's fence.

### 3. The edit door's trial solve

`crates/editor-core/src/edit.rs`, `rebundle_by_geometry`: solves
`tried.doc` (the gesture applied) for its `fault(placement)`, and in
the branch where `take(raw, tried)` keeps that document the caller's
next evaluation of the accepted document evaluates it again. The
door holds no evaluation of `tried.doc` to read from and returns
none, so sharing it is new API on `Recorded`.
