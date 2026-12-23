# Review: PR 10148 at fc8ea0e28a5cb0bc1c90e47aabcd7745f1d3309f

**Verdict: APPROVE-WITH-FIXES.** I found no wrong side of the trim and no leaf certified that should not be. The change does what it was opened for. Two rows are red that were green or absent on main (findings 1, 2). The guarantee that `until` carries is no longer held by any row (finding 3). I wrote a row for it.

## Findings

**1. MAJOR, DEMONSTRATED (red row; sure). The PR turns a slow-set row red.**
`geom-brep curve_face::rows::every_door_name_carries_a_listed_prefix` fails at the head and passes on f173a0cc.
- The PR deletes `stretch.rs`'s `decided_past`. `crates/geom-brep/src/curve_face/rows.rs:555` still lists it as a name carrier, and `:612` still expects the indirect site `stretch.rs: decided_past: name`.
- The row is in the slow set (`.config/nextest.toml:2715`), so the fast set is green over it. The diff does not edit `rows.rs`, so the per-PR slow selection should not pick it up either (read off that file's header, not run). It would be main's red at the nightly.
- Reproduce: `cargo test -p geom-brep --lib every_door_name`.
- Fix: strike the two entries.

**2. MAJOR, DEMONSTRATED (red row; sure). A new row is red at ε 1e-6.**
`each_of_two_crossings_is_read_against_the_edge_beside_it` (`face_reading_rows.rs`) fails with `CAD_TOLERANCE_EPS=1e-6` and passes at the default and at 1e-12.
- The kernel's answer is right ("In"). The row's own position check, `< 1e-3 * a`, is not scaled by the band. At 15 zero bands over, the crossing moves 3.2e-4 m and the check allows 5e-5.
- `ci.yml:590-598` runs eps-sensitive files that a diff touches at 1e-6.
- The other four new or rewritten `topo` rows pass at 1e-6 and 1e-12.

**3. MAJOR (test strength), DEMONSTRATED (mutant stays green; sure). No row holds "a meeting past the crossing's own stretch is dropped".**
Mutant: in `on_the_trim`, `Between::Leaves` read as `Stays`, at both uses of `until`. All 40 rows of `face_reading_rows` stay green.
- `part_about` now cuts the second crossing off in every one of them, so `until` never has to answer `Leaves` for the row to pass.
- This is what the old `…past_a_dip_the_probes_step_over` held through its tuning, and what the rewrite lost (claim 12).
- The code is right. The mutant is a real wrong answer: a crossing deep inside the face reads "edge".
- **My row, for the fix pass to keep:** `a_dip_the_doubled_points_step_over_is_told_by_the_way_there`, on `scalar/review-trim-window` (16058ad77c, one commit on the frozen head). A circle stands 10.5 zero bands over the face, with points asked at 0.7 and 1.4 half chords, at `f64` and at a point `Interval`. Green at the head at ε 1e-6, 1e-9 and 1e-12. Red under the mutant at all three ("edge").
- Prose now false in the same file:
  - the Mutant lines of `a_crossing_is_told_apart_from_the_curves_next_crossing_on_the_trim`, `each_of_two_crossings_…` and `a_member_unread_past_the_crossings_stretch_…`, and the first Mutant of `an_edge_met_past_the_crossings_stretch_…`;
  - `each_of_two_crossings_…`: "The pass meets both edges for each crossing, so only the way between tells them apart";
  - `a_crossing_is_not_read_as_a_meeting_past_a_dip`: "only the way there tells the two apart".

**4. MINOR, DEMONSTRATED (measured; sure). The part's length does enter the record, so a leaf can still part or escalate by where the doubling lands.**
No answer rests on an end, but logged questions do.
- *Parted, nothing undecided.* A line at sine 0.6 with 5% on the tilt, and a trim edge 27.7 to 34.8 zero bands of height past the crossing. The box reads "in" with 14 verdicts, the witness 13. The extra one is `bool_touch_edge_clear`, from a member that the longer part no longer prunes; the `bool_contact_edge` readings part before it. 3 of 1080 poses. The driver would call that `Parted`; I compared the records, not a driven document.
- *Escalated under an answer.* 47 of the 1080 read "in" with an undecided question, at trim edges 11 to 22 zero bands off, at the `f64` witness too. `curve_pair_pose_parallel`'s margin (`pose.rs`, `route`) contains half the overlap, so the part's length.
- *The clearest case:* sine 1e-3, edge 15.7 zero bands off. The question is undecided where the line runs 0.3 m each way, and nothing is undecided where it runs 0.37 or 0.5. Only the far end of the edge differs.
- Main left an escalation on 1023 of the same 1080, so this is a large gain and not a regression. It deserves a tracker row, and a sentence in F60 and at `part_about`, which say only "No answer rests on where an end lands".

**5. MINOR, DEMONSTRATED (sure). Two statements in the PR body are wrong as general claims.**
- "every crossing that this PR answers leaves none on the node": in my two-crossing sweep, 446 of 4668 box readings answer over an undecided question (main 1540).
- The zeros in the "newly refuse" table: over a box ±3 zero bands of height, with the circle 40 over, 42 crossings that main answers now refuse. No leaf is lost, since main left 29 to 93 undecided questions on each. The body should say so.

**6. MINOR, DEMONSTRATED (mutant green) and by inspection (likely). The contact probes' place on the record is pinned by nothing.**
`stretch.rs` now says "Every probe is a question of the body, recorded as one". Taking the chord probes off reds 2 rows, `a_box_whose_members_part_over_the_stretch_escalates` among them. Taking the edge-contact probes of `stretch` off reds nothing: not `geom-brep`'s `curve_` tests (one unrelated fuzz red, finding 8), nor `topo`'s face-reading, stretch and carrier-touch rows. The argument is the same for both, so the claim looks right and is half pinned.

**7. MINOR, BY INSPECTION (likely). The sweep missed a search of the same shape.**
`crates/geom-brep/src/curve_face/composite/walk.rs`, `closed`: on the shallow arm each end not decided past the band steps outward (`WIDENINGS`), and every step is a `decide` under `spline_composite_bracket_band`. The bracket rests on the last ends only, so the earlier undecided ones stay on the node under an answer. The bisection and the `Joined` halving after it do the same. It is taken only at rounded scalars, so it touches the witness's record and not an `Interval` leaf's. It belongs on the two-searches row.

**8. NOTE, DEMONSTRATED (sure). A red that is not this PR's.**
`conic_quadric::ladder_lane_fuzz::the_forced_ladder_contradicts_no_oracle` is red with `CAD_FUZZ_SEED=0x81d7d7ad35c2664d CAD_FUZZ_EFFORT=1`, on f173a0cc too: a certified answer that the oracle contradicts at ε 1e-12. I saw no tracker row by file name.

**9. NOTE. The body's Verification section is empty** ("filled in when it ends"), and the hosted jobs at the frozen head are skipped, with `gate ok` green over them. The PR is a draft.

## Claims

1. **Held.** An end is a point decided off, so a certified `Stays` past it is impossible, and turning an `Undecided` there into "dropped" is right. In 4668 box readings (circle over a plane, 7 × 7 trim places, both crossings, 6 boxes), no definite answer disagreed with any of 25 members read at `f64`. On a spindle's sheet or a spline the part is the whole span, which is what main read too, so the 37 refusals do not come back relative to main (by inspection).
2. **Held, by inspection.** The four distances and the cone's elevation are 1-Lipschitz and zero on the surface, so a definite sign over an enclosure is off at every member. A straddle is undecided and ends nothing. The cone is read as the double cone, exact at every point.
3. **Confirmed as a real residue** (finding 4). Not the case the unit was opened for: the undecided probes are gone.
4. **Held.** Deleted probes chose a window only. With `part_about`'s probes put back on the log, the ±0.025 tilted cut is refused `SliverTerminal { curve_face_end_run_at }`, so they are the whole cause. The box from 5 to 25 zero bands still refuses with its escalation on the record. Reading an undecided stretch as `Leaves` reds 8 rows, as `Stays` 2.
5. **Code held, rows not** (finding 3). Dips of 5, 9, 11, 14, 21 and 40 zero bands, with trim edges at −15 to 40 at both crossings, all read soundly.
6. **Chord held, contact unpinned** (finding 6). Another search: finding 7.
7. **Held, with an omission.** The record and samples are dropped by `detached`, and no `decide_flagged` site moves. The `disallowed_methods` reason stays true. F60 should add that logged margins contain the part's length.
8. **Held, by inspection.** The part is ascending whatever the span's sense, the radius is the greatest speed over it, and a member goes only where decided clear. The rational-spline exception is disclosed and has a row.
9. **Held in size.** A waving cubic through a plane, opt 0, one run: 78 to 119 µs for each trim reading against main's 90 to 99, beside 2.7 to 18 ms for its `cross`. I did not run the tour.
10. **It passes** at 1e-6, 1e-9 and 1e-12, unchanged. `curve_pair_pose_parallel` is on scale **by the poses the row asks**. The part's length is set by doubling against the band and does not scale. The row's crossings stand far from every trim edge, so no member reaches the router. That last step is inferred; reading the whole span brings back the 2.0e-5 deviation. A twin with a crossing near its trim could go red again. The closing note should say this.
11. **Held but for finding 1.** No other reader of `near`. The README's principle is unchanged and only its "Today" sentence moved, so no sign-off is owed. `decision_words` and the audit agree with the code. I did not check `editor-core`'s decision counts beyond the rows below.
12. **Partly falsified** (finding 3). An end at an undecided point: 8 red. Doubling from the far end: 2. Left end dropped: 1. Right end dropped: 2. Whole span: 2. The last point read on taken as the end: 5. Probes logged: 3 or more.
13. **Held for what I sampled.** The four tilted-cut rows, `boss_union`, `crossing_slots`, `die_pips`, `plate_param`, `kiss_carry`, the four plate rows named on the SPLICE row, and the gather row: all green. `geom-brep` fast set 3371 of 3371. `topo` fast set 5825 of 5825 (that run carried my probes and row).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **(sure) Mutant lines are claims nothing re-runs.** Finding 3 is five stale ones from a single change of window. Any row here whose Mutant line names a rule downstream of the window is suspect. I would look at the whole file (Q3, Q4).
- **(sure) "No answer rests on where an end lands" is argued in four places**: `part_about`'s doc, the `expect` reason, F60 and the PR body. All four leave out the record (Q2).
- **(likely) Two walks out from a crossing now live side by side**: `reach_toward` steps from the band and doubles, `part_about` halves from the span's end. They ask nearly the same thing with different constants. The second makes the points depend on the edge's length, which is finding 4's clearest case. Stepping from the band would not (Q1, Q7).
- **(likely) `PART_HALVINGS = 40` is justified by a kilometre span and reads no ε.** On a longer span, or at a finer ε, the first point is already far past the band. That is sound, but the part is then longer than it need be (Q7).
- **(unsure) `part_about` builds a `Vec` of up to forty parameters each way** to walk it backwards, where most are never asked (Q7).
- **(sure) `on_the_trim`'s doc has a ragged re-wrap** ("closest point there is" / "not decided apart from it"), and its paragraph on reading the span whole defends an alternative that is not in the code (Q2).
- **(sure) F60's list has a stray blank line** before its last bullet, and its "Rows" omit the one row that would hold `until` (Q5).

## Executed

- Builds of the head and of f173a0cc, each with its own target directory; probes and env-switched mutants added to the head's working tree only.
- Both fast sets, the rows named above, the twins row with `--features probe`, 13 mutants, and two sweeps (4668 and 1080 box readings) on both trees.
- Gates on the rows branch: reader-door-catches, read-door, bounds-allowlist, escalation-discards, all green. `work.py lint` is ok on the head.

**Not executed:** the tour, `die_composed_tour`, `cut_cylinder`, the rest of the slow sets, clippy, a sweep on a wall, cone or spline face, and a driven document for finding 4.

## Deviations

- **The edge is not read whole** (disclosed): better than the first form.
- **K samples dropped** (disclosed): better, and E6-conformant, since the doubling sets those margins.
- **`end_root` and `line_patch` left** (disclosed): they have a row. Add `composite/walk.rs`.
- **Silent:** the old dip row's guarantee was lost in the rewrite (finding 3), and the part's length reaches the record (finding 4). Each owes a fix or a row.
