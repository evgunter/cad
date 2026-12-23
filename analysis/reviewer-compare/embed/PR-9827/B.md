Unit: PR 9827, `embed/section-run-through-junction`, frozen head `d95f16bf8d`. Probe branch `[probe branch]` (pushed, head [probe commit]): reviewer rows, `REVIEW_MUTANT` switches, sweep probes. Not for merge.

## Verdict

**APPROVE-WITH-FIXES.** No silent wrong verdict found: about 210,000 sampled points over 5,668 cells that read a run, on a sphere, a torus (both axes) and a cylinder, against an oracle that shares no code with the reading, with 0 on the wrong side. One code finding (a spindle sheet now reads the run, with no collapse guard), two test gaps, and doc claims to correct. Hosted CI on the head was not read by me beyond its check-runs list, which shows only `merge ref: success`; no suite run was visible there. The verdict assumes the orchestrator's read of CI.

## MAJOR

None demonstrated.

## MINOR

**M1. A spindle sheet now reads the run, and its apex is not guarded. DEMONSTRATED at the presentation; whether a wrong verdict follows, could not tell. Class: code (scope wider than argued).**
- `shared_run` reads "on any chart"; `periodic()` lists `Surface::Spindle`, and a `General`/`Projected`/`Fitted` row is a `Form::Row` on any chart. On main no run of two shared edges was read on a spindle (`ruled_run` asked a cylinder or a cone, `walls_run` a torus's wall images).
- `chart_regular` (`injective.rs:11321`) names a cone and a sphere and answers `true` for a spindle, whose chart collapses at its apexes.
- Probe `review_a_run_beside_a_spindles_apex`: on the lemon `SpindleSheet::fixture(-0.5, 1)` (apex at `v = π/3`), two straight-angle rows 0.005 below the apex are presented as one run on `R = (−0.02, 0.02) × (1.0412, 1.0472)`, up to the apex, and on `… × (1.0412, 1.0572)`, past the chart's end. The same shape on a sphere is `Local` (the author's pole row).
- The unit's own doc gives the reason a run needs the guard ("on the collapsed row its columns are one point"), and that reason holds on a spindle. The row, the PR body and the brief all describe the scope as a sphere and a torus; none names a spindle.
- No body is known to reach it (not measured). Either exclude a spindle from `shared_run` or give `chart_regular` its arm, with a row.

**M2. Three pins named in the row or in doc comments do not go red on the condition they name. Class: test gap. Executed.**
- The sphere's cusp clause (`a_spheres_two_shared_arcs_that_are_no_run_are_not_read`: "Red if `curve_onward` does not ask the advance") stays green with the advance not asked (my mutant 4). The far-end check refuses that fixture first. The cylinder's cusp row does go red, and so does my probe of cusps on a sphere and a torus, so the advance is load-bearing there; the sphere row does not show it.
- "Through the pole" (`a_spheres_run_is_not_read_on_a_rectangle_reaching_a_pole`, and `shared_run`'s "is refused here") stays green with either edge's reach not asked (mutants 1, 2) and with the reach read over the middle half (13). Something before `shared_run` refuses that corner; the sentence that `reaches_under_a_turn` refuses it is unpinned and may be untrue of that fixture.
- "`R` as grown" is unpinned: asking `chart_regular` of `R` before it grows (mutant 12) turns no author row red, nor my near-pole sweep (776 runs read).

**M3. "ball ∪ tilted rod: `1v5`, `6v3` → `Embedded`" has no committed row, and it is the only real body named for a cylinder reading two shared section splines (claim 7). Class: test gap.** My own ball ∪ rod (radius 0.25, tilted 0.55 about (1, 0.3, 0), 0.12 off centre) did not reach the case: its four sphere/cylinder pairs each share one edge and refuse `Uncertified … Departure` in 3.5 s, the one-shared gap already filed. Not asked on main, so I do not say it is unchanged.

## NOTE

- **N0 (claim 9, doc).** The row's "What moved" table says the two whole solids moved to `Embedded`, and the text under it says they were measured whole only with a second scope lifted. I asked both whole on this head, as the gate asks them (depth 40, 65,536 pairs): ball ∪ donut about (1,1,0) `Embedded` in 656 s, donut ∪ ball `Embedded` in 658 s. So the table is true of the head; the row and the PR body can now say so without the caveat.
- **N1 (claim 1, doc).** `reaches_under_a_turn` reads each edge over its own span. For a read edge whose row extends past its span (a harmonic, a focal row, a wall image) `through_of` continues the span past the vertex, and `graph_read`'s runs are cut over that longer span. That the continuation stays under a turn rests on the row's kind (`through_of`'s half-turn cap on an angle parameter), not on the reach. `shared_run`'s "it asks what the chart's copies need, not which surface or curve it is" is true of the other edge and of a row with no form past its span, and not of this one. By inspection; no misreading follows.
- **N2 (claim 6).** A both-shared corner whose read edge extends past its span and whose other edge is decided onto the face's side is read alone (`graph_read`, `leaves == Face && !th.stops`), and that path does not ask `chart_regular`. The doc says only the run needs it. I could not tell whether the reason given separates the two.
- **N3 (claim 10).** `apart`'s copies a turn either side are pinned by one direct row, `apart_reads_the_copies_a_turn_either_side`, and by no presentation row: with one copy fewer on either side, or none (mutants 11, 16, 17), every other row of `injective::` I ran and all five of my sweeps are unchanged. On two edges that close on each other the far-end and monotone checks refuse a cell a turn wide before `apart` is asked.
- **N4.** `chart_regular` on a sphere is strict at the pole's latitude and no wider: a rectangle to `π/2 − 1e-9` passes. As on main for the line corner.
- **N5 (partner).** My partner probe on spline rows (288 cell pairs, four charts) never certified a same-side partner, and never certified an across partner either, so it shows nothing for the positive. The author's sphere rows certify across with projected circle rows.

## The claims

1. **Held**, with N1. `curve_onward`/`runs` take from each edge: a finite hull on the column axis (`runs`), each run's reach on the other axis under a turn (so the copy nearest the cell and one either side cover `R`, which spans under a turn and holds the cell's middle: a copy two turns off starts more than a turn from it). A torus's diagonal copies are a column lift from `runs` read at three copies across. The lift of the other edge moves its boxes rigidly. Sweeps: 0 wrong on a torus over both axes.
2. **Held.** Sweeps over closed sections cut in two, cells from 1e-4 to 7 rad either side of the vertex, a third with the vertex 1e-9 to 1e-3 inside one side: widest `R` read 5.32 rad; nothing a turn wide was read; no column held two copies of the section (0 of 210k).
3. **Held by inspection**, not attacked by a body. A box that does not certify reads as the whole line and is refused; an all-NaN hull is refused. A mixed NaN box would be skipped by `f64::min`, but `ChartCurve::at` does not return one as far as I read. Branch continuity of a projected row's pieces is the mint's; not re-derived.
4. **Held.** 2,304 cells about cusps at eight tilts to the axes (0, 1e-12 … 1.2 rad, each quarter turn), sphere and torus: the corner reads `Curve` in all 192, and no cell reads a run. With the advance not asked, runs are read.
5. **Held.** See the verdict. Outer and inner sense both (`plus` either way); the side matched in every cell. A real body of my own placement (donut turned 0.55 about (0.4, 1, 0.3), moved (−0.08, 0.06, 0.05)): both section pairs `Embedded` (134 s, 251 s), a union of two transversal surfaces, so the right verdict.
6. **Held on a sphere** (776 runs near a pole, none with `R` at it); **falsified for "every chart with a collapse"** by M1; N2 open.
7. **Partly.** Fixtures reach it (my cylinder sweep is spline rows: 1,246 runs, 0 wrong); no committed row names a body (M3). Beyond the turn, what `ruled_run` refused and is now read: non-conic carriers on a cylinder and a cone, any two readable rows on a torus (not only two wall images), a sphere, and a spindle (M1). Tightened: the read edge's reach is now asked, which `ruled_run` did not ask.
8. **Held** at point enclosures: the other arc and the read arc over π … 2π − 1e-12 on a cylinder, a cone and a torus read on the head wherever main's predicate did (27 + 16 cases). Brackets not tried.
9. **Held.** The row goes red (`Uncertified … Edge 4v3, Departure`, 45 s) with a sphere reading no run, and with a torus reading none. Whole solids: N0, both true of the head.
10. Author's ten re-run by their descriptions, each red on a named row; mine below.
11. **Held as far as tested.** Second runs and the far vertex coming into `R` are in the sweeps (0 wrong). Nearly tangent partners not built.
12. M2, N0, N1, and Style below. The four rows filed read as measured; I re-measured none of them.

## Mutants (rows red, by name; filter of 216 rows around the unit)

| mutant | red |
|---|---|
| 1 read edge's reach | `sphere_run_rows::a_spheres_two_shared_arcs_that_are_no_run_are_not_read` |
| 2 other edge's reach | the same; `a_cylinders_…_under_a_turn_only`; `a_cones_…_under_a_turn_only`; `a_toruss_two_shared_walls_over_a_turn_read_no_run` |
| 3 decided lean admitted | the same sphere row; `a_corner_of_two_shared_arcs_is_read_at_a_straight_angle_alone`; `a_toruss_corner_of_two_shared_wall_images_is_read_as_one_run`; `two_shared_arcs_of_two_circles_are_not_read_as_one` |
| 4 advance not asked | `a_cylinders_two_shared_arcs_meeting_at_a_cusp_are_refused_at_the_vertex`; `a_wedge_whose_other_arc_leaves_against_the_run_refuses_typed`; my cusp probe. **Not** the sphere row |
| 5 `R` a turn wide | `a_run_a_turn_long_in_the_cell_is_not_read` |
| 6 read edge's other runs | `a_spheres_run_past_a_turn_together_is_read_only_off_its_other_runs` |
| 7 other edge's other runs | `a_wedge_whose_other_arc_comes_back_into_r_is_read_by_no_run` (a torus wall fixture; no sphere or spline row) |
| 8 poles | `a_spheres_run_is_not_read_on_a_rectangle_reaching_a_pole` |
| 9 side flipped | 12 rows, the sphere's three among them |
| 10 no lift of the other edge | 5 rows, the sphere's past-a-turn row among them |
| 11, 16, 17 `apart` one copy fewer, or none | `apart_reads_the_copies_a_turn_either_side` only |
| 12 pole asked before `R` grows | **none** |
| 13 reach over the middle half | as mutant 2 |
| 14 lift off by a turn in `u` (vertex check off) | 12 rows |
| 15 lift off by a turn in `v` | `a_runs_junction_…`, `a_wedge_of_two_wall_images_is_read_over_u`, `a_wedge_whose_other_arc_comes_back_into_r_…` |
| 20, 21 sphere / torus reads no run | the slow row |

Two rows of `chord_join::torus_ring_rows` fail in the bare binary with no mutant (run outside nextest); not this unit's.

## Style

Exercised: Q1 (prose and symbol sweeps for the retired name and the by-kind premise), Q2, Q3 (by mutants), Q4, Q5, Q6, Q7. **Q8 not done**: `injective.rs` is 74,359 lines; I read the regions the brief names and `sphere_run_rows.rs` whole.

- **Q1, sure.** `injective.rs:12983` `walls_run`, `:14270` `alone_run`, `:13062` `under_a_turn`, `:13051` `conic_arc`: the unit retires "under a turn by the edge's kind" for two shared edges and leaves the same premise standing for a torus's one-shared wedge and for a vertex shared alone. Three spellings of one question now (`under_a_turn` on a parameter, `reaches_under_a_turn` on a chart, `whole_turn` on a rectangle). A fix that closes one instance of a by-kind premise; the class is the other two.
- **Q2, likely.** `injective.rs:18483` `runs_on` now admits every `OnShared::Both` corner on the comment "which the corner's reading asked". Before, `graph_read` asked `ruled_run` itself. Nothing in `graph_read` holds that `reading_in` was the door.
- **Q3, sure.** M2's three. Also `a_spheres_run_presents_the_faces_part_of_the_cell` samples 4 cases of 8 points at the default effort and passes on 3 of 4 presented. It does go red on a flipped side. My sweep of the same claim is 49,000 points in 18 s.
- **Q4, sure.** `crates/sweep/tests/self_intersection_proves_injectivity.rs:11025`, `:12028`, `:12243` still cite `ruled_run`, which is gone. The doc rotted; the rows are right. `work/STATUS.md:766` carries the sphere row's old title ("ruled_run does not claim it") on an issue the unit says is now read at the presentation; generated, so it follows the row's title.
- **Q5, likely.** `shared_run`'s doc promises a reading by need and not by kind; N1 and M1 are the two places the code is by kind after all (the continued span) or wider than the need argued (a spindle).
- **Q6, likely.** The per-cell cost is disclosed and filed (`embedwalk/every-cell-…`). `reaches_under_a_turn` adds 2 × 64 boxes to every `reading_in` of such a corner, asked afresh in every cell; the row says so. Scheduled only as an open issue with no priority.
- **Q7, unsure.** `reaches_under_a_turn` is a fact of the edge and the chart, constant over a walk, computed inside the per-cell reading; I would have kept it with the lifted edge. The span guard `(t1 − t0).is_finite() && t0 < t1` is now written in three places (`:13032`, `curve_onward`, `present_curved_as`).
- **Q2, unsure.** `chart_regular`'s doc is 60 lines defending a 5-line match, and the new paragraph adds a fourth case to it by assertion ("and no other curved reading does").

## Spec deviations

- Reported by the author: whole solids not measured on the head; 16v1 left out of the sampled check; one-shared half left to a filed row.
- Not reported: the scope reaches a spindle (M1). The read edge's reach is a new refusal on a cylinder and a cone (correct, and unremarked). The ball ∪ rod line has no row (M3).

## Rubric

- **Idiom and structure: 4.** One predicate replaces two by-kind scopes and the diff is small; `runs_on` loses its own check (Q2).
- **Test quality: 3.** Ten mutants each red on a named row, re-run and confirmed; three named conditions do not turn their rows (M2), the sampled check is 32 points, and the spindle and the rod have no row.
- **Doc and comment honesty: 3.** The argument at `shared_run` is checkable and held under attack; the row's table states whole solids its author had not measured on the head (true, as it turns out), "not which surface or curve" is not true of a continued span, and two "red if" sentences are false.

## What I executed, against only read

Executed (opt-level 1, one target dir outside the checkout):
- The author's 9 sphere rows on the head: green.
- My rows (`presentation_rows::section_run_review_rows`, `focal_rows::review_rows`): five oracle sweeps (sphere 1,245 runs / 49,218 points; near a pole 776 / 30,407; cylinder 1,246 / 49,367; torus about `u` 1,245 / 49,350; torus about `v` 1,156 / 31,063), cusps, arcs near a whole turn on three charts, the spindle, partners. My first torus oracle was wrong (it invented a band height) and reported 31 points; corrected, 0.
- 19 mutants by environment switch over 216 rows, four of them over my sweeps and one over 777 `injective::` rows.
- Sweep: the slow row under mutants 20 and 21; my own donut placement, pair by pair; my own rod; both whole solids on the head.
- Results not given above: own donut placement, both section pairs `Embedded`; own rod, four pairs `Uncertified` (one-shared); whole solids as in N0.

Only read: `reach_of`/`bounds`/`ChartCurve::at` for claim 3; the projected row's piece placement; `certify_pair` and `beside_curve` beyond what the probes drive; DESIGN.md "A side" (unchanged by the unit, and the unit changes no ratified sentence); hosted CI.

