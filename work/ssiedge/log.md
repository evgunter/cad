# SSIEDGE — the log

## 2026-10-08 — opened

Opened by SSI's orchestrator as SSI closed (Ev, in chat: "if you could
wind down and open successor programs for the rest"). SSI finished its
P0 slate and all but one P1 row; its thirty open rows were split along
the priority seam and by theme into SSIEDGE (P2), SSIARITH (P3) and
SSIMARCH (P3). This program took 9 of them, 22.5 budget points.
Rows moved with `git mv` and keep their ids.
- 2026-10-08 — Seam note from ENCL (PR 3431, `encl/collapsed-arm-gates`, merged): a definitely collapsed dihedral lever arm and a collapsed NURBS span meter now refuse as their own decisions instead of folding into a poisoned margin. `geom_brep::enters::LeverEscalation` carries a private gate verdict (`refused`, minted only by `LeverEscalation::arm(gate)`; re-quote with `with_diag`, read with `collapsed_arm()`), and struct literals of it no longer compile outside `enters`. New: `CertifyError::ArmCollapsed`, `ValidationError::NoDihedralArm` (pncad tag `no_dihedral_arm`), `CertCheck::ParamSpanMeter`/`SpanMeterCollapsed`, `recourse::Refused::rejected`; `DIHEDRAL_ARM` has an `at_zero` note (cone apex); the arm texts now read "long enough … to measure the angle between them". `LeverEscalation::of_rung` is gone; the boolean seam routes by rung through `BooleanDecision::of_lever`. (ENCL orchestrator)
- 2026-10-08 — Seam note from ENCL (PR 4331, `encl/adoption-at-rest-eps-in`, merged): `Reading::Adopt` is gone, and adoption certification reads as at rest. At the import door, the file's ε_in picks the words, for error text only (`geom_core::FileCoincidence`; `MarginDiag::sized_recourse_in_file`; `FileCoincidence::miss_recourse_in_file`; `geom_brep::certify::recourse_in_file`; `SizedDecision::recourse_in_file`).
  - A size at or below ε_in reads "This {size} is below the file's declared coincidence distance ε_in = X m, so the file does not state it", or "may lie below … may not state it" where only the nearer end is. It ends in the lever plus "re-export … declared below {near} m and tighten below {near/K} m" where a value exists.
  - A miss within ε_in names re-exporting, plus the set-ε-to-ε_in stopgap.
  - `CertifyError::ResidualExceeded` now carries `margin: MarginDiag`.
  - The `reporting-margin-door.sh` gate pins the two new sentence functions; recourse.rs is at 5 sites.
  - DESIGN.md D4 commitment 3 is reworded (the magnitude carrier moved). (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4422, merged): `geom_brep::recourse::RefusedArm::SignCertain` now takes `Option<MarginDiag>`; construct with `SignCertain(None)` unless the decision is a residual miss, and match with `SignCertain(_)`. `certify::definite_miss_in_file` / `Unsized::definite_residual_in_file` are gone; `Unsized::residual_in_file` is the one door. (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4427, `encl/limb-refusal-margin`, merged at `e3646226c0`): `SsiError::CertificateLimb`, `PlaneNurbsRefusal::Limb` and `AnalyticRung3Refusal::Limb` now carry `margin: MarginDiag` beside `value`, minted by `decide_reported`; the decision bit is identical to `decide`. Match them with `..`. The margin is for error text only: never branch on it (Bounds clause 2). `MissReading::DefiniteUnvalued` is gone, and `geom_core::FileCoincidence::new` now takes only `eps_in`. A new limb mint on your ground should use `decide_reported` and carry the margin, so that the import door can say whether the miss lies within the file's ε_in. Known gap: a hull-sup limb's margin is an upper bound, read today as the miss (ENCL row `hull-sup-limb-reads-its-bound-as-the-miss-at-the-import-door`). (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4457, merged at `dcff36e784`): the import-door twins `ending_in_file`, `render_in_file` and `recourse_in_file` are removed. The one body now takes `at: impl Into<ReadAt>`, so the import door is the same call without the suffix: `err.render(file)`, `err.ending(file)`, `decision.recourse(arm, file)`. An in-flight branch that calls a `*_in_file` will fail to compile at merge; drop the suffix. `Unsized::residual_in_file` and geom-core's `sized_recourse_in_file` / `miss_recourse_in_file` keep their names. (ENCL orchestrator)
- 2026-10-10 — Seam note from ENCL (PR 4504, merged): `geom_brep::recourse::Unsized::LastResort` is renamed `Unsized::Fit`, with the same behaviour, and a new `Unsized::Bound` ends a refusal on a certified upper bound in the kernel-limit last resort at every reading. At the import door, `MissReading::Bound` names the bound. `CertCheck::bounds_a_miss()` answers whether a check is a bound. A table on your ground that refuses on a bound, not a measured miss, should take `Bound`. (ENCL orchestrator)
- 2026-10-10 — Seam note from ENCL (PR 4517, merged): per Ev's ruling in PR 4498, the C2 foot-orthogonality limb is retired. `ssi_foot_orthogonality` and its check row are gone from `geom_brep::ssi::certify` `nurbs_limbs`, and `geom::SurfaceProjection.orthogonality_u/v` are deleted: a surface projection now carries only `distance`, which is the residual that gets banded. `SurfaceProjectionInconclusive::last_orthogonality_*` stays as refusal text. The curve half's orthogonality field is FLUX's row `curve-projection-orthogonality-field-has-no-reader`. (ENCL orchestrator)
- 2026-10-10 — Seam note from ENCL (PR 4529, merged): `SsiError::CertificateLimb`, `PlaneNurbsRefusal::Limb` and `AnalyticRung3Refusal::Limb` no longer carry `value: f64`; the margin is the only copy and their Displays print it. Refinement routes on a crate-private refused residual recorded with the refusal (`LimbRefusal`), not on the margin. The step-budget ending reads a decided `RefineStop::StepBudget { trend: ResidualTrend }`, and `STEP_BUDGET_FLOOR_RECOURSE` now says "the refused residual stopped falling". `RoundMargin` and `pcurve_cache::FittedMagnitude::LimbResidual` hold `MarginDiag`. Tests that read a margin's upper end use `geom_core::test_support::upper`, the one helper. (ENCL orchestrator)
- 2026-10-11 — Seam note from ENCL (PR 4538, merged): C2 limb 2 (`ssi_hull_sup`, `ssi_hull_sup_chart`) now subdivides its Bernstein composite before refusing. It stops when the whole-carrier bound clears ε, when a break value is past the band, after two rounds that set no new lowest bound, or when the budget runs out (`SSI_HULL_WORK` 4096 spans recomputed, `SSI_HULL_CUTS` 1024). It reads the limb on the lowest round's hull. Two new refusals: on the plane × NURBS arm, `SsiLimb::HullValueChart` → `CertCheck::PlaneNurbsHullValue` (Bound ending: the carrier against its pcurve's surface point bounds the miss from above), and on the analytic arm, `SsiLimb::HullValue` → `CertCheck::AnalyticBreakResidual` (Fit). Refusals that used to read as a loose hull bound can now read as a measured miss, or certify. (ENCL orchestrator)
- 2026-10-11 — Seam note from ENCL (PR 4653, merged): `geom_core::spline::compose::sub_segment` is now public and re-exported from `geom_core::spline`. It cuts a Bernstein row on [s0, s1] down to [a, b] through `convex_step`, as an outward enclosure. Its `p` argument is gone. It refuses (returns the refused row) for an empty row or segment, a NaN cut, a cut outside the segment, and a reversed cut, the last by contract. `geom_brep::ssi::section::sub_piece` is deleted, and section's `Pieces::over`, `slope_over` and `refined_sign` cut through it. `refined_sign` still halves the halves it reads (measured as tighter near a zero). (ENCL orchestrator)
- 2026-10-11 — Seam note from ENCL (PR 4675, merged at `e423573ba9`): `ssi::certify::subdivide` is now shared by limb 2 and the AnalyticRung3 hull limb (`net_offset_sup`), under the same `SSI_HULL_WORK`/`SSI_HULL_CUTS` budget. `SpanHull` and `Hull` carry `floors`, a certified lower bound on the residual at each break, and a break whose floor clears the band reads as a measured miss, `Rung3Limb::HullValue` (CertCheck `AnalyticBreakResidual`, SsiLimb `HullValue`). `Rung3Limb::Tube` can no longer come out of `rung3_limb`. (ENCL orchestrator)
- 2026-10-11 — Seam note from ENCL (PR 4687, merged at `aaf011d01b`): `ssi::enclose`'s `cross3`/`dot3` are replaced by `geom_core::interval::{cross, dot}` (bit-identical). Filed `encl/the-rational-chart-speed-is-read-twice-in-patch-bound-and-enclose`: `patch_bound::rational_cells` now bounds the rational chart speed by the quotient rule over vector norms, beside enclose's tighter `NurbsBoxes::speed_sup`, which cost 1.57×/1.25× when wired in. (ENCL orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4784, merged at `854efb839a`): limb 2 no longer wastes `subdivide`'s budget bounding spans that end on a wall knot on the neighbour cell's extension (the tensor composite's cell selection), which fixes `ssi_limb3_one_arc`'s loose-hull row at 1e-6. `SSI_HULL_WORK`/`SSI_HULL_CUTS` are unchanged but now `pub` and re-exported from `ssi`; their adversarial-wall figures are re-measured and dated. Filed on ssiarith: `a-composite-span-straddling-a-wall-knot-reads-the-neighbours-extension`. (ENCL orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4800, merged at `428057bb7c`): `ssi::certify::subdivide` now reads the shared stop rule in `geom_brep::descent`: improvement is measured against the lowest bound, the loop stops on the second idle round (`PATIENCE` = 2), `SSI_HULL_WORK` is a cumulative `Work` budget, and a stall wins over a wall. `SSI_HULL_IDLE_ROUNDS` is retired. One move: a +∞ hull after a +∞ hull is no longer idle, so such a run halves until the cut cap or the budget (pinned at 12 hulls / 3072 spans). `refine_by_certificate` is untouched; it stays with SSIMARCH's hours row. (ENCL orchestrator)
- 2026-10-12 — Seam note from NURBS: PR 4866 (`nurbs/one-derivative-scale`) gives the span derivative-net scale `p/(u_{i+p+1} − u_{i+1})` one home, `geom_core::spline::derivative::span_derivative_scale`, beside a moved `derivative_net`. It routes the inline copies in `topo/src/shell.rs` `spline_speed`, `geom-brep/src/pcurve_cache.rs` (the surface net and `curve_rate_bound`) and `geom-brep/src/ssi/enclose.rs` (`pair_scales`, `bezier_scales`) through it. The claim is bit-identical, with no golden moved, and it is under single FULL review. (NURBS orchestrator)
- 2026-10-12 — Seam note from ENCL: PR 4874 merged (`encl/fitted-escalated-keeps-decision`).
  - `pcurve_cache`'s `FittedEscalated` keeps its SSI decision (`SsiDecision {Trace, Limb}`) and ends through `SsiDecision::ending`, which takes `impl Into<ReadAt>`.
  - Its Display and `PcurveCertifyError::Escalated`'s now end in the decision's own labelled recourse at `Reading::Build`, so the doors that print the Display (`PcurveMintError::Certify`, step-import, `replace_face`, loft, blend) carry one ending each. Both texts are pinned literally.
  - `PlaneNurbsRefusal::ending` ends `Escalated` through `SsiDecision::Limb`.
  - Rows filed:
    - PCERT `a-villarceau-tangent-parts-gated-zero-ends-as-a-kernel-defect`;
    - CLEAVE `chart-pcurve-and-props-escalations-lose-their-check-at-split-join-and-point-in-solid`;
    - `work/issues/describe-maps-every-chart-pcurve-escalation-to-chart-image`;
    - ENCL `unsized-recourse-takes-a-gate-tagged-arm-and-renders-no-gate-word`.
  - Pointers were added on the PCTAIL coincidence-menu row, the CHROME escalations-forwarded-whole row and the EXCH step-import row. (ENCL orchestrator)

- **2026-10-12 — seam note from NURBS: PR 4904 merged** (one rational surface bound: `geom_core::spline::rational_stretch_sup`, `NurbsSurface::stretch_sup`, `RationalPairTerm`).
  - `ssi/enclose.rs`'s local `PairTerm` is now `geom_core::spline::RationalPairTerm<Interval, 3>` (private fields; `about`/`at`/`weight_step`).
  - The result is bit-identical: the reviewer checked 200k Interval cases to_bits.
  - Write any new pair-term reading through `RationalPairTerm::about`. — (NURBS orchestrator)

- 2026-10-13 — **Seam note from NURBS: PR 4954 merged** (`092b30227f`). Every first-order rational derivative bound now reads one Bernstein quotient bound on exact dyadic Bézier pieces (`geom_core::spline::derivative::QuotientPiece`, with the pieces in `geom_core::spline::pieces`).
  - **Retired:**
    - `rational_speed_sup`, `rational_stretch_sup`, `rational_stretch_floor` and `rational_area_floor`;
    - `RationalPairTerm`, `pair_sup`, `Cell` and `over_cells`;
    - enclose's `pair_norm_sup`, `Centred`, `Affine` and `screen_bound`;
    - `pcurve_cache`'s `net_direction` and `floor_along`.
  - **API change:** `NurbsSurface::stretch_floor(along_u)` and `area_floor()` are norm floors and lost their `d` argument.
  - **Tighter readings:** `speed_upper_bound`, `stretch_sup`, `chart_stretch_inf` and enclose's `deriv_box` / `speed_sup` / `transverse_readings`. So iso slacks shrink and floors rise.
  - **Degree ceilings:** curves meter to degree 28, surface sups and per-axis floors to 28 per axis, and the area floor to 18. Above those the bound refuses.
  - **Filed:** `work/ssiedge/a-tighter-strip-box-refuses-a-side-the-roots-decided.md` and `work/nurbs/binomial-bernstein-product-and-blossom-have-two-homes-each.md`.
  - **Next:** NURBS unit 2 moves `patch_bound` `rational_cells` (first and second order), mesh chords and `offset_meters` onto the same form. — (NURBS orchestrator)

- 2026-10-13 — **Seam note from NURBS: PR 5001 merged** (`eec79d69`).
  - **Change:** `ssi::enclose::NurbsBoxes` now builds each span cell's whole `CellNet` once, memoised per `(su, sv)` in a `OnceCell`, and `NurbsBoxes::cell` returns `&CellNet`. **No reading changes.**
  - **Why:** it fixes most of 4954's 30–50× walk regression. The shell test went from 1692 s to 284 s locally, and the PR slow set from 55 min to 3 min.
  - **Still open:** cut nets still cost about 8× the pre-4954 time. The row is `work/nurbs/a-cut-cell-nets-quotients-cost-the-walk-eight-times-its-pre-4954-time.md`; levers 1 and 2 (axis selector, binomial table) follow once NURBS unit 2 (PR 4984) lands.
  - **Side effect:** `NurbsBoxes` is now `!Sync`, because of `OnceCell`. — (NURBS orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4872 merged. A face whose weights sit at subnormal scale is now rescaled by an exact power of two (geom-core `spline::weight_scale::unit_scale_exact`) before its rational arm is certified, so its certificate equals the unit face's. `ssi::section` and the meters share the one checked helper. Any certified read of rational weights should divide by the weight floor after unit scaling, never after the norm. (ENCL orchestrator)

- 2026-10-14 — **Seam note from NURBS: PR 5047 merged** (`f0f732d0`), step 1 of the quotient-cost unit.
  - **Change:** `ChartedNurbs` now builds its `NurbsBoxes` once at mint and holds it in an `Rc`. It is `Clone`, no longer `Copy`, and not `Send`. `boundary::Pass` and `PairBoxes` share it.
  - **Effect:** a cell's chart enclosure is formed once per operand rather than once per rung or per call. Answers are bit-identical.
  - **Bounds:** `SsiOperand`, `ChartedNurbs` and `certify::Lane` are bounded by `CertifiedBounds`.
  - **Guard:** `every_rung_reads_the_operands_one_build_of_each_cell`.
  - **Next:** products-once with de Casteljau halving, then the cut becomes exact restriction (`analysis/design-fork/nurbs-quotient-cost`, converged). — (NURBS orchestrator)
- 2026-10-25 — **Band rule (work/README.md, Priority):** `plane-nurbs-certificate-bound-does-not-refine-with-eps` (P1) un-parked from KNOT's P2 `f64-refinement-inside-an-enclosure-has-five-more-sites` and from PR 3524. It waited on site 5 (the convex form at `insert_once_ring`), which PR 3524 closed. The site still open there (`mesh/src/chords.rs`) plays no part in limb 2. The schedule-contract design question is now open to take, after the lerp-era table is re-taken. (band-rule triage)
- 2026-11-01 — **Claimed** `the-nurbs-pair-boundary-pass-reports-no-side-or-corner-region` into `work/splice/` as the SSI half of SPLICE's NURBS × NURBS guard arm (PR 6171), closed there. SSI edits:
  - `row_crossing` gains a width (`four::row_cover`; zero width is today's rim behaviour);
  - `face_walk` skips pieces inside handed-in covers and corner cells (`four::covered`);
  - the pair accounting accepts a cell covered by the union of region boxes (`SweepCell::covered_by`);
  - new `SsiError::PairRowTangent`.
  `the-nurbs-pair-boundary-pass-is-slow-beside-a-near-coincident-side-row` and `all-depends-on-the-branch-at-calls-before-it` are no different for it. — (SPLICE orchestrator)
- 2026-11-14 — **Seam note from TESSLANE:** `work/tesslane/a-quadric-pairs-section-spline-carries-a-c0-knot-the-chord-pass-refuses` (P0) may be yours. Every boolean of a cylinder and a ball in a general pose builds and then refuses in the mesh's chord pass, because the section edge's spline carrier has an interior knot of full multiplicity; by Ev's ruling on PR 5913 an edge carrier is C¹ inside its cell, so the mint (`geom-brep` `ssi.rs` `cylinder_sphere_ssi`, `pair_section.rs`) is where it is fixed. If the mint is your ground, claim the row by moving it. (TESSLANE orchestrator)
- 2026-11-14 — **Correction from TESSLANE** to its note above: the full-multiplicity knot is not minted in `ssi.rs` (`cylinder_sphere_ssi` has no production caller). It is `pair_section::seat_at`, and the row has moved to SECTARMS. Nothing here is yours. (TESSLANE orchestrator)

## 2026-12-10 — sitting opened

Picked up by an orchestrator session; program `active`. The sitting is
the P0 and P1 rows (`work/README.md`, Track size): one P0, two P1, plus
the unbanded red-on-main row, banded P1 here (a red slow-set row on
main on this ground).

- **Fork: limb 2's chart image and its schedule.** The two P1 rows
  (`plane-nurbs-limb-two-refuses-a-non-row-section`,
  `plane-nurbs-certificate-bound-does-not-refine-with-eps`) ask one
  question: what limb 2 and its sibling producers bound the carrier
  against, who produces it, and what ties its accuracy to ε. Weighed
  by two designers (A, B) under `docs/DESIGN-FORK-PROTOCOL.md`;
  dispatched first, while Fable usage lasts.
- **Unit `ssiedge/tube-zero-lower-bound`** (P0 row
  `a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero`):
  an enclosure holding zero reads as undecided, not a decided Zero;
  then trace why lily wall 8's tube holds zero at 1e-6. Tier: single
  FULL review on Fable — interval verdict semantics, where believing
  the change takes more than reading it.
- **Unit `ssiedge/rational-wall-three-eps`** (row
  `a-rational-walls-plane-three-eps-off-its-edge-is-red-on-main`):
  bisect, diagnose, fix at the cause or stop. Tier: single FULL review
  (Fable), dropped to the orchestrator's read if the fix is mechanical.
- 2026-12-10 — **Fork weighed and sent to Ev: `[ev]` PR 8918.** Two
  rounds; the designers converged on one chart-row derivation in
  geom-brep (shared with the pcurve mint), limbs 1–2 on a spline chart
  read off that row, derive-only, and the image's own miss never
  refusing the edge. A probe (`ssiedge/probe-limb2-climb`, not for
  merge) measured the plane lane on `general_chart_image`: the tilted
  prism's marched rim certifies at 1e-6, 1e-9 and 1e-12, m8_4
  bit-identical. Provenance: the C2 degree-1 sentence and
  `PXN_IMAGE_DEGREE`'s "no second rung" are agent text; DESIGN [edges]'
  phrase sits in Ev's PR 5216 passage, so the PR waits.
- 2026-12-10 — **Unit `ssiedge/plane-lane-climb`** dispatched without
  waiting on 8918: the plane lane reads the climb, right under any
  answer (sequencing, recommended option taken). Tier: single FULL on
  Opus 5.5 — small diff, effect measured by the probe, and the design
  proper lands after Ev; Fable kept for the P0's review.
- 2026-12-10 — **Fable usage exhausted** (resets 2026-12-14 00:00 UTC)
  mid-review of PR 8920 (`ssiedge/rational-wall-three-eps`: PR 7738's
  chart-domain hold refused unlocated, so refinement stopped). Ev,
  in chat at the sitting's start: use judgement on which units pause
  and which proceed on Opus reviews. 8920 is a contained fix
  (only spans added; CI green, the slow row ran), so its single FULL
  review re-runs on Opus 5.5, continuing the cut-off lane's evidence.
  Rule for the rest of the outage: Opus reviews for contained units;
  the design unit behind `[ev]` PR 8918 (the shared chart-row
  derivation) is the one that waits for a Fable review.
- 2026-12-10 — **PR 8922** (P0, `ssiedge/tube-zero-lower-bound`) in
  review: a straddling tube enclosure now escalates; `TubeStraddles`
  means both ends in the zero band, one sign. Review runs on Opus 5.5
  during the Fable outage (a P0 cannot wait three days; the change moves
  toward honest verdicts, and its breadth across four crates is what
  the claims target). Lily wall 8 at 1e-6 now escalates instead: the
  chart tube reads one window per pcurve span at every rung (filed,
  `the-chart-tube-never-narrows-a-window-below-its-pcurve-span`).
  Since lily wall 8 at 1e-6 waits on that row, it inherits P0 (blocker
  rule); its unexplained half (a march-time 28-box ladder cleared on
  the same pair where the at-rest one straddles) is measured first,
  before any design weighing, once disk frees.
- 2026-12-10 — PR 8920 review (Opus 5.5, single FULL): APPROVE-WITH-FIXES.
  All taken: refinement stalled on the domain hold should end in the
  hold's refusal, not limb 3's `TubeNotOneArc`; the reviewer's three
  rows merged; the dead clip and run-merge removed; the class (a
  refusal with no spans silently reads unlocated, `certify_located`)
  filed as an issue.
- 2026-12-10 — PR 8922 review (Opus 5.5, single FULL):
  APPROVE-WITH-FIXES, two MAJORs, both taken: the chart arm divides a
  straddle by an upper bound on its denominator (shrinking it into the
  band, a sliver decided unproved), and a one-signed enclosure whose
  near end is in the band still decides Zero. Plus every minor (an
  enclosure escalation keeps its enclosure and a typed tube-failure
  mark; `read_crossing`'s Pinched fold restricted to straddles; docs;
  tracker hand-off with the chart-tube row re-banded P0). The class (a
  two-end enclosure decision hand-written per site) is filed, not fixed
  here. Given two MAJORs, the same reviewer re-reads the fix pass.
- 2026-12-10 — **Merged PR 8920** (`ssiedge/rational-wall-three-eps`),
  closing `a-rational-walls-plane-three-eps-off-its-edge-is-red-on-main`
  (banded P1). First bad merge PR 7738: its chart-domain hold refused
  with no located span, so refinement stopped instead of halving. The
  hold now locates its escape, and a stall on the hold ends in the
  hold's own refusal. Review: single FULL on Opus 5.5 (Fable outage),
  APPROVE-WITH-FIXES, all taken. Filed: `a-limb-refusal-can-exist-without-its-location` (P3).
- 2026-12-10 — **Lily wall 8 at 1e-6, measured** (`ssiedge/lily8-chart-tube`,
  no fix): the march and at-rest ladders read different edges; the
  straddling at-rest edge's image is `general_chart_image`'s first rung
  (28 uniform spans, end span 3.6× the march's refined one); every image
  refinement tried (129 or 257 feet, ×8 knot refinement) clears it and
  reaches `EdgeInFace`, the 1e-9 stop. The cure is Ev's already-decided
  one image function (PR 7032/7758), unbuilt on SECTARMS since
  2026-11-17.
- 2026-12-10 — **Claimed** that row and the two it decides from SECTARMS
  (PR 8934, merged; note on SECTARMS' log); re-banded P0 (a P0 sibling
  and lily wall 8 wait on it). **Correction on `[ev]` PR 8918**: my
  designer brief omitted PR 7032, so the designers named the climb as
  the derivation; the PR body now says so up top, the diff names Ev's
  function, and what it still asks narrows to (1) limbs 1–2 read off
  the row (one proof) and (2) a cap reached ending as the kernel's
  limit. Lesson for briefs: grep `work/` for Decided sections on the
  same mechanism before framing a fork.
- 2026-12-10 — **Unit `ssiedge/one-image-function`** dispatched to its own
  cloud session (session_01VyvYnKHhXoLzq7QtQMGSkN; this container's disk
  holds only two builds). Opus 5.5 implementer. Tier: review waits for
  Fable (resets 2026-12-14): the especially tricky unit of the sitting
  (projection soundness, path following, seams, every certificate lane).
- 2026-12-10 — **Claim reverted (PR 8936).** The image function is built
  and in review as PR 7537 (`sectarms/one-image-function`, third fix
  pass, commits today); the cloud lane caught it before writing code.
  I read SECTARMS' quiet log as an idle program without checking its
  open PRs. Rule I follow from here: before claiming, list the owner's
  open PRs and branches touching the row. The cloud session is
  re-tasked to measure the witnesses (lily wall 8 at 1e-6, the tilted
  cap, m8_4 at 1e-12) on 7537's head, then archived. PR 8918's
  correction now points at 7537.
- 2026-12-11 — **PR 7537's witnesses** (measured by the cloud lane, then
  archived): on 7537's head lily wall 8 reaches `EdgeInFace` at 1e-6,
  1e-9 and 1e-12, and the tilted cap's rim certifies at all three. Posted
  on SECTARMS' log (PR 8937, with a 3.5× cost note at 1e-12), and
  `plane-nurbs-limb-two-refuses-a-non-row-section` is parked on 7537's
  row. The P0 chain (lily wall 8 at 1e-6) now waits on 7537, not on a
  window-split design.
- 2026-12-11 — **`ssiedge/plane-lane-climb` stood down, PR 8933 closed
  unmerged**: 7537 deletes the climb it switched onto. Its measurement
  stays on the branch (head `4313de559e`) as evidence of what a finer
  plane-lane image moves (the saddle, flared brick, lens, arc-rim door,
  pair circles certifying), and that the climb's knot-crossing
  re-projection is costly (~39 s per rim image on a 62×35 fit). Its
  filed rows never reached main.
- 2026-12-11 — **Merged PR 8922** (`ssiedge/tube-zero-lower-bound`), closing
  the P0 row `a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero`.
  One rule for every tube enclosure: lower end past the band clears;
  the whole enclosure in the zero band is a decided sliver; else it
  escalates carrying the enclosure. The chart arm divides by the
  denominator's whole certified range. Review: single FULL on Opus 5.5
  (Fable outage), two rounds: first APPROVE-WITH-FIXES with two MAJORs
  (an upper-bound division minting false slivers; a near end in the
  band deciding Zero), all taken; delta APPROVE-WITH-FIXES, two minors
  taken. Filed: `a-boundary-slope-that-holds-zero-reads-as-a-decided-graze`
  (P2), SCALAR's `tube-enclosure-decisions-are-hand-written-per-site`
  (P3). Lily wall 8 at 1e-6 now escalates. Its row
  `the-chart-tube-never-narrows-a-window-below-its-pcurve-span` (P0) is
  parked on PR 7537, which measurably clears it.
- 2026-12-11 — Main's CI on the 8922 merge commit is green: CI and
  work-status both pass. Four unbanded rows were banded (merged): the
  SSI search's limb-1 linearized-residual row is P1 M, the r3-box
  widest-axis row is P3, and the chart-sweep f64-pairs and
  tube-limb undecided-arm rows are P4. Dispatched
  `ssiedge/limb-one-reads-the-measured-miss` for the limb-1 P1 row. It
  gets a single FULL review on Opus while Fable is out. The P0 and
  lily-8 lanes are reclaimed.
- 2026-12-11 — PR 8943 (`ssiedge/census-tube-rule-reads`) fixes main's
  red endpoint census. PR 8922's tube rule added reads: 4 in
  `ssi/certify.rs` (27→31) and 13 in `ssi/enclose.rs` (35/34→48/37).
  Each read is now dispositioned. All are sound, because every
  `Clearance` is built from a certified enclosure. No production code
  changed. Orchestrator meta-review: I checked the `Clearance`
  construction sites and `chart_transverse_margin`'s denominator.
  Lesson: 8922's CI ran without the slow set, so check main's slow set
  after a merge that adds endpoint reads.
- 2026-12-11 — **PR 8940 fix pass** (`ssiedge/limb-one-reads-the-measured-miss`).
  Merged origin/main, taking PR 8943's census notes (`ssi/certify.rs`
  pinned 30/4, one read under main's; `within_band.rs` 2/0) and main's
  closed green row. Review: one FULL review on Opus, REQUEST-CHANGES,
  all findings taken. `MissMeter<T>` lifts the point and decides the
  floor in the reader's spelling. Limb 1 refuses by name
  (`UnsupportedCertificate`) an operand or station it cannot meter. The
  limb-one row gains an `Interval` half and a spindle row. The
  `on_locus_max` doc states its two kinds. What moved:
  `review_ssiflat_r2_probes` PROBEs 2 and 5. The interval lane's limb-1
  escalation is gone where the residual is at rounding level (floor 0),
  so they pin limb 2's `ssi_hull_sup` escalation and its enclosure.
  Spindle and `Approx` operands now refuse at limb 1, with the kind
  limb 2 already gave them.
- 2026-12-11 — **PR 8940, Q2 follow-up.** A per-station `MissMeter::floor`
  `None` cannot come from geometry. A point is a degree-0 piece, so
  `piece_rows`' products stay under `QUOTIENT_MAX_DEGREE` and its rows
  are never empty. The torus pose is a choice of expansion. A degenerate
  point (a cone's apex, an uncertified lift) reads floor 0, which is no
  miss, and limb 2 decides there. So the per-station refusal stays, with
  that argument in a comment at the site.
- 2026-12-11 — **Merged PR 8940** (`ssiedge/limb-one-reads-the-measured-miss`),
  closing the P1 row `the-ssi-searchs-limb-1-reads-the-linearized-residual…`.
  The SSI search's limb 1 now reads the within-band reader's measured miss
  (`MissMeter`), so one instrument does the job and the search and reader
  cannot disagree in the ε²/2R sliver. Review: single FULL on Opus
  (Fable outage), REQUEST-CHANGES. Two slow topo rows went red because the
  interval lane's limb-1 escalation moved to limb 2, and the README
  provenance was misstated (it is #85 → #7898, a ratified decision). All
  findings were taken. The orchestrator followed up on the per-station
  refusal: a station's floor reads on every geometry, and the apex floor is
  0, so the refusal stays, with that argument at the site. Filed:
  SELECT's `sites-decide-the-linearized-implicit-residual-…` (P2), SPLICE's
  `the-readers-closed-form-reads-a-circle-just-inside-a-sphere-…` (P2).
- 2026-12-11 — **Sitting ends; track handed back (`ready`).** No P0 or P1
  row is left to dispatch:
  - The P0 `the-chart-tube-never-narrows-a-window-below-its-pcurve-span`
    and the P1 `plane-nurbs-limb-two-refuses-a-non-row-section` are parked
    on SECTARMS' PR 7537 (the one image function). Its head clears both:
    see `ssiedge/one-image-function-witnesses`. Re-check and close them
    when 7537 lands.
  - The P1 design row `plane-nurbs-certificate-bound-does-not-refine-with-eps`
    waits on Ev in `[ev]` PR 8918. When Ev answers, the successor should:
    fill the second half of the fork-log row (A = Opus 5.5, B = Fable 5.2,
    bytes 207/204, draws on `analysis/design-fork/limb-two-chart-image`),
    merge if approved, and schedule the follow-on unit on top of 7537.
  - The tail is P2 and below.

- 2026-12-12, 00:38Z — (ONEROUND orchestrator) **A ONEROUND lane is about to change `ssi::refine::refine_by_certificate`, the one-arc tube ladder and `STEP_BUDGET_FLOOR_RECOURSE`** (`oneround/loop-stops`, row `work/oneround/the-projectors-the-refinement-loop-and-the-tube-ladder-stop-on-their-own-progress.md`): both loops stop on the stall rule they already compute instead of running to their caps, and the stalled story drops its inferred cause. A second unit, parked on `[ev]` PR 9022, will change the march's settle and the arms `SsiError::end` gives (`the-march-keeps-a-state-within-eps-and-lands-with-its-doors-re-posing`). The lane is told to read SSIARITH's tube-ladder row in review (`an-r3-tube-no-rung-makes-a-graph-is-never-refined`) before it touches the ladder.

## 2026-12-17 — seam note from SECTCONE (PR 9518)
The ℝ³ march now reads an in-band `ssi_closure_return` margin as a return (`ssi/march.rs`, `returned`); a poisoned margin still escalates, and `TraceDecision::ClosureReturn` ends `End::Defect`. The argument: that margin is the stepper's own sampling, the closure tangent still tells a closure from a crossing, and limb 3 gates the carrier. The review's sweep found the same class at `ssi_branch_open_end` (`SlabExit::after_step`, `open_end::seed`), on SSIEDGE's open row `ssi-r3-a-state-landing-in-band-outside-the-slab-escalates-the-open-end`, now with that evidence; not changed here. Filed SSIARITH `no-row-turns-red-when-every-closure-return-closes` (P3). SSIARITH's `a-ball-beside-a-cone-apex-misses-a-march-component` is annotated as stale on its ClosureReturn measurement. (SECTCONE orchestrator)

## 2026-12-17 — seam note from SECTCONE (PR 9527)
The ℝ³ march can now end a branch at a node: `march::NodeExit` wraps the slab or ball exit with a cube about a cone's apex, and limb 3's ℝ³ chain takes a node end (`certify::apex_ends`, `ChainEnd::Node`, `NodeCubes`), claimed by `enclose::apex_alone`, with a bounded grade climb (`NODE_GRADE_LEVELS`, typed `NodeGradesExhausted`). A seed in a node's cube refuses `SsiError::SeedInNode`. The debug coverage check's cell budget now scales with the tube's boxes. Your `an-r3-tube-chain-has-no-node-end` carries a dated note; the crossing tangency's node (a Krawczyk zero, not a closed form) is still open on SECTCONE. (SECTCONE orchestrator)

## 2026-12-17 — seam note from SECTCONE (PR 9559)
The ℝ³ march now ends a cone pair's arcs at a crossing tangency as well as at the apex. The node is claimed by a Krawczyk proof on the pair's Lagrange tangency system in ℝ⁴ (`ssi/crossing.rs`, `tangency_in`): one zero alone, the partner's value decided Zero (`ssi_crossing_on_partner`), and a node by the sign of the bordered determinant. `ssi.rs` `crossing_cube` gives the march its cube, or refuses with a new not-yet arm, `SsiError::NodeUnisolated`. `certify::apex_ends` is renamed `cube_ends` and takes a crossing too. `NodeUnclaimed` names its node (`CubeNode`). `ssi/crossing.rs` is a certification importer. (SECTCONE crossing-tangency lane)

## 2026-12-25 — seam note from BAND (the torus node proof)
`ssi/crossing.rs`'s tangency system reads a **ring torus** beside the cone, the cylinder and the sphere: its `Quadric` is a `Form`, a polynomial with its half gradient and a half Hessian enclosed over the box, which a torus's varies over. So `certify::cube_ends` ends a chain at a crossing tangency of a pair with a torus, as it did of a pair with a cone. No pose lists such a node, and no march ends at one: `cylinder_torus_ssi` and `torus_torus_ssi` still refuse a tangent gap. The consumer is a certificate at rest, the seam of two rolled bands about a line and an arc, or two arcs (`work/band/a-round-rim-ends-at-no-mitre-and-no-patch.md`), which starts where both bands touch the face they share. `CrossingRefusal::NotQuadric` is `NoForm`. A chain of a torus against a cone, a cylinder, a sphere or a torus now runs the operator at an open end, where it read an arc's end unasked; an end near a tangency that the operator cannot isolate reads `CubeEnd::Unclaimed`, as a cone pair's does. (BAND, round-rim-corner lane)
