## For Ev

**Recommendation (likely):** a tangent edge's touch gets the same symbolic identity limb 2 already has, so over a box it decides `Zero` wherever the carrier lies on both surfaces for every member. The identity is the carrier lying on *each* of the two surfaces, written as one form: Σᵢ Rᵢ(t)², where Rᵢ is operand i's implicit form with the carrier composed into it and the carrier's parameter t left free. Its numeric channel stays what it is today: the shared-partition enclosure of the signed separation s = c₁d₁ + c₂d₂. The function that writes the "carrier lies on these surfaces" form is shared by limb 2 (the one-surface case) and the touch (two surfaces), so the touch states no identity of its own.

Terms:
- **Touch** (C7): the separation of the two surfaces along their shared normal, read along the edge. It is a fact about the pair, and the witness's offset along the normal cancels out of it.
- **Limb 2** (C2): the carrier's distance from one surface.
- **Free identity**: `Decide::free_identity`. A margin keeps its numeric enclosure and carries a polynomial form that the tier checks for being identically zero. Ev's ruling on fork 204 (PR 5728) gave limb 2 one.
- **Box**: the parameter box, where each member is one model.

**Premise check.**
1. The trace is right, and it reaches a stronger conclusion than the row's "likely source". Nothing in the fillet's construction loses the tangency. The touch's reader lifts the carrier and the cylinder through their bounds before combining them, so the centre's `r` and the radius's `r` become two intervals. That is E12's founding defect: one parameter turned into two intervals upstream of the site (sure).
2. Halving the box cannot fix it. The width is about 0.4·h, so a leaf goes definite only below about 2.5ε of box width (sure).
3. This is not a new kind of question. Fork 204 met the same defect at limb 2, and the orchestrator ruled it "E6/E12 applied", resting on Ev's "things are supposed to be correct to within epsilon everywhere". The touch is limb 2's sibling: one file (`edge_nurbs.rs`), one kind of reading (composite nets lifted through bounds), and it never got the door (sure).

**Why this is right.**
- **Sound in the direction that matters (sure).** If Σ Rᵢ² is the zero form, then at every member and every t the carrier lies on both surfaces. Both signed distances are then zero, so s = 0. The converse does not hold: a carrier off both surfaces by the same amount has s = 0 with a non-zero form. That case falls back to the numeric reading as it does today, which costs completeness and never soundness.
- **The sum of squares is required (sure).** A signed sum c₁R₁ + c₂R₂ could cancel without either term being zero.
- **Order of checks (likely).** C7 runs the witness limbs against each surface before the touch. Under this answer, wherever both limbs decide `Zero` by their identities, so does the touch, so over a box the touch refuses only on a separation it actually reads.

**Measured (sure).** I patched `tangent_touch_limb` on main `d86c590da1` as a probe: hull into T, attach the identity, decide. With that, `sweep` `a_boxed_filleted_rectangle_keeps_its_fillet_axes` passes un-ignored at h = 0.01 and 0.1.
- All 16 touches decide `Zero`. Their numeric hulls run from ±4.06e-3 up to [−0.48, 0.85] at h = 0.1.
- geom-brep's 113 tangent tests stay green, including `a_separation_past_eps_between_samples_refuses_at_the_touch` and `a_witness_displaced_along_the_normal_reads_the_separation_not_the_sum`.

**Alternatives, and why each loses:**
- **Leave it; the drive bisects.** Fails at any macroscopic box, the exact case E12 exists for (sure).
- **Register the tangency at the fillet** (`register_equal`). The reader discards the nodes before it reads, and E12's same-object limit binds (sure).
- **Compute the touch in the scalar's arithmetic end to end, through the read door.** This was fork 204's rejected first mechanism. An expression enclosed over brackets keeps the dependency loss, and the only form that cancels is the free-t form anyway (likely).
- **An identity intrinsic to the pair**, e.g. distance(axis, plane) − r. It is a per-kind table of special cases, and it claims more than C7's touch, which is a claim along this edge (likely).
- **Drop the touch when both limbs pass.** Limb 2 at ε on each surface bounds |s| by 2ε, not ε, so the touch is still needed wherever the limbs decide numerically (sure).

**Ratified text.** No decision changes (likely). C7 gains one sentence mirroring C2's "at a parameter-family scalar…" sentence; it describes code and lands with it, as row 204's C2 rewording did. Two pieces of agent-written, unratified text change with the code: the doc on `Decide::free_identity` ("the door's one caller is limb 2") and the header of `scripts/gates/free-identity-allowlist.sh`. The gate's file list already covers `edge_nurbs.rs`. Its sentence "the identity is zero exactly when the margin is" overstates what soundness needs, which is "identity zero implies margin zero". The header should say that, since the touch meets only the implication. E12 needs nothing: its assertion already leaves out free-identity margins.

**Other tangent edges (unsure).** The touch now decides wherever both of its limbs' identities fold. Fork 204 measured line/plane, circle/cylinder, circle/sphere and ellipse/cylinder. A torus (a fillet against a cylinder boss, or a revolve of a filleted profile) is unmeasured. If its identity does not fold, limb 2 refuses before the touch does, so the touch adds no new refusal there.

## For the orchestrator

- Final state:
  - `edge_nurbs` gets one function forming the on-surfaces form over a slice of operands: today's `free_residual` generalized, summing squares across operands as it already does across spans.
  - Limb 2 calls it with one operand and the touch with two.
  - `tangent_touch_limb` returns `T` (the hull via `from_computed(..).enclosure_hull(..).free_identity(..)`, as `limb2_enclosure_as` does), so the `NurbsLane::tangent_touch` fn type and the trait's three impls change from `Interval` to `T`.
  - `certify.rs` decides `Margin::of(touch)` at `T` through `decide_residual` as today: same check (`TangentHull`), same refusal vocabulary.
  - Un-ignore the closing test.
- Probe diff (measurement only; it short-circuits to `[0,0]` and prints): `/home/user/designer-scratch/touch-identity-probe.diff`.
- Measurement a probe lane could run: a revolve of a filleted profile over a box (torus beside a plane and a cylinder, circle carriers), at `Sym<Interval>`. If the witness limb decides `Zero` against the torus, the answer covers revolves. If it refuses at limb 2, that is a separate tier row (trig of a free t / the torus form), not the touch's.
- Adjacent row: P3 `work/sym/free-identity-is-two-expressions-in-one-scalar.md`. A second caller makes its question more pressing, but this answer does not depend on how it is settled.
- Brief errors: none found. The row's "likely source" paragraph (the fillet setback) is refuted by the trace and the probe; correct it when the row closes.
- Not checked: the full workspace suite under the change, and the h = 1e-6 `f64` fixture row.
