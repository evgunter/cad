DESIGN: a bound inside a margin's arithmetic

Read on `origin/main` at `ecde92b78`. Nothing built or run; every claim below is from reading code and the four PRs.

## Recommendation (likely)

**The result of arithmetic on a bound is a bound, and a bound is an `f64`. So arithmetic that mixes a bound with numbers held at the scalar is certification arithmetic: every `T` operand enters it by its bracket (DL5.1's certifying read), it runs outward-rounded at `Interval`, and what comes out is an `f64` bound that is decided by the existing doors or stored as an `f64`.** The first row of DL5.2 stands as written; it only lacks the sentence saying how a `T` operand joins a bound. No new margin door "that carries a bound through several operations" is built, and no bound enters a `T` anywhere.

Reason: a bound is one number true of every member of the box. It has no tangent and no expression, so the only scalar-independent thing a `T` operand can honestly give it is its own bracket. That is what PR 10086 already did for limb bounds ("a `T` envelope folded into one of these is read at its bracket's upper end"), and it answers Ev's sentence on PR 9223 directly: no zero is faked because no dual is ever handed the number (DL5.3 closes a certifying read to a dual by the `Certifies` bound, `real.rs`).

**The three rows are not one question.** Sorted by what the `f64` actually is, the 19 marked sites are four things, and only the first is the question as asked:

| Group | Sites | What the `f64` is | Final state |
|---|---|---|---|
| 1. A stored bound computed from bounds and `T` readings | `projected.rs` ×5 markers (`axial_floor`, `part_reach_of`, `apex_reading`, `net_incidence` ×2), `pcurve_cache.rs` `fitted_lane` | a bound | check 4's envelope is an `f64` on every lane; its arithmetic is written once at `Interval` |
| 2. An arm that is a bound, at a door other callers lever at a `T` arm | `mate/value.rs` `read_as`, `curvature_arm.rs` ×2, `within_band.rs` ×3, `replay.rs` `swept_along` | a bound | the arm stays `f64`; the door takes an arm that says which it is (`Arm<T>`: `Held(Lever<T>)` or `Bound(Lever<f64>)`) |
| 3. A bound summed into a nonlinear margin | `edge_wedge.rs` `face_turn` | a bound | the dimensionless margin is formed at `Interval` from brackets and enters `Margin::bound_levered` |
| 4. Not a bound at all | `rigid_motion.rs` `least_turn_minted`, `profile/sugar.rs` `arc_fillet_trims`; `props.rs` ×3 | a setting of the run; a quadrature enclosure's midpoint | a constant's door; the enclosure stored as an enclosure |

## Premise corrections (first, per §1)

1. **Two "lever-arm" sites lift no arm.** `least_turn_minted` and `arc_fillet_trims` lift `tol.rounding_reach()`, the run's rounding reach. That is DL5.2's *constant* ("a setting of the run, in the setting's own type"), Ev's "quantized thing where the derivative really is 0". It wants a typed setting with an `at::<T>()` door, as `BandWidth::at` is. With the reach a constant, `least_turn`'s conditioning `reach·|h| − 2·arm` is one `T` reading less one bound: `Margin::sign_of(reach·chord).less(2·arm)`. The row's "margin of two terms, a second shape of allowance" does not exist. (sure, read in the code)
2. **The volume row's hardest objection is dated.** It says the ends "meet in an `over_lever` quotient" with the area. PR 10159 (Ev's ruling on PR 10110) removed that: a claim is "read for their sign alone ... no band, no K, no division by the area", and `VolumeEnclosure`'s doc now says "Neither meters a margin over `surface_area`". Every remaining reader takes the ends as a bracket or a sign (`claim_sign`, `holds_at` at concrete `Interval`, `lane.lift(e.volume_lo)`, width reads that steer the walk). (likely; I read `props.rs` and `settle.rs` readers, not `editor-core`'s two)
3. **The volume row is evidence of a type that means two things, not of a bound in arithmetic.** `MassProperties::volume: T` is a measured value on a body of closed-form faces, and the midpoint of a certified enclosure on a body with a quadrature face (its own doc: "for quadrature faces the enclosure midpoint"). The store splits the enclosure into midpoint-at-`T` plus `f64` pad (`quad_lane::mid_pad`) and `enclosure()` rebuilds the ends (its doc's heading: "The ends are RECONSTRUCTED, and what that costs"). `FaceFlux` already keeps `enclosure: Option<(Interval, Interval)>` beside them: the same number twice. The reader already has the honest sum, `SignReading::Exact(volume) | Bracket(ends)`.
4. **"No body is known to come out wrong" holds, and no zero reaches a tangent that is read** (likely). Check 4 and the quadrature lane run only at `T: Certifies` (`QuadLaneOf` is implemented for `QuadLane<T: Certifies>` and the uninhabited `NoLane`; a dual's fitted and quadrature lanes are `NoLane`). The arms that a dual can reach by type (`curvature_arm`, `least_turn`) end in `Lever<T>`, which is only decided on, and a dual decides on its value (DL1). I did not trace all 141 `Lever::length()` exits; if one feeds a stored `T`, that is the place a fake zero would be read. A grep-and-read of those exits is the one measurement I would ask for.
5. `projected_envelope` is still `T: Decide`, not `T: Certifies`, though the marker-bound unit is closed (PR 7190). The row's "dual-free once it lands" is true by its callers only.

## The final state, shape by shape

**Check 4's envelope.** `PcurveCertificate::envelope: f64` (its doc already calls it "a sup bound" and warns against mistaking it "for a measurement"; `max_residual: T` beside it is the measurement). Lanes compute incidence and the stored-to-twin gap `d` as they do (closed forms at `T`, nets as `f64` hull bounds), then everything meets at one function:

    fn fidelity_and_total(
        chart: ChartEnds,           // radii, half-angle, v reach: brackets read off T
        incidence: f64, d: Interval, // d: the closed form's or net's bracket
        apex: Option<ApexBounds>,
    ) -> Result<EnvelopeTerms /* f64 sups */, PcurveCertifyError>
    // r/(r − incidence − d), (v_reach + d)·|sin α|/(ρ_lo − d), drift·(v_reach + incidence + d): all Interval
    decide(EnvelopeRead::Envelope, Margin::<T>::bound(terms.total()), band)   // envelope_verdict

The positivity reads (`reach(r − incidence − d)`) become `Margin::bound(lower end)`. Readers get simpler: `quad_lane` drops `Interval::from_certified(..).mag()`, `clearance::measured_allowance` and `cover` fold `f64`s, the edge certificate's `limb_sup: f64` takes it with no bracket read. What it gives up: at `Sym` a closed-form lane's envelope is no longer an expression. Nothing reads it for an identity (the verdict wanted is in-band, which a read over the box gives), but the read is plain interval evaluation and can be wider than `Sym`'s own. Worth measuring on the closed-form rows at `Sym<Interval>`; it does not change the ranking.

**`least_turn` and the arm.**

    pub enum Arm<T> { Held(Lever<T>), Bound(Lever<f64>) }   // 10086's EndGap, for arms
    pub fn least_turn(a, b, about, arm: Arm<T>, site, band, tol) -> Result<Self, TurnError>
    let pole = match arm {
        Arm::Held(l)  => decide(site, Margin::levered(chord, l), band),
        Arm::Bound(l) => decide(site, Margin::levered_at(chord, l), band),
    };
    let room = match arm {
        Arm::Held(l)  => Margin::sign_of(reach.at::<T>() * chord - two * l.length()),  // as today
        Arm::Bound(l) => Margin::sign_of(reach.at::<T>() * chord).less(2.0 * l.get()), // needs less under sign_of
    };

One sentence per variant: `Held` is an arm the model determines (a sphere's radius), and its margin is a function of the document; `Bound` is one number for the box, and the margin carries it as its allowance. A sum, not a generic parameter, because the producers choose at run time: `chart_curvature_arm` returns a radius in `T` on an analytic chart and an `f64` bound on a spline chart. `ScalarLanes::chart_arm` returns the `f64` and its three per-scalar embeds (and `Sym`'s opaque unknown) go. `replay.rs` is `Arm::Bound` of the power of two. Unsure: whether `Term::Scale` at `Sym` proves a zero through a positive scale by the reading alone; `replay.rs`'s comment suggests an unknown factor blocks it today. It should (a positive scale never moves a sign), and that is a property to give `Scale`, not a reason to keep `from_f64`.

**`face_turn`.** `x·(1 − Θ²/2) − |w⊥|·Θ − (Δn₊ + Δn₋)` with `Θ` a bound is formed at `Interval` from the brackets of `x`, `|w⊥|`, `Δn` and the analytic face's turn, and its lower end enters `Margin::bound_levered(m, stations' arm)`, which exists.

**The volume.**

    pub struct MassProperties<T: Real> {
        pub closed: T,              // closed-form faces' sum: measured, a dual's tangent of it is real
        pub quadrature: Option<Interval>, // quadrature faces' enclosure, summed at Interval; None where no such face
        ..                          // area alike
    }
    pub struct VolumeEnclosure { pub volume: Interval, pub surface_area: Interval }   // no type parameter
    // built where the lane's lift is: lane.lift(props.closed) + props.quadrature
    // read_sign: None => SignReading::Exact(closed); Some(_) => SignReading::Bracket(enclosure)

`volume: T` as a number exists only where it is one. The three `props.rs` sites go with `mid_pad`'s decomposition: no midpoint is entered anywhere. At `f64` the bracket still certifies nothing of the fold, as today's doc says. At a dual only `closed` exists (no lane), unchanged.

## Alternatives, and why each lost

- **A sealed bound-carrying scalar** (`Bound<V: Certifies>`, entered by `from_bound`, arithmetic closed, exits only to a decision or an `f64` read): the "margin door grown". Coherent and sound: at `Sym` the node is an unknown, a dual is excluded by the bound. It keeps `Sym`'s expression through the envelope. It lost because it makes a second representation of a bound (an interval or an expression that is "a bound" only at its outer end) beside the `f64` that 10086 chose for every other certificate field, and because the one thing it preserves, identity through a bound, is the thing DL5.2 says must not be proved. Easy to add later for a hot spot if the `Sym` width measurement says so.
- **Open `from_bound` to any `T: Certifies` code**: the smallest diff, and Ev's objection does not bite (no tangent exists there). It lost because the type no longer says which numbers are bounds, so a bound can flow into geometry that a body holds, and only review stops it.
- **`Lever<T>` holding either kind privately**: every levered margin's type then carries a maybe-allowance and `length()` cannot exist. `Arm<T>` puts the sum only on the handful of doors that see both.
- **`VolumeEnclosure` keeps `volume: T` and a pad, readers decide `Margin::of(volume).less(±pad)`** (the row's first way): keeps the midpoint in `T`, so the two-meanings field and the `from_computed` of the midpoint stay.
- **Leave as is**: coherent only as "owed forever"; the `Sym` lanes decide check 4 on a net through an opaque unknown, which I believe reads no enclosure and so refuses (unsure, not run).

## Ratified text

DL5.2's bound row was ratified by Ev on PR 7155 (so the closed unit `a-bound-to-decide-against-never-becomes-a-t` says; I did not open 7155). Its present wording is from commit `82631d054` (2026-12-23, "the geom-core page states each rule once"), an agent's restatement. I would keep the row and add under the table, after the "This governs generic code" paragraph:

> **A bound stays a bound through arithmetic.** What is computed from a bound is a bound, so a formula with a bound in it is certification arithmetic: each `T` operand enters by its bracket (DL5.1), the formula runs rounded outward, and its result is an `f64`, decided or stored as one. *Today's means:* `Interval` for the formula, `Margin::bound` and the allowance doors for the decision. An allowance is the case of one operation between a reading and its decision, kept because the reading keeps its expression. A number that no member of the box moves (a setting of the run) is a constant, not a bound.

And `Margin`'s doc sentence "A bound formed in `T`" (`HullBound`) should say it is for a bound whose every operand is a `T`; I did not check whether its allow-listed sites are all of that kind.

## What Ev has to decide

Little. The rule follows from DL5.2's row as ratified, DL5.3, and Ev's sentence on 9223; 10086 already applied it without a ruling. Because the added paragraph binds future work in a ratified page, it waits for sign-off, as one question: **"Is arithmetic with a bound in it always certification arithmetic, with `T` operands read by bracket and an `f64` result?"** On yes, groups 1 to 3 build as above. On no, the alternative to put is the sealed `Bound<V>`. Group 4 needs no ruling: the reach is a constant by the existing row, and storing an enclosure as an enclosure changes no ratified text that I found (`[tolerance.measure]` and D10 read the bracket's sign, which is unchanged); check `docs/DESIGN.md` for a sentence that names `volume_pad` before building.

## For the orchestrator

- Not checked: the 141 `Lever::length()` exits; `Sym`'s read of an opaque unknown; `editor-core`'s two `enclosure()` readers; Python's volume getter (it would read the enclosure's midpoint as an `f64` that leaves).
- The brief's count of 17 is 19 markers by its own grep (12 lever, 6 hull, 3 volume lines; two lines carry two lifts).
- Off the question: the lever row's 2026-12-13 note says `Interval`'s `chart_arm` embed is `Interval::from_f64`, a `concrete` site; on main it is `from_computed` marked `owed` (`within_band.rs`, `the_reader!`). Row and code disagree; it belongs on that row.
- Off the question: `projected_envelope` should be bounded `T: Certifies` whatever is decided here (premise 5).
- Sequencing only: group 4's two constants and the volume store can go before any answer.
