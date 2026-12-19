corner-readings: round-16 build, runs A and B. Nothing running (checked with pgrep).

BUILD
- In proto-wt, as uncommitted switches CR_WINLINE and CR_SEAM3, on top of encl SLACK2 SEAMSTART INNER.
- WINLINE: on a non-periodic axis, the window end goes to the near bound of the outermost line (held iso lines plus singular_lines). It applies only where every edge use is a coordinate line with certified image ends and no end lies past that line. So plane faces are untouched (no lines).
  - cone 4v5 v: (−1.4142135623730983, 1.57e-15) → (−1.414213562373095, 0)
  - pole ball v.hi: 1.5707963267948968 → 1.5707963267948966
- SEAM3: the cone's u runs (π, 3π), where the seam is exact.
- No cut of any kind.

RUNS
- One test at a time, timeout 600 each. A has CR_NEAR, B does not. A and B ran in parallel on 4 cores, so times are inflated.
- My first attempt put a single 600 s cap on the whole nextest run. That starved 10 tests, so I reran per test.

RESULTS: test → A | B (seconds)
- nodes a_nodes_corners_hold (16 legs, both scalars): PASS 451 | PASS 443
- wedge–collar (5 poses, f64 and Interval): PASS 47 | PASS 45
- cone top (30 legs, both scalars): TIMEOUT 600 | PASS 33 (all legs). The turned 45° leg alone: A still stalled at 300 s; B 5 s, against r12's 6 s.
- cone wedge past a half turn: PASS 36 | PASS 33
- rod (cut rod + stub): PASS 82 | PASS 84
- notched rod: PASS 55 | PASS 48
- collar's bore wall: PASS 1 | PASS 0
- vertex on the box face at Interval: PASS 175 | PASS 150
- vertex on the box face, at f64: FAIL | FAIL. "T ∪ P mirrored across a generic plane at f64" reads Refused(Uncertified 3v5×9v1, shared Edge 16v1, arm Departure). Pre-existing: control C, the r13 state with SEAM2 and without WINLINE/SEAM3, fails identically.
- Shard-4 bodies at Interval, all sound in both runs, A | B:
  - ball at the base cut's rim: 142 | 145
  - lune's cavity sphere: 269 | 276
  - ball through a cut cone's wall: 85 | 78
  - base tipped through a cut cone: 88 | 86
  - cone cut out through its base (placements): 80 | 82
  - cone cut out through its base (line corner at the rim): 369 | 376
  - torus caps (one-face torus cut): 1 | 1
  - torus cut off its axis: 14 | 14
  - three-arc rim: 31 | 31
  - pencil's cut: 571 | 543
  - lune's hollow, every placement: 431 | 463
- "Pole ball" and "revolved ball" are the window-shape reds below. I did not find tests named for "the box corner" or "the fat ring". Name them and I'll run them.
- Window-shape assertions, red in both runs, not verdicts:
  - ball face reaching both poles "keeps the whole turn": window (3.927, 10.21), the seam start. Pre-existing: control C fails identically.
  - revolved-ball pin "a lune's window is its own half turn" reads (0, 2π). Known; the pin is being rewritten.
  - pole-cornered window: see below.

ONE RUN HOLDS AND THE OTHER DOESN'T
- B holds the cone top and A does not. The leg is "the 45° cone, cone ∪ box, turned about a generic axis".
- Why A fails there, per my 13:4x correction: CR_NEAR's on_side counts a U line lying a quarter turn OUTSIDE a coarse cone cell as on its side (within_touch (0, ∞)). The depth-4 certify_pair_in certificates are lost, and the walk then runs to the budget.
- WINLINE does not change this: v.hi is now exactly 0 and A still stalls. So the stall was never the window end.

POLE-CORNERED WINDOW (red in both runs)
- Red at the assertion "v ends past the pole": wv.1 > FRAC_PI_2. WINLINE puts wv.1 = 1.5707963267948966 = FRAC_PI_2 at f64.
- Enclosures at the north pole:
  - the singular line: [1.5707963267948966, 1.5707963267948968];
  - the corner's joint (vertex images of 7v3 and 10v3): v = [1.5707963267948966, 1.5707963267948966], u = [0, π/2].
- The new end is the line's near bound; the true π/2 lies inside the line's enclosure. At Interval the window keeps 1.5707963267948968 and passes that assertion.
- With only that assertion skipped (CR_SKIP_POLE), the rest of the test passes at f64, f64 turned, Interval and Interval turned: all >200 sampled octant points lie inside the window, and the cell enclosures hold.
- So this is your first case: the assertion tests the rounding (an end past FRAC_PI_2), not the face. No real face is dropped. I have not restated the test; send the restatement when ready.

NEITHER RUN HOLDS EVERYTHING.
- B holds every verdict except the vertex on the box face at f64 (pre-existing).
- Its other reds are window-shape assertions: two pre-existing, one the rounding case above.
- Under the brief I have NOT started the eight bodies or the hosted run, nor the r14 pin re-run. Say if B counts as "holds" with those exceptions, and I'll run the eight bodies at all four ε on B, then hosted, then the r14 pin rows on B.

Logs: ~/.local/share/cad-work/corner-readings/p16s_{A,B,C}_*.log and p16s_*.res.
