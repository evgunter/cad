## Review of PR 11180 (plane strip), head f9a0d1ef80, diff against e8039386cb

### 1. Verdict
**APPROVE-WITH-FIXES.**

The strip formula is right. I derived it myself, and an independent 50-digit check that integrates the strip as a surface agrees with it on 147 faces. Every interval held its reference, and the mutants I aimed at the contract all went red. The two minors below are about a soundness claim that is worded too broadly, and a piece of the cap lane that no test pins. Neither one changes any number I measured.

### 2. Findings

**MINOR-1: at `Interval`, a non-rational spline's strip is still a rounded Gauss rule, not an enclosure.** BY-INSPECTION, confidence: likely.
- Where: `planar.rs:276-300` sums the strip through `nurbs_gauss`, whose nodes and weights are f64 constants taken as exact (`loop_area.rs:383-391`).
- The codebase already says this sum is "a rounded rule a few units in the last place off the integral and not an enclosure of it" (`loop_area.rs:451-455`). `quad_lane.rs:1037-1040` routes splines away from it for that reason.
- A plane bounded by a non-rational spline still reaches it: `curved_rim` returns false for it (`topo/src/props.rs:7413-7422`), so the face goes through `quad_lane::closed_form` to `planar_face_about::<Interval>` (`quad_lane.rs:161-165`).
- Main already had this gap for the vector area. The PR extends it to the strip, with no row, while the PR body ("every interval holds") and `.strip` ("an enclosure holds it") claim more.
- Not shown red: on dyadic splines of degree 1–5 the margins stayed well above the node rounding.
- The PR's own exact Bernstein form (`rational_rim::spline_vector_area`) could close it.

**MINOR-2: nothing pins the plane cap's strip in the rim lane.** DEMONSTRATED, confidence: likely.
- What I did: I dropped the cap's strip entirely in `spiric.rs:568` (`flux = flux - strip / nn`), as mutant M12.
- What it turned red: only rows that are also red on the unmodified head and are known main reds, in the slow or skip lists of `.config/nextest.toml` with rows in `work/green/`. Covered: topo unit and integration tests filtered on spiric|rational|cap. The sweep part hit my 1500 s timeout before finishing.
- What the existing tests cover: the per-edge sums only (`a_rational_rims_strip_encloses_its_definition`, `a_spirics_strip_…`). The way `face_bounds` and `plane_cap` (`quad_lane.rs:983-1012`, closure strip at `:996`) combine them is pinned nowhere.
- Whether it's correct anyway: yes. I copied the `plane_cap`/`cap_about` glue into a probe and fed it to `rim_face_rounds`. On a rational arc (tilt 1e-3, far 1e4, tilt 0.05) and a cubic (local and 600 m out), every round held my oracle with margins of about half the width, and the cubic matched `planar_face_about`.

**NOTE-3: the interval fan form can be about 1.5× wider than main's.** DEMONSTRATED, confidence: sure.
- Probe: a needle box 1 × w × w turned off the axes, with the reference point at the far vertex.
- At the origin: w = 1e-8 width/V is 17.7 here against 12.1 on main (both straddle zero); w = 1e-7 0.178 vs 0.121; w = 1e-3 1.85e-9 vs 1.31e-9.
- Everywhere else it is far tighter (near vertex: 2.8e-7 vs 12.1; at (37, −21, 13): 1.8e-7 vs 368).
- So the "1.6× tighter" claim doesn't hold for every pose.

**NOTE-4: "any length" for `N` (`planar.rs:9`) doesn't hold at the extremes.** DEMONSTRATED, confidence: sure.
- `N·N` overflows or underflows: |N| = 1e-160 puts the f64 flux off by 1e-6 relative, and |N| = 1e-170 or 1e±160 gives NaN.
- The interval stays sound (it widens, up to [−inf, inf]). Stored normals are unit length, so this has no practical effect.

**NOTE-5: an open row looks met but isn't mentioned.** BY-INSPECTION, confidence: likely.
- `work/onedoor/the-planar-face-reading-is-two-formulas-at-two-scalars.md` (status open) complains that f64 and `Interval` use two formulas. Both now go through one generic function.
- Its point (b), keeping a long face's width at its own flux, is the same thing NOTE-3 measures.

**NOTE-6: a disclosed under-bound has no row.** BY-INSPECTION, confidence: sure.
- The PR body says `carrier_metric_length` (`quad_lane.rs:1858`) can fall short by an ulp, but no row is filed. Under the style-lane rules (Q6), a disclosed deviation needs a scheduled follow-up.

**NOTE-7: the reader list skips one call site.** BY-INSPECTION, confidence: sure. The PR's list of readers leaves out `closed_form_of` (`topo/src/props.rs:6461`), which calls `planar_face`. It is the same function, so nothing reads differently.

**Style** (confidence in brackets; the first two matter most):
- [likely] **Copy (Q1):** `plane_cap` (`quad_lane.rs:992-997`) and `cap_about` (`:1032-1048`) each keep their own list of which carriers the lane reads by its own rule: one says `Spiric | Nurbs(_)`, the other `spiric_edge_q(..).is_some()` then `Nurbs`. If those drift apart, a strip gets counted twice or dropped, and per MINOR-2 no test would notice.
- [sure] **Can this test fail (Q3):** in `every_plane_face_reads_its_strip`, the bound `hi - lo <= 1e3 * face.rounding * area` (`a_plane_face_reads_its_strip.rs:411`) is about 10–1000× the widths actually seen (9e-14 to 8e-13 relative). So it doesn't pin "not wider than needed", and every test face has a unit normal.
- [unsure] The containment slack of 1e-12 in the spiric strip test (`spiric.rs:905`) and 1e-11 in the rational one (`rational_rim.rs:752`) loosens the soundness check. It's small next to the widths, though.
- [unsure] One segment term has two spellings: `PlaneRecord::segment` uses `a × (b − a)` (`planar.rs:117`) and `polygon` uses `a × b` (`:142`).
- [sure] The doc of `segment` (`planar.rs:115-116`, "`twice` its `(x − l) × dx`") doesn't parse.
- [likely] The `planar_face_about` errors section (`planar.rs:339-346`) doesn't mention the `QuadratureUnsupported` refusal past degree 5.
- [unsure] README `.anchor` still says every reader takes the anchor whose `at` is the vertex mean; the plane now reads only the lever.

### 3. Claims C1–C10
- **C1, the formula is the `.strip` definition — held.**
  - I derived `(l − c)·A⃗ − (h(l)(A⃗·N) + ∮h dω)/(N·N)` by hand from the plane inside the feet plus the ruled strip, and checked the arc, spiric and rational strip algebra term by term.
  - My own mpmath oracle (`<scratch>/oracle.py`) integrates the strip as a 2-D surface and the foot area by Green's theorem in plane coordinates. It agrees with the PR's 20 references to about 1e-17.
  - I added 102 faces of my own: tilts 1e-9 to 0.05, holes, a backwards edge, both traversal senses, |N| from 1e-3 to 1e3 and −1, the record's origin 1e6 m off, placed at (1e5, −2e5, 3e4) and turned, arcs of 1 km and 10 km, degree-5 splines. Worst f64 miss: 7.7e-13 of the area, on the 10 km arc; 1e-16 to 2e-15 elsewhere.
  - Moving the lever `l` (through `PlaneRecord`) moves the flux by at most 4e-15 of the area. The PR's vertex-insertion rows pass.
- **C2, intervals hold and aren't wider than needed — held on everything I tested,** with MINOR-1 as the exception in principle.
  - All 147 intervals, the rim-lane ones included, held the reference with margins of about half the width.
  - `spline_vector_area` held at degrees 1, 2, 3, 5, 6 and 7, with constant weights 0.75, 2.5 and 3, at 0 m, 600 m and 1e4 m.
  - Degree 6 is refused, typed.
- **C3, the routes agree — held.** Closed form against the replicated cap lane, and the PR's oracles for the polygon and exact routes (the `six_spanned` construction checked by derivation). The reader list is complete apart from NOTE-7.
- **C4, the rotational-lane fix is sound and needed — held, demonstrated.**
  - With main's code back (sum at f64 about the chart origin, lifted as a point; mutant M1), `a_small_plugs_volume_keeps_its_digits` goes red at "off by −1.58e-10" (the PR says 1.6e-10), and `a_thin_plug_met_with_its_pipe_is_the_plug` goes red at 1.37e-12.
  - Dropping the Bernstein moment terms (mutant G8) turns `a_splines_vector_area_keeps_its_digits_over_short_spans` red.
- **C5, the new refusal is honest — held.**
  - With main's sum restored (M1), the corner is "read" again at the default ε, so the refusal comes from this change.
  - A bound shows main's enclosure missed the truth: the face sits within about 3.4e-7 of the corner and has an area of at most 1e-13, so |flux| ≤ about 3e-20. That is nowhere near [6.7e-13, 3.0e-12].
  - I didn't instrument the code to print the new enclosure. I found no other body that changed its verdict.
- **C6, the moved pins — held, each worked by hand.**
  - Slotted plate: 12(1 + 4·lean) + 490 + 10 = 512 + 2.4ε.
  - Joined run: the box its walls bound is 3, against the polygon's 3 − δ/2.
  - The `−51/64` far-record row: the trapezoid sum is 51/32, over `N·N` = 2.
  - The plug's Taylor series checks out.
  - The two nextest slow-set entries match the times I saw.
- **C7, cost — not re-measured.** The box was at load 5–10 and down to about 3 GB of free disk, so timings would have meant nothing. The PR's credit for the square-hole speedup is right by inspection: main's exact route did two triple products per (segment, anchor point) pair, and the new one does three per segment. So does dropping the loop clone.
- **C8, the tests pin the contract — held, except for the cap strip (MINOR-2).** These all went red: dropping the strip on lines, the `h(l)(A⃗·N)` term, the arc's strip or only its curvature term, or the spline's strip; a flipped sign; a Gauss rule one order too low; the old mean-of-vertices reading; the old area `|A⃗|`; dropping a term of the spiric or rational strip; and putting back the f64 lift in `ChartArea`.
- **C9, no hidden regression — partly checked.**
  - Every touched row passes at the default ε, 1e-6 and 1.37e-12 (geom-brep, topo, sweep), and so does topo `props::` (110 rows).
  - geom-brep `props::` passes at all three (333 rows). geom-brep's plane-named integration rows pass at the default ε and 1e-6, and have one red at 1.37e-12, `plane_nurbs_readings::the_plane_reads_the_section_its_lane_read`, which is a known slow-set main red with a row in `work/green/`.
  - A partial full geom-brep unit run at the default ε: 2083 passed, none failed.
  - Reds seen on head that are all known main reds: `torus_ring_rows::a_run_on_a_spiric_oval…`, `glue_where_faces_meet::caps_that…`, `a_plane_through_the_pole…`, four `a_spiric_cut_far_off…` rows, and `a_cap_moved_off_a_frustum…`. One fuzz row (`pierce_fuzz::tilted…`) went red once under load and passed four times in isolation; it already has a row in `work/vigil/`.
  - Not run: the 525 slow rows, mesh, editor-core. I stopped `a_rod_through_a_drum_wall…` after about 35 min in debug.
- **C10, docs and rows are honest — mostly held.** Both rows the PR claims to meet really are met, and the new row is accurate. Exceptions: NOTE-5, NOTE-6, the "any length" wording (NOTE-4), and "every interval holds" (MINOR-1).

### 4. Rubric
- **Idiom/structure: 4.** `PlaneRecord` and `BoundarySums` make one reader for every scalar. Against it: the duplicated carrier lists in `plane_cap` and `cap_about`, and env-free but repetitive glue.
- **Test quality: 4.** Independent references, exact dyadic rows and an independent exact oracle, and the mutants died. Against it: the cap-strip composition is unpinned, and the width bound is loose.
- **Doc/comment honesty: 4.** Careful and mostly accurate. Against it: two claims are broader than the code (the interval enclosure, "any length").

### 5. What I executed
- Debug test builds of geom-brep, topo and sweep in my worktree (not incremental, after a disk-full error and two out-of-memory kills).
- An oracle dump probe and five other probes (lever, refusals, oblique needle, dyadic splines, spline vector area, plane cap), checked by my two mpmath scripts (`<scratch>/oracle.py`, `spline_va.py`; data in `*.jsonl`, results in `*.out`/`*.log`).
- Mutants switched by an environment variable: G1–G11 and M1, M12, M13 (M13 stopped early).
- Every probe and mutant edit is reverted, and the worktree is clean at f9a0d1ef80. I deleted the probe file `crates/geom-brep/tests/zz_probe_11180.rs` when I restored the tree, so it isn't kept. To rerun:
  - `CAD_MUT=M1 ./all-<sweep> a_small_plugs_volume_keeps_its_digits` reproduces C4.
  - `python3 -I oracle.py pr.jsonl` reproduces the reference check.
- Spec deviations: none silent that I found. The disclosed ones are the cost being measured on a different main for the box row, and `carrier_metric_length`, which has no row.
- Isolation: I didn't see any of the other reviewer's work. I only saw process counts, shared disk and memory pressure, and kernel out-of-memory lines.
