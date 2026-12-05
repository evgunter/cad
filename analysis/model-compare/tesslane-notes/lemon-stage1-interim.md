thin-lemon-band — stage 1 interim (tree: branch head 48454945ffc + tracker commit, uncommitted probe + eprintln instrumentation only)

1. THE CELL. Full lemon, curved lane (route Curved), spindle arm of curved::grid_counts.
- R −0.999 / −0.9999 at δ 1e-2: Ok, (nu,nv) = (8,3) / (8,2), 32 / 16 tris, check_mesh ok, check_winding ok.
- R −0.99999: δ 1, 0.3, 0.1, 3e-2, 1e-2 → PANIC (tessellate::joined's chord census, "chord segment Some((0,2)) is an edge of 0 face triangles"); δ 3e-3 → Ok nv 2 (16 tris); 1e-3 → nv 3 (32); 3e-4 → (11,5) 88; 1e-4 → (18,8) 252. All Ok ones close and wind.
- Patch at the stop: polygon = 6 entries, ids 0 (top apex, pole) at u=0 and 2π, 2 (wrap meridian's one chord point, v≈0) at u=0 and 2π, 1 (bottom apex, pole) at both. vspan 0.0089 rad ≤ the spindle's lattice step lv, so nv = ceil(vspan/lv) = 1, the row range 1..nv is empty: interior 0. nu = 8 is irrelevant (no rows). The CDT's 4 triangles are (2,0,0), (2,1,2), (1,1,2), (2,2,0): every one repeats an id (pole collapse or the seam's two copies of id 2), all dropped. Patch: 0 triangles. The census reads chord segments (0,2) and (2,1) of the wrap edge with 0 uses (owed 2: the face is on both sides of its wrap edge).
- Why: on a wrap strip (both u-sides one edge) whose BOTH rows are apexes, every boundary point lies on the one meridian, so with no interior row the CDT has no point off that planar curve; any triangle it could keep would be flat in the meridian plane anyway. pole_columns floors nu for poles; nothing floors nv for the two-apex wrap.

2. CLASS (δ ∈ {1, 0.1, 1e-2, 1e-3}, full revolve unless noted):
- panic: full lemon whenever vspan ≤ lv, at every scale: (R,r) = (−0.99999,1) δ≥1e-2; (−0.0999,0.1) δ 0.1, 1e-2; (−0.09999,0.1) δ 0.1, 1e-2; (−9.9999,10) δ 0.1. These are all valid bodies; same cell, same mechanism.
- mesh Ok, closed, wound: lemon LUNES (θ 0.5, 2, 4; R −0.99999 and −0.999) at nv 1 — the two sides are distinct meridians, CDT keeps 2 triangles (spindle nu 3 nv 1 → 2 tris); ball r 1e-3 and 0.1, whole and lune (sphere nv ≥ 4: angular cap on a π span); ball cap of sagitta 1e-3 and 1e-5 (sphere nu 16 nv 1, one apex + rim fans); torus band h 1e-3, 1e-5 (torus nv 1, two rims); cylinder and cone slivers h 1e-3, 1e-5 (nv 1 by design). 
- typed refusals: none in the table. Only member that stops: the two-apex wrap strip at nv 1, i.e. full-revolve spindle (lemon) faces. Sphere can't reach it (vspan = π > cap). Blind spot: the trimmed lane's spindle (a lemon with a ring/cut) — not probed yet; will probe in stage 2.

3. JOIN: on the full lemon there is one face and no F≠G chord, so the pair trigger cannot fire; census Ok({}) with 0 triangles in. On the lunes every spindle and cap triangle is all-shared (2/2/2), but no spindle triangle has all corners toward ONE neighbour (its corners sit on both meridians), so the trigger does not fire there either; census Ok({}). Doesn't matter for the fix.

4. FIX (the lane's own, curved.rs only, no census/join/cross-face rule):
  In tessellate_curved, read off the polygon whether both rows are singular (a pole entry at v0 and at v1) and whether the strip wraps (an id at two distinct u, not a pole);
  grid_counts takes that and floors nv at 2 for such a face — the row analogue of pole_columns — in one place after the arm match, so any arm reaching that shape gets it (today only Spindle does);
  the interior row then gives nu−1 ≥ 2 points off the meridian, which is what R −0.99999 at δ 3e-3 already does naturally (nv 2, 16 tris, closed, wound);
  the face certificate still reads every triangle against δ, so "within δ" stays the lane's verdict, and the witness checks it by sampled distance.
  Expected to move: nothing pinned (every face it changes panicked before); lunes keep nv 1 since their sides differ. I'll confirm on the fast sets and goldens.

Going on to stage 2 unless you say stop.
