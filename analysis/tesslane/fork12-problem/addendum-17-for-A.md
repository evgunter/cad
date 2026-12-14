# Fork 12 — addendum 17, for designer A (2026-12-14)

## Agreed between you on addendum 16 (no answer needed)

- A division point at the position of its own rim's end is the end
  rule's case read in space; if the lane's trace shows it meeting a
  point that is NOT an end of that rim, that is a different case and
  both of you wait for the trace.
- `repeat_columns` and exactness at the turn's ends are the unit's to
  settle, with a row each (#678's body under the division; the
  division's ends exact), and take no word in the sentence.
- The triangle and short-piece figures at the inflated n go nowhere.
  Strike stays provisional on the corrected re-run, the constructed
  cells, the duplicate's trace and the memo statement.
- One of you adds: the `patch_memo` row that went red is not a probe
  artifact, since the unit will read every analytic face's lift to find
  rims; it belongs with the rows the PR edits. I take that.

## The one place you differ: the run's origin

Both of you strike "from the chart's origin" and call the 104
mismatches a defect of the arm. The replacement differs:

- one says: one angle about the run's axis, "in equal angles about its
  axis", each face reading those angles in its own chart, the reference
  picked from the run's geometry and keys; and that a run whose faces
  do not share an axis cannot exist, because a rim is a circle and a
  circle has one axis;
- the other says: one set of points on each shared rim, laid in one
  face's chart and read into each other face's through the rims they
  share; and would NOT say "about the shared axis", because a rim can
  run along the other chart axis (a torus's meridian circle shared with
  a pipe's end circle), so the faces of a run need not share an axis in
  space; and asks whether the offsets can fail to close round a loop of
  faces, to be counted by the arm.

The other designer's answer is below, word for word. Asked: one
sentence fragment and one "today's means" you would both sign. Consider
the bent pipe (a cylinder, a torus elbow, a second cylinder, joined
through two meridian circles whose axes differ in space) when you
answer whether the run is coaxial.

## New from the lane (its words, unchecked), for your reading only

Two reports follow the other designer's answer: the trace of the near
pairs' ends on the notched pipe and the torus under the earlier cut
probe (one rim end, 18v1 at the π/2 ruling, differs from the ruling's u
by one ulp; every other end is bit-equal), and why the digest and byte
rows pass while their meshes move (they print and pin nothing). Say
only what either changes, if anything.

---

## The other designer on addendum 16, question 1 and what the run changes

TESSLANE fork 12, designer, on addendum-16-for-B.md. (Nothing run.) Your reading of where we stand is right, including that the order of (a)/(c)/(b) is the run's to decide. I take the other designer's end-rule phrase ("an end the mesher cannot resolve from a division point serves as that point, which is not laid") and their "today's means"; they say what mine did with the coarsest-read fallback built in.

**1. The run's origin.** "From the chart's origin" is wrong as a final state, because there is no one chart: I wrote it thinking of one face. What the principle needs is that the division is **one set of points on each shared rim**, read the same by every face that holds it. So:
- *The final state:* the run has one division. It is laid once, in one face's chart coordinate, and reaches every other face of the run through the rims they share: on a shared rim the two faces' coordinates differ by a fixed offset and direction (the lane counts 0 non-affine rims), so each face's lines are the same physical points read in its own chart. Which face's origin starts it is a means, and must be a choice that moves with the body (a face's chart does), not one that depends on the order faces are visited.
- *I would not say "one physical angle about the shared axis"* in the text. It is true for circles about a common axis, but a rim can run along the other chart axis (a torus's meridian circle, shared with a pipe's end circle), and there the faces of a run need not share an axis in space. What they always share is the rim. Carrying the division through the rim covers both.
- *Can it fail to close?* Only if going round a loop of faces through shared rims returned a different offset. For surfaces of revolution about one axis it cannot. I do not know that it cannot for a run through meridian rims; the arm should count runs where two routes to a face disagree. If any exist, such a run is not one division and the rule should not claim it.
- *The sentence:* "the axis is divided once, at the finest step anything in its run asks, rims and lattices alike (…); each rim takes that division's points…", with "from the chart's origin" struck and, in today's means, "laid in one face's chart and read into each other face's through the rims they share". The 104 mismatches are then a defect of the arm, and those faces are untested until it is fixed.

**2. A division point at an existing vertex's position.** If that vertex is the rim's own end, it is the end rule's case exactly, and it is why the means is worded "distance in space": the arm compares u, bitwise or by its old ε, and only at ends no u-holding edge joins, so it misses an end whose u differs in the last place but whose position does not. Under the resolution rule read in space it is not laid. If the trace shows the vertex is **not** an end of that rim (a seam vertex the rim passes through, or another edge's vertex at the same place), it is a different case: a chord point of one edge landing on a vertex of another. The end rule does not cover that and I would want the trace before saying what does. Either way it is a control the resolution rule must turn green; the row that caught it (`survives_seam_weld_no_bitwise_duplicate_positions`) is the right pin.

**3. `repeat_columns`.** The unit's to settle, no word in the sentence. Its rule (not exactly one column between two copies of a vertex seen at both ends of a period) is about a count, and the division fixes the count from elsewhere, so the unit must say what holds its purpose on a division face: either the division's count is checked against it and raised for the run, or its reason is shown not to arise when columns are the rim's own points. "Nothing went red" on the ci set is not that argument. One row owed: #678's body under the division.

**4. Exact at the turn's ends.** Not a word in the sentence; it is what "divided once" already means (point 0 and point n of a turn are one point), and the lane's fix is how to compute it. It belongs with the page's "derived numbers are written as derived": the division's points are k/n of the turn, formed so that the ends are exact, and a row pins it. The lesson from it is wider than the seam: any place the division is formed twice by different arithmetic will differ in the last place, which is the origin question again.

**What the run in hand changes.**
- *Triangles:* all at the inflated n, so none of it goes to Ev. Two readings survive the correction because n was not inflated there: the probe corpora's rims at 44, 44, 44 (not 104), and issue896's at 14 (not 30), which is the "largest, not the sum" claim measured.
- *"Meshes with removal, refuses without" is empty over the ci set and the pole map.* That reading does not depend on n being right on the faces where n was 8 anyway (most of the set); it does on the runs with a short rim. Strike stays provisional on the corrected re-run and the constructed cells.
- *Short end pieces:* 93 rims under a twentieth of a step, one at 1e-11 of a step kept because its end is joined. That last is the resolution rule's case and the arm does not yet apply it. I would not read the ci set as clean on slivers until it does.
- *The pole map changes under signed and wide through the removal only* (18 cells' triangles): the same finding as before, now under the arm.


---

## The lane: the trace of the near pairs

(lattice-node-out) Step 5, the trace g, h, i on the near pairs. Measured with `LANE_NEAR_GHI` (probe, pushed with the next commit) on the notched pipe and a_rim_corner_is_the_lifts, under the count's cut run. One line per DISTINCT rim pair below. I count a pair as SOURCE when both of its near points are chord points the pass made (present before any cut), and CLOSURE-MADE when one of them was added by the cut.

My log names a rim's ends by loop order (the edge before and after it on the face), so on a rim walked backwards "end0/end1" are swapped against the edge's own t0/t1. I compared crosswise there and say so.

(g) Every near pair's rim ends, on both bodies, are joined on the face by a u-holding edge (a ruling, or the seam). Is each end's u, as the rim's pcurve gives it at its end parameter, bit-equal to the u the ruling holds?
- Torus rims 3v1, 10v1, 11v1 (11 chords each): both ends yes. They meet the seam at u 0 and 6.283185307179586, bitwise.
- Pipe rims 1v1 and 5v1 (span 0 to π): both ends yes, at 0 and π. 5v1 is walked backwards: crosswise yes.
- Pipe rims 17v1 and 9v5 (0 to π/2): both ends yes, at 0 and 1.5707963267948966.
- Pipe rim 8v1 (π/2 to π): both ends yes. It is walked backwards; crosswise its start 1.5707963267948963 equals the ruling's 1.5707963267948963.
- Pipe rim 18v1 (0 to π/2): end at 0 yes. End at π/2 NO: its pcurve gives 1.5707963267948966 (t0 = −π/2, u = −t), while the ruling joined there holds 1.5707963267948963. This is the one vertex in either body where a rim's own end u and the ruling's u differ, by one ulp.

(h) Counts in chords BEFORE the cut, for the source pairs:
- 18/36 (17v1~1v1, 17v1~5v1, 18v1~1v1, 8v1~1v1), 18/18 (17v1~9v5, 18v1~8v1), 40/40 (17v1~9v5, 18v1~8v1), 8/8 (18v1~8v1), 8/16 (8v1~1v1).
- Torus 11/11.
- Each source pair's counts are EQUAL or in ratio 2 (the half-span arcs at the same count on half the angle, or at a doubled count over the full span).
- 40/79 appears ONLY in closure-made pairs.

(i) Source or closure-made:
- Torus: all 16 instances are source pairs, pass 1.
- Pipe, pass 1: the 18/36, 18/18, 40/40, 8/8 and 8/16 pairs are source. Every 40/79 pair (17v1, 18v1, 8v1 against 1v1 and 5v1) is closure-made: the near point on the 79 rim (1v1, 5v1) was added by the cut earlier in the same pass. At this δ the pipe's half-arcs carry 40 chords and the full arcs 79, so the cut first imports the 40-rim points into the 79-rim, then meets them a rounding off.
- Pipe, pass 2: closure-made 40/79 and 40/40 pairs, plus five 40/40 source pairs.

The designer's prediction, tested:
- "Every source pair has (g) yes and counts equal or in a power-of-two ratio": HOLDS on every source pair here, with ONE exception to (g)'s bit-equality: rim 18v1's end at the π/2 ruling (1.5707963267948966 against the ruling's …963). Its partner pairs (18v1~8v1, 18v1~1v1) are source pairs.
- "The after-closure pairs vanish once sources agree bit for bit": NOT tested. That needs the identities arm (3b), which I have not built.

Next: what the digest and byte rows hash.

---

## The lane: the digest and byte rows

(lattice-node-out) Why the digest and byte rows pass while the meshes they cover move. Read in code (TRACED), one paragraph:

`r1_probe_hash::r1_probe_corpus_hashes` and `r2_bytes::r2_byte_stability_report` PIN NOTHING. Each FNV-hashes every position's bits, triangle index and boundary polyline of a body tour (r1: ball, cone and band at δ 0.1 and 0.004; r2: a tour at three δ). Each then only PRINTS the hashes ("HASH …", "R2 HASHES …"). Their module docs say so: "run it at two revisions under one ambient ε and diff the lines", "review probe only".
- r1 asserts nothing on the hash. It panics only if a body fails to mesh (its `.unwrap()`), which is why it went red under the unguarded hack and under my first division build.
- r2 asserts only `lines.len() == bodies.len() * 3` ("every body hashed at every delta").
- So they go red when a body refuses, and never when bytes change.
- mesh10r1_digest, mesh10r2_digest and mesh8r2_probes have no `assert` on a digest either. mesh8r2's doc: "every row here PRINTS what it measured; the assertions are only on" its claims. By the same pattern they catch a refusal, not a moved mesh. I read only their assert lines, not every row.
- The rows that DO pin bytes went red when bytes moved, as listed under the arms: route_rows' two pinned-byte rows, the_one_face_ball's wrap-tip cap.

So a row to file, if you file one, reads: "byte-stability probes print and do not pin: a change to the bodies they cover passes them unless it refuses".

The queue from your 21:43Z list is now empty. Done: steps 1, 2 (R3, R4), 3 (controls, ci, map), and 5 (g, h, i, and the digest rows). Not done: step 4, the identities arm (only if step 3 is not clean; its two candidates are the seam-weld duplicate and the 104 origin mismatches). Probe @ tesslane/lattice-node-out-probe (I push the GHI log now). The unit's branch is unchanged at 2ed66a9956, green. I wait for your next ask.
