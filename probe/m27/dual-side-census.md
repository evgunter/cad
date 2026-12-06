# Census: where a dual's side of a door does LESS than a certifying scalar's

READ-ONLY (no build), origin/main 3328470b0b plus the probe tree; probe lane 3,
2026-12-06. Classes: (i) repeated by a base FINISH on the same body;
(ii) refused typed at a dual; (iii) made at the door only, skipped at a dual
with no refusal. Rows where the dual checks the SAME (on its value channel)
or MORE are listed last so the census is closed.

## How the sites were found

- Pass 1: `grep -rnE '^\s*impl(<…>)? … for (geom_core::|crate::)?(Dual<|Dual64|DualInterval)' crates/*/src`
  (tests excluded): 25 impls — geom-core `dual.rs` (Add/Sub/Mul/Div/Neg, Real,
  TangentTransport, SpanLocate, Decide, Bounds); geom-brep `lib.rs` (a Sealed),
  `within_band.rs` (ScalarLanes, macro `the_base!`), `curve_face/store.rs`
  (Sealed, StoresCrossing); topo `props.rs` (AtRestPolicy); editor-core
  `analysis.rs` (AxisScalar, SeedScalar), `checks/at_rest.rs` (LocalizeLane),
  `eval/memo.rs` (ContentBits), `eval/mod.rs` (Sealed, ProfileLane,
  SolveScalar, BoundToRecord, AnyEvaluate), `stackup.rs` (ValueBits).
- What pass 1 cannot match: blanket impls over a bound a dual meets
  (`impl<T: Real> … for T`); a dual's behaviour that is an `Option` lane
  answering `None` and decided at the CALL site; branches on a scalar's
  consts (`WITNESS`, `NAME`, `TAKE_FINISHES`), `TypeId`/`type_name`,
  `same_value`; `NoLane` impls of lane traits (`impl … for NoLane`).
- Pass 2, shaped at that gap: every non-test call of each `AtRestPolicy` lane
  accessor (`offset_fit_lane fitted_lane spline_foot spline_chart_meetings
  nurbs_lane section_lane ssi_lane shell_door quad_lane region_lane
  clearance_lane census_at_rest flush_at_rest`; 44 sites outside tests,
  each read at its `None` arm), and
  `grep TAKE_FINISHES|::NAME ==|TypeId::of|type_name::<T|WITNESS ==|_lane().is_(some|none)()|same_value(`
  in `crates/*/src`. `WITNESS` branches take the same arm at a dual as at its
  base (`Dual::WITNESS = T::WITNESS`, dual.rs:467); `same_value` is `false`
  at a dual, so a dual RE-DERIVES where f64 reads a certificate (more, not
  less); no `TypeId`/`type_name` branch on the scalar exists outside the
  probe; one `clearance_lane().is_some()` branch (eval/mod.rs:5264, below).

## Rows where the dual's side does less

| # | Site | Certifying side finds | Dual side does | Base finish repeats? | Class |
|---|------|-----------------------|----------------|----------------------|-------|
| 1 | `StoresCrossing` (geom-brep curve_face/store.rs:287; base side `decide_admit` via `admit_stored` certify.rs, `admit_in_box` spline_face.rs) | admission of the proposed crossing: residual ON within the band's zero, and its `Reach` (bound a reader later uses to decide where the crossing stands) | keeps the candidate's bits, tangent by DL5.2 `dt/dp = −(∂F/∂p)/F′`, the base build's reach `restated`; NO check | no tier-3 check re-admits a stored crossing parameter (check 2 re-certifies the edge's carrier and ends; it does not re-run the admission's residual/reach) | **(iii)** |
| 2 | `AtRestPolicy::attach_edge` / `reattach_edge` (topo props.rs; f64 `policy_lane::certifying_attach/_reattach` → `EdgeCurve::certify_carrying`/`recertify_stated`; dual `minting_*`) | edge certificate (`Certificate { samples, max_residual }`), locus certificate, the checks the sampling makes | mints: checks 1 and 2 of `EdgeCurve::mint` and the canonical description; `certificate: Uncertified` | yes: tier 3 check 2 (each edge re-certified through `reattach_edge`) | (i) |
| 3 | `Real::certified` (dual.rs:497: runs nothing); its one non-forwarding caller `row_at_rest` (topo pcurves/tier3.rs) | the certify half's record (pcurve row certificate at rest) | `Uncertified` | yes: it IS the finish's pcurve pass (check 8) | (i) |
| 4 | `fitted_lane() = None` → `pcurves/mint.rs:1291` `derive_general_image` refuses `FittedLaneUnsupported`, then `not_owed` (mint.rs:1966) turns that refusal into "no row owed" | a fitted pcurve row + its certificate | stores NO row for that face, no refusal | yes: the finish's completion writes pcurve rows (`finish::complete_in_place`) and check 8 reads them | (i) |
| 5 | `fitted_lane()` in `derive_chart_foot` (mint.rs:1312), `carry_rows` `restated` (1937), `split_cache` `certify_stated_image` (site.rs:211), `fitted_door` (2073) | chart foot by Newton on the fitted lane; a row restated/certified through it | `Ok(None)`: the caller keeps its previous typed refusal (doc at 1301); the other three take `None` into geom-brep (`door_checks(…, fitted, None)`) — NOT TRACED to their `None` arm | 1312: n/a (refusal stands); others: check 8 | (ii) for 1312; others unread |
| 6 | `region_lane() = None` in record carries: `boolean/ops.rs:4885` `carried` → `records::landings`, `splitting/mod.rs:1414`, `shell.rs:2443`, `sweep blend/surgery.rs:1047` | the census's record confirm reads each carried pair's interiors through the region lane | a pair no lane reads is HELD on its citation (`census/confirm_only.rs` "no lane": the body's bar is tier 3), unconfirmed, no refusal | yes: the finish's gate confirms every record it is handed (`[topology.tiers]`, confirm_only) | (i) |
| 7 | `quad_lane() = None` in the piece sort: `splitting/mod.rs:1387` → `pieces::sort_into_pieces(…, quad, …)` | each shell's role by the certified volume sign | a shell whose role stays undecided "moves nothing" (pieces.rs module doc), no refusal | yes: check 10 refuses it (`ShellRoleUndecided`) "at the at-rest gate the caller runs next" | (i) |
| 8 | `census_at_rest` / `flush_at_rest` (dual: empty), callers `product.rs:1662` `gather_into`, step-import `gate3_findings` (f64 only) | the at-rest census: touches between arrivals recorded, unbacked meetings found | no census, rows and findings empty | yes where the gather finishes the assembled body (`validate_assembled` runs the census); the product gather's own at-rest REPORT is the f64 evaluation's | (i) |
| 9 | `LocalizeLane` (editor-core checks/at_rest.rs:1506: default impl at a dual) | interference localized (which region overlaps) | reported `Overlap::Unlocalized(Lane)`; a report detail, gates nothing | not a finish check | (iii) — report only, gates nothing |
| 10 | `finish` / `finish_assembled` / `leaf` (Replay, tier 2) | tier 3 entire, the volume sign, Tier3Facts | tier 2 | yes: it is the base finish | (i) |
| 11 | `shell_door() = None` (editor-core wire.rs:2431) | the hollowing verb, certified | `ShellLaneUnsupported` | — | (ii) |
| 12 | `clearance_lane() = None` (wire.rs:3052; eval/mod.rs:5264 skips the nominal run) | a certified clearance | the node's value is `ClearanceReport::refused(NeedsCertifyingLane)` | — | (ii) |
| 13 | `offset_fit_lane() = None` (replace_face.rs:2526 `mint_offset`; 1858/2250) | the offset fit and its certificate | `ApproxLaneUnsupported` (and the shell door refuses first) | — | (ii) |
| 14 | `spline_chart_meetings() = None` (boolean/reduce.rs:4271) | meetings on a spline chart | `unbuilt()` refusal | — | (ii) |
| 15 | `nurbs_lane() = None`: contact_verify.rs:482 (`NotCertifiable(NoLane)`), vtxfac.rs:890 (`PierceLeverUnread`), vtxfac.rs:822 and pcurves/mint.rs:494 `seam_reading` (pass `None` into geom-brep, NOT TRACED) | certified tangency/pierce/seam readings on NURBS | typed refusal at 482/890; 822/494 unread | — | (ii); two unread |
| 16 | `ssi_lane() = None`: ops/interior_cuts.rs:176 (`CarryError::Refused(NoLane)` → `Ok(None)`: no cut-in, "the pair's refusal then stands"), ops.rs:2325 `certify_section_pair(…, None, …)` NOT TRACED | marched sections | interior cut: the boolean's pair refusal stands; 2325 unread | — | (ii); one unread |
| 17 | `quad_lane() = None`: solid_contain.rs:4862/4950/4968 (closed form only; `VolumeUncertified` stands), loop_winding.rs:459 (`Uncertified`), shell.rs:1671 (behind the shell door) | volume / winding by quadrature | typed refusal | — | (ii) |
| 18 | `spline_foot()`, `section_lane()` = None (replace_face.rs 1896–2419) | spline feet, section charts for the offset | reached only behind the shell door / offset mint, which refuse first at a dual | — | (ii) by the earlier refusal |
| 19 | `Admits = Unadmitted` (dual.rs:505) | variants that hold an admitted proposal | such a variant has no value at a dual: by type, no row of that kind exists in a dual body | the base build's rows; a lift/copy-out would carry none | (ii) by type |

## Rows where the dual checks the same, or more (closing the census)

- Same, on the value channel: `Decide for Dual` (decides `self.value`), `Bounds`
  (value's), `SpanLocate` (value), `ScalarLanes::within_band` (the base's
  method on the value part, within_band.rs:384), `SolveScalar` (value's
  `quoted`/`upper`/`exactly_zero`, eval/mod.rs:4307), `ProfileLane` (the
  guided pass consumes and RE-VERIFIES every first-pass decision, refusing
  `ProfileLaneReplay` where it cannot), `WITNESS` branches.
- More: `BoundToRecord` (`evaluate_recorded` refuses every node the record
  refused, `RecordRefused`/`RecordMispaired`); `same_value = false` (a dual
  re-derives what f64 reads off a certificate's support); `ValueBits`
  (stackup's measured-value drift check).
- No check at all at either scalar: Add/Sub/Mul/Div/Neg, TangentTransport,
  AxisScalar, SeedScalar, ContentBits, AnyEvaluate, the Sealed impls;
  `from_computed` (a dual's tangent is zero there — arithmetic, not a check).

## (iii) rows and what the base side needs on the value channel

1. **StoresCrossing (row 1).** The base side's `decide_admit` needs: the
   candidate (an `f64`: a searched meeting is a `Proposal` that holds no `T`,
   curve_face/store.rs doc), the residual closure (the carrier and the
   surface at the base scalar), the band, and the searched door's `Along`
   reach. The carrier and surface at the base: `Real::view` maps `Curve3` and
   `Surface` through `Tangentless(|d| d.value)` (dual.rs:486; geom places.rs
   families). So the door holds today what the base side needs on the value
   channel. Not checked: whether every residual closure a caller hands is
   written generically enough to run at `T::Value` (they are `T`-generic in
   `store.rs`'s callers; not enumerated).
2. **LocalizeLane (row 9).** Report detail only; gates nothing. The base
   side is f64's `localize` over a `Product<f64>`; a dual product holds
   `Product<Dual>`, and no value view maps a `Product`.

## 4. Readers acting on a value the base would have refused

- In record-bound runs, none can act across a node: a base refusal fails
  the record's node, and `evaluate_recorded` refuses that node before it runs
  (`RecordBinding`, eval/mod.rs ~4936). M23a measured no dual body that the
  record lacked (`M23A_DUAL_NOBODY` only on test-planted refusals).
- Inside one node, a dual door proceeds after a skipped check where the base
  node would have refused LATER in the same node. Row 1: an unadmitted
  crossing parameter is used to split an edge. Row 7: a sort leaves an
  undecided shell. Row 6: a carried record is held unconfirmed. The dual
  node's value is still discarded or refused only if the RECORD refused that
  node, which it did (the base refused). By reading, no such dual value
  reaches a later node.
- Outside the record path (direct dual calls, tests only): measured in M23b.
  - `hollow_island`'s split reads a body f64 refuses (`SolidOuterShells`),
    reaching the piece sort's `Crossing`/`Overlapping` arms.
  - `cert_m2r1_passes::m2r1_passes_dual64` measures 7 inside-out bodies
    through `mass_properties_structural`.

## What I did not read

- The `None` arms inside geom-brep for rows 5 (three sites), 15 (vtxfac:822,
  seam_reading:494) and 16 (`certify_section_pair`, ops.rs:2325). These are
  marked "NOT TRACED".
- The macro bodies other than `the_base!`.
- Blanket impls over a bound a dual meets, beyond the lane traits'
  `impl … for NoLane` (offset_fit_lane.rs:308 seen).
- Anything in demos/tools (they reach a dual only through `evaluate_recorded`).
- Whether any tier-3 check re-runs a crossing's admission (row 1). I found
  none in check 2's description in `validate.rs`; not proved absent.
