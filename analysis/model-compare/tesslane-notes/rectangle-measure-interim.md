RECTANGLE-MEASURE interim (branch tesslane/rectangle-measure @ 192ee24fd7, base dfa1b3c780). mesh suite only so far; sweep, tour/tess-meter and the switched-suite pin count are still running.

Seam: crates/mesh/src/measure.rs. In route_of, a face the doors certify a rectangle (no split side) goes to Route::Trimmed(Trim::Structural) when the switch is on: CAD_MESH_RECTANGLES_ON_CHART_LANE=1, or per thread for the shadow run. The shadow run (CAD_RECT_MEASURE_OUT=dir) re-meshes every tessellate call that has a curved-lane face at δ, 2δ and δ/2 on both lanes (release build, RAYON_NUM_THREADS=1, median of 3). A face the chart lane refuses stays on the curved lane and the run is retried. Per-face notes come from the lanes. Tables: measure/rectangle-lanes/mesh-suite.md.

Mesh suite, 7190 distinct bodies (most from the sizing_theorem_rows sweeps). Ratio is chart/curved triangles per face at base δ:
- Cylinder: 3466 faces, all exactly 1.000 at all three δ.
- Spindle: 23 faces, all 1.000.
- Sphere: 1527 faces, 1442 at 1.0. The 85 that are not are pole faces at nu=2: the curved lane's pole_columns makes 3 columns, the chart lane's repeat_columns doubles to 4, giving 1.333. That is two pole rules disagreeing.
- Torus: 1876 faces, 1867 at 1.0. Seven are coarser on the chart lane (0.67, still within δ). These are quarter-arc fillet bands, where the curved lane's span reads over π/2, so nv is 3 against 2. One extreme torus (R=10, r=0.05, δ ≥ r) takes fold points, up to 6.2×.
- Cone: 1735 faces, median 11.5, p90 51, max 6151, total/total 29 (coarse 20.6, fine 41). All of it is the cone arm's graded lattice_rows (chart_table.rs lattice_rows). The curved lane has nv=1. Corrections are 0 on both lanes, and the boundary point counts are identical. So the cone half of the 'stop' rule fires on rows alone. This is open item a-cone-and-a-spline-cylinder-keep-the-rows.
- Within δ (my 7-point sampled distance): no face on either lane over δ(1+1e-9). Every body that both lanes meshed is closed and wound on both lanes.
- Chart-lane refusals where the curved lane meshed (base δ):
  - Cylinder, DomainUnread LiftGap: 9 faces, the d9 corpus.
  - Sphere, Cone and Torus, DomainUnread OuterOpen: 15 faces.
  - Cone, SphereTrimShape DevelopedMerge: 2 faces.
  - Sphere, SelfTouchingTrimLoop: 1 face, the slit ball.
  - Torus, FoldedTriangle: 1 face, the extreme torus at δ=3.
  - Sphere, CertificateExceeded: 2 faces, but that is a row that forces the step scale.
  - I have not yet read each raising site.
- One face goes OOM: the chart lane on winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it was SIGKILLed for memory. Still investigating.
- Time per face, chart over curved (median of ratios): cylinder 0.82, sphere 1.25, torus 1.18, spindle 1.58, cone 5.96.
- Pole cells: 1328 sphere faces reach a pole (gap 0). None comes within (0, 1e-2) without reaching it.
