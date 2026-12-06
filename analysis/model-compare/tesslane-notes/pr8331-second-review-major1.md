REVIEWER lane, PR 8331 second review @ 45808492b7 — MAJOR 1 (DEMONSTRATED), sent as soon as shown. Review continues.

**MAJOR 1 — at ε 1e-12 the rod by the pole, ball less rod, refuses on the head at four δ of twelve where the base meshes all twelve; the unit pins and stands down one of them.** Claim 8 is falsified at that ε row beyond the cell that was ruled, and the PR's "What still refuses … At ε 1e-12: one cell of `spline_section_trims`' rod by the pole" is not the whole list over its own δ range (2e-1 … 2e-4). The ruling I was given says "one cell … A less B at δ 2e-2, ε 1e-12 only"; as built, the same face of the same body refuses the same way at δ 2e-1, 1e-1 and 7e-2 too, which no row reads (the row's δ grid holds 2e-2 only of the four). I am not re-litigating the stand-down; its stated extent is wrong on the facts.

Body: the suite's own (`spline_section_trims::rod_by_the_pole(1e-2)`): `ball_poled_y(0.3)` at the origin, a rod of radius 0.1 along z from −1 to 1 at y = 0.3 − 0.01 − 0.1, `topo::subtract(ball, rod)`. Door: `crate::tessellate(&body, δ, Tol::witness())` then `validate::check_mesh`, release, `CAD_TOLERANCE_EPS=1e-12`. Same probe file on both trees.

Raw lines, head (45808492b7):
```
MESH|rod:1e-2:a-b|2e-1|ERR UnresolvedWinding { face: FaceKey(2v1), unresolved: Unresolved { corners: [[-1.490654912009783e-11, 0.28999999…
MESH|rod:1e-2:a-b|1e-1|ERR UnresolvedWinding { face: FaceKey(2v1), … corners: [[-1.490654912009783e-11, 0.28999999…
MESH|rod:1e-2:a-b|7e-2|ERR UnresolvedWinding { face: FaceKey(2v1), … corners: [[-1.490654912009783e-11, 0.28999999…
MESH|rod:1e-2:a-b|5e-2|Ok   3e-2 Ok
MESH|rod:1e-2:a-b|2e-2|ERR UnresolvedWinding { face: FaceKey(2v1), … corners: [[-1.490654912009783e-11, 0.28999999…   (the pinned cell)
MESH|rod:1e-2:a-b|1e-2|Ok   5e-3 Ok   2e-3 Ok   1e-3 Ok   5e-4 Ok   2e-4 Ok
```
base (23b86d3d7f), same cells, same ε:
```
MESH|rod:1e-2:a-b|2e-1|Ok|verts 44|tris 88|check true|open 0|dev/δ 0.204
MESH|rod:1e-2:a-b|1e-1|Ok|verts 44|tris 88|check true|open 0|dev/δ 0.408
MESH|rod:1e-2:a-b|7e-2|Ok|verts 44|tris 88|check true|open 0|dev/δ 0.583
MESH|rod:1e-2:a-b|5e-2|Ok … 3e-2 Ok
MESH|rod:1e-2:a-b|2e-2|Ok|verts 104|tris 208|check true|open 0|dev/δ 0.797
MESH|rod:1e-2:a-b|1e-2 … 2e-4|Ok at each
```
Extent, head at ε 1e-12, 144 cells (δ 2e-1, 1e-1, 7e-2, 5e-2, 3e-2, 2e-2, 1e-2, 5e-3, 2e-3, 1e-3, 5e-4, 2e-4): the rod at gap 1e-2 under A∪B, B∖A, A∩B; A∖B at gaps 3e-2, 1e-3 and −0.05; tilted pair d 1e-3; circle beside the pole 1e-3 (a∪b) and 1e-5 (a∖b); cone and ball d 1e-3; a rod through the ball's centre: all mesh, closed, within δ. Only the four cells above refuse. At ε 1e-9 and 1e-6 the same body meshes at every δ on the head.

What I have not established: the mechanism at 2e-1, 1e-1, 7e-2. The refusal's first corner is the one the filed row gives for the 2e-2 cell (a chord point 1.49e-11 off the pole axis at y 0.29), so it reads as the same side through the axis, but I measured the outcome, not the split. Nothing here says the cure is the schedule's rather than the join's; what is shown is that a part which draws on main at ε 1e-12 stops drawing at four coarse δ on the head, three of them unpinned and unlisted.

Source. Probe `rp_mesh` (uncommitted, include!'d at the end of `chords::tests`); the body builder, verbatim:
```rust
"rod" => {
    let gap = f(1);
    let ball = placed(0.3, Affine3::identity(), Vec3::zero());      // ball_poled_y(0.3, 0, tol), finished
    let y = 0.3 - gap - 0.1;
    let rod = rod(0.1, -1.0, 2.0, Vec3::new(0.0, y, 0.0));          // profile::circle r, extruded 2 along z from z0 −1, translated, finished
    (op(&ball, &rod, parts[2]), …)                                   // "a-b" => topo::subtract(a, b, tol())
}
…
let out = crate::tessellate(&b, d, tol());                           // then validate::check_mesh, my directed-edge census and distance sample
```
Command, in each tree: `CAD_TOLERANCE_EPS=1e-12 RP_BODIES=rod:1e-2:a-b RP_DELTAS=2e-1,1e-1,7e-2,5e-2,3e-2,2e-2,1e-2,5e-3,2e-3,1e-3,5e-4,2e-4 cargo nextest run --release -p mesh --lib --no-capture -E 'test(rp_mesh)'`.
