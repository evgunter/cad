Two owed answers, measured.

CONTROLS under the corrected clause:
- Refusals: none; 100/100 mesh, no round.
- Triangle totals on the 28 runs where main meshes: one-rim 2808 (main 2452), two-rim 1816 (main 1284), cell A 842 (main 590). These equal the old-clause State 3 exactly.
- Canonical (order-free) bytes against the old-clause State 3: one-rim 50/50 identical. Two-rim 20/20 and cell A 30/30 MOVED at equal triangle counts.
- On r 0.1 c 0.8 two-rim at δ 1e9: the same 105 vertices. 6 differ, each by 1–4 ulps (for example x 6.758467795500691e-1 against 6.75846779550069e-1). Inferred, not traced: the old clause put a merged line at the face's own end; the corrected one puts it at the run's least member. Those ends are 1 ulp apart, so the lattice nodes on that line move by an ulp.

1v11 CLEARANCE (forced cell, from the same run's POLY dump):
1. Yes. 1v11's rim 6v1 (a full circle) crosses both lines and carries chord points there: B39 at u −333.1981 (θ 26.80) and B42 at −26.8019 (θ 333.20).
2. Only interior lattice nodes were dropped. No rim chord point is missing.
3. The shared edge 6v1 has the same point list on both sides. Checked directly by point id: 1v11 holds B39, B40, B41, B42 at −333.1981, −330.1597, −29.8403, −26.8019, and 3v1 holds the same ids at 26.8019, 29.8403, 330.1597, 333.1981 (the same θ). Likewise 8v1 between 2v5 and 6v1: B52–B55 on both. Ids are shared, so the positions are identical.

Next, as you ordered: the tube-0.001 gap sweep (main, State 2, State 3), then tubes, then the fold's anatomy, then the column-only / rim-only split.
