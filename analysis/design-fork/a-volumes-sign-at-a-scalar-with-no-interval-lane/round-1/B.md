## For Ev

**Recommendation (likely):** a volume-sign read always reads an interval re-derivation, and there is no lane-free path to design. Every scalar the kernel has can make this read soundly:

- **Certifying scalars** (`f64`, `Interval`, `Probe`, `Sym`) have the lane already. The structural doors just do not pass it.
- **A dual** reads the sign the way DL3 (as revised on PR 8350) says a door at a dual makes any finding: the base scalar makes it, on the dual's value channel.

That deletes `rounding_bound`, `ROUNDING_TERMS`, `certify_role`'s `lane_free` arm and `SignLimit::Scalar`. Nothing holds a rounding bound. Every role reported is certified, and a sign that cannot be read refuses with the re-derivation's own reason (`Open`, `WorldOrigin`, `Quadrature`, or a refused face).

**Terms.**
- *Lane*: the interval re-derivation a role read certifies through (`QuadLane`, held as `certify: Option<T::QuadLane>`).
- *Lane-free read*: `certify_role` with `None`. Today it reads the `f64`-like sum as `[V − b, V + b]`, with `b` from `rounding_bound`.
- *Structural door*: `classify_shells_structural` and the `validate_*_structural` / `contact_marks_structural` twins.
- *Value channel*: `Real::Value`, a dual with its tangent removed, which is `f64` or `Interval`.

### Premise check: the question as asked is mis-framed (sure)

"A scalar that has no interval lane" does not exist. Two different things are filed under `None`:

1. **A certifying scalar at a structural door (sure).** The door means "measured in closed form only, no quadrature". The walk already takes the measuring lane and the certifying lane separately (`role_walk(…, measure, certify, …)`). Point containment's side at infinity already measures in closed form and certifies through `T::quad_lane()`. The structural doors pass `None` for both lanes, so they give up certification for no reason. The 5119 tally asked exactly this ("a `_structural` door could keep 'check 7 made through the closed form' and still certify its sign") and left it open.
2. **A dual (likely).** `QuadLane = NoLane` at `Dual` encodes "a dual never certifies" (DL1), and that rule is right. But DL3 now reads: *"A finding the base scalar's build makes at a door … is made at that door in a dual build too, once, by the base scalar's side of the door on the door's value channel"*, and *"a reading of a verdict … takes the base body"*. A shell's role inside a dual Boolean's piece sort, or in point containment, is such a finding. The base scalar, `Dual<T>::Value`, certifies, so its lane exists. The read never needed the dual's tangent: a role is discrete and carries no derivative.

So the flaw is the type. `certify: Option<T::QuadLane>` allows a `None` that has no correct meaning for a decision, and the stated bound was written to fill that gap.

**This is a live defect today, not only a principle (likely).** DL1 says a dual's value channel *is* the base run, bit for bit. Today a dual Boolean's piece sort reads a role lane-free while the `f64` build reads it certified. On a far-anchored void (the `far_anchored_slab` shape) the `f64` build certifies the role and the dual refuses `SignUnresolved{Scalar}`, so a sensitivity request fails where the base build succeeds. The bound is also only a model, not a certificate, so the two reads are not guaranteed to agree even when both decide.

**Re-posing does not answer this (sure).** The principle exempts well-conditioned `f64` computations. The sign of a sum of face fluxes that cancel to a thin body's volume is ill-conditioned by nature: its condition number is Σ|terms| / |V|, with no upper limit. The witness, which reads −1.2e-12 m³ for a +1e-13 m³ slab, is that case. Re-anchoring (`face_anchored`, `shell_reference`) reduces Σ|terms| but cannot make a near-zero sign well-conditioned. This is exactly the case where, by the principle, "what must account for rounding is evaluated at `Interval`".

### Answer A (recommended): one certified role reader, reached through the value view

**What it makes true:**
- The role reader (`certify_role`, `Round::certify`, `role_walk`/`role_walk_set`, `shell_role`) is bounded on a certifying scalar. Its certifying lane is held by type, not by `Option`.
- A door that is generic over every scalar calls it on `body.value_view()`, with `T::Value: CertifiedPolicy` as the bound. That view borrows the body at a certifying scalar, which is the identity, and copies it at a dual. This is the same rule `Real::view` already states for geometry types ("borrowed where the scalar carries no tangent; a copy at a dual").
- That body map is the "one scalar map every stored record derives" which DL3 already requires for copying out the base at each finish. This answer adds no new mechanism.
- Structural doors keep "measured in closed form, a face needing quadrature refuses typed". They certify through the value view's lane.
- At a dual, the role equals the base build's role bit for bit.

**What it leaves possible that should not be:** nothing I found.
- A future scalar whose value channel does not certify cannot form the call. That is DESIGN `[unrepresentable]`: one sentence per admitted type, and the types admitted are `f64`, `Interval`, `Probe`, `Sym`, and duals over `f64` or `Interval`.
- DL5.3 holds: certifying code is instantiated at `T::Value` only, and no dual enters it. Row 196 withdrew a value-projection proposal for "no body map … reads as entering certification". The revised DL3 has since ratified both the body map and decisions made by the base scalar, so that objection no longer applies.

**Consequences:**
- `tier3_tests::a_lane_free_read_never_takes_the_rounded_sums_sign` becomes a certified-role row on the same slab.
- `[geom-brep.face-anchored.bound]` retires, since it describes `rounding_bound`. It is agent-written (commit 215165e60d), not an Ev ruling.
- The structural doors' docs, which still say "decides on the walk's own sums", are rewritten.
- Reversible: yes.

### Answer B: lane-free reads never decide

`None` stays. A lane-free read always refuses, with the reason "this scalar does not certify; its sign is its base's".
- **For:** smallest change, and needs no body map.
- **Against:**
- It contradicts DL3: the base's side of the door is supposed to decide, not refuse.
- It breaks DL1's value-channel identity, because dual Booleans would refuse where the base succeeds.
- At certifying scalars it refuses role fallbacks the lane could certify, unless it is combined with A's half 1.
- I reject it as a final state. It is acceptable only as an interim step for the dual half (see sequencing below).

### Answer C: certify the structural doors, keep the bound at a dual

This leaves a held rounding bound in the kernel, against the principle you restated on PR 8299, and keeps the dual/base divergence. Rejected.

### Ratified text

- **D10** ("certified by its enclosure alone") stands. Answer A makes it true at every door.
- **DL3** stands, and is what supplies the answer.
- **`SignLimit`'s doc** has a façade disposition paragraph keyed to `Scalar`. It goes with the variant.

**Confidence:**
- Recommendation: likely.
- Premise correction: sure.
- "Re-posing cannot exempt this sign": sure.
- The dual/base divergence is reachable in production, through a Boolean's multi-shell piece sort where no ray aims: likely. I did not construct the witness.

## For the orchestrator

**Sequencing.** The certifying-scalar half is independent and can land now: structural doors pass `T::quad_lane()` as `certify` and keep closed-form measurement. The dual half needs `Body::value_view()`, the DL3 body map. The parked `boxfinish/a-sensitivity-request-is-one-gated-build-and-the-record-goes` owes that map but does not name it. Check whether any unit owns the map itself. If the track wants `rounding_bound` gone before the map exists, the dual role read can refuse typed in the meantime (answer B, dual only). Name the reason accurately, e.g. "a dual reads its sign at its base". The role fallback is reached only where no aimed ray reads, so the dual corpus exposure should be small. Measure it before choosing.

**Where the lane-free path is actually reached:**
- At certifying scalars, only through structural doors. `classify_body_structural` → `classify_shells_through(…, None)`; `structural_via(…, StructuralPhase::NoLane)` → `PlusVCheck::Through(None)`. Plus test rows such as `shell_volume_role(…, None)` and `pieces.rs:414`.
- Production calls of `_structural` exist only in `topo/examples/lane2_e2e.rs` and tests. The viewer and editor-core matches are unrelated `is_structural` / `prune_structural`.
- At `Dual`, through every role read: `boolean/ops.rs` `sort_into_pieces(…, T::quad_lane())`, `solid_contain::at_infinity_side`'s certify `T::quad_lane()`, and `census::gate_role` (though the census never runs at a dual).

**The brief's census pointer is stale.** The gate-shell filter is now `census::gate_role` through `T::quad_lane()` and `.ok()`, not `validate::shell_role(…, None)` (FUSE answered that bullet in the 5119 tally).

**Stale docs, off-question, fix with the change or file:**
- `classify_shells_structural`'s doc still says a closed-form shell's role "is read off the walk's own sums … can read a role the certified door refuses".
- `validate_geometric_structural`'s doc still says check 7 "decides on the walk's own sums … the two can give opposite verdicts".
- Both describe the state before 5119.

**Related open item.** `onecopy/topos-doors-at-a-dual-take-no-tier-3-evidence-by-type` (parked on Ev's "impossible at the type level"). The value-view bound in answer A is a type-level form for the role read specifically, so mention it there.

**Not checked:**
- Whether `rederive` at `Sym` or `Probe` re-derives every closed form the structural walk accepts. Today only certified doors exercise it at those scalars.
- The cost of copying the body for the value view at a dual. It is per role-fallback read and could be limited to one shell's faces.

I ran nothing and wrote nothing in the repo.
