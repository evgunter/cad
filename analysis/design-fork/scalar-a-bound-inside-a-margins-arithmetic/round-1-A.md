DESIGN: a bound inside a margin's arithmetic

Read at `ecde92b78`. `T::Value` is the scalar without its tangent (README, "A place"): `T` itself at `f64`, `Interval`, `Probe`; the base at a dual. "Certifying scalar" = one with `T: Certifies`; no dual is one.

## Recommendation

**A bound that must take part in arithmetic enters on the value channel and nowhere else (`Real::from_bound(b) -> Self::Value`); what is formed there is decided there, as a margin that says it holds a bound, or leaves as an `f64`. It never comes back to a `T`.** (`likely`)

Principle it follows from: a dual must not carry a derivative nobody computed, and must be unable to by type. `T::Value` has no tangent, so there is no zero to be false. It is the arm row 2 already gives a place, and it is what Ev asked for: "either that parameter is some quantized thing where the derivative really is 0 ... or it should not have fake zeros in the first place" (PR 9223), and "it sounds like a runtime exclusion when we need a compile-time one" (PR 7155).

Most of the 17 do not need it. A lift disappears wherever the number turns out to be a constant of the run, an arm that `Lever<f64>` can carry, or a result that should be stored as `f64`. The new arm is for the rest: check 4, the spline chart arms, the wedge turn, the volume pad.

## The sites

| Group | Becomes |
|---|---|
| **Run settings**: the reach in `least_turn_minted` and in `arc_fillet_trims` | Not bounds. `Tol::rounding_reach` is a function of ε and K alone, so its derivative is truly zero: row 5, a constant. A typed `RoundingReach` with `.at::<T>()`, as `BandWidth` has |
| **An arm the caller holds as `f64`**: the mate chart's `read_as` | `Lever<f64>`, by the existing `Arm::lever()`; `least_turn*` and `turned_onto` take `Lever<f64>` |
| **The replay's scale**: `swept_along` | `Margin::levered_at(component, Lever<f64>)`, no power of two: a positive factor leaves the zero form as it is |
| **Spline chart arms, the wedge turn**: `chart_arm_over`, `chart_curvature_arm`, `within_band` (3 impls), `face_turn` | Value channel. `chart_arm` already returns `Self::Value`. The wedge fold runs on the walk's value view; its verdict types hold no `T` |
| **Check 4**: `axial_floor`, `part_reach_of`, `apex_reading`, `net_incidence_past` (2) | Functions bounded `T: Certifies`; the bounds enter by `from_bound`; verdict marked as holding bounds |
| **`fitted_lane`'s envelope** | No lift. `PcurveCertificate::envelope: f64` |
| **The volume pad**: `MassProperties::enclosure` | Value channel. `VolumeEnclosure` holds `T::Value` |
| **Quadrature midpoints**: `quadrature_contribution`, `FaceRun::carried` | Not bounds: a measured number with its half-width beside it. The conversion moves behind the quadrature lane (`T: Certifies`), so a dual cannot name it. Still an unknown at `Sym` |

## The three shapes

```rust
// Real. Values at Sym: SymOp::Numbered, unknown to the identity test, its number over a box.
fn from_bound(b: f64) -> Self::Value;      // today: (b: HeldBound) -> Self, minted only inside Margin

// 1. Check 4. Certifies gives T::Value = T, so the body's arithmetic is unchanged.
fn axial_floor<T: Certifies>(z: (f64, f64), locus: Locus) -> T;     // T::from_bound(..)
fn net_incidence_past<T: Certifies>(..) -> Result<(T, T), _> {
    let floor = (T::from_bound(span.rho_lo) - d).max(T::zero());
    let disp  = meters.over_at(T::from_bound(span.f_sup), rho, axial, |lever| ..under_bounds()..)?;
}
decide(EnvelopeRead::Envelope, Margin::of(envelope).under_bounds(), band)   // envelope_verdict

// 2. least_turn: no bound enters T at all.
pub fn least_turn(a: UnitVec3<T>, b: UnitVec3<T>, about: Point3<T>, arm: Lever<f64>, ..);
let pole = decide(site, Margin::levered_at(chord, arm), band);
let conditioning = decide(LeastTurn::Conditioning,
    Margin::sign_of(reach.at::<T>() * chord).less(2.0 * arm.length()),
    Band::enclosure_sign());
// IllConditioned { lever: 2.0 * arm.length() / chord.middle(), .. } — Display only

// 3. The volume. MassProperties { volume: T, volume_pad: f64, surface_area: T, .. } unchanged.
pub struct VolumeEnclosure<T: Real> { pub volume_lo: T::Value, pub volume_hi: T::Value }
pub fn enclosure(&self) -> VolumeEnclosure<T> {
    let v = self.volume.without_tangent();
    if self.volume_pad == 0.0 { return VolumeEnclosure { volume_lo: v, volume_hi: v }; }
    let pad = T::from_bound(self.volume_pad);
    VolumeEnclosure { volume_lo: v - pad, volume_hi: v + pad }
}
```

**What this gives up.** `HeldBound` can be minted only by `Allowance`, so today `from_bound` has no caller but a margin. Opening it trades that seal for the return type. The type stops a bound from becoming a `T` in generic code; under `T: Certifies`, where `T::Value` is `T`, it does not, and there a gate over `from_bound`'s callers does the work. No dual reaches that code, so what is left unguarded by type is a loose point at `Interval`, never a false tangent.

The zero-pad branch stays: no quadrature face means no pad, a structural fact that keeps the polynomial at `Sym`. Built and run here: the changed `from_bound` with `Allowance` applied at `T::Value` compiles across `geom-core` and downstream to `editor-core`. With the `swept_along` change as well, 164 `editor-core` coincidence and trace tests give 162 passes and 2 failures, and those 2 fail the same way on clean `ecde92b78` (see "Open"). Shape 2 compiles in `geom-core` and `editor-core` and passes the 76 `rigid_motion` tests (`sweep` not checked). Shapes 1 and 3 are not built.

**A bound on the value channel encloses nothing but its own number.** At `Interval` it is the point `[b, b]`, not an enclosure of the quantity bounded, so a refusal from it may be cleared by a smaller leaf with a tighter bound. ERROR-DESIGN E6 (Ev, PR 10008) already requires that refusal to stay open, and `Allowance` implements it; a lift through `from_computed` loses it. Hence the mark (`under_bounds()`, like `hull_bound()`): an in-band refusal under it is never final. That it is needed is `sure`; its spelling, and the gate as its enforcement, are `likely`.

## Premise check

- **"No body is wrong from any of the 17", as to tangents: holds** (`likely`, by reading, not a run). At a dual: check 4 and `fitted_lane` sit behind `Certifies` doors; the spline-arm lanes forward to the base; the pad is always 0 and no midpoint enters. The one moving number that reaches a dual is the mate chart's arm; it feeds two decisions on the value and is dropped. The two reaches have a true zero.
- **As to verdicts, it is not nothing.** The brief's "at `Sym` ... nothing" is incomplete: over a box the read door declines an opaque unknown (`from_computed`) and reads a bound node at its number, so these lifts cost answers. And finality is lost, as above. I have no body showing either.
- **The brief's `least_turn` callers are stale.** No sphere-radius caller remains. Production callers are the mate chart (an `f64` arm), `mate/turn.rs` and `sweep`'s `skin.rs` (the session box). None passes an arm that is truly a `T`, so `Lever` generic over its source has no customer.
- **The volume row is stale.** The ends are no longer divided by `surface_area`, and `deciding_walk`'s site is gone. `VolumeEnclosure::surface_area` is read only by a Debug impl: drop it.
- **Are the three rows one question?** For the residue, yes, and one answer closes them. Taken site by site, about half are not about bounds.

## What becomes of the rest

- **Row 1 of the table**: gains a third arm, text below. Its last sentence stays, and becomes true.
- **`Margin`'s doors** (`less`, `levered_at`, `metered_bound`, ..) stay: the short spelling when one bound meets one reading. They apply their allowance at `T::Value`, so no scalar needs a dual impl of a bound.
- **`Lever<T>`** stays for an arm that is a measured `T`. A door `Lever::<T>::bound(f64) -> Lever<T::Value>` serves the spline arms. Holding `T::Value` in every `Lever<T>` is attractive but `unsure`: `.length()` feeds `T` arithmetic in places (the torus gate in `pcurve_cache.rs`).
- **`PcurveCertificate::envelope`** becomes `f64`, as PR 10086 did for `SsiCertificate`; `max_residual: T` stays, being measured. The closed-form lanes fill it from the certified bracket's upper end, once, in `closed`. All but one reader already take it by bracket; `clearance::measured_allowance` folds it at `T` and would fold `f64`.
- **`VolumeEnclosure`**: as above. Its readers want signs, and roles and claims at a dual already go to the base.

## Alternatives, and why they lost

1. **Run check 4 at bare `Interval`.** Loses cancellation at `Sym` over a box (`d` is `|stored − twin|`, zero as a polynomial), and splits a check every carrier shares. Right where both operands are already known ends and no `T` is in play, as in limb 2.
2. **Grow an allowance through every operation.** `floor = ρ − d` is a divisor and then sits under a `max`; `Margin` would become a second arithmetic, to be kept in step with the first.
3. **A closure door, `Margin::bounded([b..], |b| ..)`.** Holds the bound in one margin, but check 4 decides several margins from the same bounds and folds their results.
4. **A number type for bounds.** `Meters` and the nets are generic over `Real`; a type that is not `Real` needs its own copy of them, and one that is brings back the same doors.
5. **`from_bound -> Self` (today), callers kept honest by a gate.** A dual impl must then invent a tangent. That is the runtime exclusion Ev objected to.
6. **Leave them.** Nothing in the type stops the next caller being reachable at a dual.

## Ratified text

**Row 1 of the DL5.1–5.3 table, `crates/geom-core/README.md`.** The sentence replaced was written by an agent in PR 7155, which Ev merged; Ev's words there were "removing the lift, where possible, is great". Proposed:

> decides at `f64`, or carries it as an allowance of the margin. Where it meets other numbers before the decision, it enters on the value channel, and what is formed there is decided there. It never becomes a `T`

and below "A place":

> **A bound on the value channel** is a number and encloses nothing else: at `Interval` it is a point. So a margin formed with one says so, and its refusal is never final, since a smaller leaf may hold a tighter bound. A certificate stores a bound as an `f64`.

**The sentence "`Real::from_computed` has three callers"** (same page; I did not trace who wrote it) gains a fourth: a quadrature lane's step for a number it measured and keeps beside its half-width.

## For Ev

One yes or no: **may a bound enter arithmetic on the value channel?** It follows from what Ev has said, but adds an arm to a ratified table; the fourth `from_computed` caller goes with it. Everything else already follows and needs no question: `Lever<f64>` in `least_turn`, the reach as a constant, the `f64` envelope, the `Certifies` bounds, the smaller `VolumeEnclosure`.

## Open

- **Not checked**: no tests for shapes 1 and 3; `allowance_rows` not run on the changed `from_bound`. `Sym<Dual<Interval>>` does not ask the read door today and would, through `T::Value`, get the base's answer: I expect more decided and none decided differently, untested.
- **Two tests fail on main at `ecde92b78`**, in a fresh worktree, unrelated to this question: `atrest_carried_coincidence::a_part_instanced_twice_is_replayed_once` ("the premise: the part's replay resolves the part below") and `coincidence_door::two_copies_on_one_axis_glue_their_walls_on_one_axis` (every `Meet VertexFusion` row reads `Budget`, expected `OneConstruction`). I did not look for the cause, or whether CI runs them.
- **Off the question**: the open row `a-leaf-is-refused-as-final-where-a-split-could-decide-it` ("A reach carried as a `T`") has the same cause as the lost finality here; the mark would serve it too.
