DESIGN: a bound inside a margin's arithmetic

Read at `ecde92b78`. Nothing pushed; the local experiments are reverted.

## Recommendation

**A certified bound never needs to become a `T`. What the arithmetic produces decides where the bound lives:**

1. **The result is itself a bound** (a certificate's envelope, an enclosure's end). The arithmetic is certification arithmetic: it runs in `Interval`, reads each `T` operand once as a bracket, and is stored as `f64`.
2. **The result is a margin.** Bounds first combine with bounds, outside `T`. What is left rides as the margin's one allowance, through doors that exist today. Only where a bound meets *several* `T` readings inside one margin does it need a new type, `Held<T>` below, whose only exit is a margin.
3. **The `f64` is a setting of the run.** Then it is no bound, and DL5.2's constant row already covers it.

The reason, beyond DL5.2's wording: a bound over a box shrinks when the box is split. `Allowance` knows that, and marks a refusal as one a split may settle. A bound lifted into a plain margin loses it, so today's owed sites can report as final a refusal that a split would decide (`terminal_sliver`). Keeping the bound typed fixes that; a better lift does not.

So the three rows are not one question. The envelope and the volume are case 1, `least_turn` is cases 2 and 3 with no new door, and only the chart arms and the face turn need anything new.

Confidence: envelope `sure`; reach is a constant `sure`; `least_turn` needs no new door `sure`, its enum `likely`; volume decided by `less` `sure`, its two-part form `likely`; `Held<T>` `likely`; `swept_along` `likely` (measured, below).

## Premise check

- **"A bound sometimes has to join arithmetic at the scalar" is false at 13 of the 19 markers**, true in part at 6.
- **The volume row's obstacle is gone.** PRs 10110 and 10159 removed the quotient by `surface_area`; the ends are now read for their sign, summed, or reported. No reader needs a `T` end.
- **`least_turn` does not need the "second shape of allowance" its row asks for.** With the reach a constant, only the arm can be a bound, and `levered_at` and `less` already carry it.
- **No body comes out wrong, and nobody reads a false zero tangent** (`likely`, by reading, not by a test). At a dual the fitted and quadrature lanes hold no values, so of these sites only `least_turn` and `arc_fillet_trims` lift there. They feed margins, `f64` error text, and `HalfTurnRecourse<T>`, where the reach's derivative really is zero.

## The sites

| Group | Sites | What each becomes |
|---|---|---|
| A. Setting of the run (2) | `least_turn_minted`'s reach; `arc_fillet_trims` | A type `RoundingReach` with `.at::<T>()`, as `BandWidth::at` is. `Tol::rounding_reach()` returns it. Both markers are misfiled; the question dissolves |
| B. A scale or an arm (2) | `Chart::read_as`; `swept_along` | `Lever<f64>` through `Margin::levered_at` and `less`. No new door |
| C. Certificate (6) | `fitted_lane`; `axial_floor`, `part_reach_of`, `apex_reading`, `net_incidence_past` (×2) | `Interval` arithmetic, `f64` results; each floor or lever decided by `Margin::<T>::bound` |
| D. Enclosure (3) | `MassProperties::enclosure`, `FaceRun::carried`, `quadrature_contribution` | The quadrature stays an `Interval`; decided by `Margin::sign_of(volume).less(..)` |
| E. Bound among several readings (6) | `chart_arm_over`, `chart_curvature_arm`, `WedgeWalk::face_turn`, `within_band::chart_arm` (×3) | The lane returns `f64`; the consumer enters it in `Held<T>` |

At each scalar, once done:

| | `f64` | `Interval` | `Sym` | dual |
|---|---|---|---|---|
| `f64` bound in an allowance or `Held` | the number | the point, refusal marked splittable | a node with its number; no identity proved over it | value channel only |
| Certificate or enclosure field | `f64` | `f64`, upper or lower end | `f64`, end of the bracket | not made; the verdict only |
| `RoundingReach::at` | the number | the point | a constant | zero tangent, truly |

## The three shapes

**Check 4's envelope.** The field is `f64` at every scalar, as `Certificate::limb_sup` became in PR 10086.

```rust
pub struct PcurveCertificate<T: Real> { samples: .., max_residual: T, envelope: f64, statement: .. }

enum Envelope<T: Real> {
    Closed(EnvelopeTerms<T>),       // closed-form lanes: at `Sym` their total is proved zero by identity
    Hull(EnvelopeTerms<Interval>),  // net and fitted lanes: every term is already a bound
}
// the deciding lines
let (sign, sup) = match envelope {
    Envelope::Closed(t) => { let s = t.total(); (decide(Envelope, Margin::of(s), band), upper_end(s)) }
    Envelope::Hull(t)   => { let s = certified_hi(t.total()); (decide(Envelope, Margin::<T>::bound(s), band), s) }
};
```

A net lane reads its radius, twin scalars and `v` reach once each as brackets, and takes its incidence from `SpanHull::meters`. Consequences:
- `quad_lane`, `certify.rs` and `one_record.rs` already read the field through a bracket, and get simpler.
- `clearance::measured_allowance` folds envelopes at `T` into `RowAllowance<T>::measured`, which `cover.rs` then uses in `chord_slack` beside a `T` radius. That widens a window, so it is case 1 as well: `RowAllowance` holds `f64`, and the slack is computed in certification arithmetic. Lifting it there would only move the debt. This is the largest knock-on.

**`least_turn` / `least_turn_minted`.** Callers pass either a true reading (a sphere's radius) or a bound (the mate's `Arm`, whose `lever()` is already `Lever<f64>`). One trait over both overlaps at `T = f64`, hence an enum.

```rust
pub enum TurnArm<T: Real> { Read(Lever<T>), Bound(Lever<f64>) }

let pole = match arm {
    Read(a)  => decide(site, Margin::levered(chord, a), band),
    Bound(a) => decide(site, Margin::levered_at(chord, a), band),
};
let past = reach.at::<T>() * chord;                       // RoundingReach, a constant
let conditioning = match arm {
    Read(a)  => decide(Conditioning, Margin::sign_of(past - two * a.length()), Band::enclosure_sign()),
    Bound(a) => decide(Conditioning, Margin::sign_of(past).less(2.0 * a.length()), Band::enclosure_sign()),
};
```

`least_turn_selected`, `charted`, `turned_onto` and `past_rounding_reach` pass the same enum through.

**`MassProperties::enclosure`.** The closed-form faces sum at `T`, the quadrature faces in `Interval`, and they meet only in a decision or a report.

```rust
pub struct MassProperties<T: Real> { closed: Mass<T>, quadrature: Option<Mass<Interval>> }  // Mass = flux and area
pub struct VolumeEnclosure { pub volume_lo: f64, pub volume_hi: f64, pub surface_area: f64 }

fn end_sign(&self, end: End) -> Result<Sign, _> {         // read_sign, relation_step
    let closed = Margin::sign_of(self.closed.volume());
    match &self.quadrature {
        None    => decide(site, closed, Band::enclosure_sign()),
        Some(q) => decide(site, closed.less(-q.volume_end(end)), Band::enclosure_sign()),
    }
}
```

`enclosure()` is then a report: it brackets the closed part and adds the quadrature's ends. Reported volume and area are middles, so Python's four `f64` properties stay. `quadrature_contribution`'s midpoint-and-pad pair disappears, and with it `FaceFlux`'s second copy of the same enclosure. Smaller form if that is unwanted: keep `volume: T` and `volume_pad: f64` and decide `sign_of(volume).less(±pad)`; it is sound, but leaves a midpoint lifted into `T`.

**`Held<T>`, for group E only.**

```rust
/// A number a decision reads, some of it from bounds. Its only exit is a margin.
pub struct Held<T: Real>(T::Value);
impl<T: Decide> Held<T> {
    pub fn bound(x: f64) -> Self;   pub fn read(x: T) -> Self;     // read drops the tangent
    // + - * / min max abs, Held with Held; no accessor, no From<Held<T>> for T
}
impl<T: Decide> Margin<T, Held<T>> { pub fn levered(x: Held<T>, arm: Lever<Held<T>>) -> Self; }  // never final
```

It is needed because `WedgeWalk::carry` decides `(carried − turn) · arm` with a bound in both factors, and `ReachBounds` takes the least of read arms and bound arms. The four allowances stay: they know exactly when a refusal is final.

What this leaves possible: someone may still write a lane returning `T`, and only the lint on `owed` markers catches that. Reversibility: A, B and `Held` are cheap to undo; C and D change stored public types, so are dearer.

## Ratified text to change

DL5.2, first row, second column. Now: "decides at `f64`, or carries it as an allowance of the margin. It never becomes a `T`". Put there:

> stays a bound. Bounds combine with bounds in certification arithmetic, which reads a `T` operand as its bracket and gives an `f64`, and a record that holds a bound holds that `f64` at every scalar. A decision carries one as an allowance of the margin, or, where it meets several numbers read at `T`, in a type whose only exit is a margin. It never becomes a `T`

In the same section, on constants, add: "The run's rounding reach is a setting, and enters by its own type's door."

The row was written by an agent in PR 7155 and reworded by an agent in `82631d054`. The principle in it is Ev's, from that PR's comments ("removing the lift, where possible, is great"). `Margin`'s own doc line on this is an agent's.

**For Ev, one question:** may a decision combine a bound with several `T` readings in a type that can only be decided on? I lean yes. It extends "carries it as an allowance", so it needs sign-off along with the row's new words. Everything else follows from what Ev has already said on 7155 and 9223, and is the orchestrator's to settle.

## Alternatives, and why each lost

- **One bound-carrying type everywhere, envelope included.** The envelope is stored and read back, so the type would need an exit to a number, and having no such exit is what makes `Held` safe.
- **Keep `from_computed`, closed to duals by `Certifies`.** Ev doubts that bound; it also stays opaque at `Sym` and still loses the finality mark.
- **More `Allowance` terms.** Group E would need one per margin shape, each with its own finality argument.
- **Group E on bare `T::Value`.** Simplest, but loses the finality mark, and where `Value = Self` the bound can leak out.
- **`Lever` always `f64`.** A radius read at `T` would lose its identity at `Sym` and need both ends at `Interval`.

## What I measured

- **Check 4 in `Interval` beside today's lane** (stored nets, no apex end; 88 `pcurve_cache` tests, 1,458 readings at `f64` and `Interval`): the incidence and fidelity terms compared changed no verdict. At `f64` the new bound was never below the old and exceeded it by at most 8.7e-9 of the band's zero. At `Interval` it was equal on sphere, torus and cylinder; on the cone at most 1.4e-8 looser and sometimes far tighter. Not covered: `Sym`, apex ends, placement terms, other crates.
- **`swept_along`** (the `intent_s6_c`, `_d` and `_e` tests; 13 of them reach it, 36 readings): today's lift, `levered_at` at the arm's upper end and at its power of two, and the untouched `T` arm all agreed: 29 proved, 7 not. On these cases `levered_at` suffices and the power of two is unnecessary. The site's comment warns of forms that outgrow the budget; no case here did.

**Would decide something, not run:** check 4 at `Sym` and with apex ends; the net lane's own lever refusals, which could still move a verdict; `measured_allowance` in certification arithmetic over the topo corpus; the count of refusals now marked final in group E that `Held` would mark splittable.

## Off the question

- *Brief:* it counts some 17 markers; its grep gives 19. It treats the reach as a bound.
- *Defect:* a plain margin holding a lifted bound can be marked final over a box (above). By reading; no failing case built.
- *Defect:* the cone's `Interval` envelope is sometimes far looser than `SpanHull::meters` gives. Not investigated.
- *Doc:* `Real::from_computed` cites a README heading, "Reading a bracket where nothing certifies", that no longer exists.
- *Assumed:* that no reader outside this repository needs `VolumeEnclosure`'s ends at `T`. The code sketches are not compiled.
