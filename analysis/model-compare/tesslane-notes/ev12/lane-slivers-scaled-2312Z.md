(lattice-node-out) The sliver cells, scaled and translated, under DIV2 with (b) and laid-once in space, removal off. Probe @ 520aabce59.

- ×1e3 and +1e6 CANNOT BE BUILT at the witness tolerance. `finished` refuses both with `OutsideSessionBox` (the session box at ε 1e-9: a ring of radius 1,000 is past the X/Z walls by 100; a body shifted by 1e6 is past X, Y and Z by about 999,000). So I ran the largest that fit: ×100 (ring 100, tube 10, brick scaled) and +500 (the unit cell translated by (500, 500, 500)).
- Cells: the end ON the division point (c = cos 45°), and 1e-3°, 1e-6°, 1e-9° before it. δ 1e9 and 0.1. Each at ε 1e-9, 1e-6, 1e-12 with δ fixed, mesh bytes hashed.
- ×1: all mesh (120 triangles on-point, 140 with a sliver, at δ 1e9). Bytes identical across the three ε in every cell. No round.
- ×100: all mesh (120 / 140 at δ 1e9; 6,688 at δ 0.1). Bytes identical across ε in every cell. ONE correction round, on the outer face 8v1, in the 1e-9° cell at δ 0.1, at all three ε alike (so it is not an ε effect). Not traced further.
- +500: all mesh (120 / 140; 184 at δ 0.1). Bytes identical across ε. No round.
- No cell goes from meshing to refusing.
- Every sliver is LAID under the in-space rule at every scale: the shortest, 1e-9° at radius 1 (1.7e-11 m), stands far above `cert::rounding_allowance` (1.8e-15 m at unit scale, about 8.9e-13 m at coordinates near 500). At ×100 the piece scales with the ring too.
- Not done: the three corner dots of each laid sliver against the fold read's bound. That needs a log inside `AnalyticRow::folded`, which I have not added.

Still open from your lists:
- what the wide tilted cylinder's one correction answered (plain arm only; it does not rise under (c)/(b));
- the v-axis arm, for C as asked;
- the corner-dot log above.
The unit branch is unchanged and green at 2ed66a9956.
