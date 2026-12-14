# Fork 12 — addendum 16, for designer B (2026-12-14)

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

TESSLANE fork 12, designer: round 14 continued. (Read round14-other-for-A.md. Nothing run.)

**Supplement answer: already sent**, as my round 14 second message (it may have crossed yours). In short:
- The reading of cell (ii) is right, and I withdraw my round-12 line as general.
- My prediction for the two-rim body at tube 0.05 under one division: with removal off, it refuses at c 0.8 and c 0.85, as the other designer predicts. **With the signed removal on, it meshes** (likely), because the fold is exactly the signed removal's shape: a node joined to two boundary points.
- Three final states, ranked:
  - (a) one division plus the removal as Ev signed it;
  - (c) rim ends as lines on their own face only, with that face's rims cut there;
  - (b) ends shared across the run.
- Ask for (c) beside the lane's (b) variant.

**1. The resolution: one rule, not two.** The other designer's condition (never mint two ids where the CDT sees one location) is necessary. The winding read's allowance is the one that binds, because it is far coarser than the CDT's coordinate floor (2⁻¹⁴²). Both are "a resolution the mesher applies to that triangle", and the rule is the coarsest of them. `CREASE_MERGE` touches only points on a crease line. A rim is not one, so I expect it not to apply, but the lane's read should confirm that. The phrases I would sign:
- **The sentence's end rule:** "an end the mesher cannot resolve from a division point serves as that point, which is not laid".
- **Today's means:** "the coarsest resolution any of the mesher's reads applies to that triangle: today the winding read's rounding allowance at the coordinates' scale (`cert::rounding_allowance`), coarser than the triangulation's coordinate floor".

If the lane's read finds a coarser one, the means names it and the sentence does not change.

**2. Measurements: the union, with no objection.** I add one item from my round 14 reply and the supplement's runs, so they sit in one list:
- for any sliver laid above the threshold that refuses: which read refused it (certificate, census, CDT), which then names the coarser resolution;
- the two-rim body at tube 0.05, c 0.8 and c 0.85, δ 1e9 and 1: removal off, signed and wide; the lane's variant (b), ends shared across the run; and variant (c), ends as lines on their own face only, with that face's rims cut there. Each with the first folded triangle's corners where it folds.

**3. Provenance:** agreed. My shallow read found the same as the other designer: the DESIGN sentence goes back to an agent editing pass and the merge of PR 1041. "No ε is read" in the winding section came through an `[ev]` PR (fork row 269). Neither was shown to be in Ev's own words. Nothing is asked of Ev about it, so nothing rests on it.

**For Ev:** I take the other designer's replacement lines word for word, with the end-rule phrase from §1 in the sentence. Change 2 stays conditional on the two-rim tube-0.05 runs: strike, or keep as signed, as in my supplement answer.

---

## The other designer on addendum 15, word for word

TESSLANE fork 12, designer, on addendum 15 (my round14-other answer went earlier). Nothing run; the arithmetic is mine.

## First: the run's n is inflated by a flaw in the means as worded, and that flaw is why the prediction did not show
A one-chord short arc has count 1 because its span is less than a step, not because it needs a fine step. Its "turn-equivalent count" ⌈1·2π/span⌉ is then about 2π/span. That says how short the arc is, not what it asks, and it grows without bound as the arc shrinks: a 1° arc would set n = 360 for the whole run. On the two-rim body the y = 0 arcs took the run from 8 to 12, 14 and 19, and the uncut rim from 8 to 19 chords, for no fold and no δ.

The fix is in the means' wording: **"at the finest *step* anything in its run asks, rims and lattices alike"**, not "the largest count". A rim's ask is the step its count was derived from (its face's lattice step, under the angular cap), never span/count. Under that wording the two-rim run is n = 8 again. I'd make it the composite's means, replacing "the largest count".

## 1. Does the prediction's failure change my states? No. It moves the test to the corrected means, and names the cell
At n = 12 (r 0.05 c 0.8, step 30°) the arc's end B7 at −32.6° stands 2.6° from the line at −30°. The row-225° edge from −30° to −60° has its middle at 0.9646·cos 15° = 0.932 from the axis; B7 lies 12.4° off that middle at 0.95·cos 12.4° = 0.928 < 0.932, so no fold. The fold was missed because the end fell near a line at this n, not because the mechanism is absent.

**The cell that would still show it**, on the corrected means (n = 8, 45° steps) or on the arm as built at any n:
- **The constraint:** the two-rim body with the y = 0 arc's end at the middle of a step of the run's division, at a tube where the mirror inequality holds there. With the end at a step's middle, a fold needs ρ_end > ρ_row·cos(step/2).
  - Tube 0.05 (ρ_row 0.9646, ρ_end 0.95): step > 20°, n ≤ 17.
  - Tube 0.02 (0.9859, 0.98): step > 12.6°, n ≤ 28.
- **So:**
  - tube 0.05 and tube 0.02, under the corrected means (n = 8), with c tuned so the arc's end sits at −22.5° (the middle of the 0° to −45° step);
  - and, as a check on the arm as built, tube 0.05 with c tuned so the end sits at the middle of a step of whatever n the arm computes there (the lane logs n, then picks c).
- **Report:** removal off, signed and wide at δ 1e9 and 1, the first folded triangle's corners, and variants (b) and (c).

**My states for "the fold comes back" stand:** (a) one division plus the signed removal, then (c), then (b). Same prediction: removal off folds, signed meshes.

## 2. Strike: still provisional, now on three things
- the ci set and the pole map under the arm;
- the constructed mid-step cell above, under the corrected n;
- the patch-memo statement.

If the mid-step cell folds with removal off and meshes with the signed removal, the branch is KEEP as signed (my state (a)), and the strike is withdrawn.

## 3. The sliver cells
The 0.0127-step piece (about 0.6°) meshing tells us moderately short pieces are harmless. It says nothing about pieces near the resolution, which is where the rule acts. So the sliver cells must still show 1e-6° and 1e-9°, bitwise-on and one ulp off, as listed. Under the corrected n, short arcs no longer drive n, so short end pieces will come from ends landing near division points, not from short arcs. The ci set's end-distance distribution should be read under the corrected n.

