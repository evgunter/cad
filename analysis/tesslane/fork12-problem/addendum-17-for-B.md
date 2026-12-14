# Fork 12 — addendum 17, for designer B (2026-12-14)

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

TESSLANE fork 12, designer, on addendum 16. (Read addendum-16-for-A.md. Nothing run.) The orchestrator's reading of where we stand is right. On the order if the fold comes back: the other designer's tube-0.02 cell, a fold with two nodes and one boundary point that the signed removal would not fire on, is a fair test against my (a). The run decides, and I would not sign (a) unless tube 0.02 passes it.

**1. The run's origin.** The division is of one angle about the run's axis, read into each face's chart, not of each chart's u.
- Final state: "the axis is divided once, into equal angles about it from one reference for the run, and each face reads those angles in its own chart".
- The unit picks the reference deterministically, from the run's geometry and keys and never from visit order (D9 `[determinism]`).
- A run whose faces do not share an axis cannot exist. A run is joined through shared rims, a rim is a circle, and a circle has one axis, so every face of a run is coaxial.
- Each face must compute its columns and its rim points from the same per-face u. A rounding between two faces' readings of one angle is then a line inside a chord by less than the fold read resolves, which the end rule already admits.
- The 104 mismatches are the arm laying the division in one face's u and using it in another's. That is a probe defect, not a gap in the rule.
- Sentence change: "from the chart's origin" becomes "in equal angles about its axis".

**2. A division point at an existing vertex's position.** It is the end rule's case, read in space. The means now says "distance in space within the fold read's allowance", and a duplicate position is distance 0, so the point is not laid. The arm compared u within ε at unjoined ends only, which misses a joined end whose u differs while its position agrees. A rim's interior points are only division points, so the only existing point a division point can meet on its own rim is an end, or the same end across the seam (0 against 2π). If the trace shows it meeting a point of *another* edge, the rule's words need "a rim's end" widened to "a point of the face's boundary". That is one word, and I'd wait for the trace.

**3. `repeat_columns`: the unit's to settle, no words.** The #678 guard exists so that a vertex seen at both ends of a period has lattice lines between its copies. A division of n ≥ 8 equal angles gives that by construction, which `MAX_ANGULAR_TURNS`' bullet already states for counts. The unit composes it or shows it redundant, with a row on a seam face.

**4. Exact at the turn's ends: the unit's, one line in its docs, not the README.** "Divided once into equal angles" already means the division's last point is the turn's end. Computing u = turn·(k/n), exact at k = 0 and k = n, is how the code meets it ("derived numbers written as derived" covers the habit).

**The run in hand changes nothing else.** It confirms the max-not-sum prediction (44, 44, 44, 44). The triangle and short-piece figures are at the inflated n and are re-read at the corrected one. Strike stays provisional on the two-rim cells at n = 8, the tube-0.02 cell, the seam-weld trace and the memo statement.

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
