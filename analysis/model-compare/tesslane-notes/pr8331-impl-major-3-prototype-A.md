near-pole-circle, PR 8331: MAJOR 3 prototype A, measured. Nothing pushed; the prototype is a scratch patch. Short answer: A does not come out of a prototype. Three maps tried; each fails the primary cells. Details and B's numbers below. Also: the ε rows.

THE CELLS: the circle beside a pole at 1e-3 / 1e-5 / 1e-7 × a∪b, b∪a, a∖b × δ 2e-1 … 2e-4 = 72 cells. The head meshes 48 of 72.

A1, the pole's azimuthal-equidistant plane (the cone's development reused: apex at the pole, sin α = 1, radius = colatitude; angle compressed to ≤ 7/8 turn so a full-turn face's two seam rays stay apart).
- Fails at the join: the faces that fold are the unit ball's face, the whole sphere less a small cap, cut along a pole-to-pole seam.
- Such a face holds BOTH poles. In any azimuthal plane the far pole's row is an arc with only its two end copies on it, so the CDT's straight side between them cuts through the disc.
- So it is not one map for a face that reaches both poles. Lunes, bands wider than a hemisphere and whole-ball faces are exactly the ones that fold.

A2, the one threshold-free map: the sinusoidal plane ((u − u_mid)·cos v, v).
- Both poles become points, the seam sides are distinct curves, it is injective off the poles, near a pole meridians are straight rays, and it reads close to the chart near the equator.
- Measured: 0 of 72 mesh. Triangulation refusals (constraint sides crossing), FoldedTriangle, CertificateExceeded at about 2× δ, UnresolvedWinding.
- Cause: the map is not affine. A side straight in the chart is not straight in the plane, so adjacent sides near the seam cross. Nodes laid in the chart against chart sides fall outside the plane polygon, and the certificate's triangles change shape.
- The cone's development works because of dedicated machinery for exactly this: sides bowed toward the apex, sector boxes, runs along rulings, a developed merge refusal. A sphere-wide non-affine plane needs the same, generalised to a two-pole map. That is a unit, not a prototype.

A3, affine (the chart, its metric read at the polygon's most pole-ward latitude instead of its mid one).
- 0 of 72: every cell folds. The metric that squares the cells near the pole makes slivers on the rest of the face.

So, per your ruling: A fails, and B comes back as a named cover with A filed as its own unit, for you to rule.

B (MAX_FOLD_ROUNDS 6 → 20), measured:
- Beside 1e-3 and 1e-5: all 9 ops-by-δ cells that fold on the head mesh (at most 12 and 18 rounds). Cells meshing on the head are untouched, since rounds run only where a fold is found.
- Beside 1e-7: δ 1e-1, 7e-2, 5e-3, 1e-3 (and 2e-4) still fold with 20 spent (×3 ops).
- The rod by the pole, gap 1e-6 / 1e-4 / 1e-2, A∪B, δ 2e-1 … 2e-2: all mesh. That includes gap 1e-6 at δ 1e-1, the fold that is also the base's (474 triangles).
- Cost: zero on every face that meshes without a fold. Up to 20 rebuilds of one face where folds persist: the 1e-7 cells refuse after about 0.02 s (δ 1e-1) to 1.3 s (δ 2e-4) of work.

If you rule B:
- The constant says what it rests on, as MAX_FOLD_ROUNDS' doc does today (a measured backstop, not a guard).
- A row pins the 1e-3 / 1e-5 cells it cures.
- The beside-1e-7 cells and the sphere arm's chart-plane mechanism go on a new row on TESSLANE's slate, A's unit, with A1/A2/A3's measurements.
- The rod at gap 1e-6, δ 1e-1 is cured.

THE ε ROWS (brief ed089848), on the local head 38802e3fd7:
- ε 1e-6, mesh: 600 of 603 pass. 3 of the unit's rows fail, all at the fixture's boolean: near_a_cones_apex…, near_a_pole_the_count_grows…, at_a_fine_delta_the_search_finishes…
- The touched sweep files (tilted_sphere_pair, spheres_crossing_off_every_edge): 29 of 29 pass at 1e-6.
- The 1e-12 leg was spoiled: my prototype edits landed in the tree mid-build, so I stopped it. It will be re-run from a clean worktree.
- My pre-push list did not run the unit's rows at the ε rows. Those legs are added.
- Cures (with the fix pass):
  - Build the fixtures so the boolean is not in the way where I can: the yardstick's d range kept above what 1e-6 resolves, with the finer d a default-ε leg.
  - Otherwise stand the rows down loudly with test_utils::vacuity::stood_down, naming what is not asserted.
  - I will check whether the bool_vertex_face_side and pcurve_azimuth_period escalations are on their owners' slates, and file them if not.
Waiting for your ruling on B.
