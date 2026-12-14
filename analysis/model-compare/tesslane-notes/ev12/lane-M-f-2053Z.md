(lattice-node-out) M-f: two rims chorded differently. The torus (R 1, r) less the brick x ∈ (c, 2), y ∈ (0, 2), z ∈ (−2, 2). Measured, probe uncommitted, δ 1e9, 1 and 0.3 (every cell answers the same at all three).

The inner face is 1v7, window u −360°..0° (a full turn), v 90°..270°. Its rims carry 7 and 9 points: the rim the brick cuts and the one it does not are chorded differently. The outer face 2v5 takes 4 fold rounds and meshes in every spelling.

| cell | off (main) | signed | od (one division, signed on) | od, removal off |
|---|---|---|---|---|
| r 0.1 c 0.8 | meshes | meshes | meshes | meshes |
| r 0.1 c 0.85 | Folded 1v7, 18 fold rounds | Folded: 1 removal (2 nodes), then 20 fold rounds | MESHES: 1 removal round, 2 nodes, 0 fold rounds | Folded: 18 fold rounds |
| r 0.05 c 0.8 | Folded, 18 rounds | Folded: 3 removals (10 nodes), 19 fold rounds | Folded: 2 removals (8 nodes), 18 fold rounds | Folded: 17 fold rounds |
| r 0.05 c 0.85 | Folded, 18 rounds | Folded: 3 removals (10 nodes), 19 fold rounds | Folded: 2 removals (10 nodes), 18 fold rounds | Folded: 17 fold rounds |

What this adds to M-d, as measured:
- With the rims chorded differently, one division alone does not mesh r 0.1 c 0.85. One division and the signed removal together do: 1 round, 2 nodes. So this body has a face where the removal earns its place with one division in.
- At r 0.05 nothing measured meshes this body: not signed, not od, not od + removal.
- My hack takes its columns from BOTH rims' points, so on this face the columns are the union of two different chordings. Each rim's chord has columns from the other rim inside it. That is likely why one division alone is not enough here (inferred, not traced).
- I did not run W or wide on this body; say if you want them.

That completes M-a to M-f. The probe is still alive in the container. Resuming the unit's rows (mutation table, M4's re-run) unless you say otherwise.
