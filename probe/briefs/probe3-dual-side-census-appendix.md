probe-3, census appendix (READ-ONLY). probe/m27/dual-side-census.md @ 5d1cf09e0a, section "Appendix".

1. THE SIX NOT TRACED ARMS. All classed; no new (iii).
 - carry_rows `restated(None)` → pcurve_cache.rs:5487 → `certify_stated_image`/`door_checks`/`recertify`. A Fitted/General image with no lane hits `fitted_refusal_without_lane` (6006/6131 → 9443) and refuses `FittedLaneUnsupported`, or the defect found first. (ii). It is reached only with a row a certifying door stated, since a dual stores none.
 - `split_cache` → the same refusal → `EulerOpError::PcurveSplit` (split.rs:345). (ii).
 - `fitted_door` → `not_owed`, no row stored. (i): completion + check 8.
 - vtxfac:822 `spline_pierce_normal(None)` → `ok_or(NoLane)` → `PierceLeverUnread`. (ii).
 - `seam_reading` → `classify_seam(None)` → `chart_curvature_arm(None)`, which is poison and escalates the levered reading (curvature_arm.rs:131). (ii).
 - `certify_section_pair` via `classify_known(ssi=None)` → `carry(None)` → `Section::NoLane` (section_cert.rs:1779) → `Err(Refusal::NoLane)` (1861), the pair's verdict. (ii). Its consumer past ops.rs:2360 was not traced.

2. ROW 1'S CALLERS. One entry, `Place::stored` (store.rs:234) → `T::store(found, span, surface, band)`.
 - The residual is NOT a caller closure: the door builds it from what it holds. That is `Proposal<T>` {t, bracket, point, door, rect, along}, `Along<T>` {arc, lever, over}, `Span<T>` {&Curve3, ends, ended, InfSpeed, SupSpeed}, and `Surface<T>`.
 - `Curve3`, `Surface` and `SupSpeed` have value views today (the dual side already calls `surface.value_view()`, `carrier.value_view()`). `Proposal`, `Along`, `Span` and `InfSpeed` have none, but are plain T fields, so a value map is derivable. Nothing held lacks one by type.
 - splitting/classify.rs:443 `stored_crossing` (a split parameter → a vertex on the section edge): residual and reach at T::Value, yes, given that map.
 - boolean/reduce.rs:6029 `span_verdict` (a placed crossing, read through the face's trim with its reach): yes, same.
 - boolean/trace.rs:248 `meetings` → `ray_crossings(_to)`/`circle_crossings_to` → editor-core trace.rs `ray_to`/`arc_to` → `resolve_chain`, from a PROFILE program's traced step (the crossing becomes a profile length): yes, same. Read, not traced step by step: the profile's first pass resolves every program at f64 inside every evaluation (`ProfileLane`), so the admission is already made at f64 on the value channel before the lane pass's `Dual::store`.

3. TIER 3 ON A STORED CROSSING, as a list.
 - Check 2 (validate.rs:7855) re-certifies each edge INCIDENT to the crossing vertex through `reattach_edge` → certify.rs `run_checks` (5556), re-deriving:
   · endpoint pinning (`carrier_endpoint_start/_end`, 5577/5585): the vertex on the carrier at its parameter;
   · carrier-on-surface for both faces (`carrier_on_surface_1/_2`, 5636/5644), sampled INCLUDING the end samples (~5620).
   So where the crossing became a vertex with an edge on the crossed surface (split section edge, boolean cut edge), "ON the surface within band" IS re-derived, as two composed band reads, not the admission's residual F(t) in the band's zero.
 - NOT re-derived anywhere I found: the admission's REACH (`Bounded`), which readers use to decide where the crossing stands against a trim. Checks 4–6 and 9 read the resulting topology, not the reach.
 - The trace path: no body edge is incident, so no tier-3 check reads it (the f64 first pass makes the admission, §2).
 - So row 1 moves to (i) for the residual in the split/boolean callers. It stays (iii) for the reach, and for the trace path, where the f64 first pass makes the admission.

4. ONE-BUILD STATE.
 - Row 6 (record held unconfirmed): the base gate confirms every handed record. True: the node completes with the same body f64 makes. False: the node ends REFUSED; nothing is read. Never a different body.
 - Row 7 (undecided shell "moves nothing"): the f64 build's sort (quad lane) would have moved the shell to its own solid. The copied-out base still holds it unsorted, and the base gate refuses (`SolidOuterShells` once check 10 decides the role, or `ShellRoleUndecided`). So the node ends REFUSED where plain f64 completes: lost availability, not a wrong body. Read; no corpus body reached an undecided role (M23a).

Looked: geom-brep pcurve_cache.rs, dihedral.rs, curvature_arm.rs, curve_face/{store,cross}.rs, curve_pair/span.rs, certify.rs `run_checks`; topo pcurves/{mint,site}.rs, split.rs, face_normal.rs, boolean/{section_cert,ops,reduce,vtxfac,trace}.rs, validate.rs check 2; editor-core trace.rs, program.rs.
Not read:
 - a refused section verdict's consumer past ops.rs:2360;
 - every `resolve_chain` step running in the f64 first pass (from `ProfileLane`'s doc);
 - whether `carrier_on_surface`'s schedule hits the exact end parameter at every arm (one comment read).
Nothing running.
