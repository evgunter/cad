7i follow-ups, part 2. Branch tesslane/pieces-a-turn-traces @ 3c9a6e4c7 (main merged in, tracker text only, lint ok). Measured on main 653174760, debug. Throwaway hook and scratch tests, none pushed. Read: validate::folded with ties, chord in its own loop direction. "Nearest" and "face side" are taken IN 3-SPACE.

HEADLINE
- On planes, cylinders and cones, 3-space T2 is 0 on every face that meshes right in this batch, at N = 8 and N = 5.
- It is nonzero on every body that refuses or meshes wrong by a crossed chord.
- Two caveats follow: the unrolled reading misses a band of frustum heights, and the torus control fails.

1. FRUSTUM BY HEIGHT (r 0.95/1, δ 0.0728 → 40° large / 45° small chords, N = 8):
   - h 0.0225: T2 1 (point at 180°); main FoldedTriangle.
   - h 0.0231: T2 1; main FoldedTriangle. A strict fold: dots −1.73e-4, −1.73e-4, +2.27e-4, bound 1.2e-15.
   - h 0.0240: T2 0; main clean.
   - Computed: the unrolled chords cross only for h < 0.0228. So THE UNROLLED LENS MISSES h 0.0231, WHICH MAIN REFUSES; the 3-space T2 catches it, consistent with the designers' 0.0234.
2. T2 on walked faces: all strict, NO TIES. Frustum cone chord-corner dots: −0.0032 to −0.0057 (h 0.01), −4.9e-4 (h 0.0225), −1.7e-4 (h 0.0231); bounds about 1.2e-15. Every other T2 firing here is on a plane.
3. CROWNED DOVETAIL (slot bottom an arc, bulge ±0.1; +0.1 rises into the slot, volume 2.680 vs 2.650 plain at δ 0.01):
   - T1 4, T2 0 at δ 1e9 and 0.01, both signs, N = 8 and N = 5. Main clean.
   - The plain dovetail: T1 8, T2 0, clean.
4. PINCH:
   - The extrude door refuses a touching hole (profile NonSimple, Touch). The square plate less a rod tangent to its side refuses at the boolean (EdgeInFace, Tangent).
   - Disc r 1 less a rod r 0.2 at (0.8, 0), tangent inside the rim at (1, 0):
     - N = 8, δ 1e9 and 0.1: T2 4, ALL EXACT TIES (hole points on the outer chords' lines, e.g. (0.941, 0.141) on (1, 0)→(0.707, 0.707); dots about 1e-17, bound 1.4e-15). Main refuses UnresolvedWinding.
     - δ 0.01: T2 0, main Ok but check_mesh NonManifoldEdge{count 4}. The body has an edge four faces meet at the tangent line, so "wrong" is not settled.
     - N = 5: δ 1e9 Triangulation (T2 4 ties); δ 0.1 and 0.01 the same non-manifold mesh, T2 0.
5. HAND SPLITS (Body::split_edge), N = 8:
   - 7g disc (hole 0.97), both outer circles split at 22.5°: δ 1e9, 1, 0.1 all mesh CLEAN, no triangle covers the hole's centre (HOLE PRESENT), signed volume 0.2920, T2 0.
   - 7a ring, outer rim split at 135/180/225°: δ 0.0728 and 0.075 mesh CLEAN, volume 1.0066, T2 0.
   - "Outward-wound" here means check_mesh clean plus positive signed volume.
6. N = 5 vs N = 8 (T2, main):
   - frustum 3 FoldedTriangle | 3 FoldedTriangle
   - ring 3 Triangulation | 3 Triangulation
   - disc 0.97, δ 1e9/1/0.1: 16 wrong | 12 wrong
   - disc 0.97, δ 0.01: 0 clean | 0 clean
   - DISC 0.90, δ 1e9: 0 clean | 12 WRONG (MismatchedWinding; the pentagon chord passes 0.809)
   - plain cylinder (8/8/13/23 chords | 5/7/13/23, counts computed): 0 clean | 0 clean
   - plates, dovetails: 0 clean | 0 clean
   - ci set at N = 5: 1916 calls, 223 tests, 7288 faces. T0 9.59 M, T1 156, T2 4 (the same thin D prism refusal row). Straight T1 6,016. Its reds are the known N = 5 rows plus the hook's eps-inventory row.
7. TORUS CONTROL (rule not asked; read separately, in 3-space):
   - The 7e cells, N = 8: tube 0.1 / box 0.85 (refuses FoldedTriangle): T0 540, T1 16, T2 0. Tube 0.25 / box 0.5 (clean): T0 432, T1 12, T2 0. So T2 does not see the thin-torus fold, which is a LATTICE node past a rim chord, not a boundary point.
   - ci set at N = 5, torus faces: T2 1,369 in 26 tests, nearly all right meshes (genus donut 40, every_donut_split 270, ...). Many are ties at a tube top/bottom corner (dot 0.0), e.g. a chord of the tube's own minor circle (1.524, ∓0.155, 0) against (−0.165, −0.5, −1.993) across the hole: dots 0.586, 0.586, 0.0.
   - So the 3-space lens does NOT transfer to the torus.
8. Per face fired and what main does: in the tables above, and in the row's 7i/7i-further sections. In the ci set (both N), T2 fires only on the D prism, whose test holds it to a refusal.

Not run: the slow set, sweep, ci torus faces at N = 8. Worktree removed.
