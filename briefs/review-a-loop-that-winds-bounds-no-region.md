# Review: a loop that runs round its surface bounds no chart region

Common brief: `briefs/reviewer-common.md`. Full review, size S. The branch is `scalar/an-open-loop-bounds-no-chart-region`, the frozen head `ec9d4ffbad2`, the base its merge base with `origin/main`. Row, on the branch: `work/scalar/a-pair-on-a-wall-with-no-seam-is-read-apart-by-the-polygon-of-an-open-loop.md` (P0).

Other agents share the machine.

**In one line.** `glued_pair_overlap` and `chart_region_overlap` answered `Empty`, a proof, for two faces that share an area, where a wall with no seam has stepped rims. `loop_uv_polygon` (`crates/topo/src/chart_region.rs`) now refuses a loop whose lift winds, before a polygon is made of it.

**Decided:** it refuses; reading such a wall's region is not built here. Its ending is `NOT_YET_ENDING`. The order of a polygon by its mean width (`ChartRegionRead::Orientation`) goes in the next unit, and is not this review's.

## Claims to falsify

1. **No wrong `Empty`, `TouchingBoundary` or area is left.** This is the claim that matters. The guard asks the lift, and there are ways past it:
   - `ChartRead::WorldCarrier` takes no lift (`lifted` is `None`). Which faces go there, and can a loop of theirs run round the surface?
   - `lift_of_halves` answers `None`, or `Lift::winding` answers `None`: is the polygon read all the same? By which bodies is that reached?
   - Surfaces of two periods, and loops through a pole or an apex; one loop of a pair that winds and one that does not; a hole that winds on a face whose outer loop does not.
   - A second reader of the same chart points that does not come by `loop_uv_polygon`. Grep for them, in `topo` and outside it.
   - Two loops that each close, on a wall with a seam, where the face lies on both sides of the branch: is `SeamBranch` said there, always?
   Search with bodies whose area is known by construction, as the implementer did on one wall: a cone, a sphere's zone, a torus's tube, a revolved spline wall, each with and without a seam, steps cut from either rim. A few hundred pairs with the exact share worked out beside them is worth more than any reading.
2. **Nothing that was read rightly refuses now.** Which pairs answered `PositiveArea` or a true `Empty` with a loop that winds? Compare the two trees over the fast sets of `topo` and `sweep` (every answer of the two doors, logged), with a target directory each and a check that both printed something.
3. **What each reader does with the new refusal.** `finish`, the census, `confirm_only`, `classify_chart_region`, the glue's verdict, and any `Err(_)` arm. Does one take it as "apart", or drop it? Is a user told of a loop that they can find?
4. **"No body was seen to pass a gate by it."** The implementer looked at `finish`, the census of two solids, and unions. Try a cut, a glue by hand (`Contact`), a carried contact replayed on a member, and a mate, on main's code. If one passes an overlapping body or loses a true contact in silence, say so: it decides what the row says it cost, and whether anything on main needs a second look.
5. **The words.** "runs round the surface, so it bounds no region of the unrolled chart. There is no way through yet": is that true for each surface that reaches it? The bodies that refuse here had `SeamBranch`'s advice before (turn one part about its axis), which cannot help a wall with no seam.
6. **The rows.** Mutants: the guard only on the outer loop; only for a cylinder; `is_zero` negated; the guard after the polygon's area. The change to `offc_r1_probes` widens a list of allowed findings: does the row still red on a finding that it should not allow?

## Runs

`CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds, `CARGO_INCREMENTAL=0`, one build at a time. The implementer runs the fast sets at this head; do not run them again beyond the comparison of claim 2.
