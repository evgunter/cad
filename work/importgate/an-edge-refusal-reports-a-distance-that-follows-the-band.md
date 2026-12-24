---
id: an-edge-refusal-reports-a-distance-that-follows-the-band
kind: issue
title: step-import: an edge refuses as in band at every ε_in it is told to try, because the distance it reports follows the band
status: closed
opened: 2026-12-23
priority: P2
cost: M
closed: 2026-12-23
pr: 10265
branch: importgate/curved-rings
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

- `partcad/partcad` @ `803b9f7166f8`, `examples/feature_import/AeroAssembly_assy_example/AeroFrame_Cap.step` (Open CASCADE 7.7; Apache-2.0; sha256 `316c48440d43`)

Edge `#923` refuses `Reading::EdgeOnDescription` at 1.9999993598578125e-7 m
for a declared ε_in of 2e-8 m, and just under ten times ε_in again at
1e-9, 1e-8, 1e-7 and 1e-5. Ten times is the top of the band, so the number
is probably the band's own edge and not a gap that was measured, and
"import with a larger ε_in" never helps. The cause was not traced in the
code. Open CASCADE reads the file as one solid of 101 faces.

The advice does work where the gap is real: NIST's `motor_flange.stp`
(3.8e-9 m) imports at that ε_in with Open CASCADE's volume.

A native witness (CANAL's survey, 2026-12-24, main `ad6bf5f51a6`, ε 1e-9):
two crossing rods, radii 10 and 6 mm, united, written to STEP and read
back. It refuses `Interpretation{Ambiguous{EdgeOnDescription, gap
9.99999e-9, k 10, eps 1e-9}}`, the gap again at the top of the band. So a
plain pipe tee does not survive its own round trip. The probe is on
`canal/survey-probes`. Whether it has this row's cause was not checked.
(CANAL orchestrator)

## The cause (2026-12-23, `importgate/spline-runs-back`)

Traced on a second file, `low_cost_robot/gripper_trigger.step` (committed
under `crates/step-import/tests/fixtures/wild/`), whose edge `#351` refuses
in the same way: `9.999999998390214e-5` m at its declared 1e-5 m, and just
under ten times ε_in again at 5e-6, 2e-6, 1e-6 and 1e-7.

- **The number is not a distance from the edge.** `ambiguous`
  (`crates/step-import/src/build.rs`) reports any reading of the section
  that escalates at the file's band as `Reading::EdgeOnDescription`. The
  reading here is `ruling_cut` (`Row::Cut`,
  `crates/geom-brep/src/pair_section/ruling.rs`): how far a meeting on a
  cell of the ruling sweep stands past the region's ball.
- **Why it sits at the band's top edge.** `Sweeper::tiled` places the first
  32 cuts where the discriminant decides, and does not ask whether the
  ball's side decides there. The region is the edge's own ball, so its
  sphere passes through the edge's ends. `#351` ends on the plane of the
  two axes, and the first cut `k = 16` (`φ = π`) lies on that plane. One
  sheet's meeting there is that end, so it reads within 1e-15 m of the
  sphere and the cut stands in the band at every ε. (The cut `φ = 0` lies
  on the same plane and decides on both sheets.)
  `off_a_zero`'s doc says what follows: a cut in the band holds
  the cells it ends undecided at any width. `Sweeper::leaf` halves them to
  the floor, where the reading left is the band's edge.
- **Checked.** With `tiled` also asking that both sheets' side of the ball
  decide at a cut (through the same `decided_at` ladder, falling back to
  the discriminant alone), both files get past the refusal:
  `AeroFrame_Cap.step`'s `#923` then refuses because its built spline is
  one the printed middle does not project onto, and `gripper_trigger.step`
  refuses at `#393`
  (`an-imported-tangency-with-no-closed-form-locus-refuses`). That change
  was an experiment on those two files only, and is not in the tree: the
  sweep is every ruled pair's, so it wants its own rows and its own review.

**Done when** a first cut on the ball's sphere holds no cell undecided, and
an escalated section reading is reported as what it read and not as a
distance between the edge and its description.

## Closed

Two changes, each needed.

- **The sweep** (`Sweeper::cut_at`,
  `crates/geom-brep/src/pair_section/ruling.rs`) places a cut of the turn
  where the ball's side of both sheets decides as well as the discriminant,
  through the one ladder it had. A cut in the band of the boundary refused
  the whole sweep before, so no sweep that answered moves.
- **The importer** (`swept_region`, `crates/step-import/src/build.rs`) hands
  the section of two ruled surfaces the edge's ball widened by an eighth,
  and by no less than four escalation widths. With the first change alone,
  the march's exit from the ball is read in the band where the edge ends on
  it: `gripper_trigger.step` then refuses at `#345` at ε 1e-7.

A section reading that does escalate at the file's band is named
`Reading::EdgeSection`, and a printed middle that has no foot on the built
spline is reported by its distance from it.

- `AeroFrame_Cap.step`'s `#923` refuses at 2.44313788189137e-7 m at its own
  ε_in of 2e-8: the printed curve is that far from the section, a gap in the
  file, and the number no longer follows the band (the same at ε 1e-12). At
  1e-6 it gets past the edge and refuses at `#1075` on a snap relation in
  the band.
- `gripper_trigger.step` gets past `#351` and refuses at `#393`
  (`an-imported-tangency-with-no-closed-form-locus-refuses`), at ε 1e-6,
  1e-7, 1e-9 and 1e-12.

- A native body met it too (`canal/survey-probes`): two crossing rods, radii
  10 and 6 mm, united, exported and read back, refused at 9.99999e-9 m at
  ε 1e-9. It reads back with its census and volume, and is the test
  `two_united_crossing_rods_read_back`. Either change alone cures it, and
  with neither it refuses as reported.

A loop that runs along the ball's boundary for a whole cell is still
undecided, and still reports the band's edge:
`a-loop-running-along-the-sweep-balls-boundary-refuses-at-a-coarse-band`.
