probe-3 M27 REPORT, remainder of the signed list (items 2, 3, 6, 7; the Q1 remainder). Items 1, 4, 5 went in the interim. Branch @ 4147f83848; probe/m27/q6c-summary.txt, q6d-sites.tsv.gz. Nothing running.

2. NUMBERS ENTERING FROM OUTSIDE THE GENERIC SCALAR.
 MEASURED: counters at Probe over the 124 dual-corpus runs. `Real::from_computed`: 82,691 calls in 103 runs, attributed by call site (#[track_caller]). `geom_core::solved::decide_admit` (the stored-solved-value door): 0 calls; no crossing is admitted anywhere in this corpus. Stored numbers in node values: 316,574.
 Sites (calls; runs; what the number is, READ from the site):
 - geom-brep pcurve_cache/projected.rs:3006/3009/3016 (`window_of` area, knot-span hull bounds ρlo/ρhi/f_sup): 77,850 (94%); 94 runs. Lever/bound readings that decide a projected row's certificate. Not a stored body number.
 - geom surfaces/projection.rs:170/175/237 `project_seed`: 1,480. A place for the seed search (the place step). Not stored.
 - core point-free `.map(T::from_computed)`: 2,035. Unattributed by the location trick.
 - topo chart_region.rs:2240 `interior_witness`: 644. Witness for a decision.
 - geom-core predicate.rs:1144-5 `Term::apply` bound terms: 236. Decision bands.
 - editor-core mate/value.rs:521 `read_as` and geom-core rigid_motion.rs:2327 `least_turn_minted`: 119 each, 58 runs. Lever/room for the mate's conditioning decision. Not stored.
 - topo props.rs:6355/6356 `quadrature_contribution` (flux, area): 96, 9 runs; props.rs:164 `MassProperties::enclosure` pad: 42. These ARE on a measured quantity's path (the volume through `QuadLane`) but in no body.
 - topo spline_trim.rs:298/375/487-489 `bezier_cells` centres: 68. Cells for a trim reading.
 - geom-brep curve_face/line_patch.rs:579/580: 2, 1 run. Possibly a stored crossing; not settled.
 Stored numbers tracing to such an entry: by READ, none of the attributed sites writes a number a body stores, except possibly line_patch (2 calls) and the 2,035 unattributed. So the corpus figure is ≤ 2,037 of 316,574 (an upper bound, not a trace).
 Measured-quantity path: 26 runs hold a Measure node, and all 26 have from_computed calls upstream. Only the quadrature sites feed a measured value.
 What today's dual does (READ):
 - `Dual::from_computed = constant(T::from_computed(x))`, dual.rs:530: the tangent drops to zero.
 - Quadrature contributions never run at a dual (QuadLane `None`); the face refuses `VolumeUncomputable` (M23a, 131 bodies). The offset fit and fitted rows never run either: OffsetFitLane / FittedLane `None`; shell refuses `ShellLaneUnsupported`, replace_face_offset `NurbsLaneUnsupported`.
 - A stored crossing at a dual carries a real tangent by DL5.2's re-entry: curve_face/store.rs, `dt/dp = −(∂F/∂p)/F′(t)`, the base bits kept. A line on a spline chart is `StoreRefusal::NotBuilt`.
 - The profile's f64 first pass hands structure decisions to the lane pass, not numbers (`ProfileLane` doc, eval/mod.rs ~4100: "carries no value across scalars"). At a dual the lane pass recomputes every number at Dual64, so no first-pass number reaches a dual body (read). At f64 the first pass IS the build.
 Composite fns at the dual (READ, dual.rs:584-612): the value is T's own function on the value channel; the tangent is hand-composed from running the plain formula (`plain_difference_dot` / `plain_harmonic_belly` / `plain_quartic_sign_algebra`) at Dual: the chain rule of the plain formula, not of T's compensated body.

3. CAN A NODE VALUE'S NUMBERS BE LISTED? READ: not totally, today.
 - Partial: `map_scalar`/`lifted` (sealed `Lift`) on Curve3, Surface, the NURBS/conic/ring/sheet/radius/half-angle families and pcurve rate; `Real::view` on 5 families. Nothing for Body, EdgeCurve, PcurveCache, any certificate, Tier3Facts, KeptSign, or NodeValue.
 - Memo `ContentBits` hashes inputs, not bodies.
 - No serializer in topo/geom-brep/geom.
 - Derived `Debug` is the only near-total walk, and it is NOT total. Explicitly elided: `EdgeCurve.reading`, `EdgeCurve.locus` (certify.rs:2364/2369), `AtRestBody.facts` (validate.rs:11484), one `declared` (certify.rs:5033). ~25 hand-written Debug impls print a chosen view (NURBS curve/surface, Line, Frame, conic Height, ring/sheet/radius/half-angle, SignCertificate, ReachBounds, …).
 - So my stored-number count (`Probe(` in Debug, cross-checked against float literals) counts what Debug prints. It is a floor for the stored count, and its Debug-dependent part can't be told apart from the rest.
 - Building a total list: a `visit_scalars(&mut FnMut(&T))` (or a `Lift`-style map) implemented on Body, CurveGeom/EdgeCurve (all 8 fields), PcurveCache (+ PcurveCertificate, RowSupport), every Curve3/Surface family (the existing map_scalar bodies are most of it), LocusCertificate, CertifiedTurn/Extent, KeptSign/FaceRun, Tier3Facts/Lever/TiedVertex/Horn, and every NodeValue payload + Carry (Pieces, Census) + RigidMotion. About 30 types over geom, geom-brep, topo and editor-core; the private ones need impls in their own crate.

6. CERTIFICATE FIELDS THAT HOLD SCALAR-TYPED NUMBERS (READ):
 - geom-brep `Certificate<T>` {samples: u32, max_residual: T}; `PcurveCertificate<T>` {samples, max_residual: T, envelope: T, statement}.
 - `LocusCertificate<T>` {carrier: Curve3<T>, params: (T,T), pair: [Surface<T>;2], band, recorded}; `CertifiedTurn<T>` {params: (T,T), extent: Extent<T>, turn}.
 - topo `KeptSign<T>`/`SignCertificate` {band, tol, quad, runs: Vec<FaceRun<T>>}, FaceRun {contribution: FaceFlux<T>, about: ReadAbout<T>}.
 - `Tier3Facts<T>` {edge_runs/vertex_runs: Lever<T>, ties: TiedVertex<T> {ray, kappa_rel, parting, parting_dir: Vec3<T>/T, arm: Lever<T>, horn: Option<Horn<T>>}}.
 - At a payload-carrying scalar every T field above would hold the payload. Gate interior arithmetic is generic in T (`validate_geometric<T: CertifiedPolicy>`) and would compute the payload for nothing. Its certified re-derivations go to Interval through `lift::Certified`/`Bracket` (enclosure of the value, payload dropped).
 - The value projection is `Real::without_tangent` / `Real::view` (value_view.rs). It has 36 production call sites, mostly decision readers (curve_face/cross.rs 8, topo boolean/face_reading 5, solid_contain 4, region 4, sphere_region 3, …), not the gate.

7. BYTES PER TAPE ENTRY, as I would write one for a forward push: op code u8 + two u32 operand indices + the f64 result value (the push recomputes each op's partials from its operands' recorded values; unary ops use one index). That is 17 B, 24 B aligned (20 packed). Storing the two partials instead of recomputing makes 33 → 40 B. 16 B only with no stored value (indices + op, values recomputed by re-running) or with u16/delta-coded indices. So 24 B is the honest figure; Q6's 24 B column applies: corpus 15.6 GB, median document 32 MB, tour plate 147 MB.

Q1 REMAINDER (measured): edge descriptions, authority, turn, and stored pcurve caches (pcurve, params, certificate, support) were compared in instrument (ii): every printed float equal bit for bit. Joints (JointElement(Deck)), null-face pairs and provenance hold no scalar, and were not compared. Part-inner nodes: no record body exists (only Refusals), so nothing to compare; their 338 dual bodies passed structural tier 3 alone.
