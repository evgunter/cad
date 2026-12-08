Trace 6a/6b (your second reading): report. Branch tesslane/pieces-a-turn-traces @ 54f374ee2 (main merged in, tracker text only, lint ok). Folded in as 6a and 6b under section 6; the new thin-torus row and the corner-brick row are updated.

OUTCOME FIRST: (a) REFUSES, so the "width, expected 6" branch does not apply.

(a) Box face sweep, N = 8, δ 1e9, main c8db2d2be. Built with the sweep test's torus(1, r) less brick x >= c, c from 0.30 to 0.70 in steps of 0.02.
- r 0.1 refuses FoldedTriangle (inner face 5v1) at c = 0.54, 0.56, 0.58.
- r 0.05 refuses at c = 0.58 only.
- Every other cell meshes with 0 fold rounds.
- Raising site: mid_cure after 18 rounds (108 points at r 0.1, 248 at r 0.05), NOT the end of the 32-round budget. The cure's points stand on both rims by round 18 (v within 1e-8 of π/2 and 3π/2).
- At c 0.56 your arithmetic holds: rim chords are 49.6° wide, one centred at −180°, with a lattice node under its middle at v 135° and 225°. ρ·cos φ = 0.929 against R·cos(w/2) = 0.908.
  - The neighbours 6.8° off the middle also cross (0.923); those 13.6° off do not (0.903).
  - The projected test agreed with the fold read on 10/10 rim triangles in every refusing cell.
- repeat_columns and the clearance did not move that node in these cells. Whether they ever do is not read.

(b) The corner-brick row does NOT refuse on main.
- Built with that row's own construction: the sweep test's torus(10, 0.5) less brick((0.2, 50), (−0.115, 50), (0.065, 50)), both finished.
- On c8db2d2be at N = 8 it meshes at δ 30, 3 and 1, with 0 fold rounds on both torus faces (all FoldedTriangle sites instrumented).
- So its class cannot be read from a reproduction. I added a "Not reproduced on main" note to that row and did not claim a cause. Whether a later merge cured it, or the earlier measurement differed, is not read.

Caveats: local debug runs only; scratch tests and instrumentation not committed; worktree removed.
