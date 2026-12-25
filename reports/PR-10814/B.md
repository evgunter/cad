
## Verdict: APPROVE-WITH-FIXES

For ordinary corners and edges the change does what it says: a random survey found no wrong answer there. Horns are not right. A horn (a corner whose own two bounds touch), or a face that is all but one, still gives silent wrong answers both ways, and one pose is a regression. Fix 1 and 2 before merge. If you choose not to, narrow the PR's horn claim, file a P0 row, and still fix the regression in 2.

Probes: `review/10814-X` at `f8a568738b`, `crates/topo/src/census/arc_interiors/x_rows.rs`. The `x()` and `X_OLD` switches in `touch_arc.rs` and `census.rs` are mutant switches, not for main. The probe tests print tables and do not assert.
I saw nothing of the other reviewer's work, and no `analysis/` branch.

## Findings

**1. MAJOR. DEMONSTRATED, sure. A kiss beside a horn whose vertex is off the extremum reads as shared, silently, by every reader.**
`census.rs:2484` (`ray_pair`), `:2398` (`Corner::holds`).
- Cause: a ray that leaves the *opposite* way from the horn's bounds gets `Unread`. The match in `holds` has no arm for (turn `Ordered`, `Unread`, `Unread`), so it falls to `wedge_holds_tied`, which reads the ray against each bound by tangents. Off the extremum those two tangents are in reversed order, so a thin wedge opposite the horn reads as inside.
- Pose (angle, left-turning curvature, at `c+v`): x = √(1.8ε/1.5). Horn from (2.5x, −2.5) to (x, −1). The other face lies above a straight edge through the same point at slope m·x. The true overlap is nil.
- For m = 1.05, 1.2, 1.5, 1.8, 2.1 and 2.4, both orders, at ε 1e-9: `cones_meet` Ok(true), `in_overlap_closure` Some(true), vertex pass Some(true), `face_interiors_meet` Ok(true). `cones_meet` says the same at 1e-6 and 1.37e-12.
- It reads the same by the tangents, so it is not a regression. But it is the row's P0 failure (contact dropped, false witness), and the PR says the horn is mended. `a_horn_at_a_touch_…` puts the tip only at the exact extremum, so it cannot see this.
- `boolean` stands vertices at a touch's reported point (`a-slits-division-stands-a-vertex-at-a-touchs-reported-point`), so such a tip looks reachable. I did not build one end to end.

**2. MAJOR. DEMONSTRATED at `cones_meet`, sure. An overlap with a face that is all but a horn reads as apart, and one such pose is new with this PR.**
`census.rs:2557-2584` (`same`), `:2398`.
- *Regression:* edge (0, κ 0) against a corner from (0, 0) to (7.443e-6, −4.0537). Now Ok(false) in both orders; by the tangents Ok(true). The ray opposite the horn reads zero against both bounds, so it is "not inside". The middle used to answer, and is now skipped because one pair is `Ordered`.
- *Not new, same cause:* edge (π, 0) against a corner from (0, 0.588) to (0, 0). That is an exact tangency with no off-extremum vertex.
- So the doc's argument for skipping the middle ("two bounds that touch are two bounds…") holds for exact readings, not for these.
- Returning `TwoRays` for opposite rays is **not** the fix. I tried it: it breaks the `(Unread, Ordered, Unread)` arms of `holds`, turns the joint row red, and gives 28 new wrong readings on plain corners.

**3. MINOR. DEMONSTRATED, sure. Skipping the middle past a `Refused` pair costs refusals and buys nothing I could find.**
`census.rs:2584`. Two half planes on one side of nearly tangent edges (1 to ~10ε deep) share material whichever way the tie goes, and the middle is far inside both; the answer is now "unread", where the tangents gave the right one.
With `Refused` dropped from `apart` and `Ordered` kept, over 4,000 draws: plain "unread" falls from 328 to 182, no new wrong answer, and every author row stays green, slow ones included. The PR discloses the refusal, but not that it is avoidable.

**4. MINOR. DEMONSTRATED, sure. Four parts are held by no row**, slow rows included. Each survives being switched off:
- the "one horn twice" early return (`:2605`);
- `middle`'s all-but-a-horn arm (`:2448`);
- `holds`' `Along` arms;
- `Refused` in `apart` (finding 3).
The PR body says one mutant of seventeen survives. My set is not the author's, so this adds to that claim rather than refuting it.

**5. MINOR. BY-INSPECTION, sure. The README loses its gap marker.**
`crates/geom-brep/README.md`, "A touch is an arc", says such a question is "never" answered "by the directions at the point". The PR removes the *Not yet* there while filing a P1 row for readers that still do that (`fate.rs`, `slit.rs`, the split's cones, `link.rs`). CLAUDE.md wants that row linked beside the rule.

**6. NOTE. DEMONSTRATED, sure. Large carriers tilted within the band mostly refuse.**
Arc of length L, planes tilted by up to 0.5ε/L: about 70% undecided at R/L ≥ 100, about 50% at 10–100. With negligible tilt, none. It never fell back to tangents, so it is safe, but "Verdicts that move" does not name it.

**7. NOTE, sure. No hosted test ran on this head.**
The PR is a draft: every test, lint and interval job is `skipped`, and "gate ok" is green over nothing. The evidence is the author's local runs and what is below.

## Claims
1. **Held** for plain corners and edges; **fell** for horns (1, 2). Survey at ε 1e-9 only, lines and circles. Ellipses only through the author's rows, which pass at three ε.
2. **Held.** No wrong answer on plain corners, and switching it off turns the joint row red.
3. **Fell** (2), and is too broad for `Refused` (3).
4. **Held**, by reading the proof: a proved pair leaves the band before it could turn parallel. No counterexample in the survey.
5. **Not settled in general.** 3,000 circle/ellipse pairs, asked at a shallow crossing opposite the near-touch: none wrongly claimed for depths of 5ε to 50ε. I did not probe the filed row's slanted-tip poses.
6. **Fell** (1).
7. **Not settled.** The author's row passes and its mutant is red. By inspection the line branch uses the same `holds`, so 1 should reach a horn against a line contact.
8. **Partly fell** (3, 6). Ellipses that nearly touch elsewhere were not tried.
9. **Held** for two circles at `Interval`: 1,500 boxes at three ε, 0 disagreements with sampled members, 43 undecided, all at the widest box. Lines, ellipses and whole bodies at `Interval` not run.
10. **Held as far as probed.** Old and new `reads` agreed on about 3,000 random pairs and 1,200 middles beside a split. My poses never hit the changed branch, so its new answers rest on the author's row, which its mutant does turn red.
11. **Fell.** Missing: the regression in 2, the tilted carriers in 6.
12. **Not settled.** The search found the same readers the row names. I built no pose for `fate`, `slit`, `section_cones` or `link`, so I cannot say whether one is a silent wrong answer.
13. **Partly fell** (4; the horn row's premise in 1). Red when switched off: line contact, the bound that answers alone, middles beside a touch, unread by tangents, opposite ways, end passed over, first parameter alone, the angle proof, carriers over spans, the overlap door's `about`. The `alike` check survives, as the author says.
14. **Partly fell**: 5, the `corners_meet` doc in 2, and "a horn is ordered the same way" in the PR body.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not Q6 or Q8 in any depth.
- **(matters most) `RayPair::Unread` means four things**: two lines, opposite ways, proved at an angle, out of every arc. `TwoRays` already exists for "decided apart", and finding 1 lives in that conflation. `census.rs:2484`. Sure. (Q7)
- **(matters most) `Corner::holds` is a second dispatch in front of `wedge_holds_tied`'s own**, and the two disagree about which tied triples are special. Likely the class behind 1 and 2. (Q1)
- `overlap.rs` and `census.rs` each have a `corners_meet` with different ladders; only the census's learnt about touches. Sure. (Q1)
- `RayPair`'s docs in `validate.rs` still describe tier 3 only (`Refused`: "tier 3 refused their tie"); the census now uses it for "a touch may hold the point". Sure. (Q4)
- The six-probe table with hand-placed `flipped` calls is easy to get wrong and hard to check by eye. Unsure. (Q7)
- The horn row is a premise that leaves out the failing case. Sure. (Q3)
- `holding` takes a slice of one or two parameters, where the count changes the meaning. Unsure. (Q7)

## Ratings
- Idiom and structure: **3**. One home for the touch (`touch_arc::about`) is a real gain; two layers of corner dispatch are not.
- Test quality: **4**. Four readers, both orders, three ε, and most parts have a red mutant; the horn premise and the four unheld parts cost it.
- Honesty of docs and comments: **4**. Limits, stale mutants and unrun suites are stated plainly; the horn claim and the README marker are not right.

## Deviations from the row
- Reported: carriers met whole instead of `AtEnd` carrying the arc. The reason given is sound.
- Silent: none beyond 5 and 11.

## What I ran
- Author's rows at ε 1e-9, 1e-6 and 1.37e-12: 30 of 30 at each. (These and the timings used a build from before my probes compiled in.)
- Each new or edited fast row alone: 174 ms at most.
- 16 mutants on the fast rows; the four unheld ones on the slow rows too.
- Corner survey: 2 × 4,000 draws, both orders, against a polar oracle that uses no tangent at the point. On plain shapes it flagged 3 poses (6 readings). I checked them by hand: the sides cross 10–25ε deep further out, so they are oracle artefacts.
- 530 sweep rows chosen by name (touch, tangent, kiss, overlap, flush, horn, 4704, 4831): 524 pass. 5 are red on the merge base too, with the same panics: `an_hourglass_touches_at_the_apex_alone`, `the_sphere_capped_tube_turned_within_a_hair_of_aligned`, `review_4781_touch_pairs_every_op`, `near_misses_answer_by_the_closed_form_distance`, `two_disjoint_solids_with_nearly_touching_tori_refuse_their_union`. 1 passed 20 minutes on both and is not settled: `a_rod_turned_in_the_tangent_plane_builds_in_every_order`.
- Docs of topo and geom-brep with the gate's lints and all features: clean, on my branch. `work.py lint`: clean.

## Not checked
Full fast sets, the rest of sweep, editor-core, demos, Python, `scripts/doc-gate.sh` itself, clippy, `run-gates.sh`, the random survey at other ε, splines beyond the author's row, faces on curved carriers, and an end-to-end body for 1 or 2.

