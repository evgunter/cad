# PR 9867's fix pass (a near run's piece that runs one way along its chord)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/near-run-chord`, PR 9867, head `8247e7c779`. Merge `origin/main` first.

**The review**, approve-with-fixes with no MAJOR: `git show origin/analysis/reviewer-compare/embed-1222:analysis/reviewer-compare/embed/PR-9867-R1.md`. Read it in full; read no other file there. Its probes and its mutant switch are on `embed/near-run-chord-review-4c459f` (`crates/geom-brep/src/extent/near_run/review_probe.rs`, `NR_MUTANT`). Take what you need, adapted; the branch does not merge.

The argument holds: no low end came out too high. The fault is that a run cut on to its floor now ends at a low of ZERO, where the old code kept one. That is the safe direction, but it throws away what the cuts had proved, in exactly the long runs this unit is for.

## Code (`crates/geom-brep/src/extent/near_run.rs`)

1. **A low once proved is kept** (M1). A pair's low holds for both halves it is cut into. `NearRun::read` folds that floor in with `max` beside the readings, so one reading that is no enclosure takes the floor with it, and `NearRun::pair` then writes zero. My reading of the repair: a bound that is no enclosure is left out, one bound at a time, and the floor and the whole-circle reading stay. Check that against the code before you take it.
   - `max` at each scalar over a poisoned operand: say what it does, and do not rest on an argument order.
   - `RunPiece::cuttable` promises that no cut makes a half with no direction, and one did. Find why, and either hold the promise or say what is true. With the floor kept, say where a run ends: the pair with such a half must not be cut for ever, nor hide another pair that can still be cut. `step` returns `false` for the whole run when the LEAST pair cannot be cut; say whether that is right for the low end.
   - The review did not find why the new cut order reaches this and the old almost never did. Find it, in a few lines.
   - Read `low_end` in `geom::cover` and the comment at `pair` on clamped (`Trv`) readings: keep that rule for each bound.

## Rows

Each goes red with its condition dropped; name the mutant and the row in the tracker's list.

   a. **The low end never falls**: the parted fixture (1 unit out and 100 out, ellipse and spline) cut until `step()` is false, and the random pairs, asserting after every cut that the low is at least what it was. Red on the head as it stands.
2. **The hull holds the ends' whole boxes** (M2): the mutant that takes the ends' middles must go red.
3. **The sign over the whole piece** (M3): the mutant that reads it at the two ends alone must go red in the fuzz or in a second fixture on another carrier. The fuzz's two checks pass with a slack of zero by the review's measurement: take the slack out, or down to what a run needs, with the reason.
4. **The row's own pose** (M4): run `the_difference_holds_in_every_pose_at_f64` (sweep) on your head and put its result in the row. If the pose 100 out is still red, the row does not close; say what refuses.

## Sentences

5. **Why a clamped rate may be read** (claim 4): `structure_positive` on a `Trv` bracket is defended nowhere for a rate. Write the reason on `runs_along`, true for each carrier's own operations, or ask for a certified bracket if that costs nothing you can measure.
6. `runs_along`'s "false at a point scalar" is untrue of a line (N3).
7. The open spline row says how the distance out costs cuts. Add the other half: the derivative's hull is loose in hull width over knot spacing, unbounded past about half a knot, so a many-spanned spline takes 83 to 88 cuts 100 units out. Say on the parted row that its spline is one span, or give it a knotted one within its cut limit.
8. Style: the fuzz learns which path `curved` took by asking `runs_along` again (have the piece say it, if that is small); `piece_fuzz.rs`'s gate list omits two files it reads. Leave the others.

I do the PR body. Do not edit it.

## Checks

geom-brep and topo at the `ci` profile; the near-run rows at ε 1e-6, 1e-9 and 1e-12; the topo and sweep rows that name a near run, the slow ones included (`near_run_bodies`, `revolved_notch_bodies`); clippy, fmt, `scripts/gates/`, the rustdoc step for geom-brep, `work.py lint`, the endpoint census (`geom-core` `all`, `certified_endpoint_census`: a file you read ends in may need its disposition).

**Marker:** `NEAR RUN CHORD FIXED <head>`, then the common report, each item above answered by number. Then hold the head still.
