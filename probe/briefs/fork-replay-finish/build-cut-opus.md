## For the orchestrator: the build cut

**Read:** the row's "Decided" section on main; the census and its appendix on `boxfinish/briefs`. `probe3-bound-both-cases.md` is not at `origin/boxfinish/briefs` HEAD (fatal: path does not exist), so I used your figures for it (≤ 0.78 / ≈ 2.2×). No code written.

**A fact about the pages, first.** PR 8350 merged present-tense text that describes the built state. So DL1's slots, DL3's copy-out, the pair and "no build identity, no per-node refusal", DL5.2's admit-at-the-base, E4's one build, E5's `nominal` and `[topology.tiers]` are false of the tree today, and every unit below closes part of that gap. The cut should therefore be short to the last unit, not merely safe. Each unit says which sentence it makes true; none makes a true sentence false.

### 1. The units, in order

- **U1. The scalar map: `Body<T> → Body<T::Value>` with every certificate dropped.**
  - Makes true: a body's stored numbers can be copied to the base scalar, total over the record types.
  - Touches: a `MapScalar` derive emitting `map_scalar` in each defining crate, over the 25 unmapped types in the probe's census (topo `Body`, `CurveGeom`, `SurfaceSlot`; geom-brep `EdgeCurve` and its private fields, `EdgeDescription`, `EdgeAuthority`, `PcurveCache`, `RowSupport`, `SharedRow`, `SubRange`, …; geom-core `Affine3`, `Mat3`, `Arc2`, `Extent`), plus `Proposal`, `Along`, `Span`, `InfSpeed` for U3.
  - Certificate-shaped fields are dropped, not mapped: `EdgeCurve.certificate`, `turn`, `locus`, `PcurveCache`'s certificate, `ApproxSurface`'s `OffsetCertificate`. Each edge comes out minted and uncertified.
  - Additive; no page sentence changes.
- **U2. The K-slot dual: the tangent a type parameter, `Dual<T, D>`, with today's one-slot dual as `D = T`.**
  - Touches: `dual.rs` (every `deriv` formula through a small tangent trait); `KinkJacobian`; the geom-brep, topo and editor-core impls for `Dual` (about 15, per the probe's Q2 note); `ContentBits for Dual`, feeding every slot; `EvalOptions::seed` becomes a list of (slot, parameter).
  - At one slot, existing behaviour is bit-identical.
  - Makes DL1's "a count of slots per number fixed when the kernel is compiled" true once a count above one is compiled.
- **U3. The storing door admits at the base on the value channel.**
  - Touches: `impl StoresCrossing for Dual<B>` (`curve_face/store.rs`) calls `B::store` on the value views (U1) of `Proposal`, `Span`, `Surface`, then lifts the admitted value with the DL5.2 tangent and keeps the reach `B` returns.
  - Deletes `Bounded::Lifted`'s maker (the variant goes if nothing else makes it).
  - Makes DL5.2's merged sentences and the geom-brep README's two dual sentences true.
- **U4. The piece sort reads shell roles on the value channel.**
  - Touches: `splitting` → `sort_into_pieces`; the `quad_lane` read at a dual runs at the base on the value view.
  - That is a selection resting on certifying arithmetic at the value scalar, which DL5.3 allows.
  - Makes the copied-out base complete where a plain build completes (census row 7).
  - No page sentence changes.
- **U5. The switch: no body at a dual is finished.**
  - Touches: `impl AtRestPolicy for Dual<T>` (`props.rs`). `finish_completed`, `finish_assembled_completed`, `leaf_completed`, `take`, `census_at_rest` and `flush_at_rest` copy out through U1's map and run the base scalar's own method.
  - `Finished` becomes the pair (a new kernel-sealed type: base `B::Finished` or `B::Leaf`, plus the `Body<Dual>`), implementing `FinishedBody` (`Deref` to the dual body; `moved_by` moves both).
  - Verdict and fact readers take the base.
  - Rides with the move row: a move at a dual asks nothing.
  - **Keeps** `evaluate_recorded` and the record for now. While both exist, every refusal of the dual's own gate can be checked against the record's node-for-node in CI. That is the strongest test this design will ever have, and it is free only inside this window.
  - Makes true: DL3's copy-out, pair and "never itself finished"; `[scalars]`; `[topology.tiers]`; DL5.3's first bullet.
- **U6. The request: one gated build, with the record gone.**
  - `stackup::sensitivities` loses `of_record` and builds once at K slots (⌈n/K⌉ builds).
  - The chamber verdict re-binds to the build's own base; the product's at-rest report is the base's.
  - Deletes `evaluate_recorded`, `BoundToRecord`, `RecordBinding`, `NodeErrorKind::RecordRefused` and `RecordMispaired`, the report's `BuildIdentity` binding and `Unread::Drift` with its bit comparison, `test_support::evaluate_bound`, and `scripts/gates/dual-doors-only-through-the-record.sh`.
  - Makes true: DL3's "no second evaluation, no build identity and no per-node refusal", E4's Mechanism, E5's `nominal`, E1 (b).
  - Carries the cost undertaking.

### 2. Parallel and serial

- U1, U2 and U4 are parallel: disjoint ground (geom-brep and topo records; `dual.rs` plus the scalar impls; `splitting`).
- U3 is serial after U1. It needs the value views of `Proposal`, `Along`, `Span` and `InfSpeed`, which should come from the one derive, not be hand-written in `store.rs`.
- U5 is serial after U1, U3 and U4:
  - Without U3, a dual build's admission is made only by the record.
  - Without U4, the switch loses availability on undecided shells. While the record exists, that loss shows up as dual refusals the record does not have, and U5's own check would flag it.
- U6 is serial after U2 and U5. It needs K slots and the switch. It also reshapes `stackup.rs` and `eval/mod.rs`, which nothing else touches.

### 3. What each review must try to falsify, and the measurement owed

- **U1:**
  - (a) The map is total. Every stored scalar field is mapped or deliberately dropped, including editor-core node values (`Framed`, `Carry`, `Pieces`) and anything held through `Arc`.
  - (b) A `Body<Dual>` maps to the record's `Body<f64>` bit for bit on the M23a population: reuse probe instrument (ii), minus the certificate labels.
  - (c) No certificate-shaped field survives the map.
  - Measure: copy-out time per finish, and the number of finishes per build, inner finishes included (Booleans finish their pieces).
- **U2:**
  - (a) Today's corpus is bit-identical at `D = T`.
  - (b) At K slots, each slot equals the one-slot run seeded on that parameter, bit for bit, at every kink rule (abs, min, max, `select_le_zero`, sqrt at 0, atan2).
  - (c) Two seedings never share a memo key unless every slot's bits agree.
  - Measure: K = 2 and K = 4 builds against one slot (prices the compiled counts).
- **U3:**
  - (a) The dual side refuses exactly where `B::store` refuses on the same value bits.
  - (b) The kept reach is the admitted one, not the search's `along`.
  - (c) All three callers (`splitting/classify.rs` `stored_crossing`, `boolean/reduce.rs` `span_verdict`, `boolean/trace.rs` `meetings`) reach the new side, and the profile's traced path still admits in its `f64` first pass.
- **U4:**
  - (a) The pieces at a dual equal `f64`'s on every corpus split.
  - (b) Nothing from the quadrature is stored on the dual body.
- **U5:**
  - (a) A dual node is refused iff its record's node is refused, with the same findings, over the whole dual corpus, using the record kept for this purpose.
  - (b) No reader that takes a finished body reads a tangent: grep every `FinishedBody` and `T::Finished` reader for a verdict, fact or certificate read off the dual body.
  - (c) Every inner `T::finish` and `T::leaf` copies out, including at an `Interval` base, where it is a leaf and the taker finishes.
  - Measure: a gated one-slot dual build against today's dual run plus its record. **This is the first point at which the undertaking's shape is measurable**, at K = 1.
- **U6:**
  - (a) Nothing in production reads a second evaluation.
  - (b) The chamber verdict and the product report read the request's own base.
  - (c) A handed dual evaluation states its slots' parameters, and is rebuilt when they do not cover the request.
  - **Owes the undertaking**: both cases (plain build in hand or not) on the corpus and the tour, at the chosen K. If it is worse than 1.1 to 1.5 plain builds, it goes back to Ev before merging.

### 4. The first unit's main risk, and what to prototype before committing to the cut

- **U1's risk is sharing and identity, more than coverage.** A derive copies field by field. If any code identifies records by `Arc` pointer (`Arc::ptr_eq` on a `RowSupport` or `SharedRow`, or on a carrier shared between edges), the copied base loses that sharing, and a gate or door that reads identity misbehaves silently.
  - Prototype first: grep `ptr_eq` and `Arc::as_ptr` across geom-brep and topo.
  - Then map three corpus bodies (a box, a Boolean result, a blended body) at `Dual64 → f64` and gate the copies.
  - If the copies pass and equal the record bit for bit, the cut stands. If not, U1 grows a sharing-preserving map, H with two reviewers either way.
- **Before U5, price the inner finishes.** Count finishes per build on the corpus (one counter in `AtRestPolicy::finish`). The bound report priced the outer gate only. If Booleans finish many pieces, the copy-out and gate cost is multiplied, and U6's undertaking is decided here, not in U6.
- **The slot count:** U2's measurement decides it, so no prototype is needed. It is a type parameter, so the choice is cheap to change later.
- **Memo keys at several slots:** a one-line `feed` change, falsified by U2's claim (c). Nothing to prototype.

### 5. Cost and reviewers

- **U1:** H, two reviewers (hard to change later: every record type grows a derive).
- **U2:** H, two reviewers (derivative formulas at kinks; memo soundness).
- **U3:** M, one reviewer.
- **U4:** M, one reviewer.
- **U5:** H, two reviewers (the type every door takes; the gate's placement).
- **U6:** M, one reviewer. Mostly deletion and re-binding, plus the measurement. It becomes H if the chamber verdict's re-bind turns out to reach into the E6 driver.
- **The move row** rides in U5. **The ONECOPY parked ruling** closes with U6, as it asks about a record that no longer exists.

### 6. To delete, not adapt

- **U3:** `Bounded::Lifted`'s maker, and the variant if nothing else makes it. The `StoresCrossing` dual doc's "the base build made that finding".
- **U5:**
  - `Replay` as a dual's `Finished` and `Leaf`. `Replay` stays as the box scalars' leaf until that switch is deleted.
  - The dual arms of `census_at_rest` and `flush_at_rest`, which are empty today.
  - The move's session-box ask at a dual (`MOVE_LOGS_ITS_ASK`'s dual reading).
  - `Replay`'s doc section "A tier-3 premise at a dual".
- **U6:**
  - `of_record`; `evaluate_recorded`; `BoundToRecord`; `RecordBinding`; `NodeErrorKind::RecordRefused` and `RecordMispaired`.
  - The report's `BuildIdentity` binding and the drift check.
  - `test_support::evaluate_bound` and every test helper that builds a record to bind a dual.
  - The CI gate script, the `stackup.rs` header's binding section, and the stale `OwnRecord` doc.
  - Rows to close with it: `topos-doors-at-a-dual-take-no-tier-3-evidence-by-type` and its parked ruling.

**Not one unit:** U1 and U2 are independent and each hard, and U5 needs U1, U3 and U4 landed to be testable against the record before U6 deletes it.
