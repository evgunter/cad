---
id: an-edge-refusal-reports-a-distance-that-follows-the-band
kind: issue
title: step-import: an edge refuses as in band at every ε_in it is told to try, because the distance it reports follows the band
status: open
opened: 2026-12-23
priority: P2
cost: M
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

## A turned fillet that misses its taper (2026-12-24)

Our own export of a filleted taper, with the fillet's tube radius moved in
the text, at ε 1e-9 (`a_fillet_that_misses_its_taper_by_a_hair_refuses_typed`
in `crates/step-import/tests/a_turned_blend_beside_a_cone_or_another_blend_imports_as_built.rs`
pins the kind and not the distance). 3e-8 m too large, the cone and torus
cross, and the refusal reports a miss of 1.3e-4 m. 3e-8 m too small, they
stand apart, there is no section to measure to, and the miss is `inf`,
which the message puts down to numbers "too large, or too degenerate, to
measure".
