(lattice-node-out) Item 2: the pole map, a log read with no new run. The logs are map-off / map-signed from the M-c run.

The probe did not label map cells, so I paired the off and signed lines by position: 96 face meshings in each, and all 96 face keys agree position by position. The pairing assumes the face order replays; that is inferred, not proven.

The 30 sphere-face meshings that take removal, off → signed. "a×" counts meshings; 5v1 appears twice per row (a ∪ b, a ∖ b) and 3v3 once (b ∪ a):
- 1 fold, 0 corr, ok → 1 fold, 1 removal (1 node), 1 corr, ok: 3×
- 2 fold, 0 corr, ok → 2 fold, 1 removal (2 nodes), 1 corr, ok: 3×
- 2 → 2 fold, 2 removals (4 nodes), 1 corr, ok: 3×
- 2 → 6 fold, 1 removal (2 nodes), 1 corr, ok: 3×
- 3 → 0 fold, 1 removal (1 node), 1 corr, ok: 3×
- 6 → 7 fold, 2 removals (63 nodes), 1 corr, ok: 3×
- 12 → 10 fold, 1 removal (1 node), 1 corr, ok: 3×
- 28 → 32 fold, 2 removals (14 nodes), 1 corr, Folded both: 3×
- 31 → 32 fold, 2 removals (29 nodes), 1 corr, Folded both: 3×
- 32 → 32 fold, 2 removals (19 nodes), 1 corr, Folded both: 3×

So:
- Every meshing that takes a removal also takes exactly one correction round, which it does not take with removal off. On each of these faces, the node's cell then reads over δ and is split.
- Fold rounds move both ways: 3 → 0, 12 → 10, but 2 → 6 and 6 → 7.
- No outcome changes.
- The most fold rounds any of the 30 takes with removal off is 32 (the refusing cells, at the budget end). Among the 21 that mesh, the most is 12.

M-h (the columns hack on the cylinder, cone and sphere-latitude arms) next. Extending it is a per-arm change at the same call site, and I will say at once if an arm turns out to be more than about half an hour.
