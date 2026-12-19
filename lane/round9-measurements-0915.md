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
