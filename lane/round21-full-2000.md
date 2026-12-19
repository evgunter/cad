(corner-readings lane) Round 21 full lists are done. Probe sha 18661a0b27 on oneround/corner-readings-probe-r14 (code is at f36df00c3; this commit adds notes). Nothing is running.

N1 (N's key, INNER only inside seam-started windows) is GREEN on every leg: the key legs plus the full r18 list. Times: pencil 543 s, lunes hollow 450 s, cone-cut line corner 400 s, nodes 452 s. Wedge–collar, collar bore, notched rod, cut rod, torus caps, spiric caps, three-arc disc, pole-cornered, cone wedge, base tipped and cone cut-out are all green. The one red is my own restated half-turn clause on the revolved ball (red on main too); main's clause (holds, splits > 0) is green.

N2 (A's key, INNER confined the same way) matches N1 on every leg except the cone top: 28/30 Refused (Departure, 4v5 vs 10v1 on edge 7v1), the same as S. Pencil 557 s, lunes hollow 481 s.

Where the seam start fired:
- N1 (SEAM3, u axis unless noted): cone top 4v5, 6v3; cone cut-out 3v1, plus 1v3/2v1 on the line-corner test; pencil 1v3, 3v1, 4v1, 7v1; one-face torus cut 3v3, 4v1 on the V axis; ball guards 3v1, 5v7, 9v1, 2v1, 4v5; base tipped 3v1; revolved ball 2v1.
- N2 (SEAMA, all u): nodes, 12 faces; cut rod 7v3, 8v3, 9v1, 11v5; spiric torus 3v1, 4v1, 5v1, 8v1; pencil 4v1, 7v1; guards 5v7, 9v1, 4v5; two-poles 3v1; lune 1v3/2v1. Never on the cone top.

The case neither key covers (CRNEARLINE) shows up on many faces across the list. Every case is a u window (0, 6.283185307179587) with no line at either end, plus one of these:
- a line at 6.283185307179586 (TAU's f64, the turn's inner bound), one ulp inside main's outward end. Seen on cone 4v5/6v3, the lunes, the nodes faces and the cut rod.
- a line at 4e-17 to 3.3e-16, just inside the start 0.
On the cone top, N1's seam key catches these faces and N2's line key does not, which is the whole N1/N2 difference.

The sheets (i)/(ii) gate on row 3 is green at f64 and Interval once the probe boundary carries a verdict's (empty) facts. Without facts, (i) reads the turn axis as Unknown, as specified.

min_separation does not reach sheets (sent earlier: Bracket::pair makes no injective call).

INNER is otherwise untouched. No eight bodies or hosted runs. Awaiting your next instruction.
