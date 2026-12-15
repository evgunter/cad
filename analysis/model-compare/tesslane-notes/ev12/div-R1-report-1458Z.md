(review-division-first) REPORT — PR 9351 at frozen head e59df31466 (branch had not moved), base c717fb3e60. ~165 min.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR demonstrated. Conditional on the gate: I resolved the check runs on e59df31466 myself — `gate ok` failure through `slow set` alone (60/63; the 3 named rows), lint / budget meter / test (app: mesh 474/474 twice) / closure / merge ref green. I built the base and ran the 3 rows there: same 3 red, d9 digests identical (pinned_wedge fba5609fdc2b9c4a, corner_pinned_through_three ac62579558e13fb5), collapsed-rows digest list identical to the hosted head log.
The 14 first-parent non-merge commits are all the unit's. No forbidden branch, PR thread or other reviewer's material was read or glimpsed.

**Row pushed:** `tesslane/review-division-first` @ 0bdbbb9103 (cut from the frozen head; `one_division::a_run_whose_charts_start_or_wind_differently_reads_one_division`, 1.24 s alone in debug, listed in the slow set). fmt clean, passes on the head; clippy and check-slow-set-names NOT run on it (the names script did not finish in 5 min here; I stopped it).

**Findings**
- MINOR-1 · test gap · DEMONSTRATED · `division.rs` `runs` (Map). "Every face of the run reads that one division in its own chart" is unpinned. Mutant: a face's sense dropped (`sign: ma.sign`) → 0 of the unit's 40 rows red (division::tests, one_division, trimmed means/box rows, memo key row, patch_memo). Mutant: every map the identity (`mb = ma`) → only the should-panic half of `a_run_is_read_from_its_least_face_and_a_second_route_must_agree` reds (its expected panic stops coming); no row that meshes a body notices. Every run in the author's rows has one chart origin and one sense. My pushed row reds on both for the right reason (a rim's point inside another rim's chord).
- MINOR-2 · code · BY-INSPECTION · `division.rs` `DivisionPoint{run,k}`, `lines_at`, `settle`; `tessellate.rs` pass 2. A declined point is named by its index k, but the second chord pass settles n again with those lines absent (the run-count guard reads the lines; the lens fixpoint may add other points). Where the guard then raises n, the declined k name other angles, which are dropped with no `declinable` read. The certificate still holds every triangle, so the cost would be correction or a typed refusal. Needs a pole-wedge face in a declining run; I did not build one.
- MINOR-3 · contract · BY-INSPECTION · `division.rs` `asked` (`members.rows.contains_key(&h)` → continue). A lattice face that holds a rim's edge but is not in this run (the circle is not a v-line on it: a torus's tube circle against a pipe wall, a sphere about another axis) is skipped, and the division overwrites the chain `tighten` gave that edge. Same shape as the filed spline-face item, which names spline faces only. Not measured; on a torus the tube ask happens to equal the rim's.
- MINOR-4 · test gap · DEMONSTRATED · `tessellate.rs` `touched`. With its second loop removed (faces whose division reading changed but no chord did) all 30 rows of division::tests + one_division stay green: "laid on … no face of the run" is unpinned for a run face holding none of the moved rims.
- NOTE-5 · test · DEMONSTRATED · `the_division_reads_no_order` reverses `members.rims`; with the `by_face`/`by_edge` sorts in `runs` removed every row stays green. No row re-keys faces: the division's zero is the least-keyed face's chart zero, so the same solid keyed otherwise is divided at another phase. Whether that is "order" is the dispatcher's; T∪B against B∪T gave equal counts here, so not shown.
- NOTE-6 · code · BY-INSPECTION · `lines_at`. Clusters are read from their first member: a, b, c with a~b, b~c, a≁c become lines at a and c, and a rim owning b keeps b and takes c, two chord points under the merge apart. The text ("within … of one of them") does not decide it; `a_rims_chord_points_stand_more_than_the_merge_apart` has no such triple.
- NOTE-7 · claim · BY-INSPECTION · `lay_run` declinable. Reads each rim's piece against that rim's own bound; the run's lattices widen to the same piece with no read of their own `hu`. That is the text's letter ("on a rim piece"); the correction is what holds the cell.
- NOTE-8 · test · DEMONSTRATED · `one_division.rs` `holds_the_division`. It reads any equal-y, equal-ρ polyline as a rim and any non-boundary torus point as a lattice point. On the unmutated head it went red on my bodies twice for those reasons (a straight edge symmetric about the axis plane read as a 129° chord; two correction points at δ 0.05, az 1.2309, of 50 interior). Sound where it passes; its doc claims more than the lane promises.
- NOTE-9 · code · not falsified · `runs`/`assert_route` panic if two rims disagree past 8ε·(2π+|φa|+|φb|). Held on 5 poses (spins, tilt, a tilt 600 from the origin, turned over). Axes coaxial only within ε: not tried.

**Claims**
1 held on what I built: 270 meshings on the head, all closed, wound, replay-identical, 0 refusals/panics — 4 torus cells × 5 poses × δ {1e9, 0.1, 1e-3}; torus (2 and 4 faces, a cycle) turned / turned over ∪ and ∖ a coaxial ball, with and without a box cut; notched cone shells (2 cone faces, rims at two radii, partial arc beside full circle) × 3 poses. Not built: 3 of 4 cone notches (boolean refused), a face whose two rims have different neighbours beyond those.
2 held by inspection (`rim_of`: v-line, angle channel, circle, entry≠exit; membership `lattice_row`). Unbuilt: seam/oblique-near-rim cases.
3 partly: replay identical everywhere; 1-vs-4 threads not run by me (the hosted d9 thread row is red on the two base pins only). Order row: NOTE-5.
4 held by inspection and the author's unit rows; `LINE_RESOLUTION` → 0 reds only `two_lines_within_line_resolution…` (author's statement confirmed). Chains: NOTE-6. Opposite senses: pinned now by my row.
5 not exercised. The author's floor row hands the floor in; the real case (a two-rim short loop in a run) is unbuilt by either of us.
6 read; ends by `Means::Unread`; index mutant (declined k+1) reds 5 rows. No body found past the bound; MINOR-2, NOTE-7.
7 held by inspection: key holds means, step, merge, map, every line, carried. The re-stated memo row is true: a rim's chords are now read in the wall's chart, so the face across it moves with the wall's pcurve.
8 differential on my bodies: base 32 `FoldedTriangle` of 262, head 0 of 270; none base-meshes/head-refuses. `asked`: MINOR-3. Rims-alone mutant reds 6 rows.
9 NOT re-taken (1.5 against 2 allowances). Nothing but the unit row reads `LINE_RESOLUTION`; I found no register for the measurement.
10 NOT traced (frustum 165→166, the sliver column). Apex read: by inspection it is membership's own read, implied by "a face that lays a lattice", not stated on the page. That every moved golden is the division's: not verified.
11 above. The folding-cell rows assert closed, wound, sampled within δ, replay, volume > 0 (`check_mesh_acceptance(…, None)`), and 108 triangles — not the closed-form volume.
12 not run at other ε by me. 13 NOT measured. 
14 the two README re-wordings read as means. Stale: `tessellate.rs` `tessellate_impl`/`read_once` docs and `types.rs:196` still say "one chord more on each of its curved edges".
15 read only: order is as the author states, at most 4 layings by structure, bound at `division.rs:947` as ruled. No raised-and-declining body searched; the author's two raised rows not re-mutated.

**Spec deviations:** none found beyond the author's own (spline ask, filed). MINOR-3 is unreported.

**Rubric:** idiom and structure 3 (clear keyed/sorted style; `lay_run` 160 lines, two 9-argument functions, index-named points). Test quality 3 (dense mutation table at unit level, but the chart map, half of `touched` and the order sorts survive mutation; bodies share one chart). Doc honesty 4 (constants and untraced causes stated as such; three stale "per edge" docs).

## Style
Exercised: Q1 (prose grep + rim/guard spellings), Q3, Q4, Q5 (division.rs), Q6, Q7. Q8 NOT done: division.rs production half read end to end, its test half skimmed; trimmed.rs (8131 lines) read as diff only. Q2 partly.
- `division.rs:1036` `settle` guard vs `trimmed.rs:2968` `repeat_columns`: two spellings of #678's guard with different conditions (k≠0, merge, half-span). likely.
- `division.rs:412` `rim_of` vs `trimmed` `straight_sides` ("holds v (a rim)") vs `ruled_walk::rim_runs`: three reads of "rim"; not compared line by line. unsure.
- `tessellate.rs:673,712`, `types.rs:196`: per-edge premise the unit ended. sure.
- `tessellate.rs` `touched` doc ("no row tells the two apart") is a comment standing where a row could; MINOR-4 is its cost. likely.
- `division.rs` module doc omits the raised run's second settle and `declinable`, both in the file. likely.
- `division.rs:289` `lay`: "no row reaches it" for the fixpoint bound, stated at the site, nothing scheduled. unsure.
- Q6, disclosed and unscheduled as far as the reports say: the raised-and-declining body, the two untraced causes, `chains`' short-loop floor under a raised n+1, release cost after the merge. sure that no work item is named for them.
- Q7: points named by index (MINOR-2); `lines.clone()` per face; `owners.contains` scans. unsure.
- Class: "one reader left on the old count" — look also at `budget.rs`/meter rows and `docs/TESS-BUDGET.md` for per-edge chord counts; not swept.

**Executed:** head and base builds; 3 red rows on base; 270 head / 262 base probe meshings; 7 mutants (maps identity, sense dropped, rims alone, `touched` half, sorts, `LINE_RESOLUTION` 0, declined k+1) over 30–40 rows; my row green on head, red on two mutants. **Read only:** claims 5, 7, 9, 10, 12, 13, 15.
