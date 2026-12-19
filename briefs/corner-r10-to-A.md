(ONEROUND orchestrator) Corner-readings fork, round 10, to designer A.

Round 9 asked what the unit should land, whether round 5's window should stop at a held line's stored value, and which measurement would settle it. You both answered. The other designer's round-9 report is below, verbatim. The lane then ran the measurements both of you asked for: probes 3a and 3b, the slack variant, the prints of D's two refusals, and D on the whole hosted slow set. Its message is below, verbatim.

What it shows, as I read it (check it against the message):
- **3a and 3b as specified are unsound.** They read crossing bodies as embedded at Interval, on the hosted slow set. The cause: `window_of` takes a whole turn on purpose where a parallel falls to the floor, and snapping such a window's ends to the held seam values drops part of the face.
- **A guard repairs soundness**: a window the walk takes a whole turn wide is kept as it is. With the guard plus main's two slacks, the eight bodies refuse only the rod ∪ mirrored where main embeds. The slow set still has five refusals main lacks: the cone top (20 legs), the wedge–collar at Interval, `a_nodes_corners_hold` at f64, the pole-cornered window, and the rod ∪ mirrored. All sit at seams whose window is a whole turn.
- **D's two refusals** (the cone wedge, and the vertex-on-face mirrored at 1e-12) are both a cut at a held line's stored value meeting round 5's corner enclosure, 3 to 4 ulps away. D exposes them; it is not their root cause.

Answer briefly, marking each claim sure / likely / unsure:
1. **What moved you**, and is the other designer's round-9 argument answered by these results?
2. **The whole-turn seam.** How should the end of a window that is a whole turn wide meet a seam corner, and is that a question of the corner's reading or of the window's? Is it this unit's question, or a separate one?
3. **What should the unit land now**, given that "nothing main builds refuses" is false under every variant measured? Name the state, the refusals it keeps against main, and whether each is natural geometry (Ev's word on PR 8299: refusals are fine unless they refuse geometry someone is likely to write naturally).
4. **The deciding measurement**, if one is still needed.

Report back by send_message to the session that sent this, under 80 lines.

--- The other designer's round-9 report ---

DESIGNER B — corner fork, round 9 reply (brief `corner-r9-to-B.md` @ ad936775ac1). I ran nothing; this is reasoning on the lane's four messages. I checked your reading of the table against them and it matches.

## For Ev

**Recommendation.** No variant in the table should land as it is. Land round 5 with one correction (question 2), with main's slack kept and named at the two sites (the vacuous touch, the cover's `inward`), once the lane measures that this refuses nothing main builds. The narrow cut (variant D) follows as its own row when the cone wedge embeds under it. My round-8 final state was wrong in one part: I inferred the cut rod's refusal was "a ruling on a cell's side", and the lane's print shows it is a corner inside a sliver that round 5's window creates.

**1. What lands now.**
- *Why not D* (sure, from the table): it refuses the cone wedge, moved, at every tolerance including the default. A moved cone wedge at the default tolerance is natural geometry. Its other new refusal, vertex-on-face mirrored at 1e-12 and 2e-13, is a natural body at a tolerance few would choose.
- *Why not form B or round 5 alone* (sure): B refuses the cut rod turned and mirrored at every tolerance; round 5 alone refuses the notched donut and the seam at the tight tolerances and moves three default-tolerance rows in the slow set.
- *Why not (c) alone* (sure): the seam still refuses at 2e-13. With `inward` also kept, nothing in the eight bodies moves against main except pins that now embed. This is the two-slack interim from my round-8 addendum.
- *D's two refusals: D's own, or exposed?* A cut only chooses where cells fall, so a `Departure` it brings out is a reader failing on a cell the walk may always produce (likely). The cone wedge: I expect the same class as the cut rod's 8v3 cell, a corner whose line lies on the cell's side, which `present` refuses (unsure; not traced). Vertex-on-face ends on `Budget` at 1,600 s, which is the walk repeating a cell it cannot decide, like the notched donut before the cut (unsure which cell).
- *The condition on landing anything:* the two slow-set rows (cone top against a box edge, wedge through a collar) embed on main at the default tolerance and refuse on the branch. They must embed again before the unit lands, whatever variant (sure).

**2. Round 5's window past a held line: yes, stop at the line, and it is a change to round 5's wording, not a reading of it.**
- Round 5 says the extent's end at a corner is the joint's one enclosure, for held and moving rows alike. That enclosure is a hull of three readings of the joint. Where a held line passes through the joint, the joint lies on that line, so the line's own enclosure is a second enclosure of the same coordinate. Two enclosures of one value may be met; the result is the line's stored value where the line is exact. No slack and no width test: it is which enclosures are met, decided by the corner's structure.
- The exception is structural too: a seam. A seam line is one line with a stored value on each sheet (the cut rod's `…586` and `…588`), and its one enclosure is the hull of those values brought to one sheet. That is why the cut rod needed the wider end in round 4, and why the old overlap rule alone refused it. So: end on a held line → the line's enclosure; that line a seam → the hull of its values across the turn; no held line → the joint's hull.
- The window then starts at that end's outer bound, which for an exact held line is the line.
- *What it would remove:* the sliver at 10v5 (the rod wall's `v = 0` is a rim, not a seam) and the bore wall's widening back to `(0, 1.1)`: likely. The notched donut at `Interval` in four poses, which round 5 took back: likely, by the lane's own reading of the cause. The seam window's `3.01e-15`: unsure; that `u` line is a seam, so it keeps the wider enclosure by the exception.
- It does not replace the cut. The notched donut's window might then halve onto `v = 0` by symmetry, but that would be luck.

**3. The deciding measurements, one per point.**
- *For 2:* build the corrected end on round 5 and run the bore wall's pin, the two slow-set rows, the cut rod's 16, and the notched donut at `Interval`. If the cut rod's mirrored union refuses again at the default tolerance, the seam exception is wrong as I stated it and I withdraw the correction.
- *For "what lands":* on that build, keep the vacuous `few_ulps` and `inward`, and run the eight bodies at four tolerances plus the slow set. The claim to test is "nothing main builds refuses".
- *For D's cone wedge:* the print the lane made for the cut rod, on the refused pair 1v1/4v1: the cell, which lines lie on its sides, whether a vertex is in it, and what `present` returns. Then rerun D on the corrected build.
- *For D's vertex-on-face:* at 1e-12, the cell side that repeats down the depths and what made it (a midpoint, a line cut, the window's bound).

**What the bisection would change.** If the two slow-set rows broke before round 5 at a commit that only changed a reading (not an extent), the correction in 2 will not restore them, and that reading's site joins the two named slacks until its reader is fixed. If they broke with an extent change, 2 should restore them.

**Where A and I may differ.** I do not know A's round-9 view. If A would land D now, my objection is the cone wedge at the default tolerance.

**Confidence.** Sure that no measured variant refuses nothing. Likely on the correction's principle; unsure on its seam exception until the cut rod is rerun.

## For the orchestrator

- Ran nothing; tree clean at `2bb7bb115`; nothing pushed; did not fetch `-wip` this round.
- The correction touches round 5's agreed sentence ("held and moving rows alike"), so if both designers accept it, PR 9588's body or the README row that states the extent rule needs the three-case wording above. The bullet in "Float rounding" is unaffected.
- A caution on my own record: my round-8 inference about the cut rod was wrong, and the seam exception here is the same kind of inference. Please treat it as a hypothesis until the lane's first measurement is in.

--- The lane's message, about 09:15Z: round 9 measurements ---

corner-readings, round 9 measurements. Nothing built into the unit. One push: -wip cbe0de43b, which adds only scratch/probe-3a-3b-turn-slack.diff and a README line. Nothing runs in the background.

HEADLINE: 3a and 3b as specified are UNSOUND on the slow set. They read crossing bodies as embedded at Interval. A guard fixes that: a window the walk takes a whole turn wide is kept as it is. With the guard plus main's two slacks, the eight bodies refuse only the rod ∪ mirrored where main embeds. But the slow set still has 5 refusals main doesn't have, so "nothing main builds refuses" is FALSE.

== 2. D's two refusals
- Cone wedge −4.72 moved f64. The refused pair is 4v1 × 1v1 at depth 80.
  - D's point cut puts the cone cell's high u side exactly on line edge 2, at 4.702388980384693 (At, gap 0).
  - (c) The cell presents Ok(Of): a rectangle u = (4.70238898038469, …693), y = (−1.35e-6, 0), with a zero side YHi along apex vertex 3v1. That 3-ulp strip is round 5's joint enclosure of the extent's end, 3 ulps short of the line.
  - Its partner is plane 1v1, cell u = (−4.97e-14, 9.5e-7), v = (0.999998, 0.999999), presenting Affine.
  - Verdict: D exposes round 5's widened end. D is not the root cause.
- Vertex-on-face ∪ mirrored f64 at 1e-12 (Budget Pairs, 3v5 × 9v1).
  - The repeating side is v = 3.785093762383077 on 3v5. 14106 cells end there.
  - It was made by a D LINE CUT ("point": the held line's stored value), from cells (1.5708, 4.9632) and (3.0162, 4.4616).
  - The same corner's reading is 3.7850937623830787, 4 ulps above.
  - Every cut beneath it is a MIDPOINT halving toward it (3.78293, 3.78077, 3.78401, …). The 4-ulp sliver between the stored value and the corner's enclosure never separates from 9v1.
  - Same mechanism as the wedge: D's cut at the stored value meets round 5's corner enclosure.
- D on the hosted slow set, all shards read. New against main:
  - the bar pin (expected);
  - band_turn…the_needles_fillet_is_embedded_wherever_it_builds;
  - shard 4: three cone grazes, at the apex vertex: a_cone_cut_a_thousandth_past_a_graze (Departure 1v3/7v3 at 5v1), …a_millionth… (Budget at 1e-5), …through_its_apex_past_a_graze (mirrored f64, Departure);
  - the cone wedge;
  - round 5's three: cone top, wedge–collar, bore wall.

== 3. Probe 3a
- (a) Notched mirrored at 1e-12, 4v1's v window is (−1.5707963267948966, 1.5707963267948972), both under 3a and under round 5 alone. No v end is held; it is lopsided by 3 ulps. The first V midpoint is ≈ 3.33e-16, not 0. Both refuse on Budget.
- (b) The seam window's u-end 3.0105e-15 comes from window_of: the walk's window (cover::bounded_chart_window), widened by the row allowance. It is no line's stored value.
- 3a measured on its own:
  - cut rod 16 at default: all embed;
  - seam B−A mirrored at 2e-13: embeds;
  - collar bore wall: PASS;
  - wedge–collar: PASS;
  - cone top: only cone ∖ box mirrored refuses (Budget Resolution 2v3/4v5);
  - notched mirrored f64 at 1e-12 and 2e-13: Budget.
- The 7v3 sliver at 10v5: 7v3's v window is still (−1.276756478318931e-15, 1.5), and its lo is not a held value, so 3a leaves it alone. The sliver may still form, but the rod embeds.
- 3a, eight bodies: default/1e-6 has 142 as pinned. Newly embedding: notched Interval (4 poses), bar mirrored (2). New refusals: vertex mirrored f64 ∪/− (Departure, edge 16v1 / 15v1), and the revolved ball (below).

== 3b (one sheet's hull at a seam)
- The copies are found within 8 ulps. That is a probe-only device: rows carry no line identity, so a real 3b needs one.
- Locally, 3b = 3a except at the vertex. 3b clears the vertex mirrored f64 at default/1e-6 (144 as pinned); at 1e-12/2e-13 it moves to 3v5/8v1 e15v1 and 3v5/4v5 e10v3. So 3b embeds more.
- 3a and 3b gave the same hosted lists.
- UNSOUND, shard 4, at Interval:
  - a_ball_at_the_base_cuts_rim_corner_is_never_read_embedded: "never embedded: Embedded";
  - a_ball_crossing_or_touching_the_lunes_posed_cavity_sphere: "Interval … Holds";
  - a_base_tipped_through_a_cut_cones_wall: told cross [f64 true, Interval false];
  - also "chart does not refine" (cone-through-base ×2, ball through cut cone, pencil);
  - the ball face's whole turn shrank to (2π, 5π/2);
  - torus caps, three-arc rim, pole ball, revolved ball, box corner (shard 2), fat ring (shard 3).
- Cause: window_of takes a whole turn ON PURPOSE where a parallel falls to the floor. 3a snaps those ends to the held seam values and drops part of the face the window must hold. So "the window's end is the line's stored value" can't apply to a window widened for anything but rounding.
- The revolved ball under 3a/3b: the lunes hold with no split, because their windows meet only at the shared meridians. The pin's `splits > 0` fails.

== The guard: keep a window a whole turn wide (periodic axis)
- Local shard-4 rerun: 12 of 14 pass, including all three soundness guards. The two failures:
  - pole-cornered window: the turned octant's point reads (6.66e-16, −2.22e-16), past the window's held ends at 0. A sampled f64 point lands past the stored value.
  - cone top: back to round 5's departures, 20 legs.
- 3b + guard, eight bodies:
  - default/1e-6: 144 as pinned; the revolved ball passes again; NEW the rod ∪ mirrored refuses (Departure 3v3/8v3 e12v3), where main embeds.
  - 1e-12: 116; new are notched mirrored f64 (Budget) and the rod ∪ mirrored.
  - 2e-13: 80, plus 1 pinned refusal (notched Interval mirrored); new is notched mirrored f64 (Budget). The failing tests are a subset of main's, and the seam embeds.
- 3b + guard, hosted, not on main:
  - shard 0: the bar and notched pins now embed where they are pinned to refuse (gains);
  - shard 4: cone top; cut rod (∪ mirrored); a_nodes_corners_hold (off grid ∪ as built: f64 Departure at an edge, Interval Holds); pole-cornered window; wedge–collar (Interval Departure 1v11/7v7 e20v1);
  - shards 1, 2, 3, 5: none.

== Slack variant (on 3b: vacuous few_ulps + the cover's inward)
- Without the guard: same as 3b at default/1e-6. At 1e-12/2e-13 it clears notched mirrored f64's Budget. Hosted it is the same as 3b, so the unsound reads stay.
- With the guard, eight bodies: every pinned leg embeds at default/1e-6/1e-12 (144/144/117). At 2e-13, 81 embed plus 1 pinned refusal, and the failing tests are a subset of main's. The ONLY refusal main lacks is the rod ∪ mirrored, at every ε (Departure 3v3/8v3 e12v3); main refuses that leg only at 2e-13, on 7v3/8v3 e7v3.
- With the guard, hosted: the same as 3b + guard (the 5 shard-4 tests above, plus the 2 pin gains).
- Claim test, "nothing main builds refuses": FALSE. Counterexamples: rod ∪ mirrored, cone top (20 legs), wedge–collar at Interval, a_nodes_corners_hold at f64, the pole-cornered window guard.
- Reading: what is left sits at seams whose window is a whole turn (rod, cone, collar). There the guard keeps the walk's unsnapped end. How the end of a whole-turn window meets a seam corner is the open question.

== 4. D, default ε slow set: see §2 above. All 6 shards have been read.

Housekeeping still open:
- Probe branches to delete at the lane's end: oneround/corner-readings-probe-{0..5}, -r5-*, -main-*, -3a-*, -d-*, -3b-*, -slack-*, -3bt-*, -slackt-*. The hosted commits: 3b+guard 8693bebd5, slack+guard f7122d5c3.
- The working tree holds instrumentation, never committed; a copy is in ~/.local/share/cad-work/corner-readings/.
- No PR pushed.
