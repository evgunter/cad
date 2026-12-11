# Review of PR 8930 (`embedcone/cell-floor`), frozen head `e356b9a8db`

## Verdict: NOT-MERGEABLE-AS-IS

The floor itself is built soundly; I found no false certificate. What blocks is that the PR's pins were only measured at the default ε. Nightly runs the slow set at every ε row and "a red here is a red on main"; the head adds four new reds there, including the PR's own new pin.

Gate check: `gate ok` is green on the frozen head itself (run 48696156582, head `e356b9a8db`). Its slow-set job ran at the default ε only.

All probe branches are `embedcone/cell-floor-rv-a3f91c-<suffix>`; they are left on the remote because the runs cite them. My worktree is removed; I made no local builds.

## Findings

**MAJOR 1. The new pin is red at ε = 1e-12.** `crates/sweep/tests/self_intersection_proves_injectivity.rs`, `a_cone_top_against_a_box_edge_across_its_apex_is_embedded_in_every_pose`. DEMONSTRATED, sure.
- On the unmodified head at 1e-12 all 30 f64 legs read `Refused(Uncertified { arm: Departure })` on a cone–plane edge (branch `-base-tight`, run 48708051759).
- The floor trace (branch `-probe-tight`, run 48703920067) shows a genuine floor reach: the cone cell at 2^-20 × 2^-20, midpoint cut, pair depth 72–76.
- The test carries no ε condition. It passes at the default ε and at 1e-6.
- The lane's own 1e-12 evidence covered two tests only: run 48683410488's filter is `a_ball_through…|a_body_that_does_not_pass…`.

**MAJOR 2. Three more sweep rows move at ε = 1e-6 and are not re-pinned.** DEMONSTRATED, sure. Main `7f1367acbc` at 1e-6 (branch `-main-loose`, run 48707201572) passes all three; the head (branch `-base-loose`, run 48707208261) fails them:
- `a_reflex_corner_on_a_cells_side::the_coaxial_seam_refuses_at_interval` and `…::the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex`: `A ∪ B` at Interval now reads `Refused(Sliver { predicate: "self_intersection_gap" })`, where the pin wants a Departure across an edge. This is one refusal becoming another.
- `self_intersection_proves_injectivity::a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose`: its f64 legs, pinned refusing at ε ≥ 1e-6, now read `Embedded`. That is a true verdict gained, but the pin goes red by its own rule.
- I measured only the three sweep files and topo's notch rows at 1e-6 and 1e-12. Mesh, editor-core and the rest of sweep are unmeasured off the default ε by anyone.
- Already red on main at those ε, so not this PR's: the millionth and thousandth slivers and the narrow sector at 1e-6; the millionth, `a_folded_oblique_cut…` and `a_metric_bound_reads…` at 1e-12 (branch `-main-tight`, run 48707192108).

**MINOR 3. An off-midpoint cut is read against the floor by its sliver.** `crates/topo/src/clearance.rs`, `halves` / `cut_at`. DEMONSTRATED at the function, sure; reachability in a real ask unsure.
- `halves(root, U, at = 1e-13, 40)` on a never-halved unit window returns `Floor`. A 2^-20 cell cut 1e-7 from its side returns `Floor` while its midpoint cut is `Ok` (run 48703920067, `RVSLIVER` lines).
- `Walk::split` reports that as `Depth`, which the touching branch renders as `Uncertified`, and `Display` says "a cell at 2^-40 of its window's area". The `probe_here` floor rule is false for that cell, so it is refused unprobed.
- Main made that cut. This is the one place the head can refuse above main's level 40.
- No test in the measured sets hits it: the trace shows zero such refusals across the three sweep files and the notch rows at the default ε and 1e-12.

**MINOR 4. The floor predicate has no direct row, and three wrong floors pass every pin.** `below_floor`, `probe_here`. DEMONSTRATED, sure. All mutants ran the same set at the default ε: the three sweep files with slow, topo `clearance::` and notch, editor-core `m10_5|clearance`. Baseline is green (branch `-base`, run 48705077149).

| Mutant | Branch | Run | Result |
|---|---|---|---|
| no √½ slack | `-m-noslack` | 48705150605 | green |
| zero-span axis counts 0 | `-m-zerospan` | 48705121866 | green |
| floor rule dropped from `probe_here` | `-m-nofloorprobe` | 48705186979 | green |
| slack 0.3 (one halving too many) | `-m-loose` | 48705137483 | 1 red: `a_budget_refusal_names_its_two_faces_and_ends_the_ask` |
| floor read on the parent | `-m-parent` | 48705093149 | 1 red, the same row |
| per-axis floor | `-m-peraxis` | 48705105815 | 6 red, all in `a_reflex_corner_on_a_cells_side` |
| no depth-count probe | `-m-nodepthprobe` | 48705163147 | 4 red: ball, plate, notch at both scalars |

The new pin, the millionth and the bracket catch none of these. An off-by-one at dial 40 is held only by one dial-0 receipt row.

**MINOR 5. Unnamed cost on the notch rows.** `crates/topo/src/revolved_notch_bodies/rows.rs`, `a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`. DEMONSTRATED, sure.
- Main to head: 31 s → 221 s (Interval) and 30 s → 183 s (f64) at 1e-6; 58 s → 249 s and 53 s → 224 s at 1e-12, the head read on the trace branch (runs 48707201572 / 48707208261, 48707192108 / 48703920067).
- On the head at the default ε they take 354 s and 376 s (run 48705077149); `.config/nextest.toml` still records 25.3 s and 38.1 s.
- `a_base_tipped_through_a_cut_cones_wall_never_reads_embedded` goes 5.6 s → 75 s at 1e-6.
- The PR's cost section names none of these.

**NOTE 6.** `halves` reads the grid before the floor, so a cell past the floor whose cut cannot bisect reports `Resolution` (or `Pairs`), not `Depth`. Near the f64 grid a chain can also be refused `Floor` one or two halvings early and unprobed: on the "far off" and "thin" windows, chains ended `Floor` at 38 of 40 with the probe rule false (run 48703920067, `RVCHAIN` lines). BY-INSPECTION for the first, DEMONSTRATED for the second; sure, both harmless.

**NOTE 7.** On an upper-bound question, a declined probe at pair depth 40 records `BoxDependent` and does not split above, so that side keeps main's effective depth. No regression. BY-INSPECTION, likely.

**NOTE 8.** The notch 0.3-band pin went from naming both faces (`Depth(["P","T"])`) to one (`Pairs("P")`). BY-INSPECTION, sure.

## Claims

1. **No verdict less true: survived.**
   - By inspection, the diff changes only how far the walk goes plus one lower-side probe that can only add a verified violation; no certificate is touched.
   - Crosses oracle (branch `-oracle`, run 48708223779, green): on all 4 ball rows the two witness points evaluate ≤ 3e-16 apart and both lie at ρ from the rim vertex, one on the ball and one not. On 48 plate placements both points sit within 6e-14 of the void's apex.
   - Embedded rows: no sampled oracle was run. The new pin's union is a manifold at the apex by its link, and the slivers are convex. That is an argument, not a measurement.
2. **The floor bounds the walk: survived.** 3,008 chains per window and dial (0, 1, 2, 6, 39, 40, 41) on dyadic, non-dyadic, whole-turn, tiny and huge windows all took exactly `h` halvings and ended `Floor`. A zero-span axis ends `Grid` and the other axis gets `h`. Dial 0 refuses every split. Dial 6 gives six per cell, so a pair can reach depth 12, where main stopped at 6; that is the PR's stated meaning, not "unchanged". Exceptions: finding 3 and note 6.
3. **The depth-count probe restores main's exhibits: survived.** The walk is level-synchronous, so levels ≤ 40 are identical to main apart from finding 3. The main-against-head differential at 1e-6 and 1e-12 over the three sweep files and the notch shows no crossing lost. The probe is well guarded (4 reds without it).
4. **No fallback on `Floor` costs no verdict: survived on this corpus.** With the fallback restored, no refusal became a verdict at the default ε (branch `-m-fallback`, run 48705176444) or at 1e-12 (run 48709598942; the new pin still refuses). Only the bar rows' refused pair moves back to two tori.
5. **The refusal named is honest: survived, with caveats.** See finding 3 (a `Depth` on a whole window), note 6, and the touching branch rendering `Depth` as `Uncertified`, which predates this PR.
6. **Re-pins keep their guards: survived at the default ε, falsified off it** (majors 1 and 2). "A refusal ends the ask" is still guarded by `a_budget_refusal_names_its_two_faces_and_ends_the_ask`, two more receipt checks in the same file, and editor-core's `self_intersection_ends_at_its_first_refusal`.
7. **The mutants are meaningful: partly falsified** (finding 4).
8. **Reflex-corner rows: survived.** Each new refusal is a real floor reach: a plane or torus cell at exactly 2^-40, midpoint cut, pair depth 67–76. On the two bar tests the plane–torus pair comes first because of the no-fallback rule; with the fallback they refuse on two tori as on main.
9. **Cost: survived for the fast set** (the gate's 1 s-per-test rule passed on the head). Slow-set costs the PR does not name are in finding 5.

## Style

Exercised: Q1 (prose and constants greps over `clearance.rs`), Q2, Q3, Q4 (grep for "depth floor / depth budget / 40"), Q5, Q6, Q7. Q8 only in part: I read the diff's neighbourhoods and the walk, not all 10,688 lines.

- **Q1.** `clearance.rs` `below_floor` (`share`) and `Cell::relative` (`rel`) compute the same ratio, and differ on a zero-span axis (1.0 against 0.0) with no sentence saying so. Sure.
- **Q1.** "This cell cannot be halved" is spelt twice: `halves` tests the children at `h`, `probe_here`'s `at_floor` tests the cell at `h-1`. They disagree on off-midpoint cuts and near the grid (finding 3, note 6), so a floor refusal can go unprobed. Sure.
- **Q1.** The `split_axis` bool-to-`Axis` translation is written out in both `split_by` and `split_self`. Likely.
- **Q2/Q5.** `DEFAULT_MAX_CELL_DEPTH`'s doc keeps "twelve decimal digits … past the point where a carrier's own evaluation carries information at f64". A cell at 2^-40 of area is typically 2^-20 per axis, about six digits, well inside f64. The justification belonged to the old per-axis reading. Sure.
- **Q5.** `Budgets::max_cell_depth` says a chain is "at most 2d long". A corner cut that keeps the larger piece spends less than one halving, so a chain can be longer by the corner cuts. Likely.
- **Q5.** The depth refusal's `Display` text is false for a sliver refusal (finding 3). Sure.
- **Q4.** The walk's doc near line 1739 still says the verifier is asked "at the root and at the depth floor"; there are now three probe points. Sure.
- **Q4/Q6.** `LEAN`'s doc ("1.5 reaches the depth floor there") is stated false by the PR's own measurement and left in the tree. It is disclosed and handed to EMBEDWALK by a log line only, with no row filed. Sure.
- **Q6.** `.config/nextest.toml`'s notch timings (25.3 s, 38.1 s) are an order of magnitude stale (finding 5), and line 774 still says "walked to the depth budget" for a row now refusing at the pair budget. Sure.
- **Q3.** In `a_body_that_does_not_pass_is_told_one_finding_or_another…` the `Refused` arm's receipt assertion can no longer run, since the set must equal `{"crosses"}`. Sure.
- **Q3.** The three pins the PR offers as the floor's guard are monotone the wrong way for a looser floor: `Embedded` and `Pairs` both survive more depth (finding 4). Sure.
- **Q7.** `Walk::split` hands its own `max_cell_depth` to a closure that hands it back through `split`, `split_by`, `split_self` and `halves`. `below_floor` takes an `i64` only so the probe can pass `h-1 = -1`. The `_ if committed + N > …` guard sits between enum arms. Unsure.
- **Class.** Pins measured at one ε. I would look next at every sweep and mesh row this PR's body lists as moved, at 1e-6 and 1e-12, and at the editor-core set. Likely.

Isolation: I read no other `cell-floor-rv-*`, `analysis/*` or `fork-rate-*` branch and no PR comment. Run listings showed only the lane's own `cell-floor-measure-*` branch names.
