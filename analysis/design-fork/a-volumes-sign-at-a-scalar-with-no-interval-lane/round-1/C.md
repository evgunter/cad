## For Ev

**Recommendation (likely).** There should be no scalar without a lane when a volume's sign is read. Every role read should go through the interval re-derivation that `certify_role` already uses when it has a lane. Then `rounding_bound`, `ROUNDING_TERMS`, the `lane_free` arm and `SignLimit::Scalar` can all be deleted. Two changes get there:

1. **At a dual, the sign is read on the value view.** A shell's role is a *selection*: a discrete choice, piecewise constant in the inputs, so it has no tangent. DL5.3 (geom-core README) already says a dual takes a selection "on its value alone", and that such a selection "may rest on certifying arithmetic at the value scalar: it holds no certificate, and its refusal refuses the build". So at `Dual<T>` the role is read by the base scalar's code (f64, or Interval for `Dual<Interval>`) on the body's *value view* (the geometry with its tangents removed, `geom_core::value_view`), with that scalar's lane, quadrature included. The dual's role is then the base build's role by construction, and so is its refusal.
2. **The interval re-derivation becomes its own lane, separate from quadrature.** Today `QuadLane` bundles two things:
 - the certified quadrature for curved-cut faces, which only certifying scalars may hold;
 - the closed-form faces re-derived in `Interval`: the `closed_form`, `lift` and `rederive` entries, plus `material_sign` and `enclosed_winding`.

 The second is the "certifying lane" that the closing note of `work/tally/lane-free-volume-sign-reads-decide-on-a-rounded-sum.md` names as separable from the "measuring lane", a question it left open. With the two split, a `_structural` door still measures in closed form only, but it reads its sign at `Interval` like every other door.

**Premise check (sure).** "A scalar with no interval lane" is not a kind of scalar. In production only `Dual` answers `quad_lane() = None`. There `None` means "no certification rights" (DL1/DL3), not "no interval arithmetic for a decision", and DL5.3 already separates those two facts. The `_structural` doors pass `None` at f64, Interval and Sym too, where a lane exists; there "no lane" is a choice the door makes, not a limit of the scalar. So the question is really about one conflation, quadrature rights and sign arithmetic held in one type, and its two symptoms.

**Why the stated bound is wrong here, beyond the principle (sure):**
- D10 says a shell's role is read off "the **certified** sign of its volume". The lane-free arm's own doc says "It is a stated bound, not a certificate". The code departs from D10, not from anything Ev ruled.
- The bound is a rounding pad held at `T`, and `T::from_f64(ROUNDING_TERMS·u/2)` makes it a `T`. DL5.2 says a rounding pad "never becomes a T". At a dual the bound even carries a tangent.
- **The dual and base builds disagree.** The f64 build reads the role off the interval re-derivation; the dual reads `[V − b, V + b]`. Where those differ, a stackup evaluation at `Dual64` (`editor-core/src/stackup.rs`, production) refuses `SignLimit::Scalar` where the base build succeeded, or goes ahead where the base build refused. Value-part delegation (DL1) requires the same selection.
- The witness that motivated the bound was ill conditioned because of far record anchors. That was later re-posed (`face_anchored`, `[geom-brep.face-anchored.*]`, 2026-11-10, after PR 5119). The tier-3 row `a_sign_is_read_off_the_exact_volume_not_its_rounding` now reads the slab's f64 sum exactly. Your ruling ("a charge that exists because a formula is ill conditioned goes with that formula's re-posing") retires the bound.

**Final state of the recommendation:**
- `certify_role(reading, interval, names, certified)`: the interval read is always present. Its outcomes are `Role`, `Open`, `Unresolved(WorldOrigin | Quadrature)`, `Refused` and `Poisoned`.
- `SignLimit` keeps two variants, both true limits of measurement.
- `shell_role` and its callers at `Dual` (boolean piece sort, census `gate_role`, `shell.rs`, `solid_contain`, `splitting`) read the value view through the base lane. A Dual has no role path of its own.
- The dual-side `QuadLaneOf` impl for `NoLane` stays only for what really is certification: quadrature certificates and `region_carries`.
- What it makes true: every reported role is certified. A refusal names a real limit (a world-origin width, or quadrature still open), or "zero volume" (`Open`). Nothing holds a rounding bound.
- What it leaves possible that should not be: nothing I found.
- Reversible: yes, it only removes things.
- **Worked example:** `far_anchored_slab` (1 mm × 1 mm × 100 nm, 5 km anchors) inside a boolean at `Dual64`. Today it is read as `[V − b, V + b]` from the f64 sum. After the change it is read off the value view's interval re-derivation, so it is `Outer` upright and `Void` inside out, the same as the f64 build. The dual build can no longer refuse what the base accepted.

**Ratified text I would change:**
- `crates/geom-brep/README.md` `[geom-brep.face-anchored.bound]`: retire it. It describes `rounding_bound`.
- DL5.3's bullet "A scalar's lanes are an associated type with no values at a dual" stays true of certification lanes. The sign read moves under its "selection … through the value view" arm instead. One sentence there should say that a role/sign read is such a selection, so nobody rebuilds a dual-only path. I could not establish the provenance of DL5.3's "may rest on certifying arithmetic" sentence: the checkout's history is shallow.

**Alternatives weighed:**
- **A. Take the f64 sum's sign as exact (no bound).** This reads `[simple.conditioned]` literally. Its premise is that a valid body's volume sum is always well conditioned once it is posed about the face and shell reference, with the admission rule bounding `u·box/ε`. Against it:
- It contradicts D10's "certified".
- It is unproven for large-radius sphere/torus patches (terms levered by the radius), faces with many edges, and slivers.
- At a dual it still differs from the base build.
- Reject (likely).
- **B. Refuse every lane-free volume fallback as `Scalar`.** Sound, but at a dual it refuses what the base build certifies, so it breaks sensitivities through any boolean whose role needs the volume. Reject (sure).
- **C. Only (2), keeping a dual-only closed-form re-derivation in place of the value view.** Smaller, but a dual would still refuse curved-cut shells that the base build reads by quadrature. And it keeps two role paths that have to be kept in step by hand. I lean against it.

**A further question beside this fork (likely):** do the `_structural` doors earn their place? Every caller of `classify_shells_structural`, `mass_properties_structural` and `validate_*_structural` is a test or an example; I found none in production. Their stated purpose (geom-core `real.rs`) is to make findings at a dual for bit-identity rows. DL5.3 says findings at a dual are the base scalar's, made on the base body. `[simple.checks]` says a door that exists only for checks goes. If they are deleted, change (2) is only needed for the dual's value-view path. I would decide this separately rather than fold it in.

Confidence: recommendation likely. Premise correction sure. D10 and DL5.2 conflicts sure. Dual/base divergence likely (from the code; I did not run it).

## For the orchestrator

- I was read-only and ran nothing. Files were read from `origin/main` into a private directory, which has since been removed.
- **Shallow history:** `-S` for `rounding_bound`, DL5.3's "may rest on certifying arithmetic" and "certified sign" all land on graft-era commits (dcd012f6bf, 0fee77e3e7, c35fcc9912). D10's "never held against the band" is from c35fcc9912, an `[ev]`-titled commit, so probably Ev's. I could not confirm whether the DL5.3 sentence is Ev's.
- **Production lane-free reachers I found**, all through generic `T::quad_lane()` at `Dual`:
- `boolean/ops.rs` (`sort_into_pieces`)
- `census.rs` `gate_role` (which `.ok()`s a refusal into "keep"; that is sound for Unresolved, but a *wrong* `Void` would drop a container)
- `shell.rs:1677`
- `solid_contain.rs:4909/4997/5015`
- `splitting/mod.rs:1534`

Dual evaluation in production: `editor-core/src/stackup.rs` (`Evaluation<Dual64>`). I did not trace whether a stackup document actually reaches the volume fallback; the rays usually decide first.
- **Off-question defect, same class:** `loop_winding.rs:459`, `T::quad_lane().ok_or(Unwound::Uncertified)`. A loop's winding is a selection, yet at a dual it refuses as uncertified. It belongs to the same split (`enclosed_winding` sits on `QuadLaneOf`). File it as an issue under the same program.
- **Off-question:** `QuadLaneOf::material_sign` is also a selection held on the certification lane. It is the same conflation and should move with change (2).
- **Implementation note for an implementer:** a value view of the `Body` (or of the faces' surfaces and carriers that `rederive` touches) is new. `geom_core::value_view::OverScalar` and `dihedral_side.rs`'s value-view precedent (`chart_point_normal_at`) show the existing pattern. The entry that reads on the value view must return a role or `Certified` and no `T` (DL5.3).
- **Tests that pin the current behaviour and would change:**
- `tier3_tests::a_lane_free_read_never_takes_the_rounded_sums_sign`
- `shell_role_reader::a_needles_orientation_through_the_structural_doors` (expects `VolumeSignUnresolved { Scalar }` at 1e-9)
- `editor-core/tests/refusal_concision_chains.rs:6850`
- `test_support_samples.rs:1961`
- `validate.rs:13304`'s enumeration of `SignLimit`
- The brief's quote of `rounding_bound`'s formula matches the code. `SignLimit`'s doc paragraph about the façade's curated list would lose its `Scalar` arm.
