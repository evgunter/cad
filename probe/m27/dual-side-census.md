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

## Appendix (2026-12-06, second read): the NOT TRACED arms, row 1's callers, what tier 3 re-reads, rows 6–7 in the one-build state

READ-ONLY, same tree.

### 1. The six NOT TRACED `None` arms

| Site | Followed to | Dual side | Class |
|---|---|---|---|
| row 5, `carry_rows` `restated(…, fitted=None)` (topo pcurves/mint.rs:1937; called only for a face `not_owed`, mint.rs:1893) | geom-brep pcurve_cache.rs:5487 `restated` → `certify_stated_image` / `door_checks(…, None, None)` / `recertify` → for a `Fitted`/`General` image, `None => Err(fitted_refusal_without_lane(…))` (6006, 6131) → `FittedLaneUnsupported`, or the defect `fitted_defects` finds first (9443) | typed refusal → `PcurveMintError::Certify` | (ii). A dual stores no fitted row to restate (row 4), so it is reached only with a row a certifying door stated |
| row 5, `split_cache` (pcurves/site.rs:211) | same `certify_stated_image(…, None)` → `FittedLaneUnsupported` → `SplitRowError` → `EulerOpError::PcurveSplit` (topo split.rs:345) | the edge split refuses | (ii) |
| row 5, `fitted_door` (mint.rs:2073, minting pass) | its `FittedLaneUnsupported` → `not_owed` → no row stored | as row 4 | (i): completion and check 8 |
| row 15, vtxfac.rs:822 `spline_pierce_normal(None, …)` (topo face_normal.rs:774) | `lane.ok_or(PierceNormalRefusal::NoLane)?` → vtxfac maps it to `BooleanError::PierceLeverUnread` | typed refusal | (ii) |
| row 15, `seam_reading` (mint.rs:494) → geom-brep dihedral.rs:938 `classify_seam(…, None)` → `seam_face_reading` | `chart_curvature_arm(None, …)` (curvature_arm.rs:131) is poison "where the scalar has no lane … which a reading levered at it escalates" | the seam reading on a spline face escalates (typed) | (ii) |
| row 16, `certify_section_pair` via `classify_known(…, ssi_lane=None)` (topo boolean/section_cert.rs:772) | `s.carry(None, band)` → `CarryRefusal::NoLane` → `of_carried` → `Section::NoLane` (1779) → `certify_section_pair` returns `Err(Refusal::NoLane(scalar))` (1861), carried as the pair's verdict (ops.rs:2331) | the pair's certificate refuses `NoLane` | (ii). The consumer of a refused pair verdict was not traced past ops.rs:2360 |

No new (iii).

### 2. Row 1's callers (`StoresCrossing::store`; single entry `Place::stored`, geom-brep curve_face/store.rs:234)

- **The residual is not a caller closure.** `store(found, span, surface, band)` builds it inside the door: `admit_stored` at a certifying scalar, `implicit_residual`/`implicit_gradient` at a dual (store.rs:287ff, which already reads `surface.value_view()` and `carrier.value_view()`).
- **What the door holds:**
  - `Proposal<T>` {t, bracket, point, door, rect, along: Option<Along<T>>} (cross.rs:285);
  - `Along<T>` {arc, lever, over} (cross.rs:121);
  - `Span<'_, T>` {carrier: &Curve3<T>, ends, ended, lo: InfSpeed<T>, hi: SupSpeed<T>} (curve_pair/span.rs:145);
  - `Surface<T>`.
- **Value views:** `Curve3`, `Surface` and `SupSpeed` have one. `Proposal`, `Along`, `Span` and `InfSpeed` have none today. They are plain T fields, so a value map is derivable (`Proposal::candidate` already reads `t.without_tangent()`). Nothing the door holds lacks a value view BY TYPE.

Callers (non-test), one line each:

| Caller | What the stored crossing becomes | Residual + reach at `T::Value` from what the door holds |
|---|---|---|
| topo splitting/classify.rs:443 `stored_crossing` (split's edge × plane) | a split parameter, then a body vertex on a section edge | yes, given the Proposal/Span/Along value map |
| topo boolean/reduce.rs:6029 `span_verdict` (boolean, edge span × face) | a crossing placed and split, read through the face's trim with its reach | yes, same |
| topo boolean/trace.rs:248 `meetings` → `ray_crossings(_to)`, `circle_crossings_to` → editor-core trace.rs:653 `ray_to` / :677 `arc_to` → `resolve_chain` (trace.rs:400), from program.rs (a profile program's traced step) | a length along a pen's heading inside a PROFILE program, so a profile number later bodies store | yes, same. And (read, not traced step by step) the profile's first pass resolves every program at `f64` inside every evaluation (`ProfileLane`, eval/mod.rs ~4100), so the admission is ALREADY made at `f64` on the value channel before the lane pass reaches `Dual::store` |

### 3. Which tier-3 checks read a stored crossing, and what each re-derives

- **Check 2** (topo validate.rs:7855; every edge re-certified through `AtRestPolicy::reattach_edge` with its start and end points → geom-brep certify.rs `run_checks`, 5556). For each edge INCIDENT to the crossing vertex it re-derives:
  - endpoint pinning (`carrier_endpoint_start`/`_end`, certify.rs:5577/5585: the vertex on the edge's carrier at its parameter);
  - the carrier on both its faces' surfaces, sampled including the end samples (`carrier_on_surface_1`/`_2`, 5636/5644, the sampling loop at ~5620 "that arm's end samples").
  So where the crossing became a vertex with an edge on the crossed surface (the split's section edge, the boolean's cut edge), the fact "the crossing point is ON the surface within band" IS re-derived at rest. It is re-derived as a composition of two band reads (pinning, then the sampled residual), not the admission's own residual `F(t)` in the band's zero.
- **Not re-derived by any tier-3 check I found:** the admission's REACH (`Bounded`: how far another candidate it would admit lies), which readers use to decide where the crossing stands against a trim. Its consequence, the trimmed topology, is what checks 4–6 and 9 (wedges, planar containment, loop winding, ring nesting/regions) read, without the reach.
- **Neither, for the trace path:** the crossing becomes a profile length. No body edge is incident to it, so no tier-3 check reads it. Covered instead by the f64 first pass (§2).
- So row 1 moves to (i) for the residual in the split/boolean callers. It stays (iii) for the reach, which tier 3 never re-derives, and for the trace path, where the f64 first pass makes the admission.

### 4. Rows 6 and 7 in the one-build state (no record; the finish copies the base out and gates it at f64)

- **Row 6** (a carried record held unconfirmed because a dual has no region lane). The base gate confirms every handed record. A true record is confirmed and the node completes with the same body the f64 build would have made. A false one makes the gate refuse, and the node ends REFUSED; nothing is read from it. Not a different body.
- **Row 7** (a shell whose role a dual's piece sort cannot decide "moves nothing"). The f64 build's sort, holding the quadrature lane, would have decided the role and moved the shell into its own solid. The dual build's copied-out base still holds it unsorted. The base gate at f64 decides the role (check 10 via its lane), then refuses the solid holding two outer shells (`SolidOuterShells`) or the undecided role (`ShellRoleUndecided`). So the node ends REFUSED where the plain f64 build completes: lost availability, not a wrong body (read; not measured: no corpus body reached an undecided role, M23a).

### Where I looked / did not read

- Looked: geom-brep pcurve_cache.rs (`restated`, `door_checks`, `fitted_refusal_without_lane`), dihedral.rs and curvature_arm.rs, curve_face/store.rs, cross.rs, curve_pair/span.rs, certify.rs `run_checks`; topo pcurves/{mint,site}.rs, split.rs, face_normal.rs, boolean/{section_cert,ops,reduce,vtxfac,trace}.rs, validate.rs check 2; editor-core trace.rs and program.rs.
- Did not read:
  - the consumer of a refused section verdict past ops.rs:2360;
  - whether every `resolve_chain` trace step runs in the f64 first pass (read from `ProfileLane`'s doc, not traced step by step);
  - whether the sampled schedule of `carrier_on_surface` always includes the exact end parameter at every arm (one comment read, at ~5620).
