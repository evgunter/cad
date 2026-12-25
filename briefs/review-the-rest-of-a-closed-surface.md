# Review: a face that is the rest of a closed surface is no chart region

Common brief: `briefs/reviewer-common.md`. Tier: single, FULL, and small (about 80 lines of kernel in `crates/topo/src/chart_region.rs`, stacked on PR 11058). Row: `work/scalar/the-region-door-reads-the-rest-of-a-torus-as-its-hole.md`.

## What it does

On a torus a loop that closes in the chart parts the surface into a patch and the rest, and a sound face may be either. `ScaledFace::build` turned a clockwise loop round, so a face that is the rest was read as the hole in it: `Empty` against a face elsewhere, `PositiveArea` against one inside the hole. Now the loop's decided turn is compared with the face's sense, on a closed surface alone, and a face that is the rest refuses `RestOfSurface`.

## Claims to falsify

1. **A turn against the sense is a rest, and nothing else is.** Torus, sphere, spindle sheet, a spline closed both ways; both senses; charts whose normal points in and out; a **mirrored** body; a loop with an edge on a pole's row; a loop that crosses the seam and is lifted past the period.
2. **No surface is missed and none is asked in vain.** The list is "closes in both channels, or a sphere or a spindle sheet". Look for a surface where one loop has two bounded sides and the list says otherwise: a spline closed one way with a point at one end or at both, a lemon, a cone or a cylinder cut to its own band.
3. **A face with rings.** Which loop is stored as the outer one is a choice on a closed surface. No choice gives a wrong answer; a refusal is allowed.
4. **What it takes away.** Two rests round one loop read as an area before, and rightly. The body has a count of the pairs that refuse now. Look for an everyday body or a record that finished before and refuses now: a notched donut in its mould, a ball with a flat, an O-ring in a groove, after a move and after an edit.
5. **A loop too thin to have a turn refuses before the question**, in both orders, at ε 1e-6, 1e-9 and 1.37e-12.
6. **The readers of the refusal**: every match over `ChartRegionError` has the arm that its neighbours of the same standing have, and the sentence for the user is true for a sphere as for a torus.

The style lane is `docs/prompts/reviewer-style-lane.md`, by path. Is there another reader that turns a loop counterclockwise and forgets that it did (`props`, `sphere_region_cover`, `injective`, the mesher)? Say where you looked.

## Runs

The PR's rows, `rest_of_a_torus::c_the_rest_against_patches` on `scalar/review-loop-that-winds` @ `5a8b139f61d`, and your own. The fast sets run in the lane. One build at a time, a target directory for each worktree, `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds.
