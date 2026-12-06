REVIEWER lane, PR 8331 — ask (1), the thin ring that meshes closed with a negative volume. Ask (2) noted: I stay available and the probe is kept.

Body (`thru:0.1:a-b` in the probe I sent; ε 1e-9, release): the unit ball `ball_poled_y(1.0)` at the origin, less a rod along z through its centre of radius r = √(1 − z0²) with z0 = 0.1 (r = 0.99498743710662), `profile::circle((0,0), r)` on `SketchPlane::xy_at((0,0,−2))` extruded 4 along z, both finished; `topo::subtract(ball, rod, Tol::witness())`. What is left is the equatorial ring of the ball outside the rod: 0.2 tall in z, 0.00501 thick at z = 0. Its volume in closed form is π·h³/6 with h = 0.2: 0.004188790.

Door: `crate::tessellate(&body, δ, Tol::witness())`, then `validate::check_mesh` (true in every line), my directed-edge census (`open 0`: every directed edge once, its reverse once), a 21-point sample per triangle against the sphere, the cylinder and the rod's cap planes (dev/δ), and the divergence volume Σ p·(q × r)/6 over the triangles as wound.

Raw lines, base 23b86d3d7f:
```
MESH|thru:0.1:a-b|1e-1|Ok|verts 473|tris 946|0.002s|check true|open 0|dev/δ 0.419|vol -0.005904940
MESH|thru:0.1:a-b|2e-2|Ok|verts 1058|tris 2116|0.005s|check true|open 0|dev/δ 0.236|vol 0.001015498
MESH|thru:0.1:a-b|5e-3|Ok|verts 1028|tris 2056|0.007s|check true|open 0|dev/δ 0.498|vol 0.002188874
MESH|thru:0.1:a-b|1e-3|Ok|verts 2800|tris 5600|0.016s|check true|open 0|dev/δ 0.947|vol 0.003676890
MESH|thru:0.1:a-b|2e-4|Ok|verts 8881|tris 17762|0.117s|check true|open 0|dev/δ 0.948|vol 0.004073748
```
head 45808492b7, the same cells:
```
MESH|thru:0.1:a-b|1e-1|Ok|verts 197|tris 394|0.001s|check true|open 0|dev/δ 0.419|vol -0.004821415
MESH|thru:0.1:a-b|2e-2|Ok|verts 370|tris 740|0.002s|check true|open 0|dev/δ 0.236|vol 0.001420135
MESH|thru:0.1:a-b|5e-3|Ok|verts 408|tris 816|0.005s|check true|open 0|dev/δ 0.498|vol 0.002769615
MESH|thru:0.1:a-b|1e-3|Ok|verts 1372|tris 2744|0.011s|check true|open 0|dev/δ 0.947|vol 0.003806745
MESH|thru:0.1:a-b|2e-4|Ok|verts 5625|tris 11250|0.050s|check true|open 0|dev/δ 0.961|vol 0.004105512
```
What is measured and what is not. Measured: at δ 1e-1 the mesh is closed, passes `check_mesh`, every sampled point is within 0.42 δ of the body's surfaces, and its signed volume is negative on both trees (−0.0059 base, −0.0048 head) where the body's is +0.0042; the volume turns positive by δ 2e-2 and converges on the closed form from below. Not measured: why. The ring is 0.005 thick against a δ of 0.1, so an outer face chorded inside the inner one would give this, but I did not look at the triangles, check for self-intersection, or read which face's contribution carries the sign. It is the same on the base, so it is not this unit's. Command: `RP_BODIES=thru:0.1:a-b RP_DELTAS=1e-1,2e-2,5e-3,1e-3,2e-4 cargo nextest run --release -p mesh --lib --no-capture -E 'test(rp_mesh)'`.
