## For Ev

**Recommendation (likely). The two reports now agree. Nothing is left that needs your ruling except one ratified text: whether you accept the change to OFFSET-DESIGN O2 below.**

**Terms.**
- *Projection*: `T → T::Value`. It takes a dual number to its value part, its base point in the tangent bundle, and is the identity at `f64`, `Interval` and the probe.
- *Inclusion*: stored `f64` geometry read at a lane scalar, as point enclosures.
- *Certificate*: a bound a certifier earned about a body's record, such as an edge's residual or a fitted offset's distance from what it approximates.
- *Witness*: a fact a geometry type holds about its own numbers, such as unit length, a rotation, or a positive size.
- `T::Carries<C>`: an associated type that is `C` at a certifying scalar and the empty marker `Uncertified` at a dual.
- *Slot*: the body's record of one face's surface.

**The agreed final state.**
1. **Two doors, with the map fixed by each door's type and never passed in.**
   - **The projection.** Every stored record derives it. `value_view()` is the projection lent where it is the identity. A body's copy-out is the projection of the whole body, followed by the base scalar's finish.
   - **The inclusion.** It covers stored geometry only: carriers, surfaces, chart images, nets, frames and sizes. It is sealed by a list of targets, each with one sentence, as `UnitVec2::lifted` already is. A stored record has no inclusion.
2. **No certificate crosses a scalar, and the type system enforces it.** At a dual every certificate-kind field is `T::Carries`, so it is empty there. Today one of the six such fields is.
3. **The approximating surface's certificate leaves `Surface` and moves to the slot**, as an edge's sits on `EdgeCurve` and never on `Curve3`.
   - `Surface` is then geometry in every variant (description, fit, window), and it crosses as itself under both doors.
   - The special image type `SurfaceImage` goes, and so do the carrying `ApproxSurface::map_scalar` and `OffsetCertificate::rounds`.
4. **The closure-taking `map_scalar` doors go.** What production passes them that is not a crossing gets its own name: the signed-zero fold, a lower end, a midpoint.
5. **Unchanged:** an isometry's same-scalar carry, and the storing door's private dual-to-base view of its proof (below).

**The ratified text that changes (your sign-off).** DESIGN `[surfaces]`: "a fitted NURBS carrying the intensional description of what it approximates plus a certificate bounding the distance, re-derived per face and never trusted from storage". The geom-brep README's O2 says the same: "`ApproxSurface::certify(spec, certifier)` is the sole door … so an uncertified approximating surface is unrepresentable".
- What changes: the certificate is a fact the body holds about a face, not a part of the surface.
- What stays: the sole minting door still runs the certifier, so no fit exists that never passed it.
- What it would cost to be wrong:
  - If some holder of a bare surface relied on "approximating implies certified", it would lose that silently. I took that reading (below) and found no such holder.
  - The change is reversible.

**What each door promises, per pair of scalars.**

| | Projection (dual → base) | Inclusion (`f64` → `Interval`) |
|---|---|---|
| numbers | the base's, bit for bit (DL1) | point enclosures |
| witnesses | kept (except the filed `Dual<Interval>` frame-squaring defect) | rebuilt at the target, a frame as the enclosure of its polar factor |
| certificates | none at the source, by type | none: records have no inclusion |
| derived caches (an edge's reading) | derived again | derived again |

## For the orchestrator

**1. Slot or nowhere: I move to slot (likely). Agreed.**

Two things moved me:
- The agreed final state of `the-gathers-finish-re-derives-certificates-its-moved-members-carry` has the finish "read every certificate a member carries" and derive only what the merge adds. That gives a stored offset certificate a reader. Under "nowhere", the gather would re-derive the offset fit for every approximating face a member brings, which is exactly what that row removes for edges.
- `[one-way.places]` ("a certificate is a fact about its support and is read wherever that support is bit-identical and derived wherever it is not") is the later and more general text. `[surfaces]`'s "never trusted from storage" is the clause the slot state re-words.

Under each state:

| | A face moved by an isometry | `copy_out`'s finish at the base | Ratified sentence changed |
|---|---|---|---|
| **slot** | the slot's certificate is carried with the edges' (replacing `map_approx`'s constant certifier). A finished body moved stays finished (`[one-way.places]`: "a finished body moved by an isometry stays finished and asks only the session box again"), so nothing is derived | the dual slot holds `Uncertified`; the base's slot earns it (`approx_earned`, through `offset_fit_lane().remap`) | `[surfaces]`'s "carrying … plus a certificate … never trusted from storage", and O2's representation |
| **nowhere** | same at a finished body. At a construction-state merge (the gather), it is derived again: one `certify_offset` per face | same | the same clauses, plus `[one-way.places]`'s carry rule does not reach offset faces |

- **Can deriving again refuse where the carry would not?** Only at rounding scale near the band. `transform.rs`'s doc on `map_approx` says re-deriving "would read the same bound back to within the image's rounding" (`a_rigid_map_of_an_offset_is_the_offset_of_the_rigid_map`). Also, at any scalar without the offset fit (`offset_fit_lane()` is `None` everywhere except `f64`), re-deriving refuses. That is moot at `Interval`, where tier 3 already refuses approximating faces (I have not traced this).
- **The reading the other report named**, holders of a bare `&Surface` that rely on "approximating implies certified", at `4cc574df47`, production code with non-test files filtered by name:
  - Every `Surface::Approx` arm I found either reads the fit (`geom::surfaces` evaluation, `cover/readings`, `pcurve_cache` stretch bounds, `injective::spline_ends`, `bound_side::SplineChart`), or treats the face as a spline or refuses it (`face_normal`, `trace`, `injective`, `offset::ApproxNesting`, `readback`, `clearance`'s `unreachable!("read as its fit")`), or re-derives at rest (`validate.rs`'s offset-fit arm).
  - The only production readers of the certificate itself are `transform::map_approx` (a whole-record copy) and `copy_out` (`rounds` only).
  - `mirror.rs`'s description read is in tests.
  - None relies on certification. This rests on a filtered grep and was not compiled.

**2. The constant embedding: agreed, and DL5.2's text already decides it.** It is not a split for Ev.
- The clause (geom-core README, DL5.2): "a constant: a number no valuation of the document's unknowns moves … enters through the door that shows why it is one". Also: "data the model determines, built whole at `f64` … builds it at `T`".
- So `f64` geometry → a dual has a sentence ("a constant, zero tangent"), but only through a door named for why its numbers are constant, never as a general target of the inclusion.
- **Import:** the two `spec.carrier.map_scalar(Embed)` sites the other report cites (`step-import` `on_built::trim_cover`, `knot_split` near line 583) are concrete `Interval`. They return `Cover<Interval>` and `NurbsSurface<Interval>`, so they are plain inclusions that both of us admit. The other report's "into a generic scalar" does not hold at these sites. I did not check whether imported geometry reaches a dual build elsewhere. If it does, it enters through an import door that states "a file's number moves under no document variable".
- **Skin:** `sweep::skin::minted` writes `self.path.map_scalar(T::from_f64)` at generic `T: Decide`. The tree's own comment lists it as `owed(f64-data-left-lifted…)`, calling the path "a constant of the model". Under the agreed state it is either built at `T` (DL5.2's third row) or enters through a named constant door. It is never a target on the inclusion's list.

**3. The proof types: agreed with the other report.** `Proposal`, `Held`, `Along`, `Bisected` and `Advance` are a door's working state: a search's candidate, consumed by the admit door in the same call and never stored on a body. So they derive nothing. Their private dual-to-base view is the storing door's own step, not a crossing door. I withdraw "they derive the projection".

**4. The four bare fields, at a dual, in the final state:**
- **Edge `locus`** (`Option<LocusCertificate<T>>`): becomes `T::Carries<…>`, empty at a dual by type. Today it is `None` by construction (`Dual::attach_edge` ignores `_locus`; `EdgeCurve::uncertified` writes `None`).
- **Row `certificate`** (`PcurveCertificate<T>`): becomes `T::Carries<…>`. Today it can be minted at a dual: `PcurveCache::certify` and `certify_stated_image` are bounded `T: Decide`, which `Dual<T>` implements (`dual.rs`).
- **Row `support`** (`Option<Arc<RowSupport<T>>>`): the support the row's certificate is read against, so it moves inside the same `Carries` as the certificate. It is never held without the certificate.
- **Edge `turn`** (`Option<CertifiedTurn<T>>`) (unsure): it is a decided selection (`Within`: the span against one period), not a bound. DL3 has the dual make such a finding on its value channel, as the base does. If a door at a dual reads it, it stays and is renamed off "Certified". If none does, it becomes `T::Carries` too. A measurement decides it, and needs no build, only a reading: every reader of `EdgeCurve::turn()` reached at a dual.
- **File:** one BOXFINISH row for locus, row certificate and row support, plus the `turn` reading. Put it beside the offset-certificate row and this crossing row.

**Does anything wait on a build?** No. The other report's M2 (seal the closure doors and compile) sizes the work. My dual-corpus count would say whether a row certificate is minted at a dual today. Neither chooses between states.

**Checked against the tree at `4cc574df47`:** the field types; `Dual`'s `Decide` impl; `Dual::attach_edge`; both import `Embed` sites' scalars; `skin::minted`'s line and comment; the `Surface::Approx` arms listed; the readers of `.certificate()`.

**Not checked:**
- When tier 3 refuses an approximating face at `Interval`.
- Whether imported geometry reaches a dual build.
- The callers of `turn()` at a dual.
- The quoted ratification history of `[one-way.places]` versus `[surfaces]`. I did not run `git log -S` this round, so the claim that one is later is the text's own claim.
