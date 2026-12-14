# Coding: PR 9245 review pair (A, B) at frozen head 356f46240

**Source read, only to settle dedup:**
- `git ls-tree -r --name-only 356f46240953…`, filtered to `rate.rs`. Both reports cite `rate.rs` by bare name, and this finds its path: `crates/geom-brep/src/pcurve_cache/rate.rs`.
- `crates/geom-brep/src/pcurve_cache/rate.rs:696-708` at 356f46240. This settles that A's `rate.rs:702` and B's `rate.rs:704` are the same `unreachable!`, the one in `MapScalar for Pcurve::crossed_to`. Line 702 is its `match`, line 704 is the macro, and the message is "a described image is no fit". Bilateral item 8 rests on this read.

## Fairness
- **Same head:** yes, both name 356f46240.
- **Same brief:** yes.
- **Completeness:** neither report is interrupted or truncated. Both have:
  - a verdict (both NOT-MERGEABLE-AS-IS);
  - numbered findings;
  - claims 1–10;
  - a Style section with a confidence on every item;
  - an executed list and a not-executed list.

  A also has an Isolation section. B states its isolation in one line under "Not executed" and adds a Deviations section.
- **Disclosed asymmetries in method:**
  - **Attribution at main.** A runs slow rows, the ε 1e-12 rows and CI's fuzz seed at main `60b1bd355`. B attributes main's reds to the known GREEN rows and to tracker issues, and lists no run at main.
  - **Slow-set scope.** A picks its slices by grepping `crates/*/tests` for `Pcurve::General`, which reaches files the diff does not touch. B runs the 216 slow-set tests in the diff's files and stops two 540-second `a_bending_carrier` rows before they finish. This is where the extent of bilateral item 1 differs.
  - **Default suite.** A runs the default filter over geom-core, geom-brep, topo, mesh and sweep (13,002 passed). B runs the `ci` profile over geom-brep, topo, mesh and sweep with trip markers (11,606).
  - **The PR's own mutants.** A runs all five. B runs three.
  - **The reviewers' own mutants.** A builds seven in one combined build. B builds two, plus an `admit_net` second-door mutant against the gate.
  - **The gate script.** B runs `from-computed-sites.sh` both clean and mutated. A cites the gate by inspection only.
  - **Coverage tracing.** B puts trip markers on every new fit arm. A traces only `LiftedImage::Beside`'s maker.
  - **ε ladder.** A runs its probes and the PR's rows at 1e-6 and 1e-12. B runs no ε ladder locally.
  - **Run by neither:** the python suite, the demos locally, the full slow set, and a whole-file read of `pcurve_cache.rs` (the style lane's Q8). B also runs neither run-gates.sh nor clippy.
  - **A's own method fault.** Three of A's worktrees shared one target directory, which spoiled one probe pass. A re-ran everything after the fault and checked the compile lines, and says its earlier results had clean compile lines.
- **Verdict: FAIR.** The asymmetries are choices of scope and diligence. A's shared-target fault is disclosed and repaired by A's own re-run under the same method. There is no outage, kill, lost session, or method imposed from outside.

## BILATERAL
1. **Rows still assert that the fitted lane's row is `General`, and it is now `Fitted`.**
   - Sites both name: `m8_4_intersection_iso.rs:524, :877` and `r1_p2_probes.rs:288, :388`.
   - Sites only A names:
     - `step-import …an_off_iso_line_on_a_spline_wall…:213, :320`;
     - `spline_pair_any_carrier…:888`;
     - `a_lofted_cylinder_less_a_ball…:44, :72`.
   - A: finding 1, MAJOR, DEMONSTRATED. The rows are red at head and green at main in A's runs, and the four sweep rows are red in hosted CI.
   - B: finding 1, MAJOR, DEMONSTRATED. The rows are red in hosted CI and in B's local slow run. B's claim 9 also lists them ("the four slow-row asserts").
   - Class: test-gap (stale rows; the suite is red).
   - Merge: every row fails for one cause, a `General` assert on the lane's output that the unit did not update. A finds more instances by grep; B finds the four in the diff's files. B names none of A's four extra rows, and B's claim 1 says STEP import makes only iso rows.
2. **The moved bending fixture escalates at ε 1e-12** (`pcurve_general.rs:325-327` in A, `:327` in B, `general_image(..).expect(..)`). As a result, `a_refused_bending_image_ends_as_the_lanes_gap_at_interval` is red in CI's kernel job.
   - A: finding 1, MAJOR, DEMONSTRATED. CI is red, and A measures the enclosure's hi at 1.43e-12 against a zero of 1e-12.
   - B: finding 1, MAJOR, DEMONSTRATED. CI is red, and B names the escalation `Escalated{GeneralLane, pcurve_map_residual}`. B adds that no GREEN row covers it.
   - Class: test-gap.
   - Split from item 1: both reports put it in finding 1, but its cause is a fixture that depends on the lane admitting at 1e-12, not a stale assert.
3. **The PR body says "see below" for hosted CI, and nothing follows.**
   - A: finding 1 (MAJOR as a whole), BY-INSPECTION.
   - B: finding 1 (MAJOR as a whole), BY-INSPECTION.
   - Class: claim-only.
4. **Every definite joint gap at a fit becomes `PinMiss::FitGap` ("not yet"), so a real discontinuity at a fit is hidden** (`decision.rs:1969` in A, `:1964-1970` in B; B adds `validate.rs:4436`).
   - A: finding 5, MINOR, DEMONSTRATED by the unit's own row: `a_joint_gap_at_a_fit_is_the_lanes_frontier` pins a gap of 0.3 as the frontier (`fitted_arm_rows.rs:122`). A's style item "refusal texts that can be untrue" and its Q6 deviations line say the same.
   - B: finding 2, MAJOR, DEMONSTRATED. The red probe `probe_fit_gap_far_past_every_admitted_fit` has a gap of 1.22 against an envelope of 3.45e-15. B says the same in three more places:
     - a style item (likely): the PR's row "cannot fail in the direction that matters";
     - finding 4: FitGap is reached only by synthetic rows;
     - its Deviations section.
   - Class: code.
   - Merge: one reader and one rule. The style, coverage and deviation lines are all about that reader and its one row.
5. **A stored fit still comes back as `ChartImage::Stated`, and the label, not the arm, picks its refusal** (`mint.rs:483` / `:481-487`, `decision.rs:838` / `:834-839`). So the census row's "relabelled" is not what the code does.
   - A: finding 4, MINOR, BY-INSPECTION. A says the same in claims 2 and 9 and in the label part of its style item "three spellings of 'this is a fit'" (sure).
   - B: finding 3, MINOR, DEMONSTRATED by a probe. In `probe_a_stored_fits_refusal_keeps_its_term_by_the_label`, one fit labelled `Stated` refuses as `FittedLimb{HullSupChart}`, and the same fit labelled `Image` refuses as `NoGeneralLane`. B also has:
     - a style item (sure), "two spellings", which adds that `Stated`'s doc is now false for a fit;
     - a style item (likely): `pcurve_general:315-327` and `a_fits_refusal…` pair one image's refusal with another image's arm.
   - Class: code.
   - Merge: the style items name the same label on the same stored fit. B gives the row pairing as part of finding 3's evidence.
6. **The unit's fit arms are reached by no body, so mutants at them stay green.** Sites both name:
   - the lift stores the `Beside` sum as a `General` net (`joint.rs:206` in A, `:211` in B);
   - the quad lane drops a fit's envelope (`quad_lane.rs:1933` / `:1934`);
   - `RowImage::earned`'s fit-again arm in copy-out;
   - `Trim`'s `fitted` flag is reached only through `fitted_for_tests` (`spline_trim.rs:1004`);
   - the seam's `fitted` flag is set only by hand (`mint.rs:594`, `classify_seam`).

   Evidence:
   - A: finding 3, MINOR, DEMONSTRATED. Seven mutants built together stay green over the default suite, and a trace on the `Beside` maker prints nothing over 42 slow rows. A's style line "the copy-out row asserts the `None` and not that the target fits its own" is the same gap.
   - B: finding 4, MINOR, DEMONSTRATED. B's trip markers show the paths unreached, and its mutants (a) and (b) stay green. B adds that a fit's split is reached only by the slow `split_edge_fitted_rows`.
   - Class: test-gap.
   - Merge: the sites both name are coded once here. A site only one reviewer names is coded apart below, because each site is its own unpinned guarantee.
7. **`fitted: bool` on `SeamFace::Spline` and `Trim` re-encodes the arm as a flag set by hand** (`mint.rs:594`, `spline_trim.rs:1004`).
   - A: style (sure, Q1), as part of "three spellings".
   - B: style (likely, Q7/Q4). B ties the flag's default `false` to its finding 5.
   - Class: code (representation).
   - Split from item 5 (a different spelling at different sites) and from item 6 (item 6 is the missing row; this item is the representation).
8. **`MapScalar for Pcurve`'s `unreachable!` rests on "a described image is no fit"** (`rate.rs:702` in A, `:704` in B). The source read confirms one macro.
   - A: style (unsure, Q2), BY-INSPECTION. A says it is "true today by a check elsewhere".
   - B: finding 6, MINOR, DEMONSTRATED. In probe `probe_a_described_fit_crossed_panics`, `EdgeDescriptionSpec::chart_image(key, stored_fit.clone())` crossed to `Interval` panics. B's claim 9 also lists it.
   - Class: code.
   - The reviewers disagree on whether the macro can fire today.
9. **A second door to `Fitted` compiles, and only `from-computed-sites.sh` stops it in production `src`** (`solved.rs:430`, where `admit_net` is public).
   - A: finding 7, NOTE, DEMONSTRATED. Probe `second_door` works from another crate: a moved net goes through `admit_net` with a local `Listed` and is held as `Fitted`. A also shows a `Fitted` row made through `certify_stated_image` without `certify_general`, and names `TestCertificate::bounding` under `test-support`.
   - B: finding 8, NOTE, DEMONSTRATED. An added `admit_net` caller with a `Listed` impl in `copy_out.rs` turns the gate red (ENTRY ×2). B adds that `certify_general` is `pub`, takes any net, and has no census of its callers.
   - Class: contract-API.
   - Merge: both trace to one gap: which code can make a `Fitted` is guarded by a gate, not by the type. B's `certify_general` line is the same guarantee seen from the sanctioned door.
   - Split from item 10: a different arm and a different door.
10. **`General` can hold a fit's net, and the moved net then maps; clearance builds one in production** (`clearance.rs:5257-5275` in A, `:5260-5274` in B).
    - A: finding 9, NOTE, BY-INSPECTION. A says that inside `injective` such a `General` is not a stated net, and uses it against claim 2.
    - B: finding 8, NOTE, DEMONSTRATED. The "…laundered…" probe shows that `Pcurve::General(Arc::clone(fit.net()?))` compiles, certifies as `General`, and takes `translate` and `map_scalar`. B notes the PR's own rows build `General` the same way, and says the same in a style item (likely, Q5: the census's "by type" closing line is untrue) and in claim 9.
    - Class: contract-API.
    - Divergence: A counts the clearance site against claim 2. B calls it a reading that DL5.3 allows and faults the type instead.
    - Merge: B's style item rests on the same probe.
11. **The compile-fail doctests on `Pcurve` fail only because a bare `Arc` is not an `Admits`, so they would keep failing if the guarantee were lost another way** (`pcurve_cache.rs:566, :579`).
    - A: finding 8, NOTE, BY-INSPECTION. A says this of both doctests.
    - B: finding 8 (a NOTE labelled DEMONSTRATED as a whole) and claim 1. B says it of the second doctest only, and that point is BY-INSPECTION.
    - Class: test-gap.
12. **At `f64`, reads of a `Beside` image add the translation by round-to-nearest and charge no rounding.**
    - Sites: `lifted.rs:66-86` in A (`:65, :78` in B) and `decision.rs:1946-1951` (`:1949` in B). B adds clearance's `point` closure.
    - A: finding 11, NOTE, BY-INSPECTION. By arithmetic, about 4e-15 at three periods.
    - B: finding 9, NOTE, DEMONSTRATED. Measured over 1 to 40 periods: up to 1.38e-14 at eval and 6.2e-15 at a box edge. B's claim 4 says the same.
    - Class: code.
    - Both say the `Interval` readers enclose it.
13. **Copy-out spells "a fit crosses as nothing" twice: `RowImage { pcurve: None }` and `stated_pair_image … map_scalar(..)?`** (B cites `copy_out.rs:272`).
    - A: style (likely, Q1).
    - B: style (likely, Q1). B adds that the `?` drops the whole `StatedImage` with no comment.
    - Class: code (representation).
14. **`certify_general` makes `Fitted`, and its name says otherwise.**
    - A: style (sure, Q5). A extends this to `certify_stated_image` (which now takes a `Fitted`), `RowStretch::NotCarried`, `LaneImage::Fitted` behind `minted_general_refusal`, and `IMAGE_LEVER`.
    - B: style (sure, Q7).
    - Class: contract-API (names).
15. **`LiftedImage::form()` returns the stored row for a `Beside` image under a name that reads as the image** (`lifted.rs`).
    - A: style (likely, Q7). A adds that no caller misuses it today.
    - B: style (likely, Q7). `chart_region`, `spline_trim` and `quad_lane` call it and must remember to add `by`. B's claim 4 adds that `chart_region:2791` reads `form()`, which refuses either way.
    - Class: contract-API.
16. **The lift's translation is spelled again outside `LiftedImage`: `spline_trim` re-derives `k·period` from `row.lift` and ignores `by`** (`spline_trim.rs:902` in A, `:901` in B).
    - A: style (likely, Q1). A adds that a missing period reads as zero where `Deck::lifted` returns `None`.
    - B: style (sure, Q1). B says it is "written about seven times": `lifted.rs`, `decision.rs:1949`, clearance's `row_of` and `row_at_interval`, `quad_lane:1824`, and `spline_trim:901`. B's claim 4 says the same.
    - Class: code (representation).
17. **`mint::computed_foot`'s marker is not discharged** (`mint.rs:1415`, still `owed(an-admitted-fit-is-a-pcurve-arm-of-its-own)`).
    - A: finding 6, MINOR, BY-INSPECTION.
    - B: finding 7, MINOR, BY-INSPECTION. B adds that the gate's CLASS check goes red once the row closes.
    - Class: code (a marker in the source that a gate reads).
18. **The unit files no follow-up for its deviations.**
    - A: style (Q6). "Filed: none" stands beside findings 4 and 6, and the joint-gap choice has no follow-up row.
    - B: Deviations section: "None of these is scheduled."
    - Class: claim-only.
    - Divergence: A calls the joint-gap choice disclosed; B lists it as undisclosed.
19. **A fourth ε 1e-12 sweep row is red on main; the brief's list says three.**
    - A: claim 8, no severity, DEMONSTRATED (A runs the ε 1e-12 rows at main).
    - B: the attribution in finding 1, no severity, BY-INSPECTION (from the tracker's issue on 60b1bd355).
    - Class: claim-only (about main, not the unit).
20. **`curve_face::conic_quadric::in_band_sweep::a_circle_of_radius_1500…` is red on main, a seed-dependent draw.**
    - A: claim 8, no severity, DEMONSTRATED. It fails at main with CI's seed `0x7d6cccf9e7067c18`.
    - B: the attribution in finding 1, no severity, BY-INSPECTION. B calls it a varying-seed fuzzer draw with an issue in work/germ.
    - Class: claim-only (about main).
    - Divergence: A says it is on no list in the brief; B points to a tracker issue.

## UNILATERAL A
1. **The seam's padding makes `Smooth` easier at a fit** (`dihedral.rs:949-964`): `Band::padded` moves the zero threshold out as well as the escalation.
   - A: finding 2, MINOR, DEMONSTRATED. Probes `probe_a_fit_reads_smooth_where_the_stated_read_refuses` and `probe_two_admissible_fit_points_read_two_answers` show it at default ε, 1e-6 and 1e-12.
   - Class: code.
   - B's claim 6 holds that the seam's pad is at least the envelope and does not raise this direction.
2. **The pad is the reader's band, not the stored value's band that DL5.3 names** (`spline_trim.rs:1107`, `dihedral.rs:958`).
   - A: finding 10, NOTE, BY-INSPECTION. A finds no production band that differs.
   - Class: code.
   - Split from unilateral B 5 at the same lines: B faults the duplication, not the band.
3. **Dropping `arrived_fit` in the walk and in tier 3 turns no row red** (`decision.rs:658`, `tier3.rs:492`).
   - A: finding 3, MINOR, DEMONSTRATED (mutant stays green in the combined build).
   - Class: test-gap.
   - Split from item 6 (a site B does not name) and from unilateral B 8 (other sites, where B faults a hard-coded `false`, not a missing row).
4. **The description door's `FitStated` check can be removed and no row goes red** (`certify.rs:5335`; `CertifyError::FitStated` is raised by no row).
   - A: finding 3, MINOR, DEMONSTRATED (mutant stays green).
   - Class: test-gap.
   - B names `FitStated` only as the refusal the door would give (finding 6).
5. **`Body::stated_pair_image` hands a stored fit out as a `StatedImage`, and the census misses this reader** (`euler.rs:3854`).
   - A: claims 2 and 9, no severity, BY-INSPECTION. A says nothing rests on it, because its one reader takes it only for a circle carrier.
   - Class: code.
   - Split from item 5 (a different site) and from item 13 (item 13 is copy-out's spelling of the drop).
6. **Stale prose about fits:**
   - `mesh/src/trimmed.rs:3050`;
   - `crates/geom-brep/README.md:2037`;
   - `mesh/tests/fitted_refusals.rs:1-13`;
   - `geom-brep/tests/pcurve_general.rs:4`;
   - `docs/predicate-dimension-audit.md:455`.

   A: style (sure, Q4), BY-INSPECTION. Class: doc.
7. **The refusal text at `transform.rs:643` says "a fitted image is on an analytic chart" for any `ChartMapRefusal::Admitted`.**
   - A: style (likely, Q5), BY-INSPECTION.
   - Class: doc.
8. **New `unreachable!`s rest on prose** (`chord_join.rs:4052`, `decision.rs:2275`).
   - A: style (unsure, Q2), BY-INSPECTION. A says each is "true today by a check elsewhere".
   - Class: code.
   - Split from item 8: that is the third site A lists, `rate.rs:702`, which B reaches.
9. **The census is a hand-written list in a work row, and nothing reads it.**
   - A: style (sure, Q1), BY-INSPECTION. A notes that one of its rows is already not what the code does (item 5).
   - Class: doc.
   - B's claim 9 lists census misses, each coded at its own item, but does not fault the list as a mechanism.
10. **The fit's arm of clearance's `row_of` and `row_at_interval` has no row; the renamed fixtures `a_stated_net_rows_extent_holds_its_net` and `rate_rows` now cover `General` only.**
    - A: style (unsure, Q3), BY-INSPECTION.
    - Class: test-gap.
11. **`sweep … review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor` is red on main and on no list in the brief.**
    - A: claim 8, no severity, DEMONSTRATED (run at main).
    - Class: claim-only (about main, not the unit).

## UNILATERAL B
1. **Ring placement reads a fit's boundary at the unpadded band.**
   - `spline_trim.rs:1013-1018`: `Trim::of` places the rings before it sets `fitted`.
   - `:1118`: `place_in_cover` never pads.
   - `:962`: `ring_decks` builds its trim with `fitted: false`.

   Evidence:
   - B: finding 5, MINOR, BY-INSPECTION. B's claims 6 and 9 say the same.
   - Class: code.
   - Split from item 6's `Trim` site: A's mutant there is a missing row on the flag that `Trim::of` sets, while B faults the order of ring placement. A's claim 6 holds the trim side sound.
2. **Clearance's allowance is the face's widest envelope, not the band the census names** (`clearance.rs:4128`, `measured_allowance`).
   - B: finding 9, NOTE, DEMONSTRATED (the allowance is measured at 3.45e-15). B also lists it in Deviations.
   - Class: code.
   - Split from item 12: B lists it apart in Deviations, and it is a different quantity. Split from unilateral A 2: a different reader, and a different substitute for the band.
3. **mesh `trimmed.rs`'s `Fitted` arm is reached by no test.**
   - B: finding 4, MINOR, DEMONSTRATED (its trip marker never fires).
   - Class: test-gap.
   - Split from item 6: A does not name this site.
4. **The `split-child-unchecked` mutant's doc says it keeps its parent's certificate, but its body reads the fit over its net's whole domain** (`mutants.rs`, `stated.rs:143`).
   - B: finding 10, NOTE. B gives no evidence kind; it is BY-INSPECTION.
   - Class: doc.
5. **The pad `band.padded(band.zero())` and its `unreachable!` are written twice, and the joint gap takes a third rule** (`dihedral.rs:957`, `spline_trim.rs:1106`).
   - B: style (likely, Q1), BY-INSPECTION.
   - Class: code (representation).
6. **`cover.rs:1791` drops a `Beside` row's step, which abandons the window for any fit off its own sheet.**
   - B: style (unsure, Q6), BY-INSPECTION.
   - Class: code.
7. **`JointElement::lifted` returns `None` for a twin met by a fit, and `lift.rs` reports that as `PinMiss::Discontinuity` / `LiftGap`.** The real cause is that a sphere chart holds no fit.
   - B: style (unsure, Q2), BY-INSPECTION.
   - Class: code.
8. **`arrived_fit` is hard-coded `false` in `decide_plain_joint`, `split_cache` and `turn_element`, and is safe only because `image` is checked too** (`site.rs:230, :1237`).
   - B: style (unsure, Q4), BY-INSPECTION.
   - Class: code.

## Tally candidates
None. Near-misses:
- **Item 1's four rows that only A names** (step-import `:213` and `:320`, `spline_pair_any_carrier:888`, `a_lofted_cylinder_less_a_ball:44/:72`). These are MAJOR, DEMONSTRATED by execution (red at head, green at main), test-gap, and B does not name them; the pair is fair. They fail (c) as coded, because they share one stale premise with bilateral item 1: `General` asserted of the lane's output. If each stale row is counted as its own defect, these four rows meet (a) to (e).
- **Item 4 (FitGap hides a definite gap).** B's MAJOR, DEMONSTRATED, code. Fails (a): A raises it as finding 5, MINOR.
- **Unilateral A 1 (the seam reads `Smooth` more easily).** DEMONSTRATED, code. Fails (a): MINOR.
- **Item 8 (the `rate.rs` panic).** B's DEMONSTRATED, code. Fails (a): it is bilateral (A's style item names the same macro) and MINOR.
- **Unilateral A 3, A 4 and B 3 (unpinned fit arms).** DEMONSTRATED, test-gap. Fail (a): MINOR.
- **Unilateral B 1 (ring placement).** Fails (a) as MINOR and (d) as BY-INSPECTION.
- **Unilateral B 2 (clearance's allowance).** Fails (a): NOTE.
- **Unilateral A 11 (a main red).** Fails (a), having no severity, and (b), being claim-only.

## Severity divergences
- **Item 4:** B MAJOR, A MINOR.
- **Item 8:** B MINOR and DEMONSTRATED; A has a style item (unsure) that holds the macro unreachable today.
- **Item 7:** A sure, B likely (style).
- **Item 16:** A likely, B sure (style).
- **Same severity, different evidence:**
  - item 5 (A BY-INSPECTION, B DEMONSTRATED);
  - item 10 (A BY-INSPECTION, B DEMONSTRATED);
  - item 12 (A by arithmetic, B measured);
  - items 19–20 (A runs them at main; B goes by the record).
- **Same severity, different extent:**
  - item 1 (A names eight stale rows, B four);
  - item 6 (the sites coded apart in the unilateral lists);
  - item 9 (A shows the door compiles from another crate; B shows the gate catches it);
  - item 11 (A both doctests, B the second).

## Counts
- A: MAJOR 1, MINOR 5, NOTE 5 (as A labels them); B: MAJOR 2, MINOR 5, NOTE 3.
- Bilateral items 20; unilateral A 11; unilateral B 8.
