RECTANGLE-MEASURE final report. Branch tesslane/rectangle-measure @ e84e7056f2; base dfa1b3c780. No PR opened.

## Corrections to the brief
1. One more chart than the brief listed: the curved lane also takes **Spindle** rectangles. They are measured below.
2. "Every face the dispatch gives Lane::Curved": a ruled rectangle with a split side never reaches Curved. It goes to Walked or Trimmed before the switch is consulted, so the switch does not touch it.
3. PR 8331 pole cells: no face has a boundary strictly within (0, 1e-2) rad of a pole. Sphere faces that reach a pole: 1328 in mesh, 456 in sweep, 7 more in sweep at 2.2e-16 (a tilted frame), plus tour pole faces. All of these, and only these, are the cells to re-take.

## The switch
crates/mesh/src/measure.rs. In route_of, where it would return Route::Curved(rectangle), it returns Route::Trimmed(Trim::Structural) when the switch is on. The chord pass then reads stored rows, and the domain is read from the stored lift.
- On for a whole run: CAD_MESH_RECTANGLES_ON_CHART_LANE=1.
- Shadow run: CAD_RECT_MEASURE_OUT=dir re-meshes each tessellate call with a curved face at δ, 2δ and δ/2 on both lanes.
  - Settings: release build, RAYON_NUM_THREADS=1, median of 3.
  - A face the chart lane refuses or panics on stays on the curved lane and the run repeats.
  - Lane notes: nu/nv/rows, boundary points off lattice lines, nodes laid, correction and fold points.
- Tables: measure/rectangle-lanes/{mesh-suite,sweep-modules,tour-tess-budget,wild}.md.
- Producer: analyse.py, which counts a body once (deduplicated by digest). Raw JSONL in data/.

## 1. Triangles, chart/curved per face (base δ; coarse and fine are in the tables)
Each row: count of faces, median, p90, max, min, total/total.

**mesh** (7190 bodies)
- Cylinder 3466: all exactly 1.
- Spindle 23: all 1.
- Sphere 1527: median 1, max 1.333, total 1.000.
- Torus 1876: median 1, max 6.17, min 0.67, total 1.000.
- **Cone 1735: median 11.5, p90 51, max 6151, min 1, total 29.0**.
  - Coarse total 20.6, fine 41.0. Over δ/2, δ, 2δ the ratio rises as δ falls.
  - Excluding the sizing_theorem_rows sweeps, cone is 276 faces, median 4.5, p90 31.6.

**sweep** (69 meshing modules, 1451 bodies)
- Cylinder 2502: 1.
- Spindle 59: 1.
- Torus 199: 1.
- Sphere 504: max 1.29.
- **Cone 195: median 2.84, p90 4.79, max 17.5, total 2.73**.

**tour tess-budget** (52 bodies, through demo-tour tess-budget)
- Cylinder 189: 1.
- Torus 81: 1.
- Sphere 125: p90 1.25.
- **Cone 26: median 2.66, p90 7.5, max 9.25, total 4.62**.

**wild** (4 bodies)
- Cylinder 15 and Torus 2: all 1.

The item's "7 to 86×" is now 1.0 on cylinders. Cones are 1–6151×, typically 3–12×.

## 2. Why the ratio is not 1
- **Cone: all of it is rows.**
  - The chart lane's cone arm (chart_table.rs lattice_rows, graded √|v| rows) lays 2–2050 rows. The curved lane lays nv=1.
  - nu is equal on 1662 of 1735 faces. Boundary points are identical (bverts equal on every face). Correction and fold points are 0 on both lanes.
  - So it is not the CDT, the chords or the correction.
- **Sphere: one pole rule against another.** Every face with ratio ≠ 1 (85 mesh, 9 sweep, 24 tour) is a pole face at nu=2.
  - The curved lane's pole_columns makes 3 columns; the chart lane's repeat_columns doubles to 4.
  - Result: 4/3 on a cap, 1.25 or 1.29 on the larger ones.
- **Torus:**
  - 7 faces are coarser on the chart lane (0.67), all quarter-arc fillet bands: the curved lane reads a span just over π/2, so nv is 3 against the chart lane's 2. Those 7 are within δ, which favours the chart lane.
  - The extreme torus (R=10, r=0.05, δ ≥ r) takes up to 270 fold points on the chart lane: 6.2×.
- **The item's claim** ("an iso-rectangle is the chart lane's case in which every boundary point is on a lattice line"):
  - It holds where the counts match: every cylinder, torus, spindle and non-pole sphere face, with rim points on columns.
  - It is false for cones as built. The rows cut the sides, and 1112 of 1639 mesh cone faces have rim chord points off the lattice columns: the development's columns are not the chord points.

## 3. Refusals and folds
Curved meshed, chart did not. Mesh suite, distinct faces, cause read at the raising site:
- **DomainUnread OuterOpen{winding}**: 8 faces, raised at topo pcurves_rings.rs face_lift_as.
  - Rim-only caps or bands whose outer lift winds once in u or v.
  - Examples: the sphere and cone apex caps, the one-rim cylinder, the torus bounded by one meridian, the seamed cap.
  - The curved lane closes these through the pole or the period; the chart lane has no domain for them.
- **DomainUnread Gap(LiftGap)**: 5 faces (no stored pcurve). Of the item's five witnesses only the slit is a rectangle (d9 corpus and iso_rectangle_door). The others:
  - patch_memo's re-charted body,
  - loops_with_no_rim's cylinder,
  - one-seam sphere and coincident edges (UnsupportedCurve, no pcurve cache).
- **SphereTrimShape DevelopedMerge**: 1 face, the short cone band in split_rulings (trimmed.rs developed_runs).
- **SelfTouchingTrimLoop**: 1 face, the slit ball (trimmed.rs CDT constraint).
- **FoldedTriangle**: 1 face, the extreme torus at δ=3 and 1.4 (fold budget).
- **CertificateExceeded**: 1 face, but it is an artefact (curved::tests forces STEP_SCALE with no correction budget).
- **Panic**: the chord census (tessellate.rs unpaired_chord_segment), on the thin lemon's spindle faces in sweep, at every δ.
- **Allocation abort**: 2 rows, the needle frustum (5.4 GB lattice) and quadric_pair_sections. Under no cap the frustum was OOM-killed.

The other way (chart meshes where curved refuses): **none**.

Both lanes panic on one body: the strutted cap at δ 0.2 panics the census on the curved lane as well.

## 4. Is each mesh right
- Every body both lanes meshed is wound on both lanes, in every source.
  - Closed on both lanes in mesh 7124/7124, tour 50/50 and wild 4/4.
  - In sweep, 12 bodies are open on both lanes alike (1438/1450 closed).
- No face on either lane is over δ(1+1e-9) by my 7-point sampled distance (closed form per kind).
  - Max dev/δ, chart lane: cone 0.998, cylinder 1.000 (lands at δ), sphere 0.997, torus 0.861, spindle 0.54.
- Coarser than the curved lane and still within δ: 7 torus faces in mesh, plus 1 sphere at 2δ.
- |ΔV|/|V| between lanes is ≤ 1e-2 everywhere except two:
  - apex_wedges: tiny volumes.
  - The extreme torus at δ ≥ r: 0.43 against 1.51. Not a δ defect, since δ > r.

## 5. Wall time per face (median of ratios chart/curved, base δ)
| chart | mesh | sweep | tour |
|---|---|---|---|
| cylinder | 0.82 | 1.13 | 1.20 |
| sphere | 1.25 | 1.29 | 1.23 |
| torus | 1.18 | 1.18 | 1.06 |
| spindle | 1.58 | 1.44 | — |
| cone | 5.96 (p90 27.9) | 2.45 | 3.00 |

Whole set, summed lane time: mesh 34.4 → 42.0 s (×1.22), sweep 2.77 → 3.42 s (×1.24), tour 125 → 148 ms (×1.19). Triangles: ×1.120, ×1.016, ×1.094.

## 6. Pins that move with the switch as the rule (measure/rectangle-lanes/pins-mesh.md)
**mesh**: 34 of 589 fail.
- 7 digest, bytes or K-stream: d9 goldens ×2 (24 of 64 body/δ pairs), plus 5.
- 5 triangle counts.
- 6 rows about the curved lane itself.
- 14 refusal kind changes.
- 2 allocation aborts.

**sweep** (69 modules): 2 switch-attributable failures, the lemon panics. 5 more fail identically with the switch off: boolean ResultInvalid or Refused before any tessellate, in this release build. Not investigated.

**tour**: tess-budget CSV, 38 of 1585 face rows move (24 sphere, 14 cone), 13 of 85 scenes, +0.52% triangles. I did not run the tour test binary or the renders.

## Not measured
- The tour and wild test or render pins.
- The cause behind the lemon census panic and the strutted-cap panic (I read the counts only).
- mesh sizing_theorem_rows::round_inputs_never_refuse: I stopped it at 769 s, so its bodies are partial.
- The 5 sweep boolean failures in a debug build.
- Fold points were noted only from the sweep run onward.

## Rows filed (work/tesslane)
- a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered
- the-chart-lanes-cone-lattice-has-no-cap-on-columns-times-rows
- a-strutted-sphere-cap-at-twice-its-pinned-delta-panics-the-census (curved lane, on main)

## Reading
- Cylinder, torus, spindle and non-pole sphere: the chart lane matches the curved lane triangle for triangle, at ~1.2× time.
- Sphere poles: 4/3, from the two pole rules.
- Cone: 3–30× from the rows. So per the item's rule, the cone half says stop, unless the cone rows come off (open item a-cone-and-a-spline-cylinder-keep-the-rows).
- The rim-only cap domains (OuterOpen) and the unminted faces are the refusals any move must take with it.
