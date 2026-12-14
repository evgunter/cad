# Fork 12 — addendum 8: columns from one rim only, the other faces, and the pole map's rounds

Two messages from the implementer at 21:07Z, word for word; the orchestrator has run none of it. They were sent before the implementer had the new order (the count first), and they are the runs the round 5 answers asked for in case the rims-cut-alike body had refused. It did not (addendum 7), so they are here for the record and for anything in them that changes what you would write.

## Columns from one rim only; both rims' points under the wider spellings; the body's other faces

> (lattice-node-out) 1(a), 1(b), 1(d), on the M-f body (brick y ∈ (0, 2)), δ 1e9. Measured; probe @ tesslane/lattice-node-out-probe (now with LANE_RIMUNION and LANE_ONEDIV=v0|v1, pushed).
> 
> On the inner face 1v7, v0 = 90° is the CUT rim: chords from ±acos(c), 6 of them (±31.788° at c 0.85, ±36.870° at c 0.8). v1 = 270° is the UNCUT rim: 8 chords of 45°. Caveat: the column hack applies to every torus face, and on the outer face 2v5 "v0/v1" are that face's own window rims.
> 
> 1(a) Columns from ONE rim only. Outcome is the same under off, signed and wide unless noted.
> - Cut rim's points as columns:
>   - r 0.1 c 0.8 and c 0.85 mesh (134 and 138 triangles), no round on any face, under all three.
>   - r 0.05 c 0.8 and c 0.85 refuse FoldedTriangle 1v7 under all three. Rounds: off 18 fold. Signed: 19 fold, plus 3 removals (6 nodes) at c 0.8, 2 removals (8 nodes) at c 0.85. Wide: 19 fold, plus 9/8 removals (28 nodes). At c 0.85, 2v5 also takes 4 fold rounds (off/signed), or 7 fold + 6 removals and 38 nodes (wide).
>   - First fold: two UNCUT-rim points and a lattice node standing at a CUT-rim azimuth, in the row beside the uncut rim. E.g. c 0.8: B0 (0°, 270°), B16 (−45°, 270°), N20 (−36.870°, 225°), 14.4° off that 45° chord's middle. c 0.85: B16 (−45°, 270°), B15 (−90°, 270°), N19 (−81.192°, 225°), 13.8° off.
> - Uncut rim's points as columns:
>   - r 0.1 c 0.8 meshes (130), no round, under all three.
>   - r 0.1 c 0.85: off and signed refuse (1v7 takes 18 / 20 fold rounds; signed adds 1 removal, 2 nodes; 2v5 takes 32 fold rounds off, and 21 fold + 1 removal signed). WIDE MESHES: 1v7 takes 0 fold and 2 removals (6 nodes), 2v5 takes 21 fold and 1 removal. The mesh has 2116 triangles: check_mesh passes, but the count is suspicious (2v5's 21 rounds of centres), so read it as "meshes, heavily cured".
>   - r 0.05 c 0.8 and c 0.85 refuse under all three.
>   - First fold: two CUT-rim points and a node at an UNCUT-rim azimuth, in the row beside the cut rim. E.g. r 0.1 c 0.85: B22 (−81.192°, 90°), B4 (−31.788°, 90°), N6 (−45°, 135°), 11.5° off the chord's middle −56.49°. r 0.05 c 0.8: B22 (−84.580°, 90°), N5 (−90°, 135°), B21 (−132.290°, 90°).
> - So each one-rim choice leaves the other rim's chords with nodes near their middles, and those fold at r 0.05 (and at r 0.1 for the uncut-rim choice at c 0.85).
> 
> 1(b) Both rims' points as columns (the M-b hack), W and wide (removal off / signed are in M-f):
> - r 0.1 c 0.8: meshes (202), no round, both spellings.
> - r 0.1 c 0.85: meshes (172), both spellings: 1v7 takes 1 removal round, 2 nodes, 0 fold. The same as signed, so here W and wide add nothing over signed.
> - r 0.05 c 0.8: refuses, both spellings: 1v7 takes 18 fold and 2 removals (8 nodes). First fold B21 (−132.290°, 90°), B22 (−84.580°, 90°), N9 (−90°, 135°).
> - r 0.05 c 0.85: refuses. W: 1v7 takes 18 fold and 3 removals (12 nodes), 2v5 takes 7 fold and 7 removals (39). Wide: 1v7 takes 18 fold and 9 removals (50 nodes). First fold B21 (−130.596°, 90°), B22 (−81.192°, 90°), N9 (−90°, 135°): a cut-rim chord with a column from the uncut rim's 90° inside it.
> - Only M-f′ (each rim cut at the other's azimuths) meshes r 0.05.
> 
> 1(d) Other faces of this body (no hack; δ 1e9 and 0.3; off / signed / W / wide):
> - The only face besides 1v7 that takes any round is the outer face 2v5, at r 0.05 c 0.85 only. Off and signed: 4 fold rounds, 0 removals, meshes (80 triangles). W: 7 fold + 7 removals (38 nodes); wide: 7 fold + 6 removals (38 nodes); both still mesh, with 168 triangles. So 2v5 never needs removal for its outcome; W and wide take nodes there needlessly.
> - The body's outcome is decided on 1v7. One more fact here: with no hack, W and wide MESH r 0.1 c 0.85 (126 triangles), where off and signed refuse. r 0.05 refuses under every spelling.
> 
> Item 2 (pole-map log read) next, then M-h.

## The pole map's rounds, removal off against signed

> (lattice-node-out) Item 2: the pole map, a log read with no new run. The logs are map-off / map-signed from the M-c run.
> 
> The probe did not label map cells, so I paired the off and signed lines by position: 96 face meshings in each, and all 96 face keys agree position by position. The pairing assumes the face order replays; that is inferred, not proven.
> 
> The 30 sphere-face meshings that take removal, off → signed. "a×" counts meshings; 5v1 appears twice per row (a ∪ b, a ∖ b) and 3v3 once (b ∪ a):
> - 1 fold, 0 corr, ok → 1 fold, 1 removal (1 node), 1 corr, ok: 3×
> - 2 fold, 0 corr, ok → 2 fold, 1 removal (2 nodes), 1 corr, ok: 3×
> - 2 → 2 fold, 2 removals (4 nodes), 1 corr, ok: 3×
> - 2 → 6 fold, 1 removal (2 nodes), 1 corr, ok: 3×
> - 3 → 0 fold, 1 removal (1 node), 1 corr, ok: 3×
> - 6 → 7 fold, 2 removals (63 nodes), 1 corr, ok: 3×
> - 12 → 10 fold, 1 removal (1 node), 1 corr, ok: 3×
> - 28 → 32 fold, 2 removals (14 nodes), 1 corr, Folded both: 3×
> - 31 → 32 fold, 2 removals (29 nodes), 1 corr, Folded both: 3×
> - 32 → 32 fold, 2 removals (19 nodes), 1 corr, Folded both: 3×
> 
> So:
> - Every meshing that takes a removal also takes exactly one correction round, which it does not take with removal off. On each of these faces, the node's cell then reads over δ and is split.
> - Fold rounds move both ways: 3 → 0, 12 → 10, but 2 → 6 and 6 → 7.
> - No outcome changes.
> - The most fold rounds any of the 30 takes with removal off is 32 (the refusing cells, at the budget end). Among the 21 that mesh, the most is 12.
> 
> M-h (the columns hack on the cylinder, cone and sphere-latitude arms) next. Extending it is a per-arm change at the same call site, and I will say at once if an arm turns out to be more than about half an hour.
