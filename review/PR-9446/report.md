# Review of PR 9446 (ONEROUND `loop-stops`)

**Re-frozen head `5f67e2fe47072c64e0476fac77908f023ebe26e3`** (orchestrator, after the first
pass). The first pass reviewed `1c4bafa06e914124112cc57478fd81a8abc13ace`. The delta
(`git diff 1c4bafa06e 5f67e2fe47`) touches only `edge_nurbs.rs` (a test row and a `cfg(test)`
mutant hook), `pcurve_cache/mutants.rs`, `step-import/src/build.rs` and step-import's
`recourse_roster`. It touches neither projector, `Held`, nor any other file this review
executed against. So every finding and measurement below the delta section carries over
unchanged. I checked out `5f67e2fe47` for the delta work. Base for comparisons: the merge
base with `origin/main`, `065417abc367` (the same for both heads), in its own worktree and
target dir. Tier: single FULL review. Hosted run of record: 49729736222 (closure
49729736205).

## Delta: 1c4bafa06e → 5f67e2fe47

- **D1. C4 is now pinned at the default ε. Stands (executed).**
  `edge_nurbs::tests::a_crossing_node_stands_on_its_knot_line` passes on the head. Three
  mutants each turn it red, and the other 32 `edge_nurbs::` rows stay green:
  - the implementer's `PCERT_RADIAL_PAIR_MUTANT=crossing-unheld`;
  - my H3, the hold written to the wrong axis;
  - my H4, the node taken from the near side at `lo`.

  NOTE 7's scope remark stands: the hold still fires at every line below C5, and the body
  still says C0. Its "only an ε 1e-12 run guards it" part is closed by this row.
- **D2. MINOR 9 (new). The step-import gate `STEP_SPLINE_FOOT` can't go red in either direction.**
  `crates/step-import/src/build.rs` `spline_param`. Confidence: **sure** (demonstrated).
  Head: step-import's whole suite, 519 of 519, passes.
  - S1 (`spline_param` takes any stopped iterate, which is the first pass's behaviour):
    519/519 pass.
  - S2 (`spline_param` takes no stopped iterate, which is base's behaviour): 519/519 pass.

  The fix reads right (`read_stopped` at the file's band, else `None` as on base). But no
  row exercises a stopped projection on any of the six readers (`running_with`, `span_on`,
  `root_on`, `settled_foot`/`footed`, `runs_along`). "Finding, fixed here before review" was
  not found by a test, and nothing would notice its reversal.
- **D3. The fix bands only the stopped arm. MAJOR 1 still reaches these readers through the settled arm.**
  Confidence: **likely** (by inspection). `read_stopped` returns a settled `Ok` untouched. A
  cycle settled on a non-foot (MAJOR 1) therefore still hands `param_at` a wrong parameter
  with no band reading. Then `running_with` reads the tangent there and decides
  `STEP_BUILT_SENSE` on it, and `on_description` checks the locus, not the sense. My on-curve
  battery found 0 such settles from the sweep seed that `param_at` uses (it calls
  `project()`), so I did not reproduce a wrong sense. `spline_end_param` (seeded at the
  domain ends, untouched by the delta) is where the battery found them: 7621 settles off
  the point.
- **D4. The body's new "Read by" column, checked entry by entry (read).**
  - `placed_foot` → limb 1 / limb 2: holds.
  - `spline_gap` → "each caller's decision at the file's band": holds for `description_gap`,
    the nearest component, `rebuilt_in_surface` and the two `held_gap` reads at 1241/1262.
    But `held_gap` at 347 is **reported, not decided**:
    `NormalizationKind::CarrierBuilt { moved_by }`. A stopped upper bound becomes the
    reported "moved by" figure with no band reading. NOTE, **likely**.
  - MINOR 5 stands. "Any other reading refuses, as base's ∞ did" is accurate, but the
    refusal is `EvidenceMiss`, definite, so (iv)'s "ends as its undecided sibling does" is
    still not met.
  - `knot_split`: holds.
  - topo `spline_wall` → `paths` decides each foot at `split_ring_path_wall_foot`: holds.
    `has_foot` (`chord_join.rs` `arriving`) now answers yes for any stopped iterate however
    far off. That only defers the refusal to `paths`. NOTE, **unsure** whether a different
    refusal story results.
- **D5. The body now justifies cycle-settling.** It says that with cycles stopped short,
  about 15 off-surface rows refused on their stand-off. That is the implementer's own
  measurement of MAJOR 1's trade-off. It confirms that the choice is a design question
  (settle a cycle as a foot, or stop it and read it at the band), not a free fix.
- **D6. CI.** 49729736222 is green step by step: lint, test (kernel) with its 1e-6/1e-12
  step, the slow set, mesh, corrupt input, `gate ok`. Closure 49729736205 is green. Demos
  were again skipped by the change filter; the delta changes no public signature, and my
  clippy of tour and wild on the first head stands.
- The verdict is unchanged: **NOT-MERGEABLE-AS-IS** (MAJOR 1 and MAJOR 2 untouched by the
  delta).

## VERDICT: NOT-MERGEABLE-AS-IS

The kilometre gain is real (my own 2500 m pose certifies on head and refuses on base).
Two MAJORs are demonstrated. The cycle rule settles Newton on points that are not feet,
where base refused. A new class of refusal appears hundreds of metres out, which the
body says does not exist. Both MAJORs raise a design question about what a repeat or a
stopped run may claim. Per the brief I report that question and do not resolve it.

## Findings

### MAJOR 1. A repeated iterate is accepted as a settled foot even when the cycle is Newton failing far from any foot
`crates/geom/src/projection_policy.rs` `Held::cycle`, used by
`crates/geom/src/curves/projection.rs` `project_from_seed` and
`crates/geom/src/surfaces/projection.rs` `project_from_seed`. Confidence: **sure**. **DEMONSTRATED.**

The module docs say "an iterate it has held before is a cycle no further step leaves, and
the run has gone as far as the arithmetic takes it". That is false for a macro cycle.
Newton's classic 2-cycle repeats exactly in `f64`. More commonly, a step that overshoots the
domain end is clamped to exactly `lo` or `hi`, which closes a cycle through the end. So the
run returns `Ok` at a point where the cosine condition is far from holding (cos 0.08 to
0.4). Base ran such runs to budget and refused. The return is no stationary point, so its
distance is no foot distance, and its `t`/`(u, v)` is no foot parameter.

Measured, head against base, release build, on four planar Bezier curves over `[-2, 2]`
with generic (non-dyadic) query points:
- Off-curve grid, seeds `lo, hi, sweep, 0, 1`. Head: 5145 of 73515 `Ok` are interior and
  non-stationary (cos > 1e-6). **24 of them come from `project()` itself**, the sweep seed.
  Base: 0 of 67615.
- Points *on* the curve, seeded at a domain end. Head: 7621 of 63833 `Ok` sit more than
  1e-6 m off their own point, 818 of them from the nearer end. Base: 0. On head a point of
  the curve "projects" to a point 1.12 m away.

Rows (liftable; red on head, green on base; `geom` test target):

```rust
use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::Point3;

fn cubic() -> NurbsCurve3<f64> {
    let control = [(-2.0, 0.0), (-0.7, 3.0), (0.6, -3.0), (2.0, 0.5)]
        .map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
    let k = KnotVector::clamped(vec![-2.0, -2.0, -2.0, -2.0, 2.0, 2.0, 2.0, 2.0], 3).unwrap();
    NurbsCurve3::new(k, control, vec![1.0; 4]).unwrap()
}
fn parabola() -> NurbsCurve3<f64> {
    let control = [(-2.0, 2.0), (0.0, -2.0), (2.0, 2.0)]
        .map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
    let k = KnotVector::clamped(vec![-2.0, -2.0, -2.0, 2.0, 2.0, 2.0], 2).unwrap();
    NurbsCurve3::new(k, control, vec![1.0; 3]).unwrap()
}
fn interior_foot_is_stationary(c: &NurbsCurve3<f64>, p: Point3<f64>,
    r: Result<geom::Projection3<f64>, geom::ProjectionInconclusive>) {
    if let Ok(f) = r {
        let (lo, hi) = c.domain();
        if f.t > lo && f.t < hi {
            let d = c.deriv(f.t);
            let cos = d.dot(f.foot - p).abs() / (d.norm() * f.distance);
            assert!(cos < 1e-6, "settled where the distance is not stationary: cos {cos:e}, {f:?}");
        }
    }
}
#[test]
fn project_settles_only_on_a_foot() {
    let (c, p) = (cubic(), Point3::new(-2.9877, -2.0929, 0.0));
    interior_foot_is_stationary(&c, p, c.project(p));
}
#[test]
fn a_point_on_the_curve_settles_on_itself_from_its_ends_seed() {
    let c = cubic();
    let p = c.eval(-0.516987);
    if let Ok(f) = c.project_from_seed(p, -2.0) {
        assert!(f.distance < 1e-9, "a point of the curve settled {} m off itself: {f:?}", f.distance);
    }
}
#[test]
fn an_exact_two_cycle_is_no_foot() {
    let (c, p) = (parabola(), Point3::new(-1.0, 2.0, 0.0));
    interior_foot_is_stationary(&c, p, c.project_from_seed(p, 0.0));
}
```

Head output: `project` → `Ok { t: -0.70133, distance: 3.598, iterations: 32 }`, while the
nearest point is the end `t = -2` at 2.314. On-curve → `Ok { t: -1.66040, distance: 1.1199 }`.
Parabola → `Ok { t: 0.0, distance: 2.236 }`, while the true foot is at 0.884. Base: each is
`Err(ProjectionInconclusive { iterations: 32, .. })`.

Surface: the code has the same shape. My two extruded-cubic poses did not reproduce,
because `v` moved by a float and no iterate repeated, so the run stopped at Budget. So the
surface case is **by inspection**. Downstream (**by inspection**): several consumers read
`Ok` as structure without banding its distance:
- `step-import` `build::spline_end_param` returns `f.t` from a seed at the domain end. That
  is exactly the on-curve probe's pattern, and it gives a silent wrong cut where base refused
  `Topology`.
- `topo` `ring_path::spline_wall::foot`.
- `ssi::handle::foot` (branch seeds).
- limb 1's definite arm, which `rest_rows`' `PastTheBand` doc now calls definite "where
  limb 1's foot settled".

The module's own honesty section concedes that an `Ok` distance only bounds the truth from
above (a wrong stationary branch). That mitigates consumers that band the distance. It does
not help the ones that read the parameter. And the frequency moves from 0 to about 7–12% on
generic curves.

The **design question** (binding the ONECOPY and CONESLOPE projector rows and every
consumer): what does a repeat establish?
- It could settle only where the cycle's iterates are adjacent floats. PR 9022's sentence
  allows a site to compare float spacing exactly.
- Or every cycle could be a `ProjectionStop`, read at the band like Budget.
- Or something else.

### MAJOR 2. A new class refuses at 100–300 m: a point slightly off the surface no longer settles there, and the body says no class newly refuses
`crates/geom/src/surfaces/projection.rs` `project_from_seed`, read by
`crates/geom-brep/src/ssi/handle.rs` `foot` through `stopped_foot::read_stopped`.
Confidence: **sure**. **DEMONSTRATED.**

At unit coordinates a point within about 1e-4 m of a surface cannot meet the 1e-12 cosine.
Base settled it by the 1e-13 stagnation exit. Head needs an exact repeat, and well inside
the 512 m frontier one rarely comes. The body says runs "a kilometre out" wander. Measured
on the `m5_pr7` bump patch, 361 points along its normal at each offset 1e-12 to 1e-3 m,
`project()`:

| pose shift | offset | head settled / refused | base settled / refused |
|---|---|---|---|
| 0 | every offset | 361 / 0 | 361 / 0 |
| 100 m | 1e-12 … 1e-4 | 0–1 / 360–361 | 361 / 0 |
| 100 m | 1e-3 | 21 / 340 | 361 / 0 |
| 400 m | every offset | 0–1 / 360–361 | 361 / 0 |

Where the stopped distance lies within the band, `read_stopped` accepts it, so nothing is
lost for points on the surface. Where it lies past the band, the consumer now refuses.
Body-level row: the sphere and strip of
`implicit_chart_section::branch_at_answers_the_arc_its_seed_settles_on`, moved by
`shift·(1, −0.7, 0.3)`, band (1e-9, 1e-8), with the seed 1e-6 m above the strip at
`(0.95, 0.1)`:

```rust
// shift 0 / 10 / 100: a branch on both trees. shift 300:
// head  → REFUSED FootPointInconclusive { t: NaN, last_distance: 9.955e-7 }
// base  → a branch
let mut section = ImplicitSection::of(&s, &w, domain, band).expect("the section");
let r = section.branch_at(Point3::new(0.95, 0.1, 0.3 + 0.05 * 0.95 * 0.95 + 1e-6) + o);
assert!(matches!(r, Ok(SectionReading::Branch(_))), "{r:?}");
```

The row's own seed, about 1 cm off, still works. The class is offsets between the band
and about 1e-4 of the coordinate. It is natural: a seed taken from the partner surface or
from a sketch sits a micron off a NURBS wall placed a few hundred metres out. By inspection
the same reading applies to `curve_face::spline_face::end_state`. There a carrier's span
end is generally off the chart, so on head it gets no foot at those poses.

The **design question**: what does a consumer that needs a foot for a point off the
surface do when the run stops short? The band can only accept Zero.

### MINOR 3. Mutant F1X no longer turns the re-pinned envelope fuzz row red
`crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz/projected.rs`
`a_carrier_on_its_chart_pinned_where_the_frame_cost_refuses`. Confidence: **sure** (demonstrated).

I re-planted PR 7131's mutants, rebased to the current `RigidMotion::squared` (F1X: raw
stated vectors at an `Exact` kind, inserted after `squared_as_stated`) and to both
`enclose_*` reads (A). Runs at `CAD_TOLERANCE_EPS=1e-12`:
- **A** on the new seed: **red** ("none did").
- **F1X** on the new seed `0xbb3d_a7f6_656d_a9e2`: **passes**.
- My F1X on base with the old seed `0xe36d…`: **red**, so the patch is a faithful F1X.

So the row's doc ("mutant A alone and mutant F1X alone each certify every draw and turn this
pin red") is now false for F1X. The "both, jointly" cause in
`geom-core/src/test_support.rs` has lost one of its two guards. The body disclosed that the
mutants were not re-planted. It did not schedule that.

### MINOR 4. The step budget's stall story claims a fall that the in-band arm never measures
`crates/geom-brep/src/ssi.rs` `STEP_BUDGET_STALL_RECOURSE`. Confidence: **likely**.

The story reads "the refused residual had stopped falling over the last two rounds".
`refine::stopped_falling` returns `true` for any two in-band rounds, with no magnitude
compared. The PR's own filed row says the two rounds may sit on different limbs and breaks
("`RefusedResidual::InBand` also carries no number, so any two in-band rounds read
'stalled'"). The new wording is more honest than "the arithmetic's floor". But on the
`InBand` arm it still asserts a comparison the loop did not make. `ResidualTrend::Stalled`'s
doc has the same gap (inherited).

### MINOR 5. step-import's description gap still turns a stopped upper bound into a definite file miss
`crates/step-import/src/build.rs` `spline_foot` → `gap_to` → `description_gap` /
`held_gap` → `FileBand::agree_at`. Confidence: **likely** (by inspection).

C3 says that at every listed site a stopped iterate is "never a definite miss". Here the
best iterate's distance, an upper bound, goes to `agree_at`. Past the band, `agree_at`
refuses `Refusal::EvidenceMiss`, the file blamed definitively. Base was worse: it read a
failed projection as `f64::INFINITY`, which is also definite. So this is inherited, but the
PR touched the site and lists it as handled ("read at the file's band by callers").

### MINOR 6. The cycle rule, the cycle's foot pick and the best-iterate pick are unpinned
`crates/geom/src/projection_policy.rs` `Held`. Confidence: **sure** (demonstrated).

| mutant | `geom` suite (777 rows) | the 239 targeted geom-brep rows |
|---|---|---|
| M1: best iterate = last held (not shortest step) | survives | not run |
| M2: cycle foot = the repeated iterate | survives | not run |
| M5: cycle foot = least-distance member | survives | not run |
| M3: no cycle detection at all | survives | red only via a fixture's `.expect("the foot settles")` in `rest_rows.rs:359`, not an assertion of the contract |
| M4: no zero-step settle | red only on the jet-count row | not run |

The new row `a_point_on_a_far_surface_stops_with_its_nearest_iterate_on_it` says it is
"red … against a best iterate that is not the nearest". M1 survives it. Its assertion
compares `stopped_at`'s distance with `best_distance` bit for bit, which a last-iterate
pick satisfies too.

### NOTE 7. The crossing hold applies at every sub-C5 knot line, not only C0
`crates/geom-brep/src/edge_nurbs.rs` `crossings` / `knot_lines`. Confidence: **sure**.

`knot_lines` returns every interior line below `C^GENERAL_IMAGE_DEGREE` (C^5). So on a
cubic wall the hold fires at C1 and C2 lines too. The body says "held on its C0 knot line".
Executed: dropping the hold (H1) survives all 239 targeted rows at the default ε. It goes
red only on topo's `a_stated_wrong_general_row_keeps_its_term_at_f64` at ε 1e-12 (head
passes it there). A hold applied to non-crossing nodes within 4 ulps of a line (H2) turns
`pcurve_general::a_knot_crossing_anywhere_certifies_at_{f64,interval}` red. So the hold is
guarded only by an ε 1e-12 run.

### NOTE 8. `placed_foot` is certified downstream by convention, not by type
`crates/geom-brep/src/edge_nurbs.rs` `placed_foot`, `chart_foot`. Confidence: **likely**.

I traced every consumer. `chart_image` and `general_chart_image` feed the certificate or
the fitted door. `chart_foot` → `derive_chart_foot` builds candidate iso lines "judged at the
probe". I found no uncertified use. But `chart_foot`'s doc header still reads "**The
certified foot of ONE point**" while it can now hand back an uncertified best iterate.

## Per claim

- **S1** stands (executed grep over added lines: no `EPSILON`, ulp or 1e-1x literal in
  production; no `running` door). PR 9022's float-spacing sentence is not used.
- **S2** falsified: MAJOR 2, a new refusal at 300 m, which the body denies. MAJOR 1: a
  wrong `Ok` where base refused. My own far pose (sphere and strip at 700 m and 2500 m along
  (0.6, −0.8, 0.3), ε 1e-9) certifies 2 arcs on head at both. Base certifies at 700 m and
  refuses `FootPointInconclusive` at 2500 m.
- **S3** partly falsified: MINOR 6. The rest_rows `PastTheBand` predicate accepts either
  arm (Style).
- **S4** stands with a gap. The body's pattern was "absolute length". A second sweep (fixed-count loops and
  `1e-1x` constants in production) found a sibling projector the sweep did not name,
  `pcurve_cache::spline_incidence::Net::foot`: 12 Gauss–Newton steps, with a stop at `1e-12 ×`
  the parameter domain's width. That is parameter-relative, so not this defect, but it is an
  undisclosed parallel (Style).
- **S5** stands (executed). Run 49722422575 is green step by step: lint, test (kernel)
  including the 1e-6/1e-12 step and doc-tests, the slow set, mesh, corrupt input, `gate ok`.
  Closure 49722422591 is green. `demos (tour + wild)` was **skipped** by the change filter
  even though the public signature changed. I built both myself (C8).
- **C1** falsified (MAJOR 1). A period longer than the budget is visible in principle, since
  `Held` keeps all 32. The real failure is a true cycle that is not a foot.
- **C2** stands in part (read, and M5 executed). On a micro cycle the shortest-step and
  least-distance picks differ by a float, and nothing downstream can tell. On a macro cycle
  neither pick is a foot (MAJOR 1). In my cubic row the pick (t −0.70, 3.598 m) beat the
  clamped end (3.612 m), while the true nearest point is at 2.314 m. The pick is unpinned (M5
  survives).
- **C3** stands at 18 of 20 sites (read). It is falsified at `step-import` `spline_foot`'s
  `gap_to` callers (MINOR 5), and in spirit at `spline_end_param`, whose settled arm reads no
  distance (MAJOR 1). `placed_foot` is certified downstream (NOTE 8). The `rest_rows` re-pin
  holds but is weak (Style). A sweep for `best_*`, `stopped_at`, `project_at`,
  `*ProjectionInconclusive` and `project_from_seed` across `crates/` and `demos/` found no
  consumer missed (pncad only names the type).
- **C4** stands (executed), with the correction in NOTE 7. H1 is red at 1e-12 on the topo
  row. H2 is red on two `pcurve_general` rows.
- **C5** stands for the sample (executed). `certified_torus_answers…` at 1e-6, seed
  `0x6c217056052e17ba`, and `a_cone_sections_form_stays_within_its_bound` at 2e-13, seed
  `0xebeea8a7a8803d58`, are red on both trees. The 239 targeted rows pass on head at the
  default ε. I did not re-run the full four-ε counts.
- **C6** stands in part (read). No stall stop was built, and `limb_three` and the tube
  ladder are untouched (diff). The census note and the SSIARITH row hold. The new story
  still over-claims on the in-band arm (MINOR 4).
- **C7** falsified for F1X (MINOR 3). It stands for A.
- **C8** stands (executed and read). `read_stopped<F, E, T: Decide>` carries no compound
  bound, so the gate correctly does not fire. It is not an evasion: the bracket reads stay in
  the callers' marked impls (`NurbsLane` `CertifiedBounds`, `spline_face` `Pair`).
  `placed_foot<T: CertifiedBounds>` is a single bound. `demos/tour` and `demos/wild`:
  `cargo clippy --all-targets -D warnings` exits 0.

## Spec deviations

- The refinement stall stop was not built (option A): **reported** in the body, with a row
  filed (`work/ssiarith/refinement-reads-no-stall…`).
- Mutant A and F1X not re-planted on the new seed: **reported**, not scheduled (MINOR 3).
- The brief asked that the projectors "stop when their own iterates stop improving". The
  built rule is a repeat or the budget. That is **reported** with a reason (the d3 bounce).
- "Newly refusing classes: none": the body's assertion is wrong (MAJOR 2). The deviation
  is **SILENT** because unknown.
- The crossing hold applies beyond C0 lines: **SILENT** (NOTE 7).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (Q8 on `projection_policy.rs` and
`surfaces/projection.rs` whole. Not on `certify.rs`, 12 077 lines, or `ssi.rs`).

- `crates/geom/src/projection_policy.rs` "Where Newton stops" (Q5, Q2). "the run has gone
  as far as the arithmetic takes it" and `Held`'s "Newton's step is its own first-order
  reading of how far an iterate stands from the foot" are first-order claims, true only near
  a foot. They are stated without that qualifier, and they carry the argument that MAJOR 1
  breaks. **sure**
- `crates/topo/src/ring_path/spline_wall.rs` `foot` (Q5). The doc says "the nearest iterate
  of a projection that stopped short". The iterate is the shortest-step one, not the nearest.
  The new geom row's name, `…stops_with_its_nearest_iterate_on_it`, says the same.
  **sure**. Class: grep "nearest iterate" wherever `stopped_at` is read.
- `crates/geom/src/curves/projection.rs` / `surfaces/projection.rs` (Q7). The zero-step
  settle is redundant with the cycle check: `tn == t` is a repeat of the held `t`. Only the
  speed-zero and `Δu·S_u + Δv·S_v` cancellation cases differ. M4 survives everything but a
  jet-count row. One rule spelled twice. **likely**
- `crates/geom/src/curves/projection.rs` / `surfaces/projection.rs` (Q1). The two
  `project_from_seed` bodies and their two new `foot_at`/`stopped_at` pairs are near-copies.
  `Held` was shared, the loops were not. **sure** (inherited shape, extended).
- `crates/geom-brep/src/pcurve_cache/spline_incidence.rs` `Net::foot` (Q1). A third chart
  projector with its own stop rule, `1e-12 ×` the domain width and 12 steps. The PR's sweep
  did not list it. **sure**
- `crates/geom-brep/src/pair_section/spline_implicit/rest_rows.rs` `StandOff::PastTheBand`
  (Q3). It accepts `Refuses || stopped_short`, so a change that reads every settled foot as
  a straddle stays green. The doc's "definitely off where limb 1's foot settled" is not
  asserted. `stopped_short` keys on `MarginKind::Enclosure` as the only enclosure "at f64",
  which is a comment-held invariant. **likely**
- `crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz/projected.rs`,
  `a_carrier_on_its_chart_images_exactly_at_f64_and_interval`'s doc (Q4). It still says
  "measured 1.237e-12, a torus spline at seed `0xe36d1e24280147a5`" after the pin moved to
  `0xbb3d…`. Doc rot. **sure**
- `crates/geom-brep/src/edge_nurbs.rs` `chart_foot` header (Q4). "The certified foot". See
  NOTE 8. **sure**
- `crates/geom-brep/src/stopped_foot.rs` (Q7). `read_stopped` takes three closures
  (`stopped_at`, `distance`) where a small trait over the two projection types would carry
  the pairing. The generic form was chosen to stay under the bounds gate, which is a reason
  rooted in the instrument, not the design. **unsure**
- `crates/geom/src/projection_policy.rs` `Held` (Q7). It stores `distance` per iterate but
  selects only on step. Distance rides along for the refusal's `best_distance` (an `f64`
  re-read). `stopped_at` then re-evaluates at `T`, so the stored distance is the `f64`
  shadow of a value computed twice. **unsure**
- `crates/geom-brep/src/ssi/refine.rs` / `ssi.rs` (Q2). The ending comment "Where it had
  stopped falling no lever is shown to move it" is fine. But "stopped falling" names a
  predicate that on its in-band arm is "two rounds in band" (MINOR 4). The name outlives
  its meaning. **likely**
- `.github` change filter (Q6). A public-signature change (`NurbsLaneOf::surface_foot`)
  did not trigger `demos (tour + wild)`. Either the filter is blind to `geom-brep`'s public
  surface, or demos are not considered dependents. **unsure** (not traced into the filter).
- PR body (Q6). "measured: no exact repeat in 32 iterates on the foot row's poses" is a
  measurement behind a design choice, with no guard or register. **likely**

## Rubric

- **Idiom and structure: 3.** `Held` is small and clear, and `ProjectionStop` is a good
  closed type. The two projector bodies stay copies, the zero-step rule duplicates the
  cycle rule, and `read_stopped`'s shape follows the gate rather than the domain.
- **Test quality: 2** (unchanged by the delta: the new crossing row is good, the step-import
  gate has none). The km rows pin the gain. Nothing pins the cycle rule, the foot pick
  or the best-iterate pick (M1, M2, M3, M5 survive). No row exercises a non-foot cycle or a
  near-surface point at 100–400 m. The `PastTheBand` predicate accepts both arms. The
  re-pinned fuzz row lost its F1X guard.
- **Doc and comment honesty: 2.** "Gone as far as the arithmetic takes it", "nearest
  iterate", "held on its C0 knot line", "Newly refusing classes: none", a stale seed in a doc,
  and "the certified foot" are each contradicted by the tree or by a probe. The stall wording
  is an improvement but still over-claims.

## Executed / read

Executed:
- `geom` suite on head: 778 pass.
- 5 geom mutants against the `geom` suite: M1, M2, M3, M5 survive; M4 red 1.
- 239 targeted geom-brep rows (`plane_nurbs_readings`, `rest_rows`,
  `implicit_chart_section`, crossing, general_image, `envelope_lemma_fuzz::projected`; slow
  set included): head 239/239. M3 red 1. H1 0 red. H2 red 2.
- topo `a_stated_wrong_general_row_keeps_its_term_at_f64` at 1e-12: head pass, H1 red.
- Envelope pin at 1e-12: A red. F1X pass (head, new seed). F1X red (base, old seed).
- Projector batteries, head and base: off-curve 4 curves × 3721 points × 5 seeds;
  on-curve 4 curves × 3999 points × 4 seeds; 3 explicit rows (red on head, green on base);
  surface twin, 2 poses (Budget, no repro); normal offsets 3 shifts × 10 offsets × 361
  points.
- `branch_at` at 4 shifts × 2 seeds, both trees.
- Far pose 700 m and 2500 m, both trees.
- C5 movers 2 × 2 trees.
- demos tour and wild clippy.
- CI run 49722422575 and closure 49722422591 read step by step.

Read only:
- The whole diff.
- The 20 consumer sites and `chart_foot` → topo mint's consumers.
- `stopped_falling` and the stall path.
- The bounds gate header.
- PR 7131's mutant patch.
- The filed SSIARITH row.

Delta executed on `5f67e2fe47`:
- the crossing row: head pass; `crossing-unheld`, H3 and H4 red.
- step-import's whole suite: head 519/519; S1 519/519; S2 519/519.
- CI 49729736222 and closure 49729736205 read.

Not done: the four-ε full re-counts, `certify.rs` read whole, and a surface macro-cycle
reproduction.
