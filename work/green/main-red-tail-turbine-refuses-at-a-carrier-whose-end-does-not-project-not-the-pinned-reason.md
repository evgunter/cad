---
id: main-red-tail-turbine-refuses-at-a-carrier-whose-end-does-not-project-not-the-pinned-reason
kind: issue
title: Main red: TAIL_TURBINE at the file ε refuses at entity #170's unprojected spline end, not the tier gate's pinned section-end reason
status: open
opened: 2026-12-19
---


`tier_gate::every_corpus_import_passes_the_shared_gate`
(`crates/step-import/tests/tier_gate.rs:1283`) is red on main at
`289bf39827`, run by hand with `--run-ignored all`. The PR 9031
merge-head slow set (CI run 50517036575, job 155874200082) shows the
same red. The cell `(TAIL_TURBINE, 1e-9 | 1e-12, "file",
Refused(TAIL_TURBINE_SECTION_ENDS))` (`tier_gate.rs:225-241`, message at
`:397`) wants "edge #217: a built spline carrier whose end reads at or
before its start". The file now refuses earlier: "step import: entity
#170: a built spline carrier whose end does not project onto it".

The reason moved before the import reached the section edge that
`a-marched-section-edge-across-its-loops-start-refuses-at-import`
holds. The commit that moved it is not bisected; the last commits to
touch `tier_gate.rs` on main are `9101b11d56`, `282c5fa2d1`
(embedsmooth) and `ed0abb8937`. The fix is either to re-pin the cell to
the new reason, if the earlier refusal is right, or to undo the move.
