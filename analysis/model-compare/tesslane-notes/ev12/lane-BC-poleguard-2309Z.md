(lattice-node-out) B, C, and the `repeat_columns` cell. Measured, DIV2, removal off. Probe @ 3a62476af0.

B. The mid-step two-rim cells: brick y ∈ (0, 2), the y = 0 arc's end at −22.5° (c = (1 − r)·cos 22.5°), tubes 0.01 (c 0.91464) and 0.005 (c 0.91926), δ 1e9 and 1.
- Plain: all 4 FOLD on the inner face 1v7 (29–30 fold rounds). First fold: N14 (−315°, 225°) lattice node, B9 (−360°, 225°) a seam-ruling point, B5 (−337.5°, 180°) the arc's END vertex. The same shape as at tube 0.05 and 0.02.
- (c) and (b): all 4 MESH (190 / 210 triangles). NO face takes a fold or correction round, the OUTER face 2v5 included, where (c) puts the imported point mid-step on its rim.
- So on B (c) and (b) do not differ.

C. A neighbour across a MERIDIAN rim: built as two half-turn tori (each the circle revolved π) turned half a turn against each other and UNITED, less the box x ∈ (c, 2). The union keeps the halves' torus faces apart, so the inner half is two faces sharing meridian circles at u 0 and π. Cells r 0.05 c 0.85, r 0.02 c 0.85, r 0.05 c 0.8; δ 1e9 and 1.
- Main (no hack): r 0.05 c 0.85 FOLDS (faces 7v5 and 10v1, 18 fold rounds each); the other two mesh.
- DIV2 plain, (c), (b): all 6 runs MESH, no round on any face. Two runs per body (outer pair, inner pair), route_disagree 0.
- BUT the arm divides only u. A meridian rim holds u, so it is a rim along the OTHER axis, and the arm neither divides v nor imports a v-end onto it. What C asks (an inner face's arc end imported onto the meridian at mid-step of the v division) is NOT tested by this: it needs the arm on the v axis, which I have not built. Say if you want it; it is the same code with the axes swapped, plus the v division's own count rule (rows are not a turn count on a torus's v; the sphere's v is a half turn).

`repeat_columns`' cell (#678's shape under the division): the existing sphere-wedge row's body, `sphere_wedge(θ)` ∩ brick x < 0.8, given a LATITUDE rim by also cutting y < 0.5. Its sphere face 3v1 then has a pole side at v −90° from u 0 to u θ, and a coordinate-line rim at v 30°.
- θ = 1.0 rad, δ 0.2: n = 8 (set by the face's lattice), so the division puts EXACTLY ONE column (45°) strictly between the pole side's two copies (0° and 57.30°). That is #678's shape, which `repeat_columns` exists to clear and the division bypasses.
- Plain arm: MESHES, check_mesh passes (no NonManifoldEdge), 24 triangles, no fold or correction round. Rows at v −50° and −10°.
- (c): the latitude rim's end at u 22.52° becomes a second column, so two columns stand between the copies, which is not the shape. Meshes, 26 triangles.
- θ 0.6 and 1.5, and δ 0.05 at all three θ: mesh under plain and (c), no round.
- So the one cell built in the shape does not go non-manifold. INFERRED, not traced: the lattice's first row (v −50°) is far enough from the pole that the column's nearest node does not fan both pole copies. A cell with a row nearer the pole might.

Remaining: the sliver cells ×1e3 / +1e6 under DIV2 with corner dots; what the wide tilted cylinder's one correction answered (plain arm only); the v-axis arm if you want C done properly.
