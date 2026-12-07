REVIEWER DELTA REPORT, PR 8613 @ 97479a895880 (container intact; no rebuild from cold)

**Verdict on the delta: APPROVE-WITH-FIXES.** The MAJOR is closed at its cause and pinned. What is left is text: one false sentence in the PR body (F16), a few stale sentences, and one small second statement (F9). No code finding blocks.

## 1. The MAJOR (F1) — closed
- Cause and site: yes. `trimmed::loop_polygon` now takes a traversal's two ends from `Lift::joint_point` / `Lift::exit_point` and evaluates the image at interior chord parameters only (9cc85e7b82). That is the read my print showed carrying the dust.
- My differential re-run on this head against a567e859fd, same bodies, placements and δ ladder: 11,382 meshes, every one closed, wound, positive volume, sampled deviation ≤ 1.0000 δ; no refusal or panic. Rectangle faces before the split, greater / equal / fewer:
  cylinder 0 / 6,024 / 0; cone 0 / 3,600 / 0; sphere 0 / 2,849 / 61; torus 0 / 4,097 / 175; spindle 17 / 2,365 / 18. Identical to my run on 9cc85e7b82.
- Still greater: only the 17 thin-lemon wedge faces at δ 3 (bulge 0.02 and 0.002; Partial π, π+0.5, 2π−0.05; 2 → 6 or 12). Window for π+0.5: u = (0, 3.6416), v = ±0.039995, 5 columns, 0 rows; for 2π−0.05: 8 columns, 0 rows (printed on 9cc85e7b82; counts unchanged here). This is the fold cure on a base mesh that was folded, so it is page-required; see MINOR 1 for how the body states it.
- The pin: mutant of my own (both ends read off `image.eval` again) turns `a_rim_corner_is_the_lifts` red. DEMONSTRATED.

## 2. Did each fix close its finding
- F2 `on_their_rows` rows and doc: **closed.** Mutant (call removed) reds both `a_thin_lemons_poles_are_its_rows` rows at default ε. The doc states what the function does and why, and matches my measurement (lemons need it; horns and footballs do not). Your ruling to park the DESIGN question I do not contest.
- F3 floor: **closed.** Mutant (floor off) reds `a_thin_lemon_takes_one_row_where_its_steps_ask_none`. `on_one_meridian`'s unit row exists; I did not mutate that predicate.
- F4 fan census: **closed.** Mutant `n > 3` reds `boundary::tests::three_uses_of_an_identified_edge_is_the_defect`.
- F5–F7 walk shape, straight side, dead arm: **closed, one remainder.** `carried_by_a_line` is gone and `developed_runs` reads the same `straight_sides` map as the walk; `walkable` takes the polygon's singular set, so the undecided-apex arm is gone. Remainder: the shape is still parsed twice (`rim_runs` in `walkable`, then `Rows::of` with its `unreachable!`), now from one input. BY-INSPECTION.
- F8 open-loop text: **closed** (read).
- F9 route types: **half-closed**, see 3.
- F10 `walk.rs` → crate-private `boundary`: **closed.**
- F11 slit band participation: **read only at the stat**; not verified.
- F12 slit-ball row: **half-closed.** The row now says it does not read the ball face's patch; the retired property (that face meshes as the whole sphere) stays pinned by nothing. Acceptable if said so, which it is.
- F13 gate text: **closed.**
- F16 (mine): **not closed**, MINOR 1.
- F22, F14/F15 mechanics beyond item 5, F17, F18, F20, F21, W1–W3: **not reached.**

## 3. Fresh instances
- **F9, sure, BY-INSPECTION.** "Is this face a plane" is now matched twice: `tessellate::route_of` (`Surface::Plane` → `Route::Planar`) and `chords::FaceLattice::of` (`Surface::Plane` → `None`). `Lane` and `Route` both survive beside `Routes { refused }`. Also `Routes::sizes` answers `true` for a face key the table never saw, where `lane()` refused `MissingEntity`.
- **F5, likely.** As above: one input, two parses.
- **F6: none found.** One predicate (`straight_row`), one map.
- **F10, unsure.** `boundary` holds loop traversal, a triangle's side key, the fan census and the edge-curve read: four things under one name, as `walk` did.
- **Stand-downs: one.** `vacuity::stood_down` is main's (already used in geom-brep); the unit adds no second helper. Its own doc says it cannot fail, and the lemon rows guard that with an assert that the revolve refusal is one of two named classes at ε ≤ 1e-12 only.
- **`one_location_per_branch` beside `on_their_rows`: two rules, one family.** The first makes repeated entries of one vertex on a branch one chart point; the second moves a singular vertex's `v` onto its row. Different jobs, both mesh-side places for a chart point. The first's doc still says "the polygon reads each entry off its own traversal's pcurve", which the corner read made false at ends. likely.
- **F19's blind spot, checked (grep for paraphrases), sure.** Left behind: `geom-brep/src/props/curved.rs:282` still says "`mesh`'s swept-rectangle walk is the first" consumer (the report says this sentence was fixed); `mesh/tests/review_m2_pr6_walk_shapes.rs:102` (`unwrap_tie` band edges); `mesh/tests/all.rs:215` (the iso walk's side grouping); `loops_with_no_rim.rs:320–359` and `the_one_face_ball.rs:113–202` still speak of "the wrap strip" and "the strip reads", a retired-lane object.
- **New, unsure.** The chart lane's polygon builder is named `trimmed::loop_polygon`, the name of the retired `walk::loop_polygon` the item lists as gone.

## 4. New rows under Q3
All five can go red (three mutants above kill four of them; `on_one_meridian_reads_both_ends_as_one_meridian` not mutated). Timed here, release, alone in a five-test run: 0.009 to 0.070 s each. None is in the slow filter; that is right.

## 5. The census
- Every figure in the body's mesh and sweep tables matches `fixpass-mesh-compare.txt` and `fixpass-sweep-compare.txt` (the folded sweep row 5,847 = 27 + 66 + 5,751 + 3). Key, collision and one-sided counts match.
- Named with a measured cause: torus fewer (32); chart-in-both fewer and greater (four measured triples).
- Said to be unattributed: mesh rectangle cylinder fewer (69).
- My reading of those 69 and the sweep 14, BY-INSPECTION: all are walked faces (`Curved` → `Walked`, e.g. 809 → 156 on `a_tilted_tube` 3v1), and a walked face's count is its two rims' chord counts. The rims are shared with the sphere faces main moved (1502 → 357), and the one chord rule sizes a rim from its neighbour's lattice. So these follow main's change through the shared rim; a main-against-head count of one such face would settle it.
- Named by body, counts not tied in the text: rectangle sphere refused-now 19 = 18 `three_rectangles_with_a_seam…` + 1 strutted cap (at 2δ); refusal-changed 63 and cone 6, cylinder 3 are the `meridian_free_face` rows, mesh7r1, the cap and the slit ball. All consistent with the listed classes.
- Not named anywhere I found: chart torus "meshes now" 12; chart cone refusal-changed 6; chart sphere refusal-changed 15; sweep chart cylinder refusal-changed 3. NOTE.

## Findings
- **MINOR 1 (DEMONSTRATED, my print and probe), sure.** The body's F16 paragraph is false for wedges: "nothing is dropped … the one-row floor is the reason there is always a row". At δ 3 a thin-lemon wedge is not on one meridian, gets no floor, lays 5 or 8 computed columns on zero rows, and those are dropped; the face then takes a fold round. And "the thin-lemon wedges are not a greater list of their own here" reads as if none were greater: 17 are, in my probe, for the cause the body itself gives elsewhere (base folded). Say both plainly; whether `one-element-grid-axes-drop-schedule` stays closed follows.
- **MINOR 2 (BY-INSPECTION), sure.** F9's second match on the surface kind, and `sizes` silent on an unknown key.
- **MINOR 3 (BY-INSPECTION, grep), sure.** The stale sentences listed under F19, `props/curved.rs:282` first since the report claims it done.
- **NOTE 4.** Four census classes on chart-in-both faces carry no name (item 5).
- **NOTE 5.** My probe's 61 / 175 / 18 "fewer" are not reproducible from the suites because they are my bodies under an oblique placement; they are not a claim about the census. They are faces where the base's inverted window carried the dust.

Style questions exercised: Q1, Q3 (mutants), Q4, Q5; Q8 not repeated.

## Ran
Differential probe on this head (11,382 meshes); the five new rows unmutated; three mutants of my own against them (corner read off image ends; `on_their_rows` removed; floor off with census threshold at 4). Read: commits 9cc85e7b82, 06be2379c4, 0fb6025ac7, 35619c0bf6, 39533434a9, 7a034270b0 and the new test files; the PR body's census section against the committed compare files. Unread: the other nineteen commits beyond their titles, the times, the tracker rows, the render.
