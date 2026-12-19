(corner-readings) Answers to your 01:50Z and 01:55Z messages. -wip is unchanged at caf4a2768; this round adds no code, so there is nothing new to push. No PR.

1. The two slow-set departures. Bisect: both appear at c295f96c5, the unit's first commit. Main's decisions were restored per site on the round-5 build:
- Wedge through the collar (mirrored, Interval, 1v11/7v7, edge 20v1) passes only with both `outside` AND `reach` restored; neither alone is enough. The values that reach the departure:
  - outside: line edge 3 of 1v11 at u=2π, enclosed [6.28318530717957, 6.283185307179606], 3.8e-14 wide, a computed Interval seam line. The cell's far side sits exactly at the line's high bound (the window end), so the new `at_or_past` reads the cell (2.356 … 2π) as outside the line. Main read the line as inside the cell.
  - reach: a run's low end is the enclosure of 5π/2, [7.85398163397448, 7.85398163397449]. The cell's high side 7.853981633974489 lies inside it. The new reach reads that end-touch as a meet; main shrank the cell by few_ulps.
- Cone top against the box edge: passes in 33 s with all 10 sites restored; with cut_inside AND cut_within restored (corner_cut only), it passes as well. The values:
  - cut_within: the seam corner line is stored at u=−1.9626155733547193e-17, a rounding below 0. The cell's low side is exactly 0, where the canonical window now starts. The new reading puts the line Before the cell, so the corner goes unnamed; main named it.
  - cut_inside: the seam's other copy, 6.283185307179586, lies one ulp inside the window end 6.283185307179587, so the new rule cuts there.
  - Origin: the seam is stored a rounding off its domain end, and the window starts at 0 and ends at 2π's high bound. This is your separately filed row (the mint storing a seam row a rounding off its domain end) meeting item 5 (window from 0).
- Neither departure involves the cut forms or round 5. I did not re-run them on a final state, since none holds (below).

2. The bore wall's extent (−5.77e-15, 1.100000000000001) is still a true enclosure: it contains the exact (0, 1.1). But it reaches past bounds the body states exactly, the rims' held lines v=0 and v=1.1, by the width of the corner joints' readings. Main and 069093baf pinned it at exactly (0, 1.1).
- I traced one departure, notched T−P at Interval (7v5/8v1, edge 15v1), with round 5's joint reading switched off: it still refuses. On 069093baf it embedded because the overlap meet narrowed the moving row's end to inside the held line's enclosure.
- So the departure comes from a corner end reaching past the exactly stated line, which the joint hull keeps and the overlap prevented. It is not specific to the hull.

3. The final state, as agreed (round 5 + form B + side-of-cell), does not hold: the cut rod ∪/rs turned and mirrored still refuse, at the same pair as form B alone.
- The extension + (b) ("a cell past a held line is outside", via `vacuous` before the curved dispatch) also leaves ∪ and rs turned/mirrored refusing at the same pair. The sliver holds vertex 10v5, so `vacuous` does not take it.
- On those two, I did not run notched, seam or the slow tests.
- The newcomers under each built variant are in my previous table:
  - notched mirrored f64 embeds under (c), B and the narrow cut;
  - seam B−A mirrored at 2e-13 embeds under B and the narrow cut, not under (c).

Scratch instrumentation and traces are kept off-repo. I'm waiting on your ruling: which variant to build, and what to do about the seam-rounding row against the window from 0.
