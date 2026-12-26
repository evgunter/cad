---
id: a-result-with-a-marched-edge-does-not-re-import-from-our-own-step
kind: issue
title: step-import: a boolean's result with a marched section edge is refused when it is read back from the STEP file we wrote
status: dispatched
opened: 2026-12-24
priority: P0
cost: H
branch: importgate/marched-results
---

Found by two reviews of PR 10303, and measured again on its branch at
`df89c1ca7` (2026-12-24, ε 1e-9). The reviews saw the same refusals at
that branch's merge base, so the branch did not cause them.

Each result below was made by one boolean, written by
`step_export::step_string` and read back by `step_import::import_step` in
the same process. The operands are the unit ball; a rod of radius 0.3,
either 0.1 off the ball's centre or through it; and a rod of radius 0.5
crossing the second one at a right angle.

| result | `B_SPLINE_CURVE_WITH_KNOTS` in the file | read back |
|---|---|---|
| ball ∪ off-axis rod | 4 | `#512`: "internal: a built carrier that does not reverse" |
| ball − off-axis rod | 4 | the same |
| ball ∩ off-axis rod | 4 | `#512`: "a built spline carrier whose end does not project onto it" |
| rod ∪ rod, crossing | 4 | `#593`: `Ambiguous{EdgeOnDescription}`, gap 9.9995e-9, k 10 |
| rod − rod, crossing | 4 | the same |
| rod ∩ rod, crossing | 4 | `#542`: the same reading, gap 9.9996e-9 |
| ball ∪ rod through its centre (the control) | 0 | imports |

So every result measured that has a marched edge refuses, and the one
without imports. No row holds any of them.

Each refusal has a row of its own already, found on files that others
wrote:

- `a-built-spline-edge-run-against-its-printed-one-refuses-as-an-internal-error`
  (`running_with`, `crates/step-import/src/build.rs`);
- `work/oneround/tail-turbines-edge-170-refuses-at-its-end-foot-since-the-foot-reads-its-distance.md`
  (`spline_end_param`, the same file);
- `an-edge-refusal-reports-a-distance-that-follows-the-band`, which also
  has a crossing-rods witness.

These were measured before PR 10227 (`importgate/spline-runs-back`) was merged
here. It makes a spline carrier reverse, so the first message should be gone;
what those two results answer now was not measured.

Whether each native case has its row's cause was not traced. This row is
for the round trip itself, which closing one of the three need not mend.

## Done when

The six results import and compare equal to the body that was written, or
each refuses for a stated reason, and a row in `crates/step-import/tests`
holds them.
