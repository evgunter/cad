# Review: a seamed face's closed loop bounds its latitude on a chart with poles (PR 8558, P0)

PR: https://github.com/evgunter/cad/pull/8558, branch `embedchart/shallow-seam-vertex`. Freeze on the head you start at and say which; the lane may still push CI-only fixes.
Discipline: `briefs/review-common.md` on `embedchart/briefs` binds.
Row: `work/embedchart/a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex.md`. It blocks EMBEDGATE's f64 cavity switch.
The brief the lane had: `briefs/fix-shallow-seam-vertex.md`.

## The lane's trace, and the claims to test

1. **Cause.** `face_extent` returns `Extent::Wraps` for the sphere (the loop's hull spans a turn: the seam's two uses at u=0 and u=2π). On a chart with a singular set (poles), the Wraps arm drops the v bound entirely. So `sheets` cannot read a cell lying wholly below the circle's chart line as Missed, and the ball test clears it only at cell size ~ρθ, which gives the 1/angle scaling. Verify this on the body.
2. **The fix.** `Boundary.closes` is the outer lift's `closes_in_chart()`, set in clearance's `boundary_of` (EMBEDWALK's: check the log entry) and false in a pose. Where `closes` holds, the Wraps arm reads, on a non-periodic axis of a chart with a singular set, the outer hull with `reaching_its_singular_points` applied.
   - Is this sound? The claim is that by the region invariant the Known arm already rests on, the face lies in its outer loop's hull once that loop closes in the chart (winding zero).
   - Test the edges of that claim:
     - a face whose region is the complement of the hull (an outer loop winding around a pole);
     - a face with inner loops;
     - a cap reaching a pole;
     - a seamless cap (claimed still None);
     - a face whose seam uses are not both on the outer loop;
     - a sphere band holding both poles' sides.
   - Build probes for whichever of these you can.
   - Does `closes_in_chart()` decide winding rigorously, or at f64?
3. **"The seam vertex is incidental"** and **"-5e-324 is full_turn()'s documented guard"**: spot-check both.
4. **Result.** Embedded at 52 discharged / 47 splits, ~30 ms, at every gap from 1e-12 to 1e-4. Confirm it, and confirm the certificate that signs the deep pairs: the cylinder's carrier signs the sphere piece, levered by `parts()`' run lever.
5. **Coupling.** EMBED's open PRs 8537 ("no run gates a cell's certificate") and 8533 ([ev], lengths) touch `parts`' run lever. Does this certificate survive either?
6. **Neighbour rows.** The lane was asked to read, and close or edit:
   - `a-wrapping-face-whose-outer-hull-is-dropped-leaves-its-axis-with-no-period-free`
   - `a-chart-with-a-singular-set-gets-no-every-loop-hull-though-its-face-holds-no-singular-point`
   Check that what it did with each is honest.
7. **Collateral.** A newly bounded extent can change verdicts anywhere a sphere or cone with poles is walked: the tour walk, the census door, and the sweep rows with spheres/cones. Report any Embedded→Refused, and any Refused→Embedded that lacks an argument.

Do not merge. Push probes to `embedchart/shallow-seam-vertex-review-<A|B>`. Report via send_message to "@parent" with a verdict and findings by severity.
