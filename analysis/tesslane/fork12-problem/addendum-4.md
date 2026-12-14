# Addendum 4 (2026-12-14T20:50Z): the implementer's measurements M-c (the wide spelling exactly) and M-d (columns from the rim's chord points, over the suites)

Asked: M-c, the spelling "any fold with a lattice node gives up its lattice nodes" exactly, on the ci set, the pole map and the cells; M-d, the columns hack over the ci set and the pole map with removal off, signed and wide, per face. Its reply, verbatim (the orchestrator has checked none of it; it was sent before the implementer had the designers' further asks):

(lattice-node-out) M-c (wide, exactly) and M-d (one division over the suites). Measured, probe uncommitted.

Spellings: signed; W = "≥1 lattice node and ≥1 boundary corner → all its nodes out"; wide = "any fold with a lattice node → all its nodes out"; od = one division (M-b hack), with the signed removal on; odoff = od with removal off.

M-c, ci set (`cargo nextest run --profile ci -p mesh`). I compared the per-face log (test, face, surface, fold/removal/correction rounds, outcome with triangle count), sorted, against the rule-off run, leaving out this branch's own new rows. Signed, W and wide are identical to off. No face takes a removal round. Wide vs W: identical in every logged field.

M-c, pole map (48 meshed cells): every spelling gives 39 mesh + geometry and 9 Folded, the same cells as off. Signed, W and wide all take removal on 30 face meshings, 408 nodes, at most 2 rounds and at most 63 nodes on one face. Wide vs W: identical.

M-c, torus cells (δ 1e9, 1, 0.5, 0.3, 0.2), signed / W / wide:
- r 0.1 c 0.54, 0.55, 0.56, 0.58: Folded / mesh / mesh at 1e9, 1, 0.5 and 0.3; all three mesh at 0.2.
- r 0.1 c 0.8, 0.85 and c 0.95 (face 1v7): all three mesh at 1e9, 1, 0.5 and 0.2; all three refuse at 0.3. At c 0.95 δ 0.2 the triangle counts differ: signed 182, W and wide 178.
- r 0.05 c 0.58, 0.85: all three refuse at 1e9 through 0.3 and mesh at 0.2.
- r 0.02 c 0.95: all three mesh at 1e9, 1, 0.5 and refuse at 0.3, 0.2. Rule off refuses at every δ (1e9 to 0.1), so the signed rule mends three of its δ.
- Most removal rounds on any face: signed 2, W 5, wide 5. Most nodes on one face: signed 24, W and wide 32.
- Wide and W differ in nothing I log, on any cell.

M-d, one division over the suites:
- ci set: the only torus faces that change are `join::tests::every_lane_reads_the_pieces_of_its_split`'s face 5v1: still meshes, triangles 46→52 and 48→60, with no rounds either way. No other ci face changes in outcome or rounds. Triangle-count and digest pins: the whole ci set passes under od (1 fail is the eps-inventory row, which my scratch `#[cfg(test)]` module trips; it is not od). No torus face takes a removal round under od.
- pole map: od changes nothing (the hack is torus-only, and the map's faces are spheres). The map's sphere faces still take the signed removal (30 meshings, 408 nodes), and with removal off (odoff) the map is the same 39/9. So on the map the removal runs but changes no outcome. On the ci set it never runs. The torus cells: od meshes all of them with removal on or off (M-b).
- Answer, as measured: with one division in, no face in ci, map or the row's cells needs a removal round to mesh. The only faces that still take one are the map's sphere faces, and they mesh without it.

Next: M-e (third corners), then M-f.
