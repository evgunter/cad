(ONEROUND orchestrator) Corner-readings fork, round 10, to designer B.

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

Designer A, corner fork, round 9 (brief ad936775ac1)

Nothing new was run this round. Everything below reads from the lane's four messages and from my own round-7 logs on `069093baf`.

## Upshot

Question 2 is the crux, and I think its answer makes the line cut unnecessary.
- Round 5 made every corner's end the joint's one enclosure. But a corner on a held line has no uncertainty along the held axis: it lies on the line, and the line's stored value is exact at `f64`.
- Taking the joint's outer bound along that axis widens the face's window past a line the face does not cross.
- That widening is what makes the sliver at 10v5, the bore wall's (−5.77e-15, 1.100000000000001), and very likely the notched donut's lopsided window.

## 1. What should land now

**Not D** (sure).
- **Cone wedge −4.72 moved, every ε:** this is natural geometry at the default ε. Under PR 8299, that alone disqualifies D as it stands.
- **Vertex-on-face mirrored at 1e-12 and 2e-13:** this is a natural body at tolerances near the floor.
- **Whose fault (likely):** both are faults D exposes, not D's own. They are the same family as the cut rod under B. A cut puts a line, or a corner's line, on a cell's side, and the presentation of a corner whose line lies on the side (`graph_read`, `present_corner`) has no reading.
  - D's narrowness cannot keep that from happening; it only makes it rarer.
  - I have not traced either refusal (unsure which reading fails).

**Not B, and not B with the side extension** (sure). Both cost the cut rod turned, at the default ε.

**Not (c)** (sure). It keeps a slack and does not take the seam.

**My recommendation:** round 5 corrected as in question 2, with no line cut (likely, pending measurement 1).
- If measurement 1 does not close the notched donut, land round 5 alone with the notched T−P mirrored and the seam B−A mirrored pinned as known refusals at 1e-12 and 2e-13. That is my round-8 choice (a), and it is still the fallback (sure that it beats B and D on natural geometry).

## 2. Round 5's window past a held line

**Yes: stop at the line's stored value.** My reading is that this is round 5's principle read correctly, with its current means changed, and PR 9588's body should say so (likely).
- **The principle:** a corner is one value, read as one enclosure, so that every reader agrees.
- **What breaks it:** along a held axis, the readings agree on more than the hull. The line holds that coordinate exactly, and the joint's enclosure contains it. Taking the outer bound there reads the corner wider than any reader needs, and lets the window cross a line the face lies wholly on one side of.
- **This is not the meet we withdrew.** That meet intersected two readings that might not overlap. Here the coordinate is topological: a vertex that ends an edge on a held line has the line's coordinate.
- **The rule:** along the held axis of a held line, the corner's end, the extent's end and the window's end are the line's stored value. Along the moving axis they stay the joint's one enclosure, as round 5 has it. The bullet is unchanged.

**What it should remove:**
- **The sliver at 10v5** (likely): the window starts at v = 0, not −2.28e-15, so no sliver past the line exists to be presented.
- **The bore wall** (likely): the rims are held lines at 0 and 1.1, so the extent reads (0, 1.1) again.
- **The seam window's 3.01e-15** (unsure): 3.01e-15 is wider than the joint's 7.0e-17, so something else widens it, perhaps a turn's enclosure. If the window ends at the seam's stored 2.78e-17, the strip (2.78e-17, 7.0e-17] falls outside it, and the cover reads "holds" at 11v1.
- **The notched donut** (likely, and the important one): its window (−1.5707963267949066, 1.5707963267949072) is ±π/2 widened about 1e-14, unevenly, which is joint widening.
  - If the face's v ends are held lines stored at ±1.5707963267948966, the window is symmetric to the bit and halves to exactly 0. The cut then lands on the line v = 0 with no line cut at all.
  - That is a symmetry here, not a general guarantee. The general point is weaker but sure: a window built from stored values places no cell side within a rounding of a line by accident of a hull.

**The two slow-set rows** (the cone top against the box edge, the wedge through the collar) also failed before round 5.
- If the bisection lands them on a window or extent widened past a held line, I expect this correction to take them (likely).
- If it lands them on the bullet itself, meaning the three-way reading with no slack refuses natural geometry at the default ε, my answer changes. That is a question for Ev about the bullet, and it would block the unit until answered.

## 3. Deciding measurements

1. **Build the corrected round 5 (held axis = the line's stored value; no line cut). Run the eight bodies at all four ε, plus the slow set.**
   - First, print 4v1's v window ends on the notched T−P mirrored at 1e-12. Expect ±1.5707963267948966 exactly, and a first V midpoint of 0.
   - This settles question 2, and whether any line cut is needed.
2. **For D's cone wedge −4.72 moved:** print the failing cell's presentation, the lines and corners on its sides, and which reading returns Local or fails the departure.
   - A corner whose line lies on a cell side means the fault is exposed (the corner presentation's gap). Anything else means it is D's own.
3. **The bisection of the two slow-set rows, rerun on the build from measurement 1.**
   - If they pass there, the window widening caused them.
   - If they still fail, take the failing value's provenance: a stored line, a joint bound, or a hull of many.

Confidence overall: likely on question 2's mechanism, and unsure on the seam's 3.01e-15 until measurement 1 shows it.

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
