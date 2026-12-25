## Review of PR 11180 (plane strip), at head f9a0d1ef80 against e8039386cb

### 1. Verdict: **APPROVE-WITH-FIXES**

The formula is the `.strip` definition. Every enclosure I could build held against an independent reference. The rotational-lane fix is needed, and it is sound. None of the fixes below blocks a merge on correctness. Two of them are worth doing before or soon after merging: an end-to-end row for the rim lane's plane-cap strip (F2), and an honest note on the spline Gauss rule at `Interval` (F1).

### 2. Findings

**F1. MINOR, BY-INSPECTION (sure of the mechanism, not shown to miss).** On a plane face with a non-rational spline edge, the `Interval` reading is a rounded rule, not an enclosure.
- `planar.rs` `spline()` sums the strip through `nurbs_gauss`. Its Gauss nodes and weights are f64 constants, lifted as points (`loop_area.rs` `gauss_rule`).
- The code says this itself:
  - at `loop_area.rs:453-455`: "a rounded rule a few units in the last place off the integral and not an enclosure";
  - at `quad_lane.rs:1038-1040`: `cap_about` sends every spline to the certified lane for this reason.
- `quad_lane::closed_form` (`quad_lane.rs:160-165`) still reads plane faces at `Interval` through `planar_face_about`.
- On main this was already true of A⃗. The PR extends it to `∮h dω`, and on a face that lies on its plane the removed hull absorbed nothing anyway.
- `planar.rs`'s doc ("which the fixed rule integrates exactly") overstates what holds at `Interval`.
- In my probes every such interval was wider than the node error, so it held.

**F2. MINOR, DEMONSTRATED.** No test pins how the rim lane's plane caps compose the strip.
- Mutant M13: in `spiric.rs` `face_bounds`, `flux = flux - strip / nn;` multiplied by 0. This drops `PlaneCapQ.strip` and every spiric and rational strip from plane caps.
- It survived all of these: geom-brep lib `spiric::` (15) and `rational_rim::` (14); topo lib `quad_lane` (32); topo `all` filtered on spiric, rational, rim and cap (96).
- The one red in that run, `glue_where_faces_meet::caps_that_no_direction_parts_…`, is also red on the unmutated head. It is already filed on main (`work/green/main-red-three-topo-rows-read-other-clearance-verdicts-than-they-pin.md`).
- `spiric_strip` and `rational_strip` are pinned only as functions. The `quad_lane` tests destructure `(face, _)` and ignore the record. No row has a spiric- or rational-rimmed cap that stands off its plane.
- Rerun: apply the mutant, then `cargo test -p geom-brep --lib spiric:: rational_rim::` and `topo` `all spiric rational rim cap`.

**F3. NOTE (Q3), DEMONSTRATED.** The new strip unit tests allow slack:
- `rational_rim.rs` `a_rational_rims_strip_encloses_its_definition` allows ±1e-11;
- `spiric.rs` `a_spirics_strip_encloses_…` allows ±1e-12;
- so an enclosure up to that much too tight would still pass.
- Every rational case is a curve lying in z = 0.
- With no slack, against Kahan Simpson at 2²⁰ panels, everything held. That covers a 3-D two-span rational cubic with a reference point off the curve, and every spiric case turned into a general frame against a leaning plane. Margins were about half the width at every resolution, for example 1.9e-10 at 256 pieces.
- Patches: `<scratch>/{rational_rim,spiric}-probe.patch`. Run `cargo test -p geom-brep --lib zz_review -- --nocapture`.

**F4. NOTE.** The moved pin `a_leaning_far_record_reads_its_strip_through_the_closure` (`props/mod.rs:1469-1483`) computes `want` from the strip formula itself. Its docstring says −51/64, but the test never asserts that constant. I worked it independently: −51/64 exactly with fractions, and −0.796875 from my surface-integral oracle (`lean.jsonl`).

**F5. NOTE.** The PR's oracle dump writes a conic as `frame().origin()` plus u and its semi-axes (`a_plane_face_reads_its_strip.rs`, `dump_for_the_plane_oracle`).
- For an ellipse held on its arc, that centre is derived, so it rounds at the coordinates' scale, and the parameter's zero is not along u.
- So `plane_face_mpmath.py` cannot check an anchored ellipse. No fixture has one.
- I built one (phase 0.7, |N| = 2500, origin 50 km off). It reads correctly: f64 off 1.5e-16, interval 1.7e-14 wide, and it holds.

**F6. NOTE (Q6).** The PR body names `carrier_metric_length` (`quad_lane.rs:1832`) as a second value rounded at f64 and then used as a bound. No row is filed for it.

**F7. NOTE.** The `# Errors` section of `planar_face_about` leaves out:
- `QuadratureUnsupported` for a degree > 5. I showed a degree-6 spline refuses with exactly that.
- `Unimplemented` for spiric and periodic carriers.

**F8. NOTE, STYLE.** At `quad_lane.rs:655`, `rotational_face` falls back to the chart origin when `face_anchor` gives nothing (`face_anchor(points).map_or(origin, …)`). That silently brings back the lever this PR removes. A typed refusal would be fail-loud.

**F9. NOTE, not this PR.** `props::quad::rotational::swap_rows::sphere::a_face_entered_for_its_side_reads_its_volume_wherever_it_is_placed` went red under `cargo test`'s threads. It reads global atomic counters (`rotational.rs:972`) and passes alone. Nextest runs each test in its own process, so CI is not affected.

### 3. Claims C1–C10

- **C1 held.**
  - Derivation: the strip y = x − τ·h·N/(N·N). Since k ∥ k′ ∥ N, the integrand (y − l)·(y_s × y_τ) does not depend on τ, and it reduces to −h·dω/(N·N). The plane's part is −h(l)(A⃗·N)/(N·N). That matches the PR's formula.
  - My own 40-digit oracle (`scratch/oracle.py`) integrates the plane part over the feet and the strip as a true double integral in (t, τ), with Gauss-Legendre in τ and no simplification.
  - It agrees with all 20 of the PR's references to every digit printed.
  - Four new records of my own all hold, with f64 misses of 4e-17 to 1.2e-13 of the area: the anchored ellipse; a leaning square with |N| = 1e-3, origin 200 km off, read about a point far from the face; a quintic over 4 spans with a quartic; a 1 km arc tilted 1e-6, placed 600 m out.
  - Changing the lever in `PlaneRecord` moves nothing beyond the rounding of the lever's own size.
  - Cutting any edge is pinned by the PR's tests, and my mutants confirm those tests can go red.
- **C2 held, except F1.**
  - Every interval held the reference. Widths over area were 1e-14 to 4e-12 on my faces, and up to 3e-11 on theirs.
  - The rational and spiric strips held with no slack (F3).
  - `spline_vector_area` on a 3-D quintic, weight 2.5, 500 m out, over a partial span: width about 9e-15, holds.
  - The new 6- and 8-point Gauss nodes and weights are correctly rounded (checked with mpmath).
  - Degree 6 refuses rather than truncating.
- **C3 held.** Of the five readers:
  - The exact route has its own algebra: mutant "drop the strip in `exact_record_volume`" turns 4 topo oracle rows red.
  - `polygon_face_about` and `plane_cap` go through `PlaneRecord`.
  - `closed_form_of` (`props.rs:6462`) is a sixth call site, but it calls the same `planar_face`.
  - `carry_of` (`props.rs:7026`) uses the boundary's A⃗, which is consistent with `.strip`.
  - No other area or flux reader turned up.
- **C4 held.**
  - Mutant 1, main's pattern (sum about the chart origin, midpoint lifted as a point):
    - at default ε, `a_small_plugs_volume_keeps_its_digits` is off by −1.58e-10, matching the PR's 1.6e-10 on main;
    - at 1.37e-12, `a_thin_plug_met_with_its_pipe_is_the_plug` refuses with `NegativeVolume`.
  - Mutant 2, a sound sum about the origin: the plug still misses its digits, and the thin plug refuses with `VolumeSignUnresolved`.
  - Lifting only the corner-anchored sum to its midpoint survives, which is expected at the face's size.
  - Bernstein mutants, dropping all moments or only the (1, p) pair: red.
- **C5 held by mutant and argument; main's interval not replayed.**
  - With the point lift, the corner cut reads, so the row goes red at default ε. With a sound sum it refuses.
  - The true flux of the wall about the corner is O(size³), about 1e-24, so any enclosure with lo = 6.7e-13 excludes it.
  - I did not scan for other bodies beyond the touched rows.
- **C6 held, where checked.**
  - −51/64 and area 17/(16√2): independent (F4).
  - Joined run, 3: worked by hand; the strips fill the δ/2 triangle on each cap. It passes at 1e-13 at all three ε.
  - Slotted plate: checked by reading. It now computes the bounded volume from the records and passes at all three ε.
  - Topo oracle `six_spanned`: each trapezoid is planar, so it is exact. The oracle rows pass at all three ε, and the exact-route mutant turns them red.
  - `nextest.toml`: two rows of 1.2 s added to the slow set.
- **C7 not re-measured.** Disk (2–7 GB free) and memory (one topo build was killed by OOM) ruled out release builds. By reading, the attribution is plausible:
  - main's `planar_face` called `loops_anchor` twice, and `closed_form_about` cloned the loops through `moved_by`;
  - `PlaneRecord::edge` evaluates each carrier's ends once;
  - main's `exact_record_volume` summed a triple product for each anchor point on each segment, and the head makes one pass.
- **C8 held, except F2.** All of these went red:
  - M1, dropping h(l)(A⃗·N): 3 rows;
  - M2, flipping the strip's sign: 6;
  - arcs dropping `turned` and `curved` together, or either alone;
  - splines dropping the strip;
  - Gauss one order low;
  - Bernstein term dropped (both mutants);
  - rational strip dropping its offset;
  - spiric dropping 2κJ;
  - the exact route dropping its strip;
  - the `ChartArea` lift.
  - "Mean of vertices instead of feet" is covered by M1 and M2.
- **C9 partly checked.** No unexplained red. What ran:
  - geom-brep lib `props::` at default ε: 334/335, the one failure being the F9 flake;
  - the strip test file plus 28 touched lib rows, at all three ε;
  - topo exact, polygon, face-list door and `quad_lane` rows, at all three ε;
  - topo `a_verdict_moves_only_the_faces_it_read` (6), at all three ε;
  - sweep's four touched rows, at all three ε.
  - `a_rod_through_a_drum_wall_builds_at_its_sliced_volume` ran over 20 minutes in debug and timed out, so it is not checked.
  - The full suites were not run.
- **C10 held, except F1, F4, F6 and F7.**
  - The README's `.strip` *Not yet* honestly drops the plane.
  - Both rows meet their "Done when". The leaning-row case is pinned as a z = δx square that reads −1.5δ with or without the cut.
  - The filed P2 row matches what I saw.
  - The text conforms with `.anchor` (the lever), `.shape`, `.plane` and `.strip`.

### 4. Rubric

- **Idiom and structure: 4.** `PlaneRecord` and `BoundarySums` give one home to the boundary sums that four routes take. The `nurbs_gauss` split is clean. F8's silent fallback is the one blemish.
- **Test quality: 4.** Strong independent references and mutation-sensitive rows. Against that: the rim-cap composition is unpinned (F2), the strip unit tests allow slack (F3), and one pin is self-referential (F4).
- **Doc and comment honesty: 4.** The PR body is careful and its numbers matched what I checked. Against that: the "integrates exactly" claim at `Interval` (F1), the missing `# Errors` entries (F7), and `carrier_metric_length` disclosed without a row (F6).

### 5. What I executed, and deviations

- Scratch, all in `<scratch>`:
  - `oracle.py`, my independent oracle;
  - `probe.jsonl` (my 4 records), `pr.jsonl` (the PR's 20) and `lean.jsonl` (F4), with `pr_oracle.txt` the oracle's output on the PR's records;
  - `mut.sh`, which ran the geom-brep mutants;
  - the two probe patches.
- Run against the frozen head; the main-pattern mutants played the part of a main replay.
- My worktree is restored to a clean f9a0d1ef80, and I deleted my target directory to free shared disk.
- Two runs were cut short:
  - the `props::` lib sweep at 1e-6 and 1.37e-12 hit the background time limit (only the touched rows were rerun at those ε);
  - the drum row timed out.
- **Spec deviation (SILENT):** a plane face's area changed from ‖A⃗‖ to |A⃗·N|/|N|. That follows `.strip`, but the PR body gives it no line of its own beyond the formula.
- I saw none of the other reviewer's work.
- Nothing pushed, committed or posted.
