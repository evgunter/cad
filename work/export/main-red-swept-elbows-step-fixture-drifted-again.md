---
id: main-red-swept-elbows-step-fixture-drifted-again
kind: issue
title: main red (slow set): swept_elbow.step has drifted in the last digits again
status: closed
opened: 2026-12-26
priority: P2
cost: E
closed: 2026-12-26
---

`committed_fixtures_are_byte_golden` (`crates/step-export/tests/export.rs`)
is red on main at `8199263fc24`, run on this program's own machine:
`swept_elbow.step`, 5 `DIRECTION`s and 15 `CARTESIAN_POINT`s, each moved
in the last one to three digits of one component. The other fixtures the
corpus writes match. It was last regenerated on 2026-12-24 (`5bcb3c1d64f`
and its merge `860a1ece190`); what has moved it since was not looked for.

The test stops at its first drifted file, so while this is red it says
nothing about the files after it. Comparing the output of
`cargo run -p step-export --example export_fixtures -- <dir>` with the
fixtures does.

`kernel_sidecars::kernel_sidecar_fields_match_live_kernel` is red at the
same commit, which `work/green/main-red-the-cut-cylinder-sidecar-volume-pad-at-817f348.md`
holds.

**To close:** find the change that moved it, judge it as the earlier row
did (`main-red-swept-elbows-step-fixture-drifted-in-five-cap-directions`),
then regenerate.

## Closed (2026-12-26): PR 10790 moved it, and the new digits are kept

**What moved it.** The merge of PR 10790 (`be97e3ab4e8`): a product or a
turn of frames now takes one step to its nearest rotation. Its first parent
(`a7896e1c6a2`) writes all 18 fixtures as committed. The merge writes
`swept_elbow.step` with 20 lines moved, and main at `4570df53a4e` writes
those same bytes. The other 17 fixtures have not moved.

**Whether the digits are right.** The elbow's wall control points were
solved for in 60-digit arithmetic, from its quarter arc, its nine stations
and its knots, and both files were measured against them:

| | before | after |
|---|---|---|
| worst distance of the 36 control points from the exact ones | 1.68e-15 m | 1.68e-15 m |
| root mean square | 7.23e-16 m | 7.24e-16 m |
| end cap's normal against its reference direction, dot product | 1.0e-32 | 3.9e-34 |

No point moves by more than 1.1e-16 m. The points are as near as they were,
and the cap's axes are nearer square, which is what the step is for.
