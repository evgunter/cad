PR 9580 (the admission floor) is merged, and this branch holds it with main merged after it. Tier H: a dual review under `docs/SECOND-REVIEWER-PROTOCOL.md`.

U15 (`work/oneround/the-march-keeps-a-state-within-eps-and-lands-with-its-doors-re-posing.md`), on the state `[ev]` PR 9022 agreed, with the door's re-posing built at every door that marches a far pair (ruling (a) on Q3).

## What was built, per site

**The settle** (`ssi/march.rs`, `settle_at`): Newton keeps its lowest-residual state and stops at 1% of ε (`SettleStop::Target`), on a stall of two rounds with no improvement (`Stall`), or at its cap of 8 (`Cap`); a non-finite correction stops it (`NotFinite`), and a state handed in unsettled is read as it stands (`Given`). A state is kept when its `f64` residual is within ε.

**The refusal** (`ssi::Unsettled`): a state not kept refuses carrying its residual, its stop and its band verdict: undecided up to Kε, sign-certain past it (`RefusedArm`). The slab bisection reads only a sign-certain miss as "outside"; every other caller reads the refusal as the march's.

**Deleted:** `Readout`, `SSI_QUADRIC_NOISE_ULPS`, `SSI_SPLINE_NOISE_ULPS`, `SSI_SETTLE_MAX`, the refusal before marching, `SsiError::SettlingUnresolvable`, and the `DOMAIN_SCALE` / `PARTNER_SCALE` endings.

**The five endings** (`SsiError::end`): `StepRefinementFailed`, `EndNotOnLocus`, `CrossingUnmatched`, `MarchShortOfFit` and the `Fit(..)` arms each carry the value they stopped at (where one exists) and stand on its band arm; an ending with no value read stands on `RefusedArm::Straddle`, no single margin and not on the refused side (deviation 1).

**The door's re-posing** (`ssi::pose::Anchor`, one helper for every door):
- the anchor, per axis, is the coordinate nearest zero where every coordinate of the pair's pieces (and a partner's frame origin) is finite and on one side of zero within 1.5× of it, so each subtraction is exact by Sterbenz (asserted); otherwise that axis is read about 0;
- the doors that read about it: `plane_nurbs_ssi`; `pair_section`'s spline × implicit arm (curved and plane partners, the node frames, the cells) and its spline-pair arm; and the two pub readings `topo::offset_derive` reaches, `ImplicitSection::read_about` and `Section::branch_about`;
- the ℝ³ quadric lane (`ImplicitPairR3`) is wholly world-read and unchanged; only `ImplicitChartR2` and `ParametricPairR4` read their march's residuals about the pair's point, even under a world door (raw `Section::of().all()`), their certificates in world coordinates there.

## The write-back rule (a decision of its own)

**What.** A door's results are put on the world grid about its anchor before they are certified, and written back exactly; a write-back that is not exact is a kernel bug and panics. Points are snapped `fl(p + o) − o` (`Anchor::snapped`); enclosures are widened outward to the grid (`Anchor::snapped_box`); every carrier a section certifies is snapped after its last change of control points (the fit, a node's grading, the Hermite candidate: `ends::on_grid`). `Anchor::written_back` is `c + o`, checked by two-sum, and panics if the sum rounds; it never falls back.

**Why.** The certificate is a statement about the carrier it read. Read about the anchor, that carrier must be the world one exactly, or the certified object is not the stored one. Snapping before certification makes the certified and stored carriers one; the panic makes a path that skipped the snap loud: it found two while this was built, a node's grading and the Hermite candidate, both now snapped.

**Where.** `crates/geom-brep/src/ssi/pose.rs` (module doc: "The write-back rule"); its callers in `ssi/ends.rs`, `ssi/enclose.rs` (`centre_and_reach_on`), `pair_section.rs` (`PairSection::written_back`), `pair_section/spline_implicit/cells.rs` and `sweep/critical.rs` (`NodeFrame::on_grid`).

**Where an axis is read about zero** (condition 3): where a coordinate is non-finite, the pieces straddle zero, or they spread past 1.5× of the nearest; and where a partner's frame origin is far from the wall. There every coordinate stands below 3w for w the nearest's magnitude, `c − 0 = c`, nothing is subtracted and nothing is padded (`an_axis_read_about_zero_moves_nothing`).

## Tallies, base against head

The committed meter (`analysis/oneround/verdict-use/apply-meter.py`, then `analysis/oneround/march-state/apply-ending-meter.py`, run by `analysis/oneround/march-state/run-tallies.sh`), profile ci, base `09d0cba2895` against head `6aa559c84` (later head commits change tests only and the merge of main). Decisions by outcome, and endings rendered:

| ε · crate | Zero | Positive | Negative | Indeterminate | Rendered |
|---|---|---|---|---|---|
| 1e-12-editor-core | 25,034,956 | 33,030,170 | 6,660,333 | 94,483 | 60 |
| 1e-12-geom-brep | 1,592,639 → 1,592,669 | 10,869,342 → 10,870,395 | 4,176,518 → 4,176,747 | 2,133,934 → 2,133,968 | 640 → 635 |
| 1e-12-step-import | 1,381,389 | 3,931,041 | 2,380,260 | 28,983 | 2 |
| 1e-12-sweep | 35,088,715 | 72,927,727 | 40,477,194 | 848,748 | 0 |
| 1e-12-topo | 14,926,220 | 27,273,165 → 27,282,613 | 7,710,483 | 5,745,715 → 5,745,867 | 480 |
| 1e-6-editor-core | 25,165,410 | 32,881,098 | 6,563,086 | 104,787 | 60 |
| 1e-6-geom-brep | 1,025,125 | 9,951,405 → 9,952,425 | 3,922,216 → 3,922,462 | 1,371,977 → 1,372,012 | 632 → 635 |
| 1e-6-step-import | 1,352,246 | 3,752,913 | 2,257,039 | 27,908 | 2 |
| 1e-6-sweep | 34,507,995 | 68,239,064 | 37,858,981 | 1,248,367 | 0 |
| 1e-6-topo | 14,175,005 | 35,719,615 | 10,793,608 | 2,128,714 | 480 |
| 1e-9-editor-core | 25,167,768 | 33,070,415 | 6,658,911 | 114,369 | 60 |
| 1e-9-geom-brep | 1,455,455 | 10,241,561 → 10,242,578 | 3,998,142 → 3,998,387 | 1,694,415 → 1,694,450 | 632 → 635 |
| 1e-9-step-import | 1,423,040 | 3,892,899 | 2,321,779 | 29,536 | 2 |
| 1e-9-sweep | 34,869,413 | 70,186,876 | 38,858,027 | 972,912 | 0 |
| 1e-9-topo | 14,471,480 | 23,992,410 | 7,525,126 | 1,553,653 | 480 |

Per test (`verdict-use/tally.py`): topo, sweep, step-import and editor-core tally identically at every ε, test by test, except one topo row at 1e-12 (class 2 below). In geom-brep, 5 / 7 / 6 tests differ at 1e-9 / 1e-12 / 1e-6, every one a row of the march's own, listed below. The totals also count the rows one side alone runs: four renamed `m5_pr7_ssi` rows and two new `ssi::march` rows. Failures are the same on both sides at every ε (sweep `review_copy_out_1::three_dual_interval_bodies_copy_out_to_their_interval_builds`, a stack overflow on main).

## Every decision that moved, classed

**No class newly refuses.** Those that answer differently:

1. **A 10⁴ m sphere × a 4 m strip at ε 1e-12** (`implicit_chart_section::a_very_large_sphere_cuts_the_strip_in_two_arcs`). Refusal → refusal, named → undecided. Base refuses at once by the partner's reach (`SettlingUnresolvable`); head marches and refuses `TubeNotOneArc` undecided: which end of the carrier the arc reaches is not resolved (`EndUndecided`). Both certify at 1e-9 and 1e-6. The wall's points stand 10⁴ m from the sphere's centre wherever it is placed, so no anchor helps. The class is wider than this row: see fix pass 1, item 5.
2. **A torus × cylinder whose stored origin is 1 km up, at 1e-12** (topo `boolean::section_cert_rows::a_far_origin_does_not_make_a_wall_coaxial`). Same answer: `Unmarched` on both sides, probed. Head marches first (9,600 settle decisions); base refused before marching.
3. **Refusal → answer.** The S wall 1 km out at 1e-12 (`pair_section::spline_implicit::sweep::rows::the_probes_pairs_are_classified_in_c5s_order`) answers as its twin at the origin (base: "can settle a state no finer"). The threaded cylinder × plane over a 3e6 m domain traces (`a_domain_no_operand_bounds_traces_where_the_states_lie`; base: refused naming the domain). The plane × cubic wall certifies at 20 to 900 m at 1e-12 (`a_far_plane_wall_pair_certifies_wherever_it_sits_in_the_box`; base: refused from 520 m). The seven in-box rows certify.
4. **Refusal → refusal, another ending.** The quadric pair at 1e8 m, outside the box, refuses by its step budget (base: by scale). A 1e6 m wall refuses at its exhaustiveness accounting (base: by scale).

**Within the march's own rows** (geom-brep unit rows): `MarchRead::SettleResidual` is now read where the march used to refuse before marching (`an_unseeded_run_…`, `refine::tests::a_midpoint_that_does_not_settle_…`, `a_wall_polyline_short_of_the_fit_…`). The endings' renderings moved arm: `CrossingUnmatched`, `EndNotOnLocus`, `MarchShortOfFit`, `StepRefinementFailed` and `Fit` now offer "loosen the tolerance" (undecided) where they read "no way through", and the `SettlingUnresolvable` renderings are gone. A jet row takes 2 steps fewer, as its settle stops at 1% of ε. A far-seed row takes 1 step more.

## The three questions

**Q1, does any door past a build run a march?** Yes. STEP import (`ReadAt::File`) marches through `pair_section` with `SsiLane::marched()` and through `topo::section_near`; its SSI errors reach import only as the Display text of its not-yet endings. step-import is in the tallies at the three ε.

**Q2, are the three endings that are not settles ever rightly definite?** No. `CrossingUnmatched` and the `Fit(..)` arms read no value and stand undecided; `StepRefinementFailed`, `EndNotOnLocus` and `MarchShortOfFit` carry the value they stopped at and stand on its arm. Only the slab bisection reads a failed settle as a fact, and only a sign-certain one.

**Q3, the door's re-posing as a whole.** Built at every door, measured first in three states over the seven poses (the pair moved by (0, d, d); ε 2e-13 at d = 300, 520, 700, 900 and 4e-13 at 520, 700, 900; release):

| Door | Base | March only | March re-posed, certificate in world coordinates | Whole door re-posed (built) |
|---|---|---|---|---|
| `plane_nurbs_ssi` | all refuse at once (settle floor) | the settle refuses the far poses undecided | one-arc ladder at 2e-13; limb 2 undecided after 47–124 s at 4e-13 | all 7 certify, about 0.5 s |
| `pair_section` spline × implicit | all refuse | not measured apart from the next column | refusals after 15–60 s | all 7 carry one fitted arc, about 1 s, carrier = the origin's + (0, d, d) |
| spline-pair `Section` | all refuse at once | 300 m: one-arc refusal after 6.9 s; 520–900 m: `StepRefinementFailed` in 10 ms; 4e-13: one-arc refusal after 7.5–9.2 s | one-arc refusal after 1.8–3.5 s | `branch_about` certifies every pose in 0.1 s, off the crease ≤ 1.1e-13 m; `pair_section` spline pair: one witnessed arc every pose |
| topo `offset_derive` plane × wall | every far pose `SettlingUnresolvable` | ok at 300 @ 2e-13 and 520, 700 @ 4e-13; `StepRefinementFailed` 520–900 @ 2e-13; `RefinementExhausted` 900 @ 4e-13 | `TubeNotOneArc` after 67–96 s; ok 520 @ 4e-13; `RefinementExhausted` 700, 900 @ 4e-13 | all certify, 0.56–0.65 s |
| topo `offset_derive` wall × wall | every far pose `SettlingUnresolvable` | `TubeNotOneArc` / `StepRefinementFailed` | `TubeNotOneArc` after 2–15 s | all certify, 0.1 s |

Every door had the hazard, so each got the whole re-posing. The committed rows are `m5_pr7_ssi::the_seven_in_box_rows_near_the_least_eps_certify_read_about_their_own_point`, `m5_pr7_ssi::the_seven_rows_read_whole_through_pair_section_certify_where_the_pair_is`, `nurbs_nurbs_section::the_seven_rows_read_through_the_spline_pair_doors_certify_where_the_pair_is` and topo `the_offset_door_reads_a_far_spline_pair_about_its_own_point` (two rows); all are in the slow set.

## Mutants

Each is compiled in under `SSI_MARCH_MUTANT` and run in release at ε 1e-9, 1e-12 and 1e-6; each is red at all three.

| Mutant | Site | Rows that kill it |
|---|---|---|
| the settle keeps its last state | `settle-keeps-last` | `ssi::march::tests::the_settle_keeps_its_lowest_state_and_stops_on_a_stall` |
| a state kept within Kε | `settle-keeps-in-band` | `ssi::march::tests::a_state_not_kept_stands_on_its_residuals_arm` |
| a sign-certain refusal below Kε | `settle-certain-in-band` | `ssi::march::tests::a_state_not_kept_stands_on_its_residuals_arm` |
| the re-posing dropped (world anchor) | `world-coordinates` | at the admitted ε (fix pass 1, item 8): the nurbs_nurbs rows through the spline-pair doors and topo's wall × wall row; the plane × wall rows certify in world coordinates too at that ε |
| an ending sign-certain with no value | `ending-certain-unread` | `ssi::ending_tests::each_ssi_ending_is_its_decisions` |

## Deviations

1. An ending with no value read (`CrossingUnmatched`, the `Fit(..)` arms, a `MarchShortOfFit` with gaps off the wall) stands on `RefusedArm::Straddle`, no single margin and not on the refused side; `Straddle`'s doc now states that case beside the two straddling bounds (fix pass 1, item 7).
2. The anchor's margin is 1.5×, inside Sterbenz's 2×, so the exactness assert never stands at its edge.
3. The write-back rule (above) is a decision of its own; witness pads grow by up to ulp(o)/2, the snap's cost (6.25e-14 m at 520 m and past, against 1.2e-15 m at the origin).
4. New refusals: `CARRIER_OFF_GRID` (a fitted carrier with a control point outside the anchor's reach) and `LoopTubeRefusal::OffAnchor` (a cell's box outside it); both arise only for a coordinate far past the pieces the anchor was chosen over (the pose rows use 1e20 m against an anchor 900 m out).
5. The ℝ³ quadric lane (`ImplicitPairR3`, `system.rs:129`) is not re-posed: wholly world-read and unchanged. Filed.
6. Stage 1 of the plane pose classification (the hull and the door's decision, generic `T`) still reads world coordinates. Filed.
7. A partner whose frame origin is far from the wall falls that axis back to zero (the common datum-plane case; `pair_section` has the pivot `plane_nurbs_ssi` lacks). Filed.
8. The re-posed readings mint a fresh chart from the re-posed wall, and only when the anchor is not the world's, so on that path topo's shared chart, and its `WrongLane` pairing check, are bypassed. Why: the shared chart is minted on the wall's world coordinates. A reading about the anchor has to read a chart of the posed wall, or the chart's residuals would carry the far coordinates the re-posing removes. With the world anchor the shared chart is used as before. Filed.
9. The far rows run at the floor's least ε, `geom_core::tolerance::EPS_MIN` (1.37e-12 at K = 10), and at 2e-12, an ε above it; the march's floor row reads `ADMISSION_FLOOR`. Q3's table was measured at 2e-13 and 4e-13, below the floor.
10. `SsiError`'s settle payloads are boxed (`Unsettled.verdict`, `MarchShortOfFit.reading`) to keep the error small.

## Fix pass 1

Head `b948bdfd1`, on the two reviews (both APPROVE-WITH-FIXES) and the orchestrator's `march-state-fix-1.md`. Each item below names what changed and where.

**Blocking**

1. **The rustdoc gate.** The four links are fixed (`cells.rs` `first_on`, `implicit_chart.rs` `SectionSystem::grid`, `certify.rs`). `certify.rs`'s sentence now says what is read: the boundary pass re-poses the midpoint surface about its crossing's anchor and reads `crate::implicit_residual` on it (`boundary.rs` `Partner::settle`). The doc gate's workspace pass (`RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" cargo doc --no-deps --document-private-items --keep-going --workspace --exclude viewer --all-features`, then again with `--bins --examples`) was run locally: both passes clean, and `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` (ci.yml's lint step) prints "doc-gate OK".
2. **`a_wall_too_large_for_its_coordinates_refuses_at_its_accounting`** is sized from the session box, 1e3 × `SESSION_BOX_EXTENT` = 1e6 m at every ε, not from ε. Run at three ε: at 1e-9 and 1e-6 it refuses by its cell budget. At 1e-12 it refuses `FloorUnresolvable { floor: Accounting }`, because ε over the chart's speed (1.1e6 m per chart unit) is below the chart's resolution. The row takes either accounting refusal and its doc says which ε gives which. No in-box row was split out: the 1e3 m wall that certifies at 1e-12 is class 3's refusal → answer, already listed.
3. **The unit's numbers, pinned.** New rows: `ssi::march::tests::a_state_just_past_eps_is_not_kept`, `::the_refusals_arm_turns_at_k_eps`, `::the_slab_bisection_narrows_on_a_certain_stall_and_refuses_an_undecided_one`, `ssi::pose::tests::a_piece_past_the_margin_reads_about_zero_without_panicking` and `::the_partners_origin_re_poses_exactly`.
   - The slab row bisects over a scripted cliff (`Cliff`). Stalls past Kε are read as outside, so the end lands within a bisection of the cliff. A stall within Kε returns `Err(StepRefinementFailed)` and pushes no state.
   - The partner row puts a wall about (300.1, −520.7, 700.3) with a plane origin 700 m off in x. Every axis must re-pose that origin exactly. There is no exactness assert inside `Anchor::about`.
   - Mutants: the reviewers' switches (`probes.patch`'s runtime `REVIEW_MUTANT`, in a scratch worktree of this head), release, over the unit rows of `ssi::march`, `ssi::pose` and `ssi`'s endings:

| Mutant (reviewer) | What it changes | Red at 1e-9 / 1e-12 / 1e-6 | Killed by |
|---|---|---|---|
| `keep-2eps` (2nd) | kept within 2ε | red / red / red | `a_state_just_past_eps_is_not_kept` |
| `r-keep-1.5` (1st) | kept within 1.5ε | red / red / red | `a_state_just_past_eps_is_not_kept` |
| `certain-past-5eps` (2nd) | sign-certain past 5ε | red / red / red | `the_refusals_arm_turns_at_k_eps` |
| `r-arm-1.9` (1st) | sign-certain edge at 1.9·Kε | red / red / red | `the_refusals_arm_turns_at_k_eps` |
| `slab-any-outside` (2nd) | any failed settle read as outside | red / red / red | `the_slab_bisection_narrows_on_a_certain_stall_and_refuses_an_undecided_one` |
| `r-slab-undecided-outside` (1st) | an undecided settle read as outside | red / red / red | the same slab row |
| `r-slab-certain-refuses` (1st) | a sign-certain settle refuses too | red / red / red | the same slab row |
| `anchor-no-partner` (2nd) | the anchor chosen over the wall alone | red / red / red | `the_partners_origin_re_poses_exactly` |
| `r-margin-4` (1st) | anchor margin 4× | red / red / red | `a_piece_past_the_margin_reads_about_zero_without_panicking` (and two other pose rows) |
| `short-ignores-offdomain` (2nd) | `MarchShortOfFit` ignores `off_domain` | red / red / red | `each_ssi_ending_is_its_decisions` (the new roster row) |

Unmutated: 38 of 38 of those rows pass at each ε.

**Behaviour and claims**

4. **One settle.** `PairLane::settle_crossing` now runs through the march's settle: `march::settle_with`, the stop rule over a residual and a correction of its own. `march::settle` is that rule with the system's own min-norm step; the pair lane passes its three free coordinates' step. The bracketed settle (`section::settle_by`) keeps its own iteration, and `SettleStop`'s doc now states both settles' meanings. `Stall` is two Newton corrections without improvement, or a bracket shrunk to adjacent floats. `Cap` is `SSI_NEWTON_ITERS` corrections, or the bracketed settle's fixed count. Every rendering of a `SettleStop` is now true for both.
5. **The classes, corrected** (amends "Every decision that moved"):
   - **Class 5, a two-round stall.** Starts that base's eight corrections settled, more than 2 cm off the locus on metre-sized pairs, head now refuses (sign-certain stalls). The second review measured up to 1,599 of 40,000 lattice starts per system (sphere × wavy wall), and none at or under 2 cm. A marched predictor or a subdivision seed does not start that far off, and no suite row moved this way.
   - **Class 1 is wider.** At ε 1.37e-12 an 800 m sphere and a 600 m cylinder against a 1 m strip, both in the box, take the 2 s `TubeNotOneArc` refusal at every pose; base refused them at once. It is refusal → refusal, and it reaches ordinary large radii. A partner origin far from the wall reads about zero (deviation 7, now filed), so re-posing does not help them.
   - **The meter's reach.** `run-tallies.sh` counts only the fast set of five crates at three ε. It does not see the slow set, the demos, the Python suite, ε 1.37e-12, or the keep and the stops (f64 branches, not band decisions).
   - **Class 6, the new slab refusal.** A slab bisection point whose settle stalls in (ε, Kε] now refuses the march (`StepRefinementFailed`), where base read it as outside. It is measured by the new slab row; no suite row reaches it (both reviews: the two slab mutants pass every geom-brep and topo ci row).
6. **R3 lane, corrected** (deviation 5 and "a march on world operands"). The ℝ³ quadric lane (`ImplicitPairR3`, `system.rs:129`) is wholly world-read and unchanged. Only `ImplicitChartR2` and `ParametricPairR4` read their march's residuals about the pair's point, and they do so even under a world door. Filed: `work/oneround/the-r3-quadric-lane-reads-a-far-pair-in-world-coordinates.md`.
7. **Deviation 1, made true.** `Fit(..)`, `CrossingUnmatched` and an off-wall `MarchShortOfFit` stand on `RefusedArm::Straddle`. No "undecided, no value" arm exists, so `Straddle`'s doc (`recourse.rs`) now states both of its cases. In the first, two sound bounds straddle the band. In the second, the reading has no margin of its own (an approximation's limit, showing neither a miss nor none). Its handling was already that: the lever with no size, not on the refused side. `certify.rs`'s `StatedImageUnsettled` already stood there on base. No new variant is needed, so nothing is filed. Deviation 1 reads: "An ending with no value read (`CrossingUnmatched`, the `Fit(..)` arms, a `MarchShortOfFit` with gaps off the wall) stands on `RefusedArm::Straddle`, no single margin and not on the refused side."
8. **The seven rows at admitted ε.** Every seven-row test now runs at ε 1.4e-12 (300, 520, 700, 900 m) and 2e-12 (520, 700, 900 m); `EPS_MIN` replaces them once 9580 lands. **Corrected in fix pass 2:** this pass's disclosure that plane × wall re-posing had no measured hazard at an admitted ε was false. Its 22 cases moved one cubic wall along a few directions; both reviews then found plane × wall poses in the box that refuse their tubes in world coordinates at 1.4e-12 and 2e-12 (fix pass 2, item 1). Those poses are now rows, and red under `world-coordinates`. Under the same switch at the admitted ε the spline-pair row (`nurbs_nurbs_section`) and topo's wall × wall row go red (from 520 m at 1.4e-12, `TubeNotOneArc` undecided), so the `world-coordinates` mutant is now killed by those two rows; the plane × wall seven-row tests do not claim it.
9. **The far rows, tightened.** Both m5 seven-row tests hold the carrier at a tenth, a half and nine tenths of its span within 2ε of the moved plane (its residual) and of the moved wall (its foot's distance, `NurbsSurface::project`). Before, they held it within 1 m and within 1e-9 m.

**Disclosed and filed**

10. **Off-anchor spellings** (deviation 4, widened). One condition, a value outside the anchor's reach, has four endings:
    - a fitted carrier ends `CARRIER_OFF_GRID`;
    - a cell ends `LoopTubeRefusal::OffAnchor`, a kernel defect;
    - a node frame refuses as `Pinched { NODE_BOX }`;
    - a witness: `Box3::centre_and_reach_on` answers `None`, and its callers drop the witness silently, which is not fail-loud.

    No in-box pair reaches any of them. Filed: `work/oneround/an-off-anchor-reading-ends-four-ways-and-a-witness-off-the-anchor-is-dropped-silently.md`.
11. **The node's snap widens before its width is checked.** `NodeFrame::on_grid` snaps the node's box outward before `listed` checks its width. The outward snap moves each end by up to one ulp of the anchor, so the box widens by up to two: a node that was within ε by less than that now refuses, up to 2.27e-13 m at 900 m.
12. **`SeedRefinementFailed` is a sixth stopped-short ending.** It carries its settle's `Unsettled`, but its ending, `SEED_RECOURSE`, ignores the arm. `march_seeds` (`ssi.rs` l.4269) and `closed_loops` (`handle.rs` l.288) `continue` on it whatever its arm, so an undecided seed is dropped and left for the exhaustiveness accounting to notice.
13. **Deviations 5–8 filed**, each with its schedule. Deviation 7 covers the common datum-plane case; `pair_section` already has the pivot that `plane_nurbs_ssi` lacks.
    - `work/oneround/the-r3-quadric-lane-reads-a-far-pair-in-world-coordinates.md`
    - `work/oneround/stage-one-of-the-plane-pose-classification-reads-a-far-wall-in-world-coordinates.md`
    - `work/oneround/a-plane-whose-origin-is-far-from-its-wall-is-read-about-zero-on-that-axis-by-plane-nurbs-ssi.md`
    - `work/oneround/a-re-posed-reading-mints-its-own-chart-and-bypasses-the-shared-charts-lane-check.md`
14. **Small fixes.**
    - `march.rs`'s `MUTANT_SITES` doc names the real rows instead of `tests/march_state.rs`.
    - The unit row reads `status: dispatched`, without `blocked_on`.
    - A roster row `march short of fit, missed off the wall` pins the `off_domain` clause: a miss beside a gap off the wall ends undecided (`ssi::ending_tests::each_ssi_ending_is_its_decisions`).
15. **Not taken**:
    - `mutant()` and `MUTANT_SITES` stay `pub` (`#[doc(hidden)]`), the house pattern of `geom::one_foot`, `geom::projection_policy` and `topo::spline_trim`;
    - the two types named `Unsettled` (`ssi::Unsettled`, `roots::Unsettled`) stay;
    - the residual is still evaluated twice per settle round;
    - the anchor is still re-derived per crossing.
16. **Filed, or found filed:**
    - `work/oneround/three-pair-section-node-rows-take-forty-cpu-minutes-each-at-1e-12.md`;
    - `pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound` is a fuzz counterexample search already filed (`work/green/main-red-a-cone-sections-form-leaves-its-bound-at-a-wide-cones-far-level-section.md`; varying seeds: `work/ciw/a-pr-gate-runs-varying-seed-fuzz-rows-that-fail-on-main.md`), so its one red at 1e-12 is that issue's.

**Local runs at this head**

- **The march's unit rows and the new rows**, release, at 1e-9, 1e-12 and 1e-6: 45 of 45 pass at each ε. The set is the `ssi::march`, `ssi::pose` and `ssi` endings unit rows, the five seven-row tests, the wall row and topo's two rows. The wall row was red at 1e-12 on its first run; item 2's widening fixed it.
- **The slow rows of every edited file** (`scripts/slow_set.py --new-expr`, 279 rows in geom-brep and topo), release, profile ci:
  - 1e-9: 279 of 279 pass.
  - 1e-12: 276 of 276 pass. The three `pair_section` node rows were left out (item 16; about 40 CPU-minutes each, base and head alike).
  - 1e-6: 274 of 279. All five reds are main's: four are filed main reds (`circle_lane_rows::a_circles_projected_envelope_covers_its_residual`, `ellipse_lane_rows::an_ellipses_projected_envelope_covers_its_residual` and `rest_rows::an_arc_that_dips_past_the_walls_rim_between_two_nodes_is_refused_at_limb_2`, in `work/green/main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c.md`; `props::quad::trimmed::tests::the_rational_arm_holds_the_reference_across_charts_and_regions`, in `work/green/main-red-the-rational-arms-reference-row-escalates-an-end-at-1e-6.md`). The fifth, `m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature`, is red with the same text on the merge base `0f447bee6`. Nothing named it, so it is now filed: `work/oneround/main-red-a-branch-beside-a-close-crossing-refuses-its-tube-at-1e-6.md`.
- **geom-brep and topo, profile ci**, release: 8,506 of 8,506 pass at each of 1e-9, 1e-12 and 1e-6.
- **Clippy** (`--workspace --exclude viewer --all-targets --all-features -- -D warnings`): clean. **fmt**: clean. **Gates** (`scripts/run-gates.sh`): green. **`python3 scripts/work.py lint`**: ok.
- **Not re-run at this head**: sweep, step-import and editor-core's ci (run at the frozen head, as listed above); the Python suite; the tallies.

## Fix pass 2

Head `0208495e30`, on the two delta reads (both APPROVE-WITH-FIXES, no MAJOR) and the orchestrator's `march-state-fix-2.md`. One push on top of `d13de378e8`. Mutants below are runtime switches in a scratch worktree of this head (the reviewers' `REVIEW_MUTANT` pattern; never committed). `world` is the runtime twin of `SSI_MARCH_MUTANT=world-coordinates`, the same early return in `Anchor::of`.

1. **Plane × wall re-posing has a measured hazard, and two rows now show it.** Fix pass 1's item 8 said that no plane × wall fixture in the box fails in world coordinates at an admitted ε. That was false, and item 8 above is corrected. Both reviews' fixtures are now rows. Each passes unmutated and is red under `world`:
   - `m5_pr7_ssi::a_plane_grazing_a_far_wall_certifies_read_about_its_own_point`: a plane tilted toward the wall's own normal, (−0.3, 1, 0.1), through the cubic wall's middle, with the pair moved by (0, d, d). At ε 1.4e-12 (900 m) and 2e-12 (990 m), `plane_nurbs_ssi` certifies one branch, within 2ε of both moved surfaces. Under `world` it refuses `TubeNotOneArc` (undecided) at its first case, 1.4e-12 at 900 m. A row stops at its first failure, so this run does not show the 2e-12 case red; the first delta report measured both.
   - `implicit_chart_section::a_far_plane_across_the_folded_strip_certifies_read_about_its_own_point`: the plane z = 0.35 across the folded strip, both moved by (300.1, −520.7, 700.3), at ε 1.4e-12 and 2e-12. Three doors each certify the two lines: `plane_nurbs_ssi`, `ImplicitSection` read whole, and `pair_section` read whole. Each branch of the first two lies within 2ε of both moved surfaces. Under `world`, `plane_nurbs_ssi` refuses `TubeNotOneArc` at 1.4e-12.

   **The hazard, named:** read in world coordinates, a far plane × wall pair whose plane grazes the wall, or cuts a folded wall, refuses its tube, undecided, at the least admitted ε. The grazing pose takes about 30 s to refuse; the strip takes about 4.5 s. Re-posed, both certify. The seven plane × wall rows themselves certify either way.

   `SEVEN_ROWS`' doc, topo's header and the unit row now say this. The unit row's sentence "Landed without the re-posing, seven in-box rows near the least ε would trade today's instant refusal for a slow undecided one" predated the ε move. It now gives the measured refusals at 1.4e-12 and 2e-12. No other test doc repeated the claim.

2. **The slab row's narrowing can fail now.** The cliff is at x = 0.3, off every midpoint. The first midpoint, ½, lies past the cliff and stalls sign-certain, so the bracket's high end comes down onto the cliff. `r-slab-certain-inside`, a sign-certain stall read as inside, is red. The three march unit rows (`a_state_just_past_eps_is_not_kept`, `the_refusals_arm_turns_at_k_eps`, the slab row) now take the run's band (`Band::linear(Tol::witness())`) instead of a fixed `Band::new(1e-9, 1e-8)`. So "red at three ε" is now three separate runs, not one result printed three times.

3. **The partner is pinned at its five doors.** `Anchor::partner` now checks by two-sum that the partner's origin re-poses exactly, and panics otherwise: a door that chose its anchor without the partner's origin is a kernel bug. Every caller of `partner` hands `of_net` that origin (`ssi.rs` `plane_nurbs_ssi_within`, `system.rs` `ImplicitChartR2::new`, `implicit_chart.rs` `read_about`, `boundary.rs` `Partner::settle`, `spline_implicit.rs` `posed`).

   New row: `implicit_chart_section::a_far_planes_origin_is_re_posed_with_its_wall_at_every_door`. The far strip is cut by z = 0.35, with the plane's frame standing on x = −400.3, 700 m across zero from the wall. The row certifies the two lines at the run's ε through `plane_nurbs_ssi`, `ImplicitSection` read whole, `ImplicitSection::read_about` at a seed, and `pair_section`. It also checks its own precondition: about the wall's own x (298.1), the origin's subtraction rounds.

   Under `door-no-partner` (all five doors hand `of_net` no partner), and under each door's own switch, the row panics at the new assert. The message shows the door's own operands: `ssi`, `chart` and `pair` panic on the world origin [−400.3, −520.7, 700.65] about [298.1, −520.2, 700.4]. `system` and `boundary` panic on the already re-posed origin [−400.3, −0.5, 0.25] about [298.1, 0, 0], one door further in.

4. **Notes.**
   - The keep row probes 1.05ε; `keep-1.1eps` is red.
   - Item 11's figure is corrected above. The outward snap moves each end by up to one ulp of the anchor, so a node can widen by two ulps: up to 2.27e-13 m at 900 m.
   - `a_far_plane_wall_pair_certifies_wherever_it_sits_in_the_box` runs at 1.4e-12 and 2e-12, no longer at 1e-12. Under `world` it is red only through its 1e8 m case, which is outside the box. At 1.4e-12 that case refuses `TubeNotOneArc` instead of `RefinementExhausted`. Its in-box cases certify in world coordinates at 1.4e-12.
   - `.config/nextest.toml`'s far-row timings are re-measured at this head, and the three new rows are listed with them. `check-slow-set-names.py` over a geom-brep and topo listing: no dead entry. The rows now fix their own ε, so the old "ε 1e-9" figures no longer applied. All three new rows cost over 0.25 s run alone, so they join the slow set beside the seven rows.
   - **The seven-row list has one home in geom-brep:** `tests/shared/tol.rs`'s `FAR_ROWS`, read by `m5_pr7_ssi.rs` and `nurbs_nurbs_section.rs`. topo's `ROWS` stays a copy, because a test of another crate cannot reach geom-brep's test support. Its header says so and names the original. (Fix pass 3 gives the ε pair itself one home too; see there for what the move to `EPS_MIN` edits.)
   - The wall row's doc now places the floor's refusal up to 1e-10 and the cell budget from 1e-9. The row matches on ε: `FloorUnresolvable { Accounting }` only below 1e-9, `CellBudget` only above 1e-10.

**Mutants at this head** (release, scratch worktree; each row named is the one that goes red):

| Mutant | Red at 1e-9 / 1e-12 / 1e-6 | Killed by |
|---|---|---|
| `keep-1.1eps` | red / red / red | `a_state_just_past_eps_is_not_kept` |
| `keep-2eps` | red / red / red | the same |
| `r-slab-certain-inside` | red / red / red | `the_slab_bisection_narrows_on_a_certain_stall_and_refuses_an_undecided_one` |
| `slab-any-outside` | red / red / red | the same |
| `slab-certain-refuses` | red / red / red | the same |
| `door-no-partner` (all five) | red / red / red | `a_far_planes_origin_is_re_posed_with_its_wall_at_every_door` |
| `door-no-partner-ssi`, `-system`, `-chart`, `-boundary`, `-pair` (one door each) | red / red / red, each | the same |
| `world` | red / red / red | the folded-strip row, the grazing row, the far plane × wall row (its 1e8 m case), the spline-pair seven rows, topo's wall × wall row, three pose unit rows (`a_far_piece_is_read_about_a_coordinate_of_its_own`, `an_axis_read_about_zero_moves_nothing`, `the_partners_origin_re_poses_exactly`); at 1e-12 also the partner row |

Unmutated, the same switches inert: 20 of 20 of the rows above pass at each ε.

**Runs at this head**

- New and edited rows (march and pose unit rows, the strip, grazing, far plane × wall and wall rows, the seven-row tests, topo's two rows), committed tree, release: 20 of 20 at 1e-9, 1e-12 and 1e-6.
- Every row of every edited test file, slow ones included (`m5_pr7_ssi`, `nurbs_nurbs_section`, `implicit_chart_section`, topo's far-door file, `ssi::march`, `ssi::pose`), release, `--profile ci --ignore-default-filter`: 137 of 137 at 1e-9 and at 1e-12.
- geom-brep and topo `--profile ci` at 1e-9: 8,553 of 8,553.
- clippy (`--workspace --exclude viewer --all-targets --all-features -- -D warnings`): clean. `cargo fmt --check`: clean. `scripts/run-gates.sh`: all OK. `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`: "doc-gate OK". `work.py lint`: ok (one warning, on a `boxfinish` item this PR does not touch).
- Not taken: NOTE 2 and d1's NOTE 5 (a settle's stop attached to a residual re-read elsewhere, in `boundary.rs` and `pair.rs`), which predate this PR. Style 8, a pose row that branches on `mutant("world-coordinates")`, is kept as the two older pose rows have it.

9607 still merges after 9580; the rows' move to `EPS_MIN` is in "On the floor" below.

## Fix pass 3

Head `52274bd133`, on the two confirming reads of fix pass 2: R2 APPROVE with three NITs; R1 APPROVE-WITH-FIXES with one MAJOR and four NITs. One push on top of `70def9a087`.

1. **MAJOR 1: a non-finite origin refuses typed again.** Fix pass 2's assert in `Anchor::partner` checked every axis. `Anchor::of` leaves an axis at zero when a coordinate on it is not finite, and `exact(NaN|inf, 0)` is false. So a far plane with one poisoned origin coordinate panicked at `plane_nurbs_ssi` and `ImplicitSection::read_about`, where before it refused `OperandNotFinite`.
   - **The fix:** the assert now skips any axis the anchor reads about zero. On such an axis nothing is subtracted, so there is nothing to check, and a non-finite coordinate stays as it is. The door's own finiteness check then refuses it, as `Anchor::of`'s doc says. `partner`'s doc now says the same, so the two docs agree.
   - **Why not a check at each door before posing:** that would be five more copies of a check the doors already make, one per caller of `partner`. And a sixth door that forgot it would panic again with the wrong message. The assert still covers what it is for: on every axis the anchor reads about a point of its own, every coordinate is finite (`Anchor::of` anchors an axis only then), and a finite origin that does not re-pose exactly still panics. The partner row is still red under `door-no-partner`; on its x axis the anchor is the wall's 298.1, not zero.
   - **New row:** `implicit_chart_section::a_far_plane_with_an_origin_coordinate_not_finite_is_refused_typed_at_every_door`. The far folded strip is cut by z = 0.35, with the plane origin's x or y set to NaN or infinity (four cases). `plane_nurbs_ssi`, `ImplicitSection` read whole and `read_about` each refuse `OperandNotFinite`, and `pair_section` refuses typed. It takes 0.007 s, so it stays in the fast set. With the previous all-axes assert restored locally, the row panics at that assert: "a partner's origin is re-posed exactly about its anchor: [NaN, -520.7, 700.65] about [0.0, -520.2, 700.4]". With `plane_nurbs_ssi` handing `of_net` no partner (a local edit, restored), the partner row still panics at the new assert: the x axis is anchored at 298.1, not zero.

2. **NITs.**
   - **The admitted ε pair has one home:** `tests/shared/tol.rs`'s `ADMITTED_EPS`. `FAR_ROWS`, the far plane × wall row, the grazing row and the strip row read it, and the prose no longer restates the numbers (`tol.rs`, topo's header). The move to `EPS_MIN` edits `ADMITTED_EPS` and topo's copied `ROWS` ("On the floor").
   - **The strip row takes the run's K:** `Band::linear_at(Tol::witness(), eps)`, not `Band::new(eps, 10ε)`.
   - **No unit row assumes K = 10 any more.**
     - The arm row probes 0.95·K·ε and 1.05·K·ε, with K read off the run's band.
     - The slab row's sign-certain stall is 2K·ε, and its undecided stall sits halfway from ε to K·ε.
   - **Doc lines:** `unit_ctx`'s doc line is back on `unit_ctx`.
   - **nextest timings:** the three new rows' figures were measured at opt 1, as the comment says. Run alone at opt 1 they take 21.4 s, 6.8 s and 3.4 s, so the comment now gives those, plus a release figure. R1's 3.1 s, 1.2 s and 0.6 s are a release build.
   - **The mutant table's `world` row** now names its three pose unit rows.
   - Not taken: R1's style note on the third copy of the "on both surfaces within 2ε" loop. The helper is tied to `moved_plane_wall(d)`, and the two new rows build other pairs.

**Runs at this head** (dev profile, `--profile ci`):
- Touched rows, `--ignore-default-filter`: the march and pose unit rows, every `implicit_chart_section` row, the grazing, far plane × wall and seven-row tests, and topo's two rows. 27 of 27 pass at 1e-9, 1e-12 and 1e-6.
- geom-brep and topo at 1e-9: 8,570 of 8,570.
- clippy (`--workspace --exclude viewer --all-targets --all-features -- -D warnings`): clean. `cargo fmt --check`: clean. `scripts/run-gates.sh`: all OK. `work.py lint`: ok (the same unrelated warning).

## Fix pass 3, last commit

Head `34dbfce627`, on R1's second confirming read (APPROVE, no MAJOR; `review/PR-9607/confirm-2.md`).

1. **R1's MINOR 1 is filed, not fixed here:** `work/green/pair-section-answers-no-section-for-a-plane-whose-origin-is-infinite-along-its-normal.md`. `pair_section` answers no section for a plane whose frame origin is ±inf along its own normal. The hull refuses only a NaN height, so the infinite heights read as Apart (`spline_implicit.rs` `hull` l. 384–399, `classified` l. 753–754). It predates this PR and is the same on the merge base. The new row's doc now says what it covers for `pair_section`.
2. **The non-finite-origin row covers every variant it names.** It runs each axis (x, y, z) × NaN, +inf and −inf, and every pair of axes × those three values: 36 origins. `plane_nurbs_ssi`, `ImplicitSection` read whole and `read_about` each refuse `OperandNotFinite`. `pair_section` refuses `DegenerateOperand` on all but the two z = ±inf single-axis cases, which the row leaves out and cites to the filed issue.
3. **`Band::linear_at` everywhere a band is built at a fixed ε with the run's K:** `m5_pr7_ssi.rs` `band_at`, `nurbs_nurbs_section.rs`'s spline-pair seven rows, and topo's far-door helper. These are the same bits as before, in one spelling now.

Runs (dev, `--profile ci --ignore-default-filter`): every row of `implicit_chart_section`, `m5_pr7_ssi`, `nurbs_nurbs_section` and topo's far-door file. 108 of 108 at 1e-9 and at 1e-12; 107 of 108 at 1e-6, the one red `m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature` ("not proved one arc" at gap 1e-4), the main red filed in fix pass 1 (`work/oneround/main-red-a-branch-beside-a-close-crossing-refuses-its-tube-at-1e-6.md`). clippy (`--workspace --exclude viewer --all-targets --all-features -- -D warnings`): clean. `cargo fmt --check`: clean. `work.py lint`: ok.

## On the floor

On `oneround/march-state-floor`, a side branch from `34dbfce627`, so this PR's diff stays its own until PR 9580 lands. The branch merges the floor's work-in-progress branch (`oneround/ev-admission-floor-wip` at `c11e6f26e8`, which holds main as of `157b0ba029`), then main at `7f0c81b154`, then the floor's merged branch at `cf271f6077`, which holds main at `0e1abbc94e`. That last merge had one conflict, `geom-brep`'s list of `ssi` exports, which keeps both sides' names. Merges only.

**Conflicts that were more than text:**
1. **The one image function (`sectarms`) against the march's feet.** Main's floor takes each branch's wall images from `carrier_image`, and `SectionSystem::feet` goes. The march's deletions stand: the settling refusal (`SsiError::SettlingUnresolvable`, `SettlingRefusal`, `ReachBound`) and its exports. `SsiError`'s arm table renumbers to 55: the floor's three new arms are kept, and the deleted one is dropped. Every carrier passes `on_grid` before its images are taken: the fit, a node's grading, and the Hermite candidate.
2. **A new sibling: the floor's known side row** (`Ends::certified_row`, `KnownRow`). It certified its row carrier as it stood. It now passes `on_grid` too, as `on_grid`'s rule says every certified carrier does.
3. **`witness` split in two** (`witness` and `witness_window`). The split keeps the re-posing's grid: `bracket((net, grid), …)`.
4. **Main's boundary settling read `ImplicitForm::residual`**, which this PR deletes; the pass reads the re-posed partner. `certify.rs`'s doc keeps that reading and gains main's cone half-angle. Main's cone partner is re-posed by `Anchor::partner` (its frame's origin), at all five doors.
5. **Main's one-arc walk against a far pair read whole in world coordinates.** The walk is main's (`ssi/one_arc.rs`, SECTARMS, 2026-12-22 and 23); the floor's branch brought it in with main at `157b0ba029`. `ImplicitSection::of(..).all()` re-poses only its march and certifies on the world operands. On the merged branch it refuses the far folded strip at 1.4e-12 and at `EPS_MIN` (`TubeNotOneArc`, undecided, after about 3 minutes). A bisect puts this at the floor merge alone, which is where main's walk arrives. Before it, the same read certified in under 7 s. The strip row now reads each line at a seed through `read_about`, as well as through `plane_nurbs_ssi` and `pair_section`. The partner-origin row reads the whole at 1e-9: there it asks only that `ImplicitChartR2::new` re-poses the origin, which holds at any ε. Filed: `work/ssiarith/the-implicit-section-read-whole-certifies-a-far-pair-in-world-coordinates.md`.
6. **The rows move to the floor's least ε.** `ADMITTED_EPS` is `[EPS_MIN, 2e-12]`, and topo's copied `ROWS` takes `EPS_MIN`. 2e-12 stays as an ε above the least, not a second copy of it. The docs no longer call it twice the least. The march's floor row reads `geom_core::tolerance::ADMISSION_FLOOR` in place of its own copy of the floor's formula.
7. **Floor against main, outside this PR:**
   - the session box's doc and the geom-core README read cover and support (main) and refuse a stored extent past the box (the floor);
   - main's tilted ball cut at 960 m is asked its stored extent, as the floor asks the square cut;
   - the shallow-arc census takes main's unpinned counts on the floor's ε rows ("least" `(30, 18, 12, 0)`, measured on this head);
   - the windmill story takes main's unpinned row.

   PR 9580's own merge of main decides these.

**Main's logged-catch ratchet** (`scripts/gates/reader-door-catches.sh`, reworked on main today) counted `ssi/march.rs` at 2 against main's 1. The new catch was `MarchTol::unsettled`. On the orchestrator's ruling, it now reads the settle residual through `band_verdict` on the margin `−residual`. A sign-certain miss therefore carries how far the state falls short, as every other `BandVerdict` margin does. What a person reads stays the residual, from `Unsettled`'s own field. The new row `ssi::march::tests::a_residual_reads_on_the_band_as_its_shortfall` pins the four readings and the margin's sign: Zero within ε at a decoupled tolerance, undecided between ε and K·ε, sign-certain past K·ε (margin −20ε), and undecided, poisoned, for a residual that is not a number. `settle-certain-in-band` and `settle-keeps-in-band` each still red five march rows. Every gate passes.

**What the floor now holds that this PR makes needless:** the march's floor row's own copy of the floor's formula (removed). Nothing of the floor's contradicts the march.

## The merge of main at `fd4c093674`

Three kernel changes that neither side had.

**1. A proof moves with its curve** (`LocusCertificate::chart_proof_moved`). On main a certificate owns the curve it proves (PR 10303), so a branch read about an anchor could no longer be written back beside its certificate.
- The rule: a certificate stands only beside the curve that its proof is about. A constructor either runs the limbs on the curve it then holds, or moves a proof and its whole support by a translation that rounds none of their numbers.
- It is handed the pair that was proved, as it stands in the world. It checks every number of the carrier and the pair, in release builds too, and answers `None` where one rounds or differs, and for any proof but a chart search's. The door then refuses by name (`PROOF_NOT_MOVED`). The span, band, limbs and recorded decisions are the proof's own.
- **A plane read at its pivot.** `pair_section` reads a plane at a foot near the wall, with the band padded by the foot's certified height over the stored plane, so its proofs are about that plane (on main too). The foot is now put on the world's grid before its height is read, and the write-back hands over the plane at that foot: it is the support that was proved on. Reading without the pivot was the other choice, and would lose what the pivot is there for. What keeps a certificate from serving a pair nobody proved is `covers`, which compares the reader's own pair.
- Rows: `ssi::pose::tests::{a_moved_proof_covers_the_world_carrier_between_the_world_pair_alone, a_proof_off_the_worlds_grid_or_pair_is_not_moved, a_proof_that_is_no_chart_searchs_is_not_moved}`, and the mutant `SSI_MARCH_MUTANT=moved-proof-rounds`, which skips the exactness check.

**2. A fitted loop is snapped whole** (`Fitted::on_grid`): main's periodic carrier goes on the grid with both of its openings before anything is certified on it.

**3. A side root is settled, then placed, about the anchor.** Main's `place_implicit_root` runs on the re-posed wall, side and form. The placed root is taken where its residual is within the tolerance, and the settled one otherwise, so a refusal is on the settle's own residual. Main's two placing rows pass with their assertions unchanged.

**Two rows re-aimed; both still refuse.**
- `m5_pr7_ssi::a_loop_past_the_step_budget_refuses_typed_at_the_wall` counts 2 refused rounds, as on this branch before the merge. Main's new text had 4.
- `implicit_chart_section::a_very_large_sphere_cuts_the_strip_in_two_arcs` at the least ε refused undecided at an end in limb 3. It now spends its step budget: limb 2 reads 19 to 21 float spacings of the 10⁸ form at any number of samples. It costs 60 to 100 s there, against about 3 s at 1e-9, and is in the slow set. It is not main's placing of the root (the same with it switched off). The cause read is that main's limb 3 now places that end, so the section goes on to limb 2; this was not bisected.

**What `world-coordinates` still turns red.** Wall × wall does, inside the session box: the seven spline-pair rows, and topo's wall × wall row from 300 m. For plane × wall only the 1e8 m case does, which is outside the box. The grazing plane and the plane across the far folded strip, which refused in world coordinates before this merge, now certify there too, so no plane × wall row in the box shows a need for its re-posing. Which of main's changes did that was not bisected. The rows' docs say so, and earlier sections of this body that call those two rows red describe the heads before this merge.

**Runs on this merge** (local, dev profile, `--profile ci`, on `f99bf9fccd`; what follows it is docs, the body and main merged again):

| | 1e-9 | least ε (1.37e-12) | 1e-6 |
|---|---|---|---|
| The six listed rows | 6/6 | 6/6 | 5/6, main's filed `a_spline_ending_past_the_seam…` |
| `ssi`, `contact`, `locus_certificate`, `pair_section::spline*`, the three section test files and topo's far-door file, slow rows included | 647/647 | 647/647 | 647/647 |
| geom-brep and topo, fast set | 9,923/9,923 | not run | not run |

- Mutants, of 12 rows: `moved-proof-rounds` reds 1, `a_proof_off_the_worlds_grid_or_pair_is_not_moved`; `world-coordinates` reds 5.
- Not run: `pair_section::the_count_is_the_morse_count_at_every_pose_near_every_critical_height` (integration file), stopped past 33 minutes; the other crates' suites, the viewer's story and the doc gate.

**Main merged again, at `a3dcbbe94e`:** one conflict, in the slow-set list's comments. On it, clippy over the workspace (all targets and features) and every gate pass; geom-brep and topo's fast set is 10,246/10,246 at 1e-9; and the far rows, the osculating node, the very large sphere and the `ssi::pose`, `ssi::boundary` and `locus_certificate` rows are 136/136 at the least ε. Main moved once more before landing. On that merge every target of the workspace type-checks (`cargo check --workspace --all-targets --all-features`) and no test was run. Clippy stops there on main's own line, `crates/topo/src/census.rs:30174` (`clone_on_copy` in a test), which this PR does not touch.

## Local runs before this merge

Local, dev profile, `--profile ci`, on head `53384d912e` (the floor's branch merged in again, main 0e1abbc94e with it), not hosted runs. The commits after it change test rows, tracker files and this body only.
- **geom-brep and topo, fast set**: 9,631 of 9,631 at 1e-9 and at 1e-6; 9,628 at the least ε (1.37e-12). The three that fail there:
  - `contact::tests::a_cover_records_the_piece_closest_to_the_band` fails the same on main alone; main fixed it since, in PR 10421.
  - `contact::tests::the_cause_quotes_the_reading_left_open_at_either_sign` is the floor's: the tolerance it asks to be offered would fall below the least ε. That clause now stands down there.
  - `implicit_chart_section::a_very_large_sphere_cuts_the_strip_in_two_arcs` refuses undecided, as main's newer `OneArcRefusal::EndUndecided`, which the row now accepts.
- **The slow rows of the touched files** (`--ignore-default-filter`: every row of `implicit_chart_section`, `m5_pr7_ssi` and `nurbs_nurbs_section`, topo's far-door file, and the `ssi::` and `pair_section::spline_implicit` unit rows): 566 of 566 at 1e-6, 565 at 1e-9 and 564 at the least ε. The fails are the large-sphere row above, and at both ε main's new `node_rows::a_nearly_osculating_node_against_a_side_refuses_at_a_bounded_cost` (next item).
- **Refusal → answer, on main's new row.** A nearly osculating node beside a side of its wall, with ε at 1e-10 of the ball's radius, now answers at ε 1e-9 and at the least ε, where main refuses the loop's start as undecided.
  - The answer is right. Over the ball's radius the locus is exactly `x² = z + 49.5z²`, `y² = z − 50.5z²`, a figure eight about the node: one lobe lies whole inside the wall (one loop), and the side cuts the other in two arcs.
  - Over eleven sizes at the three ε, every answer has that shape and lies within 0.02 ε of both surfaces, and every refusal is the start undecided. Below 1.5e-10 the two interleave with rounding.
  - The carried row now holds the loop to the closed form, and takes 2e-10, and 1e-10 where it answers. The refusal row moves to 3e-11, where all three ε refuse.
- **The edited rows, on `2aa296d8d2`**: the two osculating-node rows, the large-sphere row, the contact clause and the two `germ_sphere_torus_placements` rows pass at the three ε, 6 of 6 at 1e-9 and at the least ε and 5 of 6 at 1e-6. The one fail is main's, with the reading main alone gives: `a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded` (`work/green/main-red-the-spline-past-the-seam-row-holds-a-flat-slack-at-1e-6.md`).
- **The conflict resolutions' own rows in sweep** (`session_box_reach`, the shallow-arc census and the cone-across-a-lofted-wall rows): 28 of 28 at 1e-9 and at 1e-6. At the least ε 25 pass, and three cone rows were stopped by hand while still running past 14 minutes, so they have no result there.
- **Four rows of PR 9580's that land here**, its branch being closed to them: the contact clause above; `germ_sphere_torus_placements`' two bare returns at the least ε, which now print why they stand down; and the tour's impeller digest, whose pin on main's known one-ulp move (`work/germ/the-impellers-product-digest-moved-with-a-germ-merge-on-2026-12-02.md`) now covers all three ε, which read the same digest. On the floor's `cf271f6077`, the tour passes 119 of 119 at 1e-9 and 118 of 119 at the least ε, that digest the one fail. With the pin widened the row passes at all three ε.
- **clippy** (`--workspace --exclude viewer --all-targets --all-features -- -D warnings`), **`cargo fmt --check`** and **`scripts/run-gates.sh`**: clean on `53384d912e`. **`work.py lint`**: ok.

Not run again on this head, and last run on `f07ecce4ee`, before that merge:
- **The viewer's windmill story**: passed.
- **`SSI_MARCH_MUTANT=world-coordinates`** (its own build): every row that claims it goes red, and each at `EPS_MIN`. These are the strip row, the far plane × wall row (its 1e8 m case), the grazing row, the spline-pair seven rows (`TubeNotOneArc` from 300 m) and topo's wall × wall row.
- **`settle-certain-in-band` and `settle-keeps-in-band`**: each reds five march rows; the first includes the new shortfall row.
- **`scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`**: "doc-gate OK".
- **Timing**: main's `cone_rows::a_classification_agrees_with_the_sampled_form` took 288 s on that head and 448 s on main, each run alone on this box, so the comment's 16 to 72 s is main's own figure to re-measure.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs7to5P4EeyhE4ASKfN
