Pole-map folds by kind, and the ×100 correction. Probe 8898fd5fe7. Main's sizing, removal off.

1. THE POLE MAP'S FOLDS: not the other-axis shape. None of the 42 first folds has a meridian chord for a side.
How I classified (measured): I read each face's trim polygon from the dump and split it into runs of one edge, with pole-row sides kept apart. A run is "holds the angle" if its u is constant off the pole, "holds v" if its v is constant, otherwise "general". A corner is a chord point of an edge when the polygon sides before and after it are both that edge.

Refusing cell, 1e-7 from the pole, a ∪ b, δ 0.02, face 5v1 (2304 FOLD lines). The first fold:
- N231 (187.826°, 75°): a lattice node on row 75, the row next to the pole;
- B138 (184.222°, 89.916°): a chord point of edge 10v1;
- B139 (183.520°, 89.930°): a chord point of edge 10v1;
- the chord side is B138–B139, a chord of 10v1.
10v1 is the section curve from b. Here it is "general": u and v both vary along it, and it runs into the pole.

Cured cell, 1e-3 from the pole, a ∪ b, δ 0.05 (12 folds, then it meshes). The first fold: B71 (206.735°, 89.609°) and B72 (205.077°, 89.684°), both chord points of 10v1 (general), and node N92 (216°, 67.5°); the chord side is B71–B72 of 10v1. At δ 0.02 it is the same shape: N240 (328.696°, 75°) with B35 and B36 on 10v1.

All 42 folding face runs (33 cured, 9 refused):
- 30: two chord points of the general section edge 10v1 (3v3's equivalent in b ∪ a), plus a lattice node on the row nearest the pole. The chord side is the 10v1 chord.
- 12: three boundary points: two 10v1 chord points and the pole vertex B0 (360°, 90°). B0 is where the seam meridian 1v1 meets the pole row. These are the 1e-7 cells at δ 0.2, 0.1 and 0.07, and some others. The chord side is again the 10v1 chord. The seam meridian appears only as the edge whose end is B0; it is never a chord side.
- With a meridian (angle-holding) chord as a side: 0. With a meridian's end between two rows as a corner: only as the pole vertex B0, in the 12 boundary-only folds.

So these are the rim shape mirrored onto a curve neither coordinate holds: a near-pole chord of the section curve against a node of the row below. The full table (corners by kind and chord side, every first fold) is at /tmp/claude-0/s/898065150899/scratchpad/pole-map-first-folds.txt.
Inferred, not measured: 10v1 runs at v ≥ 89.6° over a few degrees of u, so near the pole its chords are nearly v-holding. I have not measured that.

2. The ×100 on-point cell under LANE_CLEAR_DIV, face 8v1, δ 0.1:
- The one correction round reads 4 triangles over δ (a mirror quad), each at bound/δ = 1.0421. One is B207 (−311.5786°, 49.0909°), the interior node at (−308.5714°, 50°) and the interior node at (−311.5966°, 60°), corrected at its side's middle (−310.084°, 55°). The other three are its mirrors at ±v and at u −48.4214.
- The wider box drops exactly 4 nodes, (−311.5966°, ±50°) and (−48.4034°, ±50°). Each sits 0.018° in u and 0.909° in v from the boundary points B207/B219/B261/B249 on 13v1 and 18v1. The u box went from about 0 to 3.0252°/16 = 0.189°.
- Why today has no round (measured): 8v1's smallest column gap is about 0. The window end u0 = −315.00000000000006 sits one ulp from the division column −315, and the gaps count u0. So every node's u box is about 0, and those four nodes are laid.

The ×100 1e-9° cell (c 0.7071067811988888, δ 0.1):
- It still takes its one correction round, at the same four triangles (1.0421 δ) and the same four dropped nodes, with or without LANE_CLEAR_DIV. The bytes are identical (9ed2cf34b41ba6ee).
- There the end and the division point are laid once, so its smallest gap is already 3.0252°.
- So the on-point cell escaped the round today only because a one-ulp gap collapsed its clearance box. Under LANE_CLEAR_DIV it behaves like its 1e-9° neighbour.

3. Next: the near-threshold slivers.
