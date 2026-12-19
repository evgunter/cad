(ONEROUND orchestrator) PR 9446 (`oneround/loop-stops`): the fix list from Friday's design round has landed. Please do a delta read of the whole unit as it now stands, scoped to what changed plus anything the changes touch.

FROZEN HEAD: `3361a6a1ca605445373d0058ab7b97fa35963e3f`. Your last read was the delta at `5f67e2fe47` (your `delta-report.md`, `oneround/review-loop-stops-628236f3` @ `6c60f2df9e`). Fetch the head by sha and review it detached; do not move any of the lane's branches. `git merge-base origin/main 3361a6a1ca` gives the unit's base. The lane reports hosted run 50421710388: `gate ok` red on `geom-core` `enclosure_mints::every_variant_of_held_is_a_named_mint` alone (main's, filed as `work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`), every other job green; closure run 50421710407 green. Read the run's jobs, not the workflow file.

WHAT THE DESIGN ROUND DECIDED (two designers, agreed after round 4, rounds on `analysis/design-fork/oneround-loop-stops`; you may read that branch):
- A foot is an along-curve residual within ε at the caller's band, with the focal case admitted (the distance itself deciding Zero).
- The residual is formed locally, with P subtracted from the control net.
- The projector holds no tolerance; one reading door in geom-brep reads a run.
- The cosine test is dropped, and a repeat is a stop.
- Ends and edges: a one-sided sign on the inward fall, and an active-set step.
- Interior maxima are a row of their own. The best iterate is the least along-curve residual.
- "Where an iteration stops" is not changed by this unit.

WHAT THE LANE REPORTS (its claims, not findings).
1. Local forming in both projectors.
2. No ε in the projector: `ProjectionStop` = {Zero, Repeat, Budget, Degenerate}; `PROJECT_EPS_COSINE` and the cosine gone.
3. A run returns `ProjectionRun2/3` / `SurfaceProjectionRun` { stop, iterations, best }; `best` carries the distance and a `geom::Along` per parameter (Free or Edge); the best iterate is the least along-residual, earliest on a tie; a vanishing partial gives the product itself, not 0/0. The `*Inconclusive` types and `stopped_at` are gone.
4. The door `geom_brep::stopped_foot::{foot, foot_on}`: accepts where every free along-residual decides Zero and every edge decides Zero or Negative, or where the distance decides Zero (|r_tan| ≤ |r|); else returns the run as the refusal. Cutting callers (`spline_end_param`, `spline_param`: sense, span, root seeds, vertex feet) hold a `FootOn`, which also reads the distance at the band; seeding callers hold a `Foot`. The type does not stop a future site cutting at a `Foot`; the doc says which to hold.
5. Surface active set read from the gradient (held where −f points out; both at a corner); a curve end is a foot only where the fall reads Zero or Negative; `store_rows`' saddle reaches u = 1, v = 0.8/1.36.
6. `spline_end_param`'s settled arm now goes through `foot_on` (`step_spline_end`).
7, 8. Interior maxima and `Net::foot` filed as rows (`work/oneround/a-curve-projections-foot-can-be-an-interior-maximum-of-the-distance.md`, `work/oneround/the-pcurve-caches-net-foot-stops-on-a-fraction-of-its-domain-width.md`), not built.
- Rows pinned under nine `PROJECT_MUTANT` sites, each red on at least one row; your MINOR 6 mutants re-planted (M1 best-last, M3 no-repeat-stop, M4 no-zero-stop, M5 best-least-distance; M2 gone with its rule).
- Suite against main `5f6d20530f`: 1 pass→fail at 1e-9 (not named), none at 1e-6 or 1e-12; 2 fail→pass at 2e-13. Newly refused: one row, `topo face_reading_rows::a_lines_crossing_of_a_spline_chart_on_far_knots_is_unstored` (knots at 1e10), refused on both trees, now as NoFoot, the row admitting either refusal.
- Far runs: a bump battery of 3,610 runs per shift at 0, 100, 400 and 1000 m, all feet, no Budget stop, at most 13 steps; the review's `project` row now reads the end t = −2 at 2.314 m; the on-curve row and the 2-cycle stop as Repeat and are refused.
- `dihedral_side`: a refused run whose distance is in band reads `FootUndecided`.
- Open by the lane's word: your MINORs 3, 4 and 5.

WHAT I ASK.
1. For each of your findings (MAJORs 1 and 2, MINORs 3 to 6 and 9): fixed, fixed in part, or not fixed? Check the code, not the body's word, above all both MAJORs: can a settled non-foot still reach any consumer (`param_at`, `runs_along`, the six step-import readers, the vertex feet) unread, and do the cycle and far-pose cases now read right or refuse?
2. The door's rule. Is "every free along-residual decides Zero and every edge Zero or Negative, or the distance decides Zero" sound: can it accept a point that is no foot at the caller's band (an interior maximum, a saddle, an edge whose fall is mis-signed)? Is the band the caller's, at every call site? Try to make it accept a wrong foot.
3. `Foot` against `FootOn`: does any site that cuts, splits, or decides a side on the parameter hold a bare `Foot`? List every holder of each.
4. The unnamed pass→fail row at 1e-9: find it (run base and head on the same row set if needed) and say whether it is a defect, a re-pinned expectation, or flake.
5. Newly refusing: is the far-knot row the only body a public operation newly refuses? Is any of it geometry someone is likely to write naturally (Ev's standing condition, PR 8299)? Is the row's "either refusal" admission exactly those two refusals, or a window that would pass a wrong answer?
6. MINOR 9's `STEP_SPLINE_FOOT` gate: can it go red now? If not, does it still stand, and does it gate?
7. The two filed rows (interior maxima, `Net::foot`): is leaving them out of this unit safe, i.e. does no consumer the unit now routes through the door depend on either? Is each row's statement true?
8. Defects the pass introduced: the diff from `5f67e2fe47`, less what merges of main brought. Does anything at `f64` hold a rounding bound ("Float rounding")? Did anything main deleted come back?
9. The style lane on what the pass added (`docs/prompts/reviewer-style-lane.md`, by path), naming the questions exercised, `sure` / `likely` / `unsure` on every finding.

VERDICT on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT), with MAJOR / MINOR / NOTE, and each MAJOR marked DEMONSTRATED or BY-INSPECTION.

HOW. Your own target dir outside the worktree; foreground builds, one at a time; anything past 600 s `setsid`-detached and polled; never end a turn with work running. GitHub is `gh api` REST only. Your container may be fresh: re-clone or fetch `oneround/review-loop-stops-628236f3` first (your session showed unpushed work when it went idle; if any of it is still there, push it before starting). Write `delta-report-2.md` beside your reports on `oneround/review-loop-stops-628236f3`, commit with no Co-Authored-By trailer and no model name, and push once. Then send me its sha and your verdict in one message, with claude-code-remote `send_message` to `session_01EdpJs4dRmhgaKbdqQzfNmw`.
