# Corner lane: the round-16 build

Both designers agree on this build (fork branch `round-16/{A,B}.md`, e87a8f67560). It goes on prototype `86914329a`, keeping your probe edits as switches.

## The build

Start from r13's state: CORNER_MODE=encl, SLACK2=1, CR_SEAMSTART, CR_INNER. Add two changes.
1. **CR_WINLINE.** On a non-periodic axis, where the face's extent ends at a line of the face, the window ends at that line's near bound: the bound on the face's side, with no allowance past it. A line of the face is a held line, or the singular latitude at an apex or a pole. Whole-turn windows are left to the seam form, and `extent_of` itself does not change.
2. **CR_SEAM3**, replacing CR_SEAM2. For a seam line `[a, b]`, the window runs from `b` to `(a + τ).lo()`, with both ends at near bounds. At `f64`, where a = b, this equals the current form.

Do not build CR_NEARCUT, and do not build a line cut in any form.

## Run it twice

Run A has CR_NEAR on; run B has it off. Run every leg below in both, and report each leg's verdict and time per run.
- nodes `a_nodes_corners_hold`: 16 legs, at both scalars;
- the wedge–collar: 5 poses at `f64` and at `Interval`;
- the cone top: 30 legs, both cones, every pose, at both scalars. Time the turned 45° leg in each run against r12's 6 s;
- the three ball guards; the rod (16); the pole-cornered window; the cone wedge; the vertex on a box face mirrored; the collar's bore wall;
- shard 4's former unsound bodies at `Interval`, all of which must stay sound: the ball at the base cut's rim, the lune's cavity sphere, the base tipped through a cut cone, the torus caps, the three-arc rim, the pole ball, the revolved ball, the box corner, the fat ring.

Use timeout 600 per run and setsid, and check with pgrep that nothing is left running.

## Report these specially

- **One run holds and the other doesn't.** If run A holds a leg that run B does not, name the leg and the line, and say why run B fails there.
- **The wedge–collar or nodes refuses in both runs at `Interval`.** Print whether the last cell on the turn axis holds the seam's copy.
- **The pole-cornered window goes red.** Print the sampled point, the held line's enclosure and the corner's joint enclosure.
  - If the point lies within those enclosures, the test is sampling the rounding, not the face. Do not restate it yet. Report it, and I'll send the restatement: the point evaluated as an enclosure must not read as certainly past the window side, plus a mutant that moves the window end inward by more than the enclosure and must go red.
  - If the point lies outside those enclosures, the window is dropping real face. Stop and report.

## Then

If either run holds everything, run the eight bodies at all four ε on that state, then hosted. Push your WIP and lane notes before starting, since your context is near compaction. The round-14 pin work and the two prints still stand: send the prints first, then this build, then the pin work on whichever state lands.
