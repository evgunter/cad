near-pole-circle: the corpus cost run is in, and nothing needs a ruling. It covered `mesh` whole (603 rows) and `sweep`'s 72 meshing modules (692 rows), at fold budgets 6 and 32.
- Only 31 faces enter the fold cure at all. Every other face takes 1–3 rounds and is unchanged.
- The only faces that reach 6 are the six 1e-7 faces of `spheres_crossing_off_every_edge`. At 32 they refuse in 0.50–0.62 s, against 0.04–0.08 s at 6.
- Across the beside-a-pole δ sweep, the slowest refusal is 2.6 s at δ 2e-4, against 1.2 s at 6; most of that is the face's δ work.
- No pinned fold meshes now.
- PR 7573's 31 lost cells are not in the tree as folds (its foot cured them), and none of its rows reached 6.
- The fold-in-hand change is built: a refusal before the census reads a fold-cure rebuild is returned as `FoldedTriangle`.
Carrying on with the fix list.
