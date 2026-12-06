probe-3, the dual-side census (READ-ONLY, no build). Full table: probe/m27/dual-side-census.md @ fd387255b8.

WHERE I LOOKED.
 - Pass 1: `grep -rnE '^\s*impl(<…>)? … for (geom_core::|crate::)?(Dual<|Dual64|DualInterval)' crates/*/src`, tests excluded. 25 impls:
   · geom-core dual.rs: ops, Real, TangentTransport, SpanLocate, Decide, Bounds;
   · geom-brep: a Sealed (lib.rs), ScalarLanes (macro `the_base!`, within_band.rs:384), StoresCrossing (curve_face/store.rs:287);
   · topo: AtRestPolicy (props.rs);
   · editor-core: AxisScalar, SeedScalar, LocalizeLane, ContentBits, ProfileLane, SolveScalar, BoundToRecord, AnyEvaluate, ValueBits.
 - What pass 1 cannot match: blanket impls over a bound a dual meets; an `Option` lane answering `None`, which is decided at each CALL site; branches on `WITNESS`/`NAME`/`TAKE_FINISHES`/`TypeId`/`same_value`; `impl … for NoLane`.
 - Pass 2, shaped at that gap:
   · every non-test call of each AtRestPolicy lane accessor (44 sites), each read at its `None` arm;
   · a grep for the const/TypeId/`is_some()` branches. `WITNESS` takes the same arm at a dual as at its base. `same_value` is false at a dual, so the dual RE-derives (more). No TypeId/type_name branch exists. One `clearance_lane().is_some()` branch.

THE TABLE (certifying side finds → dual does → base finish repeats? → class).
 1. StoresCrossing (store.rs:287; base `decide_admit` via `admit_stored`, `admit_in_box`) → the crossing's admission, residual ON in band + its Reach → keeps the candidate's bits, DL5.2 tangent, the base reach restated; NO check → no tier-3 check re-admits a stored crossing that I found (check 2 re-certifies carrier and ends, not the residual/reach) → (iii).
 2. attach_edge / reattach_edge (certifying_attach → `certify_carrying`; dual `minting_*`) → edge Certificate {samples, max_residual}, locus → mint checks 1–2 + canonical description, `Uncertified` → check 2 → (i).
 3. `Real::certified` (dual runs nothing); caller `row_at_rest` → pcurve row certificate at rest → nothing → it IS check 8 → (i).
 4. fitted_lane None → `derive_general_image` refuses `FittedLaneUnsupported`, and `not_owed` (pcurves/mint.rs:1966) makes it "no row owed" → fitted row + certificate → stores NO row, no refusal → completion (`complete_in_place`) + check 8 → (i).
 5. fitted_lane None elsewhere: `derive_chart_foot` → Ok(None), so the caller's earlier typed refusal stands → (ii). `carry_rows` restated (1937), `split_cache` (site.rs:211), `fitted_door` (2073) pass None into geom-brep → NOT TRACED.
 6. region_lane None in record carries (ops.rs:4885 → records::landings; split :1414; shell :2443; blend surgery :1047) → census confirm of each carried pair → the pair is HELD on its citation, unconfirmed (confirm_only.rs "no lane"; bar tier 3) → the finish gate confirms every handed record → (i).
 7. quad_lane None in the piece sort (splitting :1387 → `sort_into_pieces`) → shell roles by certified sign → an undecided shell "moves nothing" (pieces.rs doc), no refusal → check 10 `ShellRoleUndecided` → (i).
 8. census_at_rest / flush_at_rest (empty at a dual; product.rs:1662 gather) → at-rest census rows/findings → none → `validate_assembled` runs the census where the gather finishes; the product's at-rest REPORT is the f64 evaluation's → (i).
 9. LocalizeLane (default at a dual) → interference localized → `Overlap::Unlocalized(Lane)`; a report detail that gates nothing → (iii), report only.
 10. finish / finish_assembled / leaf → tier 3, sign, facts → tier 2 → is the base finish → (i).
 11–19, (ii), refused typed at a dual:
   · shell_door → `ShellLaneUnsupported` (wire.rs:2431);
   · clearance_lane → `ClearanceReport::refused(NeedsCertifyingLane)` (wire.rs:3052);
   · offset_fit_lane → `ApproxLaneUnsupported` (replace_face.rs:2526);
   · spline_chart_meetings → `unbuilt()` (reduce.rs:4271);
   · nurbs_lane → `NotCertifiable(NoLane)` (contact_verify:482), `PierceLeverUnread` (vtxfac:890); vtxfac:822 and seam_reading mint.rs:494 NOT TRACED;
   · ssi_lane → interior_cuts.rs:176: `NoLane` → no cut-in, "the pair's refusal then stands"; `certify_section_pair` ops.rs:2325 NOT TRACED;
   · quad_lane → solid_contain (`VolumeUncertified` stands), loop_winding (`Uncertified`);
   · spline_foot, section_lane → behind the shell door / offset mint, which refuse first;
   · `Admits = Unadmitted` → by type a dual body has no admitted-proposal row.
 SAME or MORE (closing the census):
 - same, on the value channel: Decide, Bounds, SpanLocate, ScalarLanes (the base's method on the value part), SolveScalar, ProfileLane (the guided pass re-verifies every first-pass decision, else `ProfileLaneReplay`);
 - more: BoundToRecord, `same_value = false`, ValueBits drift;
 - no check either side: ops, TangentTransport, Axis/SeedScalar, ContentBits, AnyEvaluate, Sealed; `from_computed` (zero tangent: arithmetic, not a check).

(iii) IS SHORT: 1 (StoresCrossing) and 9 (LocalizeLane, report only).
 - Does the door hold what the base side needs on the value channel today? For 1, yes. The candidate is an f64 (a `Proposal` holds no T). The residual needs carrier and surface at the base, and `Real::view` maps `Curve3`/`Surface` via `Tangentless(|d| d.value)` (dual.rs:486). The band and the searched `Along` reach are in hand. Not checked: that every caller's residual closure runs at `T::Value` (they are T-generic; not enumerated).
 - For 9: no value view maps a `Product`; it gates nothing.

4. READERS ON A REFUSED VALUE.
 - In record-bound runs, none across a node. A base refusal fails the record's node, and `evaluate_recorded` refuses that node before it runs. M23a saw a dual body missing from the record only on test-planted refusals.
 - Inside one node, a dual door proceeds past a skipped check (row 1's unadmitted crossing used to split an edge, row 7's undecided shell, row 6's held record) where the base refused later in that same node. That node is refused by the record, so nothing reaches a later node (read).
 - Outside the record path (tests only, measured in M23b): `hollow_island`'s split on a body f64 refuses `SolidOuterShells` (the piece sort's Crossing/Overlapping arms); `m2r1_passes_dual64`'s `mass_properties_structural` on 7 inside-out bodies.

NOT READ:
 - the geom-brep `None` arms marked NOT TRACED (rows 5 ×3, 15 ×2, 16 ×1);
 - macro bodies other than `the_base!`;
 - blanket impls beyond the lanes' `impl … for NoLane`;
 - a full proof that no tier-3 check re-admits a crossing (row 1).
Nothing running; nothing else pending on this lane.
