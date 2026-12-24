---
id: a-pair-of-skew-lines-that-never-meet-reads-pose-parallel
kind: issue
title: Two perpendicular skew lines that never meet read Pose::Parallel
status: closed
opened: 2026-12-18
closed: 2026-12-24
priority: P3
cost: E
---


(ONEROUND orchestrator) Found by PR 9015's delta read (`review/PR-9015/delta-report.md` NOTE 3 on `oneround/review-line-foot-f7cf7d36` @ `4c6d5c12ae`), on main and not in that unit's diff.

Two lines at a sine of 1 (perpendicular skew lines), 100ε to 1e5ε apart, answer `Pose::Parallel` from `curve_pair::pose` (540 readings per ε in the reviewer's battery), where an earlier tree answered a candidate. "No point meets" is true of them; "parallel" is not. It arrived with main's clear-screen route: `crates/geom-brep/src/curve_pair/meet_rows.rs:1255` (`two_lines_read_whole_or_in_pieces_meet_alike`) shows `Pose::Parallel` is what a decided-positive parallel margin answers, so the arm's name says how the miss was decided, not what the pair is.

The question for CPAIR: is the verdict a miss that the name misreports (rename the arm, or split it into a parallel miss and a clear miss), or does a perpendicular pair reach the parallel margin's test when it should not? Confidence from the reviewer: sure it is on main, unsure it is a defect.

## Closed (2026-12-24, PR 10567)

It was the name that misreported. The parallel margin holds apart any pair
whose offset outruns its tilt, whatever the angle, and `meet` read
`Pose::Parallel` and `Pose::Apart` alike. `Pose::Parallel` is gone: such a
pair is `Pose::Apart`.
