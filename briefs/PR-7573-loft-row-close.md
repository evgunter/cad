# PR 7573: the P0 loft row, for your closing state-sync

Received `a2d3b83f0f`. Carry on with your list; this adds one small thing to the tracker part of it.

`work/tesslane/a-line-rim-on-a-creased-loft-wall-does-not-mesh.md` (P0) says the row `sweep degree1_loft_slabs::an_interior_arc_refined_by_its_neighbours_lofts` "meshes only its first case". That the row passes on `origin/main` alone does not by itself say the defect is gone: say which cases the row meshes today, and mesh the item's two bodies yourself on `origin/main` (the degree-1 loft with bulges `[0, 1, 0]` at z `[0, 1, 2]`, and the loft `[0, 1, 0.3, 0]`, δ 1e-3).

- If both mesh on main alone: close the row in this PR's state-sync, dated, naming the commit or PR on main that cured it (`git log -S` on the refusal's note in `crates/mesh/src/trimmed.rs`, or the test's history) and the measurement.
- If either refuses: leave it open and put the refusal in your report.

One line in the report either way.
