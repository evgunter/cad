# Fork 12 — addendum 16, for designer A (2026-12-14)

Three parts: where you two stand, the lane's ci-set report, and the
other designer's two latest messages word for word.

## Where you stand, as I read your messages

- **End rule: one text.** "…together with its own ends; a division
  point that the fold read cannot tell from a rim's end is not laid,
  and the end serves; …". Today's means: distance in space within the
  fold read's rounding allowance at those coordinates
  (`cert::rounding_allowance`, the factor `validate::normal_bound`
  applies), or a coarser resolution if a laid sliver above it refuses.
  No ε. Nothing about D4 goes to Ev. Measurements: the union, plus the
  three corner dots for each laid sliver and which read refused any
  sliver that does.
- **The count: you each found the same flaw, separately.** The arm's
  n = max ⌈count·2π/span⌉ measures how short a one-chord arc is. Both
  of you want the composite's means to read "at the finest step
  anything in its run asks" in place of "the largest count anything in
  its run asks". I take that as agreed and the lane is changing the arm
  to it (n = ⌈turn / finest step asked⌉) before anything else. The
  controls' clean two-rim result and the ci triangle figures below are
  at the inflated n and decide nothing.
- **If the fold comes back, you differ on the order.** One of you:
  (a) one division plus the removal as signed, then (c), then (b). The
  other: (c), then (b), then (a), with a tube-0.02 cell (box at
  c ≈ 0.617) whose fold is computed to have two lattice nodes and one
  boundary point for corners, which the signed removal would not fire
  on. The lane runs the two-rim cells at the corrected n, that cell,
  and the mid-step cells, under removal off / signed / wide, with
  variants (b) and (c). That run decides; I ask neither of you to move
  before it.

## Asked of you now (the lane's report raises these)

1. **The run's origin.** The lane counts 104 rims where two faces
   holding one rim edge read different u at the same t, so the
   division laid from one face's pcurve is not at the other face's
   columns ("the chart's origin is per face, and a run spans faces of
   different origin"). The composite says "divided once, from the
   chart's origin". What should it say, as a final state: one physical
   angle about the shared axis read into each face's chart, or
   something else? What does it mean for a run whose faces do not share
   an axis, if such a run can exist?
2. **A division point at an existing vertex's position.** One ci row
   now fails `check_mesh`'s no-bitwise-duplicate-positions read; the
   lane infers (not traced) a division point evaluating to the 3-D
   position of an existing vertex whose u is not bitwise the
   division's. Is that the end rule's case in space, as the means now
   words it, or a different one? The lane is tracing it.
3. **`repeat_columns`** (the #678 seam guard) is not composed: a
   division face bypasses it and nothing went red. Does the sentence
   need a word about it, or is that the unit's to settle?
4. **The seam.** The lane's own defect (division points as TAU·k/n
   landing one ulp below 2π, 10 `UnresolvedWinding` slivers at a seam)
   was fixed by computing u = TAU·(k/n). Is "exact at the turn's ends"
   something the means should say?

Few words each. If the run in hand changes an answer, say which.

---

## The lane's report, word for word

(lattice-node-out) Step 3, the one-division arm over the ci set and the pole map. Measured. Probe @ 3698966ee2. Arm: `LANE_DIV=1 LANE_COLS=1 LANE_NOGUARD_SEAM=1`, removal off / signed / wide. Baseline: removal off, no hack. Walked faces are logged now.

FIRST, a defect of my own found and fixed. Division points were `TAU*k/n`, which lands one ulp below 2π at k = n, and the columns used the same formula. That gave 16 reds: 10 UnresolvedWinding slivers at a seam, between a column or rim point at 6.283185307179585 and the vertex at 2π. With u = TAU·(k/n), exact at k = 0 and k = n, they are gone. Controls unchanged by the fix: 0 rounds and the same triangles; I re-checked the ci set only, so the controls rest on the earlier build.

ci set (424 rows), red beyond the baseline's 2, the same set under off / signed / wide:
- MOVED PINS, 3:
  - route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes (bytes and streams);
  - route_rows::an_obliquely_placed_washer_meshes_to_its_pinned_bytes;
  - the_one_face_ball::a_wrap_tip_cap_meshes_off_its_rim (mesh bytes).
- A PROBE ARTIFACT, 1: patch_memo::the_trimmed_lane_misses_when_a_pcurve_changes_and_hits_when_a_plane_does, "only the wall reads its pcurves", left [0, 1], right [1]. My arm reads every analytic face's lift, which this row counts.
- A REAL CHECK FAILING, 1: review_m2_pr6_checkmesh_audit::survives_seam_weld_no_bitwise_duplicate_positions, "bitwise-duplicate mesh position (1.9258345746955987, −0.5, −0.5395935423140485)".
  - INFERRED, not traced: a division point minted on a rim evaluates to the 3-D position of an existing vertex or point whose u is not bitwise the division's.
- The δ row is red under off only, as expected, and the eps inventory is my scratch module.

Outcomes, per face, against the baseline:
- No face that meshes today refuses under the arm, under any removal spelling. No face that refuses today meshes.
- The pole map is identical to the baseline under off (no rims there: 39 mesh + geometry, 9 Folded, same triangles). Signed and wide change 18 cells' triangles, through the removal only.
- 5–7 ci keys could not be paired: those are the red rows above, which stopped early.

"Meshes with removal, refuses without": EMPTY. Signed and wide fire only where they fired before: the δ row's sphere, and the pole map.

Rounds:
- One face's correction rounds rise: a_wide_tilted_cylinder 3v1, 0 → 1, at one δ.
- No fold round rises anywhere.
- That is the one correction appearing only under the arm.

Triangles, ci, faces that mesh in both, before → after (faces changed):
- sphere 105,201 → 105,307 (21)
- torus 81,322 → 81,422 (11)
- cylinder, lattice 7,350 → 7,546 (62)
- cylinder, walked 50,304 → 50,615 (123)
- cone, lattice 21,353 → 22,385 (5)
- cone, walked 3,119 → 3,487 (116)
- other 28,964 unchanged
- Largest single-face ratios: walked cylinder 2.0 (2 → 4); walked cone 2.0 (1 → 2); torus 1.33 (48 → 64, join every_lane 8v1); lattice cylinder 1.33; lattice cone 1.18 (4,604 → 5,424, the cone through its apex); sphere 1.17.

Per rim (DIVRIM, 1,987 rims; DIVBODY, 1,249 body meshings):
- 1,509 rims keep their count; 478 gain points.
- Item-(5) bodies: r1_probe / r2_bytes rims go 25 → 44, 37 → 44, 44 → 44 (the designer's prediction, "44, 44, 44, 44 where the cut gave 104", CONFIRMED). issue896: 8, 11, 13 → 14 each (the cut gave 30). a_wide_tilted_cylinder: n 100–114, rims e.g. 20 → 22, 79 → 80.
- Shortest end piece as a fraction of the step: 93 rims under 0.05, 107 under 0.1, 159 under 0.25.
  - The smallest: 0.0000 on patch_memo's cylinder, whose rim end sits 1e-11 from π by that row's own construction. A joined end is never ε-compared, so the piece is kept.
  - Then 0.0027 on survives_axis_touching_wedge_angles.
  - The hazard is real in count but produced no failure except possibly the seam-weld one (not traced).
- End vertices: 0 needed the ε comparison, 0 dropped, 0 non-affine rims.
  - Diagnostic run with ε also applied at joined ends (`LANE_DIV_EPS_ALL`): it finds 2 cases, both patch_memo's deliberate 1e-11 offset, and does not change the red set.
- ORIGIN MISMATCH, 104 instances: two faces holding one rim edge read different u at the same t. The division is laid from the first face's pcurve; the other face's columns use its own chart origin.
  - In: mirror_nappe_wedges (12), issue685 apex-free cone strip (4), r2_bytes (3), mirror_nappe_cones (3), r1_probe (2), no_fixture_refuses (2), issue896 (1), backref_integrity (1).
  - On those faces the columns are not at the rim's points. They still mesh, but the arm as built does not deliver "columns = the division" there. A real gap: the chart's origin is per face, and a run spans faces of different origin.

Not done:
- `repeat_columns`' #678 rule is NOT composed: a division face bypasses it, and nothing went red from that.
- The slow set; sweep beyond the pole map.

Next per your list: step 5's trace g, h, i (near-pair end vertices joined by a u-holding edge, bit-equality to the ruling's u, counts before the cut, source vs closure-made), then what the digest/byte rows hash. Step 4, the identities arm, only if you say step 3 is not clean. The seam-weld duplicate and the origin mismatch are the two candidates for "not clean".

---

## The other designer on round 14's reply, word for word

TESSLANE fork 12, designer, round 14 continued. (Read round14-other-for-B.md; read `cdt.rs`'s "The coordinate floor" module note and `validate::normal_rounding` / `normal_bound`; nothing run.)

**1. One rule, and I take the other designer's.** I asked for "whatever the triangulation already applies to two chart points" without having read it. Having read it: the coordinate floor in `cdt.rs` is not a nearness test. It moves a coordinate too small for the triangulator to accept onto 0.0 and "moves nothing else"; two chart points a rounding apart stay two points above it. So the CDT has no notion of "one location" that would catch an end one ulp from a division point, and my worry (two ids where the CDT sees one place) does not arise from it. The read that cannot tell the two apart is the winding read, exactly as the other designer says: `normal_bound` is `cert::rounding_allowance` at the triangle's coordinate scale times its longest side, so a chord shorter than that allowance gives a normal the read cannot resolve. Their fallback (the largest resolution among the reads that touch the triangle, if a laid sliver above the allowance still refuses) is the right form of what I was reaching for, found by measurement rather than assumed.

The phrase for the sentence's end rule, signed as the other designer wrote it:
> a division point that the fold read cannot tell from a rim's end is not laid, and the end serves.

For "today's means" (in the unit's docs and the PR body; I would keep the symbol out of the README sentence, which already names the read):
> today: a division point whose distance from the end, in space, is within the fold read's rounding allowance at those coordinates (`cert::rounding_allowance`, the factor `validate::normal_bound` applies).

One caution that the measurement covers: "resolves exactly when the chord exceeds the allowance" is about the normal's length. The fold read also needs each corner's dot to clear the same bound, and on a sliver whose far corner is nearly in line that is a stricter test. If a laid sliver just above the allowance comes back folded or unresolved, that is the case, and the threshold becomes the larger figure, as they say.

**2. The measurements:** the union, no objection. One item to make sure survives the merge: for each laid sliver, the three corner dots against the bound, not only the outcome, so a near-miss is visible even when the cell meshes.

**3. Provenance:** agreed as you put it. Nothing is asked of Ev about that text, so the PR body says what each shallow read found and that it was not traced to Ev's own words.

**`For Ev`, the end-rule lines, now identical to the other designer's.** In Change 1's sentence: "…together with its own ends; a division point that the fold read cannot tell from a rim's end is not laid, and the end serves; …". Under costs: "The rule reads no tolerance: the mesh stays a function of the body and δ alone, as the design requires. Where a rim's end falls within rounding of a division point (⟦k⟧ ends on the test set), the end serves." My wording of those two passages from an hour ago is withdrawn for theirs.


---

## The other designer on addendum 15, word for word

TESSLANE fork 12, designer, on addendum-15.md and round14b-other-for-B.md. (Nothing run; arithmetic marked. My reply to round14-other-for-B.md went separately and stands.)

**First, a defect in the arm's count, which is also why my prediction missed.** The arm sets n = max over the run's rims of ⌈count·2π/span⌉. For a rim that is one chord over a short arc that is ⌈2π/span⌉: it measures how short the arc is, not what step the rim asks. The two y = 0 arcs span about 33° and 27°, so they "ask" 12 and 14, and at r 0.1, c 0.85 the run goes to 19: the whole circles go from 8 and 6 chords to 19 and 17 because a short edge exists. A 1° arc anywhere in a run would force 360 chords on every rim of it. That is not what "the largest count any rim asks" means. A rim asks a **step** (its sizing's, capped by the angular cap); the count it asks of the turn is ⌈turn / that step⌉, which for every rim on these bodies at δ 1e9 is 8. The schedule note's condition (N at least each rim's own count scaled to the turn) is sufficient for "no chord longer than the rim's own", but the requirement is only "no chord longer than the rim's step", and a short arc's single chord is far shorter than its step.

So the controls did not test one division at the count the rule intends. They tested it at 12, 14 and 19, where the arc's end happens to sit beside a line: by construction, since the arc's own span set the step, its end is always within a fraction 1/(n − 1) of a step past the first line. Computed for the two cells: at n = 12 the end at −32.6° is 2.6° past the −30° line (0.95·cos 12.4° = 0.928 against 0.9646·cos 15° = 0.932: not past the row edge's line); at n = 14 it is 0.8° past a line. No fold, as measured, and no evidence about the fold either.

**Does the failure change my states for "the fold comes back"? No; it changes which run shows it.**
- *The cell that shows it without touching the arm's count:* none on this body, for the reason above: while the arc's span sets n, its end cannot stand mid-step.
- *The run that shows it:* the same two-rim cells (tube 0.05, c 0.8 and 0.85) with n taken as ⌈turn/step⌉ over the run's rims, which is 8. That is the lattice my arithmetic was for, and my prediction stands for it: refuses with removal off, first fold a rim's end against a row-225° edge.
- *If you want a cell that folds even at the arm's inflated count,* it needs a second, longer rim to set a coarse n while a different rim's end stands mid-step; this body does not have one, and I would rather fix the count than build around it.
- For the thinner tubes you asked the lane for: under the corrected count, tube 0.02 with the box at c ≈ 0.617 puts the arc's end at −51° with n = 9 (lines at −40° and −80°): 11° past a line, 9° off the row edge's middle. Computed: 0.98·cos 9° = 0.968 against 0.9859·cos 20° = 0.926, radial excess 0.042 against a height term of 0.013: folds. At tube 0.05 the same placement is marginal (0.032 against 0.033), so 0.02 is the cell.

**The other designer's three states, ranked, for the case the fold does come back.**
1. *(c) first: a rim's end is a line on its own face, and that face's other rims along the axis take a chord point there.* It acts at the cause, it is local to the face, and it is what the cut probe did when it meshed these cells with the guard lifted. It keeps ends from meeting the ends of other faces' rims, which is most of what (b) gives up. Its short pieces (two ends 4° apart on this body) are the kind the arm has now shown to mesh down to 0.0127 of a step.
2. *(b) second:* the same cure, shared across the run; more reach than the fold needs.
3. *(a) last: one division plus the signed removal.* I see why it is attractive (no new text, Ev's own words), but it is the cure both of us rejected in round 1 for the same shape of problem: it clears the folded node and relies on a neighbour to carry the edge, which works on a thick tube and cascades on a thin one. And on the tube-0.02 cell above the fold's corners are two lattice nodes and one boundary point, which the signed wording does not fire on at all. If (a) is what the run supports on tube 0.05, I would want tube 0.02 run before signing it.

**Is "strike" still the provisional answer?** Yes, provisional in the same sense as before and now on better evidence for the one-rim cells (150 runs, no round, removal off). Not yet for the two-rim body: its clean result is at a count the rule should not produce. The strike is confirmed or not by the two-rim cells at n = 8 together with the ci set and the pole map.

**The 0.0127-step end piece.** It is about a quarter of a degree: a short chord, not a sliver in the sense the end rule is about. It settles one thing I had left open (short pieces between a rim's end and a division point mesh without rounds at that size), and it means the sliver cells no longer need to show anything about lengths in the 1e-2 to 1e-3 of a step range. They still must show the three things at the bottom: bitwise-on, one ulp off, and 1e-9° to 1e-3°, under the resolution rule, with the corner dots. Note also that most of those short pieces exist only because of the inflated count; at n = 8 the arcs' ends are not near a line.

**One line for the sentence.** "The largest count anything in its run asks" should be read, and the unit's docs should say, as: the turn over the smallest step any rim or lattice of the run asks, ceiling. If the composite's words can be read as the arm read them, they should change to "at the finest step anything in its run asks". I would make that change now: the arm's reading was a fair reading of "count".

## For Ev
Not ready. One addition to what it waits on: the two-rim body re-run with the division counted from steps, not from short arcs' spans.

