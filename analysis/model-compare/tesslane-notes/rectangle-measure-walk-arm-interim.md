RECTANGLE-MEASURE addendum, interim. Arm A is measured on mesh and sweep (release, median of 3) but not yet on the tour; the tour rebuild is running. Branch @ d320a34619. Tables: walk-mesh.md and walk-sweep.md.

## A. Ruled rectangles on the walk (measured)
Switch: CAD_MESH_RECTANGLES_WALK=1, together with the first switch. A cylinder or cone rectangle goes to Trim::Walked when trimmed::walkable admits it; otherwise it goes to the lattice arm. Declines are recorded at each `return false` in walkable.

**mesh**, cells counted at each of the three δ:
- Cylinder, 2975 cells: 2957 walked, 0 declined.
  - Of the 18 not walked, the body or face refuses on the curved lane too: denormal δ, the one-generator cylinder, the slit.
  - All 2930 that meshed on both lanes have triangle counts equal to the curved lane.
  - Max dev/δ is 1.0000 on both lanes; none over δ(1+1e-9).
  - Time, walk over curved: median 0.29.
- Cone, 647 cells: 643 walked, 1 declined.
  - The decline is "no rim run": loops_with_no_rim's one-seam cone, which the curved lane refuses as well.
  - All 643 have counts equal to the curved lane.
  - Max dev/δ 0.998 on both; none over δ.
  - Time median 0.44.
- No face refuses on the walk where the curved lane meshes it.

**sweep**:
- Cylinder 2397: 2396 walked; all equal to the curved lane; time 0.46.
- Cone 183: 183 walked; all equal; time 0.45.
- The worst deviation is equal to 1e-3. At 2δ the triangle counts are equal but the triangles differ: 0.883 against 0.888.

Pins (mesh, release, default ε, both switches on): 28 failed, against 34 with the lattice arm. The ones that fall away:
- issue685_nu1_sizing ×2 (the cone-strip counts)
- winding_rows::the_whole_frustum (the 5.4 GB allocation abort)
- split_rulings::a_cone_band_shorter… (DevelopedMerge)
- curved::tests::a_split_then_placed…
- join::tests::a_side_from_a_cones_apex…

quadric_pair_sections still aborts on allocation, so its memory is not the ruled faces. No test fails newly under the walk arm.

## B. Section 3, corrected (measured)
analyse.py now splits section 3 on the face's own curved-lane outcome (off.ok). Bodies are now told apart by their base digest plus their chart-lane refusals, because the re-charted and sense-flipped copies share the curved digest. Tables are regenerated.

Faces the curved lane meshes and the chart lane refuses (mesh, base δ):
- split_rulings cone band: DevelopedMerge.
- patch_memo re-charted cylinder: LiftGap.
- patch_memo sense-flipped cylinder: TrimLoopOrientation.
- Extreme torus: FoldedTriangle.
- At 2δ also the strutted cap: OuterOpen.

On every other face the curved lane refuses too, with these refusals:
- MeridianFreeCurvedFace: rim-only caps and the one-rim cylinder.
- SingleColumnCurvedFace: the one-generator cylinder, the torus on one meridian, the slit ball.
- UnsupportedCurvedDomain: the slit, D9 corpus.
- Triangulation: the strutted cap at δ and δ/2.

Tiers for the newly named body:
- patch_memo sense-flipped: tiers 1–2 ok; tier 3 and the finish both refuse CurvedSenseInverted{face 4}.
- The re-charted copy, as before: tier 3 refuses Pcurve Unminted; the finish passes.

## C. Readings (both confirmed, measured, debug)
1. Torus quarter bands (the_one_slit_band, faces 9 and 11): the curved lane's window vspan is 1.5707963267949521 (π/2 + 5.6e-14) and 1.5707963267949077 (+1.1e-14). At hv = π/4 exactly that ceils to nv = 3. The stored lift's span is exactly π/2, which gives 2 gaps and 1 row.
2. Thin lemon (chart lane, δ = 10h):
   - The box is u [0, 2π] × v ±0.004472.
   - The boundary is ids 0, 2, 1 at u = 0 and the same three ids at u = 2π: one meridian, seen at both ends of the chart.
   - The lattice laid is empty, because ceil(vspan/hv) = 1 gives no row.
   - So every CDT triangle joins copies of one id and is dropped, and chord (0, 2) gets no triangle; that is the census panic.
   - The curved lane floors the wrap strip at one row (meridian_rows).

## Not measured yet
Arm A on the tour (rebuild running).
