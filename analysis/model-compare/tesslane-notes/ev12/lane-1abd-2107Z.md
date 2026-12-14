(lattice-node-out) 1(a), 1(b), 1(d), on the M-f body (brick y ∈ (0, 2)), δ 1e9. Measured; probe @ tesslane/lattice-node-out-probe (now with LANE_RIMUNION and LANE_ONEDIV=v0|v1, pushed).

On the inner face 1v7, v0 = 90° is the CUT rim: chords from ±acos(c), 6 of them (±31.788° at c 0.85, ±36.870° at c 0.8). v1 = 270° is the UNCUT rim: 8 chords of 45°. Caveat: the column hack applies to every torus face, and on the outer face 2v5 "v0/v1" are that face's own window rims.

1(a) Columns from ONE rim only. Outcome is the same under off, signed and wide unless noted.
- Cut rim's points as columns:
  - r 0.1 c 0.8 and c 0.85 mesh (134 and 138 triangles), no round on any face, under all three.
  - r 0.05 c 0.8 and c 0.85 refuse FoldedTriangle 1v7 under all three. Rounds: off 18 fold. Signed: 19 fold, plus 3 removals (6 nodes) at c 0.8, 2 removals (8 nodes) at c 0.85. Wide: 19 fold, plus 9/8 removals (28 nodes). At c 0.85, 2v5 also takes 4 fold rounds (off/signed), or 7 fold + 6 removals and 38 nodes (wide).
  - First fold: two UNCUT-rim points and a lattice node standing at a CUT-rim azimuth, in the row beside the uncut rim. E.g. c 0.8: B0 (0°, 270°), B16 (−45°, 270°), N20 (−36.870°, 225°), 14.4° off that 45° chord's middle. c 0.85: B16 (−45°, 270°), B15 (−90°, 270°), N19 (−81.192°, 225°), 13.8° off.
- Uncut rim's points as columns:
  - r 0.1 c 0.8 meshes (130), no round, under all three.
  - r 0.1 c 0.85: off and signed refuse (1v7 takes 18 / 20 fold rounds; signed adds 1 removal, 2 nodes; 2v5 takes 32 fold rounds off, and 21 fold + 1 removal signed). WIDE MESHES: 1v7 takes 0 fold and 2 removals (6 nodes), 2v5 takes 21 fold and 1 removal. The mesh has 2116 triangles: check_mesh passes, but the count is suspicious (2v5's 21 rounds of centres), so read it as "meshes, heavily cured".
  - r 0.05 c 0.8 and c 0.85 refuse under all three.
  - First fold: two CUT-rim points and a node at an UNCUT-rim azimuth, in the row beside the cut rim. E.g. r 0.1 c 0.85: B22 (−81.192°, 90°), B4 (−31.788°, 90°), N6 (−45°, 135°), 11.5° off the chord's middle −56.49°. r 0.05 c 0.8: B22 (−84.580°, 90°), N5 (−90°, 135°), B21 (−132.290°, 90°).
- So each one-rim choice leaves the other rim's chords with nodes near their middles, and those fold at r 0.05 (and at r 0.1 for the uncut-rim choice at c 0.85).

1(b) Both rims' points as columns (the M-b hack), W and wide (removal off / signed are in M-f):
- r 0.1 c 0.8: meshes (202), no round, both spellings.
- r 0.1 c 0.85: meshes (172), both spellings: 1v7 takes 1 removal round, 2 nodes, 0 fold. The same as signed, so here W and wide add nothing over signed.
- r 0.05 c 0.8: refuses, both spellings: 1v7 takes 18 fold and 2 removals (8 nodes). First fold B21 (−132.290°, 90°), B22 (−84.580°, 90°), N9 (−90°, 135°).
- r 0.05 c 0.85: refuses. W: 1v7 takes 18 fold and 3 removals (12 nodes), 2v5 takes 7 fold and 7 removals (39). Wide: 1v7 takes 18 fold and 9 removals (50 nodes). First fold B21 (−130.596°, 90°), B22 (−81.192°, 90°), N9 (−90°, 135°): a cut-rim chord with a column from the uncut rim's 90° inside it.
- Only M-f′ (each rim cut at the other's azimuths) meshes r 0.05.

1(d) Other faces of this body (no hack; δ 1e9 and 0.3; off / signed / W / wide):
- The only face besides 1v7 that takes any round is the outer face 2v5, at r 0.05 c 0.85 only. Off and signed: 4 fold rounds, 0 removals, meshes (80 triangles). W: 7 fold + 7 removals (38 nodes); wide: 7 fold + 6 removals (38 nodes); both still mesh, with 168 triangles. So 2v5 never needs removal for its outcome; W and wide take nodes there needlessly.
- The body's outcome is decided on 1v7. One more fact here: with no hack, W and wide MESH r 0.1 c 0.85 (126 triangles), where off and signed refuse. r 0.05 refuses under every spelling.

Item 2 (pole-map log read) next, then M-h.
