# Review of PR 9029 (`hull-stop`): limb 2 stops on its own stall, and its story names the stop

Frozen head `546c6dd8a7e3d4b655cf340b6eb20ed4aa4539e1`; `git rev-parse HEAD` agreed. Merge base `f4e31c25f88221c8c460fcc7e410fff9aebc7221`.
Row: `work/oneround/the-hull-bound-stops-on-its-own-stall-and-its-story-names-the-stop.md`. Single review.
The PR was judged against geom-core's README "Float rounding", "Where an iteration stops", as it now stands on `origin/main`. Ev approved PR 9022 ("1. sounds good! 2. i think this is good too", 2026-12-12).

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. The behavioural core holds under execution:
- No outcome moved base against head on 1,034 bodies I built myself and 84 split pieces of 14 refusing edges, at four ε, at `f64` and at `Sym<Interval>`.
- The nets' coefficients are bit-identical on 600 nets, and the comparison does catch a reassociation mutant.
- The only hosted red is main's clevis audit.

The fixes are MINORs:
- the real stop reaches the payload untested on every stop but `Stall`;
- one story arm (`Value`) is dead at the kernel limit;
- certified box-family edges are 10 to 40 times slower;
- three stale sentences still cite the deleted "rounding" concept.

## Findings

### MINOR

**1. No row carries a real `Work` (or any non-`Stall`) stop from the rounds to the refusal.** `crates/geom-brep/src/edge_nurbs.rs`, `upper_bound` (line 2630). DEMONSTRATED, sure.
- The mutant hard-codes `stop: HullStop::Stall` in `upper_bound`'s `KernelLimit`, discarding the stop the rounds returned. It survives every geom-brep row: lib 2087 passed and `all` 1260 passed. The only reds are pre-existing and unrelated to the mutant (below, "What I executed").
- The two new integration rows assert `Stall`. The `ssi::certify` unit rows test `subdivide` alone. Topo's rows build `KernelLimit` payloads by hand. So nothing pins that `Work` travels `subdivide` → `OffsetRead.stop` → `KernelLimit.stop` → story.
- A body that stops on `Work` in a release build exists:
  - a Villarceau arc, `R = 500`, `r = 0.05`, `(0.25, 1.75)`, centred at the origin, at ε 2e-13;
  - it refuses as `KernelLimit { stop: Work }`, bound 1.656e-12, in 0.19 s;
  - with `R = 800` it also stops on `Work`, bound 3.047e-12.

  A row a fix pass can lift (same helpers as `closed_form_limb2.rs`):

```rust
/// **A Villarceau arc the rounds cannot finish stops on the work, and its
/// story says so**: `R = 500`, `r = 0.05`, at the least admitted ε. Red
/// if the payload drops the stop the rounds returned.
#[test]
fn a_thin_torus_villarceau_arc_refuses_as_the_kernel_limit_on_the_work() {
    let (big, small) = (500.0_f64, 0.05_f64);
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
    };
    let tilt = (small / big).asin();
    let (m, u) = (
        Vec3::new(-tilt.sin(), 0.0, tilt.cos()),
        Vec3::new(tilt.cos(), 0.0, tilt.sin()),
    );
    let bitangent = Surface::Plane { frame: geom::Frame::new(Point3::origin(), m, u) };
    let outer = Curve3::circle(Point3::new(0.0, small, 0.0), m, geom_core::Size::fixture(big), u);
    let got = certify(&torus, &bitangent, &outer, (0.25, 1.75), least_band());
    let stop = kernel_limit(&got).map(|(_, _, stop, _)| stop);
    assert_eq!(stop, Some(geom_brep::HullStop::Work), "{got:?}");
    let ending = got.unwrap_err().ending(geom_brep::recourse::Reading::Build).unwrap_or_default();
    assert!(ending.contains("ran out of work"), "{ending}");
}
```

  The `Work` stop is the work budget's (`SSI_HULL_WORK`) and is the same on any machine. The row is still worth a check after lifting, since the memo is per thread.

**2. `HullStop::Value` never reaches a kernel limit at a point scalar, and the type lets it.** `crates/geom-brep/src/recourse.rs`, `kernel_limit_end` (the `HullStop::Value` arm), and `crates/geom-brep/src/edge_nurbs.rs`, `limb2` / `measured_miss`. BY-INSPECTION, likely.
- `offset_rounds` sets `stop: Value` only on `Subdivided::Value`. `Hull::past` emits that only for a break floor that does not clear: past the band's zero, or NaN.
- `limb2` then calls `measured_miss` on that floor first. A floor past the zero is not `Sign::Zero`, so it ends as `Limb` or `Escalated` before `upper_bound` is reached.
- So the `Value` story ("…whose certified distance lies past the tolerance. Recourse: loosen…") is unreachable. If it ever were reached, it would tell a measured miss as a kernel limit with "loosen" advice, which `[tolerance.recourse]` forbids on a sign-certain arm.
- `topo/src/test_support_samples.rs:807` builds exactly this unreachable payload and pins its text.
- `Cleared` reaching the kernel limit, which the lane says is possible, is not shown either. None of my 1,034 bodies produced it, and the PR's own counts name only `Stall` and `Work` (unsure whether it is reachable).

**3. Certified edges at box-family scalars are 10 to 40 times slower.** `crates/geom-brep/src/pcurve_cache/projected.rs`, `offset_rounds`. DEMONSTRATED, sure.
- The floor ended most `Sym<Interval>` rims' rounds after two hulls. Now they run to the stall.
- Release build, same probe, base | head:
  - summed over my 1,034 bodies: 3.53 s | 12.24 s;
  - 164 bodies are over 10× slower, nearly all plane × cylinder rims at a box scalar;
  - example: `Rim a=50` at the (300, −300, 300) corner, position box ±1e-2, ε 2e-13: 3 ms → 95 ms;
  - example: `Rim a=450 radbox1e-7` at ε 2e-13: 3 ms → 119 ms.
- No outcome changed, and no refusal reaches a second. The floor fired on these bodies: base instrumented with a print in `round_floored` shows 204 firings, 196 of them on box-scalar rims, all of which certify on both trees.
- The PR's time section counts only refusals and per-test totals. It does not state this per-edge cost for certified box-family edges. A body with many such edges pays it per edge.

**4. Three sentences still cite the "net's rounding" this PR deletes** (Q4; the PR's sweep pattern (a) matched symbols, not this phrase). BY-INSPECTION, sure.
- `crates/topo/src/merge_faces.rs:762-768` (`edge_on_faces_reading`'s doc) says limb 2 decides a line × plane bound "where it lies far above the net's own rounding" and "Within the rounding it stays the kernel's limit". No rounding is read any more.
- `crates/geom-brep/src/carrier_net.rs:535-538` (`CarrierNet::width`) calls the width "the carrier's own rounding in the frame it is written in". The deleted `rounding` doc said the opposite: `width` holds the Taylor remainder, which halving removes. With `rounding` gone, this doc now names the width as the thing no halving removes, which is false.
- `crates/geom-brep/tests/closed_form_limb2.rs:514` (`a_thin_torus_circle_certifies_through_its_composite`'s doc) says "far above the net's own rounding". It is historical, but it names a quantity that no longer exists.

### NOTE

**5. The `Work` story claims progress it does not read.** `recourse.rs`, `kernel_limit_end`. By inspection, likely.
- "…ran out of work while the bound was still falling" is also told where no round ran: a first composite already over `SSI_HULL_WORK` stops on `Work` unsubdivided, per `subdivide`'s own first outcome bullet.
- It is also told after one idle round.
- `Stall` also covers "nothing left to halve" and "a refused (NaN) round". A mutant mapping that exhaustion to `Work` (`ssi/certify.rs`, `subdivide`) survives all 3347 rows. It changes no stop in my battery either: every refusal I reached stalls on idle rounds.

**6. C4 measured.** Splitting lowers some pieces but never the piece that holds the worst point. Details are under C4 below.

**7. `limb2_quick` keeps a halving stop of the same shape the floor's `slowed` clause had** (`pcurve_cache.rs:5140-5143`, `bound <= 0.5 * parent`) and `DEPTH = 30`, which its doc calls "at its net's rounding". Both stop on the iterates or on a work cap, and every refusal is the rounds', so this is not a C1 site. The word "rounding" in that doc is now orphaned (likely).

**8. Four stories for one decision.** `[tolerance.recourse]` (i) says each decision has one story. The kernel limit now opens four ways, one per stop, with one recourse. The main README's "its refusal names the stop that ended it" asks for this, so the text is sanctioned. Carrying the stop as data in one sentence would also have met both rules (unsure).

## Claims

- **C1, stands (executed).** No site in limb 2's path holds a rounding-sized number.
  - Read: `subdivide`, `Descent::stop`, `to_halve`, `past`, `offset_rounds`, `offset_cleared`, `limb2`, `upper_bound`, `measured_miss` and `limb2_quick`.
  - The two halving and depth stops in `limb2_quick` are iterate stops (NOTE 7).
  - `segment_form_sup`'s `rounding_charge` is check 4's line incidence (`line_off_cylinder_sup` and `line_off_cone_form` are called only from projected.rs:3555 and :3757 and their rows), not limb 2. It is listed in the tsv.
  - The bare-rounding gate passes on head (777 sites).
- **C2, stands (executed).** A crate-internal test dumped the bits of every coefficient, knot, weight, width and extent.
  - Calls: `carrier_net` with breaks and without, `framed_carrier_net`, `framed_span_net`, at `f64` and `Interval`.
  - Carriers: 25 (circles axis-aligned and tilted, ellipses, spirics, lines, at five placements up to the 900 m corner), over 4 windows.
  - Result: 600 nets, base and head byte-identical (md5 `f2ab14e8…`).
  - The instrument has teeth: reassociating `factored_bernstein` to `p0 + (u·a + v·b) + tail` changes 158 of 600 lines.
- **C3, stands (executed).** 1,034 bodies, each run on base and on head; every outcome and every bound is the same.
  - Kinds: rims r 0.5 / 50 / 450; tilted rims; sphere circles; torus coaxial circles at R/r 50, 200, 1000; tilted ellipses; Villarceau arcs R 10 to 800; lines between planes.
  - Placements: origin and the 300, 600, 900 m corners.
  - ε: 2e-13, 1e-12, 1e-9, 1e-6.
  - Scalars: `f64`, plus `Sym<Interval>` with a radius box (±1e-7, ±1e-3) or a position box (±1e-6, ±1e-2).
  - The 84 split pieces are the same too, except the R 800 pieces the same `Work`/floor difference reaches.
  - The one bound that differs is the Villarceau R 800 arc at 2e-13: base 3.155e-12 on the floor, head 3.047e-12 on `Work`. That is the PR's own row.
  - The floor fired 204 times in this battery (instrumented base), so the bodies do reach the deleted code.
- **C4, stands (executed); the story does not mislead.** Every one of the 14 refusing `f64` edges of the second battery was split in 2 and in 4.
  - Splitting does lower some pieces' bounds:
    - Villarceau R 50 / r 0.05 at the 600 m corner (bound 2.03e-13 at ε 2e-13): 3 of 4 quarters certify;
    - the 2×500 m line at the 300 m corner: 3 of 4 quarters certify;
    - Villarceau R 800: quarter bounds 1.62e-12 … 3.09e-12 against the whole's 3.05e-12.
  - In every case the worst piece's bound is at least 98.7% of the whole's, and often above it (the 2×50 m lines' quarters read 2.49e-13 against the whole's 2.24e-13). None of the 14 edges is built by splitting.
  - The new story names no lever, so it misleads nowhere here. The old "shorter edges" advice would have left the body refused.
- **C5, partly falsified (MINOR 2).**
  - `Stall` and `Work` are produced at the kernel limit (my battery: 13 and 2 at 2e-13).
  - `Value` cannot reach the kernel limit at a point scalar.
  - `Cleared` reaching it is unshown.
  - Every story is `End::last_resort` with `kernel_limit_recourse!()`, so loosening is named only as the last resort, with the kernel-bug clause, as `[tolerance.recourse]` requires.
- **C6, stands for refusals (executed).**
  - The slowest head refusal in my battery is 0.193 s (R 500 `Work`; base 0.280 s).
  - The largest refusal slowdown is R 800 at 2e-13: 0.009 → 0.178 s.
  - Certified box-family edges slow 10 to 40 times (MINOR 3).
- **C7, stands (read only).** The README cut removes the floor sentence and the factor-picked extent story, and adds the stop.
  - The "so the one story can name the input's extent … or the kernel's conditioning" sentence came in through an `[ev]` commit, `3fee886f5f` (PR 5728). Ev's "this seems good" there approved a recommendation that included it.
  - PR 9022's body, which Ev approved, explicitly retires "its 16× and 64× story factors" and "split the edge into shorter edges".
  - So the design choice was made in 9022, and this README only follows it.
- **S1, stands.** The diff removes the 16× floor, both story factors and `kernel_limit_end`'s `f64::EPSILON`. It adds no door to `running`. The tsv drops are correct: the gate passes.
- **S2, stands (executed).** In C3's battery, no body newly refuses and none newly builds.
- **S3.**
  - The new rows go red on a stall-disabled mutant and on a `Stall`/`Work` swap (the PR's own).
  - My differently shaped mutants survive everything:
    - the payload ignoring the real stop (MINOR 1);
    - exhaustion relabelled as `Work` (NOTE 5).
  - `an_edge_across_the_box…` asserts `half_bound >= bound`. That can go red only if the far half certifies or lowers; it is a pin on one fixture, which is what its doc says.
- **S4.** The PR's sweep (a) matched symbols and missed the phrase-level citations in MINOR 4. My second sweep matched the phrases "own rounding", "net's own", "shorter edges" and "no halving removes" across `crates` and `docs`. It is blind to paraphrases.
- **S5.** Hosted runs on the frozen head:
  - CI 48916842006 is green: kernel, lint, slow set, corrupt input and mesh budget.
  - Closure run 48916840981 has one red, `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop` ("clevis"). That is main's, fixed on main by `42fc0310e3`. Its summary: 8711 run, 8710 passed, 1 failed.

## Spec deviations

- The row names only the `Stall` and `Work` stops. The PR adds `Value` and `Cleared` arms and stories, which the body states in its table. One is dead (MINOR 2), and the dead arm is SILENT.
- Nothing else deviates. No `Interval` reading or per-span floor was added, as the row requires.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only partly: I read `descent.rs` whole and `subdivide`'s region of `ssi/certify.rs`, not the largest touched file (`pcurve_cache.rs`, 18k lines).

- **Q1:** `crates/topo/src/test_support_samples.rs:3188-3209`. The oracle for the kernel limit's story is now a verbatim copy of the four sentences in `kernel_limit_end`. It no longer derives anything (base's recomputed the factor logic), so it checks only that two copies agree. The tsv dropped its row as "oracle" when it is now a copy. This is the "the fix mints a copy" trap. Sure.
- **Q1:** three stop vocabularies.
  - `descent::Stop { Stall, Wall }` and `Subdivided { Bound, Value }` overlap with `HullStop { Cleared, Value, Stall, Work }`.
  - `Subdivided::Bound(_, HullStop::Value)` can be represented and means nothing.
  - `offset_rounds` writes `HullStop::Value` by hand beside `Subdivided::Value` (`projected.rs:3258`).
  - Likely.
- **Q7:** `HullStop`, the outcome of a loop in `ssi::certify`, is defined in `recourse.rs`, its consumer, and re-exported through `edge_nurbs`. The dependency runs from the loop to the story module. Unsure.
- **Q7:** `upper_bound` takes `(size, stop)` as one tuple parameter (`edge_nurbs.rs:2627`), a pairing that exists only to keep the arity. Likely (taste).
- **Q5:** `KernelLimit.width` and `.extent` (and `NetSize`) are now read by no decision, only carried as payload and shown by Debug. `[simple.checks]` asks whether a representation exists only to be read by a check. Unsure.
- **Q2/Q4:** `CarrierNet::width`'s doc (MINOR 4) states as its definition the property that the deleted sibling's doc contradicted. Sure.
- **Q3:** the topo samples pin a `KernelLimit { stop: Value }` and a `{ stop: Cleared }` text. Neither payload is shown reachable (MINOR 2), so those rows pin text, not behaviour. Likely.
- **Q6:** the PR body's per-test timings rest on a measurement with no guard or register at the claim site. Nothing computes with them, so they owe only a written reason, and none is given. Unsure.
- **Q2:** `subdivide`'s doc goes from "Three" to "Four outcomes" over an unchanged list of four bullets. This is a correct drive-by, noted only because no new outcome came with it. Sure.

## Rubric

- **Idiom and structure: 4.** A net deletion: one loop, `subdivide_until` folded away, a closed enum matched exhaustively. The tuple parameter and the three overlapping stop types cost a point.
- **Test quality: 3.** The rows pin the stall and the absence of "shorter". Nothing pins a non-`Stall` stop end to end (M4 survives 3347 rows), and the topo oracle is a copy.
- **Doc and comment honesty: 4.** The README and `subdivide` docs match the code. Three stale "rounding" sentences remain, and the `Work` story overclaims.

## What I executed and what I only read

Executed:
1. **Probe battery** (`crates/geom-brep/tests/zzprobe.rs`, local and not committed), release builds of base and head with separate target directories.
   - 1,034 certify calls plus 84 split pieces, at four ε, at `f64` and `Sym<Interval>`, with outcome, bound, width, stop and time per call.
   - Base was also run with a print inside `round_floored`: 204 firings.
2. **Bitwise net dump** (a crate-internal test, local): 600 nets, base equal to head. The reassociation mutant changes 158 lines.
3. **Mutants**, each run on the full geom-brep lib (2087 passed) and `all` (1260 passed):
   - M4, the payload's stop forced to `Stall`: survives;
   - M8, exhaustion relabelled as `Work`: survives;
   - every red outside the mutants was checked:
     - `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red` is red in a release build of the unmutated base too (a release-profile artefact);
     - `recourse_roster::every_decided_name_is_read` is red on base (`WALL_FRAME`), as the PR says;
     - `every_suite_file_is_aggregated` is red only because of my local probe file.
4. **Gate:** `scripts/gates/bare-rounding-allowlist.sh` passes on head.
5. **Hosted logs:** run 48916840981, job 150445830640, read step by step; the jobs of run 48916842006.

Read only:
- the README provenance (`git log -S`, PR 5728's and 9022's threads by `evgunter`);
- `Value`'s and `Cleared`'s reachability;
- the README edits.

I did not run the topo or sweep suites, or the probe at 1e-9 and 1e-6 for the splits: only the edges that refused were split, and at those ε only the Villarceau R 500 and R 800 arcs at 1e-12 refuse.
