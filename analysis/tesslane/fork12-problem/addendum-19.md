# Fork 12 — addendum 19: the ci set at the corrected count, plain and under (c) (2026-12-14)

Same text to both. The lane's report is below the line, word for word,
unchecked by me. Fold your answer into your addendum-18 reply, or send
a second message if that has gone. Three things in it bear on the text:

1. **Ends meeting, measured (addendum 18's question 3).** Under (c) one
   new red: the notched pipe at δ 0.005, `UnresolvedWinding`, two
   corners 2.2e-16 apart: one rim's end laid as a line and a chord
   point one ulp from the other rim's end (the π/2 pair). The arm does
   not yet apply the end rule in space between two ends. Does the end
   rule's wording ("a division point that the fold read cannot tell
   from a rim's end is not laid, and the end serves") cover two ENDS
   the fold read cannot tell apart, or does it need a word? Which of
   the two serves, said so that it does not depend on visit order?
2. **The count again.** The lane built n from the run's lattices alone,
   and 60 rims now get FEWER chords than their own sizing asked (their
   sides' asks or the floors asked a finer step than any lattice in the
   run). The text says "the finest step anything in its run asks, rims
   and lattices alike", so the arm is short of the text, not the text
   of the need. But a rim's FLOOR is a count on a short loop or arc,
   not a step, and turning a count on a short arc into a step is what
   inflated n before. So: what does a rim "ask" when a floor set its
   count? Does a floor still stand under one division, as a count on
   that rim alone, or as a step for the run?
3. **Rounds rise on two meshings under the plain arm** (a wide tilted
   cylinder's face, corrections 0 → 1; a spindle-sheet face, 0 → 2 and
   400 → 604 triangles), and cones lay fewer triangles. Say whether
   either belongs in the `For Ev` costs or sends anything back.

The 104 origin mismatches and the duplicate position are still as
before; the lane traces them next.

---

(lattice-node-out) The ci set and pole map under the CORRECTED n (lattice step), removal off. Plain arm, and variant (c) "a rim's end is a line on its own face, the face's other rims cut there". Probe @ 3ed0b285ce. Baseline: removal off, no hack.

Plain arm (`LANE_DIV=1 LANE_COLS=1 LANE_NOGUARD_SEAM=1`), red beyond the baseline's 2:
- MOVED PINS, 4: the two route_rows byte pins, the_one_face_ball wrap-tip cap bytes, and NEW issue685_nu1_sizing::the_pi6_cone_wedge_is_pinned_at_the_measured_deltas ("cone patch triangle count at delta = 0.05", a count).
- PROBE ARTIFACT, 1: patch_memo's "only the wall reads its pcurves".
- REAL, 1: survives_seam_weld_no_bitwise_duplicate_positions (still; item 4 traces it).
- Outcomes per face: none worse, none better.
- Rounds rise on 2 meshings: a_wide_tilted_cylinder 3v1 (corrections 0 → 1) and survives_near_axis_vertex_arc_endpoint 4v1, a spindle-sheet face (0 → 2; its triangles 400 → 604).
- Pole map: 39 / 9, identical to the baseline.
- Triangles, faces meshed in both:
  - sphere 105,201 → 105,267 (14 faces changed)
  - torus 81,322 → 81,372 (6)
  - lattice cylinder 7,350 → 7,428 (55)
  - walked cylinder 50,304 → 50,371 (31)
  - lattice cone 21,353 → 21,307 (5)
  - walked cone 3,087 → 3,068 (101)
  - other 28,964 → 29,168 (1)
  - The largest ratio is 1.51 (that spindle face). Cones go DOWN.
- Per rim (1,979): 1,751 keep their count, 168 gain, 60 get FEWER chords. Those 60 are the thing to read: n is the lattice's turn count, and on those rims the rim's own chord count (from its sides' asks or the floors) asked a finer step than any run face's lattice. So "the finest step anything asks" must include the rims' own asks and the floors, not the lattice alone, as the designers worded it. My arm reads only the lattice. Not fixed yet; say if you want it.
- Which face set n: 1,565 cylinder, 207 cone, 130 torus, 77 sphere.
- Shortest end piece: 44 rims under 0.05 of a step, 45 under 1/16, min 0.0 (patch_memo's 1e-11 end).
- Origin mismatches: 104, unchanged (item 3).

Variant (c) (`LANE_DIV_ENDS=face`): the same reds plus ONE: reach_probes::a_pipe_notched_on_its_seam_meshes_at_every_delta, UnresolvedWinding on face 1v1 at δ 0.005. Its corners are (6.12e-17, 1, 2) and (2.83e-16, 1, 2), 2.2e-16 apart: the π/2 pair. One rim's end (u …966) laid as a line and a chord point one ulp from the other rim's end (…963). This is the case you named: under (c) the end rule E-res is needed between two ends of different rims. No other outcome changes; only survives_near_axis_vertex_arc_endpoint's rounds rise.

Next: item 3 (origin mismatch: what the two charts differ by), item 4 (the seam-weld trace), item 5 (`repeat_columns`), item 6 (E-res read and sliver cells).
