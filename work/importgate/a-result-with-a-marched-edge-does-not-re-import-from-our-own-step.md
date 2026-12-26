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

## Measured again (2026-12-26, `importgate/marched-results`)

118 results of one or two Booleans (balls, rods at several angles and offsets,
cones, tori, slots, second bores, tubes, chamfered shafts), on main at
`2fbbdaef7aa` and on the branch, at ε 1e-9 and 1e-6:

| | main, 1e-9 | branch, 1e-9 | main, 1e-6 | branch, 1e-6 |
|---|---|---|---|---|
| comes back with its counts, face kinds and volume | 73 | 77 | 66 | 69 |
| comes back, its volume outside the two pads | 0 | 0 | 2 | 2 |
| refuses at import | 9 | 5 | 28 | 25 |
| the Boolean or the export refuses first | 36 | 36 | 22 | 22 |

The two volumes are of two crossing cones, united and subtracted: they part by
4.7e-10 m³ where the pads are 9.1e-13. A pad is of the body as stored, and the two
bodies hold two marches of one edge, each within ε of it, so ε moves the volume by
more than that.

**The six results.** The ball's three come back at both, before this branch.
The crossing rods' three come back or refuse by two other rows: at 1e-9 the
Boolean refuses them
(`work/attempts/two-round-rods-that-cross-refuse-at-some-radii-since-a-ladder-answers-only-where-it-agrees.md`), and at
1e-6 import refuses the union and the subtraction
(`an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands`).

**Mended here: a cross hole that clips a shaft's chamfer.** Our writer states a
marched section whole, past the edge's vertices, and import read every spline
edge over its carrier's whole knot domain. It reads the edge's part off its
vertices now (`geometry::spline_trim`), and refuses where they place none.
Four chamfered shafts come back that did not at 1e-9, and all four at 1.37e-12;
three of the four at 1e-6, where the fourth meets the P0 row below.

**What still refuses at import**, each with a row:

- `an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands` (P0),
  the commonest, at 1e-6;
- `rods-of-nearly-one-radius-crossing-do-not-re-import-from-our-own-step`;
- `a-rod-cut-by-a-rod-of-its-own-radius-does-not-re-import-its-pieces-touch-at-points`.

## Done when

The six results import and compare equal to the body that was written, or
each refuses for a stated reason, and a row in `crates/step-import/tests`
holds them.
