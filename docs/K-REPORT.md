# K report — the ambiguity constant K = 10 (M2 telemetry, the #89 close, and the dated addenda that follow it)

**Status: FINAL** (M2 PR 7 deliverable; orchestrator-finalized
2026-07-21 after the adversarial review byte-reproduced the CSVs at all
three ε rows and independently re-derived every reported number. The
outcome is ratified into DESIGN.md's Q1 residue by the M2-exit sweep.
Per Ev on #41, the value needed no separate sign-off. That
byte-reproduction was a check against the tree of that day and is not
a standing property of the committed CSVs — see "Provenance of the M2
CSVs" under Methodology.)

## Background

Q1/D4 classify every topology-determining margin `m` against a band
`(ε, K·ε)`: `|m| ≤ ε` is coincident, `|m| ≥ K·ε` is definite, and the
open interval between is the **ambiguity band** — a semantic sliver
zone, indeterminate even under exact arithmetic (`geom-core`'s
predicate module docs). `K = 10` was picked at M0 as an honest guess,
explicitly pending multi-ε telemetry. This report is that telemetry,
gathered across M2's full pipeline.

## Methodology

- Recorder: the unified `geom_core::k_stats` funnel (this PR): every
  shipped decision funnels through `k_stats::decide`, which names the
  predicate; runs at the `Probe` scalar record every classification
  (predicate, margin, band, outcome) with decisions bit-identical to
  f64. That premise is checked, not argued:
  `crates/editor-core/tests/m4_pr8_k_probe.rs`'s
  `probe_agrees_with_f64_bit_for_bit_save_the_lane_pass_keys` evaluates the
  registered corpus at `Probe` and at `f64` and compares them bit for
  bit (value channel, mass properties, content keys, name tables,
  verdict and escalation logs), once per ε row `scripts/k_probe_sweep.sh`
  dumps. It does not read curve carriers, surface geometry or pcurves,
  and it covers neither the demo scenes the same sweep dumps nor
  `cup`/`vessel`.
- Harness: `crates/sweep/tests/k_report.rs` (`dump_k_samples`,
  `#[ignore]`d) builds ten M2 acceptance shapes end-to-end at `Probe`
  — profile validation → extrude/revolve → tier 1–3 validation
  (incl. the new +V invariant) → exact mass properties — and dumps
  every `MarginSample` as CSV. One process per ε
  (`Tolerance` is a OnceLock):

  ```sh
  CAD_TOLERANCE_EPS=1e-9 CAD_K_REPORT_OUT=docs/k-report-data/eps-1e-9.csv \
    cargo test -p sweep --features probe --test all \
      -- --ignored --nocapture k_report::
  ```

  (`sweep` sets `autotests = false` and aggregates every suite into one
  `tests/all.rs` binary, so `--test k_report` names no target; the
  suite is selected by the `k_report::` module prefix instead. The
  `probe` feature is what compiles the file at all — it is
  `#![cfg(feature = "probe")]`.)

- Rows: ε ∈ {1e-6, 1e-9, 1e-12}. Raw CSVs: `docs/k-report-data/`.

  **Provenance of the M2 CSVs — what byte-reproduction does and does
  not mean here (corrected 2026-08-20, D15).** The status line above is
  a statement about 2026-07-21: the adversarial review byte-reproduced
  `docs/k-report-data/eps-*.csv` against the tree as it stood at
  finalization, and that check was real. It is **not** a standing
  claim: no tree since 2026-07-25 could have reproduced these files.
  Two things happened after the cut:

  - **2026-07-25, #101 (`548c9618`, declared-tangency discipline)**
    added `ProfileLoop::tangent_joints`, `judge_joints` and
    `ProfileError::UndeclaredTangency`. It migrated the corpora it
    exercised; `k_report.rs` is `#[ignore]`d and runs in no CI row, so
    its `rounded_prism` fixture — a rounded rectangle, tangent at all
    eight fillet-to-edge joints by construction — was missed and the
    harness has panicked at profile validation ever since. Nothing
    noticed for 26 days. Fixed by declaring the eight joints (D15); the
    fixture's coordinates and bulges are unchanged and the kernel
    verifies each declaration — a wrong declaration is refused as
    `TangencyContradicted`, so this is an assertion the kernel checks,
    not a silencer.

    **The migrator was in this directory that same afternoon.** #101's
    companion `0cda5f08` migrated ten files across six crates, among
    them `crates/sweep/tests/extrude_acceptance.rs` — where it declared
    **eight joints on a rounded square** — and
    `crates/mesh/tests/common/mod.rs`, whose rounded square is the same
    fixture down to `r = 0.5` and `tan(π/8)` and now reads
    `with_tangent_joints((0..n).collect())`, the identical idiom D15
    applied here. So the fix is not a judgement call reconstructed after
    the fact: it is the migration this file was supposed to get, and
    `rounded_prism` is conspicuously absent from a commit that
    enumerates the fixtures it converted. What singled it out was being
    `#[ignore]`d.
  - **2026-08-04 (`d8b8f6a8`, *collapse the remaining 122 test
    targets*)** folded `sweep`'s 60 test targets into one `tests/all.rs`
    binary, which retired the `--test k_report` target this section's
    command named. That command has therefore been **dead 16 days**, and
    it fails before compiling anything. The command above is the working
    one. Note the shape: **two independent breaks ten days apart**, and
    the second alone would have hidden the first — a reader who ran the
    documented command got `no test target named k_report`, never the
    panic.

  **The M2 CSVs are therefore a historical snapshot, not a
  reproducible artifact.**

  > **Measured against `9f559f6a` (2026-08-20), re-verified BYTE-IDENTICAL
  > after merging `origin/main` through `f382c4aa` (12 commits), and
  > still NOT GUARDED.** Every
  > figure in the next two paragraphs is a one-off observation of a
  > moving quantity: the next merge that adds a predicate name
  > falsifies the sample count, the name count and the ratio. It is not
  > registered, not asserted, and nothing will notice when it goes
  > stale. Guarding it would mean committing a second baseline, which is
  > the re-cut this unit deliberately did not do. Read these as *dated
  > evidence that the committed files are stale*, never as current
  > numbers.
  >
  > **The harness DOES run, and this label used to say it did not.** The
  > sentence above read *"the harness runs in no CI row (D17)"* — true
  > while D17 was open and false since it closed on 2026-08-20:
  > `scripts/k_probe_sweep.sh` dumps `crates/sweep/tests/k_report.rs` in
  > the `dev-probe` row of `.github/workflows/nightly.yml`'s `k-lint`
  > job (until 2026-09-28 the job was in `ci.yml`). What the run
  > buys is that the harness compiles and does not panic; what it does
  > **not** buy is any comparison to the figures below, which is why they
  > are still unguarded. **The two halves of a frozen label come apart**:
  > a dated figure stays true forever, and a statement about what CI
  > covers rots like any other. Freezing the first froze the second by
  > accident. The M11 addendum re-takes this population at `c39a904e`
  > (17 494 samples over 112 names).

  A fresh cut of the same ten shapes records **16 824 samples over 105
  predicate names** against the committed **13 282 over 63**. The
  breakdown matters, because the growth is **not purely additive**:

  - **+3 365** from **42 new names** — the `pcurve_*` chart/loop/trim
    family (PCURVE-UNIFY) 28, `tangent_*` 6, `props_rim_*` /
    `props_meridian_*` 7, `bool_ring_run_winding` 1;
  - **+177 of churn inside the original 63**, where **19 of the 63
    changed their own counts** — `chord_side` 216 → 245,
    `witness_on_surface_{1,2}` 178 → 194, `props_circle_axis_class`
    80 → 120 and others up, and **one down**:
    `carrier_matches_mapped_source` **1 296 → 1 224 (−72)**.

  "No name was lost" is true at the *name* level only. **The
  per-predicate counts in this report are stale for 19 of its 63 rows**,
  and one of them moved the wrong way — which is exactly the kind of
  thing a byte-reproduction check existed to surface. The committed
  files are left as cut: they are the M2-era record this report's
  numbers describe, and re-cutting them is the runbook's and the
  orchestrator's call, not a lane's.

  **The K = 10 conclusion survives the re-cut**, which is the part that
  decides whether anyone needs to hurry. The fresh sweep is ε-stable
  exactly as reported here (shape/predicate/outcome columns
  byte-identical across all three ε rows), and lands **0 samples in
  (ε, Kε), 0 within a decade of Kε, 0 indeterminate and 0 invalid** at
  every row. The definite-side minimum |m| is 1.0e-2 m — **250× the M7
  lint floor of 4.0e-5, i.e. 2.4 decades** (the "3 decades" figure in
  Finding 3 above is against *Kε at ε = 1e-6*, a different comparand;
  do not conflate them).

  **One claim does NOT carry over unscoped**, and it is named here
  rather than quietly left: the Zero-side bullet above reports the
  largest `zero`-classified |margin| as 8.9e-16 m, *"≥ 3 decades below
  even the tightest row's ε = 1e-12"*. On the fresh cut the largest is
  **1.378e-15 m** (`pcurve_map_residual`, one of the 42 new names) —
  **2.86 decades**, not ≥ 3. Restricted to the original 63 names it is
  still **8.882e-16 m**, so the sentence as written about *these CSVs*
  is intact and K = 10 is untouched; it is the *generalisation* to
  today's predicate set that fails, by 0.14 of a decade.

  **This break never touched the gate, and the gate reads no committed
  CSV at all.** `nightly.yml`'s *K-telemetry probe sweep* runs
  `scripts/k_probe_sweep.sh` into `target/k-fresh` in the `dev-probe`
  row of its `k-lint` job. No PR run has that row: it moved out of
  `ci.yml` on 2026-09-28 (`49d5b2aee`), so a merge can go green without
  it, and the next nightly is what finds the break. And
  `tools/k-lint` lints **that fresh sweep** against constants
  pinned in `tools/k-lint/src/lib.rs` (`BASELINE_FLOOR_MARGIN = 4.0e-5`
  and the rule set). Nothing under `docs/k-report-data/` is opened at
  gate time — the committed CSVs, M2's included, are a **record**, not
  an input. (Its neighbour `tess-lint` *does* diff against a committed
  baseline; k-lint deliberately does not.) So no staleness in any
  committed CSV can weaken the gate, and `k_report.rs` is the M2-era
  instrument only.

  **What CI now covers, stated precisely** (D17, closed 2026-08-20).
  `k_report.rs` is both **type-checked and run** in the `dev-probe` row
  of `nightly.yml`'s `k-lint` job. A PR only type-checks it, through
  `ci.yml`'s `--all-features` clippy, and only when that pass's scope
  includes `sweep`. The row is a
  persistence-detector: a harness that stops compiling or starts
  panicking stays broken until the next nightly finds it, so what the
  nightly schedule gives up is latency, not coverage. The
  `k-lint` job's *"compile and list every probe-gated test target"* step
  covers the whole workspace — `scripts/gates/probe-suite-census.sh`
  derives the owning crates from the tree and the step builds each
  `--features probe --all-targets` — and
  `scripts/k_probe_sweep.sh` then *executes* this
  harness at all three ε beside the Band 4 corpus and the tour scenes.
  The two are not interchangeable: a type-check cannot see a panic, and
  running one harness says nothing about the suites nothing runs.

  **Which suites CI executes, rostered rather than counted.** The
  executed set is `scripts/gates/probe-suite-census.sh`'s `RUN_FLOOR`,
  and `scripts/k_probe_sweep.sh` is what runs it: two `--ignored` dump
  invocations (`m4_pr8_k_probe::` in `editor-core`, `k_report::` in
  `sweep`) inside the ε loop, and five default-selection runs before it
  (`m4_pr8_k_probe::` and `m5_pr5_corpus_probe::` in `editor-core`,
  `certified_door::` in `geom-core`, `k_report::` and
  `review_chamfer_r1_probes::` in `sweep` — `k_report::` runs no test
  under that selection and is rostered so its row reports the
  complement). Every other censused suite is compiled and not run, and
  each of them says so in its own header — the census gate refuses a
  probe suite that is on neither side, so a new one has to pick.

  **The roster is floored on what RAN, not on what a filter could
  match.** The sweep records the runner's own passed and ignored counts
  per invocation and `--check-executed` reads them back. Reachability
  would be the wrong key: `run_dump` passes `--ignored`, so a filter
  naming a suite of plain `#[test]`s matches the module and executes none
  of it — a floor built on "some filter names it" scores such a suite
  covered while it is inert. **The selection is part of the roster key**
  for the same reason: `--ignored` and the default selection run disjoint
  halves of a suite.

  **And the floor alone is not the whole check.** A floor catches a suite
  that stops running; it cannot catch one that grows a test no rostered
  selection reaches. Every rostered suite is therefore invoked once under
  the default selection, which reports how many `#[ignore]`d tests it
  skipped, and that number must equal what the `--ignored` invocation
  ran. The two selections then cover the suite with nothing left over,
  from the runner's own numbers rather than from a predicate over the
  source.

  **The distinction that was wrong, stated so it is not re-inferred.**
  Earlier prose put `editor-core`'s suites on the executed side because
  the sweep's invocation names that crate with `-p`. **Naming the crate
  is not naming the suite, and naming the suite is not naming the
  selection**: `crates/editor-core/tests/m5_pr5_corpus_probe.rs` was
  selected by no filter at all, and `m4_pr8_k_probe.rs`'s
  `corpus_evaluates_green_at_probe` sat inside a module the sweep DID
  name while carrying no `#[ignore]` — so the one filter that reached its
  module ran the other test in it and never that one. Both run now, as
  preconditions, once and outside the ε loop — **and the reason is
  redundancy, not ε-invariance.** What both actually assert is one-sided
  *greenness* at `Probe`; neither compares a `Probe` result against an
  f64 one, and greenness is tolerance-dependent. `m4_pr8_k_probe`'s
  `run_doc` asserts the same predicate over every corpus document at all
  three ε **in the same sweep invocation** — both halves are
  `k_probe_sweep.sh`, so both ride the nightly `dev-probe` row — so the
  ε sweep of that property is already paid on exactly the runs this one
  is. What running the default selection adds
  is that these bodies execute at all, and the `#[ignore]`d complement
  the floor reconciles.
  It runs at a stated ε (1e-9) rather than at whatever the ambient
  default happens to be.

  The total is deliberately not written here: it is that gate's derived
  tally, recomputed on every building merge. Which half is meant used to
  matter and no longer decides anything: `probe-suite-census.sh`'s
  default mode (the per-crate tally and its `CENSUS_FLOOR`) runs in
  `ci.yml`'s `lint` job, and the `--check-executed` reconciliation
  described just above rides the nightly `dev-probe` row with the sweep
  that feeds it.
  The siting distinction stands on its own merits: an ABSENCE detector
  belongs in an unconditional job.

  **The M2 dump rides beside the gate, not inside it.** The sweep writes
  it to `<outdir>/m2/<prefix><ε>.csv`; `tools/k-lint` is handed the
  merged corpus+tour CSV only. Folding ten M2 shapes into the linted
  distribution would move what the thresholds are argued over, which is
  a K conversation and not a coverage one. So `k_report.rs` remains the
  M2-era instrument, and re-cutting `docs/k-report-data/eps-1e-*.csv` is
  now the same script CI runs rather than a hand-typed invocation.

- Scope: the corpus is all-valid by construction, so refusal-path
  predicates that only fire on invalid input never sample here (dead
  on this corpus: `carrier_circles_internal`, `collinear_overlap`,
  `extrusion_obliquity`) — refusal-path margin statistics await an
  adversarial corpus (D7 / M3).
- Normalization: the K-relevant statistic is `|margin| / band_zero`
  (how many ε the margin clears the coincidence threshold by).
  Flagged classes:
  - **escalation-band landings**: `1 < |m|/ε < K` — the samples K
    actually converts from "definite" to "refuse";
  - **near-band definites**: `K ≤ |m|/ε < 10·K` — definite outcomes
    within a decade of the boundary, the population a larger K would
    start refusing.

## Results

Headline numbers (identical structure at every ε row — the pipeline is
bitwise ε-stable in its decision COUNTS, as the determinism suites
predict):

| ε row | samples | predicates | indeterminate | invalid | in (ε, Kε) | definite within decade of Kε |
|-------|--------:|-----------:|--------------:|--------:|-----------:|-----------------------------:|
| 1e-6  | 13 282  | 63         | 0 | 0 | 0 | 0 |
| 1e-9  | 13 282  | 63         | 0 | 0 | 0 | 0 |
| 1e-12 | 13 282  | 63         | 0 | 0 | 0 | 0 |

Outcome classes: 8 136 `zero` + 5 146 definite per row; 0
indeterminate, 0 invalid. `<unnamed>` samples: 0 (asserted by the
harness — the unification closed the tagging gap).

The margin distribution is sharply **bimodal**:

- **Zero-side** (residual checks — carrier-on-surface, endpoint pins,
  Newell/planar residuals, the `props_*` consistency fits): the
  largest `zero`-classified |margin| across all 8 136 samples is
  **8.9e-16 m** (`carrier_matches_mapped_source`); most are ≤ 2.3e-16.
  That is ≥ 3 decades below even the tightest row's ε = 1e-12.
- **Definite-side**: the smallest definite |margin|/ε at ε = 1e-6 is
  **1e4** (`interval_span_winding`, margin ≈ 1e-2 m·rad — the
  near-full wedge's winding headroom (τ − θ)·r at θ = τ − 0.01; the
  deliberately adversarial shape of the set), with
  `revolve_angle_headroom` at 2e4 and everything else ≥ 1e5. At
  ε = 1e-12 the minimum ratio is 1e10.

Per-predicate tables: 63 predicates spanning every deciding layer
(profile validation, extrude, revolve incl. the two-band machinery,
certification, tier-3 dihedral/residual sweeps, and the new `props_*`
mass-properties classifications + `positive_volume`). Full per-row
CSVs in `docs/k-report-data/eps-{1e-6,1e-9,1e-12}.csv`
(columns: shape, predicate, margin, band_zero, band_escalate,
outcome).

### Counterfactual K (Ev-requested, #41)

Every `MarginSample` records the margin and `band_zero`, so outcome
counts for ANY candidate K are derivable post hoc from the normalized
ratios — no per-K reruns. For candidates K ∈ {3, 10, 30, 100}, over
the samples with |m|/ε > 1 (the population a K converts):

| ε row | would-be escalations (any K in {3,10,30,100}) | definites within a decade above the candidate | min |m|/ε |
|-------|--:|--:|--:|
| 1e-6  | 0 | 0 | 1e4  |
| 1e-9  | 0 | 0 | 1e7  |
| 1e-12 | 0 | 0 | 1e10 |

Even K = 100 converts nothing at ε = 1e-6, and no definite margin sits
within a decade of any candidate's boundary. The decision surface is
completely flat across the candidate range on this corpus.

## Findings

1. **The band is empty in practice.** Across 39 846 decisions ×
   3 ε rows, not one margin landed in (ε, Kε), and no definite margin
   came within a **decade** of Kε. The gap between the noise cluster
   (≤ 1e-15, honest coincidences) and the model cluster (≥ 1e-2·scale,
   honest features) is ~13 decades wide at these shapes' unit scale.
   K = 10 sits comfortably inside that gap at every tested ε.
2. **K's exact value is unexercised.** Any K from ~2 to ~1e3 would
   have produced identical decisions on this corpus. The data
   therefore neither *demands* K = 10 nor argues against it — it
   confirms the sliver-band design statement is cheap at M2's
   construction-only workload (margins are construction-controlled;
   nothing yet *computes* near-coincident geometry).
3. **The stress comes from angle headroom, not residuals.** The
   closest definite approaches are the full-period winding headroom
   `(τ − θ)·r` on near-full partial revolves — a margin the USER
   controls (their θ), not evaluation noise. Even θ = τ − 0.01 clears
   Kε by 3 decades at ε = 1e-6.
4. **What this corpus cannot show** (scoping, per Ev): M2's native
   constructions are a **well-conditioned corpus** — profile-validated
   inputs, sweep-generated geometry, margins the modeler controls.
   The expectation is that the strongest K evidence arrives at **D7
   import-adoption time** (M7 under the 2026-08-03 renumbering;
   foreign geometry with real residuals and
   near-coincidences not of our making), with M3's booleans/SSI
   (computed intersections) the other pressure source. This report's
   claims are scoped to the native-construction corpus accordingly.

## Recommendation (final)

**Keep K = 10 as the default.** The M2 telemetry gives no empirical
pressure to move it in either direction: the band converted zero
decisions at any tested ε — and the counterfactual table shows every
candidate in {3, 10, 30, 100} behaves identically on this corpus — so
the value is currently free, and a free parameter should keep its
ratified, documented default rather than churn. (Per Ev's #41
direction, K is now ε-style per-run configuration —
`Tol::k`, env `CAD_AMBIGUITY_K`, default 10 — so future
corpora can probe alternatives without code changes.)
Retaining a full decade of escalation headroom above ε remains the
right *a-priori* posture for M3, where boolean/SSI margins will be
computed quantities with real conditioning error; revisit with the
same harness once M3's intersection predicates exist (the funnel is
now unified, so M3 predicates join the telemetry for free). If a
future corpus shows definite margins crowding the band from above
while the zero cluster stays at machine noise, the data would then
support *shrinking* ε (or K) rather than growing it — the current gap
is overwhelmingly on the definite side.

## M3 addendum (snapshot, 2026-07-23 — M3 exit sweep, PR 6b)

**Scope: inventory only. This addendum records the M3 predicate crop
and the collection method for its future telemetry run; it does NOT
reopen the K = 10 decision (FINAL above), and no new margin data was
gathered — see "why no per-predicate data" below.**

M3 (splitting, booleans, tier 3′) added **59 predicate names** to the
unified `geom_core::k_stats` funnel — the richest crop yet, and the
first computed-intersection (rather than construction-controlled)
margin sources, exactly the pressure source Finding 4 anticipated:

- **24 `bool_*`** (boolean reduction/classification/join;
  `crates/topo`): `bool_contact_edge`, `bool_contact_edge_span`,
  `bool_contact_vertex`, `bool_dir_parallel`, `bool_dir_same`,
  `bool_ee_collinear`, `bool_faces_parallel`, `bool_germ_line`,
  `bool_join_facing`, `bool_join_nearest`,
  `bool_plane_offset`,
  `bool_plane_orient`, `bool_plane_parallel`,
  `bool_point_in_solid_{advance,denom,infinity,order,plane}`,
  `bool_sector_{arm,coplanar,reflex,straight,within}`,
  `bool_strut_order`.
- **19 `pm_census_*`** (the tier-3′ coincidence census, M3 PR 6a/#75;
  `crates/topo/src/census.rs`): `pm_census_vv_gap`,
  `pm_census_ve_line_gap`, `pm_census_ve_span`,
  `pm_census_vf_residual`, `pm_census_ef_residual`,
  `pm_census_ef_cut_gap`, `pm_census_ef_cut_span`,
  `pm_census_ee_parallel`, `pm_census_ee_gap`,
  `pm_census_ee_line_gap`, `pm_census_ee_span`,
  `pm_census_ee_overlap`, `pm_census_span_order`,
  `pm_census_span_gap`, `pm_census_bound_end`,
  `pm_census_bound_vertex`, `pm_census_confirm_vv`,
  `pm_census_confirm_vf`, plus the `pm_census_containment`
  escalation tag — **since RETIRED**, and the count above is M3's
  crop as it stood rather than a live inventory: that tag decided
  nothing and stood in for a cause the point-in-face door already
  had, so the census carries the door's typed refusal now and the
  name is gone from the tree. The census also drives the existing
  `bool_contact_*` names through `contfp`.
- **10 `split_*`** (split reduction/classification/join):
  `split_bisector_side`, `split_edge_param_interior`,
  `split_join_frame_arm`, `split_section_area` (**since RETIRED**),
  `split_sector_{arm,coplanar,extent,reflex,straight}`,
  `split_vertex_side`.
- **4 `point_in_loop_*`** (trilean containment, `laringmv`/F8 ray
  parity): `point_in_loop_{advance,arm,boundary,side}`.
- **2 `enters_material*`** (the F3 sign-chain primitive;
  `crates/geom-brep/src/enters.rs`): `enters_material`,
  `enters_material_arm`.

24 + 19 + 10 + 4 + 2 = 59, which is the count in the sentence above:
the bullets are the crop, and the arithmetic closing is how a reader
checks that neither has moved.

**Two names in these families were minted AFTER this snapshot and are
therefore NOT in it**, recorded here rather than folded into the
bullets — same rule as the seven orphans below, and for the same
reason: back-filling a dated crop makes it describe something it never
described.

- **`bool_join_chord`** (#719) splits the germ-chord LENGTH gate off
  `bool_join_nearest`, which keeps the nearest-candidate DIFFERENCE.
  The M4 addendum's decade-3 tail reads the split off the committed
  rows ("The `bool_join_nearest` 38 stay under that name", below).
- **`point_in_loop_segment`** (#712) splits the segment-length
  degeneracy gate off `point_in_loop_boundary`, which keeps the
  point-to-segment distance — one name that was deciding two
  questions. The family's samples and margins are unchanged: the
  49 290 `_boundary` samples of the M7 sweep split 24 645 / 24 645.
  So the M5 per-family table below correctly reads
  `point_in_loop_* | 4`, and a post-#712 sweep reads five.

(Inventory method: **superseded 2026-08-20 — see "The inventory
method, restated" below.** The method this addendum was cut with was
`grep -r 'decide("' crates/*/src` diffed against this report's M2 CSV
predicate column, plus the census's `gap_is_zero`/`signed_is_zero`
helper call sites, plus — since #712 — the row-name TABLES. It reaches
one spelling of one funnel entry point in one directory tree, and the
crop above is what it found. The three M2 refusal-path predicates dead
on the M2 corpus — `carrier_circles_internal`, `collinear_overlap`,
`extrusion_obliquity` — are M2-era, not counted here.)

### The inventory method, restated (2026-08-20)

**READ THIS FIRST: the roster is not complete, and was not.** The row
that ordered this restatement (§D's D19) described the roster as
*"complete today by luck of era"*. That premise is wrong, and it is
corrected here rather than worked around. **Seven predicate names that
the `k-lint`-gated corpus actually emits are recorded in neither this
document nor `docs/predicate-dimension-audit.md`, under any reading**
(tabled below). A reader who meets the old premise first and then finds
seven missing names will conclude the restatement is broken; it is the
premise that was.

**And a count of SITES was never the right measure of a NAME roster.**
The old method's blind spot was sized at *"37 sites across 24 files"*.
That figure reproduces exactly — and it understates the hole by more
than a factor of two, because one parameterised site carries many
names: those 37 sites carry **83 of the 233 names** in the committed M7
baseline. Size a name roster's hole in names.

**The rule.** A predicate name is in scope if it reaches the
`geom_core::k_stats` funnel — `decide`, `decide_flagged` or
`decide_invariant` — from anywhere the sweep can execute, **however it
is spelled at the call site**. That is the criterion
`docs/predicate-dimension-audit.md` already states for the same funnel
(*"every `classify`/`require_zero`/`require_extent`/`decide` funnel
call and every raw `sign_within` use"*); this document was using a
narrower one.

**Why the old rule under-reached, measured at `4a007a76`.** Of **349**
funnel call sites under `crates/*/src` (338 `decide`, 8
`decide_flagged`, 3 `decide_invariant`), **311 pass a bare string
literal** and carry **238 distinct names**. The other **37 sites, in 24
files**, do not — and the site count badly understates the consequence,
because one parameterised site carries many names: **83 of the 233
names in the committed M7 baseline have no `decide("<name>"` site
anywhere in the tree.**

Six ways a name escapes the old pattern, all live today:

1. **A different funnel entry — the sharpest instance, because the
   site satisfies the method's own criterion.** `decide("` does not
   match `decide_flagged("` or `decide_invariant("`. **Eleven sites,
   ten of them passing a bare string literal**: by the old rule's own
   description — "a name written as a literal at the funnel site" —
   these are covered, and they are not.
   `volume_backstop{,_operand,_violation}`, `bool_ray_cylinder_disc`,
   `revolve_axis_dir_in_plane`, `revolve_full_vs_partial`,
   `pcurve_cone_chart_nappe`, `bool_point_in_solid_denom`.
2. **A different wrapper spelling.** Names reach the funnel through at
   least `check_residual`, `classify`, `require_zero`, `coincident`,
   `zero`, `gap_is_zero` and `signed_is_zero`. The old method named the
   last two.
3. **A named `const &str` rather than a literal at the site.** Six,
   not the three originally recorded: `sector_shape.rs`'s
   module-private `SECTOR_{ARM,REFLEX,STRAIGHT}`, plus
   the selection's plane distance (since retired with the atom that it
   decided: a selection's decisions are keyed by `editor-core`'s
   `SelectionRead`),
   and the direction-length pair —
   `POSE_UNIT_NORM` (`pose_unit_norm`, a `pub` const in
   `topo/src/query.rs`) and `EVAL_DIRECTION_NORM`
   (`eval_direction_norm`, `editor-core`'s `eval/wire.rs`), which are
   the same shape for the same reason and are described together
   below. The blend's `fillet3_*` names went further: each is an arm
   of `sweep::blend::BlendDecision::predicate`, a match over the
   closed decision type the blend's one funnel (`classify`) takes, so
   no literal or const stands at any decide site.
4. **A name PASSED to the deciding body by its caller** — the pair
   just named, and the reason they are also a separate way of
   escaping the pattern. Since SEAT-DN one function decides
   direction length for the whole workspace
   (`geom_core::decide_unit_direction`: finiteness, then underflow,
   then the sign of the norm, then normalize or refuse) and it takes
   the funnel site
   as a `&'static str` PARAMETER, because the layer that owns a value
   is the layer whose telemetry names its length decision. So
   `decide(` at that site names a variable: `pose_unit_norm` (the
   name `topo` owns) is passed to `geom_core::UnitVec3::new` by
   `editor-core`'s `pose_unit` — the datum arms of `wire_datum` —
   for a datum's normal or axis direction, and `eval_direction_norm`
   by `editor-core`'s `unit()`, in the same file, for the directions
   the evaluation layer owns (a transform's rotation axis, a pattern's
   direction, and the mate solve's re-derivation of both from the
   recipe). Two names, one body — Ev's ratified answer to the
   direction-family question, executed by SEAT-DN. The consequence
   for a name roster is the one this section is about: a scan for
   `decide("<name>"` finds NEITHER of these two live names, and only
   a reader following the parameter does.

   **And this route accepts names nobody registered.** The door is
   `pub` in a `pub mod` and its site is a bare `&'static str`, so any
   crate in the workspace can pass a literal of its own and mint a K
   name that appears in the emitted stream and in no document —
   executed: `decide_unit_direction(v, "rev_probe_site", band)`
   escalates carrying `predicate: Some("rev_probe_site")`. Nothing
   mechanical catches it, because nothing mechanical reads this
   roster at all (see "Maintenance: this roster is a RECORD" below).
   That is this document's standing hole made one route wider, not a
   new one: a third caller of the shared body owes an entry here, by
   hand, exactly as a new `decide("literal")` site does. **And the
   reach of that route is every `geom-core` dependent** — the body
   and the witness live in `geom-core` now, so a crate below `topo`
   (`geom`, `geom-brep`, `sweep`, `profile`) can mint a name this way
   as readily as one above it; it used to be `topo`'s dependents only.
5. **A struct field or a local table.** `ray_walk::ParityRows` (the
   one carrier this document already listed) and its two-row
   `ray_walk::SegmentRows`, `swept.rs`'s
   `CosurfaceNames`, and `transform.rs:129`'s seven-element
   `[(&'static str, T); 7]` array consumed by a loop variable.
6. **The scan root — a scope error in the method, not a missed site.**
   The pattern greps `crates/*/src`, while the corpus the gate is fed
   from is not confined to it: `demos/tour/src/booleans.rs` decided
   `demo_flush_{offset,orient,parallel}` through the same funnel, and
   `k_probe_sweep.sh` recorded them into the very CSV `k-lint` reads. A
   roster method that sweeps one tree and calls itself complete, while
   the gated corpus is fed from two, is wrong by construction — no
   amount of care at the sites it does scan would have found these.
   Those three sites left the tree at SEAT-3, when the demo's hand
   declarer was replaced by the library flush detector, and the demo
   tree today decides nothing at all: the method's scope error is
   unchanged, and it currently has no live instance. That is a fact
   about this tree, not a repair — the next demo-side `decide` is
   invisible to the pattern exactly as these were.

**Both halves have a blind spot, and the union is the roster.** The
code scan misses names not written as a literal at a funnel site (the
83 above). The CSV column — "what the corpus actually emitted" — misses
names the corpus never reaches: **88** of the 238 literal names are
absent from the M7 baseline, `bool_join_chord` among them, and it is
named in the post-snapshot note under the M3 crop above. Neither is a
roster alone. Re-deriving:

```sh
# behavioural half — what a fresh sweep emitted
scripts/k_probe_sweep.sh target/k-fresh
tail -n +2 target/k-fresh/k-eps-1e-9.csv | cut -d, -f2 | sort -u
# code half — every funnel site, all three entries, all roots
grep -rnE '\b(decide|decide_flagged|decide_invariant)\s*\(' \
  crates/*/src demos/*/src
```

The second command is a **starting set, not an answer**: it reports
sites, and a site whose first argument is not a literal has to be read.
That residue is the roster's standing cost, and it is why this is
written down rather than discovered.

**What the restatement catches that the old one did not.** *Measured
against this document AS THE ROW FOUND IT (`ff5ad78e`, before this
section existed) — re-running them against the text below now returns
smaller numbers, because the seven orphans are tabled here.* Of the 83
carried names, **53 appear nowhere in the pre-restatement document**
verbatim, and **17** are not covered even by a `family_*` mention
there. Cross-checked
against `docs/predicate-dimension-audit.md`, which carries
`transform_rigid_*` and `transform_rigid_trans_finite_*` as family rows,
**seven names are recorded in neither document under any reading**:

| name | home | carrier |
|---|---|---|
| `arc_apex_identity` | `profile/src/seg.rs` | `coincident(…)` wrapper |
| `contact_at_shared_vertex` | `profile` | wrapper |
| `side_planes_cosurface` | `sweep/src/swept.rs` | `CosurfaceNames` field |
| `side_cylinders_cosurface` | `sweep/src/swept.rs` | `CosurfaceNames` field |
| `demo_flush_offset` | `demos/tour/src/booleans.rs` | outside the scan root — GONE at SEAT-3 |
| `demo_flush_orient` | `demos/tour/src/booleans.rs` | outside the scan root — GONE at SEAT-3 |
| `demo_flush_parallel` | `demos/tour/src/booleans.rs` | outside the scan root — GONE at SEAT-3 |

They are recorded here rather than folded into the M3 crop above: that
crop is a dated era snapshot of what M3 added, and back-filling it
would make it describe something it never described. The three
`demo_flush_*` rows are annotated rather than deleted for the same
reason: the measurement above was taken at `ff5ad78e` and a row struck
out of it would make the count of seven unreadable. They no longer
name a live site — the demo's hand declarer became a call to the
library flush detector, which decides at the verifier's own
`bool_plane_*` sites — and the K sweep's CSV has carried no
`demo_flush_*` row since.

**That retirement moved a population, not just a name.** Every margin
the tour's flush contacts used to contribute under `demo_flush_*` now
enters the K stream under `bool_plane_parallel` /
`bool_plane_orient` / `bool_plane_offset`, alongside the boolean's
own. Those three rows therefore carry more samples than before, drawn
from the same geometry through a different door — a distribution
change to READ rather than a threshold to restore, and the first
`k-lint` sweep after the merge is what reads it (SEAT-3 had to ask for
one with a `klint=dev-probe` head trailer, which was the spelling while
the row was drawn; every run gates it now).

**Maintenance: this roster is a RECORD, and stays hand-maintained.**
The decision is on what the roster is *for*, and the evidence is that
nothing computes with it:

- No tool opens `docs/K-REPORT.md`. Every reference to it in `*.rs`,
  `*.sh`, `*.py`, `*.toml` and `*.yml` is a prose citation.
- `tools/k-lint` is handed CSV paths and lints rows against constants
  pinned in its own source. No rule of it is keyed by a live name: every
  fresh row answers to the metre rules, so an ε-coupled predicate
  *flags* there. That holds **so long as the tight eps rows run**:
  `tests/review_probes.rs`
  (`new_eps_coupled_predicate_is_silent_at_1e6_loud_at_tight_rows`)
  measures a new ε-coupled family as silent across ~96% of its range at
  the 1e-6 row, so the loudness is the 1e-9 and 1e-12 rows'. Every code-tier run gates
  all three (2026-09-04); a run narrowed to `eps=1e-6` does not, and a
  reader of this sentence at such a run is reading a claim its
  evidence does not cover. (Its neighbour `tess-lint` *does* diff a
  committed baseline; k-lint deliberately does not, and that
  difference is what makes this ruling possible.)
- A gate would have to be fed a machine-readable roster, which is the
  maintenance burden this decision declines; a reporting register would
  commit a second copy of a number the sweep already produces on every
  merge in `target/k-fresh`, one `cut -d, -f2 | sort -u` away.

So: **stated criterion, disclosed residue, no CI row.** What a future
reader is owed instead is above — the rule, the six escape routes, the
two blind spots, and the seven names measured outside both documents.
Adding a name carrier without recording it here still silently drops
its rows from the roster; that is now a disclosed cost rather than an
undetected one.

**Ruling (2026-09-16): `props_quad_last_round` is ε-coupled and stays
OFF rule (4)'s roster.** It is the one name the roster pin's ADDED
direction turned up (`tools/k-lint/tests/predicate_roster.rs`'s
`every_target_len_mint_is_rostered_or_excused`), and it is genuinely
ε-coupled: `props/quad/run.rs`'s budget exit mints
`Margin::of(target_len - last_round_len)` against
`QUAD_TARGET_LEN_FACTOR·ε`, the same spelling the rostered family uses.
The ruling is recorded in `k_lint::EPS_COUPLED_UNRULED` — a name, a
reason, and a list the CLI reads — rather than as a roster omission.

**The ground is that there are no draws, and it is measured.** Rule
(4)'s floor is the P0 of 108 draws of `props_quad_converged`'s
`|m|/ε`, with 8.9% of headroom and no structural lower bound
(`EPS_COUPLED_FLOOR_RATIO`). Putting a name under it that contributed
none of those draws is a distribution ruling made with no
distribution. That is the whole argument; the two paragraphs below say
what the measurement is and what it is not.

*"No draw" is not "swept and found empty", which is what an earlier
reading of this had wrong.* Every committed era predates the mint: the
newest, `m7-eps-*`, was swept 2026-08-07, and the kernel first minted
`props_quad_last_round` on 2026-09-03. No committed row could have
named it, so the absence in those files is not evidence of anything.

*The structural reason, which is what the measurement actually rests
on.* The mint is reached only from the two patch lanes, and only after
round 0 fails to certify — `cylinder_cut_face_rounds` has no budget
exit at all, and in the committed era the shapes that fail to certify
at round 0 are in the lane WITHOUT the mint. So the zero is a property
of which lanes this corpus exercises, not a sample size. The counts
below are the run's scale, not its coverage: the informative numbers
would be faces entering a patch lane and faces failing round 0, and
the sweep reports neither.

With that said, the reading: `scripts/k_probe_sweep.sh` at `89c8766`
(2026-09-16, dev profile, the script's own `feats_for` — the
configuration the M11 addendum names) records **zero
`props_quad_last_round` rows in all three of its legs**, the gated
corpus+demo files (1 263 818 / 1 263 826 / 1 263 838 samples, 277
names), the M2 dump and the E6 driver dump, at every ε row.
`props_quad_converged` recorded 92 / 104 / 116 over the same run.

*What the asymmetry between the two families IS, and what it is not.*
It is **not** that one is bounded and the other is not. Rule (4)'s own
committed population is two-sided: `props_quad_converged` carries 24
negative draws at the 1e-9 row and 48 at 1e-12, reaching
`|m| = 1.83e-4` — about `1.8e8·ε` — and the P0 the floor is cut from
(164.674 at demo/tiltedcut, 1e-9) is itself a negative row. Both
families record a signed headroom with an unbounded refusal side, and
rule (4) is already a lower-tail threshold on `|m|` over one. What
differs is the SAMPLE: `props_quad_converged` is asked once per round
and records the round that stopped, while `props_quad_last_round` is
asked once per FACE and records a lower bound on a round that never
ran. Whether those two lower tails are the same shape is exactly the
question no draw has been taken on.

*What keeps the ruling honest — two rows, and one of them is the gate.*
The claim is "this family has no distribution", so something must red
the day it has one:

1. **The name, in the gate itself.** A row recorded for an
   `EPS_COUPLED_UNRULED` name is a FINDING in `tools/k-lint`, counted
   per file, printed ahead of the flags and failing the run in its own
   voice — one that names this ruling and says explicitly that
   re-deriving `BASELINE_FLOOR_MARGIN` is not the recourse. It rides
   with rules (2) and (3) on the demotable side, so the E6 driver
   row's recorded demotion covers it, and it prints there rather than
   going quiet. **This is the guard that does not depend on a row's
   sign or size**, and the reason it has to exist is below.
2. **The committed era.**
   `the_unruled_eps_coupled_names_have_no_draw_in_the_era_the_floor_is_cut_from`
   reds if the era `EPS_COUPLED_FLOOR_RATIO` is cut from ever carries
   a row of an unruled name. Vacuous today for the dating reason
   above; its point is that the era moves in the same file that
   re-cuts the floor, so that commit has to answer rather than re-cut
   over a population that quietly acquired the excused family.

   Beside them, not as a guard but as a statement of how loud the
   metre rules additionally are:
   `an_unruled_eps_coupled_margins_positive_side_is_loud_under_rule_3_at_the_tight_rows`
   derives from the kernel's own `QUAD_TARGET_LEN_FACTOR` that a
   POSITIVE row's whole range lies below `BASELINE_FLOOR_MARGIN` at
   1e-9 and 1e-12, so every one of those flags under rule (3) there.

**Why (1) is needed and a printed note would not have been.** The
metre rules see nothing on the refusal side: a large negative margin
is decisive and passes both. And a refusal does not surface elsewhere
either — `crates/topo/src/props.rs`'s `sign_walk` says *"A face
that refuses on BUDGET is different — it has an enclosure, and the sum
keeps it — so the refusal rides on the certificate, and whether it is
REPORTED is the caller's decision, taken by `last_word`"*, and
`last_word` is asked exactly when `settle` never accepted. When
`settle` accepts the sign off the enclosure the budget refusal is
never reported and the run is a success, so definite-negative
`props_quad_last_round` readings can accumulate on a wholly green
suite. A note in a green log does not catch that; a gate does.

*(2026-10-26, QUAD measure door unit C, PR 5741: the refusal this
paragraph describes no longer exists. `sign_walk`, `last_word`,
`props_quad_last_round` and `QuadratureBudget` are gone; a face never
refuses for width, and a sign still undecided where no face can refine
is the walk's own refusal, carrying its bracket —
`ValidationError::VolumeSignUnresolved` at check 7,
`MassPropsError::Undecided` at the number doors.)*

*(2026-12-26: the list, its gate and the two rows above are deleted, the
list having been empty since 2026-10-22. The paragraphs on unruled rows
below describe the lint before that.)*

**What a green `k-lint` row does and does not say about this.**
`nightly.yml`'s large-K lint reads exactly three files,
`target/k-fresh/k-eps-<ε>.csv` at 1e-6, 1e-9 and the ε in
`.config/least-eps`, with every rule gating, so a green there is a
claim about the GATED FILES: no unruled row of any kind, and no positive
one that rule (3) would have
caught. It is not a claim about the sweep's other two dumps — the M2
corpus dump is read by nothing, and the E6 driver dump is linted under
`--gate-rule-1-only`, where both a rule-3 flag and an unruled row
print and stay green.

**What would change this ruling** is a corpus whose faces reach a patch
lane and fail to certify at round 0. Building one is not a sweep away:
it means authoring geometry whose round-0 flux width exceeds `1024·ε`
into the Band 4 corpus, which moves the gate's subject matter — a
geometry conversation, of the same kind `scripts/k_probe_sweep.sh`
declines when it keeps the M2 corpus beside the linted CSV rather than
inside it.

**Retirement (2026-10-22): `props_quad_last_round`, and the gate that
kept the ruling above honest.** The quadrature lanes know no target
(`[tolerance.measure]`, `docs/QUAD-MEASURE-SPEC.md` unit A): a lane
stops at its floor or its budget and no lane bounds a round it will
not run, so the budget exit that minted this name is gone and nothing
mints it. The ruling above was `k_lint::EPS_COUPLED_UNRULED`'s one
entry, so the list went with it, together with the CLI's gate on an
unruled name's rows and the three rows that pinned the ruling
(`an_unruled_eps_coupled_row_*` in `tests/cli_contract.rs`,
`the_unruled_eps_coupled_names_have_no_draw_in_the_era_the_floor_is_cut_from`
and `an_unruled_eps_coupled_margins_positive_side_is_loud_under_rule_3_at_the_tight_rows`).
A future ε-coupled name ruled off rule (4) brings that machinery back
with its own reason. `props_quad_converged` stays on the roster: it is
minted now by `topo`'s interim reporting adapter
(`crates/topo/src/props/quad_lane.rs`, `to_target`), which reads the
target the lanes no longer do, and the roster pin reads that source
beside `props/quad/`. Its margin and band are the ones the lanes
minted it with, and a face that meets the target records the same
samples; a face that cannot now records one at every round to its
lane's stop, where the budget exit ended it after round 0.

**Retirement (2026-10-23): `props_quad_converged`, and rule (4)'s
roster with it.** The reporting target is now a resolution
(`[tolerance.measure]`, `docs/QUAD-MEASURE-SPEC.md` unit B): a face's
width is compared with it, and a sizing is not recorded, so `topo`'s
interim adapter and its mint are gone and nothing mints the name.
`k_lint::EPS_COUPLED_PREDICATES` is empty, `predicate_roster`'s
`MINT_SOURCES` reads `props/quad/run.rs` and `props/quad/trimmed.rs`
(it still rules on any mint there whose margin derives from `target_len`), and rule (4) stays
specified for the next family. The committed eras still carry the
family's rows, and the constants above were cut against them as
ε-coupled, so their provenance reads them through
`k_lint::ERA_EPS_COUPLED_PREDICATES` (`lint_sample_under`), not through
the live roster. A fresh sweep records no `props_quad_converged` row:
that is a removed population, not a threshold move. A deciding
measurement now records its own predicate instead, under its call
site's names, every round it is asked.

**The factor goes too (2026-10-26, measure door unit C).** No lane and
no number door reads `QUAD_TARGET_LEN_FACTOR` any more: every caller
states its own resolution, so the constant left `props/quad/`, and
`predicate_roster`'s pin that it is a finite positive literal went with
it. The rule (2) spelling it checks a rostered mint's `target_len`
against, `QUAD_TARGET_LEN_FACTOR * eps`, stays the spelling the next
ε-coupled family is held to.

**Retirement (2026-12-26): the live ε-coupled lists, and the test that
read the kernel's source for them.** `k_lint::EPS_COUPLED_PREDICATES`
and `EPS_COUPLED_UNRULED` were both empty, so they are deleted, with the
CLI's gate on an unruled name's rows and `predicate_roster`'s parser of
mint sites. What rule (4) judges does not change: no live predicate, as
before. It still judges the committed eras' `props_quad_converged` rows,
through `k_lint::ERA_EPS_COUPLED_PREDICATES`, where its floor's
derivation is re-run. The row that no production door states an
ε-derived resolution stays, in `tools/k-lint/tests/stated_resolutions.rs`.
What makes a live margin ε-coupled, and how one should be judged, is
`work/instr/k-lint-eps-coupled-criterion-unwritten`.

**Roster change (BOXES one chart window, 2026-12-23): eleven names
retired.** A sphere or spindle face's cover reads the one chart window
off its boundary's stored rows, which decides nothing at a band. So
`cover_sphere_axis`, `cover_sphere_seam_unit` and `cover_sphere_seam` are
retired, with the reading they fed: `bool_sphere_iso_meridian`,
`bool_sphere_iso_rim`, `bool_sphere_trim_period`,
`bool_sphere_trim_pole_interior`, `bool_sphere_trim_latitude`,
`bool_sphere_trim_antipode`, `bool_sphere_trim_pole_end` and
`bool_wrap_rim`.

**Roster change (ONEDOOR face pair): a pairing is read only behind the
reading that decided the faces parallel.** `geom_brep::classify_material_pairing_as`
retires. Each of its readers reads the fact its own question is about,
so the rows it carried change meaning:

| name | carrier | what moved |
|---|---|---|
| `link_normal` | a named `const` (`LINK_NORMAL`), decided through the link's door | was the two faces' carriers' outward normals at the point, levered by the folded arm; now one sector's outward normal carried the links' reach off the point against the coplanar sector's plane, in metres. Does not pool with its earlier samples |
| `at_rest_quiet_opposed`, `at_rest_quiet_axes_parallel`, `at_rest_quiet_centred` | retired | the quieting rule reads the facing of the pose the `Gap` is read in (`geom_brep::carrier_pose`); their samples end |
| `carrier_pose_planes_parallel`, `carrier_pose_axes_parallel` | `geom_brep::Directions::name` (`POSE_PLANES_PARALLEL`, `POSE_AXES_PARALLEL`) | new: the pose's parallelism of two planes' normals or two axes, the sine levered at the faces' arm. The measure's gap and distance read it, and the quieting rule through the gap; `editor_core`'s `bool_plane_parallel` and `carrier_cyl_axis_parallel` samples end there (the names stay with `topo`'s carrier ladder, a different reading) |
| `carrier_pose_round_side`, `carrier_pose_round_larger`, `carrier_pose_axis_along_plane` | named `const`s in `geom_brep::carrier_pose` | renamed from `gap_round_side`, `gap_round_larger`, `gap_axis_parallel_to_plane`, same margins; they pool with them |
| `carrier_pose_planes_facing` | a named `const` (`POSE_PLANES_FACING`), through `geom_brep::normals_alignment` | new: two parallel planes' outward normals' cosine over the gap's arm, read only where a facing is asked |
| `contact_tangent_opposed`, `tangent_gap_orientation`, `material_wedge_side` | the caller's name, handed to `geom_brep::normals_alignment` | the outward normals' cosine, as before; each name's samples pool. A decided zero now also decides the lever (`gradient_alignment_lever`) |
| `gradient_alignment_lever` | a named `const` (`GRADIENT_ALIGNMENT_LEVER`) | new: the lever a perpendicular verdict stands behind, decided positive only where a cosine read zero |

`census::ee_cross_backed` reads the pair's carrier relation, so the
`dihedral_arm`, `dihedral_wedge` and `material_wedge_side` readings it
took at each edge crossing end there.

**Roster addition (TRIM-3): the chart-boundary outside test.** Six
names, in the crate scan's blind spot #4 — four of them are a
`ray_walk::ParityRows` value, the carrier this document already
lists, and `ParityRows`' own type docs say a new value is a roster
change and belongs here. `topo/src/chart_bound.rs` decides:

| name | carrier |
|---|---|
| `chart_bound_gap` | a bare literal at the `decide` site (the five-axis separating-axis test) |
| `chart_bound_outer_span` | a named `const &str` (escape route 3) at `ChartBound::assembled` |
| `chart_bound_segment` | `ParityRows` field |
| `chart_bound_boundary` | `ParityRows` field |
| `chart_bound_side` | `ParityRows` field |
| `chart_bound_advance` | `ParityRows` field |

Their dimensions and dispositions are `docs/predicate-dimension-audit.md`'s
**F19**. `chart_bound_outer_span` is asked once per description rather
than once per cell, so its population is orders of magnitude smaller
than the other five and should not be read against them. They pool with nothing: a chart-boundary cell margin is its own
population, which is exactly why the shared parity walk takes its row
names from the caller.

**Roster addition (ATREST-9): the arc-aware planar loop walk.** Eleven
names from `topo/src/splitting/containment.rs`'s `point_in_loop`,
the in-face test `point_in_solid`'s planar arm reads a loop with circle
or ellipse arcs through. Four are a new `ray_walk::ParityRows` value
(`ARC_LOOP_ROWS`), the rest bare literals at their `decide` sites:

| name | carrier |
|---|---|
| `point_in_arc_loop_segment` | `ParityRows` field |
| `point_in_arc_loop_boundary` | `ParityRows` field |
| `point_in_arc_loop_side` | `ParityRows` field |
| `point_in_arc_loop_advance` | `ParityRows` field |
| `point_in_arc_loop_arm` | a bare literal passed to `walk_schedule` |
| `point_in_arc_loop_reach` | a bare literal at the `decide` site |
| `point_in_arc_loop_conic_span` | a `ConicRows` field (CONTACT-4; once per arc edge) |
| `point_in_arc_loop_conic_on` | a `ConicRows` field (CONTACT-4) |
| `point_in_arc_loop_conic_window` | an `ArcTrimRows` field (`ARC_LOOP_TRIM`: `arc_trim`'s trim row on a ray's crossing) |
| `point_in_arc_loop_conic_disc` | a bare literal at the `decide` site |
| `point_in_arc_loop_conic_advance` | a bare literal at the `decide` site |

Dimensions and dispositions: `docs/predicate-dimension-audit.md`'s
`point_in_arc_loop_*` rows. They pool with nothing: a loop of lines
still decides under `point_in_loop_*`, so the polygon population is
unchanged by this walk.

**Roster change (ONEREAD): the boolean reads the other operand through
one cone.** The boolean's vertex-vertex rows read each own edge through
one cone of the other operand gathered at the vertex's point
(`topo::link::Cone::gathered`, `boolean::vtxfac::cone_classes`), so the
link's readings take names of the link rather than the census's
(every `census_touch_*` row still read), and its four cone readings are
now sampled by both readers. The boolean's own cone
reader retires with its names: `bool_cone_arc`, `bool_cone_arc_span`,
`bool_cone_within`, `bool_cone_facing`, `bool_cone_apart`,
`bool_cone_pointed` and `bool_corner_one_plane` (`sectors.rs`), and the
layering of partners' cones, `bool_partner_half_plane` and
`bool_partner_glued_side` (`vtxfac.rs`); their samples end there.

| name | carrier | what it is |
|---|---|---|
| `link_plane` | a named `const` (`LINK_PLANE`) | renamed from `census_touch_plane`; pools with it |
| `link_wedge` | a named `const` (`LINK_WEDGE`) | renamed from `census_touch_wedge`; pools with it |
| `link_ahead` | a named `const` (`LINK_AHEAD`) | renamed from `census_touch_ahead`; pools with it |
| `link_arc` | a named `const` (`LINK_ARC`) | renamed from `census_touch_arc`; pools with it |
| `link_piece_reach` | a named `const` (`LINK_PIECE_REACH`) | renamed from `census_touch_piece_reach`; pools with it |
| `link_piece_meet` | a named `const` (`LINK_PIECE_MEET`) | renamed from `census_touch_piece_meet`; pools with it |
| `link_normal` | a named `const` (`LINK_NORMAL`), passed to `geom_brep::classify_material_pairing_as` | renamed from `census_touch_normal`; pools with it |

**Roster change (RESTREAD link reading): the census's touch analysis
reads two links.** The touch analysis no longer certifies a plane or a
complement; it reads each solid's whole link at the touch point and
decides two polygonal cones by one test (`census.rs`, `rest::judge`).
`census_touch_side`, `census_touch_dihedral`, `census_touch_fold` and
`census_touch_span` retire with the star, the edge convexity and the
candidate search; their samples end there. `census_touch_piece_side`,
`census_touch_piece_turn` and `census_touch_piece_front` fold into
`census_touch_wedge` and `census_touch_ahead`, the same quantities now
read with the point drawn in to the ray's own point; they do not pool
with their CONTACT-7 samples. A link reading of a definite sign is
taken twice under its one name (the value, and the value moved by the
links' tie toward zero), so those rows sample at up to twice the rate
of the readings they decide.

| name | carrier | what it is |
|---|---|---|
| `census_touch_plane` | a named `const` (`TOUCH_PLANE`) | new: a point's distance from a link face's plane through the touch point |
| `census_touch_wedge` | a named `const` (`TOUCH_WEDGE`) | new: a point's distance from the plane through a ray from the touch point, normal to its face (also building a face's piece) |
| `census_touch_ahead` | a named `const` (`TOUCH_AHEAD`) | new: a point on a ray's line read along it (also building a face's piece) |
| `census_touch_arc` | a named `const` (`TOUCH_ARC`) | new: a parity arc's ends against the plane normal to their bisector |
| `census_touch_normal` | unchanged name | now two coplanar faces of the two links, not a face against a candidate plane; does not pool with its CONTACT-7 samples |

**Roster change (CONTACT-7): the census's touch analysis decides in
metres.** `topo/src/census.rs`'s touch analysis (the census backstop's
arm 2) used to decide every sign as a levered reading of unit directions.
Every verdict sign now comes through one door, `census::metric`, whose
`Distance` is built only from a point and a plane and is decided through
`Margin::of`. `census_touch_side` and `census_touch_dihedral` therefore
change meaning at CONTACT-7, and do not pool with their CONTACT-1
samples:

| name | carrier | what moved |
|---|---|---|
| `census_touch_side` | a named `const` (`TOUCH_SIDE`) | was a levered direction; now a star piece vertex's distance from a candidate plane |
| `census_touch_dihedral` | a named `const` (`TOUCH_DIHEDRAL`) | was a levered dot at the far face's lever; now the far face's piece vertices' distances from the near face's plane |
| `census_touch_piece_side` | a named `const` (`TOUCH_PIECE_SIDE`) | new: building a face's piece, a point's distance from a line through the touch point |
| `census_touch_piece_turn` | a named `const` (`TOUCH_PIECE_TURN`) | new: building a face's piece, a point on the reference ray's line read along it |
| `census_touch_piece_front` | a named `const` (`TOUCH_PIECE_FRONT`) | new: building a face's piece, an edge's end or crossing read along a probe ray |
| `census_touch_piece_reach` | a named `const` (`TOUCH_PIECE_REACH`) | new: building a face's piece, which edge a probe ray meets first |
| `census_touch_piece_meet` | a named `const` (`TOUCH_PIECE_MEET`) | new: building a face's piece, a gap bound's meeting with its edge read against the edge's ends |
| `census_touch_normal` | a named `const` (`TOUCH_NORMAL`), passed to `geom_brep::classify_material_pairing_as` | new: an On face's normal against a candidate plane's |
| `census_touch_fold` | a named `const` (`TOUCH_FOLD`), passed to `geom_brep::classify_material_pairing_as` | new: an edge's two faces' normals where neither order of its convexity decides (flat or fold) |
| `census_touch_span` | a named `const` (`TOUCH_SPAN`) | unchanged: levered, candidate generation only |

The two `classify_material_pairing_as` rows are `material_wedge_side`'s
construction under their own names, so neither pools with that
population.

**Roster addition (CONTACT-4): an edge's boundary decided as distances.**
`topo/src/splitting/containment.rs`'s `LoopEdge::contact` is the one
boundary reading of a planar loop's edge. A straight edge is read as
its distance to the closed segment (`ray_walk::on_segment`). A conic
is read as its distance from the conic, then its distance to either end
and a chordal-defect sum, neither compressed near an end. A circle is
exact through one lever. An ellipse is bounded on both sides:
- `on` is decided on the lower bound for OFF and the upper bound for
  ON, so one call can mint the row twice;
- `span` reads WOUND past a period on the lower bound `(τ − w)·b` and
  AN ARC only where the upper bound `(τ − w)·a` is not definitely
  negative, so one call can mint the row twice;
- `end` is the exact distance to the end point.

Where the two bounds straddle the whole band, the escalation carries
its own name (`*_straddle`), which never reaches the funnel.

Each caller passes its own names in a `BoundaryRows` value, so the
populations stay apart:

| name | carrier |
|---|---|
| `point_in_arc_loop_conic_end` | `ConicRows` field (`WALK_ROWS`, the carrier walk) |
| `point_in_arc_loop_conic_trim` | `ConicRows` field (`WALK_ROWS`) |
| `bool_contact_arc_span` | `ConicRows` field (`contain`'s `ROWS`, the boundary pre-pass) |
| `bool_contact_arc_straddle` | `ConicRows` field (`ROWS`) |
| `bool_contact_edge_length` | `ParityRows` field (`contain`'s `EDGE_ROWS`) |
| `bool_contact_arc_end_vertex` | a `const` in `contain` (`END_VERTEX`): a conic edge's carrier end against one of its stored vertices, asked only where `q` reads at that end while the vertex pass placed it clear |

Notes on the neighbouring names:
- `EDGE_ROWS` also names `bool_contact_edge` (its `boundary` field). Its
  `side` and `advance` fields are never read by `on_segment`, so they
  are never minted.
- `bool_contact_edge_span` is retired with the span gates it named.
- `point_in_arc_loop_conic_on`, `point_in_arc_loop_conic_span` and
  `bool_contact_arc_span` move into `ConicRows` fields.
- `point_in_arc_loop_conic_window` decides only where a ray crosses an
  arc, as `arc_trim`'s trim row (ATREST-12's distance trim, the one home
  check 9's `ring_outer_arc_{end,trim}` also read).
- `point_in_arc_loop_reach` is a ray's clearance from a spiric
  piece's ball, where anything undecided halves the piece.

Dimensions: `docs/predicate-dimension-audit.md`'s rows of the same
names.

**Roster addition (CLEAVE): the spiric edge's crossing row.** Eleven new
names from `topo/src/splitting/spiric_arc.rs`, the row the carrier walk
crosses a spiric edge by, halving the arc into pieces each held in a
ball from the oval's speed bound. The boundary reading's are
`ArcRows` fields, one set per caller (`containment`'s `WALK_ROWS`,
`contain`'s `ROWS`); the ray's are the walk's own, bare literals:

| name | carrier |
|---|---|
| `point_in_arc_loop_spiric_end` | `ArcRows` field (`WALK_ROWS`): the distance to an end of the arc |
| `point_in_arc_loop_spiric_clear` | `ArcRows` field (`WALK_ROWS`): a piece's ball's clearance from the point |
| `point_in_arc_loop_spiric_on` | `ArcRows` field (`WALK_ROWS`): the distance to a point of the arc |
| `point_in_arc_loop_spiric_leaf` | `ArcRows` field (`WALK_ROWS`): a piece's ball's radius, or a multiple of it, `Zero` or in band ending the halving |
| `bool_contact_spiric_end` | `ArcRows` field (`contain`'s `ROWS`) |
| `bool_contact_spiric_clear` | `ArcRows` field (`ROWS`) |
| `bool_contact_spiric` | `ArcRows` field (`ROWS`): the distance to a point of the arc |
| `bool_contact_spiric_leaf` | `ArcRows` field (`ROWS`) |
| `point_in_arc_loop_spiric_side` | a `const` in `spiric_arc`: a piece end's offset from the ray line |
| `point_in_arc_loop_spiric_turn` | a `const` in `spiric_arc`: `|s(v_b) − s(v_a)| − 2·A·h²`, the piece's monotonicity across the ray line |
| `point_in_arc_loop_spiric_advance` | a `const` in `spiric_arc`: a piece's ball's advance along the ray, less or plus its reach |
| `point_in_arc_loop_reach` | (above) also a spiric piece's ball's clearance from the ray |

**Roster retirement (GERM): the spiric edge's ray rows.** A ray counts a
spiric arc's crossings as a conic arc's, across the ray's square plane
through the co-surface arm and the spiric × plane door
(`containment::arc_crossings`), so `point_in_arc_loop_spiric_side`,
`_turn`, `_advance` and `point_in_arc_loop_reach` are retired; the
boundary reading's four stand. The door's own row is
`spiric_plane_oval_side` (geom-brep's census).

**Roster addition (SPLICE): the spline edge's crossing row.** Eleven
new names from `topo/src/splitting/spline_arc.rs`, the row the carrier
walk crosses a spline edge by, halving the arc into Bézier pieces each
held in its control net. The boundary reading's are `ArcRows` fields,
one set per caller (`containment`'s `WALK_ROWS`, `contain`'s `ROWS`);
the ray's are the walk's own, bare literals:

| name | carrier |
|---|---|
| `point_in_arc_loop_spline_end` | `ArcRows` field (`WALK_ROWS`): the distance to an end of the arc |
| `point_in_arc_loop_spline_clear` | `ArcRows` field (`WALK_ROWS`): a piece's control ball's clearance from the point |
| `point_in_arc_loop_spline_on` | `ArcRows` field (`WALK_ROWS`): the distance to a piece's start point |
| `point_in_arc_loop_spline_leaf` | `ArcRows` field (`WALK_ROWS`): a piece's control ball's radius, or a multiple of it, `Zero` or in band ending the halving |
| `bool_contact_spline_end` | `ArcRows` field (`contain`'s `ROWS`) |
| `bool_contact_spline_clear` | `ArcRows` field (`ROWS`) |
| `bool_contact_spline` | `ArcRows` field (`ROWS`): the distance to a piece's start point |
| `bool_contact_spline_leaf` | `ArcRows` field (`ROWS`) |
| `point_in_arc_loop_spline_side` | a `const` in `spline_arc`: a control point's offset from the ray line |
| `point_in_arc_loop_spline_turn` | a `const` in `spline_arc`: a step of those offsets along the control polygon, its monotonicity across the ray line |
| `point_in_arc_loop_spline_advance` | a `const` in `spline_arc`: a control point's advance along the ray |

**Roster addition (CLEAVE): a trimmed sphere face's region.** Eighteen
names from `topo/src/sphere_region.rs`. Nine are its rays',
which entered without an entry here: bare literals at their `decide`
sites, and a `FirstHarmonicRows` value (`ROOT_ROWS`) for the
first-harmonic root door. Nine are its boundary pre-pass's: a
`ConicRows` value (`BOUNDARY`) it reads each circle arc through on the
arc's own circle, and an `ArcRows` value (`SPLINE`) it reads each
spline arc through piece by piece:

| name | carrier |
|---|---|
| `bool_sphere_region_arm` | a bare literal: a ray direction's share of the tangent plane, at the sphere's radius |
| `bool_sphere_region_span` | a bare literal: a root's parameter against its arc's span ends, at the arc's radius |
| `bool_sphere_region_at` | a bare literal: a crossing's place along the ray, at the sphere's radius |
| `bool_sphere_region_order` | a bare literal: two crossings' places along the ray |
| `bool_sphere_region_cross` | a bare literal: the ray's heading against the face side at the closest crossing |
| `bool_sphere_region_roots_noise` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_sphere_region_roots_coaxial` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_sphere_region_roots_extreme` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_sphere_region_roots_slack` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_sphere_region_arc_span` | `ConicRows` field (`BOUNDARY`): the arc's gap to a whole turn |
| `bool_sphere_region_arc_on` | `ConicRows` field (`BOUNDARY`): the point's distance from the arc's circle; in its band, the arc's own distance decides (its foot against the ends) |
| `bool_sphere_region_arc_end` | `ConicRows` field (`BOUNDARY`): the distance to either end of the arc |
| `bool_sphere_region_arc_trim` | `ConicRows` field (`BOUNDARY`): which side of the ends the point, or its foot, lies |
| `bool_sphere_region_arc_straddle` | `ConicRows` field (`BOUNDARY`): an ellipse's straddle; a circle never mints it, and it never reaches the funnel |
| `bool_sphere_region_spline_end` | `ArcRows` field (`SPLINE`): the distance to either end of a spline arc |
| `bool_sphere_region_spline_clear` | `ArcRows` field (`SPLINE`): a piece's ball's clearance from the point |
| `bool_sphere_region_spline_on` | `ArcRows` field (`SPLINE`): the distance to a point of the arc |
| `bool_sphere_region_spline_leaf` | `ArcRows` field (`SPLINE`): a piece's ball's radius, or a multiple of it |

They pool with nothing: the region is read by the point-in-solid door
at points on a sphere, a population apart from the planar walk's and
the boolean's boundary pre-pass's.

**Roster change (RESTREAD): a torus face's region.** Seventeen names from
`topo/src/torus_region.rs`, which replaces the torus chart
windows: `bool_torus_trim`, `bool_torus_trim_major_period`,
`bool_torus_trim_minor_period`, `bool_torus_chart_affine`,
`bool_torus_chart_box` and `bool_torus_chart_closure` leave the roster,
and `bool_torus_frame_radius` moves into the region. Seven are its paths'
bare literals, four a `FirstHarmonicRows` value (`ROOT_ROWS`), two a
`ConicRows` value (`BOUNDARY`) and four a `ArcRows` value (`SPIRIC`)
for its boundary pre-pass:

| name | carrier |
|---|---|
| `bool_torus_region_component` | a bare literal: which of a plane's two curves a root lies on, in metres (a leg's meridian's `(y − c)·ρ̂`; an oval's `(y − c)·m`; how much nearer it stands to a circle or ellipse edge than to that edge's mirror through the torus's centre); and whether an edge in a leg's plane is on the leg's own circle (a meridian's centre against the leg's `ρ̂`, a parallel's radius less the leg's) |
| `bool_torus_region_span` | a bare literal: a crossing's parameter against its edge's span ends, at the circle's radius or the tube's; where that is in band, the cosine of its angle from the span's middle against the half-span's, at the same lever |
| `bool_torus_region_at` | a bare literal: a crossing's place along its leg from the leg's start, at the leg's radius |
| `bool_torus_region_corner` | a bare literal: a first leg's crossing, or an end of an edge on its circle, against its corner; on a spindle sheet, a meridian's crossing or corner against its apex |
| `bool_torus_region_order` | a bare literal: two crossings' places along the path |
| `bool_torus_region_cross` | a bare literal: the leg's heading against the face side at the closest crossing, at the tube's radius |
| `bool_torus_region_roots_noise` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_torus_region_roots_coaxial` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_torus_region_roots_extreme` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_torus_region_roots_slack` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_torus_region_arc_span` | `ConicRows` field (`BOUNDARY`): a circle edge's gap to a whole turn |
| `bool_torus_region_arc_straddle` | `ConicRows` field (`BOUNDARY`): an ellipse's straddle; a circle never mints it, and it never reaches the funnel |
| `bool_torus_region_spiric_end` | `ArcRows` field (`SPIRIC`): the distance to either end of an oval arc |
| `bool_torus_region_spiric_clear` | `ArcRows` field (`SPIRIC`): a piece's ball's clearance from the point |
| `bool_torus_region_spiric_on` | `ArcRows` field (`SPIRIC`): the distance to a point of the arc |
| `bool_torus_region_spiric_leaf` | `ArcRows` field (`SPIRIC`): a piece's ball's radius, or a multiple of it |

They pool with nothing: the region is read by the point doors at points
on a torus.

**Roster addition (EMBEDWALK): a torus face's spline edges.** Four names
from `topo/src/torus_region.rs`: an `ArcRows` value (`SPLINE`) its
boundary pre-pass reads each spline edge through piece by piece. A
spline edge's crossings of a leg's plane, ends included, are the ring
composite's (`spline_composite_*`). They pool with the torus region's
other names:

| name | carrier |
|---|---|
| `bool_torus_region_spline_end` | `ArcRows` field (`SPLINE`): the distance to either end of a spline arc |
| `bool_torus_region_spline_clear` | `ArcRows` field (`SPLINE`): a piece's ball's clearance from the point |
| `bool_torus_region_spline_on` | `ArcRows` field (`SPLINE`): the distance to a point of the arc |
| `bool_torus_region_spline_leaf` | `ArcRows` field (`SPLINE`): a piece's ball's radius, or a multiple of it |

**Roster addition (INSIDE): a cylinder face's spline edges.** Four
names from `topo/src/ruled_region.rs`: an `ArcRows` value (`SPLINE`) its
boundary pre-pass reads each spline edge of a cylinder face through
piece by piece. A spline edge's crossings of a leg's plane are the ring
composite's (`spline_composite_*`). They pool with the ruled region's
other names:

| name | carrier |
|---|---|
| `bool_ruled_region_spline_end` | `ArcRows` field (`SPLINE`): the distance to either end of a spline arc |
| `bool_ruled_region_spline_clear` | `ArcRows` field (`SPLINE`): a piece's ball's clearance from the point |
| `bool_ruled_region_spline_on` | `ArcRows` field (`SPLINE`): the distance to a point of the arc |
| `bool_ruled_region_spline_leaf` | `ArcRows` field (`SPLINE`): a piece's ball's radius, or a multiple of it |

**Retired (TRIM-2 PR-1's addition): the trim piece's monotonicity.**
`props_trim_piece_monotone` is off the roster. It metered a trim
piece's least control-leg advance along its chord, levered by the
chart's rate, and that span carried the round's lever rather than the
image's, so its population measured how finely the lane cut. The
question is now no decision: the lune pad takes the winding factor its
degree allows, tightened to 1 by a certified sign of the control legs,
as `docs/predicate-dimension-audit.md`'s
`props/quad/trimmed.rs (piece_monotone)` row says.

**They emit nothing on today's corpus, and that is a fact to read, not
a hole.** `chart_boundary` has no shipped caller until the clearance
seam lands, so a `k_probe_sweep.sh` CSV taken at this merge carries no
`chart_bound_*` row — the roster's code half reaches them and its
behavioural half does not, which is the second blind spot this section
names, in its live form. The first sweep after the consumer lands is
what reads their distribution.

**Roster change (FRAME-WITNESS): two tube frame names RETIRE, and the
new frame mint carries the caller's name.** `sweep`'s tube door used to
decide its own frame — `tube_frame_unit` (the axis's and the reference
direction's length against 1, `Margin::levered` on `major + minor`) and
`tube_frame_orthogonal` (their dot product on the same lever). Both are
gone: the door takes a `geom_core::RigidMotion`, whose axes were decided
at whichever mint built it, so the two names are no longer emitted by
anything and drop out of the roster. Neither was ever recorded here —
both were bare literals at their `decide` sites — so this paragraph is
the record of their retirement rather than a deletion from a table.

What replaces them is not a name of the kernel's: `RigidMotion`'s mints
take the funnel site as a PARAMETER, exactly as `decide_unit_direction`
does and for the same reason (the name belongs to the layer that owns
the value). The names that reach the funnel through them today:

| name | carrier | reaches the sweep's corpus? |
|---|---|---|
| `pose_unit_norm` | `topo`'s const, passed by `editor-core`'s `frame_axes` | yes — every authored and face frame |
| `eval_direction_norm` | `editor-core`'s const, passed by `tube_args` | yes — every recipe tube's reference radial |
| `frame_point_at_roll_offset`, `frame_path_start_reference_z`, `frame_path_start_reference_x` | `geom-core`'s ladders, same names | as before, at a slightly SMALLER count — see below |
| `tour_frame_axis` | `demos/tour/src/scalar.rs`, a const the TOUR owns | **yes** — the demo-scenes leg of `scripts/k_probe_sweep.sh` runs the scenes that mint it |
| `fixture_frame_axis` | `crates/sweep/src/test_support.rs`, a const the fixtures own | only if a rostered probe module builds a fixture plane off the world axes; none does today |
| `sketch_plane_frame_norm` | `crates/pncad-py/src/py/doc.rs`, the binding's own | no — the binding is not in the sweep's roster |
| `mate_axes_parallel` | `crates/editor-core/src/mate/coset.rs`'s `parallel`, a name the mate solve already recorded by a bare `decide` | as before — the mate solve is not in the sweep's roster; see the MSOLVE-8 paragraph below |
| `mate_coset_inverse` | `crates/editor-core/src/mate/solve.rs`'s `invert`, the solve's own | no — the mate solve is not in the sweep's roster |
| `mate_frame_offset_axis` | `crates/editor-core/src/mate/solve.rs`'s `compose_offset`: a mate side's axis re-minted from the frame its base and offset compose, once per side whose offset is not the identity — every authored side, which is the part base with one literal step | no — the mate solve is not in the sweep's roster |
| `fixture_mate_axis` | `crates/editor-core/tests/fixture/mod.rs`, a const the mate suites own | no — a test-owned name, as `fixture_frame_axis` |
| `pncad_py_test_normal` | `crates/pncad-py/src/tests.rs`, the bindings' own arm table | no — a test-owned name |
| `bool_germ_plane_normal` | `crates/topo/src/boolean/join.rs`'s const, decided at the germ-plane read | yes — every germ pair with a plane side that a curved-capable boolean joins |
| `unit_direction_arm` | `geom-core`'s const, decided by `UnitVec3::levered` on the arm before the levered length | yes — once beside every `bool_germ_plane_normal` and `props_torus_axis` sample |
| `fixture_split_normal` | `crates/topo/src/test_support_fixtures.rs`'s `split_plane`, a const the fixtures own | no — a test-owned name, as `fixture_frame_axis` |
| `tess_chart_frame` | `crates/mesh/src/planar.rs`'s `CHART_FRAME`, decided by `RigidMotion::gram_schmidt` on a planar face's outer loop: its width (Newell sum over farthest reach), then the far point's residual off the normal | no — the sweep runs no mesh lane (`demos/tour/src/probe.rs`) |

**Roster change (MSOLVE-8, 2026-09-20): one mate-solve name RESPELLED,
one added, two test-owned.** `mate_axes_parallel` was a bare `decide`
on `Margin::levered(‖u × v‖, arm)`; it is now the `UnitVec3::new` mint
of the levered vector `(u × v) · arm`, so the margin it records is that
vector's norm — the same quantity to within two ulps, and the one
decision the non-parallel verdict's line is minted by (a second
decision of the same number at a mint was spelled a rounding apart and
could land in the band where the first did not). A re-baseline of a
decided margin by at most two ulps at every site that decides it, with
no threshold moved; the mate suites at three ε rows are the evidence no
verdict moved on a shipped document. `mate_coset_inverse` is new: the
solve re-mints a direction it transports by a rotation, a length one
within rounding, so its samples sit at `1` and never in the band on a
document the doors build. Neither name reaches `scripts/k_probe_sweep.sh`'s
corpus, because the mate solve is not in it; that gap is the one
`work/instr/frame-mint-funnel-names-outside-every-sweep-corpus.md`
records for the binding, and the two mate names are added to it there.
The two test-owned names follow `fixture_frame_axis`: a const the
suite owns, reaching no corpus by construction. The aim decision
`frame_point_at_aim` is recorded twice per mate by a solve — once per
side — as before; the mate frame's axis is read off the ladder's
witness rather than decided again.

`tour_frame_axis` is a demo minting a roster name for the frames it
computes: the lily's bud, blade and loft sections, and its tube
scenes' spine frames. The tour's axis-aligned sketch planes are written
turns (`RigidMotion::turned`), which decide nothing, so the Klein
bottle's and the lily's exact planes no longer sample it. The tube
scenes' `axis_frame` still decides an exact (axis, reference) pair
under it (`work/scalar/exact-axis-and-reference-frames-still-decide.md`).
The two names the sweep's corpus does
NOT reach — `sketch_plane_frame_norm`, which is production code, and
`fixture_frame_axis` — are filed at
`work/instr/frame-mint-funnel-names-outside-every-sweep-corpus.md`.

**Roster change (TQUERY, 2026-10-02): two names added, one widened.**
`SplitPlane.normal` became a `UnitVec3`
(`work/tquery/split-refuses-cylindrical-feature-box.md`): a non-unit
split normal had reached the plane×cylinder section as direction
cosines. The boolean's germ planes feed the same section lanes from
plane carriers, so their normals are now decided at that read under
`bool_germ_plane_normal` — a `Margin::norm3` of a carrier normal unit
at rest, which decides positive at every committed ε and cannot land
in the band for a carrier the at-rest rule admits. The split fixtures
mint under the test-owned `fixture_split_normal`. The tour's two cut
scenes (`cutaway`, `curvedcut`) mint their normals under
`tour_frame_axis`, so that name gains two samples per tour run.

**Roster change (BOXES `cover-topo-faces`, 2026-11-08): one name retired,
four respelled.** A face's region is topo's face cover (`crates/topo/src/cover.rs`).
Its cylinder arm is the boundary's convex hull, which the axial slab held
already, so `bool_box_cylinder_axis` decides nothing and is retired (and
the cone's `bool_box_cone_axis`, minted and retired in the same change,
never landed). The sphere window's three reads decide in the cover module
and take its prefix: `bool_box_sphere_axis`, `bool_box_sphere_seam_unit`
and `bool_box_sphere_seam` are `cover_sphere_axis`,
`cover_sphere_seam_unit` and `cover_sphere_seam`. The depth gap's foot
placement is the face's nearest-distance reading's,
`census_backstop_depth_foot` → `cover_face_nearest_foot`. The notes below
keep the names they were written under.

**Roster change (TQUERY, 2026-10-02): one name added.** The face
boxes' cylinder slab reads its axis as a unit direction, so
`face_box_rule` decides a cylinder carrier's axis length at the read
under `bool_box_cylinder_axis` — the `bool_germ_plane_normal` case: a
`Margin::norm3` of a carrier axis unit at rest, positive at every
committed ε. It samples once per cylinder face per box built, in both
box lanes.

**Margin change (REACH, 2026-10-02): three names re-levered, one
name added.** `bool_germ_plane_normal`, `bool_box_cylinder_axis` and
`props_torus_axis` decide the length of a carrier's unit-at-rest
direction, a pure number, and read it against the length band through
`Margin::norm3`, so their margins read 1 at every model scale. They
now mint through `UnitVec3::levered`, the norm times an arm the
direction is consumed over: a lower bound on the germ section's reach from the plane's
origin, the cylinder's radius, the anchor meridian's reach from the
torus centre. Each margin is now a length of the model's scale; none
lands near the band for a carrier the at-rest rule admits. The door
decides its arm first, a length, under `unit_direction_arm`, so that
name gains one sample beside each of the three. Each name has a
linearity twin that reds on the bare norm: `ray_wall_margin_twins`'s
plane × cylinder bore pins the first two, `rim_dim_scale_twins` the
third.

**Roster change (CLEAVE, 2026-10-03): three names added.** The public
`topo::point_in_loop` certifies its plane before it walks
(`topo/src/splitting/containment.rs`'s `certify_plane`), each a bare
literal at its `decide` site: `point_in_loop_normal` (`(|n| − 1)`
levered by the loop's reach; since retired, the plane now arriving as a
frame whose axis is unit by type), `point_in_loop_plane` (a vertex, a conic
centre or control point off the plane, or a conic's or spiric's tilt
levered by its reach), and `point_in_loop_query` (the query off the
plane). Each is `Zero` on a well-posed call, so on the shipped callers
they sample zero-centred residues once per call (the plane row once per
vertex and carrier datum). `solid_contain`'s in-face test does
not certify (it reads a face's trim at its own surface plane) and adds
no samples. Dimensions: `docs/predicate-dimension-audit.md`'s rows of
the same names.

**Roster change (CLEAVE, 2026-10-06): one name added.** An edge-edge
site (`recl::resolve_edge_edge`) projects each solid's two flanking
bounds perpendicular to the common line and reads membership off the
projections. `bool_flank_offset` (a bare literal at `recl::flank_rep`)
decides each projection's length times its bound's own reach
(`decide_positive`): the bound's far end's distance off the line, in
metres, four samples per site that reads membership (none at a
declared-`Tangent` flank, which reads none). The common line is
`sector_shape`'s unit direction of an edge chord and is read as it
stands, with no decision of its own. Measured before the change over
the `topo`, `sweep` and `editor-core` suites (29,744 readings at `f64`,
`Interval`, `Dual` and the symbolic scalar): the smallest projection
was 0.148, and the smallest margin through a public door, levered at
the site's shorter sector arm, was 1.6e7 times the band's zero.
Dimensions: `docs/predicate-dimension-audit.md`'s row of the same name.

**Roster change (CARVE, 2026-10-06): one name added.** A sweep's cap
plane (`sweep`'s `cap_plane`, read by `extrude`, `loft_body` and the
partial `revolve`) keeps Newell's plane over the cap's vertices and
arc apexes but orients it by the profile's validated winding: it
decides `cap_plane_orientation`, the cosine between Newell's normal and
the region's (the placed sketch normal, signed by the traversal and the
cap's end), levered by the cap polygon's half-perimeter. It samples
once per cap, two per body, and reads ±(half-perimeter) to within
`O(ε/width)` on every certified cap, so it never lands near the band;
a `Negative` sample is a cap whose inscribed polygon winds against its
region (a large convex arc) and is flipped.

**Roster change (BOXFINISH `sweep-frames`, 2026-11-14): one name
retired, one thinned.** A sweep's cap is its station's frame (`sweep`'s
`cap_plane`: the frame's origin, first axis and normal, signed by the
traversal and the cap's end), so `cap_plane_orientation` decides
nothing and is retired. The sweeps no longer fit a Newell plane to a cap
or a line wall, so `newell_plane_residual` loses every sweep sample;
`geom_brep::newell_plane` is a test fixture's mint now
(`test-support`).

**The three ladder names keep their names and lose a few samples.**
The aiming ladders' roll offset used to be classified by a bare
`decide`, which recorded a sample for every offset it was handed. It
now goes through `UnitVec3::new`, whose two format gates refuse BEFORE
the funnel (that door's own K-consequence paragraph), so an offset
whose length is not finite, or underflowed out of the format, no
longer contributes. Reachable only for a tangent within about 1e-170
of ±ẑ, so the expected effect on any shipped corpus is zero samples;
it is recorded because "unchanged" is true of the names and not quite
of the counts.

**None of this is a threshold move.** A retired name removes samples; a
new one adds them under its own name; no margin's arithmetic changed
anywhere — the tube's frame decides were `Zero`-passing gates, not
comparands anything else reads. The first `k-lint` sweep after the
merge is what reads the new distribution, as the maintenance note above
says for every roster change.

**Roster change (CHORD, 2026-12-13): one name added.** The planar
tessellation lane's chart frame (`mesh`'s `planar::chart_frame`) is
minted by `RigidMotion::gram_schmidt` under `tess_chart_frame`, two
decisions per plane face per run: the outer loop's width (its Newell
sum over its farthest reach from its first point, a length), then the
far point's residual off the normal. Positive on every face wider than
the band; a sliver, a lamina, a chorded-flat loop or a face within the
band of its first point refuses (`TessellateError::OuterLoopEnclosesNoArea`). A memo hit records
neither. Not in the sweep's corpus: the sweep runs no mesh lane. Its
samples are pinned by `crates/mesh/tests/route_rows.rs`'s K streams.

**Why no per-predicate margin data in this snapshot.** The recording
mechanism is the `Probe` scalar: per-predicate CSVs require running a
corpus end-to-end at `T = Probe` with `CAD_K_REPORT_OUT` set, one
process per ε (Methodology above). The only such harness,
`crates/sweep/tests/k_report.rs`, hard-builds the ten M2 sweep shapes
— it does not touch split/boolean/census code paths. The M3 corpora
(`m3_pr*`/`m3_pr6_tier3prime` and the promoted review suites) are
generic over `T` but instantiate only the f64 and Interval lanes; no
Probe instantiation exists. Producing M3 per-predicate data therefore
requires a new Probe-lane harness over the M3 corpus — new
infrastructure, deliberately out of the docs-only exit-sweep scope
(recorded per the PR 6b charter rather than built ad hoc).

**Collection method for the future run** (unchanged mechanics, ready
when a harness exists): instantiate the M3 corpus at `Probe`, run one
process per ε row with `CAD_TOLERANCE_EPS=<ε>
CAD_K_REPORT_OUT=docs/k-report-data/m3-eps-<ε>.csv`, and reuse this
report's normalization (`|m|/band_zero`, the escalation-band /
near-band-definite classes and the counterfactual-K table — no per-K
reruns needed). The natural trigger remains the one Finding 4 named:
refusal-path and near-coincidence statistics want an adversarial
corpus, whose first real instance is D7 import adoption.


## M4 addendum — the Band 4 + demo-scene telemetry run (2026-07-26, M4 PR 8b)

**Scope: the Probe run the M3 addendum specified, now executed** —
the harness gap is closed. This addendum reports the regenerated
distribution and the derivation of the large-K lint's thresholds
(`tools/k-lint`). It does NOT reopen K = 10 (FINAL above); on this
corpus, as on M2's, every candidate K in {3, 10, 30, 100} decides
identically (the band is empty; see the histogram).

- **Harnesses** (new in PR 8b): `m4_pr8_k_probe.rs` evaluates every
  Band 4 corpus document end-to-end at `T = Probe` (editor-core
  gained `ContentBits for Probe`); the demo tour gained scalar-generic
  scene constructors and a `k-probe` binary mode that rebuilds every
  scene at Probe through the SAME constructors the f64 tour runs.
  `scripts/k_probe_sweep.sh` runs both, one process per ε, and merges.
- **Data**: `docs/k-report-data/m4-eps-{1e-6,1e-9,1e-12}.csv.gz` —
  M2's columns exactly, shapes namespaced `corpus/<doc>` /
  `demo/<scene>`. Deviation from M2's convention (REPORTED): the raw
  rows are large — 203 MB at the 1e-6 row, ~162 MB at the tighter
  rows (2,562,157 samples vs M2's 13,282) — so the committed record
  is gzipped; `gzip -dc` reproduces the M2 format byte-for-byte
  row-wise.

| ε row | samples | zero | definite | indet. | invalid | in (ε, Kε) | definite within a decade of Kε |
|-------|--------:|-----:|---------:|-------:|--------:|-----------:|---:|
| each of 1e-6 / 1e-9 / 1e-12 | 2 562 157 | 458 734 | 2 103 423 | 0 | 0 | 0 | 0 |

Counts are identical at all three ε rows (margins are geometry; only
the bands move — the M2 ε-stability observation, reproduced at 193×
the sample count, now including computed-intersection margins: the
M3 `bool_*`/`pm_census_*`/`split_*` crops sample here for the first
time). The first refusal-path samples also land (the tour finale's
bowtie profile, 20 samples/row).

**The distribution stays sharply bimodal.** Normalized decade
histogram of |m|/ε for the DEFINITE population (ε = 1e-6 row; the
other rows are the same histogram shifted by exactly 3/6 decades):

```
decade 3  |          240   (1.7e3 .. 1e4 — composition below)
decade 4  |       47 622
decade 5  |    1 023 036
decade 6  |    1 031 564
decade 7  |           95
decade 39+|          866   (exact tie-break bands: canonical_order_*,
                            split_join_order_*, fillet_leg_fit at
                            band_zero 5e-324 / 1e-100 — order
                            decisions, excluded from the lint's ratio
                            rules)
```

The 240-sample decade-3 tail (the floor's neighborhood): 173
demo/az (bool_point_in_solid_plane 89, bool_join_nearest 38, and the
pm_census gap/residual family), 63 die `witness_at_mid_parameter`
(42 corpus + 21 demo — the same document through both paths), 3
demo/projectbox_cutaway `split_bisector_side`, 1 demo/table. All are
real millimeter-scale feature clearances, not noise.

**The `bool_join_nearest` 38 stay under that name after #719's split**
(which minted `bool_join_chord` for the germ-chord LENGTH gate and left
the name on the nearest-candidate DIFFERENCE). Two independent reads of
the committed M7 rows say so, identically at all three ε rows:

- **Sign.** Three of the 38 are negative
  (`-5.172658143638709e-3` ×1, `-5.88521089089028e-3` ×2), and across
  all of az's sub-1e-1 samples every magnitude appears with both signs
  at bit-identical values (`±5.474101278454191e-2` at 130/15). A chord
  norm cannot be negative; a difference of two of them can.
- **Recording order.** The CSV rows are in decision order, and the two
  sites have distinct signatures: the gate is followed by the facing or
  conic-section decision it guards, the selection is preceded by a
  facing decision. Partitioning M7's 41 745 `bool_join_nearest` samples
  that way is total (no unclassified row) and splits them **28 544
  chord-gate / 13 201 selection**; the gate half is entirely positive
  with `min |m| = 5.000e-2 m` and contributes **nothing** to this
  decade-3 tail and nothing to the zero cluster, while the selection
  half carries all 4 726 exact zeros, all 466 negatives, and all 38 of
  these. The partition rule was checked against ground truth on the
  twin boolean configurations at the post-split head, where the names
  are known: 656 of 656 correct, none ambiguous.

The corollary is that the split is **not** a clean cleave of the pooled
row into the report's two clusters: on the M7 corpus the chord row is
all-positive with a 5 cm floor while the selection row keeps positives,
zeros and negatives together. `docs/k-report-data/`
rule 1 stands — nothing in those files is renamed, and a `bool_join_*`
row there dates to its era.

Zero-side: 447 581 of 458 734 zero-classified margins are EXACTLY 0;
the rest are ≤ 5.33e-15 m (worst: `pm_census_ee_span`, demo/az).
Definite-side floor: **1.689e-3 m** (`pm_census_ee_gap`, demo/az —
a real 1.7 mm feature gap). The gap between the clusters spans ~12
decades and is EMPTY: 0 indeterminate, 0 invalid, nothing within a
decade of any band edge at any ε row.

### The large-K lint (Ev's ask, ruled 2026-07-25; spec D3)

*Historical, left as written. The thresholds and rule set below are the
M4 originals; both were revised on 2026-08-07 — see "M7 addendum: the
large-K lint's floor refresh" at the end of this report for the current
constants (floor 4.0e-5, rule 4, rule 2's cap) and for the CI row's
current posture: it is a **gate**, not the advisory row described
below.*

`tools/k-lint` (workspace-excluded tooling — thresholds are lint
policy, never kernel ε) scans freshly regenerated sweep CSVs and
FLAGS, **advisory-only in this first iteration**:

1. any `indeterminate`/`invalid` outcome (in-band = the kernel
   already refused; the lint makes it visible pre-merge);
2. band proximity within 10^2 at any supported ε row: definite
   |m| < 10²·Kε, or zero-classified |m| > ε/10²;
3. **the baseline floor**: definite |m| < 1.5e-3 (the constant in
   `tools/k-lint/src/lib.rs` with this provenance).

**Percentile choice (reported per spec): P0 — the observed baseline
minimum 1.689e-3, rounded down to 1.5e-3 (~11% of headroom below the
observed floor).**
Candidates from the baseline (1e-6 row, ratio units): P0.01 = 7.8e3,
P0.1 = 3.2e4, P1 = 6.3e4. Any P > 0 permanently flags the baseline's
own bottom tail (already at P0.01, the 240 real az census margins) on
every advisory run — pure noise, no signal, because the 12-decade
empty gap makes the population edge itself the maximally informative
threshold: a NEW margin below the floor sits in the no-man's land
between honest coincidence (≤ 5.3e-15) and honest feature (≥ 1.7e-3).
The committed baseline lints CLEAN at all three ε rows (verified,
2,562,157 × 3 samples, 0 flags), so every advisory line the CI row
ever prints is a real distribution change.

**The litmus (#99, replayed)**: `tools/k-lint/tests/litmus.rs`
resurrects the pre-#100 bracket (via point 1.146) at Probe and
re-measures its `carrier_line_circle` margin from the live
predicates: 2.315e-6 m. The lint fires at EVERY supported ε row —
in-band at 1e-6 (the row where #99 actually panicked), below the
baseline floor at 1e-9 and 1e-12, where the margin was a DEFINITE
outcome invisible to every pre-existing gate. The shipped
fillet-constructed bracket (margin < 1e-15, definite Zero) lints
clean at every row. The lint would have caught #99 before any
escalation band was entered — the motivating claim, demonstrated.

Observed headroom worth watching (honest caveat): the zero-side
proximity rule's closest baseline approach is `pm_census_ee_span`'s
5.3e-15 residual at the 1e-12 row — ratio 5.3e-3 against the 1e-2
threshold, only 1.9× clear. A future scene with ~1e-14 float noise
at model scale will advisory-flag at 1e-12; that is the intended
signal (ε = 1e-12 has thin noise headroom at unit scale), not a
false positive to tune away. (That reading is a tally today and never
fails the row: "Rule 2's zero arm is a tally" at the end of this
report.)

## M5 addendum — the curved-corpus telemetry snapshot (2026-08-03, M5 PR 14)

**Scope: the M5 exit sweep's T5 K-telemetry run, over the corpus and
demo scenes as they stand at main's tip (post-#166). This is the
#89 revisit that M2's Finding 4 named — and the FIRST snapshot in
which the counterfactual-K decision surface is not completely flat.
Its outcome: **#89 is CLOSED and K = 10 is the permanent ratified
default** (Ev, PR #169 comment 5171303851, 2026-08-03), with a
testable re-open trigger. See "Decision" below.**

- **Harnesses**: unchanged — `scripts/k_probe_sweep.sh`
  (`crates/editor-core/tests/m4_pr8_k_probe.rs` over every registered
  Band 4 corpus document + the tour's `k-probe` scene mode), one
  process per ε, merged. No new infrastructure; the M5 curved
  documents joined the corpus registry through their own PRs.
- **Data**: `docs/k-report-data/m5-eps-{1e-6,1e-9,1e-12}.csv.gz`,
  M2's columns exactly. *Reported naming deviation*: the sweep script
  hard-codes the `m4-eps-` output prefix, so the committed M5 baseline
  was renamed on commit; the rows are byte-identical to what the
  script wrote. Retiring the hard-coded prefix is a code change and
  was deliberately not made in this docs-only unit.
- **Reproducibility**: the hosted `k-lint (advisory)` row on main's
  tip (run 30835146557) reports the same sample counts to the unit
  — 1 758 387 / 1 758 411 / 1 758 435 — and the same flags. This
  snapshot is CI truth, not a local artifact.

| ε row | samples | zero | definite | indet. | invalid | in (ε, Kε) | definite within a decade of Kε |
|-------|--------:|-----:|---------:|-------:|--------:|-----------:|---:|
| 1e-6  | 1 758 387 | 420 422 | 1 337 965 | 0 | 0 | 0 | 0 |
| 1e-9  | 1 758 411 | 420 422 | 1 337 989 | 0 | 0 | 0 | 0 |
| 1e-12 | 1 758 435 | 420 422 | 1 338 013 | 0 | 0 | 0 | 0 |

Population split: 269 767 `corpus/<doc>` samples over 13 registered
documents + 1 488 620 `demo/<scene>` samples over 17 scenes.
**208 distinct predicate names** sample (M4: 145) — 63 new names,
0 retired. `<unnamed>`: 0 (harness-asserted). Zero-side: 404 975 of
420 422 zero-classified margins are EXACTLY 0; the worst is
5.329e-15 m (`pm_census_ee_span`, demo/az) — the identical M4 value,
so the noise cluster has not moved.

The total is LOWER than M4's 2 562 157 despite a richer corpus; the
demo tour's scenes were reworked across M5 (dual montage, #165) and
several M4-era scene rebuilds no longer run twice. Sample counts are
not a coverage metric and no claim rides on the direction.

### Finding M5-1: the ε-stability observation is RETIRED

M2 and M4 both reported decision counts *identical at every ε row*.
That is no longer true: 1 758 387 / 1 758 411 / 1 758 435, +24 per
row. The entire difference is one predicate —
`props_quad_converged` on `demo/tiltedcut` — which samples 8 / 32 /
56 times at 1e-6 / 1e-9 / 1e-12.

It is a **convergence-loop stopping test**: adaptive quadrature over
the tilted-cut face refines until its residual clears an ε-derived
target, so a tighter ε buys more refinement rounds and each round
records one more classification. Its margins form a visible ladder
(ε = 1e-12 row, one seed's rungs, m in meters):

```
1.833e-4 → 2.271e-5 → 2.823e-6 → 3.511e-7 → 4.293e-8 → 4.468e-9 → 3.360e-10
```

This is the first predicate in the project whose **margin is
ε-coupled** rather than model-scale. Every other margin in the
corpus is a distance or angle fixed by the geometry, so tightening ε
moves only the band; here it moves the margin too, and the ratio
|m|/ε does NOT grow as 1/ε. The bimodality claim survives — this
family is still definite everywhere — but the claim "the pipeline is
bitwise ε-stable in its decision COUNTS" does not, and should not be
repeated without this exception.

### Finding M5-2: the model-scale floor dropped ~0.5 decade

Definite floors by ε row (excluding the exact tie-break bands at
`band_zero` 5e-324 / 1e-100 — `canonical_order_*`,
`split_join_order_*`, `fillet_leg_fit` — which are order decisions,
not distances):

| predicate | shape | |m| (m) | note |
|---|---|--:|---|
| `bool_ring_run_winding` | demo/projectbox_cutaway | 5.086e-4 | ε-independent; the new model-scale floor |
| `props_rim_side` | corpus/die_pips | 5.760e-4 | the S13 pip rim — a real 0.58 mm feature |
| `props_quad_converged` | demo/tiltedcut | 8.395e-4 (1e-6) / 1.647e-7 (1e-9) / 3.360e-10 (1e-12) | ε-coupled, see M5-1 |
| `pm_census_ee_gap` | demo/az | 1.689e-3 | M4's floor, unchanged |

M4's floor of 1.689e-3 is now the FOURTH-lowest. The two new
ε-independent entries are honest sub-millimetre features (a ring-run
winding headroom and a die pip's rim clearance), not noise: the gap
to the zero cluster (≤ 5.3e-15) is still ~11 decades and still
completely empty.

**Consequence, stated plainly: the large-K lint's baseline floor is
stale.** `BASELINE_FLOOR_MARGIN = 1.5e-3` was the P0 of the M4
distribution. The M5 corpus sits below it, and the hosted advisory
row on main's tip prints **102 flags** (10 at 1e-6, 34 at 1e-9, 58 at
1e-12 — every one of them `props_quad_converged`, `props_rim_side`,
or `bool_ring_run_winding`). The lint is advisory-only by design
(M4 PR 8b D3: "printed, not failing … gate once the baseline is
trusted"), so nothing is red — but its first-iteration posture has
now expired: the threshold no longer distinguishes signal from
baseline. **Re-deriving the floor against this distribution (and
deciding whether the ε-coupled family belongs under a ratio rule
rather than a metre rule) is a code change and is therefore NOT made
here — it is carried as a named M6 pickup** (M6 = the main-path
completions under the 2026-08-03 renumbering).

> **DONE (2026-08-07)** — the pickup is discharged; see "M7 addendum:
> the large-K lint's floor refresh" at the end of this report. The
> floor was re-derived against a fresh sweep at the M7 tip
> (`BASELINE_FLOOR_MARGIN` 1.5e-3 → 4.0e-5, P0 of the ε-INDEPENDENT
> population) and the ε-coupled family got its own ε-relative rule
> (4). Two corrections to the paragraph above, for the record: the
> binding family at the M7 tip is `volume_backstop`, which did not
> exist at M5 — `props_rim_side` and `bool_ring_run_winding` have
> since risen to 2.2000e-2 and 6.5104e-3 and are no longer near the
> bottom; and the uncapped flag count at the M7 tip was 54, not 102,
> all at the 1e-6 row (Finding M7-F1).

### Finding M5-3: what this corpus STILL cannot show — no SSI margins

M2's Finding 4 named computed intersections as the pressure source.
M5 shipped the SSI marcher (#146) with 14 named predicates. **None
of them sample in this snapshot.** Neither do the sphere-class
boolean predicates, the cyl×cyl chord family, the cone family, the
NURBS span meter, or the second-order sector classifiers:

```
ssi_branch_open_end  ssi_closure_return  ssi_closure_tangent
ssi_cs_tangency  ssi_foot_orthogonality  ssi_hull_sup
ssi_hull_sup_chart  ssi_on_locus  ssi_on_locus_foot
ssi_step_progress  ssi_transversality  ssi_transversality_arm
ssi_tube_transversality
bool_sphere_extent_gap  bool_sphere_recut_align
bool_sphere_sphere_gap  bool_sphere_sphere_nested
bool_line_cylinder_clearance
cc_axes_coplanar  cc_axes_parallel  cc_coaxial
cc_declared_radius_equality  cc_parallel_gap  pc_parallel_gap
pn_apex_on_plane  pn_apex_section  pn_axis_normal
nurbs_span_meter  fillet3_chain_arm  fillet3_chain_g1
split_conic_inplane_mid
split_tangent_chord_forward
tangent_sector_order2  tangent_sector_order2_arm
tangent_sector_osculation
extrusion_obliquity   (still dead — M2-era refusal path)
```

The reason is structural and not a harness gap: the curved documents
that ARE registered — `cut_cylinder` (tilted plane × cylinder) and
`boss_union` (cylinder boss ∪ plate) — are exactly the cases M5
gave **exact analytic carriers**, so they resolve through the conic
lane and never enter the marcher. The SSI marcher's own acceptance
geometry lives in its test suites, which instantiate f64 and
Interval, not `Probe`. Reaching it needs either a Band-4 corpus
document whose boolean genuinely requires marching, or a Probe
instantiation of the SSI suites. Both are new work, deliberately out
of this docs-only unit.

So the honest scope line for this snapshot is: **it is the first
with computed TANGENCY and QUADRATURE margins** (`tangent_hull_sup`,
`tangent_normal_parallel`, `tangent_on_surface_1/2`,
`tangent_second_order`, `tangent_tube_margin`, 2 861 samples;
`props_quad_converged`, `props_quad_face_extent`), **and the first
with pcurve-certification margins** (18 `pcurve_*` names, 2 400
samples) **and fillet margins** (12 `fillet*` names, 410 samples —
including `carrier_circles_internal`, dead since M2, which finally
fires). It is **not** the SSI evidence Finding 4 asked for.

Per-family populations (ε = 1e-6 row; the distributions are
ε-invariant except `props_*`, per M5-1):

| family | names | samples |
|---|--:|--:|
| `pm_census_*` | 14 | 555 020 |
| `point_in_loop_*` | 4 | 389 802 |
| `bool_*` | 32 | 359 122 |
| `carrier_*` | 12 | 218 269 |
| M2-era construction (unprefixed) | 50 | 175 217 |
| `witness_*` | 3 | 23 543 |
| `interval_*` | 2 | 14 795 |
| `enters_material*` | 2 | 10 494 |
| `tangent_*` | 6 | 2 861 |
| `split_*` | 22 | 2 778 |
| `props_*` | 21 | 2 415 |
| `pcurve_*` | 18 | 2 400 |
| `canonical_*` | 2 | 1 018 |
| `fillet3_*` | 5 | 348 |
| `pc_*` / `fillet_*` / `ps_*` / `wall_*` / `ellipse_*` | 15 | 305 |
| `ssi_*` | 0 sampled (14 named) | 0 |

### Counterfactual K, re-run on the curved corpus

Derived post hoc from `|m|/band_zero` as before — no per-K reruns.
"Escalations" = definite samples a candidate K would convert to
refusals (`1 < |m|/ε < K`); "near" = definites within one decade
above that candidate's own boundary (`K ≤ |m|/ε < 10K`).

| ε row | K=3 esc / near | K=10 esc / near | K=30 esc / near | K=100 esc / near | min |m|/ε |
|---|--:|--:|--:|--:|--:|
| 1e-6  | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 10 | 508.6 |
| 1e-9  | 0 / 0 | 0 / 0 | 0 / 2 | 0 / 14 | 164.7 |
| 1e-12 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 8  | 336.0 |

**Every candidate still converts exactly zero decisions.** What has
changed is the clearance. The corpus minimum ratio is 164.7 (the
`props_quad_converged` ladder's bottom rung at ε = 1e-9), so:

| candidate K | clearance to the closest definite |
|---|--:|
| 3 | 55× |
| 10 | 16.5× |
| 30 | 5.5× |
| 100 | **1.65×** |

M2 and M4 could say "the decision surface is completely flat across
the candidate range." M5 cannot. K = 100 now has under a factor of
two of headroom against a real, shipped, every-run margin family;
K = 30 has 5.5×; K = 10 retains better than a decade.

### Decision: #89 CLOSED — K = 10 is the permanent ratified default

**Ruled by Ev on PR #169 (comment 5171303851, 2026-08-03):
"closing 89 makes sense."** This supersedes the continuation this
addendum originally recommended; the grounds below are the ones the
recommendation was built on and they support the close directly.

**K = 10 is the permanent ratified default.** Not "held pending
evidence" — decided. Three grounds:

1. **Nothing in three snapshots has ever pressured K in either
   direction.** Zero in-band landings, zero indeterminate, zero
   invalid, at every ε row of M2's, M4's and now M5's corpora — 5.3M
   decisions in this one alone. A free parameter should keep its
   ratified, documented default rather than churn.
2. **The first evidence with any discriminating power argues
   specifically against RAISING it.** The ε-coupled quadrature family
   puts a real, shipped, every-run population at ~1.6e2-8.4e2 × ε,
   which leaves K = 100 only 1.65× of clearance and K = 30 only 5.5×,
   against K = 10's 16.5×. Raising K toward those values would trade
   a currently-empty band for one an ordinary convergence loop enters
   under ordinary refinement — converting an honest definite into a
   refusal for no modelling reason.
3. **Waiting longer would not have improved the decision.** The
   evidence M2's Finding 4 named — computed intersections, then
   foreign geometry — has been "one milestone away" for three
   milestones. It is still absent here (Finding M5-3). Deciding on
   three corpora that agree, with a stated re-open trigger, is
   better than carrying an open question indefinitely against
   evidence that keeps not arriving.

**The re-open trigger, stated so it is testable rather than
aspirational: any corpus that shows IN-BAND LANDINGS** — a margin
classified indeterminate in `(ε, Kε)`, or an escalation the band
converts — reopens K. Not "definite margins that look close": the
counterfactual table already prices closeness, and closeness alone
has never changed a decision. The expected first source of such
landings is the **import corpus** (foreign geometry with real
residuals and near-coincidences not of our making), which under the
2026-08-03 renumbering arrives at **M7 (STEP adoption)**. The
`k-lint` advisory row is the standing detector: its rule 1 flags any
indeterminate or invalid outcome, so a landing surfaces at the next
hosted run without anyone re-reading this report.

Note that the machinery for a future change is already in place and
costs nothing to leave there: K is per-run configuration
(`Tol::k`, env `CAD_AMBIGUITY_K`, default 10), so a
future corpus can probe alternatives without code changes. Closing
#89 ratifies the default; it does not weld the dial.

**Named follow-ups (code, not this unit):**
- **M6 pickup — re-derive the k-lint baseline floor** against the
  M5 distribution, and decide whether `props_quad_converged`'s
  ε-coupled family belongs under a ratio rule rather than the metre
  floor. 102 advisory flags per run is a broken signal-to-noise
  ratio, and the lint's own charter said "gate once the baseline is
  trusted" — it cannot be gated in this state.
- **M6 pickup — an SSI Probe lane**: either a Band-4 corpus document
  whose boolean genuinely requires marching, or a `Probe`
  instantiation of the SSI acceptance suites, so the next K snapshot
  finally carries computed-intersection margins. Sequenced at M6
  under the 2026-08-03 renumbering, because that is where the SSI
  generic-`T` lift and the loft assembly land — the units that put
  marched geometry into a body at rest in the first place.

---

## M7 addendum (2026-08-05): the first in-band landing — fired,
## diagnosed, RETIRED as a dimensional-metering defect

Recorded by the docs-rot unit so this report's record matches what
happened; the section above is left as written.

**The trigger fired.** During M7-2 (FreeCAD foreign-corpus import,
#189), the hosted sweep produced the project's FIRST in-band K
landing: ε = 1e-7, fixture `cone_trunc`, predicate
`props_rim_level_group`, margin 5.590169943747308e-7 = √5/4 × 1e-6
— in Band{1e-7, 1e-6}. Verified bit-exact at review (the A3
attack), reported to Ev on the designated #89 thread with nothing
retuned.

**The diagnosis.** Ev's probe of the margin's DIMENSION broke the
case: the margin was an AREA (m², a two-length product, quadratic
in model scale) where a rim-level comparand should be a LENGTH.
Root cause in `geom-brep/src/props/curved.rs::du_of_rims`: every
rim-level comparand was metered by × arm — correct for the
sphere/torus payloads (sin v / cos v, dimensionless) but WRONG for
cylinder/cone, whose level v is already a length; the × arm(≈1e-3)
factor SHRANK a decisively-separated margin into the band (at
large scale it would inflate instead). The true rim separation on
`cone_trunc` is ~5.6e-4 m ≈ 5590ε.

**The retirement.** Fixed at PR #197 (RimLevel per-kind metering;
the fix corrects real verdict flips in both directions). Post-fix
the landing re-measures at √5/2 mm — length-dimensioned,
scale-linear, decisively OUT of band; the a3 sweep delta is exactly
one line. **K = 10 is unmoved and #89 stays closed** — the record
lives in the #89 thread comments; the follow-on dimensional sweep
is `docs/predicate-dimension-audit.md` (~120 rows, F-findings).

**The caveats this earns, stated for the next landing:**
1. **An in-band landing can be a dimensional-metering bug rather
   than K evidence.** The trigger protocol gains a step: before
   treating a landing as ε-vs-scale or K pressure, check the
   margin's DIMENSION against the predicate's comparand (the
   predicate-dimension audit is the checklist). The detector
   worked — it caught a real bug — but what it caught was not what
   this report forecast.
2. **This report's "without anyone re-reading this report" promise
   half-failed**: the landing surfaced at a non-CI ε row (1e-7,
   between the standard 1e-6/1e-9/1e-12 rows) during a milestone
   sweep, not via the k-lint advisory row; and its interpretation
   required exactly the re-reading the sentence hoped to avoid.
3. The two "M6 pickup" follow-ups above are hereby re-tagged
   **UNOWNED pickups** — M6's executed units (1–4) all merged with
   neither follow-up done, and M6 remains open awaiting Ev's exit
   walk (the k-lint baseline floor is still the stale M4-era 1.5e-3
   with ~102 advisory flags/run; the SSI Probe lane still has no
   owner). The k-lint floor refresh holds a promoted lull-queue
   spot per M6-LOG's status summary (docs/M6-LOG.md).
   **Update 2026-08-07: the k-lint floor-refresh pickup is DONE** (M7
   addendum, below); the SSI Probe lane pickup is still unowned.

---

## M7 addendum (2026-08-07): the large-K lint's floor refresh

**Scope: a fresh `scripts/k_probe_sweep.sh` run at main's M7 tip, the
re-derivation of `BASELINE_FLOOR_MARGIN` against it, and the ruling on
the ε-coupled family that M5-2 banked.** This closes the "UNOWNED
pickup" the M6-era section above names ("the k-lint baseline floor is
still the stale M4-era 1.5e-3 with ~102 advisory flags/run").

- **Harnesses**: unchanged (`crates/editor-core/tests/m4_pr8_k_probe.rs`
  over every registered Band 4 corpus document + the tour's `k-probe`
  scene mode, one process per ε, merged).
- **Data**: `docs/k-report-data/m7-eps-{1e-6,1e-9,1e-12}.csv.gz`, M2's
  columns exactly. **The M5-reported naming deviation is retired**:
  `k_probe_sweep.sh` no longer hard-codes the `m4-eps-` prefix — it
  defaults to the milestone-neutral `k-eps-` (what CI writes into its
  scratch dir) and takes `K_SWEEP_PREFIX` for the committed,
  milestone-stamped baselines. These rows are what the script wrote, no
  rename. The `m4-*` and `m5-*` baselines stay committed: they are the
  durable record.
- **Wall clock** (this box, warm deps, one build slot): 78 s to build
  the probe binaries, 32 s for the whole three-row sweep, ~60 s to lint
  all three rows. Not evidence of anything — a cold run (full rebuild
  after a main merge) is ~8–13 min on the same box.
- **Snapshot semantics, stated precisely.** Like `m4-*` and `m5-*`,
  these rows are a snapshot cut at a stated head, not a moving mirror
  of main. Every number in this addendum was reproduced BYTE-IDENTICALLY
  by a fresh sweep at the head where the baseline was cut. Main has
  since added one predicate — `path_junction_turn` (demo tour paths),
  293 samples/row across 10 demo scenes, every margin |m| ≥ 2.5 m, all
  definite. A fresh sweep at that later main is +293 rows and still
  lints **0 flags at all three ε rows**; the floor, the empty gap, the
  ε-independent population's P0 and the ε-coupled ratio are untouched,
  which is exactly the property a threshold snapshot is supposed to
  have. Re-cutting the baseline on every main merge is neither the M4/M5
  precedent nor useful; re-cut it when the DISTRIBUTION moves.
  **Drift since, in the other direction (2026-08-19).** #661 pooled the
  six `bool_sector_*` / `split_sector_*` names into three
  (`sector_{arm,reflex,straight}`), so a fresh sweep now also DROPS six
  names where until then drift had only added them. The **233** below is
  still the correct count for this committed snapshot, which still
  contains all six; a sweep cut immediately after #661 carried **231**
  — a figure dated to that change, not a current count (see **A
  standing class in this report** below). Margins,
  bands, outcomes and order are untouched — only the `predicate` column,
  and only for those six values. Full treatment: the census note
  (2026-08-19) at the end of this report.

| ε row | samples | zero | definite (ambient) | indet. | invalid | in (ε, Kε) |
|-------|--------:|-----:|---------:|-------:|--------:|-----------:|
| 1e-6  | 1 792 902 | 443 183 | 1 348 473 | 0 | 0 | 0 |
| 1e-9  | 1 792 926 | 443 183 | 1 348 497 | 0 | 0 | 0 |
| 1e-12 | 1 792 950 | 443 183 | 1 348 521 | 0 | 0 | 0 |

284 178 `corpus/<doc>` samples + 1 508 724…772 `demo/<scene>`.
**233 distinct predicate names** (M5: 208, M4: 145). The +24/row ε
ladder is M5-1's `props_quad_converged`, unchanged in kind. Zero side:
418 711 of 443 183 zero classifications are EXACTLY 0; the ambient
worst is 5.3291e-15 m (`pm_census_ee_span`, demo/az) — the identical
M4 and M5 value, so the noise cluster still has not moved.

### The bottom of the distribution, by ε row

Ambient definite minima per predicate (excluding the exact tie-break
bands at `band_zero` 5e-324 / 1e-100, which the lint's ratio rules
never touched):

| predicate | shape | 1e-6 | 1e-9 | 1e-12 | class |
|---|---|--:|--:|--:|---|
| `props_quad_converged` | demo/tiltedcut | 8.3952e-4 | 1.6467e-7 | 3.3595e-10 | **ε-COUPLED** |
| `props_quad_converged` | corpus/loft_prism | 1.0240e-3 | 1.0240e-6 | 1.0240e-9 | **ε-COUPLED** |
| `volume_backstop` | corpus/die_pips, corpus/die_composed | 4.7965e-5 | = | = | ε-independent — **the new floor** |
| `volume_backstop` | demo/projectbox_cutaway | 1.3214e-4 | = | = | ε-independent |
| `volume_backstop` | corpus/die, demo/die | 1.4706e-4 | = | = | ε-independent |
| `volume_backstop` | demo/table | 1.4986e-3 | = | = | ε-independent |
| `pm_census_ee_gap` | demo/az | 1.6893e-3 | = | = | ε-independent (M4's floor) |
| `split_bisector_side` | demo/projectbox_cutaway | 3.6621e-3 | = | = | ε-independent |

Two changes since M5-2 matter. First, **`props_rim_side` (5.760e-4) and
`bool_ring_run_winding` (5.086e-4) — two of the three families in M5's
102-flag count — are no longer near the bottom**: their minima are now
2.2000e-2 and 6.5104e-3. Second, a family M5 did not have appears
underneath everything: **`volume_backstop`**, the boolean engine's
volume invariant, which #200 re-metered as a mean boundary displacement
`ΔV/(A_got + A_bound)` so its telemetry would be a length. Its floor
sample is the composed die's pip cavities — a real 48 µm quantity, 1.5
decades below M4's floor.

**Classification test used**: min |m| per predicate across the three
rows. `props_quad_converged` falls 6.4 decades from 1e-6 to 1e-12.
Every other predicate reproduces its minimum BIT-IDENTICALLY at all
three ε — margins are geometry, only the band moves — **with one
carve-out** (corrected on review; the first draft of this section
claimed there was no intermediate case, and that was wrong):
`props_quad_face_extent`, 12 ambient definite samples per row and 8 of
them differing across rows, has minima 4.0245003e-1 / 4.0256189e-1 /
4.0256210e-1. It is ε-DEPENDENT but not ε-proportional — it is the
CONVERGED quadrature's face extent, so a tighter ε buys more
refinement rounds and the recorded enclosure bound converges toward a
fixed ~0.4025621 m geometric value (total spread 2.8e-4 relative,
shrinking with ε rather than tracking it).

It moves nothing that matters: at 0.40 m it is 4 decades above the
floor, nowhere near the empty gap, and the ε-independent population
count (1 348 461), its P0 (4.7965e-5), and the gap's emptiness are all
identical whether this predicate is counted as ε-independent or set
aside. It also does not belong in rule 4: a margin converging to a
fixed length is a model-scale distance, so the metre rules are the
right ones for it. The honest statement is therefore not "no
intermediate case exists" but "the one intermediate case is
numerically inert, and no threshold in this refresh depends on which
side of the classification it lands."

Within a decade above the ε-independent bottom edge (4.7965e-5 …
4.7965e-4) there is exactly one family, `volume_backstop`. Within a
decade above the ε-coupled bottom edge at 1e-12 (3.3595e-10 …
3.3595e-9) there is exactly one, `props_quad_converged`.

### The new floor, and the percentile choice re-argued

**`BASELINE_FLOOR_MARGIN` = 1.5e-3 → 4.0e-5 m.** P0 of the
ε-INDEPENDENT ambient definite population (1 348 461 samples, the same
count at all three rows): observed minimum 4.7965e-5, rounded down with
16.6% of headroom.

Percentile candidates on the NEW distribution (identical at all three
rows, because the population is ε-independent by construction):

| percentile | value (m) | what it would strand |
|---|--:|---|
| P0 | 4.7965e-5 | nothing — **chosen** |
| P0.001 | 1.4916e-4 | the die / die_pips / die_composed backstop margins |
| P0.01 | 3.8393e-3 | the entire `volume_backstop` family, `pm_census_ee_gap` (M4's own floor), `split_bisector_side` |
| P0.1 | 2.4000e-2 | most of the corpus's millimetre-scale census work |
| P1 | 6.2500e-2 | the sub-centimetre corpus wholesale |

The M4 argument survives the corpus growth unchanged: any P > 0 flags
the baseline's own bottom tail on every advisory run — permanent noise,
no added signal — because the gap between the clusters is still empty.
Measured on this sweep, the ε-independent definite population has
**ZERO samples between the zero cluster's 5.3291e-15 and 4.7965e-5**,
at every ε row: a 10.0-decade no-man's land (M4 had ~12). That empty
gap is what makes the population edge the maximally informative
threshold, and it is why the floor stays P0.

Headroom is wider than M4's ~11% deliberately. M4's floor sample was a
rigid feature gap; `volume_backstop`'s margin is ΔV/(A+A), a smeared
quantity that moves with how fine a model's detail is relative to its
surface area, so it earns a wider skirt.

**The #99 litmus contract holds with room**: the datum is 2.315e-6 m,
1.2 decades below the new floor, so it still flags at every supported ε
row (in-band at 1e-6, `BelowBaselineFloor` at 1e-9 and 1e-12). The
litmus now ASSERTS that relation instead of documenting it —
`margin < BASELINE_FLOOR_MARGIN` is a test line, so no future refresh
can cut the floor under the datum silently.

### Ruling: the ε-coupled family (rule 4)

`props_quad_converged` records `1024·ε − width` — a headroom against an
ε-SCALED convergence target, not a distance. No fixed metre floor can
be clean at 1e-12 and informative at the same time, so it comes out
from under rule (3). **It comes out from under rule (2) as well**, and
that is the part worth arguing rather than assuming: its entire
operating range is `(0, 1024·ε] = (0, 102.4·Kε]` at the ratified
K = 10, so "within 10² of Kε" is its permanent state and carries no
information. Rule (2) applied to this family is a tautology, not a
finding — which is why M5's 102-flag count was dominated by it.

It is not muted. **Rule (4) is rule (2) recalibrated to the family's
own scale**: flag when the headroom falls below
`EPS_COUPLED_FLOOR_RATIO · ε = 1.5e2 · ε = 15·Kε`, the bottom ~15% of
the range. That is a real fragility statement — the stopping round
cleared its target by so little that at the interval scalar the
enclosure could straddle and escalate. The constant is P0 of the
baseline's own |m|/ε population (minimum 164.674 at demo/tiltedcut,
1e-9 row; the other rows sit at 839.524 and 335.953) with 8.9% of
headroom.

Its semantics differ from the metre floor's and the difference is
stated rather than glossed: this is a calibrated proximity rule on a
BOUNDED statistic, not the edge of an empty gap. The quadrature loop
stops at the first round whose width clears the target, widths fall
~8× per round, so the headroom has **no structural lower bound** — a
face whose width lands just under target will trip rule (4). That is
the intended signal.

Membership was an explicit allow-list, never inferred: a new ε-coupled
predicate was not on it, stayed under the metre rules, and flagged loudly.
*(2026-12-26: the live list is deleted, empty. `ERA_EPS_COUPLED_PREDICATES`
holds this one family for the committed eras, and no fresh row answers to
rule (4).)*

### Finding M7-F1: rule (2)'s definite arm degenerates at ε = 1e-6

Not banked, not forecast — it fell out of the fresh data. Rules
(2)-above and (3) are two thresholds on the same quantity, one in band
units (`10²·Kε`), one in metres. Rule (2) says something rule (3) does
not only while `10²·Kε < BASELINE_FLOOR_MARGIN`. At K = 10 that
inequality holds at 1e-9 (1e-6 < 4e-5) and at 1e-12 (1e-9 < 4e-5), and
FAILS at 1e-6, where `10²·Kε = 1e-3 m` is 25× the floor. There rule (2)
is no longer a proximity rule at all: it is a second, uncalibrated
floor sitting above the calibrated one, and it flags exactly the
corpus's known fine-feature population — including the samples the
floor was cut from.

Measured: with rule (2) uncapped, the fresh sweep prints **54 flags at
1e-6 and 0 at 1e-9 / 1e-12**. All 54 are `volume_backstop`, all
ε-independent, all ABOVE the new floor, spanning 4.7965e-5 … 9.5017e-4
on corpus/die (21), demo/die (21), demo/projectbox_cutaway (10),
corpus/die_pips (1), corpus/die_composed (1).

**Treatment**: rule (2)-above is capped at `BASELINE_FLOOR_MARGIN`. This
is a statement about the rule's discriminating power, not a family
exemption — every margin below the floor still answers to BOTH rules,
rule (1) still catches any sample that actually escalates, and the cap
is inert at both rows where rule (2) is the stronger statement. What is
genuinely true at ε = 1e-6 — that this corpus's finest honest features
sit less than a decade above the escalation band, i.e. that 1e-6 is a
loose ε for a sub-millimetre corpus — is a fact about the ε choice, not
about any one sample, so the CLI prints it as one `note:` line on every
file where the cap binds. Nothing is suppressed silently.

This is the definite-side twin of the M4 addendum's zero-side caveat
("ε = 1e-12 has thin noise headroom at unit scale"). Symmetrically:
**ε = 1e-6 has thin FEATURE headroom at millimetre scale**, and the
corpus has now grown fine enough to prove it.

### Acceptance (all rows executed locally at this tip)

| row | result |
|---|---|
| fresh sweep, 3 ε rows, new rules | **0 flags** (1 792 902 / 1 792 926 / 1 792 950 samples) |
| committed `m7-eps-*.csv.gz`, decompressed, 3 ε rows | **0 flags**, same counts |
| fresh sweep at a LATER main (post-`demos/tour` paths) | **0 flags** (1 793 195 / 1 793 219 / 1 793 243) |
| `cd tools/k-lint && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` | green — 8 unit + 2 litmus |
| #99 litmus | fires at every supported ε row (in-band 1e-6; below floor 1e-9, 1e-12) |

### The row is a GATE

**`k-lint (gate)` fails on a finding** (ruled by the project owner, PR
#243). The CI row — `.github/workflows/nightly.yml`'s `k-lint` job — is
red whenever any margin in a fresh sweep
crowds a decision boundary, except through rule 2's zero arm, which is
tallied and printed and fails nothing ("Rule 2's zero arm is a tally",
at the end of this report); harness breakage still fails it in its own
distinct voice, and the two exit codes differ (2 vs 1) so they can
never be confused for one another.

**The failure message is the contract, not the exit code.** A fired
lint is evidence about the MARGIN DISTRIBUTION — the thresholds above
say a region should be empty and a sample landed there — and it is
just as likely to mean the threshold or the baseline is stale as it is
to mean anything about the geometry. Recourse, in order: re-derive the
baseline and thresholds per the snapshot contract this addendum
demonstrates (fresh sweep at a stated head, percentile choice
re-argued, committed rows byte-reproduced — the `EPS_COUPLED_FLOOR_RATIO`
constant is the likeliest to want it, being the minimum of 108 draws
with 8.9% of headroom); or, if re-derivation is not warranted, demote
the row to advisory (`nightly.yml`'s `k-lint` job) with a recorded
justification.
**Changing geometry to get under a lint threshold is the one forbidden
move** — it destroys precisely the evidence the row exists to collect.
The CLI prints this on every failure; the three exit voices are pinned
by `tools/k-lint/tests/cli_contract.rs`.

## Census note (2026-08-19): the sector rungs are ONE population (#652)

Not a sweep and not a threshold change — a **name merge**, recorded here
because the census is the thing it changes.

Six K names became three. `bool_sector_{arm,reflex,straight}` (boolean
lane) and `split_sector_{arm,reflex,straight}` (splitting lane) are, since
#647, literally one implementation of one quantity —
`crates/topo/src/sector_shape.rs`, called from both lanes, with the name
set handed in as a parameter precisely so this decision could be taken
separately. It is taken: **pool them** (Ev, 2026-08-19, issue #652).
They now emit `sector_arm`, `sector_reflex`, `sector_straight`.

**Why, in one line that is not tidiness.** Coverage. Recomputed from
`m7-eps-1e-6.csv.gz`: all 64 `split_sector_reflex` samples are exactly
zero, so the splitting lane's wideness name had **no** corpus coverage of
a definite convex-or-reflex verdict, while `bool_sector_reflex` had 426
(418 positive + 8 negative) of 1880. Pooling gives the rung one
population with those 426 rather than two of which one is degenerate.
The precedent runs both ways and both directions are now on the record:
`docs/archive/M3-LOG.md:264` (PR #55 review MINOR-1) forced two margins
under one name to be **split**; `bool_planar_chord_spec` and `chord_spec`
deliberately **share** `split_arc_window`. This is the first time one
margin under two names was examined.

**Effect on the census count.** The M7 baseline's **233 distinct
predicate names** (`docs/k-report-data/m7-eps-*.csv.gz`, verified 233 at
all three ε rows) becomes **230** for any sweep cut after this change:
six names out, three in, nothing else touched. Main has since also added
`path_junction_turn` (recorded above), so a sweep cut at the tip this
paragraph was written at carried **231** — again a dated figure, not a
current count. No other predicate's name, margin, band or outcome
changes. The M7 addendum's own "233" is left as written — it describes
the committed snapshot, which still says 233 because it still contains
the six old names.

**And SEAT-DV adds one: 232 at a sweep cut immediately after it.**
`pose_unit_norm` is the length decision `editor-core`'s `pose_unit`
passes to `geom_core::UnitVec3::new`, which is where a datum's normal
or axis direction is normalized. It does not REPLACE `eval_direction_norm`, which keeps
the directions the evaluation layer owns (a transform's rotation axis,
a linear pattern's direction) — so this is one name in, none out. The
population it takes is small and it moves rather than grows: the datum
arms of `editor-core`'s `wire_datum` used to emit `eval_direction_norm`
and now emit `pose_unit_norm`. **One triple is emitted under BOTH
names depending on the road**: `mate/solve.rs`'s derived-offset
derivation re-reads a circular pattern's datum-axis node from the
recipe and normalizes that same direction through `eval_direction_norm`
(same arithmetic, same refusal shape, different name in this census).

**And the mate road is not the only place one triple carries two
names.** A revolve's axis is decided twice by design: the
evaluation layer lifts the authored sketch direction for the revolve's
axis output and decides the lifted 3-D vector under `pose_unit_norm`
(`wire/pose.rs`'s `pose_unit(u * dir.x + v * dir.y, …)`), while
`sweep`'s revolve takes the
UNLIFTED sketch pair and decides it again under
`revolve_axis_direction` (`revolve/axis.rs`) — one authored heading,
its `(cos h, sin h)` decided under two names, because the frame's axes
are orthonormal and `|lift(d)| = |d|`. So "one length, two funnel names, split by road" is a
SHAPE in this workspace rather than a one-off, and the ruling below is
about which layer names a decision, not about ever having only one
name for a value.

**Both facts are RATIFIED, and SEAT-DN is where they were answered**
(Ev's ruling (B), 2026-09-05, on the `[ev]` PR that put the options).
The two names stay exactly where they are read, because the layer that
OWNS a value is the layer whose telemetry names its length decision: a
`PoseValue` has no unnormalized spelling, so its normal is the kernel
type's to decide, while a transform axis and a pattern direction are
the evaluation layer's — and collapsing the two names would erase
which layer a decision came from, in the one column this census has to
say it in. So **no row here moves**, the count is unchanged, and the
one triple under two names by road is a property of the roads, not a
defect of either site.

What SEAT-DN did collapse is the BODY: both names are now passed as a
parameter to `geom_core::decide_unit_direction`, the workspace's only
decide/normalize/refuse for a 3-D direction length. The census
consequence is nil (same names, same margins, same order, same
outcomes); the roster consequence is that neither name is a literal at
its `decide` site any more, recorded as escape route 4 in the
inventory method above. The population under each name is unchanged —
`pose_unit_norm` for the datum arms of `wire_datum`,
`eval_direction_norm` for the evaluation layer's own directions and
for the mate solve's re-derivation of both rule kinds from the
recipe.

**The chain of counts in this subsection stops here, at a predicted
232, and is superseded by a MEASUREMENT.** A sweep at `c39a904e`
(2026-09-08) carries **281** names at all three ε rows (61 in, 13 out
against M7's committed 233) — the M11 addendum below reports the roster
and the command that produced it. Each delta recorded above is still an
accurate account of what its own change did; what none of them is any
longer is the current count, and extending the arithmetic a fifth time
would have been the wrong way to find that out.

**A standing class in this report, not one paragraph's problem.** A
census delta gets written as *"a fresh sweep at this tip carries N"*,
and the sentence keeps saying "this tip" long after the tip has moved.
Before this pass, four sites in this one document said 231, 231, 232
and 279 at once, in three different subsections — each true of the head
it was written at, none of them current, and none reached by the
supersession paragraph above, which is scoped to its own subsection.
They now read as dated figures. **Every count in this report is a dated
figure**, including the ones phrased as though they were live: the
figure belongs to the change whose effect it records, and the only
current count is the most recent measurement, in the M11 addendum. A
count phrased as *"today's main"* anywhere in this file is that
defect's next instance, and the repair is to date it rather than to
re-extrapolate it.

**Effect on the emitted stream** (the SECTOR rename above — the SEAT-DV
and SEAT-DN paragraphs between are later additions to this section, and
move nothing in this stream). Margins, order, bands and outcomes are
bit-identical; only the `predicate` column changes, and only for the six
sector names. Reproduced with the probe #647 left for exactly this —
`cargo test -p topo --features probe --test all -- --nocapture
probe_s5_sectors::sector_margin_stream | grep '^K '` on merge base
(`17b077f7`) and tip:

| | merge base | tip |
|---|--:|--:|
| recorded rows | 26 541 | 26 541 |
| rows that are NOT sector rungs | 26 121 | 26 121 — **byte-identical, no rewrite** |
| sector-rung rows | 420 | 420 |
| `bool_sector_arm` / `split_sector_arm` | 56 / 112 | `sector_arm` **168** |
| `bool_sector_reflex` / `split_sector_reflex` | 56 / 112 | `sector_reflex` **168** |
| `bool_sector_straight` / `split_sector_straight` | 56 / 28 | `sector_straight` **84** |

Rewriting only the predicate column of the base stream
(`s/^K (bool|split)_sector_(arm|reflex|straight)\|/K sector_\2|/`) makes
the two files **identical**, SHA-256
`7c0e4ee0efe0a60fb564bed3f049e2f097214c00c9bbd1dff8622065bee71aed`
(the base stream unrewritten is
`b1d84289d2f80db66be434b0c98451938628814b1a901336feec9e272dd8649f`).
Order, margins, bands and outcomes are untouched; the merge is exactly a
substitution on one column. `bool_sector_{coplanar,within}` and
`split_sector_{coplanar,extent}` appear in both streams unchanged, as
they should.

**Disposition of `docs/k-report-data/`: LEFT AS WRITTEN.** The committed
CSVs (`m4-`, `m5-`, `m7-`, and the M2-era `eps-*.csv`) are dated
snapshots of a stated head — "these rows are what the script wrote, no
rename" is already the standing rule for them (M7 addendum), and the
k-lint gate reads a *fresh* sweep, never these files, so nothing breaks
by leaving them. Regenerating them would be worse than useless: it would
destroy the historical record to make it agree with a name. A map of
that directory — the four eras, the two rules that govern it, and which
of the eleven names matching `grep sector` belong to which — now sits
at `docs/k-report-data/README.md`, so a reader who arrives at the CSVs
by grep does not have to reach section nine of this report to date a
row.

**How a future reader knows which era a row belongs to** — the one
sentence this note exists for. The pooled names are **new spellings, not
either lane's old one**, so the predicate column is self-dating: a row
reading `bool_sector_arm` / `split_sector_arm` (etc.) is **pre-#652**
data; a row reading `sector_arm` (etc.) is **post-#652**. No row in any
committed file silently changes meaning, because no committed row is
touched and no name is reused across the boundary.

That is the reason the merge did not simply keep `bool_sector_*`. The
29:1 majority spelling was the cheap choice — three fewer rows to
touch — and two things are wrong with it, in this order.

1. **It would be an actively FALSE name, not merely an uninformative
   one.** After pooling there is one population, so every
   splitting-lane decision would be recorded under a name whose prefix
   asserts `bool_`, on rows that carry nothing else to tell the lanes
   apart. That argument does not depend on a count. *How many* rows it
   would mislabel is a property of the corpus and not of the design,
   and the two numbers in this report differ by an order of magnitude:
   **64 of 1944** sector-arm samples in the M7 sweep (3.3% — the corpus
   is boolean-heavy), but **112 of 168** — two thirds — in the S5
   probe's fixture set, which is deliberately weighted to drive both
   walks. Neither number bounds the next sweep's.
2. **The era ambiguity**: 1880 pre-merge rows per ε would have become
   indistinguishable from post-merge ones. That one bites only a
   **cross-snapshot** comparison, since every committed file is dated by
   filename and cut at a single head, so no one file mixes eras. But
   cross-snapshot comparison is precisely what this report does — M4 →
   M5 → M7 in nearly every table above — so it is not hypothetical
   either.

The **M3 addendum's inventory** (the `bool_*` and `split_*` bullet lists
above) is likewise left as written: it is a dated 2026-07-23 record of the
crop M3 added, and it is accurate about that. Read alongside this note.

**Still forked, and correctly so.** `bool_sector_{coplanar,within}`,
`split_sector_{coplanar,extent}` are the `sector_face` twins and the
face-extent arm — different quantities, still two implementations, the
rest of smell-scan S5. Pooling does not reach them.

## M10 addendum (2026-09-03): the E6 subdivision driver's own K population — a per-rule verdict

M10-6 added a third E10 CI row that sweeps the E6 subdivision driver's
certified midpoints and lints the result (`nightly.yml`'s
`driver K-telemetry lint`, in the `k-lint` job's `dev-probe` row). This
is the K re-examination E6's T6 obligation promised. It is written down here because the runbook above says a
demotion needs a recorded justification, and because the SHAPE of the
verdict is not the one the corpus rows have.

**What the population is.** Not author-chosen nominals. The driver
subdivides a parameter box until every predicate over a leaf is
definite, so its margins are, by construction, the smallest ones at
which each predicate still decides — they pile up *just outside* the
escalation threshold. That is the algorithm working. The corpus rows'
thresholds were calibrated against a distribution with no such
pressure, so applying them unchanged to this population measures the
calibration mismatch rather than any geometry.

**Measured (2026-09-03, this branch, dev profile, `--features probe`).**

| ε | samples | flags |
| --- | --- | --- |
| 1e-6 | 257,025 | 15,768 |
| 1e-9 | 257,025 | 25,112 |
| 1e-12 | 257,025 | 25,112 |

Every flag is rule 2 or rule 3 — a margin that WAS decided, sitting
near a threshold or below a calibrated floor. 216 distinct margins are
involved, with a floor of 1.0083e-5 ≈ Kε on `dihedral_wedge`,
`dihedral_arm`, `interval_span_forward` and
`extrusion_normal_component`. **Rule 1 — `indeterminate` or `invalid`
— fired ZERO times at every ε.**

**The disposition, and why it is not a blanket demotion.** Recourse 2
above (demote with a recorded justification) is taken, but only for
rules 2 and 3. Rule 1 keeps gating, via `k-lint --gate-rule-1-only`.
The reason is that rule 1 is the trigger this document's runbook names:
an in-band or poisoned margin says the run could not decide something
it had to. A row demoted wholesale would have printed such a margin
among tens of thousands of rule-2/3 flags and still gone green — the
demotion would have covered the very finding the row exists to catch.

**The counts are printed, not inferred.** `k-lint` tallies per rule on
every run, gated or not, at each ε row, and the CI step relays those
lines into the job summary. "Zero rule-1 flags" is therefore a reported
number a reader can check, not something read off the absence of a red.

**What would re-open the K question here**: any rule-1 flag in this
population. Changing geometry to move a margin out of the band remains
the forbidden move, exactly as for every other row in this report.

## M10-7 addendum (2026-09-04): the symbolic tier's own column, and the extent lever's non-move

Two changes of M10-7 touch this report: the E12 symbolic identity tier
adds an OUTCOME to the funnel, and E3's extent lever moves the arm two
funnel predicates are metered at. Both are recorded here because the
runbook asks a distribution change to be READ rather than restored.

### The driver population, split

`geom_core::k_stats::SampleOutcome::SymbolicZero` is a fourth outcome
beside `Definite` / `Indeterminate` / `Invalid`. It records a decision
the symbolic tier answered: the margin's expression is identically zero
in the document's parameters, so `Zero` was a theorem and no enclosure
was consulted. **It is never a rule-1 sample, and cannot be**: no margin
was classified against the band at all, so there is nothing in-band to
find. The K question — where do decided margins sit relative to the
thresholds — is asked of the numeric column only, which is what the
column split is for.

**Measured (2026-09-04, M10-7's head, dev profile, `--features
probe,interval`), by `scripts/k_probe_sweep.sh`'s own `E6 driver` leg —
the `m10_3_driver_k_probe_interval::` sweep the M10 addendum above
describes, read out of the CSV it wrote rather than from a hand run:**

| shape | certified leaves | samples |
| --- | --- | --- |
| `driver/slab_narrow` | 1 | 745 |
| `driver/slab_across_zero` | 65 | 48,425 |

| outcome | samples | share |
| --- | --- | --- |
| `symbolic_zero` | 31,812 | 64.7% |
| `positive` | 16,830 | 34.2% |
| `zero` (numeric) | 528 | 1.1% |
| `indeterminate` / `invalid` | **0** | — |

**Identical at ε = 1e-6, 1e-9 and 1e-12** — all three rows of the sweep
wrote the same 49,170 samples with the same split. For the symbolic
column that is what the tier claims (a zero it answers is a theorem, so
no threshold enters); for the numeric column on THIS fixture it says the
margins are far from both thresholds at every ε the sweep draws.

**The population SHRANK against the M10-6 reading (257,025 samples), and
that is the tier working rather than a loss.** The K probe replays one
midpoint per CERTIFIED LEAF, and with the identities discharged the same
box is certified in far fewer, far larger leaves — 65 where M10-6 needed
344. Fewer leaves, fewer replays, fewer samples; the geometry certified
is the same geometry.

**Rule 1 still fires zero times**, so the M10 addendum's disposition —
rule 1 gates, rules 2 and 3 demoted with a recorded justification — is
unchanged, and it is unchanged for the same measured reason rather than
by inheritance.

### The gate that reported this was not able to fail, and for how long

**Read this before quoting any driver-population number from a CI run
between 2026-09-03 and 2026-09-04.** Two defects composed, and between
them the driver K row reported success over a lint that had linted
nothing.

1. **The lint refused every driver file unread.** `SampleOutcome`
   gained `SymbolicZero`, serialized `symbolic_zero`;
   `tools/k-lint`'s accepted-token list did not learn it; and an unknown
   token is HARNESS BREAKAGE by design, so `lint_csv` returned `Err` at
   the first sample row of the first file. On run 33828394312 the step
   log is one line — `malformed sweep row (harness breakage): …
   symbolic_zero` — with no per-file line and no TOTAL.
2. **The step could not fail.** Its status capture read `PIPESTATUS[0]`
   on the line AFTER `status=$?`, and that assignment had already
   rewritten `PIPESTATUS`; `status` was 0 whatever the lint said, so both
   non-zero arms of its `case` were unreachable.

**How long: since the row was born.** The step landed in M10-6's own PR
(#1685) at `eab6e3acc` WITHOUT a pipe, where its plain `|| status=$?`
was exact; `eeb28648b`, eight commits later in the same PR, added the
`| tee` and the broken capture. So the row reached `main` already
disarmed, and **no run on `main` or on any branch has ever been able to
red it** — not on findings (exit 2, which IS the E6 re-open trigger) and
not on harness breakage.

What that costs this document, stated exactly:

- The M10 addendum's "rule 1 gates" was a claim about a gate that could
  not fire. Its *numbers* were read from the sweep's CSV and stand; its
  *gating* claim was vacuous for the whole of its life so far.
- The table above is measured from the CSV `scripts/k_probe_sweep.sh`
  writes, not from the lint's verdict, so it is unaffected. What is now
  also true, and was not before, is that the lint READS those rows: the
  hosted step prints a per-file line and a TOTAL with a
  `symbolic_zero` column beside the classified count.

Both defects are fixed in M10-7's PR (1725): k-lint learns the token and
counts it in its own column, the outcome vocabulary gets one home on
`SampleOutcome::token()` with a k-lint test pinning the two across the
workspace boundary, and the lint's workflow step captures `PIPESTATUS`
on the pipeline line.

The largest symbolic columns are `carrier_matches_mapped_source`,
`carrier_on_surface_1` and `carrier_on_surface_2` (7,128 each),
`segment_straightness` (1,650), and the two the M10-3 unit pinned,
`carrier_endpoint_start`/`_end` (1,584 each), beside
`newell_plane_residual` (1,584) and `witness_at_mid_parameter` (1,377).

### The extent lever: the population did NOT move, and that is measured

E3's amendment changes the arm `eval::measure` meters
`bool_plane_parallel` and `carrier_cyl_axis_parallel` at, from
`max(separation, 1 m)` to an upper bound on the operands' extent. The
margin is `‖n̂_a × n̂_b‖ · L`, LINEAR in the arm, so any sample through
that door scales by exactly `L_new / 1 m` — for a sub-metre part, a move
DOWN by that factor, floor and all.

Measured on the M2 corpus sweep at ε = 1e-9 (`m4_pr8_k_probe::`), the
population this could move is:

- `bool_plane_parallel` — 4,288 samples, every one of them through the
  boolean verifier's and the flush detector's OWN arms
  (`topo::boolean::carrier_eq`, `topo::chart_region`), which this unit
  did not touch. No corpus document carries a plane-pair `distance` or
  `gap` measure, so none of these come through the changed door.
- `carrier_cyl_axis_parallel` — 3 samples, all from
  `corpus/measured_web`, which is the only corpus document that measures
  through the changed door. All three have margin **exactly `0e0`**: the
  two hole axes are exactly parallel, so the cross product is exactly
  zero and the arm multiplies zero.

So the linted distribution is unchanged, and the reason is the fixtures
rather than the change: nothing in either population exercises the
changed arm at a nonzero tilt. What DOES exercise it is
`editor-core/tests/m10_7_lever.rs`, whose rows are behavioural (a number
or a typed refusal) rather than margins, and which is where the move
would be seen if a fixture ever produced one. A future document that
measures a distance across a tilted plane pair will land here scaled by
`L_new / 1 m`, and this paragraph is the record of what that scaling is.

## M10-8 addendum (2026-09-05): the `sign_gated` outcome, the constant fold that ships, and a mis-charged K population

M10-8 built the arc-family atom algebra behind the `SymRules` dial,
measured it per mechanism on four documents, shipped the one mechanism
that moved a ceiling, and — by scoping the recorder's predicate name —
found a shipped decide path whose samples had been charged to the
wrong predicate since the funnel was built. All three touch this
report.

### The `sign_gated` outcome

`geom_core::k_stats::SampleOutcome::SignGated` (serialized `sign_gated`)
joins `SymbolicZero`: it records a decision the symbolic tier answered
through a clause-3 fold — rule C, `sqrt(X) = R` where `X = R²` as forms
and `R`'s sign is certified over the leaf box (`geom_core::sym::signed`,
the one value the tier reads, as the parameter's `f64` bracket through
the ring) — a theorem CONDITIONAL on that read. Rule C is BUILT and
unit-pinned (the positive fold, the negated root, the straddling and
unbracketed refusals), and **does not ship**: it folds on none of the
plate, the bracket, the annulus or the pad at the shipped coefficient
bound, moves no ceiling at any bound, and costs 2× per leaf for the
early walk it rides. So `sign_gated` reads **0** in every driver CSV,
and the reason is measured rather than "unbuilt". Like `symbolic_zero`
it is NEVER a rule sample: no margin is classified against the band.
`k-lint` learns the token in its own column (`Scan::sign_gated`), the
vocabulary keeps its one home on `SampleOutcome::token()`/`ALL` with
the cross-workspace pin (`k-lint`'s `tests/outcome_vocabulary.rs`), and
the per-file and TOTAL lines print `symbolic_zero` and `sign_gated`
side by side.

### What ships, and what it does to the K population

The constant fold **A0** (`geom_core::SymRules::shipped`): `sqrt(c)`
and `abs(c)` of a constant form fold to the exact rational, in a second
walk ALONGSIDE the plain form (M10-7's, asked first and never
re-labelled), over a coefficient ring widened from `i128` to arbitrary
precision under a 256-bit bound (`geom_core::sym::COEFF_BITS`, an
`i128` inline and a heap integer only past it). It moves R2's filleted
bracket's whole-certifying box from `3.7e1 · ε` to `3.9e2 · ε` (10.4×)
and R1's annulus from `2.0e1 · ε` to `7.8e2 · ε` (39×), certifies
M10-4's stepped shaft's real ±0.1 study whole, and leaves the two-hole
plate at `7.81e2 · ε` — at about 1.8× M10-7's cost per leaf where the
plain form does not answer (plate 0.35 → 0.54 s, bracket 1.47 →
2.75 s). More `symbolic_zero` samples, fewer classified ones, no new
rule sample: the population moves in the direction the tier exists to
move it.

### The driver population, with an arc fixture

`m10_3_driver_k_probe_interval` gains `two_hole_plate_narrow` — the
tour's plate scaled to `1e3 · ε` of its real study, just above its
whole-certifying ceiling (`7.81e2 · ε` at every ε row: the ceiling is
the numeric channel's and scales with the band), so the driver splits
once and certifies two leaves whose certified-midpoint replays carry
the arc family. The scale is ε-relative like the slabs': as the
constant `1e-6` it was 1280× the ceiling at ε = 1e-12 and the fixture
certified nothing on that row (hosted run 33950882617). Measured at
ε = 1e-6, 1e-9 and 1e-12 alike under M10-7's tier, the plate
certifies 2 leaves and contributes 2,826 samples; each CSV lints clean
(rule 1 = 0). The slabs contribute `symbolic_zero` too (their
straight-walled identities discharge through the plain form); what
only this fixture contributes is the arc family's. The final head's
numbers, per ε row, are quoted from the hosted log in the PR body.

### A mis-charged K population, found and named (ledger F18)

`k_stats::classify` sets the recorder's predicate name in a
thread-local and, until M10-8, never reset it — so a decision taken
OUTSIDE any named `classify` was recorded under whichever predicate had
classified last. M10-8 scoped the name (restored on the way out) for
its shape-report instrument, and the M4 corpus sweep's `<unnamed>`
guard went red at once: **1,054 samples at ε = 1e-6** had been
recorded with no name of their own. Their one source:
`editor_core::expr::refuse_non_finite`, the evaluator's door-2
finiteness check (`value · 0` against the band `(1e-100, 1e-50)`),
which called `sign_within` directly. Every one of those samples is a
`Definite(Zero)` at margin 0 and never a rule sample, so no K claim in
this report moves; what moves is the per-predicate attribution of
1,054 rows that used to inflate whichever predicate preceded them. The
site now goes through the recorder's named evaluator door
(`k_stats::check_unlogged`) under its own name, `expr_non_finite`,
with ledger row **F18** (`docs/predicate-dimension-audit.md`:
`value · 0` carries `value`'s dimension, so no `Margin` door fits), and
the guard is green by naming — it was never relaxed. The door is
UNLOGGED on purpose, and that is a second finding: routed through
`classify` the check entered the verdict log, whose rows the drive
compares between the f64 witness and each leaf, and the two lanes do
not evaluate the same number of expressions — every M10-6
min-clearance box refused on the vector mismatch with no geometry
changed. The verdict log is the certification predicates'; an
evaluator check's refusal reaches the consumer as
`EvalError::NonFiniteResult` already.

### The rest of the algebra, measured and filed off

Rules A/B over the top residual add no discharge on any document once
A0 has run; per node (`SymRules::early_ab`) they reach the plate's
nested `sqrt(…)²` at minutes per replay (138 s for the plate's
nominal). Both stay dial-selectable and off; the census's rule column
(`work/sym/symbolic-tier-census.md`) records which mechanism
discharges each row.

## M10-9 addendum (2026-09-06): the `registered` outcome — a constructor's axiom, counted apart

M10-9 opened ERROR-DESIGN E12's reserve — **discharge by provenance** —
as a session-level door in `geom_core::sym`
(`Sym::register_equal`): a constructor states an identity it
GUARANTEES, the lane scalar witnesses it, and a third normal-form walk
consults the record. One CONSTRUCTOR ships — the swept arc carrier's builder — with the
two same-object identities it guarantees: the rim `‖q_from − c‖ = r`
(`sweep::swept::register_rim_identity`) and the span
`carrier.eval(param_end) = q_to`, componentwise
(`register_span_identity`), each with its proof in its doc comment and
its own planted lie pinned typed.

### The `registered` outcome

`geom_core::k_stats::SampleOutcome::Registered` (serialized
`registered`) joins `SymbolicZero` and `SignGated` as the K
vocabulary's **eighth** token, through the same one home
(`SampleOutcome::ALL` / `token()`, the cross-workspace pin in
`k-lint`'s `tests/outcome_vocabulary.rs`, and `k-lint`'s own column
`Scan::registered` with its per-file and TOTAL lines).

It is its own column and not a third name for `symbolic_zero`, because
the claim differs in kind. A symbolic `Zero` is a THEOREM: exact
rational arithmetic from the parameter symbols down, nothing read. A
registered `Zero` is an AXIOM about the construction — it rests
additionally on the registrant's own argument, which is why the
registrant carries that argument in its doc comment and why the door
refuses a registration the lane scalar's value channel contradicts
(`SymRegistration::Contradicted`, typed). Like both of the others it is
NEVER a rule sample: the margin was never classified against the band,
so rule 1 cannot fire on it and rules 2 and 3 have no threshold
comparison to make.

**The attribution is NECESSITY, not contact.** A decision counts
`registered` only where the plain form and the early form have both
declined and the same walk with the registry applied answers, so
`symbolic_zero` and `sign_gated` are M10-8's on every document, to the
decision (plate 723, R2 bracket 790, R1 annulus 248, R2 pad 368 at
their nominals, door open or shut). The door moves decisions out of
`numeric` and out of nothing else.

### What it moved in the population

At each document's nominal the two registrants discharge BOTH
endpoint pinnings: `carrier_endpoint_start` 16/16 on the plate, 16/16
on R1's annulus, 20 of 22 on R2's bracket and 24 of 32 on R2's pad;
`carrier_endpoint_end` 16/16, 16/16, 20/20 and 24 of 28 — plus part of
`carrier_matches_mapped_source` (8, 8, 8 and 12). Totals door OFF → ON:
plate 0 → 40 `registered`, bracket 0 → 48, annulus 0 → 40, pad 0 → 60.
They reach `carrier_on_surface_*` not at all (those rest on
`u_ref·u_ref = 1`, which needs the SQUARED identity `v·v = r²`, a
different node again).

The `carrier_matches_mapped_source` share is 8, 8, 8 and 12 out of 72,
72, 99 and 144 — **one per curve**, and it is the `i = 0` sample of the
nine-sample certification schedule, where the mapped source evaluates
to its own start vertex verbatim and the span identity supplies the
other side. The other eight samples per curve are not reached: the
mapped source spells the arc through `atan(bulge)` and `sin`/`cos`
atoms (`geom-brep`'s `SketchSegment::eval`, anchored on `a` rather than
on the centre) while the carrier spells it through the sagitta closed
form, and the two normal forms meet only where the trig collapses.

### And no ceiling moved — and neither did the BOUND

Measured at ε = 1e-6, 1e-9 and 1e-12, door open and shut, both ends of
every bracket asserted
(`editor-core/tests/m10_9_pins_interval`, evidence in
`m10_9_evidence_interval`). **A bound here is the SET of predicates
over the band at the refusing end of a 16-step bisection**, not the one
name a drive reports when it stops: a drive stops at its FIRST refusal,
and at a scale well past the ceiling several predicates are over the
band at once, so which name comes back is evaluation ORDER (validation
before certification). M10-9's first cut read the refusal at twice the
ceiling and reported a bound that moved with each registrant; it does
not.

| document | whole-certifying ceiling (bracket, all three ε rows) | over-band set at ceiling + δ, door open AND shut | enclosure |
| --- | --- | --- | --- |
| two-hole plate | `[7.811e2, 7.814e2] · ε` | `{carrier_matches_mapped_source}` | `[0, 1.0001 · ε]` |
| R1 annulus | `[7.805e2, 7.810e2] · ε` | `{carrier_matches_mapped_source}` | `[0, 1.0001 · ε]` |
| R2 link | `[4.930e2, 4.934e2] · ε` | `{carrier_matches_mapped_source}` | `[0, 1.0002 · ε]` |
| R2 filleted bracket | `[3.871e2, 3.873e2] · ε` | `{carrier_matches_mapped_source}` | `[0, 1.0001 · ε]` |
| R2 rounded pad | `[2.083e3, 2.084e3] · ε` | `{carrier_matches_mapped_source}` | `[0, 1.0001 · ε]` |

Every ceiling scales with ε to within one bisection step at all three
rows — none of them stopped scaling, which is the E12 claim this unit
does not get to make. And **one predicate bounds all five, door open
and door SHUT**: the fenced scaffolding residual, the carrier against
the `MappedCurve` pushforward at the certifier's own samples, an
identity between two independently built objects and therefore outside
a node-aliasing door
(`work/sym/plate-ceiling-is-now-the-scaffold-pushforward`; the span
identity's own row closed with the amendment,
`plate-ceiling-is-now-the-arc-span-identity`). The door discharges
40–60 decisions per document, and the identities it discharges were
never what bounded one — which is a sharper result than "the ceiling
did not move", and the one the unit reports.

What DOES move with the registrants is the name a drive reports at
twice the ceiling: `carrier_endpoint_start` → `carrier_endpoint_end` →
`carrier_matches_mapped_source` on the plate. That is the mechanism
working, pinned as such
(`m10_9_pins_interval::m10_9_the_plates_registrants_discharge_through_the_door`),
and it is not a bound. `line_span`, which the first cut named as the
bracket's and the pad's bound, is itself an identity residual of the
fillet construction and is recorded as one in the census.

### The driver row

`m10_3_driver_k_probe_interval`'s `two_hole_plate_narrow` is the
fixture that carries arc geometry, so it is where the token has to
LINT. The final head's per-file and TOTAL lines are quoted from the
hosted log in the PR body; the `registered` column is non-zero there
and zero on every straight-walled fixture, which is the same fact the
inertness pin makes locally
(`m10_9_pins_interval::m10_9_the_door_is_inert_on_straight_geometry`).

## M10-10 addendum (2026-09-07): the form-level algebra — no new token, `symbolic_zero` moves

M10-10 shipped the form-level mechanism M10-9's measurement owed: rule
D (`geom_core::sym::SymRules::trig_of_atan`) — `sin`/`cos` of
`q · atan(X)` rewritten to closed forms in `X` and `sqrt(1 + X²)`,
multiples by angle addition, halves on the positive branch, which the
range of `atan` fixes — with rules A/B per node made affordable (a
linear substitution over one common denominator, a step cap and a size
cap) and the zero normalization the reduction needs (`0/d + x = x`).
Every zero these reach is an unconditional THEOREM: no value read, no
axiom. So there is **no new token**: a rule-D zero counts in
`symbolic_zero`, and the K vocabulary is the eight tokens it was.

### What it moved in the population

At the two-hole plate's nominal, theorem/gated/registered/numeric,
algebra off (M10-9's tier) → on: `carrier_on_surface_2` 108/0/0/72 →
180/0/0/0 and `witness_on_surface_2` 12/0/0/8 → 20/0/0/0 — theorems;
`carrier_matches_mapped_source` 180/0/8/64 → 180/0/72/0 — every
sample through the door, because rule D makes the two spellings' trig
meet and the rim identity the registrant states is what closes it, so
the count is `registered` (necessity, as M10-9 defined it, and this is
what necessity looks like when the algebra reaches further than the
door alone). `pcurve_map_residual` 0/0/0/36 → 0/0/36/0 — the door
again, once rule D's amendment-A1 folds take the chart's phase:
`atan2(0, r²/sqrt(r²))` is `atan2` of the zero form over a form
non-negative BY SYNTAX and folds to the zero form (no sign read; the
`r² = 0` box is one clause 1 refuses first), and on the
definitely-negative frame the azimuth's `+ π` leaves `cos π = −1`;
the rim identity closes the rest. Still no new token: a fold that
reads a syntactic class is a theorem, and what the door closes is
`registered`.

Those are the counts as measured then. Nothing registers the rim
identity now: an arc stores its radius as the literal its construction
decided, a point's gap from its rim is read through
`geom_core::radius_gap` (a zero form at a point built on the rim), and
the chart's phase is `atan2(0, r/r)`. The plate's
`carrier_matches_mapped_source` is a theorem with the door shut
(`m10_10_pins_interval`).

### The ceilings

Measured at ε = 1e-6, 1e-9 and 1e-12 as the over-band set at
ceiling + δ (`m10_10_pins_interval`, both bracket ends asserted):

| document | M10-9 | M10-10 | over the band at ceiling + δ |
| --- | --- | --- | --- |
| two-hole plate | `[7.811e2, 7.814e2] · ε` | **0.2368 / 0.2631 / 0.2631 of its REAL study** (`[2.3680e5, 2.3687e5] · ε`, `[2.6306e8, 2.6316e8] · ε`, `[2.6305e11, 2.6318e11] · ε`) | `assert_bound` `[9.99e-6, 1.90e-4]`, `[−2.09e-9, 2.00e-4]`, `[−9.12e-9, 2.00e-4]` — the web assertion |
| R1 annulus | `[7.805e2, 7.810e2] · ε` | **0.6963 / 0.8416 / 0.8415 of its real study** | `dihedral_wedge` `[9.99e-6, 5.31e-2]`; `arc_diameter_clearance` `[−5.61e-8, 8.44e-4]`, `[−3.99e-8, 8.44e-4]` |
| R2 link | `[4.930e2, 4.934e2] · ε` | unmoved | `carrier_matches_mapped_source` `[0, 1.0004 · ε]` |
| R2 filleted bracket | `[3.871e2, 3.873e2] · ε` | `[3.870e2, 3.874e2] · ε` (unmoved) | `carrier_matches_mapped_source` `[0, 1.0003 · ε]` |
| R2 rounded pad | `[2.083e3, 2.084e3] · ε` | `[2.4990e3, 2.5010e3] · ε` | `line_span` `[−1.0005 · ε, 1.0005 · ε]` |

The plate's and the annulus's ceilings stopped scaling with ε: each
is a fraction of its real study. What bounds each CEILING is
dependency widening of a real margin's enclosure, not a flip
(`work/sym/real-margin-dependency-widening`): the plate's assertion
margin is affine with true range `1e-4 ± 1.6e-4·s`, positive over the
whole box below `s = 0.625`, while its enclosure at the ceiling
(`s ≈ 0.263`) straddles zero — widened ~6e-5 each side; the annulus's
`arc_diameter_clearance` cannot be zero for any `r > 0`. The LEAVES
certify up to the real flip (431/593 at 1024 leaves, every refusal
the budget, refined refusals `{assert_bound}` alone). The plate's rows
are the staged walk's own end (0.2368, 0.2630, 0.2631 with every
identity residual passed) to the bisection step — the shipped tier is
at the end of the walk with nothing passed, and passing residuals
moves it by nothing. The other three still scale with ε, bounded by
identity residuals whose squared components the term/coefficient
budget freezes (the per-node cap is a cost wall, not a reach).

### The driver row

`m10_3_driver_k_probe_interval`'s `two_hole_plate_narrow` stays at
`1.6e3 · ε` — ε-relative like the slabs, and now far inside the
plate's ceiling at every row, so it certifies whole in ONE leaf whose
certified-midpoint replay carries the arc family. Local driver K row,
the sweep's own configuration (then `--features probe,interval`, dev
profile, three ε rows, `k-lint --gate-rule-1-only`): per file `74423
samples (48039 symbolic_zero, 0 sign_gated, 140 registered, 26244
classified)`, rule 1 `0` at every row; `TOTAL over 3 file(s): 223269
samples (144117 symbolic_zero, 0 sign_gated, 420 registered, 78732
classified), rule 1 (undecided/invalid) 0`. Against the pre-A1 cut
(two leaves at that scale: 208 registered, 26786 classified per file)
the delta is exactly the fixture's second leaf gone and, per leaf, the
36 `pcurve_map_residual` decisions moved numeric → registered (104 →
140 per leaf); the hosted log's lines are quoted in the PR body.

### The stackup hull pads by the leaf

A stronger tier certifies a study in fewer, wider leaves, and the
certified worst-case hull's dependency padding is proportional to the
leaf's width: the plate's `ε/8` stackup certified in 16 leaves under
M10-9 (padding `2 · half`), in 4 under the first cut (`4 · half`) and
in ONE under A1 (`8 · half`, the whole box); the bore/pin fit in 4, 2
and 1 (`1`, `2`, `4 · half`) — four and two times the leaf's width at
every step, and at one leaf the widest it can be. Sound (every hull
still encloses the true range), looser, pinned at the measured value
with the leaf count (`m10_4_stackup_interval::PLATE_PADDING_PER_HALF_WIDTH
= 8`, `m10_4_r2_probes_interval::BORE_PIN_PADDING_PER_HALF_WIDTH = 4`),
and filed with what is owed
(`work/props/certified-hull-padding-is-the-leaf-width-not-the-lane`).

## M11 addendum (2026-09-08): the CERT-1 roster fold — measured at `c39a904e`, and neither calibration witness moved

Issue 1251 scheduled this: PR 1220 (S-CERT's CERT-1) added a recorded
predicate name and re-shaped two others' margins, and nothing had
re-derived the baseline since. It is written down here because the
runbook asks a distribution change to be **READ** rather than restored,
and because two of the movements are benign **by construction** — a
reader who scores them as findings corrupts K attribution in the
direction this report cares about most.

**The corpus and roster figures in this addendum are `c39a904e`'s and
have moved since.** Two later readings:

- `89c87660b` (2026-09-16), the same command: 1 263 818 / 826 / 838
  samples at 1e-6 / 1e-9 / 1e-12 over 277 names, 0 flags, both
  calibration witnesses as below, and `pm_census_ee_span`'s largest zero
  at 4.440892e-16. Why the population fell was not established.
- `9fe94da35`, the INSTR addendum of 2026-11-10 below: 3.8 to 4.3
  million samples a row, with flags at every ε. That addendum says why
  the floor is not re-cut there.

### What was run, and at which tip

```sh
scripts/k_probe_sweep.sh <outdir>      # no --gzip; nothing committed
cd tools/k-lint && cargo run -- <outdir>/k-eps-{1e-6,1e-9,1e-12}.csv
```

**At `c39a904e` — `origin/main` on 2026-09-08 — dev profile,
`--features probe`** (`probe,interval` for the E6 driver leg; the
script's own `feats_for`), 603 s wall end to end from a cold target
directory, build included. This is the `k-lint (gate)` job's own
configuration — that job carries no `env:` block, so it runs cargo's
plain dev/test default, and `rust-toolchain.toml` pins the compiler for
the job and for this run alike.

**The tip matters and was got wrong once.** A first pass measured this
at `ada6bba9`, the branch's merge base, and reported 279 names. Between
that commit and `c39a904e`, MESH-12 rewrote
`crates/geom-brep/src/props/curved.rs` (129 insertions, 74 deletions) —
the file the `props_meridian_pole` population is emitted from. It added
`require_meridian_span_within_period` (`:1632`), a door that decides a
meridian arc's span **before any margin is formed** and can refuse it,
and two recorded names with it. Every figure below is the re-take. What
moved: the roster (279 → **281**), the per-row sample count (+7 940),
and the M2-era instrument's own census. What did not move: the
`props_meridian_pole` population, both calibration witnesses, the
zero-side ceiling, and therefore the verdict.

### The gate verdict

| ε | samples | rule 1 | rule 2 | rule 3 |
| --- | --: | --: | --: | --: |
| 1e-6 | 2 076 056 | 0 | 0 | 0 |
| 1e-9 | 2 076 080 | 0 | 0 | 0 |
| 1e-12 | 2 076 104 | 0 | 0 | 0 |

Clean, and the committed `m7-eps-*.csv.gz` re-lint clean at the same
tip (1 792 902 / 926 / 950 samples, 0 flags) — the M7 acceptance table
above still holds.

### `props_meridian_pole`, measured

**7 940 samples per ε row, and the same split at all three rows:**

| outcome | samples | extreme |
| --- | --: | --- |
| `zero` | 7 552 | largest \|m\| **8.16278e-17 m** (862 of them bitwise 0) |
| `negative` | 388 | smallest \|m\| **5.47723e-2 m** |
| `positive` | 0 | — |
| `indeterminate` / `invalid` | **0** | — |

Two populations **14.8 decades** apart with nothing between them (the
first pass wrote 15.8; 5.47723e-2 / 8.16278e-17 = 6.71e14). `zero` is
the ordinary case rather than the exceptional one: a sphere face whose
meridian arc *ends* at a pole reads the chord from the pole direction
to the nearer span end as zero, and most of this corpus's sphere faces
are half-caps. The 388 definite samples sit 1 370× above
`BASELINE_FLOOR_MARGIN` (4.0e-5).

**Two per-shape breakdowns, because they are different populations and
reading one for the other overstates the definite side by 19×.** All
7 940 samples are carried by eight shapes — `corpus/die_composed_tour`
7 272, `corpus/die_tool` 432, `demo/lily` 72, `corpus/die_composed` 64,
`corpus/die_pips` 32, `corpus/die_fillet` 32, `demo/vase` 24,
`demo/budrim` 12. The **388 definite** ones are carried by the same
eight in a different order and a different shape:
`corpus/die_composed_tour` 184, `demo/lily` 72, `corpus/die_tool` 48,
`corpus/die_composed` 24, `demo/vase` 24, `corpus/die_fillet` 16,
`demo/budrim` 12, `corpus/die_pips` 8.

**The in-band population this name is allowed to have is EMPTY here,
and that is a measurement, not an assumption.** It is stated as a
number because the alternative — an absence read off a green — is what
this report's own M10 addendum refuses to do. It is also empty at the
tip the door was added at, which is the interesting half: the new span
door refuses nothing in this corpus, so the population it filters is
the same 7 940 either side of MESH-12.

### The reading that is the point of this addendum

`props_meridian_pole` is decided at two doors with two dispositions.
`require_one_chart_branch` REFUSES on a definite `Positive`.
`sphere_meridian_span_levels` **FOLDS**
(`crates/geom-brep/src/props/curved.rs:1799`): everything but a
definite `Negative` — `Positive`, `Zero` and *the indeterminate band
alike* — pushes the pole latitude into the face's extent. The decide
still records, so an in-band sample here reaches this report through
the funnel exactly like any other; what it does **not** mean is that a
run could not decide something it had to. The fold is continuous across
the decision (a latitude is quadratic at its extremum, so the two
choices at a `Zero` differ by ~band²/2), and an in-band margin
therefore carries no information a refusal could report — PR 1220's
body is where that argument is made and
`docs/predicate-dimension-audit.md`'s row is where it is kept.

**So: an in-band sample on `props_meridian_pole` is not a landing.**
The M7 addendum's caveat 1 gains a sibling, and the two together are
the trigger protocol:

1. before treating a landing as ε-vs-scale or K pressure, check the
   margin's **dimension** against the predicate's comparand (M7,
   2026-08-05);
2. and check the deciding site's **disposition** — a site that folds on
   its indeterminate arm records an expected in-band population, and
   the escalating sites are the ones whose in-band samples are
   evidence about K.

**Rule 1 keeps gating this name, and must.** The wrong repair is a
name-shaped exemption in `tools/k-lint`: that is a threshold adjusted
to restore a number, and it would blind the row to every *other*
predicate's landing on the same corpus. The right repair is the reading
above, which is why it is written here rather than compiled.

**The fold itself is pinned, so the reading does not rest on prose
alone.** `geom-brep/tests/cert1_sphere_polar.rs`'s
`a_split_vertex_a_hair_off_the_pole_still_certifies` drives a split
vertex to three offsets from the pole (`:136-137`). The **third** is
the in-band row: `mid_band = 0.5 * (band.zero() + band.escalate()) / RS`,
an offset derived from the run's own band, so the row means the same at
every ε and executes the indeterminate arm by construction. The other
two are ε literals that **bracket** the band rather than sit in it —
1e-6 rad and 1e-7 rad, 10 nm and 1 nm of chord at R = 10 mm, against a
default band of (1e-9, 1e-8) m — and the file's own doc comment says so
in those words (`:127-130`). The first pass named "the middle offset"
as the in-band one; it is the third, and the middle one is the row that
lands on the *zero* side. If a future edit made the fold arm escalate,
that third row goes red before this section goes stale.

### The re-shaped rim margins, measured

**Attribution first, because the comparand spans more than one PR.**
The last committed era is M7 (2026-08-07) and CERT-1 merged on
2026-08-29, so a fresh-versus-M7 delta on these two names is the sum of
everything between. Only `props_meridian_pole` is wholly CERT-1's — the
name did not exist before it. Of the rim movements below, the missing
`negative` arm is **not** CERT-1's: `level_coincides`' metric is the
direction chord for both recording channels and a chord is nonnegative
by construction, which is S81's unification of the two sites onto one
rule. What is CERT-1's is the sphere arm's second component, and the
near-zero cluster that follows from it.

| name | samples (1e-9) | shape |
| --- | --: | --- |
| `props_rim_level` | 790 | all `zero`; 492 bitwise 0, 298 residuals, largest **1.24127e-15 m** |
| `props_rim_level_group` | 306 | 262 `positive` (smallest \|m\| **1.90693e-2 m**), 44 `zero`, every one bitwise 0 |

`geom-brep/tests/rim_dim_scale_twins.rs`'s
`mm_scale_sphere_rim_level_margin_is_the_direction_chord` is where the
chord and this two-population shape — *"two honest populations and
NOTHING in the ambiguity band"* — are pinned executably, at two model
scales.

**The near-zero cluster is the expected consequence of the re-shaping,
not a regression.** A sphere rim sitting at its own extreme used to
difference `Unit(sin v, 0)` pairs and cancel to bitwise 0; it now
completes the pair with `cos v` and records that second component's
rounding residual. The residuals land on exactly the shapes that carry
spheres and tori (`die_composed_tour` 140, `demo/lily` 93, `die_tool`
16, `demo/bossplate` 12, `demo/vase` 12, `budrim` 9, `die_composed` 6,
`sheave` 4, `hollow_tube_elbow` 4, `tube_ring` 2) and on no other shape
in the corpus. It is a *growth* of a cluster the torus arm already had
at M7, not a new kind of population.

**Its headroom, since a near-zero cluster is rule 2's own subject.**
Rule 2's coincidence-proximity arm fires at `|m| > band_zero/100`,
which at the tightest row is 1e-14. `props_rim_level`'s largest
residual is 8.1× under it and `props_meridian_pole`'s is 122× under it.
Neither is the binding constraint: the whole distribution's tightest
zero-side point is `pm_census_ee_span` at **5.32907e-15**, 1.88× under
the threshold — and that value is **identical in the committed M7
snapshot**, so the zero-side ceiling did not move at all.

### The two names MESH-12 added, since they decide the same span

`props_meridian_span_forward` and `props_meridian_span_winding` are the
new door's pair (`curved.rs:1632-1658`), 3 970 samples each per row —
exactly half the `props_meridian_pole` population each, since the door
runs once per meridian arc and the pole helper forms two margins per
arc. Their 7 940 is also exactly the row growth between the two tips,
which is an identity of totals rather than a proof that no other name
moved: the earlier sweep's per-name table was not kept. Both are
**wholly `positive`** at all three ε rows, smallest \|m\| 7.85316e-2 m
and 2.35619e-1 m: the corpus states no arc anywhere near either bound.
They are recorded here for the roster, not as a finding.

### What did not move, stated as the reason no new era is cut

Both constants' witnesses are **pointwise identical** between
`m7-eps-*.csv.gz` and this sweep, at every ε row:

| constant | witness | 1e-6 | 1e-9 | 1e-12 |
| --- | --- | --- | --- | --- |
| `BASELINE_FLOOR_MARGIN` = 4.0e-5 | `volume_backstop` | 4.79652e-5 | 4.79652e-5 | 4.79652e-5 |
| `EPS_COUPLED_FLOOR_RATIO` = 1.5e2 | `props_quad_converged` | 839.524·ε | 164.674·ε | 335.953·ε |

(The 8.9% headroom quoted at `EPS_COUPLED_FLOOR_RATIO` is 164.674 at
the 1e-9 row, unchanged.) **And the gap is not filled**: over the whole
sweep, the only ambient-band definite margins below 1e-3 at any ε row
are `volume_backstop`'s 56 (floor 4.79652e-5) and the ε-coupled
`props_quad_converged`'s. Nothing new landed between the zero-side
ceiling at 5.32907e-15 and the definite floor at 4.79652e-5.

The two sub-1e-16 definite margins (`canonical_order_x` 4.16334e-17,
`split_join_order_u` 5.55112e-17) do move — `canonical_order_x` was
2.22045e-16 at M7 — and neither is a threshold's witness: both record
`band_zero = 5e-324`, below `AMBIENT_BAND_MIN`, so rules 2, 3 and 4 do
not reach them at all. That is the tie-break family
`threshold_provenance.rs` covers separately, and it is why the
definite-side floor is read off `volume_backstop` rather than off the
smallest margin in the file.

**Disposition of `docs/k-report-data/`: no new file.** Its rule 1 is the
one home for this decision and this paragraph does not restate it — it
cuts a new era when the *distribution* moves, naming a new floor, a
filled gap and an ε-coupled family, and none of the three did: both
floors' witnesses are bit-identical, the zero-side ceiling is
bit-identical, and the gap between the two sides is the same gap. M7
therefore remains the era the shipped thresholds were cut from, which
is what `tools/k-lint/tests/threshold_provenance.rs` re-derives them
against on every `k-lint (gate)` run.

**What rule 1 does not say, said here rather than smuggled into it.**
The roster grew (233 → 281) and the corpus grew 15% (1.79M → 2.08M
samples per row), and rule 1 addresses neither: its one explicit
non-trigger is *"never because a predicate was renamed"*, and a roster
or corpus growth is **unlisted rather than excluded**. The reason it is
not a trigger here is the measurement above and nothing else — the
59-plus-2 new names arrived without moving either witness or the
ceiling. Had one of them landed below `volume_backstop`, the same
growth would have cut a new era.

### The census count, measured rather than extrapolated

A sweep at this tip carries **281 distinct predicate names** at all
three ε rows, against the committed M7 snapshot's 233: **61 in, 13
out**. The 13 are the six pooled sector spellings (#652), the two
`carrier_on_{iso_curve,seam_surface}` names, the three `demo_flush_*`
names and the two `revolve_axis_*_in_plane` names.
`props_meridian_pole` is **one** of the 61 and the two span names above
are two more — the census note's running chain earlier in this report
stops at a predicted 232 and is superseded here by a count, not
continued by more arithmetic. The M2-era instrument's own population
(`crates/sweep/tests/k_report.rs`, ten M2 acceptance shapes, ridden
beside the linted CSV) reads 17 494 samples over 112 names at this tip,
of which 24 are `props_meridian_pole`, all `zero`.

### What guards these figures, and what still has none

Everything in this section is a dated reading of a moving quantity
(#651). Two of the readings are load-bearing in executable pins the
text cites (`cert1_sphere_polar.rs` for the fold arm,
`rim_dim_scale_twins.rs` for the chord and the two-population shape),
and the gate verdict is re-taken on every `k-lint (gate)` run.

**The era claim is covered too, and it is the one claim here that
something computes with**: `tools/k-lint`'s four shipped constants are
re-derived against `M7` on every gate run, so if M7 ever stopped being
the right era the gate would go on re-deriving against the wrong one
silently. `tools/k-lint/tests/threshold_provenance.rs`'s
`the_m7_era_still_carries_the_witnesses_the_report_names` reads the
three `f64`s that decision rests on straight out of the committed
`.gz`, at every ε row, with the witness NAME beside each value — a
floor that stayed at 4.79652e-5 under a different name is a moved
distribution wearing the old number:

| quantity | witness | value |
| --- | --- | --: |
| definite-side floor (excluding the ε-coupled family) | `volume_backstop` | 4.79652e-5 |
| ε-coupled ratio, binding row (1e-9) | `props_quad_converged` | 164.674 |
| zero-side ceiling in the ambient band | `pm_census_ee_span` | 5.32907e-15 |

The same three by hand, since the row asserts them and does not print
them:

```sh
gzip -dc docs/k-report-data/m7-eps-1e-9.csv.gz | awk -F, '
  NR>1 { m = ($3+0 < 0 ? -($3+0) : $3+0); bz = $4+0 }
  bz >= 1e-13 && $2 != "props_quad_converged" && ($6=="positive" || $6=="negative") \
    { if (fl == "" || m < fl) { fl = m; fn = $2 } }
  $2 == "props_quad_converged" { r = m/bz; if (qc == "" || r < qc) qc = r }
  bz >= 1e-13 && $6 == "zero" { if (m > ce) { ce = m; cn = $2 } }
  END { printf "%.6g (%s)  %.6g  %.6g (%s)\n", fl, fn, qc, ce, cn }'
```

(`$4+0` is not decoration: `mawk` compares the string `5e-324` as
`>= 1e-13` unless it is coerced, which silently drops the tie-break
family into the ambient population and returns 5.55112e-17 as the
floor. The Rust reader parses before it compares and cannot take that
branch; `the_ambient_side_is_chosen_by_the_parsed_band_not_its_spelling`
runs the selection both ways over the committed rows and pins what each
returns, so the trap is exhibited rather than described.)

**What that row does not say, since it is the half a reader will take
the wrong way.** It reads the committed files, which
`docs/k-report-data/README.md` rule 1 freezes, so it says the values M7
carries are the values this report names — never that M7 is still the
era that SHOULD be shipping. Whether a new one is owed is decided by a
fresh sweep measured against those files, and that comparison is
nobody's gate (rule 2 of the same page): a distribution that moved
under a corpus the row never opens leaves it green. The measurement
this section reports IS that comparison, taken by hand at `c39a904e`.

**The rest of this section has no guard and gets none here.** The
281-name census, the 15% corpus growth and the M2-era instrument's
17 494 samples are readings of a tip that moves, and nothing re-takes
them; they are dated to `c39a904e` and are stale the moment something
merges. The committed side of the census pair — the M7 snapshot's 233 —
is the exception, re-counted off the frozen files by the same row.

**Nothing above re-cuts a committed row and nothing above rewrites a
dated figure.** The M2-era, M4, M5 and M7 numbers in this report
describe the snapshots they name and still describe them correctly; the
figures here describe `c39a904e` and are dated as such.

## Rule 2's zero arm is a tally (ruled by the project owner, PR 4567, 2026-10-10)

Rule 2's zero arm reads a zero-classified margin above
`band_zero / 10²`. **It is tallied and printed, and it does not fail
`k-lint (dev-probe)`**; rule 2's definite arm and rules 1, 3 and 4 gate
as before, and no kernel decision changed. The CLI prints, per file, the
count of such margins and, per predicate, its count and the largest
`|m| / band_zero` with the row it came from, as the share of ε that
margin uses; the TOTAL line carries the count across files.

What prompted it: at ε = 1e-12 the lily's walls carry ten such margins
(`work/germ/circle-torus-root-slack-crowds-the-zero-band-at-1e-12.md`,
closed by the change that shipped this): eight
`bool_circle_torus_root_slack`, one `bool_circle_torus_meridian` and
one `bool_sphere_region_roots_slack`, each the same at every ε row. A
root slack is the arithmetic's own rounding bound, zero by
construction, so on a metre-scale scene it sits in the window at the
tightest ε however the bound is metered. The tally reports that as a
fact about the scene and ε ("the margin uses 31% of eps here") rather
than as a distribution change.

`PROXIMITY_FACTOR`'s measured ceiling is still M7's own zero side,
now stated as "the baseline tallies itself"
(`tests/threshold_provenance.rs`), but it no longer gates anything:
crossing it turns no row red, so only the structural edge constrains
what gates. The ceiling stays as the re-cut trigger that
`docs/k-report-data/README.md` names, and nothing mechanical fires
it any more: a fresh sweep past it shows up only as a larger tally in
the printed output.

## The rigidity rows move to the decided door (SYM-17, 2026-10-12)

`topo::transform_rigid` takes a `geom_core::RigidMotion` and decides
nothing about rigidity. The seven `transform_rigid_*` margins (ledger
row F10) keep their spellings and are now minted at one site,
`RigidMotion::check_rigid` (`crates/geom-core/src/linalg/rigid_motion.rs`,
the same table-of-names loop, so a grep for a literal at the decide
site still misses them). They are asked of a raw map only: a literal
placement frame, a STEP placement, a pose the mate solve composed, a
library caller's matrix. A `Transform` step, a stepped pattern and a
revolve's turn mint their motion by construction and ask none of them.

**Three names retire**: `transform_rigid_trans_finite_{x,y,z}`, the
`0·tᵢ` probes of the translation's finiteness. The door now asks it
as the mints do, by `Real::is_bounded`, an exact fact about the
representation that is not a band decision and logs no sample. The
probe was the weaker question as well as a second spelling: at
`Interval`, `0·[MAX, ∞]` is the finite `[0, 0]`, so it admitted an
unbounded translation enclosure the mints refuse.

**The population moves both ways**, measured on SYM-17's own pins:
- It **shrinks** at minted placements: ten samples fewer per
  `Transform` node or pattern copy (`m10_6_certifying_keys`'s
  `min_clearance_neck` key moves; on the chain's symbolic lane
  `symbolic` (then `symbolic_zero`) is 30 fewer at one link and 200 fewer at four).
- It **shrinks by three** at an instance placed by a literal offset:
  the literal is decided once at the door (the group frame is read
  once a node), seven margins where the composite was decided once at
  `transform_rigid`, ten names (`asm2a_instantiate` and
  `kstats_bracket_rows` 466 → 463 a placing op, 922 → 919 nested).
- It **grows** at a mate whose sides carry literal offset steps: each
  side's literal is now admitted at the door, seven samples a side,
  where nothing was asked before (`msolve11_mate_log`'s `OWN_FRAMES`,
  2 → 16).

No gating rule reads the added samples. A literal frame admitted at the
door decides every margin `Zero`, so its samples reach only rule 2's
zero arm, and that arm is a tally that fails nothing ("Rule 2's zero arm
is a tally" above). The margins themselves need not be rounding-sized:
a literal admitted at A6 against the same band may sit anywhere up to
the band's zero, so a sample can land past `ε / 10²` and be counted
there. It is counted, not gated.

One name is added: **`revolve_placed_axis`** (`sweep`'s
`revolve/axis.rs`), the placed revolve axis decided into a witness
before the revolve turns about it, through `UnitVec3::new`'s
`Margin::norm3`. Its margin is the length of a placed unit direction,
about one, against the linear band. It is a third name for the
revolve axis's length, beside `revolve_axis_direction` (the sketch
pair) and `pose_unit_norm` (the evaluation layer's lift), on the
"one length, two funnel names, split by road" shape above: the
placement is a general map, so the placed axis is a length of its
own until the sketch plane is a frame.

## DECIDE-10 addendum (2026-10-13): one symbolic token

The symbolic tier's three K tokens are one. A decision the tier
discharged is recorded as `symbolic` (`SampleOutcome::Symbolic`),
however the walk reached the zero; `symbolic_zero`, `sign_gated`
(M10-8) and `registered` (M10-9) are retired, and `k-lint` refuses each
by name (`tools/k-lint/tests/outcome_vocabulary.rs`). The per-file and
TOTAL lines print `(N symbolic, M classified)`. Like the tokens it
replaces, `symbolic` is never a rule sample.

What moved, measured on the driver dump (`k_report_driver_dump`,
`--features probe`, ε = 1e-9) before and after: nothing but the
spelling. The three fixtures' 57,124 samples are row-for-row identical
with `symbolic_zero` read as `symbolic` (37,420 of them; 19,620
positive, 52 negative and 32 zero classified on both sides). The
decision read, which now declines at a point scalar such as the
replay's `Sym<Probe>`, answered none of them.

## The sketch plane is its frame (PATHS, 2026-10-14)

Three names move, all by construction; the driver dump was not re-taken
for this addendum, so no population count is claimed.

- **`revolve_placed_axis` retires.** The sketch plane holds a
  `RigidMotion`, so the revolve's placed axis is the frame turning the
  sketch axis's witness (`RigidMotion::turn`), unit by construction;
  the decision above has nothing left to decide. `revolve_axis_direction`
  now decides the sketch axis as `(x, y, 0)` through `UnitVec3::new`
  (`Margin::norm3` of a vector whose third component is an exact zero,
  so the margin is the old `norm2` length bit for bit).
- **`sweep_path_tangent` is added** (`sweep`'s `skin.rs`,
  `sweep_places`): each station's path derivative decided into a
  direction witness through `UnitVec3::new`, a length against the
  linear band. It replaces an exact `!(n > 0.0)` test that sampled
  nothing.
- **`sweep_path_turn` is added**, decided inside
  `RigidMotion::turned_between` through `decide_flagged` under ledger
  row F22 (`docs/predicate-dimension-audit.md`): the divisor
  `1 + t₀·tᵢ` of the minimal rotation carrying the start tangent onto
  station `i`'s, dimensionless against the linear band, evaluated as
  `|t₀ + tᵢ|²/2` so that it holds to a few ulps relative to its own
  size as it nears zero. It replaces an exact `sin > 0.0` structure
  comparison. At station 0 and on a straight path the margin is 2 to
  within an ulp (`|t₀|²` is 1 only to rounding), and the turn is still
  the identity bit for bit there, because `t₀ × (t₀ + t₀)` is exactly
  zero; the margin approaches zero only where the path doubles back,
  which is where it refuses.

The evaluation layer's `pose_unit_norm` under `AXIS_DIRECTION_ROLE`
(`editor-core`'s axis port, `eval/wire/pose.rs`) is asked once per
axis read instead of twice: the sketch direction is decided, and the
placed one is the frame's turn of it.

## RESTREAD addendum (2026-10-18): the crossing lane's two-bound readings

The census crossing lane decides each reach and the lines' gap off an
enclosure, so a pair sharing no point key records two decides where it
recorded one (`census::enclosure_reading`). Measured at ε = 1e-12 with
the Band 4 corpus and the tour scenes, main against the branch:
`pm_census_ee_span` 2 361 → 4 722 samples and `pm_census_ee_gap` 14 → 28,
nothing else moving. `pm_census_ee_span`'s largest zero-classified |m|
rose from 4.44089e-16 to 3.06422e-15 (both on demo/az), the upper bound
carrying its rounding charge; that is under M7's 5.32907e-15 and 3.3×
under `band_zero/100`. Rule 1's rows are the same on both sides (41
`chart_bound_outer_span` invalid, 2 `props_quad_converged` in band), and
the population's zero-side ceiling, on both, is
`bool_circle_torus_root_slack` at 3.14912e-13 (demo/lily_walls), which
no census name approaches
(`work/germ/circle-torus-root-slack-crowds-the-zero-band-at-1e-12.md`;
the invalid rows are `work/chart/chart-bound-outer-span-decides-a-poisoned-margin.md`).
The full lint fails at the branch on definite-arm flags, none a census
name and so the same at main (`curve_pair_pose_parallel`, `curve_pair_pose_clear`,
`curve_pair_pose_travel` on demo/projectbox_cutaway, `bool_pair_gap` on
demo/tiltedcut), and the nightly's sweep stops before it in the
plain-suite prelude, so these figures are a local reading.

## CHART addendum (2026-10-24): `chart_bound_outer_span` decides at Probe

The outer-span margin is now read off each envelope's `reach` (the
pcurve's `chart_box`, finite at every scalar), not off its `image`,
which is poison at a point scalar
(`work/chart/chart-bound-outer-span-decides-a-poisoned-margin.md`).
Measured at ε = 1e-9 with the Band 4 corpus and the tour scenes, main
against the branch: all 41 `chart_bound_outer_span` samples move from
`invalid`/`NaN` to `negative`, with margins between −0.236 m and
−29.1 m, far outside the band. The sample count (3,437,597) is
identical, no other row differs, and rule 1 falls from 43 to 2 (the
two `props_quad_converged` indeterminates).


**Roster change (CHART, 2026-10-24): a cylinder or cone face's region.**
Eighteen names from `topo/src/ruled_region.rs`, which replaces the
cylinder and cone chart trims. `bool_wall_trim`, `bool_wall_trim_period`,
`bool_wall_iso_meridian`, `bool_wall_iso_rim`, `bool_wall_section_tilt`,
`bool_wall_section_seat`, `bool_wall_piece_span`, `bool_wall_rim_level`,
`bool_wall_junction`, `bool_curved_contain_period`, `bool_cone_trim`,
`bool_cone_trim_nappe`, `bool_cone_trim_side`, `bool_cone_trim_period`,
`bool_cone_chart_box`, `bool_cone_group_slant` and `bool_ray_cone_apex`
leave the roster; `bool_wall_outline_reach` and `bool_cone_partial_reach`
stay, as the balls a wall or cone face whose region cannot be read
refuses inside. Ten are its paths' bare literals, four a
`FirstHarmonicRows` value (`ROOT_ROWS`), two a `ConicRows` value
(`BOUNDARY`) and two a `ray_walk::SegmentRows` value (`LINE`) for its
boundary pre-pass. `SegmentRows` is a new carrier: the two of a
`ParityRows` that `ray_walk::on_segment` reads, for a caller that casts
no ray through the segment. `bool_cone_apex_nappe` left the tree with
`cone_apex_closure` in the same change; it was never on the roster.

| name | carrier |
|---|---|
| `bool_ruled_region_frame` | a bare literal: the point's distance from a cylinder's axis, or from a cone's apex (`Zero` reads the point from the apex) |
| `bool_ruled_region_nappe` | a bare literal: a point's height over the cone's apex along the axis — the query's, a generator's target, a conic edge's middle, a line edge's end, a conic's root on a ruling leg's meridian plane |
| `bool_ruled_region_spline_nappe` | a bare literal: a spline edge's control point's height over a cone's apex on the query's nappe, less the band's zero and escalation |
| `bool_ruled_region_component` | a bare literal: which curve of a leg's plane a root lies on, and an edge's offset from that plane: anywhere on an edge parallel to it, and beside a ruling leg a line edge's at its two ends and at the two ends of its stretch along the leg |
| `bool_ruled_region_collinear` | a bare literal: whether a line edge lies on a ruling leg's line, by its ends' larger distance from it |
| `bool_ruled_region_span` | a bare literal: a root's parameter against its edge's span ends, at the conic's smaller semi-axis or the line's unit speed |
| `bool_ruled_region_at` | a bare literal: a crossing's, or an end of an edge on the leg's line, place along its leg from the leg's start, arc length on a parallel and metres on a ruling |
| `bool_ruled_region_end` | a bare literal: a place along a leg against the leg's end — a first leg's corner, or a generator's end at the apex |
| `bool_ruled_region_corner` | a bare literal: an aimed ruling's run to its corner, the side of `p` the target's parallel lies |
| `bool_ruled_region_order` | a bare literal: two crossings' places along the path |
| `bool_ruled_region_cross` | a bare literal: the leg's heading against the face side at the closest crossing, at the face's scale |
| `bool_ruled_region_roots_noise` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_ruled_region_roots_coaxial` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_ruled_region_roots_extreme` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_ruled_region_roots_slack` | `FirstHarmonicRows` field (`ROOT_ROWS`) |
| `bool_ruled_region_arc_span` | `ConicRows` field (`BOUNDARY`): a circle or ellipse edge's gap to a whole turn |
| `bool_ruled_region_arc_straddle` | `ConicRows` field (`BOUNDARY`): an ellipse's straddle |
| `bool_ruled_region_edge_length` | `SegmentRows` field (`LINE`): a line edge's own length, the degeneracy gate |
| `bool_ruled_region_edge` | `SegmentRows` field (`LINE`): the point's distance from a line edge's closed segment |

They pool with nothing: the region is read by the point doors at points
on a cylinder or a cone.

## CHART addendum (2026-10-24): clearance cells are decided in model space

**Roster change.** The seven `chart_bound_*` names leave the roster:
the six of the TRIM-3 roster addition (`chart_bound_gap`,
`chart_bound_outer_span` and the four `ParityRows` fields) with
`topo/src/chart_bound.rs`, and `chart_bound_joint_room`, the loop
walk's room fence, renamed `loop_windings_joint_room` for the door it
now serves (`pcurves::loop_windings`). Five arrive from
`topo/src/cell_region.rs`, each a named `const &str` (escape route 3):
`cell_region_vertex_gap`, `cell_region_segment_gap`,
`cell_region_conic_gap`, `cell_region_ball_gap` and
`cell_region_singular_gap`, a cell's clearance of one kind of boundary
feature of its face, or of its carrier's singular set. Their dimensions
are `docs/predicate-dimension-audit.md`'s rows of the same names. They
are asked by the clearance sweep per (window, cell). The first four
hold a second population: the stops at the band of a face's trim that a
set of its carrier read about a piece is asked of
(`cell_region::NearPiece::ball`), one ball a set. So their populations
are the sweep's cells and those sets, times each face's features, and
the singular row's is the cells' alone; they pool with nothing else, and
with each other not at all.

## CARVE addendum (2026-10-31): the sweep frame is carried station to station

The path sweep's carry is computed once in `f64` from the path and the
station count (`crates/sweep/README.md` `[sweep.frame]`), so its
decisions are taken at `f64` at every lane scalar; the driver dump was
not re-taken for this addendum, so no population count is claimed.

- **`sweep_path_chord` is added** (`sweep`'s `skin.rs`,
  `PathCarry::of`): the step from each station to the next decided
  into a direction witness through `UnitVec3::new`, a length against
  the linear band. Coincident stations decide it zero.
- **`sweep_path_turn` changes its pair.** It is still F22's
  `1 + a·b` inside `RigidMotion::turned_between`, now for `a` station
  `i`'s tangent mirrored in the chord and `b` station `i + 1`'s, the
  double reflection's second reflection. It is asked once per step
  whose two tangents differ in their bits, rather than once per
  station against the start tangent, and its margin approaches zero
  only where the path turns a half turn between two stations.
- **`sweep_path_tangent` is unchanged** in what it decides, and is now
  decided at `f64` rather than at the lane scalar.

## ONEREAD addendum (2026-11-01): an edge-edge site reads its line cone

**Roster change: two names leave, and one leaves a site.** An edge-edge
site (`recl::resolve_edge_edge`) reads each flanker's bound against the
other solid's line cone (`boolean::sectors::line_fans`, read by
`link::Cone::reads_tied`): its faces holding the common line, each the
half-plane its sector spans about it, a held face its whole plane.
`bool_flank_offset` (the bound's projection off the line,
`recl::flank_rep`) and `bool_wedge_reflex` (the wedge's extent,
`recl::wedge_is_reflex`) leave the roster with the composition they
read, and `bool_dir_same` is no longer asked there (it stays at
`sectors::DirectionSense`'s corners). The site's samples move to
`link_plane`, `link_wedge`, `link_ahead` and `link_arc`
(`docs/predicate-dimension-audit.md`'s rows of those names), which pool
with the census and the vertex-vertex cone already; a decided zero of
`link_wedge` where a bound drawn in lies on both rays' lines refuses
through the nonzero gate (`link::metric::zero_refused`).

## ONEREAD addendum (2026-11-02): a parity arc read out at its reference's reach

**Roster change: one name joins.** `link::Cone::reads_given` and
`Cone::winds` read each reference at `q`'s distance first, as before
(`link_arc`: both ends against the plane normal to their bisector,
unchanged, so its samples go on pooling with `census_touch_arc`).
Where no reference reads there, each is read again out at its wedge's
reach where that is farther (`link::ArcReach::Out`), and that reading's
quantity is new: the segment `q`–`w`'s nearest point's distance from
`p`, its two ends at two distances. It is a named `const`
(`LINK_ARC_REACH`), `link_arc_reach`, and does not pool with
`link_arc` (`docs/predicate-dimension-audit.md`'s row of that name).
*Superseded in part (2026-11-10, below):* `link_arc` no longer reads the
ends against their bisector, so "unchanged" and "the quantity is new" no
longer hold. Both names now read one quantity, and why they stay apart is
in the 2026-11-10 addendum.

## ONECOPY addendum (2026-11-10): `link_arc` re-posed as the segment's clearance

**No roster change; one name's sample changes.** `link::ArcReach::clears`
read a near arc (two ends at `q`'s distance) as both ends' distances
along their directions' bisector `normalize(q̂ + ŵ)`: two `link_arc`
samples per arc. Where the ends are nearly opposite, `q̂ + ŵ` vanishes and
those samples were rounding noise. On six witnesses, `|q̂ + ŵ|` reached
`0` (a NaN sample) and `8e-17`, where the ends read up to `±1.9` m against
a clearance of `1e-16` m, decided negative 123 times at default ε and 142
at 1e-12. `link_arc` now records **one** sample per near arc: the
segment's clearance of `p`, `link::metric::Distance::clearance` (the
distance to its nearest point, `link::to_segment`), as `link_arc_reach`
does for the far arc. The count halves, and the noise samples near
opposite ends are gone
(`work/onecopy/link-near-clearance-divides-by-a-vanishing-bisector.md`).

**`link_arc`'s population changes at this date.** On a well-conditioned
arc the two old samples and the new one are the same quantity to rounding
(`ρ·cos(θ/2)`). Near opposite ends the old samples were noise up to `±ρ`,
and the new one is the true clearance, near zero. A pool across the change
is therefore not one population: a report that compares `link_arc` (or
its predecessor `census_touch_arc`) before and after must split at this
addendum, and none of its old samples stand for the new reading's tail.

**`link_arc` and `link_arc_reach` read one quantity and stay two names.**
Both are the segment's clearance of `p`. They do not pool:
- `link_arc_reach` is read only where no reference reads at `q`'s
  distance (`ArcReach::Out`, after `Near` passes), so its samples are a
  conditional subpopulation of the hard poses;
- its segment's far end stands at the wedge's reach, not at `q`'s
  distance, so its clearances scale with a different arm.

Pooled, the far reach's tail would pass for the near reading's.

**`link_offset_tie` and `link_offset_ball` change their samples at this
date too** (PR 6734).
- `link_offset_tie` read a point's distance from its foot, and two points'
  distance apart along the segment, as a projection onto a direction:
  `normalize(x − f)·(x − f)`, or `normalize(e)·(x − y)`. Each now reads
  the norm, `link::metric::Distance::apart`.
  - Off the coincidence, the foot sample was the same quantity to
    rounding.
  - At it, it was a NaN, unread, and is now `0`, read Zero.
  - The along-segment sample was signed, and is now its magnitude.
  So a before-and-after comparison must split here, and the old samples'
  signs stand for nothing in the new population.
- `link_offset_ball` read a point's side of a ball's tangent plane toward
  it, `n·(y − x − n·d)` with `n = normalize(y − x)`. It now reads its
  signed distance from the sphere, `|y − x| − d`, the ball read as a round
  carrier (`Round::sphere`, `Round::offset`, through `Distance::at`).
  - Off the centre, that is the same quantity to rounding.
  - At the centre, the old sample was a NaN, unread, and the new one is
    `−d`, inside.

## ONEREAD addendum (2026-11-02): a bound's side decided at the link's metric door

**Roster: no name joins or leaves; three names change their door.** The
one bound-side reading (`topo::bound_side::read`, `Tie::descend`)
decides its first order and its descent through `link::metric::settle`
on a `link::metric::Reading` its caller passes, keeping each reading's
K name on that door: `bool_chord_side` (a line edge's far vertex off
the plane), `enters_material` (a direction's rise at its reach, its arm
still gated as `enters_material_arm` by `geom_brep::departure_arm`) and
`tangent_sector_order2` (a tie's parting, its arm still gated as
`tangent_sector_order2_arm` by `geom_brep::parting_arm`). The quantities
and their arithmetic are `geom_brep::rise`'s and `geom_brep::parting`'s,
unchanged, so their samples pool with the rows of those names as before.
On the run band alone (every caller but one) a reading is one sample, as
it was. A cone's reading over its tie (`link::Cone::reading`, read for a
held face's side at an edge-edge site) decides a definite sign a second
time, moved by the slack, as `link_plane` does there: such a site adds a
second sample of the moved distance under the same name. A tie the slack
made (a first order the band decided and the slack refused) descends by
its rise and its parting together (`link::metric::Departure::Jet`),
sampled under `tangent_sector_order2`; and over a slack the curvature
charge (`bool_pierce_sector_side_curved`) is decided at the same door
and sampled a second time, less the slack. Where the moved distance lands
in the band's gap, its sample is an escalation on the log under the
reading's name (`bool_chord_side`, `enters_material`,
`bool_pierce_sector_side_curved`), while the reading is no refusal: the
bound is the slack's tie (`bound_side::TiedBy::Slack`).

## ONEREAD addendum (2026-11-02): the cone sites read every bound's side through the one reading

**Roster: no name joins or leaves.** recl's edge-edge line cone
(`recl::sheet_side`) and `vtxfac::cone_classes` (each partner corner)
hand the cone each face's side of the bound a probe stands for, read by
`sectors::given_side` (`bound_side::read`, `Tie::descend`) on the
cone's reading over its tie (`link::Cone::reading`), and
`vtxfac::partner_side` reads a partner's bounds over the pair's tie
(`link::metric::Reading::tied`). So `bool_chord_side`,
`enters_material`, `tangent_sector_order2` and
`bool_pierce_sector_side_curved` gain samples at those three sites,
each a definite sign read twice there (the band, then moved by the
slack), as the held face's already is; the touched face's side at
`cone_classes` is read on the band alone, one sample, as the pierce
reads it. `link_plane` keeps every sample it had: the cone still reads
the probe's point against each sector's plane, which a given side is
compared with (`link::Cone::reads_given`), so no reading moved from it.
`link_wedge` and `link_ahead` gain samples: where a sector's given side
is taken, the cone places the probe on that sector's plane
(`Sector::place`) to read it off a face's interior, or to certify it off
the sector, a place it did not read there before.

## Census note (2026-11-03): the chart-window walk takes its module's prefix

Not a sweep and not a threshold change — a **rename**, recorded here
because the census is the thing it changes. `[topo.homes]` arm 2 moved
a face's azimuth-window walk out of `chord_join.rs`, whose chords no
longer read it, into `topo::chart_window`, and a K name's prefix is the
module that decides the margin. Each name below is one site and one
population, so each is renamed and nothing pools: margins, bands,
outcomes and order are untouched, only the `predicate` column moves,
and the census count is the same on both sides.

| old | new |
|---|---|
| `split_sphere_window_pole` | `chart_window_sphere_pole` |
| `split_sphere_window_pole_side` | `chart_window_sphere_pole_side` |
| `split_window_branch` | `chart_window_branch` |
| `split_sphere_pole_branch` | `chart_window_pole_branch` |
| `bool_cone_apex_visit` | `chart_window_cone_apex` |

Two of the old spellings are in committed snapshots, as the sweeps
wrote them: `split_sphere_window_pole` (14 rows in each
`m5-eps-*.csv.gz`, 28 in each `m7-eps-*.csv.gz`) and
`split_sphere_window_pole_side` (4 and 8). The other three appear in
no committed CSV, and no addendum above names any of the five.

## Census note (2026-11-03): the curve × face doors take their own modules' prefixes

Not a sweep and not a threshold change — a **rename**, recorded here
because the census is the thing it changes. `[topo.homes]` arm 1 moved
the Body-free curve × face doors out of `topo` and beside
`geom_brep::curve_face::route`, and a K name's prefix is the module that
decides the margin. Each name below is one site and one population, so
each is renamed and nothing pools: margins, bands, outcomes and order
are untouched, only the `predicate` column moves, and the census count
is the same on both sides: the tables below map 33 names one to one,
and none of the 33 new spellings was decided anywhere at the merge base.
Re-measure the second half with `git grep -ohE
'"(plane_crossing|circle_torus|ellipse_torus)_[a-z0-9_]+"' <base> --
crates`, which at the base finds only `circle_torus_shallow_sweep`, a
fuzz seed and not a K name.

The plane-crossing door (`geom_brep::curve_face::plane_crossing`, until
now `topo::splitting::classify::plane_crossing_lane`, decided for the
split and the Boolean alike under a split prefix):

| old | new |
|---|---|
| `split_conic_plane_parallel` | `plane_crossing_plane_parallel` |
| `split_conic_belly_graze` | `plane_crossing_belly_graze` |
| `split_conic_phase_frame` | `plane_crossing_phase_frame` |
| `split_conic_graze_side` | `plane_crossing_graze_side` |
| `split_conic_crossing_root` | `plane_crossing_root_in_span` |
| `split_conic_root_order` | `plane_crossing_root_order` |

The circle × torus door (`geom_brep::curve_face::circle_torus`, until
now `topo::boolean::circle_torus`): each `bool_circle_torus_X` is
`circle_torus_X`, for X in `coaxial_tilt`, `coaxial_offset`,
`coaxial_residual`, `meridian`, `plane_height`, `contour_residual`,
`contour_side`, `root_slack`, `pole`, `pole_conditioning`, `noise`,
`disc`, `shape`, `depth`, `odd`, `split`, `split_lead`, `sub_clear`,
`sub_monotone`, `sub_side`, `sub_width` and `sub_root_slack` (22 names).

The ellipse × torus door (`geom_brep::curve_face::ellipse_torus`): each
`bool_ellipse_torus_X` is `ellipse_torus_X`, for X in `sub_clear`,
`sub_monotone`, `sub_side`, `sub_width` and `root_slack` (5 names).

Not renamed: the rows a door hands the shared root cores
(`geom_brep::curve_face::circle_roots`) — `bool_conic_quadric_*`,
`bool_sphere_region_roots_*`, `bool_ruled_region_roots_*`,
`bool_torus_region_roots_*`, `bool_sphere_cut_roots_*` — are named by
the door that reads them, which has not moved; and the sector rungs
(`sector_arm`, `sector_reflex`, `sector_straight`, now decided in
`geom_brep::sector_shape`) already carry their module's prefix. The
committed CSVs under `docs/k-report-data/` and the addenda above keep
the old spellings, as the sweeps wrote them.

## ONECOPY addendum (2026-11-06): the region landings read the plane door

**Roster change: seventeen names leave, and two join.** The sphere, torus
and ruled region doors (`topo/src/boolean/{sphere,torus,ruled}_region.rs`)
read where a leg meets a boundary edge in one place, `region::meetings`:
one curve across the other's plane through the plane door
(`geom_brep::curve_face::plane_crossing::span_plane_meet`), whose own
`plane_crossing_*` rows now carry those roots, and the root then on its
plane's section curve. These leave the roster:
- `bool_sphere_region_span`, `bool_torus_region_span`,
  `bool_ruled_region_span` and `bool_ruled_region_collinear`;
- `bool_torus_region_family`: its three arms each read a circle edge
  across a meridian leg's plane (a parallel off the rims by its point on
  the leg's half-plane, the root of that same reading), so on the plane
  door there is no choice left to make;
- each door's four `FirstHarmonicRows` names
  (`bool_{sphere,torus,ruled}_region_roots_{noise,coaxial,extreme,slack}`).

These stay, read now by the shared landing:
`bool_torus_region_component` and `bool_ruled_region_component` (which
curve of a leg's plane a root lies on, read through the chart's channels,
and an edge's offset from that plane: anywhere on an edge parallel to it,
and beside a ruling leg a line edge's at its two ends and at the two ends
of its stretch along the leg). `bool_ruled_region_nappe` stays, read by the
cone's apex reach and its generators' targets.

These join:
- `bool_sphere_region_component`: an arc's offset from a leg's plane it
  is parallel to;
- `plane_crossing_line_parallel`: a line's slope across a plane times
  the span's length, the plane door's line rung.

`plane_crossing_root_in_span` and `plane_crossing_belly_graze` gain the
region doors' populations.

## ONECOPY addendum (2026-11-06): the sphere cut-in reads the co-surface arm

**Roster change: four names leave, and one joins.** `apply_cut_ins`
(`topo/src/boolean/ops.rs`) reads where a sphere face's boundary arc meets
the cut's half-meridian through `geom_brep::curve_pair::on_surface`: the
arc across the meridian's plane through the plane door
(`span_plane_meet`, its `plane_crossing_*` rows), each root placed on the
arc's span by the door (`span_place`), and the root then on the meridian's
half-plane through the chart's channels. These leave the roster:
- `bool_sphere_cut_roots_{noise,coaxial,extreme,slack}`, the cut-in's
  `FirstHarmonicRows`; `circle_roots::FirstHarmonic::conic_off_plane`,
  which they metered, has no caller left and is retired.

This joins:
- `bool_sphere_cut_in_plane`: an arc's offset from the meridian's plane
  it is parallel to (in it, the cut-in refuses as before).

These stay: `bool_sphere_cut_span`, now read only for an arc's direction
and for the order of two ends split on one arc (a root's place on its
arc is the plane door's); `bool_sphere_cut_half`, read now as the
meridian's section of its plane (`SurfaceCurve::section_of`, the same
length, `h·(p − c)`); `bool_sphere_cut_pole` and
`bool_sphere_cut_vertex`.

`plane_crossing_root_in_span`, `plane_crossing_belly_graze` and
`plane_crossing_plane_parallel` gain the cut-in's population.

## ONECOPY addendum (2026-11-09): the planar loop walk's ray reads the co-surface arm

**Roster change: three names leave, and one joins.** A ray of the arc-bearing
loop walk (`splitting/containment.rs` `conic_crossings`) and a conic arc of the
loop lie on one plane, so they meet where the arc crosses the ray's square
plane: through `geom_brep::curve_pair::on_surface` (`SurfaceCurve::u_line` on
the plane through `q` along `d`, `OnSurface::across`), on the plane door's own
rows, the root's place on the arc's span among them. These leave the roster:
- `point_in_arc_loop_conic_disc`, the unit-circle chord's discriminant;
- `point_in_arc_loop_conic_window` and `point_in_arc_loop_conic_end`,
  `arc_trim`'s two rows on a ray's crossing (`ARC_LOOP_TRIM`, retired).
  `arc_trim` keeps its one other consumer, check 9's `ring_outer_arc_*`.

This joins:
- `point_in_arc_loop_conic_in_plane`: an arc's offset from the ray's square
  plane it is parallel to, which only the projected read can reach.

**Joins with the door (PR 6609 review, M1):** `plane_crossing_graze_reach`, a
graze's extremum's metered distance into the span widened by its root spread
`acos(1 − z/r)` at each end. A belly read `Zero` keeps only the extremum, so
an extremum just off the span answers a touch, not a miss
(`span_plane_meet`, for every reader of the door).

`point_in_arc_loop_conic_advance` stays, now `(y − q)·d` in metres along the
unit ray (the old `s/dn`, the same quantity). `plane_crossing_belly_graze`,
`_plane_parallel`, `_graze_side` and `_root_in_span` gain the walk's
population.

## ONECOPY addendum (2026-11-09): span membership reads `curve_pair::Span`

**Roster change: three names leave; one joins.** A point's or a
parameter's place on a curve span has one reading, `geom_brep::curve_pair::Span`'s:
an end by the raw chord to its point (`curve_pair_span_end_chord`), else the
side by the parameter metered at the span's greatest speed
(`curve_pair_span_end_side`). These leave the roster:
- `plane_crossing_root_in_span`: the plane door's root place, which metered the
  gap at the smaller semi-axis (an inf speed). Its population joins
  `curve_pair_span_end_chord`/`_side` (the door, its region landings, the
  loop walk's ray, `torus_region`'s arc).
- `ring_outer_arc_end` and `ring_outer_arc_trim`: check 9's `arc_trim` rows.
  Check 9's arc window reads `Span::place`, and `arc_trim` is retired.

**One joins:** `plane_crossing_roots_apart`, the chord between two roots'
points: Zero collapses them to one root. `plane_crossing_root_order` stays and
changes its quantity: the roots' parameter gap metered at the span's greatest
speed, read only where their chord is past the band.

## ONECOPY addendum (2026-11-10): the split's interiority and check 2 read the chord

**Roster change: one name leaves, two join.** A crossing past the band of a
thin ellipse's fast end met two readings at the speed floor after the plane
door, each reading `Δt·inf`, up to `sup/inf` under the arc:
- `split_edge_param_interior` leaves. `split_edge`'s interiority is the
  span's own reading (`curve_pair::Span::place_param_read`), and its
  population joins `curve_pair_span_end_chord`/`_side`.
- Two join: `interval_span_chord`, the chord between a periodic span's end
  points, and `interval_span_sense`, the span at the carrier's sup speed.
  Certification's check 2 reads them only where `interval_span_forward` at the
  floor is short of positive (`geom_core::period::Extent::forward_by_arc`).
  Both readings bound the arc from below, so the forward claim keeps its
  direction.

## INSTR addendum (2026-11-10): the large-K gate's flags, read uncapped

A record of one reading. No rule, threshold or wiring changes with it,
and the nightly `large-K lint` step stays pinned red at exit 2
(`work/instr/k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs.md`).

**What was measured.** Main `9fe94da35`, running the dump half of
`scripts/k_probe_sweep.sh`, with the three CSVs linted as the nightly
step lints them. The plain half stops at `assemble_one_local_battery`,
a main red tracked on
`work/onehome/main-red-the-gather-records-one-sample-tier-3-prime-does-not.md`.
That half runs before any dump, so to get a dump at all the plain loop
and its `--check-executed` floor were left out of a scratch copy of the
script. The dump loop itself ran unchanged. The lily and lily_walls
scenes stop at 1e-12 on the stem's pinned kernel limit, so the 1e-12
file carries neither.

```
k-lint: 1e-6:  4271646 samples, 4159 flagged — rule 1: 2167, rule 2: 1992, rule 3: 1992
k-lint: 1e-9:  4255332 samples, 5171 flagged — rule 1: 1830, rule 2: 2565, rule 3: 3341
k-lint: 1e-12: 3767989 samples,  703 flagged — rule 1: 0,    rule 2: 703,  rule 3: 703
```

These are the 2026-11-09 flag counts exactly; only the sample counts
grew. The driver lint (`--gate-rule-1-only`) exits 0 with 342 advisory
flags.

**The split, uncapped.** The CLI prints at most 200 flags per file. The
split below is every flag `k_lint::lint_csv` returns, read by a scratch
binary that links the crate, so no rule was re-implemented. Each cell
is rule 1 / rule 2 / rule 3 flags.

| predicate | shapes | 1e-6 | 1e-9 | 1e-12 | \|m\| |
|---|---|---|---|---|---|
| `bool_spline_region_carrier` | lily_walls | 1106 / 538 / 538 | 720 / 654 / 804 | — | ε … 3.9e-5 |
| `curve_pair_walk_foot_clear` | lily_walls | 504 / 144 / 144 | 522 / 522 / 882 | — | ε … 2.6e-5 |
| `curve_pair_walk_foot_piece` | lily_walls | 252 / 72 / 72 | 270 / 252 / 432 | — | a ×2 ladder |
| `curve_pair_pose_parallel` | lily, lily_walls, projectbox_cutaway, axis_projection, revolves_on_one_axis | 195 / 204 / 204 | 234 / 165 / 165 | 0 / 145 / 145 | `Kε` (in band at `Kε − δ`); `0.342·Kε` |
| `curve_pair_pose_clear` | the same | 84 / 301 / 301 | 84 / 301 / 301 | 0 / 129 / 129 | `Kε` (in band at `Kε − δ`) |
| `curve_pair_pose_tilt` | letterforms, az | 0 / 118 / 118 | 0 / 118 / 118 | 0 / 118 / 118 | exactly `2Kε` |
| `bool_pair_gap` | lily, lily_walls, projectbox_cutaway, tiltedcut, axis_projection, revolves_on_one_axis | 0 / 541 / 541 | 0 / 541 / 541 | 0 / 311 / 311 | exactly `24·ε` |
| `plane_crossing_belly_graze` | lily, lily_walls | 0 / 66 / 66 | 0 / 0 / 66 | — | 2.9169e-5 |
| `link_wedge` | lily_walls | 0 / 8 / 8 | 0 / 0 / 8 | — | 3.8090e-5 |
| `bool_ray_torus_disc` | lily, lily_walls | 14 / 0 / 0 | 0 / 12 / 14 | — | 6.0e-6 to 7.8e-6 at 1e-6; varies with ε |
| `tangent_sector_order2` | lily_walls | 8 / 0 / 0 | 0 / 0 / 8 | — | 8.3336e-6 |
| `bool_conic_quadric_sub_clear` | lily_walls | 4 / 0 / 0 | 0 / 0 / 2 | — | 3.0555e-6 |

`δ` is rounding, from 7e-18 m to 6e-17 m. A dash means the lily was not
recorded at that row.

**Three populations, and where each is routed.**

- **A, ε-coupled pads: `bool_pair_gap` and `curve_pair_pose_{clear,parallel,tilt}`.**
  When the geometric term is zero, the recorded margin is the pad the
  site subtracts or the lever it reads: `24·ε`, `Kε` or `2Kε`. Where
  the pad is exactly `Kε`, rounding decides whether the sample is in
  band or definite, so the same sample moves between rule 1 and rules 2
  and 3 from one ε row to the next.
  - Rule 1: `work/cpair/the-pose-screens-clear-and-parallel-record-minus-k-eps-and-land-in-band-under-k-lint.md`.
  - Rules 2 and 3: the rule (4) fork on
    `work/instr/bool-pair-gap-is-eps-coupled-and-flags-74-rows-per-eps-under-k-lint.md`.
    Every one of these margins sits below rule (4)'s `150·ε`.
- **B, refinement walks: `curve_pair_walk_foot_{clear,piece}` and `bool_spline_region_carrier`.**
  Each halves a reach or a cell and records a sample at every step.
  The stop test takes only `Negative | Zero`, so every walk passes
  through `(ε, Kε)` under rule 1, and records one rule-2 or rule-3 sample
  per decade above it.
  - Rule 1: `work/cpair/lily-walls-curve-walks-decide-24045-margins-in-band-under-k-lint.md`
    and `work/splice/the-spline-region-carrier-walk-records-in-band-margins-by-construction-under-k-lint.md`.
  - Rules 2 and 3: `work/instr/refinement-walks-flag-rules-2-and-3-by-construction-in-the-gated-sweep.md`.
- **C, the lily's fine features, 3 µm to 38 µm.** All are ε-independent
  except `bool_ray_torus_disc`. The 26 rule-1 samples land in band at
  1e-6 only. That is M7-F1's "thin FEATURE headroom" at 1e-6, now under
  rule 1, so the protocol's two checks (dimension, then disposition)
  are the owners':
  - `work/inside/a-lily-wall-ray-reads-the-torus-quartic-disc-in-band-at-1e-6.md`;
  - `work/germ/a-lily-wall-conic-quadric-sub-clearance-of-3-microns-is-in-band-at-1e-6.md`;
  - `work/splice/a-lily-wall-tangent-sector-order2-margin-of-8-microns-escalates-at-1e-6.md`.

(2026-12-06, PR 8458: `curve_pair_pose_parallel` is now
`offset − rate·(L/2 + ρ + 2e)`, with `rate = s` for two lines, so where
the geometric term is zero it records `−2·rate·Kε`. Square corners
record `−2Kε`; the twins at `Kε` become `2Kε`; `0.342·Kε` becomes
`0.684·Kε`, still in band. Conic pairs' plane screen records under
`curve_pair_pose_plane_apart`. The table above is of `9fe94da35`.)

  The definite rows under 4e-5 are the stale floor of
  `work/instr/k-lints-definite-floor-is-read-off-a-retired-predicate.md`.

No k-lint threshold reaches any rule-1 sample: rule 1 reads only the
`outcome` column.

**Why `BASELINE_FLOOR_MARGIN` is not re-cut at this reading.** The
snapshot contract would cut it at P0 of the ε-independent definite
population. Here that P0 is 2.9169e-5 (`plane_crossing_belly_graze`),
which puts the floor near 2.5e-5. Four things say not yet:

1. **Its candidates are unread rule-1 samples.** The smaller
   ε-independent margins in C (3.06e-6, 8.33e-6) are definite at 1e-9
   and in band at 1e-6, and their owners have not yet checked their
   dimension (M7 addendum, 2026-08-05, caveat 1). Counting them would
   put the floor near 2.5e-6, only about 8% above the #99 litmus datum
   of 2.315e-6.
2. **The 1e-12 file lacks the lily.** A baseline cut now cannot carry
   the same ε-independent population at all three rows, which is the
   property the M7 floor was cut on.
3. **P0's premise does not hold.** The M7 argument for P0 rests on an
   empty gap between the zero cluster and the definite bottom. B fills
   that gap with samples at every decade from `Kε` up to 3.9e-5.
4. **It would buy almost nothing.** A floor near 2.5e-5 clears C's 74
   definite rows at 1e-6 and at 1e-9: 148 of the 6036 rule-2 and rule-3
   flags. Rule 1 stays at 3997, and the step still exits 2.

## Census note (2026-11-13): the carrier ladder's plane rows take their modules' prefixes

Not a sweep and not a threshold change — a **rename**, recorded here
because the census is the thing it changes. `[topo.homes]` arm 1 moved
the carrier ladder (`carrier_eq.rs`) and its planar arm (`plane_eq.rs`)
out of `topo::boolean` to `geom-brep`'s root, since neither takes a
`Body` nor an arena key, and a K name's prefix is the module that
decides the margin. The `bool_` prefix named the Boolean, which no
longer decides these. Each name below is one site and one population,
so each is renamed and nothing pools: margins, bands, outcomes and
order are untouched, only the `predicate` column moves, and the census
count is the same on both sides.

| old | new | decided in |
|---|---|---|
| `bool_plane_parallel` | `plane_eq_parallel` | `geom_brep::plane_eq` |
| `bool_plane_orient` | `plane_eq_orient` | `geom_brep::plane_eq` |
| `bool_plane_offset` | `plane_eq_offset` | `geom_brep::plane_eq` |
| `bool_plane_reach` | `carrier_plane_reach` | `geom_brep::carrier_eq` |
| `bool_plane_reach_straddle` | `carrier_plane_reach_straddle` | `geom_brep::carrier_eq` |

The plane reach rows take `carrier_eq`'s own prefix, which their
siblings (`carrier_sphere_reach`, `carrier_cyl_reach`,
`carrier_cone_reach` and their straddles) and the ladder's data rows
(`carrier_sphere_center`, …) already carry. None of the five new
spellings was decided anywhere at the merge base. Three of the old
spellings are in committed snapshots, as the sweeps wrote them:
`bool_plane_parallel` (10928 rows in each `m4-eps-*.csv.gz`, 10977 in
each `m5-eps-*.csv.gz`, 10989 in each `m7-eps-*.csv.gz`), and
`bool_plane_orient` and `bool_plane_offset` (353, 366 and 366 each).
The two reach rows appear in no committed CSV. The committed CSVs and
the addenda above keep the old spellings.

## Census note (2026-11-18): the blend's fold reads pool into the fold's own names

Not a sweep and not a threshold change. Two blend names go, and their
populations **pool** into the names the wedge fold decides the same
quantity under. The verdict log now records what a decision does where
it is taken (a choice or a check, `geom_core::k_stats::Role`), so a
building reader no longer needs a name of its own to be told apart from
tier 3's check of the same reading. The blend reads the fold through
`topo::edge_wedge`, which decides each corner's sign in
`Corner::convexity` and each tangency's end in the fold's material
reads, over the same walk and the same reach as tier 3's check 4. So
each pooled sample is the margin the blend's name carried before:
margins, bands and outcomes are untouched, and only the `predicate`
column moves. Each target population gains the blend's samples.

| old | pools into | decided in |
|---|---|---|
| `fillet3_convexity_sign` | `dihedral_sign` | `geom_brep::Corner::convexity` |
| `fillet3_knife_end` | `material_cusp_side` | `geom_brep::edge_wedge`'s material reads |

The pool moves none of the three witnesses `k-report-data/README.md`
rule 1 names (`volume_backstop`, `props_quad_converged`,
`pm_census_ee_span`): they are other predicates' samples, and no
sample's margin changed. That is an argument from construction, not a
re-taken sweep. So no re-cut is owed. One old spelling is in committed
snapshots, as the sweeps wrote it: `fillet3_convexity_sign` (84 rows in
each `m5-eps-*.csv.gz`, 171 in each `m7-eps-*.csv.gz`).
`fillet3_knife_end`, `dihedral_sign` and `material_cusp_side` appear in
no committed CSV. The committed CSVs and the addenda above keep the old
spelling.

## Census note (2026-11-20): the line × quadric door takes its module's prefix

Not a sweep and not a threshold change — a **rename**, recorded here
because the census is the thing it changes. `[topo.homes]` arm 1 moved
the line × quadric door (the wall, sphere, torus and cone root finders
`point_in_solid`'s ray reads, and the edge × face arm's door over them)
out of `topo` to `geom_brep::curve_face::line_quadric`, and a K name's
prefix is the module that decides the margin. Margins, bands, outcomes
and order are untouched; only the `predicate` column moves. None of the
fourteen new spellings was decided anywhere at the merge base
(`git grep -ohE '"line_quadric_[a-z0-9_]+"' <base> -- crates` finds
none).

| old | new |
|---|---|
| `bool_point_in_solid_denom` (the wall's axis-parallel rung) | `line_quadric_cylinder_axis_parallel` |
| `bool_ray_cylinder_disc` | `line_quadric_cylinder_disc` |
| `bool_ray_sphere_disc` | `line_quadric_sphere_disc` |
| `bool_ray_torus_X`, X in `disc`, `shape`, `depth`, `odd`, `split`, `split_lead` (`geom_brep::rows::LINE_TORUS`) | `line_quadric_torus_X` |
| `bool_line_cone_X`, X in `apex`, `apex_spread`, `lead`, `depth`, `root_slack` | `line_quadric_cone_X` |

Thirteen of these are one site and one population, renamed one to one.
**One is a split, not a rename:** `bool_point_in_solid_denom` was
decided at two sites, the ray's plane arm (`RayRows::denom`, a cosine
levered by the selection's reach) and the wall's axis-parallel rung
(`|d⊥|` levered by the run its caller reads, for a ray and for an edge
alike). Only the second moves; the plane arm keeps the name. Those are
two computations of two quantities, so the split is the census's
population rule, and the old name's count falls by the wall rung's
samples while the new name gains exactly them.

Not renamed: the ray lane's own rungs on these roots, decided in
`topo::solid_contain` (`bool_ray_cone_{lead, disc, nappe, incidence}`,
`bool_ray_torus_incidence`), which read the door's answers and stay
with the ray. Three old spellings are in committed snapshots, as the
sweeps wrote them: `bool_point_in_solid_denom` (9216 rows in each
`m4-eps-*.csv.gz`, 9262 in each `m5-eps-*.csv.gz`, 9274 in each
`m7-eps-*.csv.gz`, the two sites' samples together, which the CSVs do
not tell apart), `bool_ray_cylinder_disc` (6 in each `m5-` and `m7-`)
and `bool_ray_sphere_disc` (1 and 2). The other eleven appear in no
committed CSV. The committed CSVs and the addenda above keep the old
spellings.

## Census note (2026-11-20): the conic × quadric door takes its module's prefix

Not a sweep and not a threshold change — a **rename**, recorded here
because the census is the thing it changes. `[topo.homes]` arm 1 moved
the conic × quadric door (a circle or an ellipse against a sphere, a
cylinder wall or a cone: the arm switch, the first-harmonic arm, the
half-angle ladder and the cone arm's readings through the apex) out of
`topo::boolean::conic_quadric` to
`geom_brep::curve_face::conic_quadric`, and a K name's prefix is the
module that decides the margin. Margins, bands, outcomes and order are
untouched; only the `predicate` column moves. Every one of the
twenty-six is one site and one population, renamed one to one, and none
of the new spellings was decided anywhere at the merge base
(`git grep -ohE '"conic_quadric_[a-z0-9_]+"' <base> -- crates` finds
only fuzz-stream labels, which are not K names).

| old | new |
|---|---|
| `bool_conic_quadric_X`, X in `second_harmonic`, `sub_root_slack` (the module's own rows) | `conic_quadric_X` |
| `bool_conic_quadric_first_X`, X in `noise`, `constant`, `extreme`, `root_slack` (`geom_brep::rows::CONIC_QUADRIC_FIRST`) | `conic_quadric_first_X` |
| `bool_conic_quadric_X`, X in `pole`, `pole_conditioning`, `ladder_noise`, `disc`, `shape`, `depth`, `odd`, `split`, `split_lead`, `sub_clear`, `sub_monotone`, `sub_side`, `sub_width` (`geom_brep::rows::CONIC_QUADRIC_LADDER`) | `conic_quadric_X` |
| `bool_conic_cone_X`, X in `root_slack`, `apex`, `on_surface`, `apex_spread`, `deflated_depth`, `deflated_side`, `deflated_clear` | `conic_quadric_cone_X` |

No committed CSV holds either spelling (`docs/k-report-data/*.csv.gz`,
none of the twenty-six old or new). The addenda above keep the old
spellings (`bool_conic_quadric_sub_clear` in the lily walls table).

## LEVER addendum (2026-12-22): a gathered cone's readings charge the pair, not the cone

**Roster: no name joins or leaves.** Every decision of a gathered cone
(`link_plane`, `link_wedge`, `link_ahead`, `link_arc`, `link_arc_reach`,
and their straddles) charges the distance between the two points it
compares (`link::metric::ConeReading::ByApexes`), where it charged twice
the cone's tie. Its first sample is as it was, but at two extents, each
read at one point and used at another: a parity arc's reference or far
end, at the probe's extent, and an edge-edge site's common line where it
is the other solid's edge. Such an extent is known within the distance
between the two points either way, so an exact one, sampled once, is
sampled at both ends of that range, the common line's also where the two
points read alike (`EdgeReach::placed_at` samples so too: whether an
extent is placed is structure, and logs alike at every scalar). Its
second sample, of the margin moved by the slack, is moved by less. Where
the two leave one point the slack is zero, and the second sample repeats
the first. The same holds of the sides given to the cone and to `partner_side`
(`bool_chord_side`, `enters_material`, `tangent_sector_order2`,
`bool_pierce_sector_side_curved`), read on `Reading::apart`; an edge-edge
site's held face stands at the cone's point, so its slack is zero.

## MOTION addendum (2026-12-24): no rigidity margin is decided

**Roster: the seven `geom_core::RigidCheck::*` names leave.** A rigid
motion is made by a construction, so no door asks whether twelve numbers
are one, and no evaluation logs a rigidity margin. The suites' own door
(`geom_core::test_support::rigid`) keeps the names, in test builds
alone. **A STEP placement joins the axis door's names** where its two
directions are corrected: it then logs the axis's length and the
reference's part square to it. One that stands as stated logs none.

## Census note (2026-12-25): the least on a link asks for a tangent only at a dual

**Roster: no name joins or leaves.** `Link::lowest_on` picked the pieces
nearest its least at every scalar, and used the pick for the least's
tangent alone. It now picks at a scalar that carries a tangent and at no
other. The readings that go are the last ones of a call: `link_offset_tie`
(whether a piece stands at the least's distance, whether the least is an
end, each piece's run), and with them the `link_plane`, `link_wedge` and
`link_ahead` readings that place a foot on its piece.

- At `f64`, `Interval` and `Sym` they are gone: 0 to 47 a call, 11 in the
  mean, over 2,240 segments beside 112 cones at `f64`. What is left of a
  call's record is its old one cut short, except at `Sym<Interval>` over a
  box, where the least's candidates at the segment's ends are now literals
  and decide otherwise.
- At a dual there are more of them, since every candidate that ties for
  the least is read and not the first alone.

The names' other samples are unmoved. A pool of `link_offset_tie` across
this date is not one population: the old one holds the runs of pieces that
nobody differentiates.

## Census note (2026-12-26): a lower bound that shows nothing apart is recorded as `not_shown`

**Roster: no name joins or leaves, and no era is cut.** A test of whether a
lower bound on a distance shows two things apart (DESIGN `[verdicts.apart]`)
now asks one door, `k_stats::decide_apart`. A bound past the band is
`positive`, as before. One short of it was `zero` or `negative`, or
`indeterminate` where it lay between ε and Kε. It is now `not_shown`, which
no rule of k-lint judges. One that is no number is still `invalid`.

| names | what else they ask, recorded as before |
|---|---|
| `SectionLimbRead::{HullValue, HullValueChart}` | |
| `SeparatingRead::Gap` | whether one item lies no higher than another |
| `DepthGapRead::Gap`, `SplitClassifyRead::GateBoxSide`, `SolidPointRead::PastEveryReach` | |
| `SplitClassifyRead::SideFaceReach` | whether a reach runs across the plane |
| `EdgePairPose::{Parallel, Gap, Overlap}` | the router's other readings under these names, and `Overlap` of two arcs |
| `TouchLocusRead::OffTouch` | |

`SectionLimbRead::OnLocus` and `WithinBandRead::Miss` ask the door too, always
at `Interval`, which leaves no sample.

`TouchLocusRead::OffTouch` differs: it recorded every bound short of Kε as
`within`. Its bound was also held at zero from below, and its margin is now the
bound itself, so it can be negative. No other margin moves.

A count of outcomes under these names, or of k-lint's flags on them,
splits at this date: the samples between ε and Kε leave `indeterminate`, and
`OffTouch`'s leave `within`.

## Census note (2026-12-27): two witnesses are gone, and the next era waits for the halving walks

**No era is cut.** The nightly's sweep of 2026-12-27 was read against the
last era's witnesses.

- **Two witnesses are no longer recorded**: `volume_backstop` and
  `props_quad_converged`.
- **`pm_census_ee_span` is now `CensusRead::EdgesSpan`.** Its largest
  zero-classified margin is 1.1102230246251565e-16 at each ε of the sweep
  (run 52098371843, 16 samples). It was 5.32907e-15.
- **The largest zero-classified margin of any name is 9.95e-10 at
  ε = 1e-9**, 99% of the band.

The floor (`BASELINE_FLOOR_MARGIN`) is cut from the empty gap between the
zeros and the least definite margin. The walks that halve a piece until it
settles now record a sample at every scale in that gap, so there is no gap
to cut it from. The era waits on how those steps are recorded:
`work/instr/refinement-walks-flag-rules-2-and-3-by-construction-in-the-gated-sweep.md`.

## Census note (2026-12-27): a step of a search that settles nothing is recorded as `not_shown`

**Roster: no name joins or leaves, and no era is cut.** Three walks halve a
region or a piece until a reading settles it. A reading that settled nothing,
on which the walk only went on, was sampled as `positive`, `negative`, `zero`
or `indeterminate`. It is now `not_shown` (`k_stats::search_step`), which no
rule of k-lint judges and which k-lint tallies by decision.

| names | what stays judged |
|---|---|
| `LinePatchRead::Winding` | the sides of a boundary that was read whole |
| `SplineFaceRead::{PastTheBand, PastTheEnd}`, in a line's walk of a patch | a region whose every coefficient is on one side; one that no coefficient is shown past the band in |
| `EndRunRead::Run`, in the walk of a run's pieces | a piece whose bound settles it at the band's zero |
| `CarrierRead::{PieceClear, PieceClearBy, Piece}`, in a carrier's walk | a piece cleared, and the one that the walk stops on |

A walk that ends in a refusal leaves the first reading in the band's gap that
it rests on judged, as `indeterminate`. Where the walk of a patch or of a run's
pieces gives up with none in the gap, the last reading it set aside is judged as
what it read. A margin that the symbolic tier decided stays `symbolic`. No margin moves, and none joins or
leaves. A count of outcomes under these names, or of k-lint's flags on them,
splits at this date.

## Census note (2026-12-26): the sphere cut-in's span reading leaves

**Roster change: one name leaves.** `BooleanOpsRead::SphereCutSpan` said
which way an arc's parameter rises along its edge, and which of two ends
split on one arc is farther along it. An edge's interval always runs
forward, and the crossing reading hands an arc's crossings over in order
along it, so neither is asked.

`BooleanOpsRead::SphereCutPole` and `InteriorCutRead::Half` gain the
crossings of a sphere face's spline edges, each read for every point within
the crossing's reach.

## Census note (2027-01-02): a line's crossings with a torus are counted on its distance

**Roster: seven names leave and one joins; no era is cut.** The line × torus
door counted a line's crossings on the signs of a quartic, and a ray's were
counted again on the surface. They are counted once, on the line's distance off
the tube where it turns.

| left | joined |
|---|---|
| `line_quadric_torus_X`, X in `disc`, `shape`, `depth`, `odd`, `split`, `split_lead`; `bool_ray_torus_turn` | `line_quadric_torus_turn` |

The new margin is a distance in metres, and there are three a line at most. A
step of the search for a turn is no decision and is not recorded.
