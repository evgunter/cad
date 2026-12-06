# Reach census: what PR 7852's decision makes wrong or retires on main

BOXFINISH census lane, 2026-12-06. Main at `e6f43bfca9`; PR 7852's branch
`boxfinish/ev-a-margin-reads-its-form` at `b5ee93ce52`. Nothing built,
nothing run, nothing measured: every claim below is **read** (the code
or text was read at the site) or **swept** (pattern-matched, classified
from the line and its context, not read site by site); each appendix
marks which. The full hit lists, with file:line, disposition and row,
are the appendices A, B-geom, B-topo, B-editor and C below (written by
five read-only sub-sweeps; dispositions, spot-checks, corrections and
the grouping into rows are this lane's).

The question (Ev): "how far does this reach? i want to make sure that
everything that needs to be replaced is indeed scheduled to be
replaced". **Short answer: mostly not scheduled.** The read door
(row `a-margin-definite-…`, PR 7852) reaches every read that goes
through `Decide::sign_within` at `Sym`. Outside that door, the
decision reaches six mechanisms that no open row schedules: the
expression-off mode, the entry door, the reported range, tier 3's
lanes lifting box values to plain `Interval`, bracket reads that decide
outside the door, and the ratified text PR 7852's diff leaves. Smaller
classes follow.

## Spot-checks and corrections made here (read)

- `read_leaf` (`editor-core/src/eval/mod.rs:3802-3804`): the measure is
  reported as `certified_bracket(value)` and `(value.lo(), value.hi())`
  of the `Sym<Interval>` in hand: the value channel, expression dropped.
  Confirmed.
- `drive.rs:1882` `classify`'s `else` arm replays a leaf at plain
  `Interval` from `memo.nodes.plain()` and classifies it certifiable.
  Confirmed.
- `geom-brep/src/edge_nurbs.rs:2521`: `Bounds::lo(distance) > 0.0` picks
  the refusal's kind after an undecided `decide`. Confirmed; it picks
  what is reported (kept vs escalated), not a geometric verdict.
- **Refuted:** B-topo's "wrong-answer risk" at `topo/src/clearance.rs:5837`
  `stated_conic` feeding `injective::one_conic_read`. The `stated` conic
  is built only where `T::WITNESS == Witness::Inexact`
  (`clearance.rs:4439`), which is `f64` alone (`Interval` and `Sym<T>`
  over it are `Exact`, `geom-core/src/interval.rs:514`, `sym.rs:5558`).
  No box reaches it. Not a hit.
- `gate_arm_as` (`topo/src/chart_region.rs:3008`) does decide through
  `decide`; what is read off the bracket is its `floor` argument,
  computed by the caller from the value channel. The hit is the
  caller's floor, as B-topo lists it.
- **Confirmed defect:** `editor-core/tests/m10_8_arc_family_interval.rs:386`
  prints "tier OFF", but `ceiling` (`:292-298`) passes only `dials.rules`
  to `m10_8_harness::bound`, which drives with the tier on. `#[ignore]`d
  evidence probe; nothing gates on it.
- `report::leaf_histogram` tabulates `measure_bracket`, the STORED
  bracket, also where `certified_bracket` is `None` (a domain
  violation): by its doc (`eval/mod.rs:3675`), so not a separate
  defect, but it is a reported range of a value whose validity is
  unsettled.
- The gather-carries census row is on neither main nor PR 7852's branch
  (only `origin/boxfinish/gather-carries`), so it is not matched here.

## Counts per section

- **A (builds below `Sym` over a box), read:** 1 production lane (the
  off mode: `classify`'s plain arm, the plain node store, `LeafLane::
  Numeric`, `LeafPrior::Numeric`), reachable from four public fields
  (`DriveConfig::symbolic`, `SymbolicDials::enabled`,
  `RangeBudget::symbolic`, `ClearanceQuery::symbolic`, the first
  re-exported by `pncad`) though no production code sets it; 1 second
  public door (`mate::solve_document_at::<Interval>`, tests only over a
  box); `AtRestPolicy for Interval` treating plain `Interval` as a box
  scalar (`topo/src/props.rs:9083-9240`); the tour's chain cell
  (`demos/tour/src/chaintol.rs:166`). Tests: ~13 off-mode drive rows,
  ~25 editor-core sites at plain `Interval` over a box, ~35 kernel-crate
  sites building a parameter as a wide plain `Interval` (swept), ~40
  borderline (a straddling value fed to pin an escalate contract). No
  box evaluation in pncad-py (f64 only), benches or tools.
  `LeafPrior::Numeric` has no consumer at zero width beyond the numeric
  lane's own replay (`stackup.rs:2102`); it dies with the lane.
  **`Sym<T>::axis*` builds its interval through `T::axis`**
  (`analysis.rs:531-544`), so `Interval::axis` cannot simply refuse
  width: `Sym` has to build its interval itself first.
- **B (reads of the interval alone), read and swept:** reported ranges
  6 in editor-core (one funnel, `read_leaf`) + 3 kernel (topo mass
  properties via `from_computed` of a midpoint plus pad, the quadrature
  lane's `FaceCutBounds`, the closed-form props lane) + AABBs (pruning
  only: loose, never wrong, not a hit); 7 lifts in topo and 5 module
  families in geom-brep that drop the expression to plain `Interval`
  before tier 3 reads; ~25 sign reads outside the door with `Sym` in
  hand (geom ~10, blend ~40 bracket reads as a class, profile 2, topo
  ~6, editor-core mate ~8, shell refusal numbers); ~30 finiteness and
  domain gates outside the door (swept, a class); the arm mechanism
  once (`Sym`'s `min/max/abs/copysign/floor/select_le_zero/atan2`: the
  value is `T`'s hull; the expression is consulted only by a later zero
  proof), ~1,060 `min/max/abs` lines not enumerated; `chosen_point`'s
  one kernel caller (`geom/extent.rs:144`, PR 7835) and ~20 kin;
  ~10 exact-structure reads (`is_exact_zero`, `stated_point` which is
  always `None` at `Sym`, bit equality).
- **C (text), read:** PR 7852's diff changes 9 sentences. Not changed:
  ~12 places in ERROR-DESIGN (E4, E5, E7, E8, E9, E11.6, the rest of
  E12 incl. its Rationale, which now contradicts the diff's own
  Soundness bullet), 3 in DESIGN (`[verdicts]` 529-538, 1995-2002,
  sliver terminality 537), DUAL-DESIGN DL1, 5 companion READMEs
  (geom-brep C8 and 132-140, geom-core DL5.1, profile 311-315,
  editor-core W2/W6 and 248-255); doc comments (`AxisScalar` and its
  impls, `LeafLane`/`LeafPrior`, `SymbolicDials` with its ON/OFF cost
  table, `MonotoneOracle`, stale prose in `stackup.rs:61/84/2066`).
  `memories/` and `docs/prompts/`: none. Gap: no ratified text says how
  validity is read at `Sym` over a box.

## What is scheduled (open rows that replace a hit)

- Every `Decide`-door sign and validity read at `Sym`: the read door,
  `a-margin-definite-…` (PR 7852). Invalid-margin consumers in sweep
  (settle.rs, validate.rs) ride it.
- `half_exp`, `ruled_region` aim: `a-select-arm-read-over-the-whole-box-…`.
- `quadratic_roots`, `period_near_mark` hull: `three-values-read-wide-…`,
  `a-margin-through-a-hull-…`.
- `line_tilt` and siblings: `an-axis-pairs-bound-reads-the-chord-…`.
- `sugar.rs:1290` and the line×line setback: `the-fillet-reads-two-signs-…`.
- `loop_winding::enclosed_winding_with`: `a-lifted-copy-reads-exact-structure-…`.
- `chosen_point`: PR 7835's row.
- `MonotoneOracle`'s doc: `a-derivatives-sign-over-a-box-…` (PR 7852).
- `m10_5_clearance_interval.rs:1536` (off mode):
  `pcert/loft-builds-at-interval-and-refuses-a-rational-column-at-sym`.
- `AtRestPolicy for Interval` as a box scalar: in effect
  `delete-the-box-scalar-sweep-leaf-switch` (parked).
- Partial only (mentioned, not scheduled): `check-7s-volume-reading-…`
  (a study of the quad lane, not the lift), `decide/is-exact-zero-reads-…`,
  `inlane/an-enclosure-carrier-holds-point-weights-and-knots`,
  `clear/an-upper-bound-at-the-boxs-true-maximum-…`, `an-offset-read-twice-…`
  and `a-measured-norm-less-a-stored-radius-…` (re-spell the arithmetic
  feeding the blend's bracket reads, leave the reads).

## Proposed rows for the "no row" hits (one per mechanism; not filed)

1. **`the-drivers-expression-off-mode-certifies-leaves-at-plain-interval`**
   — "The driver still certifies a leaf replayed at plain Interval: the
   expression-off mode (SymbolicDials::off, LeafLane::Numeric,
   LeafPrior::Numeric, the plain node store) is public through four
   dials". P1, cost H. Gated on the bit-for-bit differential the item
   file names; owes the 13 T1 rows a home (the cost table's source
   `m10_7_what_the_tier_costs`; `r2_a_zero_term_budget_reproduces_the_tier_off_verdict`
   is a verdict-text version of that differential), `mate::solve_document_at::<Interval>`,
   the tour's chain cell, and the mislabelled `m10_8` row.
2. **`the-axis-door-admits-a-parameter-box-at-plain-interval-and-dual-interval`**
   — "AxisScalar::axis admits a parameter box of width at Interval and
   Dual<Interval>, and Sym builds its interval through it, so any caller
   can build a document over a box with no expression". P1, cost M.
   Owes the ~25 editor-core and ~35 kernel test sites (A §T2, §T4-F) a
   disposition: re-pointed at `Sym<Interval>` or moved behind a
   test-only door.
3. **`a-measures-reported-range-is-its-value-channels-interval`** —
   "A measure's range over a leaf is reported as the value channel's
   operation-by-operation interval: read_leaf drops the expression it
   holds, and stackup's worst case, the leaf histogram, assertion_at,
   the tour's pin boxes and topo's mass properties inherit it". P1,
   cost H (the "no unit yet" the brief names; confirmed none in work/).
4. **`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`**
   — "Tier 3's certified lanes (quad, clearance and injective, region,
   cell region, section bounds, ssi enclose/certify, carrier net, spline
   face) lift a box value to plain Interval through its value channel,
   so every read in them is the operation-by-operation interval, out of
   any read door's reach". P1, cost X (the largest class: 160 reads in
   injective.rs alone, swept; whole modules in geom-brep). Includes
   `eval/wire.rs:461` (clearance bounds to plain Interval) and
   `clearance::closest_pair`'s station separation (drop in
   `topo/src/clearance.rs:1466-1496`).
5. **`bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand`**
   — "Generic kernel code decides on a value's bracket (lo, hi,
   told_reading().ends(), upper()) outside Decide::sign_within with the
   Sym in hand, so the read door does not reach it". P1, cost H. Sites:
   `edge_nurbs::free_residual`, `Size::of`/`size::le_zero`/`HalfAngle::of`,
   `UnitVec3::measured`/`chord`/`bracket_within_reach`, `measured_frame`,
   `square_to_rounding`, `Along::metres`, `ssi/four.rs along_side`, limb
   2's `projected::upper`, the blend's `sure`/`sure_below` and ~40
   bracket reads (incl. `battery.rs:1810` storing `aligned: …hi() < 0`),
   `fillet_select::nearest_joint`, `arc_fillet::map_refusal`,
   `transform::map_isometry`, `whole_width_len`, `far_from`,
   `face_reading`, `carrier_touch`, `intersection_pieces` ordering by
   `lo`, the region lane's arm floors, mate's `on_an_axis`, lever
   `upper()` bounds, `value::distinct`'s key, `turn::zero`/`aligned`,
   `turn_to`, `coordinates`, `box_atan2`, the slide sign;
   `verbs::shell::fold_shell_error_at`'s numbers.
6. **`validity-is-read-off-the-value-channel-outside-the-decision-door`**
   — "Domain and finiteness gates (is_bounded, is_poison, NaN reads, a
   root's premise spelled as poison) read the value channel outside
   Decide, so a value valid as an expression over the box is refused".
   P2, cost M (+design: no ratified text says how validity is read at
   `Sym` over a box). Sites: `expr::refuse_non_finite`, ~30 finiteness
   gates (swept), `cover::chord_slack`, `certified_chart_arm`,
   `exact_certified`, `chart_partner_form`, the `CertifiedPoint` lifts.
7. **`a-selections-value-over-a-box-is-the-hull-of-its-arms`** — "A
   selection's value over a box (min, max, abs, copysign, floor,
   select_le_zero, atan2, a hull) is T's hull wherever the value
   channel's selector straddles, though its expression may decide the
   arm; only a later zero proof consults it". P2, cost H, +design (the
   item's 'hull minted as an atom that carries its children' is its
   first step). The site rows above are special cases.
8. **`points-are-chosen-out-of-a-box-values-enclosure`** — "Kin of
   Real::chosen_point pick a point or re-enter an opaque from the value
   channel: SolveScalar::quoted, projection_policy::mid's Newton steps,
   certify::admit_stored, general_chart_image, pcurve_end, limb2_twin,
   eleven from_computed re-entries, boundary_segments, interior_witness,
   spline_trim's midpoints". P2, cost M; to be weighed with PR 7835's
   row (Ev asked there whether the fixed place is a one-case fix).
9. **`exact-structure-reads-answer-not-exact-over-a-box`** — "Exact
   structure reads (is_exact_zero, stated_point, bit equality,
   wrap_band, PatchClass::of) answer 'not exact' over a box where the
   expression is an identity". P3, cost M (conservative: refuses, never
   wrong; extend `decide/is-exact-zero-reads-…` instead if preferred).
10. **`chart-windows-are-bounded-by-box-values-read-op-by-op`** — "Chart
    windows whose bounds are computed from a box value (outer_ends,
    control_hulls, witness, spline_face isolate/cuts, certified_arms'
    window) take the op-by-op interval". P3, cost M.
11. **Text: `ratified-text-outside-pr-7852-still-says-a-leaf-replays-at-interval`**
    — P1, cost E, `[ev]`. Better: extend PR 7852's own diff, which is
    open and is the place Ev reads this decision (C §1-3, §5). E12's
    Rationale contradicting the new Soundness bullet should not merge
    as is.

**Rows whose premise the decision changes** (not replacements; each
needs a disposition, A §3 and C §6): `encl/contribution-bounds-via-dual-interval`
(a second Dual<Interval>-over-a-box plan), `pydoor/the-drivers-symbolic-dials-have-no-name-on-the-facade`
(would name the off mode), `tier/symbolic-tier-costs-95-percent-…`
(off mode as baseline), `no-interval-fixture-exercises-a-leaf-…`,
`an-undecided-reading-over-a-box-cannot-be-told-from-interval-rounding`,
`a-chains-link-refuses-…-box-arm-off` and PR 7723's
`the-gathers-finish-re-derives-…` (done when the chain "certifies at
plain Interval"), `work/tier/real-margin-dependency-widening` (no
cross-reference to the read door), and `a-lifted-copy-…`'s claim that
no door builds a curved body over a box
(`topo/tests/boxed_revolved_bodies_read_what_their_members_read.rs`
builds one by hand).

## D. What holds the line afterwards (read)

- **`Real` has no comparison**, and `scripts/gates/no-extra-real-bounds.sh`
  refuses `T: Real + PartialOrd` and kin in every spelling. Sees: a
  generic raw comparison. Cannot see: a comparison after the value is
  taken out (`lo()`, `told_reading()`, a lift to `Interval`).
- **`Bounds` is a separate trait**: `scripts/gates/bounds-allowlist.sh`
  (compound `Decide + Bounds` / `…Enclosure` bounds, per ratified file)
  and `evalscalar-allowlist.sh` (the `EvalScalar` name), with the
  "brackets never decide" clause in `real.rs`'s scope rule. Sees: a new
  file that both decides and holds a bracket door. Cannot see: a read
  inside an allowlisted file (B-geom and B-topo's hits are mostly
  there), a sole `T: Bounds` door, or concrete `Interval` code.
- **`crates/geom-core/tests/bounds_census.rs`** pins the sole-`T: Bounds`
  roster with a disposition per door. Sees: a new sole-bound door.
  Cannot see: whether a door is sound OVER A BOX: every disposition
  argues soundness at a `Dual`.
- **`raw-sign-within.sh`**: a production `.sign_within(` outside the
  doors. Cannot see a sign read under another spelling (its own header).
- **`MarginDiag` + `reporting-margin-door.sh`**: a decided margin's
  numbers reach only allowlisted error text. Covers margins, not values.
- **`certification-doors.sh`**: keeps `Real` out of files that import
  the certification surface. Separates `Interval`'s certification role
  from its evaluation role; says nothing about which `Interval` is a
  parameter box.
- **`dual-doors-only-through-the-record.sh`**: concrete duals in
  production only at the record-bound homes. Would see a new production
  `Dual<Interval>` over a box (e.g. the clearance oracle's seed, PR 7852's Dual row) only
  as an instantiation, not as a box.
- **Nothing on main stops:** a new caller of `AxisScalar::axis` at
  `Interval` or `Dual<Interval>` (production or test); a lift of a box
  value to plain `Interval` (`Interval::from_certified`, `lift::Certified*`,
  `from_computed`), which is where the largest class (row 4) lives; a
  report of `certified_bracket`/`lo`/`hi` as a result; a selection's
  hull. Every gate keys on a spelling in generic code; none knows
  whether a value is over a parameter box. A type would: e.g. the box
  scalar's bracket door not offered at `Sym<Interval>` outside the read
  door, or a lift that refuses a `Sym` whose expression has parameters.

## Blind spots and least sure

- Reachability in B was established by type (every generic production
  function runs at `Sym<Interval>` under `eval/mod.rs:3714-3720`), not
  traced to a document per site. Some B hits may be reached only at a
  point in practice.
- Swept, not read site by site: injective.rs's and clearance.rs's ~160
  reads, the blend's ~40, the ~30 finiteness gates, the `select`/
  `copysign`/`reduce_periodic` sites, the ~35 + ~40 kernel test sites.
  ~1,060 `min/max/abs` lines not enumerated at all.
- Not searched: crate READMEs outside DESIGN's companion table,
  `docs/guide/`, golden files for an off-mode serialization,
  `#[cfg(test)]` bodies in `src/` beyond their docs; `git log -S`
  ratification checks per sentence were not completed (status taken
  from the companion table).
- Least sure: the cost and shape of row 4 (whether the lanes can carry
  `Sym` through or need the read at the lift), and whether rows 5 and 6
  are one mechanism with the read door (a door every bracket read must
  go through) rather than site work.

---

# Appendix A

## A. Builds over a parameter box at a scalar that is not `Sym<Interval>`

Checkout: origin/main (`boxfinish/reach-census`); rows checked on main
`work/` and on `pr7852`. Nothing built or run. "Read" = I opened the code
at that line; "swept" = matched by pattern and classified from the
matched line and its doc comment, not read through.

## 0. The entry door (read)

- `crates/editor-core/src/analysis.rs:495-499` — `AxisScalar for Interval`
  admits any width (`Interval::from_bounds(lo, hi)`).
- `analysis.rs:526-547` — **`Sym<T>` builds its interval half through
  `T::axis`, in all three methods** (confirmed): `axis` →
  `T::axis(lo,hi).map(Sym::opaque)` (:531); `axis_of` →
  `T::axis(lo,hi).map(|v| Sym::param_over(..))` (:537); `axis_of_in` (:544).
  `Dual<T>` likewise (:559). **Consequence for the unit:** making
  `Interval::axis` answer `None` for width also shuts `Sym<Interval>`'s and
  `Dual<Interval>`'s doors. `Sym`'s impl has to build its value channel
  itself (e.g. `Interval::from_bounds` directly, or a second trait method
  only `Sym` calls); it cannot stay generic over `T::axis`.
- `analysis.rs:478-483` f64 refuses width by bits; `:487-491` `Probe` =
  f64's rule. So `Probe`, `Sym<f64>`, `Sym<Probe>`, `Dual<f64>`,
  `Sym<Dual<f64>>` all refuse a box of width (`AxisUnrepresentable`).
- Scalars that reach a box of real width today: `Interval`,
  `Dual<Interval>` (= `DualInterval`), `Sym<Interval>`,
  `Sym<Dual<Interval>>`. `Dual<Sym<_>>` does not exist (`Dual<T>` needs
  `KinkJacobian`, implemented for f64 and Interval only,
  `geom-core/src/dual.rs:294`, `interval.rs:1588`).
- `EvalScalar` has exactly one impl, the blanket one
  (`editor-core/src/eval/mod.rs:3559`); the scalars it admits are those with
  `ProfileLane`/`SolveScalar`/`LocalizeLane`/`AtRestPolicy` impls: f64,
  Probe, Interval, `Dual<T>`, `Sym<T>` (`eval/mod.rs:4193-4355`,
  `checks/at_rest.rs:1502-1516`, `topo/src/props.rs:8666-9482`).
- The one place a box reaches a build: `eval/mod.rs:5339-5345`
  (`(Some(b), false) => var_env_over::<T>`), called by every `evaluate`
  with `opts.param_box = Some(..)`.
- **`Sym<f64>` over a box:** found only over empty or degenerate boxes
  (`intent_vars_2_table.rs:208-228`, `intent_literals_c_slots.rs:947`,
  `intent_vars_3_readers.rs:346`, `intent_literals_a_definitions.rs:1216`,
  `coincidence_door.rs:1785,2112`, `m10_p_lift.rs:497-580`). None has
  width, and the f64 door would refuse one. Not hits.

## 1. Production hits (read)

Each production hit is a numeric arm of the expression-off mode or a
consumer that follows it. **No production path builds a default config
with the mode off:** `SymbolicDials::default()` has `enabled: true`
(`drive.rs:445-457`), and `SymbolicDials::off()` (`drive.rs:418-424`,
the only `enabled: false` literal in the tree) is called in production
nowhere outside `#[cfg(test)]`. The mode can still be reached in
production through **public fields**, listed in P9.

| # | site | what it does | why it exists / what goes without it | row |
|---|---|---|---|---|
| P1 | `drive.rs:418-424` `SymbolicDials::off`, `:436-442` `lane()` → `LeafLane::Numeric` | the off constructor and its lane | "the pre-E12 driver, reproduced rather than approximated" (`drive.rs:38-51`, `:264-266`, `:1814-1823`): the comparison instrument and cost baseline | **no row** schedules deletion. The item `an-interval-over-a-box-covers-far-more-…` (pr7852) states the deletion and its gating differential. It is a design item, not a unit |
| P2 | `drive.rs:1876-1893` `classify`, `else` arm | **the core hit**: a leaf replayed at plain `Interval` over its box (`memo.replay(.., memo.nodes.plain(), ..)` → `evaluate` with `param_box: Some(box_)`, `:1449-1463`), classified, and certifiable | the tier-off drive | no row (as P1) |
| P3 | `drive.rs:1418-1427` `DriveMemos::new`, `(MemoDial::Nodes, false) => LaneStore::Plain(NodeStore<Interval>)` | the node store for the numeric lane | serves the off-mode drive's leaves | no row |
| P4 | `drive.rs:1748-1750` the `frozen` column only when enabled; `:1759` `symbolic: config.symbolic` on the verdict | the verdict carries its lane | needed only while two lanes exist | no row |
| P5 | `eval/mod.rs:3596-3607` `enum LeafLane { Numeric, Symbolic(..) }`; `:3706-3713` `replay_leaf` Numeric arm (`Evaluation<Interval>` over the leaf box); `:3760-3766` `read_leaf_with` Numeric arm | the one door every certified-leaf consumer replays through | "a consumer has to replay a leaf the way the driver certified it" (`:3588-3595`) | no row |
| P6 | `eval/mod.rs:3620-3643` `enum LeafPrior { None, Numeric(Box<Evaluation<Interval>>) }`, `LeafPrior::of` | a memo prior for the numeric lane | see §1a | no row. Mentioned only in `boxfinish/a-drive-finishes-a-body-again-…:85-87` (that no Sym run takes a prior), which does not schedule it |
| P7 | consumers that follow `verdict.lane()` into P5: `stackup.rs:1146-1150` (tie/chamber), `stackup.rs:2082-2113` (`worst_case`: `LeafPrior::of` + `replay_leaf`), `report.rs:408-422`, `clearance.rs:1604-1607` (`clearance_over_at_dials`), `drive.rs:2560-2579` (`assertion_at`, takes `SymbolicDials` from its caller) | each consumer replays on the drive's lane, so a tier-off verdict is read back at plain `Interval` over every leaf | without a Numeric arm they have nothing to do on an off verdict, because no off verdict would exist | no row |
| P8 | `clearance.rs:1308-1316` `clearance_at_dials` → `clearance_on(.., query.symbolic.lane())`; `:1356-1370` `read_leaf_with`; `ClearanceQuery::symbolic` (pub, `:286`) and `certified_at` (`:327-329`) | the per-leaf clearance door, whose lane comes from the caller | the engine's rows ask on the numeric lane by name | `pcert/loft-builds-at-interval-and-refuses-a-rational-column-at-sym` (open) schedules dropping the dial from **one** of its two test callers (T9) |
| P9 | **public doors into the mode**: `SymbolicDials { pub enabled, .. }` (`drive.rs:331-…`); `DriveConfig::symbolic` (pub, `drive.rs:178`); `RangeBudget::symbolic` (pub, `range.rs:1011`, passed into `classify` at `range.rs:1366,1455`); `ClearanceQuery::symbolic` (P8); `assertion_at`'s `symbolic` parameter. `pncad` re-exports `DriveConfig` (`pncad/src/analysis.rs:59`) but not `SymbolicDials`, and the fields are pub, so a façade consumer can write `config.symbolic.enabled = false` (the tour reads them, `demos/tour/src/chaintol.rs:80-98`) | the off mode is a public API state, not a test-only one | — | `pydoor/the-drivers-symbolic-dials-have-no-name-on-the-facade` (open P1) would put `SymbolicDials` on the façade, which **widens** this door. Mentioned there, not scheduled for removal. **Conflicts with the decision** |
| P10 | `topo/src/props.rs:9083-9240` `impl AtRestPolicy for Interval`: `type Leaf = Replay<Self>`, `TAKE_FINISHES = true` ("the switch's box-scalar arm") | the kernel treats plain `Interval` as a **box scalar**: a sweep leaf is tier 2 and finished at its taker | exists because Interval was a parameter-box scalar. Under the decision, Interval reaches the kernel over a box only as `Sym`'s value channel, so this arm loses its reason at plain Interval | `boxfinish/delete-the-box-scalar-sweep-leaf-switch` (parked P1) deletes the switch for all box scalars. That matches in effect, though the row does not cite this decision |
| P11 | `editor-core/src/test_support.rs:147-161` `leaf_keys` (feature `test-support`, pub): `replay_leaf(.., LeafLane::Numeric, LeafPrior::None, ..)` with `EvalOptions::default()` | per-node keys of a numeric leaf replay | **zero width** (no box). It is a consumer of `LeafLane::Numeric` that is not a box. Caller: `editor-core/tests/binder_split_halves.rs:322` | no row; it must move to the Symbolic lane or a plain `evaluate` when `Numeric` goes |

Not production hits (read): `drive.rs:2397-2439` (K-probe replay at the
box **midpoint**, every axis `[m, m]`, at `Probe`/`Sym<Probe>`);
`drive.rs:1292-1296` and `mc.rs:466,553` (f64 at `at_nominal`/point
samples); `clearance.rs:2070-2074` and `eval/mod.rs:5423-5440` (f64 at the
leaf midpoint); `pncad/src/analysis.rs:166-181` `clearances_at_nominal`
(`Evaluation<Interval>` with **no** box: Interval at a point);
`mate/value.rs:2794-2800` (band-edge arithmetic); `expr.rs:2638` (an
authored nominal); `clearance.rs:211-243` `MonotoneOracle`'s doc (the
`Dual<Interval>` text, which nothing implements; it is the known row
`a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-…`, pr7852).

### 1a. `LeafPrior::Numeric` at zero width (read)

Built at exactly one site, `stackup.rs:2102` (`worst_case`), over
`verdict.root().at_nominal()`. Every Varying axis becomes `[0, 0]`
(`analysis.rs:997-1010`), so the prior's own evaluation is **zero-width**
at `Interval`. Its only consumer is `replay_leaf`'s Numeric arm
(`eval/mod.rs:3707-3711`), which uses it as the memo prior of **each
certified leaf's real-width replay**. It is never read at zero width for
its own sake, and it exists only when the verdict's lane is Numeric
(`LeafPrior::of`, `:3637-3640`; the Symbolic lane answers `None`). So no
consumer needs it beyond the off mode. With `LeafLane::Numeric` gone,
`LeafPrior` holds `None` alone and the type and the `prior` parameter of
`replay_leaf` are dead.

## 2. Tests and evidence probes (read unless marked swept)

Grouped by the helper they go through. "C" = comparison row ("what the
expression buys"). "K" = cost or baseline measurement. "S" = scalar
or door semantics pinned at Interval. "F" = a family enclosed at
Interval as the row's subject.

### T1. `drive` with `SymbolicDials::off()`: the off-mode drive (P2)

| site | test | role |
|---|---|---|
| `drive.rs:2853` (`#[cfg(test)]`) | `the_drive_report_reads_word_for_word`: inline golden of a 4-leaf off drive (no decisions line) | S: the off mode chosen so that no decision count rides the golden |
| `tests/m10_3_driver_interval.rs:650` | `the_tier_off_reproduces_the_pre_e12_refusal` (asserts) | C: the pre-E12 answer kept visible |
| `tests/m10_4_stackup_interval.rs:1207` | stackup refusal row: "`SymbolicDials::off()` is the honest way to ask for a drive that does not [certify]" | S: a fixture that certifies nothing, wanted for its refusal path. It needs another non-certifying fixture once the mode goes |
| `tests/m10_7_r2_probes_interval.rs:384` | `r2_a_zero_term_budget_reproduces_the_tier_off_verdict` (**asserts**, not ignored) | C: **an existing differential**. A tier-on drive at `max_terms: 0, max_degree: 0` reproduces the off drive's serialized verdict (minus the decisions line). It compares verdicts, not interval bits, and keeps the default rules and retry. It is the nearest thing in the tree to the differential the item calls for |
| `tests/m10_7_r2_probes_interval.rs:234, 314, 338, 427` | `#[ignore]` evidence: R2 end-to-end, ceiling ON vs OFF | C |
| `tests/m10_7_census_probe.rs:163` (via `m10_8_harness::certifies_whole_with`) | `#[ignore]` ceiling ON vs OFF on the two-hole plate | C |
| `tests/m10_7_r1_probes_interval.rs:170` (`r1_tier_off_dump`), `:420` (`r1_e2e_bracket_study`), `:455` (`failures(.., dials)` takes the plain-Interval arm at `:69-80` when `!dials.enabled`) | `#[ignore]` merge-base differential dump and e2e study | C |
| `tests/m10_7_probe_interval.rs:29` (`probe_the_tier_on_the_slab`), `:191` (`m10_7_what_the_tier_costs`) | `#[ignore]`. **`what_the_tier_costs` is the source of the cost table in production docs**, `drive.rs:268-301` | K |
| `tests/m10_8_r1_probes_interval.rs:354` | `#[ignore]` R1 annulus, "TIER OFF" set | C |
| `tests/intent_s5_a_relation.rs:222` (via `over_the_box` → `assertion_at(.., symbolic)` → P5) | `equal_over_a_box_holds_only_on_a_structural_zero` (asserts): `w − w = 0` is `Unevaluated` on the numeric lane | C |
| `tests/m10_5_clearance_interval.rs:1228` | per-leaf clearance on a Sym-certified leaf asked `certified_at(off())`, asserting the result **is not** `Holds` | C: "the numeric replay of a symbolic-tier leaf is not the build it certified" |
| `tests/m10_5_clearance_interval.rs:1536` | `a_lofts_walls_have_windows_and_its_clearance_holds`: on the numeric lane by name because the loft refuses at Sym | S. **Row: `pcert/loft-builds-at-interval-and-refuses-a-rational-column-at-sym`** (open P2): "Close this by making the two lanes agree, then dropping the dial from that row." This is the one off-mode caller with a replacement row |

**Mislabelled row found (read):** `tests/m10_8_arc_family_interval.rs:386`
prints "tier OFF" for `ceiling(doc_at, SymbolicDials::off(), tol)`.
`ceiling` (`:292-298`) passes only `dials.rules` to
`m10_8_harness::bound` (`m10_8_harness.rs:328-345`), and `bound` drives
through `dials(rules)` with `enabled: true`. **The "tier OFF" line runs
the tier ON at the shipped rules.** It is an evidence probe, so nothing
gates on it. It drops the off mode without saying so. No row.

### T2. `evaluate::<Interval>` over a box of width, written out in the test

| site | test | role |
|---|---|---|
| `m10_3_driver_interval.rs:299` | `var_env_over::<Interval>` on the analysed box | S: "the interval parameter door widens exactly the declared axes" (the fact M10-P was blocked on) |
| `m10_3_r2_probes_interval.rs:520-526` | `<Dual<Interval> as AxisScalar>::axis(-1,1)` binds with zero tangent | S (`Dual<Interval>` door). `:429,462-466` are degenerate/Fixed boxes and **not** hits |
| `m10_4_seed.rs:583,591` | `seed_and_box_compose_exactly_at_dual_interval`: `DualInterval` with a seed **and** a box of width; `Interval` plus a seed refuses | S. **Row `encl/contribution-bounds-via-dual-interval`** (open P2) **plans more of this**: E5 contribution bounds "read off a `Dual<Interval>` pass over that leaf". **Conflicts with the decision**, a second `Dual<Interval>`-over-a-box plan beside the known clearance-oracle row |
| `intent_literals_a_definitions.rs:683` | `a_defined_variable_carries_its_inputs_enclosure`: `var_env_over::<Interval>`, `h := 2·w` spans twice w's box | S |
| `intent_s3_a_poses.rs:406` | `a_revolves_axis_lies_in_its_profiles_plane_over_a_box`: margin encloses 0 at Interval, `Zero` at Sym | C |
| `intent_s6_c_trace.rs:351` | the traced wall encloses the radius box at Interval | F |
| `intent_s3_c_mates.rs:1326, 1430` (via `evaluated::<Interval>`) | a bundle reading a boxed variable keeps a map; a standing copy has no width under the box | F/S |
| `a_bore_taken_alone_…:101` is at a point; `:127-135` is Sym | — | not hits |
| `a_symbolic_nodes_key_is_its_expression_and_its_number.rs:151` (`both_spellings::<Interval>(over_the_box)`) | content keys equal at Interval and two at Sym | C |
| `a_turned_discs_union_refuses_on_the_widened_copy.rs:86` | union over a boxed turn refuses `ShellWitnessExhausted` at Interval | F (refusal pinned) |
| `a_drive_serves_a_node_result_once.rs:537-555` (`Store::<Interval>`, `evaluate::<Interval>` over `opts_over(&half)`) | a door's census is run by a reader in every leaf | S (store at the numeric lane, P3) |
| `m10_6_clearance_assertion_interval.rs:1020-1110` (`idle_boxes`, `Store::<Interval>`, `evaluate::<Interval>` over `idle_box`) | a drive's store serves a clearance only at its own box | S |
| `m10_6_r1_probes_interval.rs:871` (`eval_over::<Interval>(doc, Some(leaf.box_))`) | `a_wall_against_itself_…`: a leaf the **Sym** drive certified, replayed at plain Interval | S. It does by hand the lane mismatch P5 exists to prevent. The other `eval_over` calls in the m10_6 files pass `None` (a point) and are **not** hits |
| `m10_derived_frame_interval.rs:80-87` `interval_failures` ← `:295` (`m10_the_transform_lifted_shape…`), `:649` (`#[ignore]` sym5 probe) | whole-box leaf on "the plain `Interval` lane" beside Sym | C |
| `docm1_face_frame_interval.rs:20-26` `run` ← `:114` (`an_interval_extrude_of_a_widened_height`) | floor of a plain-Interval extrude of a widened height (a ladder) | F/K |
| `docm2_part_interval.rs:31-37` `run` ← `widened_runs` `:119-137`, `:257-270` (`a7_the_width_ladder…`, `a7_the_corpus_document_evaluates_at_interval_with_a_widened_height`) | split of a widened box at Interval, read member is the member's body | F |
| `eval9_nominal_in_the_key.rs:182-195` `over_a_param_box::run` | "the interval bits agree while the nominals do not": memo keys over a box at Interval | S |
| `eval10_section_reads_the_nominal.rs:245-252` | `a_box_over_a_section_width_lofts_the_family_it_spans` (ε/256) | F. `boxed_at` (`:131-144`) is degenerate and **not** a hit |
| `onehome_switch_parity_interval.rs:139-142, 250-253` | `a_boxed_lofts_placements_finish_at_the_walks_take` and a sibling: Interval loft over ±ε/256 | F. Rows: `boxfinish/no-interval-fixture-exercises-a-leaf-that-does-not-finish-at-its-take` (open P2) and `delete-the-box-scalar-sweep-leaf-switch` (parked) **cite these as Interval fixtures to keep**. Their premise conflicts with the decision |
| `lib_g17_r2_probes.rs:284-296` | shell thickness widened at Interval, refusal read | F |
| `msolve14_run_scalar.rs:1001-1009` `boxed` + `run_at::<Interval>` (`:1271,1303,1367,1514,1546,1782`) and `mate::solve_document_at::<Interval>` (`:1145,1592,1654`) | A2/C2: "on an `Interval` box run by an enclosure", poses enclose every corner | F. `solve_document_at` (`eval/mod.rs:4550`, pub) is a **second door** that takes `param_box` at Interval. `intent_dprime2_mates_read_geometry.rs:499` calls it with **no** box and is not a hit |
| `p2_gauge_poses_and_doors.rs:329` | `p.opts()` = resolver only, **no box** | not a hit |
| `m10_7_probe_interval.rs:146` (`probe_key_differential`), `m10_7_r1_census_probe.rs:174, 249` | `#[ignore]` key differential and timing, Interval vs Sym over a box | C/K |

### T3. The tour (`demos/tour`, read)

- `demos/tour/src/chaintol.rs:166-182` `interval_leaf` ← `narration`
  (`:253-258`, the tour cell, **shipped demo**) and
  `demos/tour/tests/chaintol.rs:18`
  (`both_lanes_certify_the_whole_study_at_every_link_count`): one leaf
  over the whole joint box at plain `Interval`, the "Interval" column of
  the module's table (`:20-23`). Role C/K: the table's Interval column.
  Rows: `boxfinish/a-chains-link-refuses-at-an-edges-stored-curve-with-the-box-arm-off`
  (parked P1) and `the-gathers-finish-re-derives-certificates-its-moved-members-carry`
  (review, PR 7723). Their done-when is **"the tour's chain certifies at
  plain `Interval` with the box arm off"**, a requirement **to build
  more** plain-Interval-over-a-box. PR 7723's row text (`:63-67`) leaves
  "whether the tier-off dial should remain" undecided. **Conflicts with
  the decision.**
- `demos/tour/src/tolerance.rs:844-851`: `assertion_at(.., verdict.symbolic(), ..)`,
  so it follows the lane (P7). The tour's drives use default dials, so
  this is not a hit in practice. Other tour `evaluate`s are f64 or Probe at
  points (swept). `demos/tour/tests/teapot_document.rs:638`,
  `wall_jets.rs:108,130` are Interval at a **point**. `demos/wild`: no box,
  no Interval (swept).

### T4. Kernel crates: a parameter fed as a wide plain `Interval` (swept, classified from the line and its doc)

The decision's reach in kernel tests. Every site below is plain
`Interval`, not wrapped in `Sym::param`/`param_over`. Sites that were
Sym-wrapped were dropped (`sym11_far_placement_rows.rs:478`,
`self_intersection_proves_injectivity.rs:683`,
`an_aimed_ray_keeps_its_line_over_a_box.rs:38`,
`volume_premises_over_a_box.rs:87`, `an_aimed_ray_over_boxed_door_bodies.rs:281`,
`topo/src/side_reader_{tilted_cap,boxed_brick}_rows.rs`,
`topo/src/test_support_fixtures.rs:2526`, `topo/tests/an_aimed_ray_beside_…:115`,
`boxed_revolved_bodies_…:159`, `profile/tests/recorded_directions.rs:68`,
`a_boxed_rectangle_validates.rs:38`).

**F: a family or motion box built at plain Interval:**
- sweep: `a_boxed_motion_moves_a_finished_body.rs:81,88,126-129` (boxed
  translation and turn of a finished cylinder);
  `a_sweep_keeps_the_frame_it_is_handed.rs:1102` (Interval disc on a
  boxed-turned plane refuses check 3; row
  `onehome/an-arc-on-a-turned-plane-misses-its-own-vertex-at-check-3-over-the-box`,
  open, about the refusal, not the scalar);
  `a_loft_computes_its_walls_in_t.rs:216,263,291,325,377,508,546` ("at
  `Interval` a loft over a box encloses the family the box spans");
  `loft_profiles_door.rs:189,215`; `a_lofts_chart_ends_read_as_placed.rs:83`;
  `volume_premises_door_bodies.rs:338,391,428` ("every scalar … exact and
  boxed"); `volume_premises_over_a_box.rs:300,504` (walk sums "at the
  interval scalar and at the symbolic box scalar");
  `an_arcs_sweep_structure_is_certified_for_every_member.rs:85`;
  `radius_headroom_sides.rs:402` (a radius box); `check_1_reads_no_frame_on_a_turned_disc.rs:68`.
- topo: `tests/the_placed_boolean_door_is_the_pair_door.rs:158` (boxed
  motion, "at `Interval`"); `tests/a_widened_rotation_moves_a_body.rs:87,105`;
  `src/link/oracle_rows.rs:370` ("an Interval offset over a box").
- geom-brep: `tests/section_bounds.rs:890` (over a box, bounds for every
  member); `tests/revolved_point_anchor.rs:38,145`, `cert3r1_e2e.rs:74`,
  `r2_cert3_e2e.rs:83` (a "wide axis" placement);
  `a_blend_section_is_a_shared_row_of_its_bands.rs:38,360,370`.
- profile: `tests/a_boxed_rectangle_validates.rs:104` ("the plain
  `Interval` lane reads the same pairs", C); `recorded_directions.rs:1334`
  ("a plain interval: the quotient, straddling the axis", C);
  `guided_replay.rs:743` ("the centre is a parameter box").
- Rows for this group: none schedules the scalar's replacement. Mentions
  that schedule something else: `onehome/an-undecided-reading-over-a-box-cannot-be-told-from-interval-rounding`
  (open), whose **premise is Interval over a box**;
  `shell/transform-rigid-recertifies-images-enclosed-apart` (open);
  `inlane/an-enclosure-carrier-holds-point-weights-and-knots` (open);
  `profile/a-widened-shared-vertex-escalates-the-pair-pass` (open).

**B: a straddling or indefinite value fed to a door to pin its
escalate/refuse contract. The wide interval stands for "an undecidable
value", not a family.** Borderline: the same contract holds at
`Sym<Interval>` with an opaque value. `verbs_shell.rs:1437-1439`;
`review_fillet_e1_probes.rs:205-206,248,358-359,431`;
`review_fillet_e3_probes.rs:77,108`; `blend_margin_payload_interval.rs:76,117`;
`split_section_rings.rs:1264`; geom-brep `offa_r1_probes.rs:363,415`,
`offset_mint.rs:689`, `review_arceval_r1_probes.rs:37`,
`src/curve_face/store_rows.rs:659` (`DualInterval`, control points
widened 1e-3); profile `interval_lane.rs:380,393`, `sketch_plane.rs:269`,
`a_radius_is_decided_before_it_is_read.rs:72,120,160`,
`path_program.rs:614`; topo `src/ring_path/arc_floor_rows.rs:28-30`,
`src/tied_vertex.rs:989`, `src/link.rs:7346,7389`,
`src/boolean/edge_join.rs:1821,1836`, `src/validate.rs:12668,18192`,
`src/props.rs:3008-3038,3557,9719,9850`, `src/splitting/order.rs:619,652`,
`sweep/src/blend/surgery.rs:7451-7488` (all `#[cfg(test)]` rows).

**Not hits:** role 3 (chart coordinates or subdivision):
`geom-brep/tests/onb_wall_frame_interval.rs:85-103`,
`interior_iso_review.rs:245,284`, `topo/src/spline_region_rows.rs:2046`,
`topo/src/clearance.rs` cells, most of `geom-brep/src/{ssi,props/quad,pcurve_cache}`.
Role 1 (arithmetic): `geom-brep/tests/ring2_r2_probes.rs`,
`cert_n2r2_class3_probes.rs`, `decoration_plane_mint.rs`,
`topo/tests/review_m3_pr1.rs:1302-1339`, all of `interval-transcendentals/`,
and the ~430 `geom-core` sites. Role 2 (a point with rounding width):
`geom/src/cover/tests.rs:1725`. `sweep/tests/a_loft_computes_its_walls_in_t.rs:681,796`
(`DualInterval::from_f64` points). `verbs`, `mesh`: no `from_bounds`.

### T5. pncad, pncad-py, benches, tools (read or swept)

- `pncad/tests/all.rs:9040-9050,9140`: `run!(Interval, ..)` with default
  options, so a point. Not a hit.
- `pncad-py/src/py/value.rs:3038-3065`: the only Python evaluate is f64
  with `param_box: defaults.param_box` (None). The driver has no Python
  surface (`py/analysis.rs:60-61`). `certified_range` goes through
  `RangeBudget::for_seed`, which has default (on) dials
  (`py/range.rs:876-882`). `.py` tests and `pncad.pyi`: no box
  evaluation. `test_measures.py:442` asserts the refusal text contains
  "interval lane" (`needs_certifying_lane`), which is prose to revisit and
  not an evaluation.
- `benches/` (`benches/kernel.rs`, `examples/counts.rs`), `tools/`,
  `probes/`: nothing.

## 3. Rows whose premise the decision changes (not replacements)

These rows plan **more** non-Sym box work, or need the off mode as an
instrument. Each wants a disposition:
- `encl/contribution-bounds-via-dual-interval` (open P2): E5 bounds from
  `Dual<Interval>` over a certified leaf.
- `pydoor/the-drivers-symbolic-dials-have-no-name-on-the-facade` (open P1):
  would make the off mode nameable on the façade.
- `boxfinish/a-chains-link-refuses-at-an-edges-stored-curve-with-the-box-arm-off`
  (parked P1) and `the-gathers-finish-re-derives-certificates-its-moved-members-carry`
  (review, #7723): done-when is "certifies at plain Interval".
- `boxfinish/no-interval-fixture-exercises-a-leaf-that-does-not-finish-at-its-take`
  (open P2): wants plain-Interval leaf fixtures.
- `onehome/an-undecided-reading-over-a-box-cannot-be-told-from-interval-rounding` (open).
- `tier/symbolic-tier-costs-95-percent-of-the-m10-3-drive` (open P1):
  measured with `enabled: false` as its baseline (`:29-36,97-98,600-608`),
  so it consumes the off mode as an instrument (K).
- `certread/an-undecided-margin-over-an-interval-box-ends-as-a-kernel-defect`
  (open P2): names an `Interval` or `Sym<Interval>` box replay.
- The known row `the-census-between-carried-members-at-plain-interval-reads-undecided-for-copies-apart`
  is **on neither main nor pr7852**. It exists only on
  `origin/boxfinish/gather-carries` (commit `e6a0eab035`), so it cannot be
  row-matched yet.

## 4. What the patterns could not match, and the second pass

Patterns used: `SymbolicDials::off`, `enabled: false`, `LeafLane`/`LeafPrior`,
`Evaluation<(Interval|Dual…)>`, `::<Interval>`, `DualInterval`,
`var_env_over`, `param_box: Some`, `solve_document_at`, `from_bounds(lo≠hi)`.

Gaps:
1. **A scalar fixed by inference**, with no `Interval` on the line (e.g.
   a closure typed by its return, `run(&doc,..)` with
   `-> Evaluation<Interval>`). Second pass: I listed all 84 files that set
   a box (`param_box`/`ParamBox::`/`var_env_over`) and swept every
   `Interval`/`Sym`/`Dual` occurrence in each (§2 tables). Then I listed
   the 22 files that evaluate at Interval but set **no** box themselves
   (`r2_m10_2_probes`, `msolve6_part_extent`, `m10_2_measure`,
   `e6_drive_over_a_loft_at_interval`, …) and checked them for a box
   arriving through another module's helper. All of them use geometric
   boxes (cuboid fixtures) or default options. **Nothing new.**
2. **The mode turned off without the name**: a `SymbolicDials` literal
   with `enabled: false`, a field write, or a helper that drops
   `enabled`. Second pass: `grep 'enabled = |enabled: !|enabled: false'`
   finds only `drive.rs:421`, plus the reverse case, a helper that drops
   `off()`: **`m10_8_arc_family_interval.rs:386`** (T1). Other helpers
   that take dials (`m10_8_harness::dials`, `contradiction_corpus.rs:145`,
   `m10_sym_drive_memo_interval.rs:457`, `m10_7_r2…:384` zero budget) all
   keep `..SymbolicDials::default()`, so they are on.
3. **Kernel-crate intervals not built by `from_bounds`**: `hull`,
   `widen`, `iv(x) + [−w, w]`, or generic `T` fixtures instantiated at
   Interval. Second pass: `inflate|widen(ed)|Interval::hull|symmetric|around|span(`
   in kernel tests finds `a_blend_section_is_a_shared_row_of_its_bands.rs:360,370`
   (already in T4-F) and `cert10r2_probes.rs:414` (a hull of readings,
   role 1). `Interval::from_bounds` is the constructor (`geom-core/src/interval.rs:186`).
   **Not done:** a full sweep of generic `fn …<T: Real>` kernel fixtures
   later instantiated `::<Interval>` with a widened argument passed
   through `T::from_f64`. Those take point values by construction and
   cannot widen without `from_bounds`, so I judged the risk low; it was
   not swept.
4. **`#[cfg(test)]` modules inside `src/`**: swept by the same
   `from_bounds` pattern (T4-B lists them). Read only at their doc
   comments, not through.
5. **Committed golden or serialized fixtures** that encode a tier-off
   verdict: only the inline golden at `drive.rs:2853-2870` was found. No
   `tests/golden/` file was searched for an off-mode serialization (not
   swept).
6. **Other branches**: only main and pr7852 were checked. The gather-carries
   branch has at least one more relevant row (§3).

---

# Appendix B-geom

## B — reads that consult a value's interval alone over a box: geom-core, geom, geom-brep (src)

Checkout: origin/main (branch boxfinish/reach-census); rows checked on main and on `pr7852`.
Nothing built or run. Words: **read** = I read the code at that site; **swept** = pattern-matched
by a function-level sweep (script over every `fn` body in the three `src/` trees: 12,493 fns,
7,156 production, 3,226 production fns whose signature or enclosing `impl` carries a
`Real`/`Bounds`/`CertifiedBounds`/`CertifiedEnclosure`/`Certifies`/`Decide` bound), not each
read. "Prod" = production `src`; tests named only where they pin a box behaviour.

## 0. Reachability, established once

- The whole document evaluation runs at `Sym<Interval>` over a leaf's box:
  `editor-core/src/eval/mod.rs:3714-3720` (`replay_leaf`, `LeafLane::Symbolic`) and `:3767`
  (`read_leaf_with`) call `evaluate::<Sym<Interval>>`, which runs topo/sweep/profile and so the
  geom-brep kernel generically. geom-brep's lanes are generic over the deciding scalar
  (`SsiLaneOf<T>` impl for `SsiLane<T: Certifies>`, `pair_section.rs:2760`; `ScalarLanes for
  Sym<T>`, `within_band.rs:367`; `NurbsLane<T: Certifies>`, `certify.rs:3106`). So **every generic
  production fn below is reachable by a parameter box** unless I say otherwise. I did not trace
  each one to a document that exercises it (no fixture run).
- At `Sym<Interval>` `Bounds::lo/hi`, `certified_bracket`, `is_poison`, `is_bounded`,
  `told_reading` are the value channel verbatim (`sym.rs:5640, 5723-5729, 5833-5848`): confirmed.
- **`stated_point` is NOT overridden at `Sym`** (only `Interval`, `interval.rs:848`), so at
  `Sym<Interval>` it is the trait default `None` (`real.rs:779`): every `stated_point()?` arm below
  is dead at `Sym`, live only at plain `Interval`.

## 1. The mechanism for arms (read kind 3), stated once

`Sym<T>` (`sym.rs:5719-5828`): `abs`, `min`, `max`, `floor`, `copysign`, `atan2`, `select_le_zero`
compute the VALUE by `T`'s rule (at `Interval`: the hull of both arms where the selector
straddles; each arm evaluated over the whole box) and record a node. `unit_sign`,
`reduce_periodic`, `periodic_branch`, `reduce_periodic_centred` are not overridden: trait defaults
(`real.rs:1129, 1245, 1269, 1320`) composed of `copysign`/`floor`/`÷`, so the same rule.
`enclosure_hull` (`sym.rs:5877`) mints `SymOp::Hull`. `meet_readings` (`sym.rs:5784`): value is
`T`'s meet, node is `first`'s.

**Is the expression's arm ever consulted?** Only inside the tier's normal form, which only a
later `Decide` read asks, and only to prove zero (§0 of common.md):
`SymOp::Select` folds to one arm when the selector's form is a constant or when
`signed::decision` encloses the selector's FORM over the box to one sign (`sym.rs:4147-4166`,
`signed.rs:386`); `Copysign` folds by Rule F where the sign argument's form is manifestly
positive/negative (`sym.rs:4035-4060`); `Min/Max` fold on equal digests (`sym.rs:4088-4106`);
`Abs` under `abs_square` (`sym/algebra.rs:127`); `Hull`, `Floor`, `Atan2` are opaque atoms
(`sym.rs:4019-4028, 4186`). **The value channel of a selection never consults the expression**:
a straddling selector hulls both arms in the value whatever the form proves, and every
nonzero-sign/validity read downstream reads that hull. Sites where it matters (selector can
straddle over a parameter box) are in §4.3.

## 2. Where the expression is dropped (doors in these crates)

| door | file:line | what crosses |
|---|---|---|
| `Interval::from_certified` | geom-core/src/interval.rs:321 | `T: CertifiedBounds` → plain `Interval` of the value channel; the node is gone |
| `lift::Certified`, `Bracket`, `CertifiedNoting` | geom-core/src/lift.rs:62, 78, 104 | same, as sealed lifts (`map_scalar`/`lifted`) |
| `lift::LowerEnd`, `CertifiedPoint` | geom-core/src/lift.rs:148, 154 | value channel → `f64` (lower end / a point only) |
| `Lever::certified` | geom-core/src/predicate.rs:1041 | a lever's length → `Lever<Interval>` (callers outside these crates) |
| `Bounds::lo/hi`, `certified_bracket`, `told_reading().ends()` | real.rs:1827, 2399, 577 | → `f64` |
| `T::from_computed(f64)` | real.rs:569; `Sym::from_computed` = `Sym::opaque` (sym.rs:5615) | an `f64` read off a bracket re-enters as a FRESH OPAQUE: the expression is replaced, not dropped |

Callers of `from_certified`/the lifts in prod (read the list, swept the bodies): whole modules
compute in plain `Interval` from lifted `T` data — `intersect/section_bounds.rs` (module doc
`:10-13` says so: "at a parameter-family scalar a statement holds for every member of the box"),
`ssi/enclose.rs` (`around`, `between`, `pad_interval`, `implicit_enclosure`, `over`, `refined`,
`of_cell`), `ssi/certify.rs` (`certify_branch` :2715), `carrier_net.rs` (`lift_v` :101, `:128`),
`curve_face/spline_face.rs` (`:319`, `isolate` :823, `cuts` :1075), `pcurve_cache.rs`
(`fitted_lane` :5264), `geom/src/net.rs` (`certified_coords` :171), `geom/src/curves/boxes.rs`
(`lifted` :163 via `Bracket`), `props/loop_area.rs:465`, `extent.rs:477` (`certified_diameter`).

## 3. Hits

Format: **file:line `fn`** — what it does — kind — Sym in hand? / dropped where — box reach —
row. Rows: "no row" means neither main nor pr7852 has an open row scheduling the site's
replacement by an expression read; "mentioned in X, not scheduled" where a row names it for
something else. Every row id below was checked open (`status:` not closed) on pr7852.

### 3.1 Signs and comparisons on the interval half, outside `Decide::sign_within` (kind 1)

1. **geom-brep/src/edge_nurbs.rs:2521 `free_residual`** (read) — `Err(cause) if Bounds::lo(distance) > 0.0`
   ranks an undecided end as `Escalated` (kept) vs `Unsettled`: a sign of the residual read off
   the value channel's lower end. Sym in hand (`distance: T`), dropped at the `Bounds::lo`. Box: yes
   (limb 2 at `Sym<Interval>` is the subject of the row below). Row: mentioned in
   `shell/limb-2-has-no-numeric-channel-where-no-composite-can-be-formed-over-a-box`, not scheduled.
2. **geom-core/src/linalg/unit_vec.rs:676 `UnitVec3::measured`, :777 `chord`, :873
   `bracket_within_reach`; :851 `held`** (read) — release-time unit check: Refuted iff the bracket of
   `v·v − 1` misses zero (Exact witness), kept otherwise; `chord` poisons on non-finite ends;
   `held` squares a box within `√ε`. Decisions on `told_reading().ends()`; Sym in hand, dropped
   there. Box: yes (every frame/direction door). Refutation is sound on an enclosure; "Kept" is
   the permissive arm, so the op-by-op interval never leaves this read unsettled; a form that
   proves `v·v = 1` is never asked. `held`'s `stated_point` arm is dead at Sym (§0). Row: no row.
3. **geom-core/src/linalg/rigid_motion.rs:861 `measured_frame`, :1403 `square_to_rounding`** (read) —
   same shape for a frame's charged margins (poison when the bracket clears `±charge`) and a
   debug-assert squareness test. Sym in hand, dropped at `told_reading`. Box: yes. Row:
   `measured_frame` mentioned in `a-frame-squared-from-a-near-axis-seam-is-square-only-to-eps-over-sine`, not scheduled; otherwise no row.
4. **geom-core/src/size.rs:100 `Size::of`, :186 `size::le_zero`; geom/src/surfaces/half_angle.rs:178
   `HalfAngle::of`; geom/src/surfaces.rs:669 `same_number`** (read) — the size/half-angle MINTS read
   a sign as `select_le_zero(0, NaN).is_poison()` on the value channel: refuse Negative/Zero only
   where the interval is ≤ 0 throughout; a straddle is ADMITTED as a size. Outside the Decide door,
   so PR 7852's read door does not reach it. Sym in hand, dropped by the value-channel select.
   Box: yes (every radius/length/half-angle minted at the lane). A straddle the form would put
   ≤ 0 at every member is admitted, not refused: the op-by-op interval leaves this read
   permissive, not unsettled. `same_number` is a memo-hit test (`band == self.band && ...`). Row: no row.
5. **geom-brep/src/curve_face/cross.rs:209 `Along::metres`; curve_face/store.rs:168
   `Bounded::candidates`** (read) — the reach in metres `arc.hi() + zero·lever.hi()` that
   `decide_admit` / `Candidates::Within` decide against. Sym in hand, dropped at `.hi()`. Box: yes.
   Bounds census files it `Payload`. Row: mentioned in `scalar/the-walks-reach-and-the-solved-doors-are-two-types`, not scheduled.
6. **geom-brep/src/ssi/four.rs:793 `along_side`** (read) — whether every pcurve control's certified
   bracket lies within `h` of a chart side: a decision on brackets of `T` controls. Sym in hand,
   dropped at `certified_bracket`. Box: yes. Row: mentioned in
   `an-interval-endpoint-can-be-read-without-asking-whether-it-certified`, not scheduled.
7. **geom-brep/src/pcurve_cache/projected.rs:3074 `upper`; pcurve_cache.rs:4693 `end`, :3763
   `certified_lower`/`certified_upper`** (read) — limb 2's bound's upper end (decided by
   `limb2_offset_sup`) and NaN-guarded bracket ends. Dropped at `certified_bracket`/`Interval`.
   Box: yes. Row: no row.
8. **geom-brep/src/curve_pair/walk.rs:377 `window`** (read) — `r.hi()` of a curvature read feeds the
   window's span (a bound later decided). Swept beyond that. Row: no row.
9. **geom-brep/src/edge_nurbs.rs:2650 `edge_piece`** (read) — `partial_cmp` on `f64` ends that come from
   `t0.lo()/t1.hi()` (`analytic_rung3`): emptiness of the edge's interval on the carrier. Dropped
   upstream at the bracket. Row: `inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants`
   schedules the piece ends' f64 entry (not the box read); "partially".
10. **Chart-coordinate decisions inside plain-`Interval` certification modules** (swept; ~120
    `lo()/hi()` comparisons): `ssi/one_arc.rs` (`face_roots` :947, `face_walk` :973, `krawczyk`
    :1036, `r3_reaches_end` :1100), `ssi/four.rs` (`slice_root` :294-385), `curve_face/spline_face.rs`
    (`krawczyk` :504-512, `sector` :633-743), `pair_section/ruling.rs` (`cut_loop` :3043-3097),
    `intersect/section_bounds.rs:260` (`tube_bounds` moat `lo() > 0`). The BOX here is a chart's own
    (u,v,t) cell and keeps Interval's role; but the **coefficients** read over it are operand data
    lifted at §2 from the parameter-box value, so each decision reads op-by-op enclosures of the
    data. Flagged as "chart arithmetic over parameter-box data". Row: tube_bounds →
    `shell/a-family-scalars-cone-pose-too-wide-for-the-tube-bounds-refuses-rather-than-bisecting`
    schedules a bisect-on-refusal, not an expression read (partial); the rest no row.

### 3.2 Validity read off the value channel (kind 2)

11. **geom-brep/src/certify.rs:2940 `NurbsLane::certified_chart_arm`; ssi/certify.rs:2021
    `exact_certified`, :2058 `chart_partner_form` (lifts `CertifiedPoint` :2124-2136)** (read) — read a
    chart / a partner's radius only where every scalar's certified bracket is ONE point; any width
    is NaN/refusal ("refused rather than represented by a midpoint"). Validity of a value by its
    width alone. Dropped at `certified_bracket`. Box: yes — at `Sym<Interval>` over any box that moves
    the chart or radius these refuse whatever the expression is. Row: the hold-points policy is
    `inlane/an-enclosure-carrier-holds-point-weights-and-knots` (P1, design), mentioned-adjacent,
    not scheduling these doors; otherwise no row.
12. **geom/src/net.rs:200 `weight_channel`, :171 `certified_coords`** (swept) — a non-point weight
    refuses `WeightNotAPoint`. Same class. Row: `inlane/an-enclosure-carrier-holds-point-weights-and-knots`.
13. **`is_exact_zero` reads (structure from the value channel)** (read, real.rs:1588: `[−0,0]` only):
    geom-core/src/period.rs:191 `domain_end`; geom/src/curves.rs:1055/1070/1082 `Ray::{start_point,
    from_start, past_start}`; geom-brep/src/pcurve_cache.rs:9594 `arc_rim_normal_weight`, :9613
    `one_value`, :10131 `run_iso_arc_checks`, :12977 `cylinder_rim_axial`; pcurve_cache/patch.rs:75
    `PatchClass::of`; also `geom-core/src/linalg/vec.rs:222 checked` (`is_zero_length`,
    `is_underflowed_length`) and `geom/src/cover/readings.rs:420 is_direction`. At Sym over a box an
    expression identically zero whose op-by-op interval is wider than `[0,0]` reads "not zero": a
    spelling arm (ray, weight) keeps the value right; `PatchClass::of` (iso-ness of a net) and
    `cylinder_rim_axial` choose a CLASS / skip a decision by it. Sym in hand; the tier is not asked
    (`Real::expression` exists; nobody calls `proves_zero` here). Rows:
    `decide/is-exact-zero-reads-tags-copies-and-decisions-off-a-number` (open, P2) classifies these
    callers and names the structural question "only a symbolic scalar answers" — the nearest
    schedule, partial; `onehome/exact-zero-shortcuts-that-can-drop-a-dual-derivative` mentions the
    ray and weight sites for Dual, not scheduled for boxes.
14. **Finiteness gates outside the door** (swept, read 6): `ladder.rs:322 banded`, `period.rs:351
    decide`, `unit_vec.rs:617 levered`, `rigid_motion.rs:610 finite` and the five angle mints
    :945/:964/:1012/:1037/:1215, `vec.rs:70 normalizing_scale`, `azimuth.rs:395/424`,
    `extent.rs:332/916`, `dihedral.rs:1067 wedge_of` (`margin.is_invalid() && !is_poison`), `:1131
    at_wedge`, `intersect/conic_arc.rs:497 arc`, `pcurve_cache.rs:9332/11334/13791`,
    `curve_pair/walk.rs:252`, `curve_pair/polish.rs:288`, `pair_section/plane_torus.rs:363`,
    `curve_face/pose.rs:1861`, `chart_singularity.rs:1251`, `curve_face/composite/walk.rs:372`,
    `closed_bound.rs:629`, `enters.rs:745`. Value-channel `is_poison/is_bounded/is_finite_length`;
    an overflow/poison at the interval is the read. Same disposition as the Decide door's Invalid
    arm (asks the tier nothing) but OUTSIDE it, so PR 7852's door unit would not reach them. Row: no
    row (`check-1s-poison-read-takes-an-overflowed-interval-enclosure-for-a-number` mentions
    `is_finite_length` for a different defect).
15. **geom-brep/src/props/quad/rotational.rs:1913 `rotational_cut_face_rounds`** (read) — ring-torus
    premise `(major − minor).lo().min(minor.lo()) <= 0` refuses, on plain `Interval` radii in
    `RotationalFaceQ` (dropped upstream in topo before the quad lane). A box that moves both radii
    with one parameter subtracts them as independent. Row: no row.

### 3.3 Choice of an arm (kind 3) — sites where a selector can straddle over a box

Mechanism in §1. Swept counts in generic prod fns: `select_le_zero` 103 lines, `copysign` 11,
`unit_sign` 9, `floor` 8, `reduce_periodic*` 5, `atan2` 24, `meet_readings` 8, `enclosure_hull` 1
prod (`period.rs:597`), plus `min` 249 / `max` 384 / `abs` 431 lines (most are magnitudes of
reads, not selections; not dispositioned one by one). Read and listed where a row exists or the
arm picks a formula:

16. **geom-brep/src/intersect/conic_arc.rs:437 `half_exp`** — `s.select_le_zero(1/(c−s), s+c)`, each arm
    over the whole box leaves its domain. Row: `boxfinish/a-select-arm-read-over-the-whole-box-leaves-its-domain-in-half-exp-and-a-ruled-regions-aim` (scheduled).
17. **geom-brep/src/quartic.rs:52 `quadratic_roots`** — the two-spelling root by the sign of `b`.
    Row: `boxfinish/three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks`
    (first bullet, PR 7724); scheduled there.
18. **geom-core/src/period.rs:597 (`period_near_mark`'s hull of `ahead`/`behind`)** — hull of two arms
    (`SymOp::Hull`, opaque to the tier). Rows: `three-values-read-wide-...` (third bullet) and
    `a-margin-through-a-hull-declines-the-point-reading-and-climbs` (scheduled).
19. **min of two chords** — `pair_section::line_tilt`, `locus.rs` `cylinders`, `props/curved.rs`
    cylinder rim arm, `pair_section/cone_torus.rs` apex form. Row:
    `boxfinish/an-axis-pairs-bound-reads-the-chord-under-the-nearer-sign` (scheduled).
20. **geom/src/surfaces.rs:756 `meridian_side`, geom-brep/src/tangent.rs:93 `tangent_jet`,
    intersect.rs:2697 `plane_cone_section`, conic_arc.rs:314/377, pair_section/ruling.rs:1271
    `crossing`, linalg/vec.rs:1022 `turned_toward`** (read the list) — `unit_sign` `±1` read off a
    value's sign into geometry; a straddle gives the hull `[−1,1]`. Row: no row for the box
    reading (`a-held-sheets-side-is-read-again-off-its-signed-major` mentions `unit_sign`, other subject).
21. **copysign into geometry**: geom/src/chart_point.rs:478 `foot`, implicit.rs:268
    `implicit_gradient`, intersect.rs:2610 `plane_cone_section`, quartic.rs:115/250, conic_arc.rs:416,
    pair_section/cones.rs:676, cylinders.rs:567, props/curved.rs:5597 (swept). Row: no row in these
    crates (`the-fillet-reads-two-signs-off-numbers-into-what-it-stores` is profile's).
22. **Periodic reduction / floor**: pcurve_cache/projected.rs:2509 `off_period`, curve_pair/pose.rs
    :1235/:1830/:1843/:1865/:2656/:2752, pair_section/cones.rs:233, gap.rs:736, cylinders.rs:300,
    props/curved.rs:4304 `solid_angle` (swept). A box straddling a half-period or a whole period
    reduces to a hull. Row: mentioned in `pcert/whole-period-integers-read-off-a-value-outside-the-s1-sweep`, not for boxes; no row.
23. **atan2 branch cut**: geom/src/azimuth.rs:259/455/533, intersect.rs:2223, pcurve_cache.rs:750,
    projected.rs:725 `atan2_range`, torus_arms.rs:1180, props/curved.rs:4278-6396, props/closure.rs
    :236/:306 (swept). Row: `boxfinish/a-chart-angle-is-read-off-a-radius-scaled-vector-outside-the-cylinder-ruling` covers the chart angle's spelling, not the cut; otherwise no row.
24. **select_le_zero that picks a formula**: rigid_motion.rs:1432 (a frame by `d`'s sign), vec.rs:1033
    `select`, frame.rs:224, curves/conic.rs:655-1627 (`offset_extent`, `arc_past`,
    `*_turned_where`, `seamed_toward`), curve_face.rs:502 `on_span`, intersect.rs:2863 `pair_bound`,
    pair_section/ruling.rs:294-1359, cylinders.rs:696, cones.rs:643, props/curved.rs:1503-3067,
    period.rs:790 `forward` (swept; read rigid_motion and period). Row: frame selection →
    `boxfinish/an-aimed-rays-own-direction-is-read-on-a-selected-frame` (topo's aim; the
    rigid_motion door is its mechanism; partial); the rest no row.
25. **meet_readings** (curve_face/line_quadric.rs:450/470, curve_pair/pose.rs:2550, props/closure.rs
    :338): value is the Interval meet; node is the first reading's. Sound, tighter; the second
    reading's expression is discarded. Row: mentioned in
    `an-offset-read-twice-through-its-own-foot-or-axial-part-widens-over-a-box-in-twenty-five-generic-readings`, not scheduled.
26. **pcurve_cache.rs:7258 `limb2_twin`** (read) — picks the reference axis by the smallest
    `|mid(axis_i)|` off the value channel: a basis selection keyed on midpoints. Census: `Selection`.
    Over a box whose axis rotates between two orders the choice is one point's. Row: mentioned in
    `band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12`, not scheduled.

### 3.4 Reported ranges (kind 4)

27. **geom-brep/src/props/quad/run.rs:202 `FaceCutBounds {flux, area}`**, run.rs:746
    `mean_boundary_displacement`, :558 `cell_face_extent` (read) — the quadrature lane's volume/area
    enclosure is computed and returned in plain `Interval` from Interval/f64 face data
    (`RotationalFaceQ`, `PatchNet`); the expression was dropped by the caller (topo) before entry.
    It is the op-by-op enclosure, not a read of an expression. Row: the volume reading is
    `boxfinish/check-7s-volume-reading-is-loose-over-a-box` (topo's `positive_volume_exact`), whose
    scope is the closed-form check; FaceCutBounds is not named; "no row" for this lane.
28. **Closed-form props lane** (`props/mod.rs`, `props/curved.rs`, `props/loop_area.rs`): face flux,
    area, vector area returned at `T`; at `Sym<Interval>` the reported number is the value channel
    (op-by-op) — the consumer projects `v.value()` (`eval/mod.rs:3718`). One exception in these
    crates: `props/loop_area.rs:465 term` lifts `length` through `from_certified`. Row: same as 27.
29. **Boxes**: geom/src/cover.rs:1362 `Cover::aabb`; geom/src/curves/boxes.rs `circle/ellipse/spiric/
    conic_arc_aabb`, `nurbs_curve_aabb`, `conic_arc_extent_along_bracketed` (via `lift`/`lifted`,
    `Bracket` lift, :54/:163); geom/src/surfaces/boxes.rs `nurbs_surface_aabb` — f64 AABBs of
    value-channel brackets (census: `Payload`). Box: yes (broad phase at the lane). Sound as
    enclosures; never the expression's. Row: no row for the box reading.
30. **geom-brep/src/extent.rs `ExtentBall`, :477 `certified_diameter`** — the region ball at `T`;
    `certified_diameter` lifts `radius·2` through `from_certified` into a `Lever<Interval>`. Row: no row.

### 3.5 A point picked out of an enclosure (kind 5)

31. **`Real::chosen_point`** — confirmed: one kernel caller, geom-brep/src/extent.rs:144
    `surface_anchored_at` (topo/src/props.rs:5118, a face's anchor for its measure); Sym impl
    sym.rs:5628 (literal of `Interval::chosen_point`, interval.rs:856). Owned by PR 7835 /
    `onehome/real-chosen-point-reads-a-point-off-a-value-on-every-scalar-with-no-ratified-sentence-and-no-gate`.
32. **`stated_point`** — geom-core/src/linalg/rigid_motion.rs:1321 `squared_as_stated`, unit_vec.rs:851
    `held`: dead at `Sym` (§0); live only at plain `Interval`. No box consequence once plain
    Interval leaves the parameter role. Row: n/a.
33. **geom/src/projection_policy.rs:185 `mid`** used by geom/src/surfaces/projection.rs (:176-266) and
    curves/projection.rs (`project`, `project_from_seed`) (read the doc + list) — Newton/convergence
    run on bracket MIDPOINTS of `T` values; the foot `(u*, v*)` is ONE `f64` for the whole family;
    the convergence tests (cosine, stagnation, `d2`) DECIDE on midpoints. `foot`/`distance` then at
    `T` at that frozen place. Box: yes (`NurbsLane::surface_foot`, certify.rs:3114 `seeded_foot`
    seeds at `bracket_mid(seed)`). Census: `Selection` (#874). Rows:
    `scalar/places-held-at-t-re-enter-through-from-computed` (project_from_seed's iterate, P2;
    Dual-motivated, moves to a place-taking evaluator — partial for the box), `census-rows-whose-bracket-read-re-enters-the-scalar-...` (mentions), `project-seed-evaluates-at-computed-places-...`.
34. **geom-brep/src/certify.rs:2970 `admit_stored`** (read) — the stored crossing's candidate is
    `bracket_mid(iterate)` ("at an enclosure scalar one number for the whole family"), moved by
    Newton steps on `mid(w·w)/mid(w·along)` and kept only if `(lo..=hi).contains(&next)` on the
    iterate bracket's ends. The bracket is a ROOT of a parameter-dependent equation (a chart box
    whose bounds come from the parameter-box value). Row: mentioned in
    `splice/a-bisected-conic-root-and-a-lines-spline-chart-cell-are-stored-with-no-reach`, not scheduled.
35. **Midpoints into chart work** (read 4, swept rest): edge_nurbs.rs:3345 `general_chart_image`
    (`mid(gap)`), :3499 `knot_lines` (census `Payload`), ssi/certify.rs:1728 `pcurve_end`, :1492
    `box_graph_margin` (dominant axis off mids), ssi/one_arc.rs:822 `pcurve_at`, geom/src/net.rs:286
    `cell_origin`, pcurve_cache.rs:12660 `derive_class_zero` (`place.mid()`), :13654
    `torus_oblique_circle`, curve_pair/pose.rs:1552/1617, pair_section/ruling.rs:1219-2700 (cell
    mids — chart cells, excluded unless data-bounded). Row: general_chart_image →
    `a-general-images-climb-reads-only-midpoints-between-feet` (mentioned, other subject); no row.
36. **`from_computed` re-entry of a bracket read** (read): carrier_net.rs:861 `carrier_span`
    (`outer_ends(params)` → `T::from_computed(lo/hi)`: the edge's span over the box as opaque
    ends), certify.rs:6133-6139 `run_checks` (row piece ends), pcurve_cache/spline_incidence.rs:450
    `Net::of` (centre = bracket mid), geom/src/curves/on_carrier.rs:625 (polish iterate),
    pair_section/ruling.rs:473, projected.rs:3006. At Sym these are fresh OPAQUES: the chart window
    no longer knows it is the edge's parameter. `carrier_net.rs:877 outer_ends` itself is a chart
    window whose bounds come from the parameter box (census `Payload`); `intersect/section_bounds.rs:675
    control_hulls`/`:786 witness` and `curve_face/spline_face.rs:812 isolate`/`:1065 cuts` take span
    and knot windows from `Bounds::lo(params.0)`/`hi(params.1)`. Rows:
    `scalar/places-held-at-t-re-enter-through-from-computed` (run_checks, on_carrier polish),
    `inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants` (edge_piece, net_param),
    `census-rows-whose-bracket-read-re-enters-...` (carrier_span, knot_lines; Dual-motivated). None
    schedules the box reading; all partial.

## 4. Row matching summary

Scheduled for replacement (the site's box read is what the row repairs): 16
(`a-select-arm-...-half-exp-...`), 17 and 18 (`three-values-read-wide-...`, plus
`a-margin-through-a-hull-...` for 18), 19 (`an-axis-pairs-bound-...`), 31 (`real-chosen-point-...`/PR 7835).
Partial (row touches the site for another reason or one mechanism): 9, 10 (tube_bounds), 11/12
(`an-enclosure-carrier-holds-point-weights-and-knots`), 13 (`decide/is-exact-zero-reads-...`), 24
(frame select), 33, 36.
No row: 1-8, 10 (rest), 14, 15, 20-23, 25-30, 32, 34, 35. The umbrella item
`an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches` (pr7852)
states the principle but schedules none of these sites; PR 7852's
`a-margin-definite-...` reaches only reads through `Decide::sign_within`, and none of the above goes
through it.

## 5. What the patterns could not match, and the second pass

**Could not match (pass 1):** (a) reads through a compound or supertrait bound
(`T: Decide`, `SpanLocate`, `ScalarLanes`) that never spell `Bounds` — the sweep caught them only
when the method name was one of mine; (b) brackets read through `SpanLocate::structure_bracket` /
`point_value` (no `Bounds` in sight); (c) `f64` taken off a value and RE-ENTERED (`from_computed`,
`from_f64` of a bracket end), which reads as plain arithmetic; (d) decisions on a plain
`Interval` local inside a generic fn, which look non-generic line by line; (e) macro-generated
impls (`the_reader!`, projection `$Curve` macro); (f) Interval-concrete entry points whose caller
dropped the Sym outside these crates (props quad lane, `Lever::certified`).

**Second pass** (read/swept as stated): (b) `grep point_value|structure_bracket` — found
geom/src/curves/on_carrier.rs:621-625 (polish re-centres at a bracket mid when `t` is not a
point), spline locate/knot_values (chart-own), conic_oracle/exact.rs (f64 oracle; point-only);
(c) `from_computed(` with a bracket/mid argument — 11 prod sites, listed in hit 36; (d) the
function-level extraction flagged every `lo()/hi()/contains/mid` line inside generic fns (251
lines) and I separated Interval-local chart arithmetic (hit 10/35) from reads on `T` (hits 1-9,
34); (e) `the_reader!`/`the_base!` read: forward to `within_band::read` at the scalar, no extra
read; projection macro covered by hit 33; (f) read `props/quad/run.rs` and `rotational.rs` (hits
15, 27). Cross-checked against `crates/geom-core/tests/bounds_census.rs`'s sole-`Bounds` roster:
every geom/geom-brep/geom-core entry there (outer_ends, Along, Bounded, FeetRefusal, knot_lines,
limb2_twin, LowerEnd, Cover, the boxes.rs AABBs, projection_policy mid, both projection impls) is
in a hit above; `FeetRefusal::lane` (edge_nurbs.rs:1935) and `residual_nurbs_limbs` :1137 read
`Bounds::lo(reach)` only into a refusal payload (no decision) — noted, not a hit.

**Still not covered:** I did not trace which compound-bound fns are instantiated at `Sym` by a
document that exists (reachability is by type, §0); `min/max/abs` sites (~1,060 lines) are
mechanism-level only; chart-cell arithmetic in `ssi/`, `pair_section/ruling.rs`,
`curve_face/spline_face.rs` was swept, not read decision by decision; test code was not swept
for box pins beyond `bounds_census.rs`.

---

# Appendix B-topo

## B — reads that consult a value's interval alone over a box: topo, sweep, verbs, profile, mesh, stl, step-export, step-import, bvh, quantity

Checkout: `boxfinish/reach-census` at `e6f43bfca9` (origin/main). Rows matched against `work/boxfinish/` on main and on `pr7852`
(only non-closed rows counted; a row in another program is named only where it is the obvious home).

**Words.** *read*: I opened the function and read the lines around the hit. *swept*: matched by pattern, kind decided from the
line and its enclosing signature only. Nothing was measured. "Production" = not under `#[cfg(test)]` / `#[cfg(any(test, …))]`,
not a `*_rows.rs` / `*_probes.rs` / `*_fuzz.rs` / `test_support*` file (a filter script, then by hand: `census/depth_gap_fuzz.rs`,
`census/self_touch_curved.rs`, `link/cone_oracle.rs`, `link/cone_fuzz.rs` are `#[cfg(test)] mod` and excluded; `props::every_door`,
`closed_form_reads`, `volume_role_reading` are `cfg(any(test, feature = "test-support"))` and excluded).

**How a box reaches these crates (read).** `editor_core::eval::wire::run_op` (wire.rs:336) runs every op at the lane scalar `T`
(`Sym<Interval>` in the box lane): profiles (`wire_profile`), fillet/chamfer (`wire_blend`, wire.rs:514/522 →
`sweep::blend::build::fillet_edges`, which asks `F::Scalar: Bounds`), Booleans, sweeps. The finish at `Sym<T>`
(`impl AtRestPolicy for Sym<T>`, topo/src/props.rs:9276) hands tier 3 the *certified* `QuadLane`, `RegionLane`, `ShellDoor` and
(where `T` has one) `ClearanceLane` — the same lanes as at `Interval`. So every generic `T: Bounds` read below runs at
`Sym<Interval>` over a parameter box unless marked otherwise.

## 0. Crates with no box reach, or no read

| crate | finding | how I know |
|---|---|---|
| step-export | point only | `step_string`/`write_step` take `&AtRestBody<f64>` (lib.rs:459, 472) — read |
| stl | point only | writes a `Mesh` from `mesh` — swept; no `lo/hi`/validity read |
| mesh | point only | crate doc lib.rs:302 "f64-only: it takes `&Body<f64>`"; `tessellate(body: &Body<f64>, …)` tessellate.rs:182 — read. Its `Interval` reads (`chords.rs:357` `bound.hi()`, `trimmed.rs`, `curved.rs`) are certification of an f64 body over chart-own boxes |
| step-import | point only | values come from a file as `f64`; its `Interval`s (`on_built.rs:183-367`, `knot_split.rs:403-730`, `recognize_curve.rs:370-489`) are lifts of `f64` (`Interval::from_bounds(x, x)`, `Interval::point`) and chart-own boxes — swept |
| quantity | point only | `Decimal::is_negative` (decimal.rs:131), `units.rs:421`: decimal literals of the text, no scalar — read |
| verbs | no read | `DoorScalar: Decide + Bounds + AtRestPolicy` (run.rs:238) names the bound and reads no bracket (its SEAT-4 abstention) — swept: no `lo/hi`, validity or arm read in `src/` |
| bvh | conservative pruning only | `Aabb::from_points` (aabb.rs:91-104) builds a box from each coordinate's `lo/hi`; a box only ever *excludes* a pair (disjoint boxes ⇒ disjoint contents), the direction rule at geom-core real.rs `Bounds` doc. Over a box it is loose, never wrong; it is a read the read door would not reach. Sym in hand (it is `T: Bounds`). No row. |
| profile `seg.rs:1994` `collinear_overlap` | not a hit | `along.mid()` is the algebraic mid of two `T` ends, arithmetic at `T`; the expression is kept |
| topo `attach.rs:443-445` `set_face_surfaces_certifying` | not a hit at Sym | `T::same_value` is `false` at `Sym` (geom-core sym.rs:5548) and at `Dual`; it compares enclosures only at plain `Interval` (interval.rs:503), the mode that goes |
| topo `offset_derive.rs:1595` `certified_speed` | point only | takes `&NurbsCurve3<f64>` (the offset fit is derived at f64 only) |

## 1. Where the expression is dropped: the lifts to `Interval` (read)

These are the structural finding. Each lift reads the value channel (`Interval::from_certified`, `geom_core::lift::Certified` /
`CertifiedNoting`), so **every read downstream of it is a read of the op-by-op interval with no expression in reach**, whatever door it
then goes through. The read-door unit (PR 7852's row) cannot reach them: they hold `Interval`, not `Sym`.

| # | site | lane / what is lifted | runs over a box? | row |
|---|---|---|---|---|
| L1 | `props.rs:7541` `QuadLane::certified` field `lift: Interval::from_certified::<T>`; used at props.rs:745 (`about`), 2168, 2236, 2311, 2397, 5509-5530 (`lift_edge`); `quad_lane.rs:80-160, 587, 632-676, 932-967, 1256-1323, 1493-1494, 1668-1778, 1996` | check 7 / check 10 volume and role readings: `rederive`, `cut_face_rounds`, `closed_form`, `material_sign`, `region_carries` | yes: `QuadLane::certified()` at `Sym<T>` (props.rs:9383); measured by the row's M6 | `check-7s-volume-reading-is-loose-over-a-box` (open, P2, design) names the lift ("lifts each coordinate through `Interval::from_certified`, which reads the value channel"): **matches as the study of the reading; no unit replaces the lift** |
| L2 | `loop_winding.rs:475-488` `enclosed_winding_with` (lane.lift of points, carriers, normal) | a spiric/spline cycle's winding, decided on the lifted copy alone | yes, through the quad lane | `a-lifted-copy-reads-exact-structure-on-the-value-channel-in-three-lanes` (open) — matches |
| L3 | `clearance.rs:4039-4094` `certified_lift` / `Lift::sealed` (`CertifiedNoting`); uses 4281, 4317, 4414, 4527, 4590, 4825, 4842; also 4181, 4785 (`injective::exactly(Interval::from_certified(x), 0.0)`) | the clearance/embedding engine's whole cell geometry (`Cover<Interval>`, `Boundary`) | yes: `clearance::embedded` is asked at `Sym` by `shell.rs:4605` (cavity check; `sweep/tests/shell_cavity_embedded.rs` runs it at `Sym<Interval>`), and `ClearanceLane` at `Sym` (props.rs:9398) | the lift as such: no open row (`clear/clearance-cell-enclosures-are-typed-as-the-interval-scalar` and `clear/clearance-lifts-trv-brackets…` are **closed**). Three reads past it: `a-lifted-copy-…` (`iso_of`, `monotone_line`, `wall_of`, `iso_bounded_domain`), `clearances-free-form-domain-test-reads-image-ends-with-a-hand-ulp-slack` (`iso_of`, `few_ulps`) |
| L4 | `injective.rs` whole module (doc, injective.rs:8-10: "Everything here reads geometry already lifted to Interval … built by the engine's window door"); 160 production `lo()/hi()` reads, `Real::is_bounded` 7980-11438, `partial_cmp` 1331/9159/9186, `interval_sign_as` 1338, `exactly` 1215, `few_ulps` 2014, `from_certified` 664-665 | the touching-pair certificates (monotone, departure, second order) | yes, as L3 | per-site: `a-lifted-copy-…` (`iso_params`, `whole_turn`); otherwise **no row** for the module's Interval reads as a class |
| L5 | `cell_region.rs:122, 364, 379-380` (`lift::Certified`, `from_certified`) | is a chart cell in its face: boundary stops and carrier lifted | yes, as L3 (clearance's subdivision consumer) | `a-lifted-copy-…` names `cell_region` and says it is **not** that shape ("keep the cell where undecided"): mentioned, not scheduled |
| L6 | `props.rs:852-854` `deciding_walk`: `VolumeEnclosure { volume_lo: T::from_computed(volume.lo()), … }` from `round.interval_volume()` | a settled volume step is re-read on the interval re-derivation, re-entered at `T` as opaque values | yes (check 7) | `check-7s-volume-reading-is-loose-over-a-box` — matches (same route) |
| L7 | `props.rs:6337, 6352-6356` `quadrature_contribution` (and the `mid_pad` fold): a quadrature face's flux/area enter `MassProperties` as `T::from_computed(midpoint)` ± an f64 pad | the **reported** volume/area of a curved face | yes (mass properties at the box scalar) | **no row** — this is "the reported-range read (no unit yet)" |

`clearance.rs:5837-5850` `stated_conic` is a seventh drop of a different kind: it maps each scalar of a conic carrier to its **lower end**
(`Bounds::lo`, `lift::LowerEnd`), only where `T::WITNESS == Inexact` (clearance.rs:4439), and `injective::one_conic_read`
(injective.rs:9044) answers `Some(true)` "one conic" when two such lower-end conics are equal (`one_stated_conic`, 9103, `==` on radii,
`equals_exactly` on frames). Kind 5 feeding kind 1: over a box two carriers whose lower ends coincide but whose upper ends differ
read as one conic. Read. Sym in hand at the lift, dropped there. No row.

## 2. Hits by read kind

### 2.1 Signs and comparisons outside `Decide::sign_within`

**Finish / census region lane — topo/src/chart_region.rs, generic `T: Decide + Bounds`, Sym in hand, runs over a box (RegionLane at Sym). All read.**

| site | fn | what it decides | row |
|---|---|---|---|
| 3014 (via 2906, 2965) | `gate_arm_as` (called by `certified_arms`, `spline_chart_arms`) | refuses `Unbounded` when `floor = arm.lo() ≤ 0` **before** the `decide` call: a sphere arm `radius·cos v` with a boxed radius is refused on its value channel, the door never asked | no row |
| 2926, 2945 | `certified_arms` (sphere, spindle) | `v_abs.hi() > π/2` (π) refuses `ArmUnbounded`; `v_lo, v_hi` are the pair's chart window, a chart-own box whose ends are computed from the faces' vertices' chart positions — **flagged**: bounds computed from parameter-box values | no row |
| 1996 | `wrap_band` | exact-point read of 4 corners (`lo == hi`), else `Ok(None)` (no wrap band) | no row |
| 2633 / 2644 | `exact_pair` / `surface_bits_equal` | two surfaces "bit-identical" only if every scalar is a point bracket and equal: over a box never, so the identity arm is lost (conservative, "typed divergence") | no row |
| 2676 | `exact_zero` | point bracket at 0 | no row |
| 3263 | `bit_equal_cyclic` | as `wrap_band` on two polygons | no row |
| 3652, 3671 | `intersection_pieces` `sort_key` | orders crossings along an edge by `frac.lo()` (`partial_cmp`) — kind 3 (an order chosen on the lower end) | no row |

**Blend (sweep/src/blend), generic `T: Decide + Bounds`, Sym in hand, runs over a box (fillet/chamfer at the lane scalar). All read.**
The blend has its own bracket doors, `reach.rs:149 sure` / `157 sure_below` (`x.lo() ≥ band.escalate()` / `x.hi() < −…`, marked
through `k_stats::mark_outcome`, never `sign_within`); their call sites are many (`ARC_INTO`, `GRAZE_CLEAR`, `DEEPEST`, …) and are one hit.

| site | fn | decision on the value channel |
|---|---|---|
| reach.rs:149, 157 | `sure`, `sure_below` | the blend's private sign doors (above) |
| reach.rs:350 | `sign` | `x.lo() > 0` / `x.hi() < 0` picks ±1 (kind 3 too) |
| reach.rs:741 | `sheet_fn` | `n.dot(a).hi() < 0` picks the sign of a sheet (kind 3) |
| reach.rs:1027 | `screened` | `vacant &= depth.lo() ≥ 0` |
| reach.rs:1645-1647 | `canonical_axis` | largest `|lo|` component, then `k.lo() < 0` flips the axis (kind 3) |
| reach.rs:1815 | `corner_reach` | `plane_offset(..).lo() > 0` admits a half-space |
| reach.rs:2143 | `crossing` | `along.abs().lo() > 0` |
| reach.rs:2215, 2272, 2352, 2520 | `face_bound`, `face_bound_in_sheet`, `curve_in_core` | `fine(.., x.hi(), band)` subdivision stops, and `8r ≤ −inner.hi()` settles |
| reach.rs:2481-2484, 2512 | `curve_in_core` | a cell's box from `lo − r`, `hi + r`; picks the widest by `hi` (kind 3) |
| reach.rs:2855 | `displaces` | orders two refusals by `margin.hi()` (which is reported) |
| reach.rs:3076-3077, 3324-3325, 3424 | `band_reach`, `metered` | reach boxes from `lo/hi`; `slack.hi() < width.lo()` decides coaxial |
| reach.rs:3280 | `band_reach` | deepest excess by `hi` (kind 3) |
| reach.rs:3394 | `same_frame` | bit identity of `(lo, hi)` per scalar: never at width>0 unless the same value |
| surgery.rs:906-913 | `blend_surgery` | `frustum_rim_side` kept only if `lo > 0 ∨ hi < 0`, then `(side.lo() > 0) == blend_sense` decides the rim side |
| surgery.rs:2392 | `worse` | `b.lo() < a.lo()` picks which boundedness flag goes with `a.min(b)` (kind 3) |
| surgery.rs:2761, 2802 | `arc_distance`, `arc_along` | `rho.lo() ≤ 0` / `nu.lo() ≤ 0` picks the whole-circle formula (kind 3) |
| surgery.rs:2829 | `past_misses` | `periodic_window_may_hold((past.lo, past.hi), (0, (tb−ta).hi()))` |
| surgery.rs:3083 | `ring_clearance_pass` | least margin by `hi` (kind 3) |
| surgery.rs:3533-3541 | `arc_pieces` | `sweep.lo() ≤ 0` refuses; piece count from `(lo+hi)/2π` (kind 5); `(piece − π).hi() ≥ 0` refuses |
| surgery.rs:3617-3618 | `RimTrim::of` | `(rim_at − at_trim).lo() > 0` picks which end is decided; else refuses |
| surgery.rs:3824, 3886-3891, 3909, 3929, 3974 | `missed`, `within`, `graze`, `arc_within` | layer break, clip sign `b.lo() > 0`/`b.hi() < 0` picks the clip formula, `width.lo() ≥ 0`, `into.lo() ≥ 0`, `(k − reach).hi() ≥ 0` |
| surgery.rs:3983 | `arc_within` | `mid = mid_param(x.lo(), x.hi())` then turns (kind 5) |
| surgery.rs:4379 | `split_param_in_span` | `(t − st0).lo() > 0 ∧ (st1 − t).lo() > 0` decides inside |
| surgery.rs:6190, 6302 | `arc_window`, `attach_contact` | ends finite; `(t1 − t0).lo() > 0` |
| battery.rs:141 | `holds_enclosures` | `third.lo() < third.hi()` tells which scalar this is (not a value read) — not a box hit |
| battery.rs:1785 | `chain_turns` | `d0.min(d1).lo() == d0.lo()` picks which end's tangent (kind 3) |
| battery.rs:1810 | `chain_turns` | `aligned: tau_a.dot(tau_b).hi() < 0` **stored** in a tangent relation record |
| battery.rs:3360 | `chain_apart` | `(sum − π).hi() < 0` |
| open/end_face.rs:175 | (end-face frame) | `turn.dot(axis).hi() < 0` |
| open/end_face.rs:598 | `line_clearance` | `over`: a quotient only where `y.lo() > 0 ∨ y.hi() < 0` (kind 2: a division's premise) |
| open/end_face.rs:943 | `EndFace::of` | `(tb − ta).lo() ≤ 0` refuses backward |
| build.rs:360 | `octant_chart` | `score = …norm().lo().abs()` ranks frames (kind 3) |

Rows: `an-offset-read-twice-…-twenty-five-generic-readings` lists `surgery::arc_within`, `piece_distance`, `arc_along`,
`arc_distance` and `a-measured-norm-less-a-stored-radius-…` names "blend/reach.rs region functions and blend/surgery.rs distances":
both re-spell the **arithmetic** that feeds these; neither replaces the bracket read. `a-select-arm-read-over-the-whole-box-…`
names `end_face`'s radial reach (an arm question, not 598/943). So: **mentioned, not scheduled** for every row above. Outside
boxfinish, `band/blend-reach-crossing-is-a-sole-bracket-door-missing-from-the-bounds-roster` (open) is about the roster, not the read.

**Profile, generic `T: Bounds`, Sym in hand, runs over a box (profiles replay at the lane scalar). Read.**

| site | fn | kind |
|---|---|---|
| fillet_select.rs:182 | `nearest_joint` | the nearest candidate chosen on `setbacks[k].lo()` — kind 3 (LIB-G2 LB3's ratified selection) |
| path/arc_fillet.rs:622-665 | `map_refusal` | `nearest_candidate` on `setback.lo()`; `on_branch` reads `radius.lo() > 0`, `rho.lo() > 0`, `branch.lo()·nearest.branch.lo() ≥ 0`; `leg_length.lo() > fit_reach.lo()`; least boundary by `lo` — decides which radius window a refusal **reports** (kinds 3 and 4, payload only) |
| path/arc_fillet.rs:495 | `map_refusal` | `arm.lo() ≤ 0` picks the refusal's site word (payload only) |
| path/arc_fillet.rs:692, 711 | `map_refusal`, `anchor_span` | reported `boundary.lo()`; `anchor_span` returns an `f64` from `.lo()` (kind 4/5) |

No boxfinish row (`the-fillet-reads-two-signs-off-numbers-into-what-it-stores` is `sugar.rs`, see 2.3).

**Booleans and other topo generic reads. Read.**

| site | fn | kind, disposition | row |
|---|---|---|---|
| boolean/face_reading.rs:238-245 | `face_crossings` `after` | `descending = t1.hi() < t0.hi()` and `tb.hi() < ta.hi()` order meetings on a span: curve-parameter, but the ends `t0, t1` are the edge's stored params at `T` — **flagged** (bounds from parameter-box values) | no row |
| boolean/face_reading.rs:303 | `face_crossings` | `inside.0.hi() < inside.1.hi()` admits a touch's arc | no row |
| boolean/glue.rs:253-295 | `decided_glue` `reach` | `rho.hi()` and `range_about(..).0.lo() ≤ reach`: candidate pruning in the conservative direction (keeps a candidate unless its cover is decided farther) | mentioned in `an-axis-pairs-bound-…`, `an-unproven-plane-pairs-…`, not scheduled |
| boolean/carrier_touch.rs:259, 296 | `over`, `walk` | `floor = tangency_floor(parting(rho, bend)).hi()`, then `ell.hi() ≤ floor` stops subdividing: a chart-own piece length against a floor **computed from parameter-box values** (`rho`, `bend`) — flagged | mentioned in `a-measured-norm-…` (as an identity reader), not scheduled |
| boxes.rs:345, 360-367 | `axis_key`, `centred_box` | AABBs from `lo/hi` (conservative pruning, as bvh) | no row |
| separation.rs:430 | `image` | a moved box from bracketed rotation entries: a disjointness grant (conservative) | mentioned in `an-offset-read-twice-…` (as `intersect::separation_range`), not scheduled |
| transform.rs:712 | `map_isometry` | `stretch.structure_bracket() != Some((1,1))` refuses "a line's chart image is not affine": a body moved by a **boxed** isometry whose stretch is 1 as an expression but wider on the value channel refuses | no row (`stretched` appears in `a-recorded-direction-…`, another subject) |
| props.rs:633-642 | `whole_width_len` (→ `resolution_stop`) | `Stop::Met` when the summed area bracket `Bounds::lo/hi(area)` and pads meet a resolution: a stop decided on the value channel | no row |
| props.rs:5594 | `far_from` | `lever(..).lo()`, `.hi()` decide a region near/far | no row |
| solid_contain.rs:2937 | (ray start) | `is_exact_zero(ray.start())` picks the past formula (kind 3); the only non-door read in the ray file | covered in spirit by `the-ray-walks-curved-…` (which re-spells the aim), not scheduled |
| chord_join.rs:3399-3400, splitting/spline_arc.rs:66-72, link.rs:3722/3845/4175/4216, boolean/vtxfac.rs:1382, bound_side.rs:1113 | various | `point_value()` gates: a value that is not a point bracket takes the other arm or `None` (swept) | no row |

### 2.2 Validity (domain checks on the value channel) — swept unless marked read

All at generic `T`, Sym in hand, value channel read (geom-core: `is_bounded`/`is_poison` return the value channel verbatim):

- **Invalid margin ends a reading** (read): `props/settle.rs:353, 417` (`cause.margin.is_invalid()` → `Step::Poisoned`, check 7's
  settle), `props.rs:1594`, `validate.rs:3396` (`DEFECT` lever), `clearance.rs:2218, 2574, 2580` (at Interval, after L3),
  `chart_region.rs:596` (display only), `boolean/refusal_routes.rs:1384`. The decision door already gives Invalid on the value
  channel without the tier; these consume it — reached by PR 7852's read door, **not** separately (common.md fact 1).
  `the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number` (parked) is one measured instance.
- **Domain test spelled as poison** (read): `cover.rs:1483` `chord_slack`: `√(radius/2 − envelope)` `.is_poison()` decides "the envelope
  exceeds the bound" — a root's premise read on the value channel, refuses "as soon as it MIGHT". No row.
- **Boundedness gates** (swept): `chart_region.rs:3408` `edge_lengths` (`!len.is_bounded()` → `EdgeScale`), `census.rs:1654`
  `bounded` (a division by a parallel pair's zero), `replace_face.rs:1563, 4526-4529`, `splitting/join.rs:442`,
  `splitting/containment.rs:1595`, `boolean/mod.rs:9662`, `boolean/vtxfac.rs:1917` (picks an arm by `bend.is_bounded()`, kind 3),
  `link.rs:3824-4218` (roots), `held.rs:136`, `stands.rs:482`, `shell.rs:4762`, `spline_trim.rs:458`, `session_box.rs:418`,
  `cover.rs:1266`; sweep `loft.rs:830`, `skin.rs:839, 1035`; profile `seg.rs:1108, 1261`, `validate.rs:1671`. No row for any as a
  class; `a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box` (open) is the measured instance in profile.
- **Structure reads** (`SpanLocate::structure_positive` / `structure_bracket`, value channel at Sym, geom-core sym.rs:5881-5890) — read:
  `sweep/skin.rs:737, 761, 796-798, 839` `segment_curve` (zero-length chord, zero sweep, arc rim positive: refuses
  `degenerate`), `skin.rs:1034` `chord_length_parameters` (`RowMotionUndecided`), `loft.rs:1187` `segment_pieces`
  (`SectionStructure`); topo `cover.rs:1311, 1357, 1585, 1610`, `spline_trim.rs:216, 517`, `pcurves_rings.rs:750-793`. Loft runs at
  the lane scalar, so these reach a box. **No row** (`a-loft-section-corner-over-a-box-wider-than-eps-refuses-in-the-section-gate`
  cites skin.rs:1411/1456, the profile section gate, a different read).

### 2.3 Choice of an arm (swept; the ones with rows read)

At `Sym` these record a node and compute the value channel by `T`'s rule (a hull where the selector straddles); the read is then
whatever reads the result. Listed because the decision names them:

- `select_le_zero`: topo `shell.rs:5149, 5289`, `region.rs:1167`, `sector_face.rs:244`, `ring_path.rs:187, 599`,
  **`ruled_region.rs:506-507`** (row `a-select-arm-read-over-the-whole-box-…` — matches), `vertex_section.rs:218` (on
  `Rounded`, f64), `census/depth_gap.rs:381-383`, `pcurves/decision.rs:1638`; sweep `blend/surgery.rs:6229`,
  `blend/arms.rs:1665, 1678, 2079` (`RigidMotion::select_le_zero`, a hull of two frames — the shape of
  `an-aimed-rays-own-direction-is-read-on-a-selected-frame`, which names `side_reader` only: mentioned-by-shape, not scheduled);
  profile `seg.rs:2544`, `sugar.rs:128`.
- `copysign` / `unit_sign`: topo `sector_face.rs:223, 234`; sweep `blend/arms.rs:1414, 1449, 1592`, `revolve/axis.rs:361`;
  **profile `sugar.rs:1290`** (`copysign(rho)`, row `the-fillet-reads-two-signs-off-numbers-into-what-it-stores` — matches).
- `reduce_periodic(_centred)`: profile `sugar.rs:854, 959` (no row; `three-values-read-wide-…` names a period tie in geom-core
  `period.rs`, not these).
- `floor` at `T`: `shell.rs:4199`, `rim_wedge.rs:678, 858, 975, 980, 1242` (types not checked — swept); `pcurves_rings.rs`,
  `spline_trim.rs`, `injective.rs` floors are on `f64`.
- Branches on a bracket that pick a formula: listed in 2.1 (reach.rs:350, 741, 1645; surgery.rs:2392, 2761, 2802, 3886; battery.rs
  1785; chart_region 3652; vtxfac 1917; solid_contain 2937).
- `min`/`max`/`abs` at `T`: hundreds of sites, not enumerated. One with a box consequence read: `chart_region.rs:2956` cone arm
  `v_lo.max(−v_hi).max(0)`, gated through `gate_arm_as` (2.1).

### 2.4 Reported ranges

| site | what is reported | op-by-op interval? | row |
|---|---|---|---|
| `props.rs` `MassProperties { volume, surface_area: T, volume_pad, area_pad }` (props.rs:86-103) | mass properties | closed-form faces at `T` (expression kept); **quadrature faces `T::from_computed(midpoint)` ± f64 pad** (L7, props.rs:6352) — dropped | no row (known: reported-range read, no unit) |
| `props.rs:158-170` `SignCertificate::enclosure` | volume bracket = `volume ± from_computed(pad)` | mixed, as above | no row |
| `props.rs:2524-2528` `interval_volume`, `2651-2656` `outward_volume` → `validate.rs:6819` (`VolumeSignUnresolved` payload) | check 7's refusal bracket | yes: the lifted re-derivation (L1), else `Bounds::lo/hi` of the enclosure | `check-7s-volume-reading-is-loose-over-a-box` — matches (its measured `Enclosure{…}` is this) |
| `clearance.rs:3047-3064` `Bound::lo/hi/enclosure`, `5811` `Crossing::distance: distance.hi()`, `1505` `box_dependent` | clearance verdict's reported separation and a crossing's distance | yes (after L3) | no row (`a-clearances-rebuild-is-fixed-by-its-point-only-…` is about the rebuild key) |
| `blend/battery.rs:582, 783, 793, 846` (`radius: radius.lo()`), `171` `measured` (`MarginDiag` of `lo/hi`) | blend refusal payloads | lower end / value channel | no row (payload only, decides nothing) |
| `profile/path/arc_fillet.rs:692` | a fillet refusal's radius window | lower end | no row |
| export (step-export, stl, mesh) | — | point only (§0) | — |

### 2.5 A point picked out of an enclosure

No call of `Real::chosen_point` or `stated_point` in these ten crates' `src/` (grep; PR 7835 owns it). Its kin:

| site | fn | pick | box? | row |
|---|---|---|---|---|
| clearance.rs:5837 → 4439 | `stated_conic` | each scalar's **lower end** | yes | no row (§1) |
| chart_region.rs:2536-2537 | `boundary_segments` | `mid_param(lo, hi)` of each chart vertex, a nominal polygon | yes | no row |
| chart_region.rs:2240 | `interior_witness` / `decomposition_witness` | `T::from_computed(x)` at f64 chart points derived from the polygons (chart-own, computed from box values: flagged) | yes | no row |
| spline_trim.rs:413-414, 480-489 | `middle`, `bezier_cells` | bracket middles of control points; a cell centre re-entered `from_computed` | yes (loft NURBS walls) | no row |
| spline_trim.rs:1269, 1294, 1361 | `bezier_pieces` `out_of_scalar` | `Tracked::at_middle` (geom-core running.rs:567): middle **plus** a bound to every member of the bracket — sound, as wide as the box; feeds the ray test and the containment door | yes | no row |
| boolean/ops/interior_cuts.rs:542 | `tube_corners` | corners from f64 march bounds, `from_computed` | f64 march (section lane is f64-only, props.rs `section_lane` None at Sym) — point only | — |
| props/quad_lane.rs:37-41 | `mid_pad` | midpoint/half-width of the lane's Interval (L7) | yes | no row |
| blend/surgery.rs:3536, 3983 | `arc_pieces`, `arc_within` | `(lo+hi)/2`, `mid_param(lo, hi)` | yes | no row |
| blend/reach.rs:457, 2722, 3246 | (reach cells) | `v.map(T::from_computed)` of f64 corners | swept | no row |
| link.rs:3845, 4216; replace_face.rs:4585, 4633; pcurves/mint.rs:1321; boolean/vtxfac.rs:898; pcurves_rings.rs:719; ring_path/spline_wall.rs:62 | various | `from_computed` of a numerically computed f64 (a solved parameter, a foot) — an opaque at Sym, so no identity is proved over it | swept | `scripts/gates/from-computed-sites.tsv` lists the owed ones; no boxfinish row |

## 3. What the patterns could not match, and the second pass

**Patterns used**: `.lo()/.hi()`, `Bounds::lo/hi`, `certified_bracket`, `enclosure_probe`, `same_value`, `.width()`, `.mid()`,
`is_bounded`, `is_poison`, `is_invalid`, `sign_within`, `partial_cmp`, `is_positive/negative`, `select_le_zero`, `reduce_periodic`,
`meet_readings`, `chosen_point`, `stated_point` over the ten `src/` trees.

**Gaps, and what the second pass found:**

1. **A read made after a lift to `Interval`** has no `T` in sight, so a pattern on `Bounds` misses that the interval came from a
   box. Second pass: grepped the lifts (`from_certified`, `lift::Certified|Bracket`, `CertifiedNoting`, `certified_lift`,
   `.sealed()`, `Interval::from_bounds`, `QuadLane::lift`) → §1, L1-L5. This is the largest finding: the quad, clearance, cell-region
   and injective lanes read **every** value as the op-by-op interval, and the read door cannot reach them. Not done: each of
   injective.rs's 160 and clearance.rs's ~37 reads classified one by one (swept as a class).
2. **Value-channel reads under other names.** `SpanLocate` (`point_value`, `structure_positive`, `structure_bracket`,
   `enclosure_hull`) reads the value channel at Sym (sym.rs:5881-5890) and matched none of my first patterns. Second pass → §2.1
   last row, §2.2 structure reads (skin/loft, cover, spline_trim, transform), `is_exact_zero` (solid_contain, profile `lib.rs:322,
   347`, `path.rs:5525, 6520` — swept, bulge/witness exact-zero arm choices; no row).
3. **A value re-entered from an f64** (`T::from_computed`) drops the expression without any bracket word at the site. Second
   pass → L6, L7, §2.5.
4. **Private bracket doors** (`blend::reach::sure`, `k_stats::mark_outcome`) decide without `sign_within`; found by reading reach.rs.
   Not swept: other crates' private doors called from mine with a `T` (e.g. `geom::periodic_window_may_hold`,
   `geom_brep::props::quad::mean_boundary_displacement`, `geom::cover::range_about`); those homes are other sections'.
5. **Comparison operators**: none possible on `T` (geom-core real.rs:12, no `PartialOrd`/`PartialEq` bound), so `<` on a scalar
   only appears after `lo()/hi()` — covered.
6. **Not reached**: `min/max/abs` enumerated (2.3 says so); `floor` at `T` in `rim_wedge.rs` not typed; test files pinning a read
   over a box were listed by name only (`topo/tests/boxed_revolved_bodies_read_what_their_members_read.rs`,
   `sweep/tests/volume_premises_over_a_box.rs`, `side_reader_boxed_brick_rows.rs`, `side_reader_tilted_cap_rows.rs`,
   `sweep/tests/an_aimed_ray_over_boxed_door_bodies.rs`, `sweep/tests/shell_cavity_embedded.rs`), not read for which reads they pin.
   Note: `a-lifted-copy-…` says "no door builds a curved body over a box today"; `boxed_revolved_bodies_…` builds one by hand through
   the Euler doors at the box scalar, so L1-L5's curved arms are reachable in tests at least.

## 4. Summary of row coverage

- **Matched (an open row schedules the site's repair or study):** L1/L6 and the check-7 bracket → `check-7s-volume-reading-is-loose-over-a-box`;
  L2, and clearance `iso_of`/`monotone_line`/`wall_of`/`iso_bounded_domain`, injective `iso_params`/`whole_turn`, quad_lane
  `exact_value`/`way_along` → `a-lifted-copy-reads-exact-structure-on-the-value-channel-in-three-lanes`; clearance `iso_of` slack →
  `clearances-free-form-domain-test-reads-image-ends-with-a-hand-ulp-slack`; `ruled_region` aim →
  `a-select-arm-read-over-the-whole-box-…`; `sugar.rs:1290` → `the-fillet-reads-two-signs-off-numbers-into-what-it-stores`;
  Invalid-margin consumers → PR 7852's read-door row.
- **No row:** the lifts themselves (L3, L4, L5 as classes; L7 the reported mass properties); `stated_conic`/`one_stated_conic`;
  chart_region's region-lane reads (`gate_arm_as` floor, `certified_arms` window, `wrap_band`, `exact_pair`, `bit_equal_cyclic`,
  `exact_zero`, `intersection_pieces`, `boundary_segments`, `interior_witness`); every blend bracket read (§2.1, 40-odd sites, its
  `sure` doors); profile fillet selection (`nearest_joint`, `map_refusal`); `transform::map_isometry` stretch; `whole_width_len`,
  `far_from`; `face_reading`, `carrier_touch` floors; skin/loft structure gates; `chord_slack`; spline_trim's midpoints; the
  boundedness gates as a class; boxes/separation/bvh pruning (conservative; arguably needs none).
- **Mentioned, not scheduled:** `an-offset-read-twice-…` and `a-measured-norm-less-a-stored-radius-…` (blend surgery/reach,
  carrier_touch, separation: they re-spell arithmetic, the bracket read stays); `an-axis-pairs-bound-…`, `an-unproven-plane-pairs-…`
  (glue); `an-aimed-rays-own-direction-…` (blend arms' selected frames, by shape only); `a-lifted-copy-…` (cell_region, explicitly
  "not this shape").

---

# Appendix B-editor

## B — editor-core (src), pncad, pncad-py, viewer, demos: reads that consult a value's interval alone over a box

Sweep by one agent, 2026-12-06, on `boxfinish/reach-census` (= origin/main) plus `pr7852` for rows. READ ONLY.
"read" = I read the code at that line; "swept" = pattern-matched only. Nothing was measured.
Production unless marked. Patterns used (production-only filter that drops `#[cfg(test)] mod` tails):
`certified_bracket`, `Bounds::lo/hi`, `.lo()/.hi()/.width()/.mid()`, `is_bounded`, `is_poison`, `chosen_point`,
`stated_point`, `point_value`, `structure_*`, `enclosure_hull`, `.value().<read>`, `SolveScalar::{quoted,upper,exactly_zero,zero_everywhere}`,
`param_box:` (every place a box enters an evaluation), `replay_leaf`/`read_leaf_with` (every certified-leaf consumer).

## 0. Where a parameter box enters (the reach frame for everything below)

`param_box: Some(..)` in production (read): `drive.rs:1460` (leaf replay, `DriveMemos::replay`), `drive.rs:2575`
(`assertion_at`), `stackup.rs:796` (`leaf_opts`), `report.rs:411` (`leaf_histogram`), `clearance.rs:1358`
(`clearance_on`), `eval/mod.rs:5171` (served leaf). Degenerate (point) boxes: `drive.rs:1294` witness at f64,
`drive.rs:2416` probe midpoint, `clearance.rs:2071` witness rebuild at f64, `mc.rs:467/553` (f64 samples, point by
`AxisScalar for f64`). The lane of every certified-leaf replay is `SymbolicDials::lane()` (`drive.rs:436`):
`Sym<Interval>` when enabled (the default), plain `Interval` (`LeafLane::Numeric`) when off.
`SymbolicDials::off()` (`drive.rs:419`) has NO production caller in my scope: its only call is the test
`the_drive_report_reads_word_for_word` (`drive.rs:2853`); `demos/tour/src/chaintol.rs:91` reads
`DriveConfig::default().symbolic` (on). `pncad-py` binds no driver (module doc `py/analysis.rs:83-97`), so Python
cannot reach `LeafLane::Numeric`.

## 1. Kind (4) — reported ranges: every place an enclosure of a VALUE leaves over a box

The single funnel is `eval::leaf::read_leaf` (`crates/editor-core/src/eval/mod.rs:3784-3815`, read). Every
certified-leaf consumer that wants a value goes through `replay_leaf` (`eval/mod.rs:3696`) into it; the clearance
consumer goes through `read_leaf_with` (`eval/mod.rs:3751`). `ParamBoxVerdict` / `CertifiedLeaf`
(`drive.rs:750-830`, read) carry NO value enclosure: a certified leaf holds its `ParamBox`, verdict-vector key,
per-node content keys and `SymCounts`; `MeasureAccounting` holds parameter-box MASSES. So nothing value-shaped
leaves through the verdict itself; it leaves only through the replays below. (The brief's `LeafMeasure` does not
exist on main or on pr7852's crates; the type is `eval::leaf::MeasureRead`, `eval/mod.rs:3662`.)

| # | site | what is reported | channel | Sym in hand? | box reach |
|---|---|---|---|---|---|
| R1 | `read_leaf`, `eval/mod.rs:3800-3806` (`want.measure`) | `out.measure = certified_bracket(value)` and `out.measure_bracket = (value.lo(), value.hi())` | value channel verbatim (op-by-op interval): `CertifiedEnclosure::certified_bracket` / `Bounds` on `Sym<Interval>` | **YES** — `value: T = Sym<Interval>` is in hand at the line; the bracket is taken off its value channel and the expression is dropped right there (only `(f64,f64)` crosses into `LeafReadback`) | yes: every certified leaf of a drive |
| R2 | `read_leaf`, `eval/mod.rs:3808-3811` (`want.assertion`) + the projection `replay_leaf` passes, `eval/mod.rs:3718-3720` (`\|v: Sym<Interval>\| v.value()`) | `AssertionVerdict<Interval>`: `Holds/Violated { measured, bound }` as intervals | value channel | **dropped at `eval/mod.rs:3719`** (`AssertionVerdict::map(&project)`, `measure.rs:723`, maps `Sym -> Interval`). The verdict ARM itself was decided inside the evaluation by `measure::decide_assertion` (`measure.rs:840`) through `k_stats::decide_flagged` — the Decide door, so the read-door row covers the arm; the two NUMBERS reported beside it are the value channel | yes |
| R3 | `stackup::worst_case`, `stackup.rs:2072-2165` | `WorstCase { lo, hi, leaves }`: fold `min lo / max hi` over R1's `measure` per certified leaf; rendered in `Stackup::render`, golden text | value channel of R1, then an f64 hull | dropped at R1 (only `(f64,f64)` per leaf reaches the fold) | yes |
| R4 | `report::leaf_histogram`, `report.rs:398-460` | `HistogramRow { leaf, mass, enclosure }` with `enclosure = readback.measure_bracket` (R1's STORED bracket) | value channel; note it is taken through `Bounds::lo/hi`, not `certified_bracket`, and is set inside the `Ok` arm, so it is present even for a value that carries a domain violation (where R1's `measure` is `Ok(None)`) | dropped at R1 | yes |
| R5 | `drive::assertion_at`, `drive.rs:2560-2591` | returns R2's `AssertionVerdict<Interval>`; re-exported on the façade (`pncad/src/analysis.rs:84`) | as R2 | dropped at R2 | yes, per leaf box |
| R6 | demo `chaintol::certified_pin_boxes`, `demos/tour/src/chaintol.rs:414-462` | each pin centre's half-widths `(x.hi()-nominal, max\|y\|)` over the WHOLE study box | value channel via `Bounds` (`x.lo()/x.hi()`, lines 456-457); its doc says "this is a REPORTING surface — the bracket is being drawn, not decided on" | **YES** — `x, y: Sym<Interval>` from `chain::pin_axis` (`chain.rs:180`) are in hand at 456-457 | yes (whole box, one evaluation at `Sym<Interval>`); demo code |
| R7 | demo `tolerance::requirement_over_leaves`, `demos/tour/src/tolerance.rs:831-870`; `chaintol.rs:355-380` | per-leaf holds/violated/unevaluated counts and masses | reads R5's arm only (`v.holds()`), not its numbers | n/a (no number reported) | yes; demo |

Also reported over a box, but NOT a value enclosure (no hit, listed so the gap is closed):
- `range.rs` (`RangeSearch`, `certified_range`) and its surfaces `pncad-py/src/py/range.rs`,
  `viewer/src/session/range.rs:245-316`, `viewer/src/evalseam.rs:964-1041`: report PARAMETER offsets (proven
  interval of the field, a point proven different). Decided by `drive::classify` (`range.rs:1449`), i.e. by the
  driver's log/verdict-vector reads; no value bracket is read or reported (read: `range.rs:1440-1540`).
- `analysis.rs` tail/box mass, `axis_std_deviation`, `ParamBox::mass`; `drive::account/tail` (`drive.rs` ~2297-2363);
  `ClearanceMass`, `LeafFold` (`clearance.rs:1636-1820`): masses of PARAMETER boxes (role 3, the box's own coordinates).
- `stackup::sensitivities` (`stackup.rs:589`): `Dual64` at the nominal point; point only.
- `mc.rs`, `pncad-py` `monte_carlo`/`McReport` (`py/analysis.rs:855-1260`): f64 samples; point only.
- `pncad::analysis::clearances_at_nominal` (`pncad/src/analysis.rs:168-200`): `Interval` over NO box (role 2).
- `pncad-py` `evaluate` (`py/value.rs:3055`): `param_box: defaults.param_box` = None; point only. pncad-py binds
  nothing that reports a measurement over a box (module doc `py/analysis.rs:83-97`; the open row
  `work/bind/certified-analysis-half-compiles-into-the-wheel-unbound.md` is about whether to bind it).
  **Answer to "what does pncad-py return for a measurement over a box": nothing — it has no door for one.**
- viewer: no consumer of `worst_case`, `leaf_histogram`, `assertion_at` or a value bracket (swept:
  `grep worst_case|leaf_histogram|assertion_at|stackup|ParamBox crates/viewer/src`).
- Clearance reports: `ClearanceReport` (`clearance.rs:1061`) carries a verdict, a `Witness` whose
  `GeometryWitness.distance` is an f64 measured on an f64 rebuild at the leaf's midpoint (point), cell receipts and
  `DischargeWidths` (chart-cell diameters, topo `clearance.rs:1248`). No value enclosure leaves; see K1-3 for the
  decision side.

**Reported-range rows (brief: "no unit yet") — verified.** Main `work/` and `pr7852 -- work/` grepped for
`reported`, `range a measure`, `certified bracket`, `certified_bracket`, `measure_bracket`, `MeasureRead`,
`LeafMeasure`, `leaf_histogram`, `HistogramRow`, `worst_case`, `WorstCase`, `read_leaf`, `certified_pin_boxes`,
`requirement_over_leaves`, plus boxfinish titles containing measure/report/bracket. Result: "range a measure"
appears only in pr7852's item file (`an-interval-over-a-box-covers-...md:78`, the decision text itself) and
`work/boxfinish/log.md:1408` (designers' round-3 note) — a statement of the decision, not a unit. `worst_case`
appears only in `work/certread/the-box-driver-carries-no-part-resolver.md` (open; about the resolver, not the
bracket: mentioned, not scheduled). `certified_pin_boxes` appears only in
`work/boxfinish/a-moved-leaf-is-finished-again-at-the-box-scalar-and-the-tours-pin-refuses-at-export.md` (open;
about the pin's export refusal: mentioned, not scheduled). `read_leaf` appears in
`work/doctail/node-error-kind-has-no-fieldless-projection.md` (unrelated). **R1-R6: no row.** The natural unit is
one: R1 is the single funnel (R3/R4/R5 are its consumers; R6 is a demo that bypasses it), and the expression is in
hand at R1 and R6 and only there.

Stale prose found on the way (no hit, worth the unit's diff): `stackup.rs:61` ("replays ... at `Interval`") and
`stackup.rs:84`/`:2066-2069` ("its evaluation scalar, `Interval`, has no tangent channel") describe the
pre-E12 numeric lane; the replay runs `Sym<Interval>` by default (`stackup.rs:2085` comment says so).

## 2. Kind (1) — signs/comparisons that DECIDE outside `Decide::sign_within`

| # | site | read | Sym in hand? | box reach | row |
|---|---|---|---|---|---|
| K1 | `clearance::closest_pair`, `clearance.rs:2190-2216` (the `Ask::Within` arm) | picks the station pair by `Bounds::hi(over.separation(a,b))` (`:2197`), decides it through `ask.confirms(reach, band)` (topo funnel on a plain `Interval`), and on decline compares `Bounds::lo(reach) <= Bounds::hi(ask.bound())` (`:2205`) to call the pair `box_dependent` | **dropped in topo**: `topo::clearance::Enclosure` holds `Surface<Interval>` (`topo/src/clearance.rs:1466-1496`) and `separation` returns a plain `Interval` built from chart stations; the lane's `Sym` never reaches editor-core here | yes: a clearance `≤ c` over a leaf box | `work/clear/an-upper-bound-at-the-boxs-true-maximum-refuses-with-a-false-message.md` (open, P3) is this very reading ("whether the reading can be decided is the row's question") but schedules the message/the three-way table, not an expression; **mentioned, not scheduled**. `work/clear/one-home-for-the-clearance-witness-verifier.md` (open) moves the code, not the read |
| K2 | `eval/wire.rs:458-462` (clearance assertion arm) + `ClearanceRefusal::of_bound`, `clearance.rs:671-686` | the bound expressions' values are projected `Interval::from_bounds(v.lo(), v.hi())`; `of_bound` then refuses `EmptyBand` on `lo.lo() > hi.hi()`, and the engine reads the bound as `topo::ClearanceBound` (`Interval`, `measure.rs:665-676 sweep_bound`) in every cell decision | **dropped at `wire.rs:461`** (`payload.values: T`, Sym at the leaf lane) | yes where `c` depends on a toleranced parameter | no row (`sweep_bound`, `ClearanceBounds`, `wire_clearance` hits are about other things: `doors/assertion-rows-spell-at-least-two-ways`, `clear/a-clearance-sweep-is-not-cancellable...`, etc.) |
| K3 | `mate::solve::on_an_axis`, `mate/solve.rs:437-449` | `e.upper() < 0.0` / `(0 - e).upper() < 0.0` picks the axis sign; `exactly_zero` of two coordinates gates it | value channel (`SolveScalar for Sym` forwards to `self.value()`, `eval/mod.rs:4355-4380`); Sym in hand, expression unread | yes: mate documents are evaluated in drive leaves (row `a-carried-frames-renormalization-is-logged-at-f64-and-not-run-at-the-box-scalar` says "every leaf of a driven mate document") | `work/msolve/exactly-zero-guards-a-division-it-cannot-see-at-f64.md` (open) lists it as "a non-issue at f64": **mentioned, not scheduled** for the expression |
| K4 | lever upper bounds: `mate::solve::arm_of` (`solve.rs:1258-1281`, `v.by.abs().upper()`, `‖o‖.upper()`), `distance_from` (`:1296-1300`), `mate::value::selection_reach` (`value.rs:1909-1918`), `reach_past` (`value.rs:2072-2074`), `mate::reach::lever_reach` (`reach.rs:293-305`) | an f64 OVER-statement read off `Bounds::hi` of the value channel; it feeds `Arm::of` and the least turn's conditioning, i.e. refusal decisions (`LeverRefusal::OutOfRange`, `PastRoundingReach`) | value channel; Sym in hand | yes | no row for the expression (`arm_of` rows `doctail/a-least-turns-arm-is-read-about-the-copys-origin...`, `formwords/a-copys-slides-enter-a-datums-reach...` schedule WHAT the arm measures, not its enclosure): **mentioned, not scheduled** |
| K5 | `mate::value::distinct`, `value.rs:2081-2090` | dedup key includes `[o.x.upper(), ...].to_bits()` | value channel; an identity, not a sign | yes | no row (low weight: two charts whose origins differ in expression but share a value-channel upper end would merge; read, not measured) |

The driver's leaf classification, split choice and flip classification in my crate are NOT kind (1) hits:
`classify_replay` (`drive.rs:2022-2192`, read) reads escalation logs and verdict-vector equality, i.e. the
products of Decide calls made inside the replay; `bisect`/`split_axis` (`drive.rs:2254`, `analysis.rs:1050`) read
the PARAMETER box's widths and each node's read set; `diff_verdicts`/`FlipEvidence` reads recorded signs. The
assertion's verdict (`measure::decide_assertion`, `measure.rs:840-870`) goes through `decide_flagged`. The product
gather (`product.rs`) and the at-rest census decide in topo through the census door (swept: no `Bounds`/`lo()`/
`hi()` in `product.rs`). `coincide` replays at `type Lane = Sym<f64>` (`coincide/replay.rs:107`): point only; its
`Bounds::hi(arm.length())` (`coincide/replay.rs:392,831`) is at f64.

## 3. Kind (2) — validity read off the value channel outside Decide

| # | site | read | Sym in hand? | box reach | row |
|---|---|---|---|---|---|
| V1 | `expr::refuse_non_finite`, `expr.rs:2158-2164`; callers `measure::finite` (`eval/measure.rs:1354`) and every document expression | `value.is_bounded()` → `EvalError::NonFiniteResult` (a measure refuses `NonFinite`) | `is_bounded` on `Sym` returns the value channel verbatim; expression in hand, unread. An expression bounded over the box whose op-by-op interval is not (a quotient whose denominator's interval reaches 0) refuses here, outside the read door | yes: every expression and measure evaluated in a leaf | no row (`refuse_non_finite` appears only in `work/pcert/chart-u-period-folds-an-in-band-net-closure-into-no-period.md`, unrelated). The read-door row (`a-margin-definite-...-reads-the-box-twice`) answers "undecided AND invalid asks" at the Decide door only |
| V2 | `ClearanceRefusal::of_bound` (`clearance.rs:671-686`) | NaN/empty-band refusal of the bounds — see K2 | dropped at `wire.rs:461` | yes | as K2 |
| V3 | `MeasureRead`'s `Ok(None)` arm (`eval/mod.rs:3804`) | `certified_bracket` returns `None` when the VALUE CHANNEL carries a domain violation; `stackup::worst_case` turns it into `StackupRefusal::WorstCaseUncertified` (`stackup.rs:2135-2139`) | Sym in hand, value channel read | yes | no row (part of R1's unit) |

## 4. Kind (3) — the choice of an arm off the value channel (outside the Sym op's own hull)

All in the mate solve, all at `T: SolveScalar`, whose `Sym` impl forwards every read to `self.value()`
(`eval/mod.rs:4355-4384`, read); reachable over a box in a driven mate document.

| # | site | choice | row |
|---|---|---|---|
| A1 | `mate::turn::zero`/`aligned`, `turn.rs:77-91` (→ `seated`, `spans`, `across`, `slide_direction`, `settle`) | which target axis `n` lies along, by `zero_everywhere` = value channel `[0,0]` | `work/decide/is-exact-zero-reads-tags-copies-and-decisions-off-a-number.md` (open, P2) names `mate::turn::zero` and says such sites ask the expression once `Expression::proves_zero` is on main: **scheduled (partially: an exact-zero read, the arm is "aligned or not")** |
| A2 | `mate::value` identity shortcut, `value.rs:601-604` (`.all(SolveScalar::zero_everywhere)`) | skip the normalization arm | same row as A1 (same reader) |
| A3 | `mate::value::turn_to`, `value.rs:2169` (`measured.exactly_zero()`) and `coordinates`, `value.rs:920-926` (`zero(det)`) | "nothing to undo" arm; Gram-singular arm | `decide/is-exact-zero-...` (open) by class; `work/msolve/a-gestures-read-back-divides-by-a-gram-determinant-that-rounds-to-zero.md` (open) for `coordinates` (f64-only caller per its doc) |
| A4 | `mate::solve::box_atan2`, `solve.rs:148-160` | `y.exactly_zero() && x.structure_positive()`; `structure_nonzero(length)`; `point_value()` pair; else `enclosure_hull` of the window | `work/msolve/the-mate-solve-reads-the-platform-atan2.md`, `.../no-row-guards-that-an-f31-renamings-readers-take-only-its-sine-and-cosine.md` (open) mention it; neither schedules an expression read: **mentioned, not scheduled** |
| A5 | `mate::value` slide sign, `value.rs:1489-1493` (`[n.x,n.y,n.z][j].quoted() > 0.0`, `about·d .quoted() > 0.0`) | sign of a slide's value; the comment argues both are `±1` exactly "at every scalar" | no row (read; the argument holds only while `aligned` is exact, i.e. under A1) |

## 5. Kind (5) — a point picked out of an enclosure (kin of `Real::chosen_point`, PR 7835)

No `chosen_point`/`stated_point` call in my scope's production code (swept). Kin:
- `SolveScalar::quoted` — `Interval`: `geom::mid_param(lo, hi)` (`eval/mod.rs:4280-4282`); `Sym`: `self.value().quoted()` (`eval/mod.rs:4359-4361`); `Dual`: value channel (`:4317`). Callers: `mate::value::nearest` (`value.rs:308-315`, "a choice, not a claim": orientation off midpoints), `mate::turn::slides_left_along` (`turn.rs:104-106`) and `across` (`turn.rs:146-153`) (greatest/least component off `quoted().abs()`), A5, and the REPORTED lever in `past_rounding_reach` (`value.rs:343-347`, `LeverRefusal::PastRoundingReach { lever: 2·lever.quoted()/chord }` — a number that leaves in a refusal). Sym in hand at each; box reach yes. Rows: `quoted()` appears in `work/onehome/exact-zero-shortcuts-that-can-drop-a-dual-derivative.md` (open, about Dual derivatives) — **mentioned, not scheduled**; PR 7835's `real-chosen-point-reads-a-point-off-a-value-...` (onehome, open) owns `Real::chosen_point` only, not `SolveScalar::quoted`: **no row** for this kin.
- Parameter-point pickers (a point of the PARAMETER box, then an f64 rebuild — not a value enclosure, listed for completeness): `clearance::witness_point`/`midpoint_of` (`clearance.rs:2008-2030`) → `verify_witness` (`:2057`); `drive::probe_midpoint` (`drive.rs:~2394`, `probe` feature only). `BoxAxis::midpoint` is the door (`analysis.rs:845`).
- `eval/memo.rs:219-227` `ContentBits for Sym` feeds `self.value()` bits AND the expression node id: the key reads both (no hit; noted because it is a value-channel read that keeps the expression).

## 6. Shell refusal numbers (kind 4, reported in an error) — a second funnel

- `verbs::shell::fold_shell_error_at`, `verbs/shell.rs:168-173`, called from `eval/wire.rs:2258` (`verb_refused`) and `verbs/shell.rs:542,588,599`: every numeric field of a `ShellError<T>` is reported as `x.lo()` or `x.hi()` per `BracketEnd`. At the leaf lane `T = Sym<Interval>`: **Sym in hand, value channel's end reported**. Box reach: a shell node in a leaf that refuses. No row (`fold_shell_error`, `BracketEnd`: no hits in `work/`). Same class as the escalation's "reporting margin" (geom-core, outside this section).

## 7. What my patterns could NOT match, and the second pass

Gaps of the first pass (patterns on method names in editor-core):
1. Reads done in OTHER crates on values editor-core hands them: topo's clearance engine (`ClearanceLane::sweep`,
   `Candidate::enclosure` dropping to `Surface<Interval>`), `profile::replay_guided` (`wire.rs:1881-1910` passes
   `T: Bounds` on), geom-brep/topo error folds, geom-core's escalation "reporting margin". Second pass: I followed
   each `T: geom_core::Bounds` bound in editor-core (`wire.rs:348,1162,1881,1916,2020,2057,2088,2223,2290,2393,
   3225,4285,4369,4723,4866,4922,4977`; `checks.rs:1443-1528,1889` `CertifiedBounds`) — none reads `Bounds` itself
   except `verb_refused` → `fold_shell_error_at` (§6); the rest pass `T` to topo/sweep/profile. Those reads belong to
   the sections that sweep those crates; flagged so they are not lost: K1's drop is in `topo/src/clearance.rs:1466-1496`.
2. A projection spelled as a closure (`|v| v.value()`), not a method chain. Second pass grep
   `.value().<read>|map(&project)`: found R2's `eval/mod.rs:3718-3720/3809` and the `SolveScalar for Sym` forwards
   (`eval/mod.rs:4360-4378`); nothing else in production.
3. Numbers that leave through `Debug`/`Display` of a `T` in prose (e.g. `confirms`' `"{d:?}"` in K1's error string,
   `clearance.rs:2210-2218`; refusal prose). Second pass: swept `{x:?}` format captures in `clearance.rs`,
   `mate/`, `measure.rs`, `eval/measure.rs`: every production hit outside K1's message (which prints the
   plain-Interval `reach`, `clearance.rs:2213`) was an `unreachable!` text (`mate/value.rs:1240`) or test code; §5's
   reported lever is a struct field, found by reading, not by this sweep.
   Not exhaustive over every `NodeErrorKind` payload: a refusal payload that stores a `T` and is rendered later
   would not match my patterns (`NodeErrorKind` is scalar-free per `wire.rs:2251-2253`, which is why §6 is a fold;
   the folds I found are §6 only).
4. Tests/benches/demos: test modules excluded by the filter; demos read in `demos/tour/src` only (R6, R7). Python
   demos (`demos/*.py`, `demos/render*.sh`) were swept for `worst_case|leaf_histogram|assertion_at|drive(` — no hit
   outside the vendored `.venv`.
5. Interval reads on fields rather than methods (`.lo`/`.hi` struct fields): every field hit was a PARAMETER axis
   or seed (`range.rs:818-826,1035,1346-1387`, `analysis.rs:814-855`, `stackup.rs:1987`), none a value channel.

## 8. Summary of dispositions

- **Reported ranges (the main job):** one funnel, `eval::leaf::read_leaf` (`eval/mod.rs:3800-3811`), with the
  `Sym<Interval>` in hand and its value channel taken (R1) or the expression dropped by projection (R2,
  `eval/mod.rs:3719`). Consumers R3 `stackup::worst_case`, R4 `report::leaf_histogram`, R5 `drive::assertion_at`
  inherit it; demo R6 `chaintol::certified_pin_boxes` takes the value channel of a whole-box `Sym<Interval>` on its
  own. `ParamBoxVerdict`, the viewer, `pncad-py` and `range.rs` carry or report no value enclosure. **No row.**
- **Outside the read door, Sym in hand:** V1 `refuse_non_finite` (`is_bounded`), the mate `SolveScalar` reads
  (K3, K4, K5, A1-A5, `quoted` kin), §6 shell folds. Rows: A1/A2 partly by
  `decide/is-exact-zero-reads-tags-copies-and-decisions-off-a-number`; the rest no row or mentioned only.
- **Outside the read door, expression dropped before the read:** K1 (clearance upper-bound station pair; drop in
  topo), K2 (clearance bound values; drop at `wire.rs:461`). No row scheduling the expression.
- Expression-off mode: no production caller in this section (test `drive.rs:2853` only); `LeafLane::Numeric` /
  `LeafPrior::Numeric` (`eval/mod.rs:3596-3640`) remain reachable through the public `DriveConfig::symbolic`
  field (`SymbolicDials::off()` is `pub`). No row (as the brief says).

---

# Appendix C

## C. Text — sentences in ratified docs that the decision makes wrong

Sub-sweep C of the reach census. READ ONLY; nothing in the repo changed.
Line numbers are **origin/main** (`boxfinish/reach-census` checkout).
"Read" = I read the surrounding paragraph; "swept" = pattern hit only.

## 0. Method and scope

Corpus (35 files): `docs/DESIGN.md`; `docs/ERROR-DESIGN.md`; every path in
DESIGN.md's companion table (DESIGN.md:2815-2855), which is 33 paths,
including the non-ratified rows (`docs/K-REPORT.md` Reference,
`docs/predicate-dimension-audit.md` Live audit, `work/perf/plan.md`
Merged-and-advisory, CURVO-AUDIT, NAME-CANDIDATES, LONGTERM-IDEAS,
KERNEL-VERBS); all 16 files in `memories/`; all 4 in `docs/prompts/`.

Patterns, case-insensitive, over the whole corpus: `T = Interval`,
`Interval\b`, `at Interval`, `plain interval`, `numeric(al)? channel`,
`value channel`, `numerically`, `numeric path`, `as today`, `numeric lane`,
`interval lane`, `interval replay`, `enclosure`, `op by op`,
`operation by operation`, `symbolic tier`, `identit(y|ies)`,
`decides only`, `Sym<`, `SymbolicDials`, `LeafLane`, `LeafPrior`,
`expression-off`, `tier off`, `Dual<Interval>`, `over (a|the) (leaf|box|parameter box)`,
`leaf box`, `parameter box`, `box run`, `box scalar`, `every member`,
`widen`, `decoration`, `domain clamp`, `straddl`, `hull of`, `selector`,
`expression`. That gave 637 lines on the first pattern set. I **read** every hit in
DESIGN.md, ERROR-DESIGN.md, the editor-core/geom-brep/geom-core/profile/topo
READMEs, DUAL-DESIGN.md, and the memories/prompts hits. K-REPORT (66 hits) and
predicate-dimension-audit (77) were **swept**, with only the box-relevant
paragraphs read.

PR 7852's docs diff (`git diff origin/main...pr7852 -- docs/`, read in full)
touches DESIGN.md (2 hunks), ERROR-DESIGN.md (5 hunks) and
DESIGN-FORK-LOG.md (one log row, out of scope). Those hunks are:
- **D-a** DESIGN.md:58-60 `[pure-model]`: "(intervals, duals)" becomes "(`Sym<Interval>`, an interval with its expression; duals)".
- **D-b** DESIGN.md:447 `[scalars]` Interval-scalar bullet: adds the three roles, and "a value over a parameter box is a `Sym<Interval>`, read through its expression (E12)".
- **E-a** ERROR-DESIGN.md:63-68 E1: "Interval turns out to be the sound integration kernel… each leaf evaluates through the existing Interval `Real`" is reworded, and the interval-alone sentence is added.
- **E-b** ERROR-DESIGN.md:325-326 E6 Leaf protocol: `T = Interval` becomes `T = Sym<Interval>`, plus "no leaf is certified at `Interval` alone".
- **E-c** ERROR-DESIGN.md:331 E6 certified bullet: keeps "Measure enclosures are containment-true over the whole leaf" and adds "Every decision … holds of its margin's real value at every member".
- **E-d** ERROR-DESIGN.md:579-580 E12: "Everything else decides numerically as today." is replaced by the every-read-encloses-the-expression paragraph.
- **E-e** ERROR-DESIGN.md:654-658 E12 Soundness: "the leaf replay's numeric channel is untouched for every non-identity margin" is replaced by intersection-of-enclosures.
- **E-f** ERROR-DESIGN.md:667-668 E12 two-channels bullet: "the tier is asked nothing and the decision stays undecided" becomes "the ladder's remaining rungs are not climbed".
- **E-g** ERROR-DESIGN.md:716-717 E12 rejected affine: "; plain intervals suffice for the real margins" is deleted.

Ratification: every file below except K-REPORT, predicate-dimension-audit and
perf/plan is a *Ratified* row of the companion table, or DESIGN/ERROR-DESIGN
itself. Under CLAUDE.md, a change there that changes what a clause decides
waits for Ev. Each hit below changes what the clause decides, because it moves
the box lane from `Interval` to `Sym<Interval>` or moves a read onto the
expression. So each hit needs Ev's sign-off, which can ride an `[ev]` PR such
as 7852 since the decision is Ev's yes. I checked authorship only for the
lines that matter most (§6). For the rest the ratified status comes from the
companion-table row.

## 1. docs/ERROR-DESIGN.md — NOT changed by PR 7852

| # | line | sentence (short) | what the decision makes wrong | row |
|---|---|---|---|---|
| E1 | 46-47 | §0 term hygiene: "certified = interval (or Dual<Interval>) containment-true" | This is the definition of "certified". It names plain interval and Dual<Interval> as the certified forms. Over a box, certified now means `Sym<Interval>` with every read enclosing the expression, and Dual<Interval> over a box certifies nothing. | no row |
| E2 | 70-73 | E1 bullet: "Interval dependency is sound-but-loose (`x−x` has width but contains truth)" | Not wrong as a fact. The new E1 text (E-a) now says an interval "forgets which quantities move together", so this bullet only needs reconciling with it. Low. | no row |
| E3 | 265-268 | E4 "**Certified tier**: `Dual<Interval>` over a leaf yields derivative *enclosures* … consumed for E7's monotonicity pruning and E5's contribution bounds" | This is a derivative's sign over a box read at Dual<Interval>, which forgets shared parameters. Under the decision a derivative's sign over a box is a read and encloses the derivative's expression. | pr7852 `a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters` schedules only the `MonotoneOracle` **doc comment**. It does not name E4, so this is mentioned, not scheduled. Conflicting row on main: `work/encl/contribution-bounds-via-dual-interval` (open, P2) schedules **building** E5 contribution bounds from Dual<Interval> over a leaf. |
| E4 | 281, 287-290 | E5 `worst_case: certified enclosure of m over the certified leaves`; "the hull of interval evaluations of the Measure node over E6's certified leaves" | **This is the reported-range read.** It names the interval evaluation, op by op, as what is reported. The decision says a measure's range encloses its expression, and the interval only "may settle". The E-c addition does not touch it. | no row. `work/certread/the-box-driver-carries-no-part-resolver` mentions `worst_case`, not scheduled. Matches "the reported-range read (no unit yet)". |
| E5 | 373-374 | E6 "**Terminal sliver** (enclosure wholly inside (ε, Kε)) → refuse, never refine" | It does not say which enclosure. Under the decision it is the read's enclosure, the intersection with the expression's enclosure, not the op-by-op interval. A margin whose op-by-op enclosure lands in the band can be outside the band at its expression, so the "terminal" verdict changes. | no row |
| E6 | 403-407 | E7 mechanism: "inner: geometry-domain subdivision with interval exclusion … run with interval *parameters*: candidate face pairs from a conservative interval BVH" | "Interval parameters" means the parameter box enters the clearance sweep as plain intervals. The geometry cells keep Interval (role 3, chart coordinates), but the parameter half must be `Sym<Interval>`. | no row for the text. Code side is `editor-core/src/clearance.rs` (other sub-sweeps). |
| E7 | 449-452 | E7 "**Duals as pruning only**: over a leaf, a sign-definite `Dual<Interval>` enclosure of ∂d/∂pᵢ makes d monotone in pᵢ" | Same as E3: a derivative's sign over a box taken at Dual<Interval>. | pr7852 Dual-interval row, same caveat: it re-words the oracle's code doc, not this clause. Mentioned, not scheduled. |
| E8 | 461-464 | E8 "**Per leaf, sketch nodes run W2 at T = Interval**: the ratified contraction-from-f64-witness over the leaf's box" | Names plain Interval as the leaf scalar for sketch solves. The Krawczyk box X is the solution's own coordinates (role 3), but the **parameters** enter as plain intervals over the leaf box. | no row |
| E9 | 492, 495-497 | E9: "`worst_case` untouched (value-channel interval evaluation, never linearization)"; "an analysis whose value channel certifies cleanly" | Restates E4/E5: the reported range is the value-channel interval evaluation. | no row (with E4) |
| E10 | 532-534 | E11.1 "Certified intervals remain the ONLY gate" | Loose wording. Over a box the gate is the expression-enclosing read. Low. | no row |
| E11 | 557-560 | E11.6 "leaf-mass × output-enclosure histograms … each certified leaf spreads its mass over its output interval" | The reported range again. It is advisory, so low. | no row |
| E12 | 569-572 | E12 Decision: "The E6 leaf protocol gains a SYMBOLIC tier ahead of the numeric one" | Frames the expression as a tier that only decides `Zero` before a numeric tier decides the rest. E-d changes the next paragraph but leaves this framing. | no row |
| E13 | 612-617 | E12 identity test: "a form exceeding a stated term/degree budget is FROZEN into an atom … the margin falls to the numeric path" | Under the decision a frozen form is still an expression whose enclosure is read (E-d: "where the expression gives none, on the value's"). "Falls to the numeric path" says op by op. | no row |
| E14 | 630-640 | structural question: "A numeric scalar carries no expression … There the general spelling is taken" | Still true at a point. Over a box there is no longer a numeric lane, so "numeric scalar" can only mean a point scalar. Low (scope wording). | no row |
| E15 | 646-653 | "A genuine coincidence at the nominal … is NOT zero in the normal form, **decides numerically, widens with the box**, and is refined toward and priced as the flip it is" | This is "everything else decides numerically" restated for coincidences. Under the decision a coincidence's sign is read on the expression's enclosure, which at least narrows the widening. E-d replaced the general sentence but not this instance. | no row. `a-margin-definite-at-every-member…` (open, pr7852 adds 77 lines) is the read-door unit. It quotes only E12:580. |
| E16 | 662-664 | "A definite numeric sign is the answer, and the tier is asked nothing about it" | Consistent ("may settle a read"). Kept here to show it was checked. | — |
| E17 | 678-683 | K instrument: "the ratio of symbolic to numeric decisions is itself the E12 evidence" | Assumes the expression decides only zeros and everything else is "numeric". Once reads enclose the expression, the split no longer means what it says. | `work/tier/symbolic-tier-census` (open P3) mentions the split, not scheduled |
| E18 | 684-689 | "What opens. With identities discharged, a leaf is bounded only by the real geometry" | Assumes identities are the only loss. Op-by-op widening of real margins was measured as the next ceiling (E20). The sentence becomes true only once reads enclose the expression. | `work/tier/real-margin-dependency-widening` (open, P2) is the finding that refutes this today. It schedules no text. |
| E19 | 707-708 | M10-7 acceptance: "the K population reports the symbolic/numeric split" | Same as E17. | same as E17 |
| E20 | 829-842 | M10-10 bullet: "What bounds that CEILING is … dependency widening of a real margin … its enclosure `[−2.09e-9, 2.00e-4]`" | A dated measurement. It describes op-by-op reads as the standing state. It stays true as history until the read door ships, then goes stale. | `work/tier/real-margin-dependency-widening` (open) |
| E21 | 748-753 | register_equal: "The numeric channel is untouched … the numeric channel runs FIRST at every decide site, so no registration can turn a margin the enclosure proved non-zero into a Zero" | Consistent: the value may settle. Low. It does presuppose a value-first order, which the decision keeps as the cheap rung. | — |
| E22 | 858-863 | Rationale: "the symbolic tier … touches no site, and leaves the numeric channel's soundness argument where it was" | E-e rewrote the soundness argument (intersection of enclosures), so this sentence now contradicts the amended Soundness bullet. | no row |
| E23 | 873-881 | Worked example: "certified worst-case web ∈ [0.487, 0.613] mm" | Fine as an illustration of the reported range. No change needed. | — |

## 2. docs/DESIGN.md — NOT changed by PR 7852

| # | line | sentence (short) | what is wrong | row |
|---|---|---|---|---|
| D1 | 529-538 | `[verdicts]`: "At `T = Interval` an indeterminate predicate aborts the operation … to the **subdivision driver** … which splits the parameter box and re-runs" | Names `T = Interval` as the scalar that drives the parameter box. That is the role the decision removes. D-b adds the roles to `[scalars]` but leaves this bullet. **The most visible miss in DESIGN.md.** | no row |
| D2 | 456-458 | `[scalars]` genericity: "key identity across same-history builds is what lets an interval replay share topology with the f64 build" | "Interval replay" here means the box replay. It is now a `Sym<Interval>` replay. Wording only. | no row |
| D3 | 468-470 | `[scalars]`: "This holds of every scalar that is not `f64`, a `Dual` and a `Sym` as much as an `Interval`: at a `Dual` the box is the neighbourhood…, at a `Sym` the unknowns' whole range" | Lists `Interval` as a lane scalar over the box beside Sym. Low: the rule is still right, but the list implies an Interval box lane. | no row |
| D4 | 505-509, 518-521 | `[verdicts]`: soundness rests on "… [tolerance.residuals] certification and interval replay"; "Interval replay does not rescue it: its enclosure lands in the band" | Same "interval replay" term. The second claim (an ill-posed formula's enclosure lands in the band) is the op-by-op enclosure. At `Sym<Interval>`, reading the expression could rescue a cancellation-shaped ill-posedness. Low to medium. | no row |
| D5 | 537-538 | "The sliver band is *terminal* for the driver: an enclosure wholly inside (ε, Kε) never refines" | Same as E5: which enclosure. | no row |
| D6 | 1995-2002 | `[coincidence.structural]`: "**The symbolic tier decides only whether a Zero is structural**; a margin in the sliver band is not decided by it" | Says it outright: the expression's only use is identities. In context this is the structural-coincidence door, which may be read narrowly as that door's own claim. The general reading conflicts with "every read encloses the expression". | no row |
| D7 | 438-440 | `[scalars]` Interval scalar: "decoration as the poison channel (`decoration < Def ⇒ Indeterminate(Invalid)` — silent domain clamps never decide)" | Right for the Interval scalar at a point. Over a box, validity is a read that encloses the expression, and at Sym the value's decoration is not the last word (a domain check on the op-by-op interval can read Invalid where the expression is in domain at every member). Nothing in DESIGN states the Sym reading of validity. | no row (the read-door row covers signs, and also asks whether Invalid is to be read so) |
| D8 | 2314-2320 | `[failure.taxonomy]` row 1: "a straddling `Enclosure` is generally curable by subdivision, and an `Invalid` margin from a domain clamp may cure as the violating sub-box shrinks" | Assumes the op-by-op enclosure: subdivision is the only cure. Under the decision, reading the expression is a cure that needs no split. Low. | no row |
| D9 | 300-305 | `[simple.conditioned]`: "the `Interval` lane exists for what must account for it" | Names an "Interval lane". Low; the rounding meaning (role 1) is still right. | no row |
| D10 | 1362-1364, 1397-1398 | `[recipe]`: "`if width > 10.0` in user code would silently break interval replay"; "Keeps interval/dual replay trivial" | Terminology only ("interval replay" of the box). Low. | no row |
| D11 | 2438 | GPU table: "Interval lane / subdivision driver \| CPU (rayon)" | Label only. Low. Mirrored in work/perf/plan.md:438 and :57-64. | no row |
| D12 | 700-722 | `[tolerance.measure]`: "A certified measurement … is an enclosure … returns the narrowest enclosure reached" | Does not name interval, so it is compatible. Listed because it is where a sentence "a measure's range encloses its expression over a box" would belong. Today no DESIGN clause says it (D-b says it only for values in general). | no row |
| D13 | 942-944, 2016-2023 | "every scalar with certification rights (`f64`, `Probe`, `Interval` and `Sym`)"; "The analysis lanes, which run over a parameter box, see such a coincidence as the point it is" | Compatible (Interval keeps certification rights at a point). No change needed. | — |

## 3. Companion pages (ratified) — none touched by PR 7852

| # | file:line | sentence (short) | what is wrong | row |
|---|---|---|---|---|
| C1 | docs/DUAL-DESIGN.md:19-29 (DL1) | "its tangent channel … consumed by exactly three uses: E4/E5 sensitivities (`Dual<f64>`), derivative *enclosures* for E7 monotonicity pruning and E5 contribution bounds (`Dual<Interval>`) … E4's certified tier consumes `Dual<Interval>` enclosures for pruning" | Same as E3/E7: Dual<Interval> over a box giving derivative signs. This is DL1's charter of what a Dual is *for*. | pr7852 Dual-interval row does not name DUAL-DESIGN. Mentioned, not scheduled. `work/encl/contribution-bounds-via-dual-interval` conflicts. |
| C2 | docs/DUAL-DESIGN.md:113 | "(and `Dual<Interval>`'s values are a box no `f64` anchor holds)" | Assumes a Dual<Interval> run over a box. Low. | no row |
| C3 | crates/editor-core/README.md:114-117 (W6) | "At the interval lane: the same containment at `Interval`; an indeterminate joins the subdivision driver's posture" | The sketch solver's certification over a leaf at plain `Interval`. Same as E8. | no row |
| C4 | crates/editor-core/README.md:76-78 (W2) | "The interval lane runs the same containment from the f64 witness and contracts; it never solves" | Same. The Krawczyk box X is role 3, but "the interval lane" is the box lane. | no row |
| C5 | crates/editor-core/README.md:248-255 (PP, Sections) | "At `Interval` the loft encloses the family its sections stand for … a box over the section … An arc's weight is no point at `Interval`, so an arc section there refuses typed … rather than standing for the nominal over its box" | Describes the loft's behaviour over a parameter box at plain `Interval`. The box lane is now `Sym<Interval>`, where the value channel is the same, so most of it survives with the scalar renamed. | `work/pcert/loft-builds-at-interval-and-refuses-a-rational-column-at-sym` (open P2) is about the Interval/Sym divergence on this very loft. It relies on the numeric lane (§4). Mentioned, not scheduled. |
| C6 | crates/geom-brep/README.md:1795-1797 (C8) | "all answer before anything is built, which is what lets an **interval replay certify validity over a parameter box**" | Names an interval replay as the certifier over a parameter box. | no row |
| C7 | crates/geom-brep/README.md:132-140 (limb 2) | "At a parameter-family scalar the limb is decided by the scalar like any margin (E12): its symbolic identity is the residual …, and its **numeric channel is the composite's enclosure `[floor, upper]`**; an identity certifies every member" | The two-channel model: the expression proves the identity and the numeric channel decides the rest. If `[floor, upper]` is built as a value (a hull) and read as a sign, it is a read the decision routes through the expression. Whether its expression is kept is a code question for other sub-sweeps. | no row |
| C8 | crates/geom-core/README.md:155-170 (DL5.1) | "At a dual a bracket read returns the base scalar's bracket … drops whatever else the scalar carries, a dual's tangent or `Sym`'s symbols … it is **only compared**: a branch, an index, a flag, the pick of which candidate is built or reported. Neither owes a tangent." | It treats a bracket read that **branches or picks** as legitimate whatever it drops. At `Sym` over a box that is a read of the op-by-op interval outside the Decide door: an arm choice or a reported pick that drops the expression. The clause defers "whether a bracket may decide anything at all" to the `Bounds` scope rule, but its "only compared" arm names branch/pick as fine. | no row (code side: `Bounds::lo/hi` at Sym, other sub-sweeps) |
| C9 | crates/geom-core/README.md:327-345 (EX1) | E12's structural question "whether a value is zero as a function of the document's variables" as the expression's one question | Presents the expression's job as proving zero. Not false, but now incomplete: the expression is also enclosed for every read. Is this section ratified? The S1 row lists the whole page; the other two geom-core rows say "section only". Ambiguous. | no row |
| C10 | crates/geom-core/README.md:668-670 (Float rounding, ratified section) | "**The Interval lane** makes an ill-posed formula loud (its enclosure lands in the band, which is terminal)" | Same as D4. | no row |
| C11 | crates/profile/README.md:311-315 | "**At an exact scalar** (`Interval`, and the symbolic tier over it) the stored arc encloses the arc its construction proved … Re-deciding them could only confirm Zero or escalate on dependency width" | Lists `Interval` with "the symbolic tier over it" as the exact scalars over a box. Plain Interval is no longer a box lane. Low to medium. | no row |
| C12 | crates/topo/README.md:892-899 | "the interval clearance engine's … cell subdivision over a `Body<T>` at any certifying scalar, in interval arithmetic … with the parameter-box outer half above it in `editor-core`" | Compatible as written: the cells are role 3, and the outer half is not named Interval. Listed for the clearance link. | — |
| C13 | crates/editor-core/REFERENCES.md:124-127 (DM1c) | "read off the evaluated body at the lane scalar, so at `Interval` it is an enclosure, which is what a face's plane is at that scalar" | Low: names Interval as the box lane. | no row |
| C14 | crates/editor-core/ASSEMBLY.md:553-555 | "in a box run each [solved pose] is an enclosure over the box" | Compatible. A solved pose is an iterated quantity, so its value is the enclosure (E12 frontier). Low. | — |
| C15 | crates/editor-core/VARIABLES.md:124-130 (VR8) | "a constant in every analysis lane: the box, the dual seeds, the symbolic tier …, Monte Carlo" | Lists "the box" and "the symbolic tier" as separate lanes. Once the box lane is `Sym<Interval>` they are one. Low. | no row |
| C16 | crates/editor-core/src/names/README.md:680 (N5) | "the same verdicts give an identical table at f64 and at Interval (`tests/m4_pr3_names_interval.rs`)" | A CI pin at `Interval`. If it runs over a widened box it is the plain-Interval box mode. Test-scope pointer. | no row |
| C17 | crates/topo/README.md:499 | "the `Dual<Interval>` straddle-hull treatment" (a kink convention) | A convention at the scalar. No box claim. | — |

Non-ratified companion rows (no Ev gate, low):
- `work/perf/plan.md:57-64, 438`: "the M10 interval subdivision driver"; "**The interval lane, honestly.** Interval replay costs several times f64 flops…". The cost model is of plain Interval replay; the lane is now Sym<Interval>. Advisory; no row.
- `docs/K-REPORT.md` (reference): the M10/M10-7 addenda (2416-2660, 3338-3356) report the "driver population" and the "symbolic tier's own column" as a symbolic/numeric split taken at `interval`/`probe,interval`. These are dated measurements; history, not contract. Swept.
- `docs/predicate-dimension-audit.md` (live audit): 1326-1338 ("driver replays a leaf at the point witness and at the box scalar"), 1644 ("every undecided pick at `Interval` would hand the driver an escalation"), 1953-1956 (`f64`, `Interval`, `Dual`, `Probe`: no expression, so the quotient). These say "the box scalar"/`Interval` where the box lane is meant. Wording; no row. Swept, three paragraphs read.

## 4. memories/ and docs/prompts/ — no hits

Read every hit in all 20 files. None states or presupposes any listed claim. Near-misses:
- `memories/local-battery-scope.md:19`: "the touched-crate suites at default ε (their Interval lane rows included — every build compiles them)". A test-battery instruction. It would go stale only if the "Interval lane rows" are the box-mode rows the unit deletes, and then only in name. No change owed.
- `docs/prompts/implementer-discipline.md:25` ("interval" as a CI row subject) and `docs/prompts/reviewer-style-lane.md:130-131` ("certified enclosure" claims need a degrading row) are generic. No change owed.

## 5. Doc comments (the [scalars]-level contract; read)

- `crates/editor-core/src/analysis.rs:415-431` `AxisScalar` trait doc: "at the interval scalar `nominal + [lo, hi]` rounds OUTWARD and therefore encloses the true span". With `:493-499` `impl AxisScalar for Interval`: "The interval scalar carries every axis". The decision (item file, pr7852) makes `Interval::axis` answer `None` for a widened axis, or reachable only from a test door. Both docs change. **Row: none filed.** The pr7852 item file `an-interval-over-a-box-covers…` describes the unit but no row id exists.
- `analysis.rs:436-449` `axis_of` doc: "`f64`, `Probe`, `Interval` and `Dual<T>` bind exactly the value they bound before". And `:501-507` `impl AxisScalar for Sym<T>` doc: "the whole of what makes an identity cancel downstream". The second frames the symbol as being for identities only. No row.
- `crates/editor-core/src/eval/mod.rs:3587-3608` `LeafLane` doc: "`Numeric` — Plain `Interval`, the pre-E12 replay"; "A leaf certified with the symbolic tier on can carry a node a numeric-only replay refuses". And `:3610-3624` `LeafPrior` doc: "A shared memo prior over the nominal box, for the numeric lane". The variants go. No row (item file only).
- `crates/editor-core/src/drive.rs:225-300` `SymbolicDials` doc: "the tier off is the comparison lane, not the shipped one"; "`SymbolicDials::off()` reproduces the numeric-only replay bit for bit"; the measured "tier ON / tier OFF" table; "the numeric lane subdivides to its budget and fails". Also `:417-420` `off()`: "The tier off — the numeric-only replay, bit for bit". And the `DEFAULT_SYM_RETRY` doc, `:378-385`: "moves six decisions out of `numeric`", "decisions taken from the numeric channel". The off-mode text goes, and the "numeric" counting vocabulary needs re-reading. No row.
- `editor_core::clearance::MonotoneOracle` doc ("a sign-definite `Dual<Interval>` enclosure of ∂d/∂pᵢ composed with the leaf's box"). **Row: pr7852 `a-derivatives-sign-over-a-box-would-be-read-at-dual-interval-which-forgets-shared-parameters`** (open, P2, re-words it).

## 6. Rows: what schedules what

- **Changed by PR 7852's diff:** E1-kernel (E-a), Leaf protocol (E-b), "Everything else decides numerically" (E-d), Soundness (E-e), the "tier asked nothing" clause (E-f), "plain intervals suffice" (E-g), `[pure-model]` (D-a), and the `[scalars]` roles (D-b). Nothing else.
- **Scheduled by an open row:** only the `MonotoneOracle` doc comment (pr7852 Dual-interval row).
- **Everything else in §1-§3 and §5 has no row.** The pr7852 item file `an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches.md` (lines 66-107) describes "the unit" that deletes `SymbolicDials::off()`, `LeafLane::Numeric` and `LeafPrior::Numeric` and closes `AxisScalar::axis` for Interval. But it names "the units Ev's answer opens" without filing them, and it schedules no text in ERROR-DESIGN E4/E5/E7/E8/E9/E11, DESIGN `[verdicts]`, DUAL-DESIGN DL1, or the editor-core/geom-brep/geom-core/profile READMEs.
- **Open rows that run against the decision** (they should be re-scoped or closed with the unit):
  - `work/encl/contribution-bounds-via-dual-interval` (open, P2) builds E5 bounds from Dual<Interval> over a leaf.
  - `work/tier/symbolic-tier-costs-95-percent-of-the-m10-3-drive` (open, P1) uses `SymbolicDials::off` as its instrument (line 608).
  - `work/pcert/loft-builds-at-interval-and-refuses-a-rational-column-at-sym` (open, P2): its clearance row asks "on the numeric lane by name (`ClearanceQuery::certified_at(SymbolicDials::off())`)" (line 37-38).
  - `work/tier/real-margin-dependency-widening` (open, P2) is the precursor finding that "plain intervals suffice" was false. It is subsumed by `a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice`, but neither cites the other's closure.
- Authorship check: `git log --all -S` on six key phrases was started (leaf protocol, Certified tier, plain intervals suffice, W6 containment, C8 interval replay, `[verdicts]` T = Interval). It did not finish inside the run's time; see §8. I did not confirm Ev's ratifying commit line by line. Ratified status rests on the companion-table rows (ERROR-DESIGN #110/#1712, DUAL-DESIGN #1146, editor-core W #79, geom-brep #85, profile V1-V8, geom-core Float rounding PR 6329 and DL5 PR 7155).

## 7. What the patterns could not match, and the second pass

Gap 1. **Sentences that presuppose the reported range is the op-by-op value without saying "interval"**: "worst_case", "hull", "certified enclosure of m", "range", "output". Second pass: grepped `hull of`, `worst_case`, `range`, `report` in the corpus. Found E4/E9/E11 (above) and D12. Nothing further in the companions: the props/measure READMEs are not companion rows, and `[tolerance.measure]` does not say interval.

Gap 2. **Arm and selection reads named only by their op**: min, max, abs, select, copysign, floor, period, "which arm", "selector", "hull". Second pass: grepped `select_le|copysign|which arm|selector|hull of|straddl`. The DESIGN `selector` hits are D2 edge selectors (structural/witness, at f64), not value arm choices. geom-brep `straddl`/`hull` hits are chart-coordinate Bernstein hulls (role 3). ERROR-DESIGN:627 ("the certified read at `min` / `max` / `select`") is compatible. Only C8 (DL5.1 "the pick of which candidate is built or reported") presupposes an arm chosen on the dropped-expression bracket.

Gap 3. **Validity / domain reads**: "Invalid", "decoration", "domain clamp", "NaI". Second pass found D7 and D8. No companion page states how validity is read at Sym over a box. That absence is itself a gap: no ratified text says it.

Gap 4. **"The box lane" named by other words**: "lane scalar", "box scalar", "enclosure scalar", "exact scalar", "parameter-family scalar", "box run". Second pass: grepped `lane scalar|box scalar|enclosure scalar|exact scalar|parameter-family|box run|every member`. Most hits are scalar-generic and compatible (geom-brep C6 "at an enclosure scalar … certified to hold for every member" reads through Decide, which the read door covers). The non-generic ones are C11 and the audit's "box scalar" (§3).

Gap 5. **Implicit statements that the expression is "for identities"**: "identity", "theorem", "Zero", "structural", "cancel". Second pass: grepped `decides only|only (proves|decides)|identities only|whole of what makes an identity`. Found D6, E12/E17/E19 and the Sym AxisScalar doc. Every E12 M10-9/M10-10 paragraph (734-856) frames the expression's payoff as identities. That is correct history, but it adds to the impression that the expression is only for zeros. I did not list each.

Not covered at all: crate READMEs that are **not** companion rows (for example `crates/props/README.md`, `crates/editor-core/src/eval/README.md` if present, guide pages under `docs/guide/`), and code doc comments beyond the [scalars]-level ones above. Those are outside C's brief. A sentence such as "a measure's interval over a leaf" in the props README would not be seen here.

## 8. Words

Read: everything in §1-§5 except the K-REPORT and predicate-audit bulk (swept, three paragraphs read). Measured: nothing. The `git log -S` authorship check was started in the background and its result was not used.

---
