REACH CENSUS — report (lane done). Full hit lists: `probe/reach-census.md` on `boxfinish/reach-census` @ 365a6b5bc8 (head = summary + proposed rows + D; appendices A, B-geom, B-topo, B-editor, C with file:line, disposition, row). Nothing built or measured: every claim is "read" or "swept", marked per appendix. Main e6f43bfca9, PR 7852 branch b5ee93ce52.

ANSWER TO EV'S QUESTION: mostly NOT scheduled. The read door (a-margin-definite-…, PR 7852) reaches every read through Decide::sign_within at Sym. Outside it, six mechanisms have no open row: the off mode, the axis door, the reported range, tier 3's lifts to plain Interval, bracket reads deciding outside the door, and the text 7852's diff leaves.

CORRECTIONS / SPOT-CHECKS (read)
- Refuted a sub-sweep's soundness alarm: topo clearance.rs:5837 stated_conic → injective one_conic_read is built only at Witness::Inexact (f64); no box reaches it.
- Confirmed defect: tests/m10_8_arc_family_interval.rs:386 prints "tier OFF" but `ceiling` (:292) passes only dials.rules to the harness, which drives tier ON (#[ignore] probe).
- The gather-carries census row is on neither main nor 7852's branch (only origin/boxfinish/gather-carries): unmatched.
- a-lifted-copy-…'s "no door builds a curved body over a box" is contradicted by topo/tests/boxed_revolved_bodies_read_what_their_members_read.rs (by hand, Euler doors).

A (builds below Sym over a box), read
- One production lane, the off mode: drive.rs:1882 classify's plain arm, plain node store (1418), LeafLane::Numeric, LeafPrior::Numeric. No production code sets it, but it is reachable through public DriveConfig::symbolic (re-exported by pncad), SymbolicDials::enabled, RangeBudget::symbolic and ClearanceQuery::symbolic.
- Also: mate::solve_document_at::<Interval> (public; tests only over a box); AtRestPolicy for Interval as a box scalar (topo props.rs:9083; in effect delete-the-box-scalar-sweep-leaf-switch); the tour's chain cell chaintol.rs:166.
- Tests: ~13 off-mode drive rows; ~25 editor-core plain-Interval box sites; ~35 kernel-crate wide-Interval parameters (swept) plus ~40 borderline. pncad-py, benches and tools: none.
- LeafPrior::Numeric has no zero-width consumer of its own (stackup.rs:2102 feeds only the numeric lane): it dies with the lane.
- Sym<T>::axis builds its interval through T::axis (analysis.rs:531-544), so Interval::axis cannot simply refuse width until Sym builds its own.
- Only one off-mode caller has a row: pcert/loft-builds-at-interval-… (m10_5_clearance_interval.rs:1536).

B (reads of the interval alone)
- (4) Reported ranges, one funnel: read_leaf eval/mod.rs:3802-3804 reports certified_bracket/lo/hi of the Sym in hand. Inherited by stackup::worst_case, report::leaf_histogram (which tabulates the stored bracket even under a domain violation, by its doc), drive::assertion_at (pncad) and the tour's certified_pin_boxes. Kernel: topo mass properties (from_computed of a midpoint plus pad, props.rs:6352), the quadrature lane's FaceCutBounds, the closed-form props lane. No row anywhere; pncad-py has no box measure door.
- Drops to plain Interval before tier 3 reads: 7 lifts in topo (quad lane, clearance and injective with ~160 reads swept, cell_region, region) and 5 geom-brep module families (section_bounds, ssi enclose/certify, carrier_net, spline_face), plus editor-core wire.rs:461 (clearance bounds). The read door cannot reach these. Only check-7 (a study) and a-lifted-copy (one site) touch them.
- (1) ~25 sign reads outside the door with Sym in hand (geom ~10, topo ~6, profile 2, mate ~8), the blend's ~40 bracket reads (incl. battery.rs:1810 storing aligned: hi()<0) and shell refusal numbers.
- (2) ~30 finiteness and domain gates (swept), expr::refuse_non_finite, and width-only refusals (certified_chart_arm, exact_certified, CertifiedPoint lifts). Gap: no ratified text says how validity is read at Sym over a box.
- (3) Arms: Sym's min/max/abs/copysign/floor/select/atan2 value is T's hull; the expression is consulted only by a later zero proof. Five site rows exist (select-arm, three-values, hull, axis-pairs, fillet signs); ~1,060 min/max/abs lines not enumerated.
- (5) chosen_point has one kernel caller (geom extent.rs:144, PR 7835); ~20 kin have no row (SolveScalar::quoted, projection_policy::mid Newton, admit_stored, 11 from_computed re-entries, midpoints in region/spline_trim). ~10 exact-structure reads; stated_point is always None at Sym.

C (text), read
- 7852's diff changes 9 sentences. Unchanged: DESIGN [verdicts] 529-538 ("At T = Interval … splits the parameter box") and 1995-2002 ("decides only whether a Zero is structural").
- ERROR-DESIGN E4, E5 (worst_case "hull of interval evaluations"), E7, E8, E9 and E11.6, and the rest of E12. E12's Rationale 858-863 now contradicts the diff's own Soundness bullet.
- DUAL-DESIGN DL1; READMEs geom-brep C8 and 132-140, geom-core DL5.1, profile 311-315, editor-core W2/W6 and 248-255.
- Doc comments: AxisScalar and its impls, LeafLane/LeafPrior, SymbolicDials with its cost table, stackup.rs prose.
- memories/ and docs/prompts/: none.

PROPOSED ROWS (not filed; ids and titles in the file)
1. Off mode still certifies at plain Interval (SymbolicDials::off/LeafLane::Numeric/LeafPrior::Numeric, 4 public dials) — P1 H; gated on the bit-for-bit differential. r2_a_zero_term_budget_reproduces_the_tier_off_verdict is a verdict-text half of it.
2. AxisScalar::axis admits width at Interval and Dual<Interval>, and Sym builds through it — P1 M; owes ~60 test sites a disposition.
3. A measure's reported range is the value channel's interval (read_leaf and its 5 consumers, topo mass properties) — P1 H.
4. Tier 3's lanes lift box values to plain Interval before reading — P1 X (the largest class).
5. Bracket reads decide outside the door with Sym in hand (list in file) — P1 H.
6. Validity read off the value channel outside the door — P2 M +design.
7. A selection's value is the hull of its arms — P2 H +design (the minted-hull atom first).
8. chosen_point kin — P2 M, weigh with PR 7835.
9. Exact-structure reads answer "not exact" over a box — P3 M (conservative).
10. Chart windows bounded by box values — P3 M.
11. Text — P1 E: better as more diff on PR 7852 itself before it merges.
Rows whose premise the decision changes, each needing a disposition: encl/contribution-bounds-via-dual-interval, pydoor/the-drivers-symbolic-dials-have-no-name-on-the-facade, tier/symbolic-tier-costs-95-percent-…, no-interval-fixture-…, an-undecided-reading-over-a-box-cannot-be-told-from-interval-rounding, a-chains-link-…-box-arm-off with PR 7723's done-condition ("certifies at plain Interval"), and tier/real-margin-dependency-widening (no cross-reference to the read door).

D (what holds the line), read
- no-extra-real-bounds (raw comparisons in generic code); bounds-allowlist and evalscalar-allowlist (decide+bracket compound bounds per file; blind inside allowlisted files, to a sole T: Bounds and to concrete Interval).
- geom-core/tests/bounds_census.rs (the sole-Bounds roster; every disposition argues soundness at a Dual, none over a box).
- raw-sign-within; MarginDiag with reporting-margin-door (margins, not values); certification-doors; dual-doors-only-through-the-record.
- NOTHING sees a new AxisScalar::axis caller at Interval or Dual<Interval>, a lift of a box value to Interval (where row 4 lives), a reported bracket, or a selection's hull. Every gate keys on a spelling; none knows a value is over a parameter box.

BLIND SPOTS / LEAST SURE
- B's reachability was set by type (all generic code runs at Sym<Interval>), not traced to a document per site.
- Swept, not read site by site: injective/clearance (~160), the blend (~40), finiteness gates, select/copysign sites and the kernel test sites; min/max/abs not enumerated.
- Not searched: non-companion READMEs, docs/guide, goldens; the per-sentence git log -S ratification checks were not finished.
- Least sure: row 4's shape and cost (carry Sym through the lanes, or read at the lift), and whether rows 5 and 6 are really the read door made mandatory for every bracket read rather than site work.
