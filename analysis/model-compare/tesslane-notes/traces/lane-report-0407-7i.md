7i: report. Branch tesslane/pieces-a-turn-traces @ 7db8b7fda (main merged in, tracker text only, lint ok). Measured on main 1fb72c0d4, N = 8, debug. The hook is throwaway: it ran right after compute_chords, was not pushed, and no cut was built.

OUTCOME FIRST: THE DESIGNERS' EXPECTATION HOLDS ON EVERY BODY READ.
- T2 is 0 on every face that meshes right today.
- T2 is nonzero on the frustum (3), the shoulder ring (3) and the filled hole (16).
- It is also nonzero (4) on one ci body that refuses today: the thin D prism.
- T1 and T0 do NOT separate. T1 fires on right cylinders (7d's cross-tube triangle) and on right plates' straight sides (the dovetail claim holds). T0 fires on about half of all pairs.

What the hook read: faces of kind plane, cylinder or cone; every (chord, boundary point of the same face, not the chord's end); chord wound in loop order, face on its left.
- T0 = validate::folded on (chord start, chord end, point), tie = folded.
- T1 = T0 + foot on the whole curve (a conic over a full turn) strictly inside the span AND strictly nearer than both ends.
- T2 = T0 + arc foot strictly inside (nearer than both ends) + the point on the face's side of the arc (outward × tangent).
- Straight edges: T0, T1 with the line foot.
- CORRECTION within the run: the first pass counted end-feet as inside (sampled feet land a hair inside the span) and 1e-7-long degenerate chords. Corrected; the numbers below are the second pass's.

(a)+(d), per body: faces / curved pairs / T0 / T1 / T2 / straight pairs, T0, T1 — meshes today
- P1 frustum δ 0.0728, 0.075: 5 / 1246 / 679 / 3 / 3 / 90, 48, 0 — FoldedTriangle 6v1
- 7a ring δ 0.0728, 0.075: 6 / 1470 / 839 / 3 / 3 / 88, 48, 0 — Triangulation 6v1
- 7g hole 0.97, δ 1e9/1/0.1: 6 / 704 / 320 / 16 / 16 / 64, 16, 0 — Ok, check_mesh MismatchedWinding
- 7g hole 0.97, δ 0.01: 6 / 3200 / 1056 / 0 / 0 / 128, 16, 0 — clean
- 7g hole 0.90, δ 1e9: 6 / 704 / 304 / 0 / 0 / 64, 16, 0 — clean
- plain cylinder δ 1e9, 0.1 (8 chords), 0.03 (13), 0.01 (23; counts computed): 3 faces, T1 = T2 = 0 at every δ — clean
- plate with round hole δ 1e9, 0.1, 0.01: 8 faces, T1 = T2 = 0 — clean
- dovetail plate δ 1e9, 0.1: 10 / 0 / 0 / 0 / 0 / 160, 32, 8 — clean

Firing pairs:
- Frustum and ring: the three small-rim points of 7a/7c. E.g. chord (−0.5, 0.01, 0.866) → (−0.940, 0.01, 0.342), point (−0.672, 0, 0.672), arc foot (−0.707, 0.01, 0.707).
- Filled hole: all 8 hole points against chord (1, 0) → (0.707, 0.707), on both flat faces.
- Dovetail, T1 on straight sides, 4 per flat face:
  - slot bottom (2, 0.5) → (1, 0.5) against mouth corners (1.7, 1) and (1.3, 1), feet (1.7, 0.5) and (1.3, 0.5);
  - each flank against the far bottom corner, e.g. (1.7, 1) → (2, 0.5) against (1, 0.5), foot (1.735, 0.941).

(b) Pole map: 48 calls, 0 faces read (sphere bodies only).

(c) mesh ci set: 2018 tessellate calls, 223 tests, 7418 faces, 20.85 M curved pairs.
- T0 9,709,926; T1 157; T2 4. Straight: 239,094 pairs, T0 82,590, T1 6,214 in 63 tests.
- T2's 4 are all in split_rulings::a_thin_d_prism_split_on_every_line_edge_refuses_as_its_split_caps_do (a refusal row). A split point of the D's straight side stands between the arc's chord and the arc: point (0.898, −0.459, 5.792), chord (0.423, −0.449, 5.947) → (1.374, −0.469, 5.637), arc foot (0.895, −0.521, 5.786).
- Curved T1 by test:
  - pipe_notched_on_its_seam_meshes_at_every_delta 78 (meshes right);
  - mesh10r1 digest 10 (meshes right);
  - patch_memo sense-flip 4;
  - errors::two_faces_refusing... 45, m5_pr11 wall_wound_against_its_sense 11, iso_rectangle zero_width_slit 5 (refusal rows);
  - D prism 4.
- Every sampled T1-only firing is 7d's shape: one cylinder rim's chord against a point of the other rim within its span (pipe: chord (0.999, 0.039, 0.5) → (0.997, 0.079, 0.5), point (0.999, 0.040, −2), foot (0.999, 0.040, 0.5)). T2 excludes it: the point is not between chord and arc.
- One ci row fails under the hook, the_eps_inventory_is_pinned: the hook's own tolerance literals.

NOT READ: the slow set, sweep, faces of other kinds, non-conic curved edges in quantity (192 pairs in ci, none firing). The ci run took 17 min under the hook (one sizing test alone over 7 min). Worktree removed.
