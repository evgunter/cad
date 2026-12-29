# Review of PR 12076 at 6f81ce54d84 (merge base b472db9be35)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no wrong body and nothing that main builds and this head refuses. The fixes are tracker, claims and rows: the azimuth arm is reached by ordinary drawn prisms, an open P1 row describes exactly those, and the PR says that nothing reaches it.

## How it was measured

Two probe programs of mine (`crates/step-import/examples/probe12076.rs`, `probe12076_ext.rs`), the same source built on head and on the merge base. References are my own: the moved outline from the exact line/circle and circle/circle crossings, volume by Gauss quadrature (Pappus; the wedge and flat-cut areas in closed form), and, for full turns and unmoved prisms, each corner itself: its distance from both moved walls and from their exact crossing (40 digits). That matters, since volume is second order in a near-tangent corner's place.

Turned families: smooth, creased (1e-13 to 1e-2, both signs), tiny pieces between creases, tiny radius beside a huge one with thin walls, rims used up to 1e-9 of the wall, domes on the axis with a crease, 2-side wedges. Sealed, and opened at floor and top.

| ε | tree | built and right | refused where my reference has a body | refused where it has none | operand does not build |
|---|---|---|---|---|---|
| 1e-9 | main | 644 | 1790 | 1436 | 245 |
| 1e-9 | head | 2054 | 380 | 1436 | 245 |
| 1e-6 | main | 870 | 1474 | 1333 | 306 |
| 1e-6 | head | 1980 | 364 | 1333 | 306 |
| 1.37e-12 | main | 1110 | 1229 | 1408 | 308 |
| 1.37e-12 | head | 1999 | 340 | 1408 | 308 |

(At 1.37e-12 two more built on both trees where my reference called the joint parted; I did not trace them.) No body was wrong by volume on either tree, and compared case by case none went from built to refused.

Prisms with one arc of a quarter turn, a crease at each end, extruded (150 seeds an ε; native, read back, moved): native sealed at 1e-9, 73 of 114 on main, 112 of 114 here.

## MAJOR

None.

## MINOR

**M1. The azimuth arm is reached by drawn bodies, an open P1 row is about them, and the PR says otherwise.** Sure, DEMONSTRATED.
`offset_axial.rs::solve_corner`, one-meridian arm. The body says "No drawn profile I tried reaches that arm, because the profile gate refuses a flat that shallow, so its test is on the solver." A plate with one rounded corner, its line off tangent by some 1e-8 to 1e-4, passes the gate and reaches the arm. On main it refuses there ("the two azimuths stand the same distance ...", or in band). On this head it builds, at the right volume, with its corner in place.
- This is `work/shell/a-prism-with-a-joint-a-hair-off-tangent-does-not-shell.md` (P1, open, filed by PR 10868's review), whose bodies are `sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs`. It arrived in this branch with the merge of 10868. The PR neither closes, narrows nor mentions it.
- At that row's own wall, 0.002, my prisms build 110 of 116 at 1e-9, 113 of 125 at 1e-6 and 126 of 127 at 1.37e-12. Of those left at 1e-9, five of the six I read have an arc of radius 0.0020 to four figures (the wall uses it up); two of the refusals are still "two azimuths stand the same distance" (seeds 172, 186).
- What is owed: a door-built prism row, that tracker row answered with its own bodies measured, and the sentence corrected. I did not run the row's own sketches.

**M2. Four pieces of the change survive every row I ran.** Sure, DEMONSTRATED (table under claim 9; hosted probe run 52432824487).
- `smooth(i, j)`, the gate that lets only two *smooth* circles carry a corner: replaced by `true`, nothing goes red. `two_arcs_that_meet_at_an_angle_refuse` uses 0.2 rad, where the image is far off anyway. Without the gate a crease of about 1e-5 to 1e-4 would answer an image off its crossing. This is the stated rule for arcs, and nothing pins it.
- The `EdgeDescription::OnPair` arm of `tangent_pairs`: removed, nothing goes red. I did not find out what door-built body needs it.
- `first.unwrap_or_else(carry)`, the third bullet of `solve_pairs`' doc ("any pair whose crossing does not resolve"): removed, nothing goes red. `an_unresolved_pair_answers_the_corner_it_carries` says "red where an unresolved pair ... refuses", but its gap of 8e-12 is inside the band, so the near-tangent arm answers it first. 120 outlines of nearly collinear straight pieces gave the same outcome counts on both trees, so I found no body for it either.
- The azimuth's carry: only one solver row goes red, and no body (see M1).

**M3. The volume rows cannot see which side the corner is on.** Sure, DEMONSTRATED.
With the root's side flipped, no row of `shell_smooth_joints` goes red, the 300 ε crease included, though that row's doc says its cavity's corner "is the crossing beside the tangent point". The same holds with the scale `√((r′+D′)/(r+D))` dropped. What catches the side is the solver rows and `shell_curved_mouth::a_dome_short_of_tangent_shells_at_its_upper_root`, which predates this PR; the scale is caught by solver rows alone. The body rows prove "builds, at the volume", and not "the corner is right". Reading the cavity's vertices would prove both.

**M4. Two arcs at a crease still refuse with words that are not true.** Sure, DEMONSTRATED; disclosed in the tracker, not in the code.
"no offset point ... they are nearly tangent, parallel, or they miss" is said of two moved arcs that cross. It is by far the commonest refusal left in my creased families, from creases of about 1e-8 up at ε = 1e-9. The PR narrows the row and raises it to P1, which is right, but it also pins this refusal in a new test and leaves the text. There is no way out in it either (the not-yet ending).

## NOTE

**N1. "Within ε of the true crossing" does not hold where the moves differ by less than ε.** Sure, DEMONSTRATED. The corner is within ε of both surfaces, which is weaker near tangency. With `offset_charts_together`: moves 7.9e-10 apart at ε = 1e-9 put it 4.7e-5 from the exact crossing, and 8.8e-7 apart at 1e-6 put it 5.4e-4 off. The volume stayed at most 0.22 of ε over the surface. Main placed one such corner on its crossing (`mix-crease12`, now 1.1e-5 off; volume moved 5.9e-9, 0.18 of ε·area). The PR body's line-and-circle wording ("off the circle by at most ...") is right; the clause for two circles is limited to a joint inside the band. I would not change the code. No shell makes such moves: they are 0 or one thickness.

**N2. The framing that the single-face offset and the draft reach this solver is not so.** Likely, BY-INSPECTION. `offset_charts_together_staged` has one caller outside its file, `shell.rs`. The public door `offset_charts_together` is the other way in. Unlike moves come from it and from openings.

**N3. Stale citations of `tangent_foot`, which is gone.** Sure. In open rows: `axial-corner-nearly-tangent-refusal-has-no-row.md:17` (the premise sentence above the PR's own addition), `axial-corner-solves-no-circle-circle-pair.md:21`, `a-prism-with-a-joint-a-hair-off-tangent-does-not-shell.md:58`, `opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth.md:31`, `work/lever/unsourced-levers-await-a-source.md:142`.

**N4. Rims used up.** Sure. The body's 98 of 98 is for its own range. Past it the shell refuses honestly: a remainder under ε at `RadiusFloor`, under 10 ε at `RadiusMint::Offset`, and at 1.2e-8 to 1.6e-8 (ε = 1e-9) `DescriptionUncertified` with the second-order tangency in band. Main refuses all of these too.

**N5. The author's own probes on this head are red**, in `shell_tolerance_chain`, `a_spiric_cut_far_off_...`, `a_drilled_rod_read_back_shells`, `a_corner_reads_only_its_own_sectors`. Likely inherited, BY-INSPECTION: a source gate naming two files this diff does not touch, quadrature pads, and a STEP import that fails before any shell. I did not run them on main. The PR is a draft and its full gate was skipped on this head.

## The claims

1. **No wrong body: held.** The families above, plus sub-cases asked for: joints on the axis, S-curves, arcs tangent on the inside, tiny beside huge, small pieces that creases use up, wedges ending in a dome (52 of 60 built; 14 on main), and a third face, an axis-parallel flat cut across the smooth joints (24 built right, 9 on main; the 17 left refuse at `TogetherAxialEdge`, an edge and not the corner; this run hit its time limit). `f64` only; no interval lane.
2. **The right corner: held for equal moves, fell as worded for unequal ones.** Equal moves, 4,312 corners of the six families at the three ε: each is on both walls to 2.3e-12 or better, and within 1.7e-10 of the exact crossing wherever the two roots stand apart by over 1e-6. (That last figure is the conditioning of the crossing: at 1.37e-12 it is more than ε, while the same corners are on both walls to 5.1e-14.) My first reference gave offsets up to 1.2e-3 here. They were my error: a short arc with a sagitta under the band is stored as a straight piece, two arcs of one circle keep no vertex, and my small-crease shift was first order only. None was the code's. Prisms read back from STEP at ε = 1e-6 stand up to 1.03e-6 from the drawn crossing, on main as well: the import moves them. Sub-ε differences: N1. Moves that differ by more part, cross or refuse correctly; the commonest refusal is the honest tie between two symmetric roots.
3. **Nothing lost: held.** Of the 6,338 answers that main builds, over all of my families and mixes, 0 are refused here. Volumes that moved came nearer my reference (`short149`: main 6.5e-10 off, head 2e-14), save N1.
4. **One rule or two: sound, and they do differ.** At one crease of 1e-7 at ε = 1e-9, a line and an arc shell and two arcs refuse. No wrong answer comes of it. There should be one rule, and the way to it is the circle-circle crossing: the pair of moved circles has a radical line, so the line-and-circle rule serves both, and `smooth` goes. That is the row already raised to P1.
5. **The azimuth arm: right, and the claim that nothing reaches it fell** (M1). Checked by corner and volume on prisms, native, read back and moved.
6. **The refusals: partly fell** (M4). The others that I read say what is true.
7. **The merge with PR 10868: held in the code, not in the tracker.** Its `tangent_pairs` change is kept and extended by `OnPair`; no row of `offset_axial` from it is lost, and `a_shallow_cut_is_not_carried_at_its_old_azimuth` keeps its numbers through a shared helper. The rule "only a stated touch is carried" became "a gap in the band whose image is on the plane", which is sound. The P1 row that came with it is M1.
8. **Read back from STEP: held.** Smooth: 62 of 62 that main refused now build at each source, all equal to the native answer (1e-9). Creased and domed: the same outcomes as native, less the bodies whose import or export refuses. Also the same for a turned and moved body, and for one moved and then read back.
9. **The rows go red: partly.** Red rows by mutant, of 14 solver rows, 30 `sweep` rows (`shell_smooth_joints`, `shell_curved_mouth`, `sf2b_axial`) and the STEP row, ε = 1e-9:

| mutant | solver | sweep | STEP |
|---|---|---|---|
| none | 0 | 0 | 0 |
| root's side flipped | 3 | 1 (old dome row) | 0 |
| the foot instead | 3 | 2 | 0 |
| scale dropped | 2 | 0 | 0 |
| image, not the crossing | 2 | 1 (old dome row) | 0 |
| length always zero | 3 | 1 | 0 |
| length 1000 times too strict | 3 | 1 | 0 |
| old corner for two circles | 1 | 3 | 1 |
| two circles never | 0 | 3 | 1 |
| two circles always | 0 | 0 | 0 |
| `OnPair` dropped | 0 | 0 | 0 |
| line and circle never near | 1 | 0 | 0 |
| nearness on the least band | 2 | 0 | 0 |
| no late carry | 0 | 0 | 0 |
| azimuth not carried | 1 | 0 | 0 |
| azimuth's side flipped | 1 | 0 | 0 |

   "Line and circle never near" leaves every body row green at 1e-9, since the late carry then answers most. The wedge row goes red with the two-circle mutants and none of the line-and-circle ones. The tour's bulb I did not run; by argument its joints are exactly smooth, so its volume cannot see the side or the scale.
10. **The rows closed: held, with M1 and N3.** The three closed are answered, and the narrowed one rightly. The audit's three table rows and F107 say what the code does. F107's "holds whichever way the choice went" is true of the surfaces and not of the place (N1).

## Deviations

- Silent: the prism row (M1). Silent: the azimuth arm drops an in-band reading of the carried corner and goes on (`let Ok(Some(p))`), where the profile solve keeps it.
- Reported: `cap_pair_corner` still reads the sine and no longer answers the foot; two arcs at an angle; the counts taken before the last two merges. My counts on this head agree with their direction.

## Rubric

- Idiom and structure: **3**. The decision on a length is right and small; `solve_pairs`' closure is hard to follow and has two rules for one question.
- Test quality: **3**. Good closed forms over many outlines, but the corner is not read, and four branches are unpinned.
- Doc and comment honesty: **3**. Candid on limits; one false claim of unreachability, and a test's "red where" that does not hold.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Lightly: Q5, Q8. The first three matter most. Line numbers are those of the frozen head.

1. **Two rules for "is this joint smooth"** (Q1, sure). `crates/topo/src/offset_axial.rs:2799-2801`, `:1954`. `solve_pairs`: `near_tangent(r - |d|)` for a line and a circle, `!crosses && smooth(i, j)` for two circles, the second fed by a fan walk and a list `keys` kept "in step with `profiles`" by hand. A profile that carried its key would need no such comment. Class: a fact about a value carried beside it by position.
2. **`carried_corner` is two functions** (Q7, sure). `crates/topo/src/offset_axial.rs:2699-2731`. It computes the image, decides on it, and for a line and a circle throws it away and builds another point from `old`. The name and the headline describe only the second half. Class: a decision and a construction under one name.
3. **The closure in `solve_pairs`** (Q7, likely). `crates/topo/src/offset_axial.rs:2798-2814`. `near`, `first`, `crossing`, `unresolved`, then `first.unwrap_or_else(carry)`: the order of answers can only be read by tracing. Whether a pair is a line and a circle is asked by `line_circle` and again by `transversality(..).is_some()`.
4. **In-band readings are treated differently in twin arms** (Q1, likely). `crates/topo/src/offset_axial.rs:2301` against `:2814`. The azimuth swallows the carry's `Err`; the profile keeps it. A user is then told of another predicate. Class: `let Ok(Some(..))` over a decision, which drops an in-band reading silently.
5. **`cap_pair_corner` and the azimuth still spell their own solve** (Q1, unsure). `crates/topo/src/offset_axial.rs:2410`, `:2323-2324`. The azimuth's far-from-tangent path is a line and a circle too, with `acos`, `atan2` and its own branch choice, beside `roots`, `nearest` and `branch`. The PR says "the same function answers it" of the near half only.
6. **Three test files build the same turned outline** (Q1, likely): `crates/sweep/tests/shell_smooth_joints.rs:92` and `:204`, `crates/step-import/tests/a_smooth_joint_read_back_shells.rs:19`, and the tour's bulb. Class: test outlines with no shared home in `sweep::test_support`.
7. **Comments run long** (Q2, likely). `crates/topo/src/offset_axial.rs:2699`, `:2746-2756`, `:2300`. `carried_corner` and `solve_pairs` each argue the same root-of-a-rounding case that the module doc argues; the azimuth arm argues it a third time.
8. **A premise left behind** (Q4, sure): the five file:line citations in N3. Class: tracker rows that name a private function, which a rename or removal leaves false.
9. **A disclosed gap with no row** (Q6, unsure): `crates/topo/src/offset_axial.rs:2410`. "`cap_pair_corner` still reads the sine". I saw no tracker row for it in the diff.

## What was run, and what was not

Run here: both probe programs on both trees at the three ε, about 45,000 lines of answers. The corner check of claim 2 ran on head alone, after the baseline build was deleted. Hosted: one `probe.yml` run on this branch (52432824487, red by design, since each mutant row reports by failing).
Not run: the tour, the workspace battery, the interval lane, clippy and the gates, PR 10868's own sketches, main's state on N5's reds. Not settled: a body that needs `OnPair`; the size of the crease at which two arcs begin to refuse, read only from samples.

The mutant commit on this branch changes `offset_axial.rs` behind an environment variable, for the probe alone. It is not for merging.

**Isolation.** One glimpse: a search for `tangent_foot` over `docs/` printed the row of PR 5032 from `docs/dual-review-log/` and `docs/DUAL-REVIEW-LOG.md`. It concerns another change, and I used nothing from it. I also saw, in the list of files changed by PR 10868, the name of its row under `docs/opus-first-log/`, and did not open it.

Start 2026-12-29 01:40 UTC, end 04:25 UTC, of which some 45 minutes were waits for the build slot. Tokens, each message id once, up to the writing of this line: input 166, output 94,348, cache write 2,490,760, cache read 15,131,966.
