# EMBEDCORNER: delta review of PR 8075's fix pass (single review)

PR 8075 is on branch `embedcorner/past-corner`. The dual review read frozen head
`333e53eb0f`. The fix pass ends at **frozen head `03a7667f3`**, which includes
merges of main.

**Read first:**
- The two dual reviews:
  - `review/past-corner.md` on `origin/embedcorner/review-past-corner-a` (`44c8cc49b6`);
  - the same file on `origin/embedcorner/review-past-corner-b` (`75f85806cd`).
- The orchestrator's adjudication: `work/embedcorner/log.md`, 2026-12-03 10:10Z.
- The PR body as it stands.
- The delta: `git diff 333e53eb0f 03a7667f3 -- ':!work'`, leaving out main's merges.
  Where that is clearer, compare against
  `git diff $(git merge-base 03a7667f3 origin/main)...03a7667f3`.
- `docs/prompts/reviewer-style-lane.md`. Its output section is owed.

Falsify each claim below, by execution where you can, and mark it HOLDS, FALSIFIED or UNSURE.

1. **M2 is pinned.** `containment::tests::a_grazing_arc_that_exhausts_the_walk_is_not_cleared`:
   - reds under M2;
   - asserts real entry past the band, an exhausted walk, and that neither the f64 floor nor
     `cell_region::Ball` at Interval clears.

   The row pins its band with `Band::linear_at(…, 1e-9)` because it failed at eps 1e-6.
   Check that this pin does not hide a real eps-dependence of the reading. The PR body's
   M2 argument and `ArcPieces`' doc must now be true.
2. **The touch gate's new path has a row.**
   `carrier_touch_rows::the_touch_gate_clears_an_elliptic_arc_of_a_ball_in_its_annulus_away_from_it`
   must reach the path the dual review found unreached, and red under M0. Use the marker
   method review A used: it fired 0 times before.
3. **The reader census is complete, and the M4 argument holds at every reader.**
   - Check the PR body's list against a grep of every caller of the floor, `Local::of`,
     `cell_region`'s boundary-free step, and `arc_clear_of_ball`.
   - The argument: a ball's radius is the interval `[0, half-diagonal]`, so M4 can act only
     below 2·zero. Check it at the reach readers too.
   - Say whether any reader builds a ball whose radius is read tight. If one does, M4 is
     live there.
4. **Circles are no longer walked.** The walk follows the cover only where
   `geom_brep::extent::cover_is_exact` says it is a bound: ellipse, spiric, spline.
   - Verify that a circle's cover is exact. B argued it is.
   - Check that the predicate is the single home of that split, with no kind arm elsewhere.
   - Check that making it `pub` exposes nothing unsound.
   - Read the cost table on `embedcorner/past-corner-measure`
     (`measure/past-corner/cost-*`) for plausibility.
   - The PR says verdicts are identical with and without the circle walk. Reproduce that on
     a sample.
5. **The style fixes compute the same.**
   - `ArcFloor` is now one struct.
   - Row names are chosen once via `clears_as([segment, conic, ball])`, and `cell_region`'s
     two match copies are gone. Check that no row's name or count changed except as the PR
     says: `cell_region` → `splitting` pin 10 → 3, `containment.rs` at 41.
6. **The stale rows in other programs** (BOXES `arc-distance-floor-picks-…`, SPLICE
   `the-touch-floor-reads-…`) are updated in place with their ids kept. Each now says
   something true. Notes are on each program's log, and on GERM's and GREEN's logs.
7. **CI on `03a7667f3`.** Kernel must be red only on
   `ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`,
   which `work/green/` tracks. Check the run's head sha.

**Mechanics:**
- Work in your own session.
- Probes go on `embedcorner/review-past-corner-delta`; never merge them.
- Use the dev profile for heavy crates.
- Foreground rule: never arm waiters on your own builds. Run anything over 600 s
  `setsid`-detached, then poll it in the foreground.

**Report** in at most 80 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit the report as `review/past-corner-delta.md` and push. Do not name your model.
