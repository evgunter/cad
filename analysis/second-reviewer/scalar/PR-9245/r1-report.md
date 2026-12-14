# R1's report: PR 9245 at `356f46240953efb27e6388c458946caacd639b32`

Received 2026-12-14T12:17:20Z from `session_013mPGJ49bKULGPDopULeUJh`, copied verbatim below.

---

# Review r1 — PR 9245 at frozen head 356f46240953 (an admitted fit is a pcurve arm of its own)

## Verdict: NOT-MERGEABLE-AS-IS

The arm itself is sound and the five PR mutants red as claimed. But nine rows that pass at main are red at this head, hosted CI concluded `failure` on five of them, and the two representations the unit chose (the `Beside` lift, the `fitted` flags) are unpinned.

## Findings

**1. MAJOR, DEMONSTRATED. Nine rows regress: each asserts the fitted lane's row is `General`, and it is now `Fitted`.** All nine pass at main `60b1bd355` (run there) and fail at the head (run there, clean build).
- In hosted CI run 49262186614 (slow-set job, files the diff edits):
  - `sweep::all m8_4_intersection_iso::an_interior_column_intersection_mints_a_general_image` (`m8_4_intersection_iso.rs:524`) and `::a_degree_two_widening_measures_against_the_oracle` (`:877`);
  - `sweep::all r1_p2_probes::r1_general_image_is_the_measured_column_among_many` (`r1_p2_probes.rs:288`) and `::r1_general_image_is_operand_order_blind` (`:388`).
- In CI's kernel job, ε 1e-12 row: `geom-brep::all pcurve_general::a_refused_bending_image_ends_as_the_lanes_gap_at_interval`. The unit's new fixture (`pcurve_general.rs:325-327`, `general_image(..).expect(..)`) escalates in band at `Interval` (enclosure hi 1.43e-12 against zero 1e-12). It passes at default ε and 1e-6.
- Not run by CI (slow set, files the diff does not touch):
  - `step-import::all an_off_iso_line_on_a_spline_wall_imports_its_general_row::the_tetrahedron_imports_and_its_diagonal_takes_a_general_row` (`:213`) and `::a_jogged_diagonal_keeps_its_general_row` (`:320`);
  - `geom-brep::all spline_pair_any_carrier::a_promoted_line_certifies_where_its_spline_did_on_the_same_image` (`:888`);
  - `sweep::all a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form` (`:44`, `:72`; 6 minutes).
- Reproduce: `cargo nextest run --profile ci --ignore-default-filter -p geom-brep -p sweep -p step-import -E 'test(m8_4_intersection_iso) | test(r1_p2_probes) | test(a_promoted_line_certifies) | test(a_lofted_cylinder_less_a_ball) | test(an_off_iso_line_on_a_spline_wall)'`, and `CAD_TOLERANCE_EPS=1e-12 … -E 'test(a_refused_bending_image_ends_as_the_lanes_gap)'`.
- Class, not instance: I found the four un-run ones by grepping `crates/*/tests` for `Pcurve::General`. The slow sets of editor-core, the demos and the python suite were not run by me or by CI (CI's change filter skipped python, step-export fixtures and viewer).
- The PR body says "Hosted CI is the verification of record: see below" and nothing follows.

**2. MINOR, DEMONSTRATED. The seam's padding makes `Smooth` easier at a fit, not harder** (`dihedral.rs:949-964`). `Band::padded` moves the zero threshold out as well as the escalation.
- Probe `r1_probe_a_fit_reads_smooth_where_the_stated_read_refuses`: a wedge whose levered margin is 1.5 zero thresholds (K = 10) escalates at a stated point and reads `Ok(Smooth)` with `fitted: true`. Holds at default ε, 1e-6 and 1e-12.
- Probe `r1_probe_two_admissible_fit_points_read_two_answers`: a quarter cylinder of radius 1e-2, 1e-3, 1e-4 against the floor, two chart points 0.9 zero thresholds apart in model space, both `fitted: true`: one reads `Smooth`, the other escalates at the arm. So the read is not "what every fit the check admits would" (the field's doc, `dihedral.rs:894-900`). I found no case of `Smooth` against `Transverse`; by inspection the lower arm bounds that.
- The PR's row and mutant test the transverse side only.

**3. MINOR, DEMONSTRATED. The `Beside` lift has no row anywhere, and the readers' fit flags are set by no row.** Seven mutants in eight files, built together, stay green over the default suite of geom-core, geom-brep, topo, mesh and sweep (13000 passed; baseline 13002 with my two probes):
- `Trim::of` never sets `fitted` (`spline_trim.rs:1004`); the PR's row sets it through `fitted_for_tests`.
- `mint::seam_face` passes `fitted: false` (`mint.rs:594`); the PR's row builds the `SeamFace` by hand.
- `Deck::lifted` stores the sum as a stated net, `Placed(General(net moved))`, in place of `Beside` (`joint.rs:206`): the brief's "store a `Beside` sum".
- The quad lane charges a fit's envelope as zero (`quad_lane.rs:1933`).
- The walk and tier 3 drop `arrived_fit` (`decision.rs:658`, `tier3.rs:492`).
- `RowImage::earned` refuses in place of fitting again (`pcurve_cache.rs`, the `(None, Some(lane))` arm).
- A description may state a fit (`certify.rs:5335` removed; `CertifyError::FitStated` is raised by no row).
- Caveats: default filter only, and combined (the sites are disjoint readers). Patch on my branch.
- A trace on `LiftedImage::Beside`'s one maker printed nothing over 42 slow rows, the seam-crossing loft-less-ball boolean among them. So I could not measure a fit off its own sheet on a real body.

**4. MINOR, BY-INSPECTION. A stored fit still comes back as `ChartImage::Stated`, and the label, not the arm, picks its refusal** (`mint.rs:483`, `decision.rs:838`). The census row for `fitted_door` / `certify_walked` says "refusal relabelled as the lane's gap (`minted_refusal` keys on `Fitted`)". `minted_refusal` does key on `Fitted`, but this site never calls it for a `Stated` image. The defect in the row's Evidence section is as it was.

**5. MINOR, DEMONSTRATED by the unit's own row. Every definite gap at a fit is `FitGap`, whatever its size** (`decision.rs:1969`). `a_joint_gap_at_a_fit_is_the_lanes_frontier` pins a gap of 0.3 on a unit chart (`fitted_arm_rows.rs:122`) as "another fit its certificate admits could meet it", ending "not yet". No fit within a band-sized envelope closes 0.3 m, so the text is untrue of that cause, and a real discontinuity at a fit is no longer reported as one. The census said this reader "carries the two rows' envelopes through the chart's sup stretch, or refuses"; it refuses always.

**6. MINOR, BY-INSPECTION. `mint::computed_foot`'s marker is not discharged** (`mint.rs:1415`, still `owed(an-admitted-fit-is-a-pcurve-arm-of-its-own)`). The diff does not touch it and the body does not mention it.

**7. NOTE, DEMONSTRATED. A second maker of `Fitted` compiles from another crate.** `geom_core::solved::admit_net` (`solved.rs:430`) is public and generic, and its certificate roster is "no seal" by its own doc. Probe `r1_second_door` (geom-brep `tests/`): a fit's net moved by `map_points`, entered through `admit_net` with a local `Listed` type, held as `Pcurve::Fitted`; and a `Fitted` row made through `certify_stated_image` without `certify_general`. What closes this is `scripts/gates/from-computed-sites.sh`'s census over production `src`, not the type. Under `test-support`, `TestCertificate::bounding` does the same with no local type.

**8. NOTE, BY-INSPECTION. The two compile-fail doctests on `Pcurve` cannot go red if the guarantee is lost** (`pcurve_cache.rs:566`, `:579`). Both fail E0308 because a bare `Arc` is not an `Admits`. They would fail the same way if a dual's `Admits` gained values or a public map of a fit were added. geom-core's doctests on `admit_net` at a dual are the real pins.

**9. NOTE, BY-INSPECTION. Clearance makes a `Pcurve<Interval>::General` from a fit's net moved by `map_points`** (`clearance.rs:5257-5275`). It lives for the pass only and the body discloses it, but inside `injective` a `General` is then not a stated net.

**10. NOTE, BY-INSPECTION. The pad is the reader's band, not the stored value's** (`spline_trim.rs:1107`, `dihedral.rs:958`). DL5.3 says the stored value's band. They agree while every row is certified at the run's band; `derived_pcurve_of`'s doc (`mint.rs:434`) says a stored row's band may not be the caller's. I found no production band that differs.

**11. NOTE, BY-INSPECTION. At `f64` the translation sum's rounding is charged by spline_trim alone** (`Piece::shifted`'s tracked arithmetic). `LiftedImage::eval` and `chart_box` (`lifted.rs:66-86`, documented "conservative") and `decide_joint_by` (`decision.rs:1946-1951`) add round-to-nearest with no term. By arithmetic, about 4e-15 at three periods of 2π: under 1% of the zero threshold at ε 1e-12. `Interval` readers enclose it.

## Claims
1. **One maker, no values at a dual: held in production, not by type.** Findings 7 and 8. No `From`/`Clone` across scalars found. Persistence: pcurve rows are never serialized (`editor-core/tests/m5_pr6_pcurve_persistence.rs`; CI's app job is green). STEP import yields `Fitted` through the mint (finding 1's step-import rows show it).
2. **`General` holds only stated nets: falsified in two places.** Finding 9, and finding 4 (the `Stated` label on a stored fit is not gone). `Body::stated_pair_image` (`euler.rs:3854`) also hands a stored fit out as a `StatedImage`; its one reader takes it only for a circle carrier, so nothing rests on it.
3. **Nothing maps a fit: held by inspection.** `translate`, `shift_branch(_v)`, `map_affine`, `mirror_v`, `map_scalar` all refuse (the PR's row passes). A dropped fit reaches the finish through `Owed::Faces`; the step-import jog row would show it but is red on its first assertion (finding 1).
4. **The lift: held by inspection, unpinned.** Every reader of the old `LiftedRow.pcurve` reads `image`; quad_lane, spline_trim, clearance and mesh apply the translation. Finding 3 (no row), finding 11 (rounding).
5. **Re-sorted readers: held by inspection.** Before this unit every production fit was a `General`, so each re-sorted reader gives a fit the arm it already had. `speed_bound` is read by the chord pass alone, which sizes steps along the net and certifies the corner at `δ + ε`. The envelope in `quad_lane` is unpinned (finding 3).
6. **Readers of an admitted fit: partly falsified.** Trim side: sound for `In`/`Out` by inspection (envelope decided ≤ zero by `envelope_verdict`, `pcurve_cache.rs:9179`). Seam: finding 2. Joint gap: finding 5.
7. **Mutants:** the PR's five each red their named rows (built and run one at a time). Mine: finding 3.
8. **What moved: falsified.** Finding 1. Coverage that went: a stated `Fitted` at a dual (now untypable, nothing owed) and `map_points` on a fit (nothing maps one). Attribution at main, run by me:
   - main's own: `shell_general_door` ×2; `lift_agreement_rows`' census (CI only, not run by me); the sweep rows at ε 1e-12, which are four test files in CI, not three (`a_cylinder_split_just_off_its_rim_vertex`, `a_rigid_turn_keeps_a_slivers_volume`, `section_end_poses`, `the_football_revolves`);
   - also main's, and on no list in the brief: `geom-brep curve_face::conic_quadric::in_band_sweep::a_circle_of_radius_1500_places_its_roots_within_the_zero_band` (CI kernel job, default ε; fails at main with `CAD_FUZZ_SEED=0x7d6cccf9e7067c18`), and `sweep::all review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor` (slow set, "re-pin it").
9. **Census and sweep: one gap.** My sweep for `if let`, `matches!`, `let … else` and `net()` readers over `crates/*/src` found no production reader the census misses beyond `Body::stated_pair_image` (claim 2). The census's "relabelled" row is not what the code does (finding 4).
10. **`computed_foot`: falsified.** Finding 6.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not done: `pcurve_cache.rs` and `injective.rs` are tens of thousands of lines; I read `lifted.rs`, `stated.rs`, both `fitted_arm_rows.rs` and the `Pcurve` type's section whole.
- **Three spellings of "this is a fit"** (Q1, sure): the arm, `ChartImage::Stated`/`Certified` (`decision.rs:838`), and two hand-set `fitted: bool`s (`SeamFace::Spline`, `Trim`). The bools are derived from the arm by one line each that nothing pins (finding 3). The label now says "stated" of a stored `Fitted`, which `CertifyError::FitStated` says cannot be.
- **Two spellings of the lift's translation** (Q1, likely): `LiftedImage::Beside.by` (`Period::times`, at `T`) and spline_trim's own `f64::from(k) * p` from `row.lift` and its own periods (`spline_trim.rs:902`), which ignores `by` and treats a missing period as zero where `Deck::lifted` returns `None`.
- **`LiftedImage::form()`** (Q7, likely) hands back the stored row for a `Beside` image, so `form().eval(t)` is silently on the wrong sheet. No caller does it today. The fix mints the reader discipline it was meant to remove.
- **`certify_general` makes `Fitted`; `certify_stated_image` takes a `Fitted`** (Q5, sure). Neither name says what it does now. `RowStretch::NotCarried`, `LaneImage::Fitted` behind `minted_general_refusal`, and `IMAGE_LEVER`'s "general image" carry the old word too.
- **`RowImage { pcurve: None }` and `stated_pair_image … map_scalar(..)?`** (Q1, likely): "a fit crosses as nothing" twice, once as an `Option` field and once as a dropped `StatedImage`. The copy-out row asserts the `None` and not that the target fits its own.
- **Stale prose** (Q4, sure; the docs rotted, the code is right): `mesh/src/trimmed.rs:3050` ("`Fitted` refuses typed on every chart"); `crates/geom-brep/README.md:2037` ("a fitted image refusing typed", a ratified page the unit edited 1100 lines above); `mesh/tests/fitted_refusals.rs:1-13` (a header for two refusal arms that no longer exist, over an empty file); `geom-brep/tests/pcurve_general.rs:4` and `docs/predicate-dimension-audit.md:455` (`certify_fitted`).
- **Refusal texts that can be untrue** (Q5, likely): `FitGap` (finding 5); `transform.rs:643` says "a fitted image is on an analytic chart" for any `ChartMapRefusal::Admitted`.
- **New `unreachable!`s resting on prose** (Q2, unsure): `rate.rs:702` ("a described image is no fit"), `chord_join.rs:4052`, `decision.rs:2275`. Each is true today by a check elsewhere.
- **The census is a hand-written list in a work row** (Q1, sure, the stance's trap): it closes an unguarded-reader gap with a list nothing reads, and one of its rows is already not the code (finding 4).
- **Fixture rows renamed to "stated"** (Q3, unsure): `clearance`'s `a_stated_net_rows_extent_holds_its_net` and `rate_rows` now cover `General` only; the fit's arm of `row_of` and `row_at_interval` has no row.
- **Disclosed deviations** (Q6): closing the trim-side issue is better than the brief. Refusing every joint gap (finding 5) is narrower than the census and has no follow-up row. "Filed: none" stands beside findings 4 and 6.

## Executed
- Read: the brief, both standing briefs, the unit row, the implementer brief, PR 9245's body, `[ev]` 9208 and 9223, DL5.2 and DL5.3, the diff's source hunks, CI run 49262186614's jobs and failing logs.
- Built the head; default-filter suite of geom-core, geom-brep, topo, mesh, sweep: 13002 passed.
- The PR's 13 new rows; again with my probes at ε 1e-6 and 1e-12.
- The PR's five mutants, one build each.
- My seven mutants, one combined build, full default suite.
- Slow-set rows at head and at main, ε 1e-12 rows at main, CI's fuzz seed at main.
- One correction to my own method: my three worktrees shared a target directory and cargo reused one's artifacts for another, which spoiled one probe pass. I re-ran everything after it with every crate source touched, and checked each log's compile lines name the right worktree. Results from before it (baseline, PR mutants, the step-import pair) had clean compile lines.

## Not executed
- The whole slow set (only the slices named above); editor-core, demos, tour, python.
- My mutants under the slow set, or one at a time.
- A fit off its own sheet on a real body: I found no fixture that reaches `Beside`.
- Q8's whole-file read.

## Isolation
I read no `analysis/` branch, no other label's branch, nothing on `scalar/orchestrator`, and no PR comment. Rows: `scalar/review-admitted-fit-r1` (two commits, no trailers): the two seam probes, `r1_second_door.rs`, and `review-probes/admitted-fit-r1-mutants.diff`. Its second commit message says "eight mutants"; it is seven mutants in eight files.
