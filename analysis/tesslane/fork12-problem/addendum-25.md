# Fork 12 — addendum 25: the lane on the laid-once read and the sliver cells (2026-12-14)

The same for both of you. The lane's report is below, word for word;
I have checked none of it.

What to hold in mind reading it:
- **Its count is still the lattice-only one.** The count from every
  side of every rim's edge, and floors on their own rims, are not
  built; the lane has them next. So "the full candidate over the ci
  set" below is own-face end lines, the laid-once read and the phase
  walk at the lattice-step n: its outcomes say something, its triangle
  figures and the 60 under-chorded rims do not go anywhere yet.
- "E-all" lays every end, "E-res" is the laid-once read in space within
  `cert::rounding_allowance`, "E-eps" is the withdrawn ε rule.
- The split-inner-equator cell is not in it.

**Answer only if it changes a word of the text, the README diff or the
`For Ev`, or sends something back; otherwise "nothing changes" is a
complete answer.** Two things I would have you look at:
1. The 53 ends that fall between the read's threshold and a sixteenth
   of a step, the smallest 1.6e-11 of a step: all laid, all mesh, no
   round. Is a laid piece that short inside what the `For Ev` says
   under "What it costs", or does it want a line?
2. Under own-face end lines the notched pipe meshes only because the
   read drops nine imported ends 2.2e-16 to 2.8e-16 m from a point
   already there. Is that the text's "laid once" doing its work as
   written, or a case the unit must pin apart?

---

(lattice-node-out) Item 6: the E-res read, the sliver cells, and the ci set under the full candidate. Probe @ 6c92398101.

THE READ (TRACED, by name). The resolution each read applies to a sliver triangle or to two nearby chart points:
(a) The winding read: `validate::resolved_normal` refuses a triangle whose |normal| ≤ `cert::rounding_allowance(cert::coordinate_scale(tri))` × its longest side, that is height ≤ 8·f64::EPSILON·max|corner| (`cert::ROUNDING_ULPS` = 8). `validate::normal_bound` is that product, and the fold read uses it. At unit scale the height allowance is 1.785e-15 m.
(b) The CDT: spade's predicates are exact. The crate's one coordinate floor (`crate::cdt`, `spade::MIN_ALLOWED_VALUE` = 2⁻¹⁴²) merges only |x| < 2⁻¹⁴² into 0. Points enter by `trimmed::cdt_key`, their coordinates' bits. So two chart points ONE ULP apart are two CDT vertices, not one location. The triangle between them then reaches (a) and refuses `UnresolvedWinding`, which is what the notched pipe showed under the ends-shared variant.
(c) `trimmed.rs`'s `CREASE_MERGE` (2⁻⁴⁰ of the extent) and `Creases::near`/`snap` act only on spline charts' creases. They do not touch an analytic rim.
(d) The certificate verdict reads the same `rounding_allowance(scale)` as its Certified/Unresolved band around δ: a band on the bound, not on positions. The join census reads ε only for tie chains (`tie_chains_apart`), never to merge points.
- So the largest EXISTING resolution that touches the triangle is (a). E-res is built as: a division point (or, under the ends-shared variant, an imported end) is not laid on a rim where its distance IN SPACE from an existing point of that rim is ≤ `cert::rounding_allowance(cert::coordinate_scale([p, q, q]))`. No ε, and no new constant. Value at unit scale: 1.785e-15 m.

THE SLIVER CELLS. One-rim torus, tube 0.1, box at c = cos(45° − d), so the rim's end sits d before the division point at 45° (n = 8). d = 0 (c = cos 45° exactly), 1e-3°, 1e-6°, 1e-9°. δ 1e9 and 0.1. States E-all, E-res, E-eps. Each run at ε 1e-9, 1e-6 and 1e-12 with δ fixed, the mesh hashed (FNV over position bits and triangle indices):
- d = 0: nothing is laid at the end under any state (the end IS the division point bitwise). Meshes; bytes identical at all three ε, all states.
- d = 1e-3°, 1e-6°, 1e-9° (end pieces 1.745e-5, 1.745e-8, 1.745e-11 m, i.e. 2.2e-5, 2.2e-8, 2.2e-11 of a step): all far above the 1.785e-15 threshold, so E-res LAYS every one, as E-all does.
  - All mesh, with NO fold or correction round (0 faces with any round), 128 triangles at δ 1e9 against 120 for d = 0: the sliver adds 8.
  - No read refuses a laid sliver: no UnresolvedWinding, certificate or census refusal.
  - E-all and E-res: mesh bytes IDENTICAL at ε 1e-9, 1e-6, 1e-12, on every cell. So they read no ε, which is D4's test.
  - E-eps: bytes MOVE with ε, as predicted. d = 1e-6° at ε 1e-6: 120 triangles (dropped), 128 at the other ε. d = 1e-9° at ε 1e-9 and 1e-6: 120, at 1e-12: 128.
- The one-ulp end (the notched pipe's π/2 vertices):
  - Plain arm: the pipe meshes under E-all, E-res and E-eps alike. No division point lands within a sixteenth of a step of any of its ends.
  - Ends-shared variant (c): E-all and E-eps refuse UnresolvedWinding on 1v1 at δ 0.005. Corners 2.2e-16 apart: one rim's end imported one ulp from the other's.
  - E-res applied to imported ends: MESHES. It dropped 9 imported ends in that test, at 2.2e-16 to 2.8e-16 m from an existing point. That confirms the prediction: E-res is needed between two ends of different rims under the variant.
- Not run: the cells scaled by 1e3 and translated by 1e6, and the corner dots of each laid sliver.

THE FULL CANDIDATE over the ci set and pole map: one division, lattice-step n, physical-angle phase, ends as lines on their own face, E-res, removal off (`LANE_DIV=1 LANE_COLS=1 LANE_NOGUARD_SEAM=1 LANE_DIV_PHASE=1 LANE_DIV_ENDS=face LANE_DIV_END=res LANE_NO_REMOVAL=1`):
- Red beyond the baseline's 2: the same four as the plain arm and nothing else. Moved pins: pi6 cone count, route_rows k-stream/bytes, wrap-tip bytes. Probe artifact: patch_memo.
- No face's outcome is worse or better.
- Rounds rise on one face only, the spindle face of survives_near_axis_vertex_arc_endpoint (corrections 0 → 2).
- Pole map 39 / 9, unchanged.
- Ends within the E-res threshold of a division point: 0 over the ci set. Imported ends dropped by E-res: 9, all in the notched pipe.
- Ends between the threshold and a sixteenth of a step (the band the end rules disagree on): 53, in 5 tests: a_wide_tilted_cylinder 16, survives_near_full_wedge_pole_junction_unwrap 30, cone_wedges_apex_junctions 4, patch_memo 2, mesh8r2 1. Smallest 1.6e-11 of a step (1.0e-11 m). All laid, all mesh.

Still open:
- n taken over the rims' own steps and floors (the 60 rims with fewer chords);
- `repeat_columns` composed;
- the scaled and translated cells;
- the slow set.
The unit branch is unchanged and green.
