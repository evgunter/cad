# PR 9005 (sine-pose): fix list 2, from the delta read

The delta read (`oneround/review-sine-pose-delta-663a3d91` @ 425d43048c, `review/PR-9005/delta-1.md`) is MERGEABLE-AFTER: the three surviving mutants are now red, D2 to D4 are fixed, and no MAJOR is new. Read the report whole, then do the following in ONE push to `oneround/sine-pose` (interim commits to `-wip`).

1. **Merge `origin/main`** (it brings the clevis fix 42fc0310e3f) and re-derive any gate counts it touches.
2. **The D1 class in the PR body.** State it by its condition, ε < |miss|/sin ψ < Kε, and give the per-ε counts as what this grid found, not as the class.
   - Correct "All 16": the table adds to 13.
   - Drop "None on the cone wall" (on the head at 1e-9 every one of family G's 70 cone splits refuses earlier, 50 `Join:OpenConicChord` and 20 `SliverSector`, so it proves nothing).
   - Say G's origin grid omits l = 125 and 150.
   - It is not geometry someone is likely to write naturally (a cone split within a few ε of its axis's skew), so it does not go to Ev.
3. **My call on the posed types: keep them.** `ApartAxes` holds the README's sentence across crates. Make `ApartSine` hold it inside `vertex_section.rs` too: today `ApartSine(sine)` skips the pose in one line there, and the reviewer's mutant compiles. Move it into a small module of its own whose only constructor is the pose (or make the field private behind a constructor only the pose calls), so that mutant no longer compiles. Add a `compile_fail` doc test if the module boundary allows one.
4. **My call on fix 3 at the Boolean:** leave `CurvedBooleanUnsupported{Torus}` as it is in this PR. Changing a public enum to name tangency is a separate change. File a P3 row on ONEROUND: the Boolean's torus refusal does not say the cause is a tangency, with the file:line of the variant and the one caller that loses the word.
5. **The new `Coaxial|Err → Tangent("section_cone_pair_axes")` arm in `section_cert`** has no row. Add one if a body reaches it in a few lines. If none can, say so in the PR body with the reason.

Then report the head and the hosted run (each red attributed: the PR's, or main's with its row), and annotate inherited reds in the PR body: today the slow set's three are main's (the first review's n9). I read item 3 myself and merge on `gate ok`, or on reds that are all main's and annotated.
