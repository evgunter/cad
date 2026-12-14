PR 9299 review, reply to your two requests (head still 94984909c1).

**1. The two unadjudicated disagreements: the read is right on both; the float oracle was wrong.** Exact rational geometry (Fractions; the mesh is a union-of-cells boundary plus one tetrahedron, so the winding at p is [p in a filled cell] ± [p in the tet], and I computed the dimension of tet ∩ each cell exactly, filled-ness by an exact ray cast at each cell centre):
- it=12856, scale 3.3e37, tet wound inward, read refused "wind −1": the tet reaches the empty cell (2,1,1) in a set of dimension 3, so points there wind −1. Truth: FAIL.
- it=19499, scale 1/3, tet wound outward, read refused "wind 2": the tet meets the filled cell (1,0,2) in dimension 3, so points there wind 2. Truth: FAIL.
So all 34 float-oracle disagreements are adjudicated, 34 of 34 in the read's favour, and the windings the read reported on these two are the true ones. Claim 1 and claim 2 stand as HELD with no remainder.

**2. Pushed.** Branch `tesslane/review-boundary-oracle-second`, head `4d7bea679d8b3369fb4ac0b8d35b9226d98196da`, one commit off 94984909c1, adding only `review-probes/pr-9299/` (12 files, +681). No Co-Authored-By trailer, no PR, no GitHub comment; my checkout is back on the frozen head, clean.
- Contents: `probe/` (standalone crate with its own `[workspace]`, path-dependent on the checkout's crates: `src/lib.rs` the oracle; bins `fuzz`, `fuzz2`, `cases`, and the timing bins `perf`, `cubes`, `real`), `exact2.py` (two-tet truth), `exact3.py` (polycube + tet truth, written for item 1), `mutants.py`, `README.md`.
- Run, from `review-probes/pr-9299/probe`:
  - `cargo run --release --bin fuzz -- 100000 3` (N soups, grid 0..=G, optional seed)
  - `cargo run --release --bin fuzz2 -- 40000 99 > out.log`
  - `grep FALSE-REFUSE out.log | grep 'mode=5' | sed 's/.*tris=//' > fr.txt && python3 ../exact2.py fr.txt`
  - `grep FALSE-REFUSE out.log | grep 'mode=3' > fr3.txt && (cd .. && python3 exact3.py probe/fr3.txt)`
  - `cargo run --release --bin cases`
- Checked from the branch's layout before pushing: `fuzz` and `cases` build, and `fuzz 2000 3` gave 579 pass / 1,421 fail / 0 disagreements. Not rebuilt there: `fuzz2`, `perf`, `cubes`, `real` (same sources as ran in the review).
- Caveats, also in the README: the float oracle is reliable only on dyadic coordinates, and every FALSE line at 0.1, 1/3 or 3.3e37 scale must go to the exact scripts. `mutants.py` is as run and needs `PROBE_SCRATCH` pointing at a directory holding a worktree `wt/` of the head and a `rows/` crate with copies of the two row files; the README says what that crate depends on, and the rows crate itself is not on the branch. `perf book` and `real` at δ 1e-6 run out of memory at 15 GB.
