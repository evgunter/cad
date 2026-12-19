corner-readings, round 14 (the revolved-ball pin). The bisect/trace went in my earlier message: CR_NEAR alone stalls the leg. Probe state pushed: oneround/corner-readings-probe-r14 @ 9d1d3338c, with lane notes in it. I did NOT read round-14/A.md or B.md: the fork branch is under analysis/, which my brief forbids, so I worked from your summary. Nothing running.
"main" below = prototype with no gates; "r13" = encl SLACK2 SEAMSTART SEAM2 INNER NEAR.

1. ROOT CERTIFICATE + face_extent
- face_extent is a half turn on both lunes, on main and r13 alike, as B expected:
  1v3 u (0, π), 2v1 u (π, 6.283185307179586), v (−π/2, π/2) on both.
- r13: the lune pair is certified at depth 0 by arm `one_sphere`, on whole-turn cells a = b = u (0, 2π) × v (−π/2, π/2) (the near read is not routed). one_sphere reads "two faces of one sphere meet only on what they share", a separation statement. It does not read extents or turn copies.
- main: splits 61, certified 32: 21 by certify_pair_in, 11 by one_sphere, at depths 1–11; the windows start at −5e-324.

2. ROW 2 (end to end)
- Unmutated, main and r13: verdict Holds; mid-meridians π/2 and 3π/2 each lie in their own extent and not in the other's. GREEN on both.

3. ROW 3 (sheets): own-half cell On, other-half cell Missed
- main: GREEN (On / Missed for both lunes).
- r13: RED. It reads Missed / Missed for BOTH lunes: the own-half cell (π/2 ± 0.1, v ±0.1) reads Missed. This is an r13 defect.
  - It comes from CR_INNER under encl: encl alone, and encl + SLACK2, read correctly; adding INNER breaks it.
  - Trace: for lune 1v3 at k=0, both end enclosures are s = e = [0, π], so no interior cell clears both ends (needs cell.lo > s.hi = π and cell.hi < e.lo = 0), and every cell reads Missed.
  - Likely cause: an end whose u enclosure is the whole half turn (probably a pole) is let into the end fold.
  - It is invisible at present only because the root certificate presents no lune cell. Any presented lune cell would read Vacuous.

4. MUTANTS (verdict | row-2 clause 2 | row 3)
(a) one lune's extent shifted half a turn (1v3 → (π, 2π)):
    main: Holds | RED | RED. It also certifies in 1 split instead of 61 (certify_pair_in at depth 1).
    r13:  Holds | RED | RED (one_sphere at the root, as before).
    FINDING: the verdict stays green on both. Neither root arm reads extents across copies. On r13, one_sphere certifies without consulting the extent at all. On main, certify_pair_in certifies faster with the lune's extent on the wrong half turn.
(b) one lune's extent made empty (1v3 u → (0, 0)):
    main: Holds | RED | RED (certify_pair_in at the ROOT, splits 0).
    r13:  Holds | RED | RED (certify_pair_in at the root; one_sphere no longer fires).
    FINDING: the verdict reads "holds" on both, which the brief says it must not. An empty lune is certified at the root.
(c) the turn-copy search dropped (only k = 0 kept):
    As you wrote it, row 3 stays GREEN on main: every cell it asks lies in the first turn, so the mutant is equivalent there. I added clauses asking the own-half cell one turn up and one turn down (expected On):
    main: unmutated GREEN; mutated RED (Missed / Missed). Verdict Holds, splits 61, as unmutated.
    r13:  RED both unmutated and mutated: every cell reads Missed (item 3).
    So row 3 needs the ±turn clauses to kill (c).

5. WEDGE inverted pieces vs the cone-top spin: not the same issue. The spin has no turn copy in it.
- It is the near end reading a line a few ulps inside a side that is the window end: v on the cone's apex, and the box edge.
- It sits on the non-periodic axis. The cut keeps a strip that holds the line, and the walk runs to the budget.
- The wedge's far-end clip of width −1.57 is a quarter turn, not a whole one. It looks like a far end placed on the wrong side of the window, not a copy shift. That is a guess: I have not traced the wedge.

Pin status: unchanged in the test file (the round-14 rows are a separate print-only probe test, cr14_revolved_ball_rows). Logs: ~/.local/share/cad-work/corner-readings/p14_*.log.
