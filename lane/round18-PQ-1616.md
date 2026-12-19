corner-readings, round 18 runs P and Q: done. Nothing running. Probe state pushed: oneround/corner-readings-probe-r14 @ c844721eb.

STATE
- Both runs: encl SLACK2 SEAMSTART INNER + CR_SEAM3 + CR_SHEETFIX. No WINLINE, no snapping, no cut.
- Q adds CR_NEAR in the equality form, with the diff print on.
- Each test ran on its own with timeout 600; P, Q and the guard mutants ran in parallel on 4 cores.

RESULTS: test → P | Q (seconds)
- row 3 (lunes f64; half-turn lune f64 and Interval; every clause): GREEN | GREEN
- row 2 (verdict + extent clause): GREEN | GREEN
- nodes (16 legs, both scalars, Interval included): PASS 476 | PASS 491
- wedge–collar (5 poses, f64 and Interval): PASS 50 | PASS 50
  So both open legs hold in P, and nothing refused there to print.
- cone top (30 legs, both scalars, apex legs included): PASS 36 | PASS 39
- cone wedge: PASS 37 | 37
- rod: PASS 93 | 87
- notched rod: PASS 48 | 57
- collar bore wall: PASS 1 | 1
- vertex on box face at Interval: PASS 137 | 149
- pole-cornered window: PASS 1 | 2 (no window end moves now)
- re-run ball guards, all hold:
  - ball at the base cut's rim: 132 | 129
  - lune's cavity sphere: 263 | 270
  - ball through a cut cone's wall: 83 | 86
- base tipped: 81 | 83
- cone cut out (placements): 80 | 80
- cone cut out (line corner): 402 | 410
- torus caps: 1 | 2
- torus cut off its axis: 15 | 14
- three-arc rim: 33 | 32
- pencil: 578 | 576
- lune's hollow, every placement: 491 | 490
- RED in both:
  - vertex on the box face, mirrored, at f64 (P and Q alike): Refused(Uncertified 3v5×9v1, Departure).
  - ball face reaching both poles "keeps the whole turn": window shape (3.927, 10.21).
  - revolved-ball pin, old clause "a lune's window is its own half turn" (0, 2π). Rows 2 and 3 replace that clause.

THE REFUSAL, bisected by gate on that leg:
- main, encl, encl+SLACK2, encl+SLACK2+INNER: all PASS (~120 s).
- encl+SLACK2+SEAMSTART: REFUSES in 40 s.
- So CR_SEAMSTART is the cause; it has been red since round 11. SEAM3 and CR_NEAR play no part: Q refuses the same.
- Face 3v5 is a torus. The seam start moves its window from u (π, 3π), v (π/2, 5π/2) to u (−2π, 0], v (3.785, 10.068). Under it, the 3v5×9v1 pair refuses at the Departure arm on the shared edge.
- The P-vs-Q diff on that leg is 5 sites, all on 3v5 v lines, where eq reads not-on-side and r12 holding reads on-side. It is irrelevant to the refusal, since P refuses without CR_NEAR.
- I have not traced the Departure refusal itself.

Q vs P: identical verdicts on every leg. The equality form diverges from r12's holding read at a few sites per leg (e.g. nodes 102, wedge–collar 32, cone top 7), all one-ulp holding-vs-exact cases, and none changes a verdict.

BALL GUARDS under mutants (a) and (b), on the fixed state:
- The extent mutant fires only on the lune-cavity guard: it hits u extents starting at 0 on 3v1 and 4v1, 72× under (a) and 36× under (b). That guard still reads violated under both; no guard reads embedded.
- On the base-cut-rim and cut-cone guards no extent starts at 0, so the mutant never fired and they tell us nothing. Say if you want a mutant keyed differently there.

P does NOT hold every leg: the SEAMSTART refusal and two window-shape assertions. So under the brief I have NOT started the eight bodies or hosted.

Options I see:
- (1) take P minus SEAMSTART (main's windows plus SEAM3 only where seams exist), and re-run;
- (2) trace the 3v5 Departure refusal under SEAMSTART;
- (3) count P as landing despite it.
Your call.
