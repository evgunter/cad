(corner-readings) The full table. Pushed -wip caf4a2768, with scratch/ holding: line-cut (B), line-cut + side-of-cell, narrow-cut (A), variant (c). All are relative to round 5 (d9d5c78ce). The extension did NOT hold, so I built no final state. The narrow cut is the strongest so far, but it breaks two rows.

Rows that move against main. Unlisted rows are as pinned, or a pinned refusal that now embeds as before (bar and vertex mirrored at Interval; 28 of 33 at 1e-12).

| row | round 5 alone | (c): vacuous few_ulps | B: line cut | B + side ext | A: narrow cut |
|---|---|---|---|---|---|
| cut rod, 16 rows (default/1e-6/1e-12) | all embed | all embed | ∪,rs turned+mirrored Departure 7v3/8v3 | same as B | all embed |
| cut rod @2e-13 | ∪,rs mirrored Departure | same | not run | not run | same as round 5 (main refuses ∪ mirrored too) |
| notched T−P mirrored f64 @1e-12 | Budget 4v1/9v5 | embeds | embeds | not run | embeds |
| notched T−P mirrored f64 @2e-13 | Budget | embeds | embeds | not run | embeds |
| seam B−A mirrored f64 @2e-13 (+0.7, 0.9) | Departure 3v1/5v5 edge 18v1 | Departure (same) | embeds | not run | embeds |
| notched T−P Interval, 4 unmirrored poses | refuse, as main | same | not run | not run | same |
| cone wedge −4.72 moved f64 (all ε) | embeds | embeds | not run | not run | NEW: Departure 1v1/4v1 edge 6v1 |
| vertex-on-face ∪,− mirrored f64 @1e-12, 2e-13 | embeds | embeds | not run | not run | NEW: Budget 3v5/9v1, 3v5/4v5; the test runs ~1600 s |

The four Interval bodies at 2e-13 fail in their builds under every variant, as main does. Seam B−A mirrored @2e-13 under (c): it does not embed. Under round 5 alone: it refuses at the same edge, not on the budget.

The extension (B + side-of-cell):
- The 8v3 cell has rulings on both u sides at gap 0. Dropping ruling 4, which has no end in the cell, leaves the corner (ellipse 1, ruling 2) at 10v5. That corner's ruling also lies on the cell's lo side, and present_corner then fails in graph_read, so the result is Local again.
- The other piece, 7v3, is a sliver v∈(−2.28e-15, 0) past the line v=0. It holds vertex 10v5 and is presented, not read as outside. A test that reads it as outside first (`vacuous` before the curved dispatch) does not take it either, because the vertex is in the cell.
- So the departure's failure is a corner whose ruling lies on the cell's side, in a sliver the round-5 window creates past the line. It is not "a ruling on a side" alone.

Seam strip (narrow cut, 2e-13): 3v1's extent u-end is One[2.78e-17, 7.0e-17], so round 5 holds. But the window's u-end is 3.0105e-15, not 7.0e-17. No cell is ever the strip alone. The strip lies in cells such as u∈(−0.049, 3.01e-15), which sheets reads On; they are presented, or once read Vacuous (by `vacuous`). The body embeds.

Slow set (hosted, default ε), round 5 against main, as sent before: cone top against box edge, wedge through collar, and collar bore wall (extent pinned (0, 1.1), read (−5.77e-15, 1.100000000000001)). The narrow cut has not been run through the slow set.

Your call: which variant to build on, if any. I have not restated pins and have no PR.
