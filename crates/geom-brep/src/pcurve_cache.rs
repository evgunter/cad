//! **Pcurves as per-half-edge certified caches** (M5 PR 6; C4): the
//! chart-image cache
//! of an edge's certified 3-D carrier, certified **in meters through
//! the map**.
//!
//! This module owns the cache *value* and its certification gate; the
//! per-half-edge storage, the minting pass, and the face-level branch
//! walk live in `topo` (`topo::pcurves`), which is where half-edges,
//! faces, and loops exist.
//!
//! # What a pcurve is here (and what it is not)
//!
//! D2/OQ4 stand carrier-primary: the intensional description is
//! authoritative, the 3-D carrier is the authoritative *machinery*, and
//! a pcurve is a peer **cache** — never a peer of the description. A
//! [`PcurveCache`] is therefore constructible only through its
//! certifying doors ([`PcurveCache::certify`],
//! [`PcurveCache::admit_fit`],
//! [`PcurveCache::certify_projected`])
//! or from a cache one of them built (its fields are private), exactly as
//! [`crate::EdgeCurve`] is: an uncertified pcurve is unrepresentable.
//!
//! # The parameter contract (spec §2, D1 verbatim)
//!
//! **The pcurve's parameter IS the edge's carrier parameter** — the
//! `he_plus`-forward `t ∈ [t₀, t₁]` of [`crate::EdgeCurve::params`].
//! There is no re-parameterization and no per-face parameter flip in
//! storage: the traversal sense per face is *derived* from the
//! half-edge, never stored. Both half-edges of an edge therefore carry
//! pcurves over the same `[t₀, t₁]` in the same direction; what differs
//! between them is the *chart* (different faces, possibly different
//! surfaces) and, on a periodic chart, the **branch** (the seam case —
//! see `topo::pcurves`).
//!
//! This contract is why the stored form is [`Pcurve::Harmonic`] and not
//! either of PR 5's `pcurve` constructors. Both of those are
//! **locus**-exact but **parameter**-non-affine: the rational-quadratic
//! chain's parameter is the conic's rational one (its θ correspondence
//! is pinned only at 0, ½, 1 of each segment), and the fitted cylinder
//! graph's parameter is the PR 4 loop's chord-length parameter. Fed
//! through the map at the certification schedule, both land millimetres
//! from `C(tᵢ)` on ordinary metre-scale geometry — orders above any ε
//! this kernel runs at. `tests/pcurve_parameter_finding.rs` pins that
//! measurement rather than asserting it. See the report/PR description
//! for the deviation this justifies.
//!
//! # The certified statement (C4)
//!
//! `|S(P(t)) − C(t)| ≤ ε` — a **3-D displacement in metres** between
//! the surface-composed pcurve and the carrier cache over the whole
//! edge, bounded by an envelope whose own statement the certificate
//! NAMES ([`PcurveCertificate::statement`]), because the lanes do not
//! bound the same thing.
//!
//! - **Where `S ∘ P` has a closed form, the envelope alone is the
//!   certified statement.** For a [`Pcurve::Harmonic`] image it is the
//!   carrier's incidence with the chart plus the stored image's
//!   fidelity to the image re-derived from the carrier, both on the
//!   chart read as the rotation its frame holds
//!   ([`EnvelopeStatement::MapResidualClosedForm`]), so a minted row's
//!   identity is a theorem rather than a trig round trip. The shared
//!   [`crate::CERT_SAMPLES`] schedule is the closed-form tables'
//!   cross-check: it runs on the witness lane (a scalar whose
//!   [`geom_core::Witness`] is `Inexact`: `f64`, `Sym<f64>`, the
//!   driver's point witness) and as the property test
//!   `envelope_lemma_fuzz`, and not at a certifying scalar (`Interval`,
//!   `Sym<Interval>`), over a box or at a point alike.
//! - **On an analytic chart, a carrier with no closed-form image** (a
//!   spline carrier, a circle or a cylinder's or cone's line no class images)
//!   stores its projected
//!   image, the chart's own inverse applied to the carrier, and its
//!   envelope is again the whole certified statement
//!   ([`EnvelopeStatement::MapResidualProjected`], [`projected`]'s
//!   docs): exact, not a fit.
//! - **On a NURBS chart, where no closed form exists**, a fitted image's
//!   certificate is the displacement at the shared schedule plus a
//!   between-samples envelope over the same displacement, C2's limb-2
//!   composite hull against the chart alone
//!   ([`EnvelopeStatement::MapResidualComposite`]).
//!
//! **No UV-space tolerance appears in any certified statement or in any
//! message this module emits**: chart steps are implementation dials,
//! the map's local stretch is the lever arm, and a certification
//! quoting chart units would be dimensionally dishonest (C4; D4 ¶1
//! transposed).
//!
//! ## The between-samples limb, and why it is not a hull bound
//!
//! C2.2 requires a *sup-norm* statement, not a sampled max: between
//! samples is exactly where a cache lies. For the fitted rung that limb
//! is a control-coefficient hull bound (`geom_core::spline::compose`).
//! For the forms this PR mints it is **stronger and closed-form**: for
//! the harmonic (chart, carrier) pairs of the certified lane, both
//! `S ∘ P` and `C` lie in the four-dimensional function space
//! `span{1, cos t, sin t, t}` with **exactly computable coefficients**,
//! so the residual does too, and
//!
//! ```text
//! sup |D(t)| ≤ |Δ₀| + |Δ_a| + |Δ_b| + |Δ_l|·max(|t₀|, |t₁|)
//! ```
//!
//! is a certified sup bound over the *whole* span with nothing sampled.
//! On a periodic chart the `Δ`s are not formed from the image's angle:
//! the bound is the carrier's INCIDENCE with the chart, read off its
//! own coefficients, plus the image's FIDELITY to the one re-derived
//! from the carrier ([`EnvelopeStatement::MapResidualClosedForm`]
//! carries the lemma per chart arm). The same SHAPE of argument, in a different function space or
//! as an outright identity, is what every other closed-form lane here
//! states: the iso rungs' control-difference hull, the spiric cap's
//! `span{1, f, sin t}`, and the spiric wall's algebraic identity
//! ([`EnvelopeStatement`] names which sup each one bounds)
//! and nothing hulled — the envelope IS the between-samples limb, and
//! it is tighter in kind than a hull over an unknown polynomial (a hull
//! bound exists to bound what sampling cannot see; here nothing is
//! sampled). It is evaluated at `T`, so it is scalar-generic exactly
//! like every other residual in [`crate::certify`]: `f64` on the value
//! lane, a rigorous enclosure on the interval lane (C6/C9).
//!
//! A corollary worth stating, because it is the [`Pcurve`] type doing
//! the work rather than a check: within the certified family the
//! residual has four coefficients, and the nine-sample schedule
//! determines them — so a corruption that hides *between* samples is
//! **unrepresentable** here, not merely caught. The envelope catches
//! the rest (this module's `a_corrupted_pcurve_fails_typed` and
//! `the_envelope_dominates_a_dense_resampling` rows).
//!
//! One boundary on that corollary: certification admits an **ε-shell
//! around the family** in each image's real coefficients (a phase, a
//! free channel's four), so a pcurve in that shell is not exactly the
//! derivation's. The envelope's fidelity term carries that drift
//! explicitly — every coefficient's offset from the re-derived image,
//! metered at the chart's arm — so the stored bound dominates the true
//! sup for every input the gate admits, not merely for the
//! exact-in-family caches the minting lane produces. An angle's
//! windings are no part of the shell: they are integers, compared
//! exactly ([`PcurveCertifyError::WindingMismatch`]).
//!
//! # Domain validity (spec §3)
//!
//! A row certifies against its carrier and its chart alone, on **one
//! branch**: on a periodic chart the azimuth channel of a
//! [`Pcurve::Harmonic`] is a [`Channel::Angle`], a *single* stored phase
//! and an integer count of windings, so `phase + w·t` with `w ∈ {−1, 0,
//! 1}` on every closed-form table. There is no per-sample branch choice
//! to get wrong: the M2 PR 5 meridian finding ("nearest-previous
//! per-sample unwrapping is a bug") is generalized here by making the
//! wrong unwrap **unrepresentable** — a τ jump cannot be expressed. The
//! row's azimuth spans at most one period because its carrier's
//! interval does (the edge certificate's `IntervalSpan::Winding`,
//! [`crate::CertifyError::WindingExceeded`]) and its windings are at
//! most one per carrier period.
//!
//! No caller's window enters the certificate. A row is its placed
//! image (C4), and the same row a whole period over is a lifted copy,
//! which certification refuses as a row: check 4 reads the period as
//! its offset. Which lift (`α + kτ`) a half-edge's walk reads is the
//! loop's fact, decided in `topo::pcurves`: at each joint the walk
//! decides the deck element as an integer ([`Period::decide`]), with
//! half the step to the next orbit point as room (half a period, or a
//! quarter on a sphere, whose twin sits half a period over), and each
//! loop winds at most one period per channel. A joint's
//! 3-D coincidence is not a chart fact either: it follows from the two
//! rows' envelopes (check 4) and the edge certificate's pinning of each
//! carrier's ends to its vertices.
//!
//! # Consumers
//!
//! Wired here: the tier-3 validator's pcurve pass (`topo::validate`).
//! **Not** wired here, and named so nobody wonders: tessellation trim
//! loops and curved-face quadrature (M5 PR 11), SSI on trimmed faces
//! and native ℝ⁴ pcurve production (M5 PR 7), the census extension
//! (PR 12). Those are the hot-path consumers C4 cites as the reason to
//! store at all; until they land, a stored pcurve is exercised by its
//! certification and by nothing else.

pub use closed_bound::ClosedBoundRead;
pub use projected::ProjectedRead;
pub(crate) use projected::image_distance as projected_image_distance;
pub use spline_incidence::SplineChartRead;
use std::borrow::Cow;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_core::canonical_form::CanonicalSurface;
use geom_core::k_stats::{
    AttemptEnd, Ended, ProofSought, Replayable, decide, read_in_turn, run_replayable,
};
use geom_core::predicate::{Band, BandError};
use geom_core::spline::{Built, KnotVector, SpanLocate, SplineError};
use geom_core::{
    CertifiedEnclosure, Decide, Decided, Held, Indeterminate, InfSpeed, Margin, Point2, Point3,
    Real, Sign, SupSpeed, SupSpeedEnds, Vec2, Vec3, rounding_charge,
};

pub(crate) use geom::Window;
pub use geom::{ANGLE_WINDOW_START, Azimuth, LATITUDE_WINDOW_START};

use crate::certify::{CERT_SAMPLES, sample_param};
use crate::chart_cover::laps::NetClosure;
use crate::elliptic_wall::RoundWall;
use crate::harmonic::{harmonic_sup, harmonic_sup_held, harmonic_sup_scalar};
use crate::locus_certificate::Certified;
#[cfg(test)]
use crate::recourse::Reading;
use crate::recourse::{
    Decision, DoorCheck, Lever, ReadAt, RefusedArm, RefusedSide::StoredContradiction,
    SizedDecision, SpanDecision, Unsized,
};
use crate::ssi::{SsiDecision, SsiLimb};
use geom_core::ladder::{IdentityLadder, read_identity};

geom_core::decisions! {
    /// Whether a carrier, or a point, lies on a face's chart, one
    /// decision per kind of chart.
    pub enum ChartIncidence {
        /// A spline carrier, sampled over its span.
        Spline,
        /// A point against a spline chart.
        SplinePoint,
        /// A point against an analytic chart.
        Point,
        /// A carrier against an approximate offset chart.
        Approx,
        /// A carrier against a NURBS chart.
        Nurbs,
        /// A conic against a sphere.
        Sphere,
        /// A conic against a spheroid, by a bound under its distance.
        Spheroid,
        /// A conic against a torus.
        Torus,
        /// A conic against a sheet of a spindle torus.
        Spindle,
        /// A conic against a cylinder.
        Cylinder,
        /// A conic against an elliptic cylinder.
        EllipticCylinder,
        /// A conic against a plane.
        Plane,
        /// A conic against a cone.
        Cone,
        /// A line against its chart, at its farthest over the span.
        Line,
    }
}

geom_core::decisions! {
    /// How much of a conic is on the chart that an edge of it is on.
    pub enum ConicExtent {
        /// The conic leaves the chart past the edge's ends.
        SpanAlone,
    }
}

geom_core::decisions! {
    /// What makes a circle on a torus one of its Villarceau circles, and
    /// how it runs.
    pub enum VillarceauRead {
        /// The centre stands the minor radius off the torus's axis.
        Offset,
        /// The centre lies in the equator's plane.
        Equator,
        /// The circle's plane passes through the torus's centre.
        Plane,
        /// The circle's plane is tilted as a bitangent plane is.
        Tilt,
        /// The circle's radius is the major radius.
        Radius,
        /// The circle climbs the tube with or against its azimuth.
        TubeRate,
    }
}

geom_core::decisions! {
    /// Which class of chart image a line or a conic takes on an analytic
    /// chart, and the image's own readings.
    pub enum ChartClass {
        /// On a cylinder, the carrier's radial part moves.
        RadialMoving,
        /// A conic turns with or against the chart's frame.
        Orientation,
        /// A line is the ruling its anchor names.
        ConeRuling,
        /// Which nappe a ruling's origin lies on.
        ConeNappe,
        /// A circle's plane is square to the cone's axis.
        ConeAxial,
        /// A circle is centred on the cone's axis.
        ConeCentered,
        /// A circle's plane is square to the polar axis.
        SphereAxial,
        /// A circle is centred on the polar axis.
        SphereCentered,
        /// A circle's plane holds the polar axis and the sphere's
        /// centre.
        SphereMeridian,
        /// A meridian's start is off the pole.
        SpherePoleFrame,
        /// A meridian climbs or falls at its start.
        SpherePolarRate,
        /// A frame axis tells which side of the polar axis a meridian
        /// starts on.
        SphereMeridianFrame,
        /// The side of the polar axis a meridian's fixed azimuth lies
        /// on.
        SphereMeridianSide,
        /// A circle's plane is square to the torus's axis.
        TorusAxial,
        /// A circle is centred on the torus's axis.
        TorusCentered,
        /// A circle's plane holds the torus's axis.
        TorusMeridian,
        /// A meridian circle runs with or against the tube angle.
        TorusMeridionalRate,
        /// A circle is a cross-section of the cylinder.
        CylinderAxial,
    }
}

geom_core::decisions! {
    /// Where a chart image stands on its chart, and what a certified one
    /// covers.
    pub enum PlacementRead {
        /// A copy of the image is the one the kernel stores.
        ChartPlacement,
        /// A certified span holds the span asked about, step by step.
        SpanCovered,
        /// The end of its closed `u` domain that an image stands at.
        ImageAtU,
        /// The end of its closed `v` domain that an image stands at.
        ImageAtV,
    }
}

geom_core::decisions! {
    /// What an iso-line or iso-arc image states of its carrier and of the
    /// chart line it runs along.
    pub enum IsoImageRead {
        /// The turn a chart column's arc weight states is no zero
        /// turn.
        ArcWeight,
        /// The edge's span lies in the image's arc.
        ArcSpan,
        /// The arc row's turn picks its branch.
        ArcBranch,
        /// The arc row runs with or against its carrier.
        ArcRowDirection,
        /// The fixed channel sits on a boundary of the chart's
        /// domain.
        Boundary,
        /// The moving `v` channel moves over the span.
        AxisV,
        /// The moving `u` channel moves over the span.
        AxisU,
        /// The fixed channel lies inside the chart's domain.
        Domain,
        /// The image runs the column forward or back.
        SeamSense,
        /// A gap past an end is closed.
        Inside,
    }
}

geom_core::decisions! {
    /// Whether a spline chart's net closes on itself, or stands open.
    pub enum ChartClosure {
        /// The two `u` boundary columns are one.
        UClosed,
        /// The two `v` boundary rows are one.
        VClosed,
        /// Some matched pair of the two `u` boundary columns' control
        /// points stands apart.
        UOpen,
        /// Some matched pair of the two `v` boundary rows' control points
        /// stands apart.
        VOpen,
    }
}

geom_core::decisions! {
    /// What a spiric image states of its carrier and of the torus whose
    /// chart holds it.
    pub enum SpiricImageRead {
        /// The image's copy of the major radius is the carrier's.
        Major,
        /// The image's copy of the minor radius is the carrier's.
        Minor,
        /// The image's copy of the plane's offset is the carrier's.
        Offset,
        /// The wall image's sense is `±1`.
        Sense,
        /// The chart's torus is centred where the carrier's is.
        ChartCenter,
        /// The chart's major radius is the carrier's.
        ChartMajor,
        /// The chart's minor radius is the carrier's.
        ChartMinor,
        /// The chart's axis is parallel to the carrier's.
        ChartTilt,
        /// The chart's torus is the other of the two that hold the
        /// section.
        ChartOther,
        /// A minted image's chart axis is parallel to the carrier's.
        ChartAxis,
        /// A minted image's chart is centred where the carrier's
        /// torus is.
        MintCenter,
    }
}

geom_core::decisions! {
    /// What a focal-section image states of its carrier.
    pub enum FocalSectionRead {
        /// The section runs with or against the chart's azimuth.
        Sense,
        /// `1 − |β|`: the true-anomaly map is free of its cut.
        Beta,
        /// The tube angle's rate is a whole turn.
        TubeRate,
    }
}

geom_core::decisions! {
    /// Check 4 of a pcurve certificate: the envelope between the carrier
    /// and its image.
    pub enum EnvelopeRead {
        /// One term fits the band on its own, which names the term a
        /// refused envelope failed by.
        Term,
        /// The whole envelope is zero.
        Envelope,
        /// The term a refused envelope names has no twin that ties
        /// it.
        FidelityTwin,
        /// A net's bound decided apart from zero on both sides of its
        /// limit.
        NetBoundStraddle,
        /// The carrier's distance from its mapped image at a station.
        MapResidual,
    }
}

geom_core::decisions! {
    /// Check 2 of a pcurve certificate: the edge's parameter interval,
    /// metered into metres.
    pub enum PcurveInterval {
        /// The interval has a positive speed to be metered at.
        Meter,
        /// The interval runs forward.
        Forward,
    }
}

/// **One chart coordinate of a harmonic image** ([`Pcurve::Harmonic`]).
///
/// An angle of a periodic chart and a coordinate with no period are
/// different kinds of thing, so they are different variants: the
/// angle's slope is not a number the row holds but a whole number of
/// windings, structure a certificate compares exactly (C4, "windings
/// are integers counted in the channel's period"). The variant a
/// chart's coordinate takes is the chart's: `u` is an angle on every
/// periodic chart, `v` on a sphere and a torus, and neither on a plane
/// (certification refuses a row whose channels are not its chart's,
/// [`PcurveCertifyError::ChannelKindMismatch`]). A conic's coordinate on
/// a plane is a [`Channel::Along`]: the conic's own height along that
/// coordinate's axis, a polynomial along the conic about the point it
/// stores ([`geom::ConicPoly`]), so the image is held as the conic is. A
/// conic's axial coordinate on a cylinder is still a [`Channel::Free`]
/// about its centre
/// (`work/curve/the-periodic-charts-certified-lane-reads-a-conics-harmonic-about-its-centre.md`).
#[derive(Clone, Copy, Debug)]
pub enum Channel<T: Real> {
    /// An angle of a periodic chart, `phase + w·t`: the image advances
    /// `w` whole periods of the chart's channel per period of its
    /// carrier ([`angle_rate`]).
    Angle {
        /// The angle at `t = 0`.
        phase: T,
        /// The windings `w`, whole periods per carrier period.
        winding: i32,
    },
    /// A coordinate with no period, `c + a·cos t + b·sin t + l·t`.
    Free {
        /// The constant term.
        c: T,
        /// The `cos t` coefficient.
        a: T,
        /// The `sin t` coefficient.
        b: T,
        /// The linear coefficient.
        l: T,
    },
    /// A conic's coordinate with no period: its height along the
    /// coordinate's axis, `F(t)` of degree one about the point the conic
    /// stores ([`geom::Position::height`]), read through the polynomial
    /// ([`geom::ConicPoly::at`]) and never restated about the centre.
    Along(HeightAlong<T>),
}

/// The polynomial a [`Channel::Along`] holds. Minted of degree one; a
/// row of another degree is refused at certification
/// ([`check_channels`]).
pub type HeightAlong<T> = geom::ConicPoly<T>;

/// `(p, q)`, the `cos t` and `sin t` coefficients of a first-degree
/// polynomial along a conic, which read no position
/// ([`geom::ConicPoly::pair`]).
fn along_rates<T: Real>(f: &HeightAlong<T>) -> (T, T) {
    f.pair()
}

impl<T: Real> Channel<T> {
    /// An angle with no windings: a constant azimuth or polar angle.
    pub fn fixed_angle(phase: T) -> Self {
        Channel::Angle { phase, winding: 0 }
    }

    /// A constant coordinate with no period.
    pub fn constant(c: T) -> Self {
        Channel::Free {
            c,
            a: T::zero(),
            b: T::zero(),
            l: T::zero(),
        }
    }

    /// **The channel's four coefficients `(c, a, b, l)` of
    /// `c + a·cos t + b·sin t + l·t`, restated about the centre**: an
    /// angle's are its phase, two structural zeros and its windings' rate
    /// ([`angle_rate`]); a conic's ([`Channel::Along`]) constant is its
    /// height at the conic's centre ([`geom::ConicPoly::centre_constant`]):
    /// the stored centre's, as formed, on a conic held at its centre, and
    /// derived, rounded at the semi-axes' scale, on one held on its arc. A
    /// datum of
    /// the whole image for a reporter or a mint, never a decision's
    /// (gated: `clippy.toml`); a reading of the image is [`Self::at`]
    /// and [`Self::rates`].
    pub fn coefficients(self) -> [T; 4] {
        match self {
            Channel::Along(f) => {
                let (p, q) = along_rates(&f);
                [f.centre_constant(), p, q, T::zero()]
            }
            channel => channel.stated_coefficients(),
        }
    }

    /// **The coefficients a channel states**, `(c, a, b, l)`: an
    /// angle's ([`Self::coefficients`]) or a free channel's; `None` for a
    /// conic's ([`Channel::Along`]), which states none about the centre.
    pub fn stated(self) -> Option<[T; 4]> {
        match self {
            Channel::Angle { phase, winding } => {
                Some([phase, T::zero(), T::zero(), angle_rate(winding)])
            }
            Channel::Free { c, a, b, l } => Some([c, a, b, l]),
            Channel::Along(_) => None,
        }
    }

    /// [`Self::stated`] where the chart holds no conic's channel (every
    /// periodic chart, checked before its readers run).
    fn stated_coefficients(self) -> [T; 4] {
        self.stated().unwrap_or_else(|| {
            unreachable!(
                "check_channels holds a conic's channel to a plane, focal_section_identity a \
                     tube angle to a free channel"
            )
        })
    }

    /// **The rates `(a, b, l)`** of `cos t`, `sin t` and `t`: no
    /// position enters them, so a conic's are its polynomial's
    /// ([`Channel::Along`]) and an angle's its windings' rate.
    pub fn rates(self) -> [T; 3] {
        match self {
            Channel::Angle { winding, .. } => [T::zero(), T::zero(), angle_rate(winding)],
            Channel::Free { a, b, l, .. } => [a, b, l],
            Channel::Along(f) => {
                let (p, q) = along_rates(&f);
                [p, q, T::zero()]
            }
        }
    }

    /// **The coordinate at the carrier parameter `t`**, a conic's read
    /// from the point it stores ([`geom::ConicPoly::at`]). Fixed
    /// evaluation order (D9).
    pub fn at(self, t: T) -> T {
        match self {
            Channel::Angle { phase, winding } => phase + angle_rate::<T>(winding) * t,
            Channel::Free { c, a, b, l } => {
                let (s, k) = t.sin_cos();
                c + a * k + b * s + l * t
            }
            Channel::Along(f) => f.at(t),
        }
    }

    /// The channel translated by `s`: an angle's phase, a free
    /// channel's constant, a conic's polynomial. Total: a translation
    /// touches no winding.
    #[must_use]
    pub fn shifted(self, s: T) -> Self {
        match self {
            Channel::Angle { phase, winding } => Channel::Angle {
                phase: phase + s,
                winding,
            },
            Channel::Free { c, a, b, l } => Channel::Free { c: c + s, a, b, l },
            Channel::Along(f) => Channel::Along(f.shifted(s)),
        }
    }

    /// The windings of an angle channel; `None` on a free one.
    pub fn winding(self) -> Option<i32> {
        match self {
            Channel::Angle { winding, .. } => Some(winding),
            Channel::Free { .. } | Channel::Along(_) => None,
        }
    }

    /// The channel under `x ↦ ±x (+ shift)` ([`AxisMap`]): an angle's
    /// windings flip with a reflection, and its phase and a free
    /// channel's constant take the shift. The one place a reflection
    /// touches a winding.
    ///
    /// `None` where a reflection meets a count with no negation in
    /// `i32` (`i32::MIN`): no count is invented for it.
    pub fn mapped(self, map: AxisMap<T>) -> Option<Self> {
        let lin = |x: T| if map.flip { -x } else { x };
        Some(match self {
            Channel::Angle { phase, winding } => Channel::Angle {
                phase: map.point(phase),
                winding: if map.flip {
                    winding.checked_neg()?
                } else {
                    winding
                },
            },
            Channel::Free { c, a, b, l } => Channel::Free {
                c: map.point(c),
                a: lin(a),
                b: lin(b),
                l: lin(l),
            },
            Channel::Along(f) => {
                let f = if map.flip {
                    f.scaled(T::zero() - T::one())
                } else {
                    f
                };
                Channel::Along(map.shift.map_or(f, |s| f.shifted(s)))
            }
        })
    }
}

/// **A winding as a slope**: `winding` whole periods of the chart's
/// angle per period of its carrier, read through the two periods it is
/// counted in ([`Period::rate`]). Both periods are `τ` here, by
/// assumption rather than read: every analytic chart's angle has period
/// `τ` (the spline charts carry no harmonic image), and so does every
/// carrier with a harmonic form (a circle, an ellipse; a line winds 0).
/// A channel holds no chart, so there is no chart `Period` to read at
/// this site; a chart whose angle had another period would have to pass
/// its own.
pub fn angle_rate<T: Real>(winding: i32) -> T {
    let tau = Period::angle();
    tau.rate(winding, tau)
}

/// **One chart axis's map**, `x ↦ ±x (+ shift)`: the maps a chart's
/// rows take, one axis at a time — a whole-period branch translation,
/// a reflection, and the sphere involution's half-turn and mirror. An
/// axis map keeps an angle an angle, which a general affine map of the
/// chart would not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisMap<T> {
    /// Whether the axis is reflected.
    pub flip: bool,
    /// The translation after the reflection, if any: `x + s`, or
    /// `s − x` when reflected.
    pub shift: Option<T>,
}

impl<T: Real> AxisMap<T> {
    /// The identity.
    pub fn identity() -> Self {
        Self {
            flip: false,
            shift: None,
        }
    }

    /// `x ↦ x + s`.
    pub fn shift(s: T) -> Self {
        Self {
            flip: false,
            shift: Some(s),
        }
    }

    /// `x ↦ −x`.
    pub fn reflect() -> Self {
        Self {
            flip: true,
            shift: None,
        }
    }

    /// `x ↦ s − x`.
    pub fn reflect_about(s: T) -> Self {
        Self {
            flip: true,
            shift: Some(s),
        }
    }

    /// The map on a coordinate.
    pub fn point(self, x: T) -> T {
        match (self.flip, self.shift) {
            (false, None) => x,
            (false, Some(s)) => x + s,
            (true, None) => -x,
            (true, Some(s)) => s - x,
        }
    }

    /// The map's linear part on a displacement.
    pub fn vector(self, x: T) -> T {
        if self.flip { -x } else { x }
    }
}

/// **A map of the chart, axis by axis** ([`Pcurve::map_affine`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartMap<T> {
    /// The first axis.
    pub u: AxisMap<T>,
    /// The second axis.
    pub v: AxisMap<T>,
}

impl<T: Real> ChartMap<T> {
    /// The sphere chart's involution `(u, v) ↦ (u + π, π − v)`:
    /// `S(u + π, π − v) = S(u, v)` on a sphere and on a spheroid
    /// ([`Surface::closes_over_poles`]), so every image there has this
    /// second name, its twin.
    pub fn sphere_involution() -> Self {
        Self {
            u: AxisMap::shift(T::pi()),
            v: AxisMap::reflect_about(T::pi()),
        }
    }

    /// Whether the map reflects either axis.
    pub fn reflects(self) -> bool {
        self.u.flip || self.v.flip
    }

    /// The map on a chart point.
    pub fn point(self, p: Point2<T>) -> Point2<T> {
        Point2::new(self.u.point(p.x), self.v.point(p.y))
    }

    /// The map's linear part on a chart displacement.
    pub fn vector(self, d: Vec2<T>) -> Vec2<T> {
        Vec2::new(self.u.vector(d.x), self.v.vector(d.y))
    }
}

/// Why [`Pcurve::map_affine`] has no image of a row under a map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartMapRefusal {
    /// A reflection met a spiric wall image, which rides one sense on
    /// both channels.
    WallReflected,
    /// A reflection met an angle channel whose count has no negation in
    /// `i32`.
    WindingUnnegatable,
    /// The map met a fitted image ([`Pcurve::Fitted`]): an admitted
    /// value, which nothing maps (`geom-core` README, DL5.3). Its body
    /// keeps it as admitted or fits it again through its door.
    Admitted,
}

/// A pcurve: the 2-D chart image of an edge's carrier, parameterized by
/// **the carrier's own parameter** (module docs).
///
/// The closed enum is the D3 shape: a new variant is a
/// compiler-guided edit at every dispatch site, and the count is
/// deliberately not written here — a number in prose is a second,
/// unchecked copy of something the compiler already knows.
///
/// # What separates them
///
/// [`Pcurve::Harmonic`] is the closed-form image of the C5 table's
/// (chart, carrier) pairs: exact in the four-dimensional space
/// `span{1, cos t, sin t, t}`, with an envelope that is a *closed-form
/// sup bound* over the whole span and nothing sampled.
///
/// [`Pcurve::Fitted`] and [`Pcurve::General`] are the net rungs: a 2-D
/// NURBS chart image on the carrier's own parameter, on a spline chart,
/// certified by the fitted lane's four checks, whose between-samples
/// obligation is discharged by the **C2.2 control-hull machinery** in
/// `geom_brep::ssi::certify` (see [`PcurveCertificate::statement`] for
/// the sup-norm each lane bounds, and [`crate::FittedLane`] for which
/// scalars hold the lane). They are `Surface::Approx` beside
/// `Surface::Nurbs`, one dimension down, and they differ by what the net
/// is. A `Fitted` net is a **fit**: a proposal, one of many nets that
/// would serve, held as its door admitted it ([`Real::Admits`]), with no
/// values at a dual; only [`PcurveCache::admit_fit`] makes one, and
/// nothing maps one (`geom-core` README, DL5.3). A `General` net is
/// **stated**: a curve in UV a description, a construction or a stored
/// row states, which is data at every scalar.
///
/// A dual holds no fit: its `Fitted` arm holds a type with no values
/// (the type's own, and `geom_core::admit_net`'s doctests show the door
/// returns none at a dual):
///
/// ```compile_fail,E0308
/// use std::sync::Arc;
/// fn held(net: Arc<geom::NurbsCurve2<geom_core::Dual64>>) {
///     let _ = geom_brep::Pcurve::<geom_core::Dual64>::Fitted(net);
/// }
/// ```
///
/// **What the type holds, and what it does not.** The map of a fit's net
/// cannot be held as a fit, since the arm takes only what the fitted
/// lane's door admitted (the doctest below: a moved net does not compile
/// as `Fitted`), and each chart map and scalar crossing refuses a fit
/// ([`Pcurve::translate`], [`Pcurve::map_affine`], [`Pcurve::walk`]).
/// The type does NOT hold the converse: a fit's net, read through
/// [`Pcurve::net`] and moved, compiles as a `General`. That a `General`
/// holds only a stated net is held by two things outside the type: the
/// lane's door ([`PcurveCache::admit_fit`]) is the one maker of a fit and
/// the one caller of the net admission, which
/// `scripts/gates/from-computed-sites.sh` holds to its census; and every
/// reader that builds a net image from a fit's says at its site why it is
/// a reading no body stores (clearance's certificate chart curve, the
/// tests' fixtures).
///
/// ```compile_fail,E0271
/// use std::sync::Arc;
/// fn moved(p: &geom_brep::Pcurve<f64>) -> Option<geom_brep::Pcurve<f64>> {
///     let net = p.net()?;
///     Some(geom_brep::Pcurve::Fitted(Arc::new(
///         net.map_points(|q| geom_core::Point2::new(q.x + 1.0, q.y)),
///     )))
/// }
/// ```
///
/// A reader is written for every scalar, a dual's arm unreachable:
///
/// ```
/// fn reads<T: geom_core::Real>(p: &geom_brep::Pcurve<T>) -> bool {
///     matches!(p, geom_brep::Pcurve::Fitted(_))
/// }
/// let _ = reads::<geom_core::Dual64>;
/// let _ = reads::<f64>;
/// ```
///
/// [`Pcurve::IsoLine`] (M6-3) and [`Pcurve::IsoArc`] (M8-3) are the two
/// NURBS-chart iso rungs: both images are exactly straight in UV,
/// and they are separate variants because their MOVING CHANNEL differs
/// — `IsoLine`'s is the carrier's own parameter, `IsoArc`'s is the
/// chart's rational-quadratic Bézier parameter, related to the arc
/// angle by a transcendental piecewise map. Each variant's own docs
/// carry the derivation.
///
/// **Not `Copy`.** Three variants carry heap payloads — `Fitted` and
/// `General` an `Arc<NurbsCurve2>` each, `IsoArc` a `Vec`-backed
/// [`geom_core::spline::KnotVector`] — so [`Pcurve`] and
/// [`PcurveCache`] are `Clone` only, and any one of them alone is
/// enough for that. Removing one does not make the enum `Copy`.
#[derive(Clone, Debug)]
pub enum Pcurve<T: Real> {
    /// The closed-form chart image, one [`Channel`] per chart
    /// coordinate: `P(t) = (u(t), v(t))`.
    ///
    /// A coordinate that is an angle of a periodic chart (the azimuth
    /// on every periodic chart, and the second angle on a sphere or a
    /// torus) is a [`Channel::Angle`]: a phase and a whole number of
    /// windings, structure the row stores and certification compares
    /// exactly (C4). A conic's coordinate on a plane is its height along
    /// the chart's axis, held as the conic is ([`Channel::Along`]); every
    /// other coordinate is a [`Channel::Free`]
    /// `c + a·cos t + b·sin t + l·t`. That covers every (chart,
    /// carrier) pair the C5 table mints: a rim circle on its cylinder
    /// chart (`u` winding `β`, `v` constant), a seam or meridian line
    /// (`u` winding 0, `v` linear), a tilted-section conic on its
    /// cylinder chart (`u` winding `β`, `v` the sinusoid, about the
    /// conic's centre until
    /// `work/curve/the-periodic-charts-certified-lane-reads-a-conics-harmonic-about-its-centre.md`
    /// lands), the cone, sphere and torus rims and meridians, a conic
    /// on a plane chart (its two heights), and a line on one (both
    /// channels free: the chart map is affine, so the line's own
    /// `{1, t}` form maps through coefficient by coefficient). Which
    /// channels a chart and a carrier take is [`check_channels`]'s one
    /// rule.
    Harmonic {
        /// The first chart coordinate.
        u: Channel<T>,
        /// The second chart coordinate.
        v: Channel<T>,
    },
    /// The **fitted** chart image: a fit on a spline chart, the net the
    /// fitted lane proposed and its door admitted
    /// ([`PcurveCache::admit_fit`]), held as that door holds it. It
    /// has no values at a dual. A reader reads it as admitted
    /// ([`Pcurve::net`]), and one that decides about the model from it
    /// carries the row's envelope or refuses as the lane's frontier
    /// (DL5.2). Nothing maps it: a body keeps it, clones it, or fits it
    /// again; on another sheet it is read beside its deck element, and at
    /// another scalar read where that scalar certifies.
    Fitted(T::Admits<Arc<NurbsCurve2<T>>>),
    /// The **stated** curve in UV (U2's `General` arm): a 2-D NURBS chart
    /// image on the carrier's own parameter that a description, a
    /// construction or a stored row states, data at every scalar. It
    /// certifies at the fitted grade, through the fitted lane's four
    /// checks ([`PcurveCache::certify_stated_image`]), because the grade
    /// is a statement about what was measured; what differs from
    /// [`Pcurve::Fitted`] is what the net is, a statement rather than a
    /// proposal, which is why a refusal of a stated net is its own term
    /// and a fit's is the lane's gap ([`minted_refusal`]).
    General(Arc<NurbsCurve2<T>>),
    /// The **exact iso line in UV**: a row or a column of a NURBS chart
    /// (M6-3), stated as the chart line it lies on and one map along it,
    /// `P(t) = line.point(at0 + rate·t)`.
    ///
    /// **The held line is structure.** `line` says which chart
    /// coordinate the image holds fixed and the one value it holds it
    /// at, exact where a mint placed it (a boundary row's `v = 1`, a
    /// seam's `u = 0`); the map moves the other coordinate over the
    /// edge's parameter. So "this image is a row" is the variant's
    /// answer, never a zero read off a slope, a diagonal line of the
    /// chart is unwritable, and the image states no ends: where a row
    /// meets a column the corner is the meet of the two held values
    /// (`topo`'s `Lift::joint_point`), exact wherever both are, and
    /// anywhere else an end is the map's value there, which at an
    /// enclosure scalar encloses it (a rim whose span is a computed
    /// length `L` moves at `1/L`, and `(1/L)·L` encloses `1` without
    /// being it).
    ///
    /// Every loft/sweep wall boundary stores this form: wall–wall seams
    /// as columns, cap–wall rims as rows (the definitional payoff: no
    /// fit anywhere). A column may sit on an INTERIOR column of its
    /// chart (a chart wider than the face it trims): the certificate's
    /// hull then rests on the de Boor collapse rather than a boundary
    /// row, and the variant is the same one — nothing reads "boundary"
    /// off it.
    IsoLine {
        /// The chart line the image lies on.
        line: ChartLine<T>,
        /// The moving coordinate at `t = 0`.
        at0: T,
        /// The moving coordinate's rate over the edge's parameter
        /// (constant).
        rate: T,
    },
    /// The **circular-ARC rim** on a NURBS chart (M8-3): the chart
    /// image is again an exact straight line in UV — the boundary
    /// column `v = 0`/`v = 1` — but the moving channel is the chart's
    /// own **rational-quadratic Bézier parameter**, not the arc angle
    /// the carrier is parameterized by. That mismatch is the whole
    /// reason this is a variant and not an [`Pcurve::IsoLine`], and it
    /// is exactly the arm M6-3 banked.
    ///
    /// # The map, derived
    ///
    /// One sub-arc of angle `h` is the rational quadratic with weights
    /// `(1, cos(h/2), 1)` whose middle control point is the tangent
    /// intersection. Writing `φ` for the angle measured from the
    /// sub-arc's MID-angle and `s ∈ [0, 1]` for its Bézier parameter,
    /// the standard identity is
    ///
    /// ```text
    /// φ = 2·arctan( (2s − 1)·tan(h/4) )   ⟺   s = ½ + tan(φ/2) / (2·tan(h/4))
    /// ```
    ///
    /// (check: `s = 1` gives `φ = h/2`). With `m` uniform sub-arcs the
    /// chart parameter is `g = (k + s)/m`, `k` the sub-arc index — so
    /// the map is **transcendental and piecewise**, representable by
    /// none of the other three variants. The turn's sign cancels
    /// (`tan(σx/2)/tan(σh/4) = tan(x/2)/tan(h/4)`), which is why
    /// nothing here carries one.
    ///
    /// # Why this stays `T`-generic
    ///
    /// The sub-arcs are uniform *by construction*, so their
    /// breakpoints on the NORMALIZED carrier parameter
    /// `τ = (t − t0)/angle` are pure `f64` structure — `breaks` below.
    /// Locating `k` is then [`geom_core::spline::SpanLocate`] plus
    /// `enclosure_hull`, the same mechanism [`Pcurve::Fitted`] already
    /// uses to stay sound at interval scalars.
    IsoArc {
        /// The chart line the image lies on: the boundary row or column
        /// the arc rim runs along, held as structure as an
        /// [`Pcurve::IsoLine`]'s is.
        line: ChartLine<T>,
        /// The moving coordinate at the arc's start (`g = 0`).
        g0: T,
        /// The moving coordinate's displacement over the WHOLE arc
        /// (`g: 0 → 1`).
        gd: T,
        /// The carrier parameter at `g = 0`.
        t0: T,
        /// The arc's total turn: the image's arc is
        /// `[t0, t0 + angle]`, the whole boundary row, and its edge's
        /// span lies in it (a built rim's span is the arc; an edge
        /// covering part of the row, such as a split rim's child, keeps
        /// the row's arc). Always POSITIVE on a certified cache — check
        /// 2 refuses a non-forward interval and a span outside the arc
        /// (`IsoImageRead::ArcSpan`) — so the map's own sign cancellation
        /// (variant docs) never has a sign to carry.
        angle: T,
        /// Sub-arc breakpoints on `τ ∈ [0, 1]`: a uniform clamped
        /// degree-1 knot vector with one span per sub-arc.
        breaks: KnotVector,
        /// The row's end weights at the sub-arc joints, in the image's
        /// own order (`g = 0` first), where they are not one constant:
        /// a row stated `w₀, w₁, w₂, …` with `w₀ ≠ w₂` is the same arc
        /// as `1, w₁/√(w₀w₂), 1, …` read through a Möbius change of its
        /// parameter, `σ = λs / (λs + 1 − s)` on each sub-arc with
        /// `λ = √(eₖ/eₖ₊₁)` ([`iso_arc_g`]). Empty for a row at one end
        /// weight, where `σ = s`. Copied off the row's held weights, and
        /// compared to them exactly by the certificate.
        ends: Box<[T]>,
    },
    /// The **exact chart image of a [`geom::Curve3::Spiric`]** on the
    /// charts a spiric lies on — the plane of its own cutting section,
    /// and the two tori that hold the section: the one it sections and
    /// that torus's mirror through the cutting plane. Data-free: `major`, `minor`
    /// and `offset` are the CARRIER's own three scalars, copied so the
    /// image evaluates from `t` alone like every other variant, and
    /// there is no fitted net anywhere.
    ///
    /// The one function both images are built from is the carrier's
    /// own radial half-width
    /// `f(t) = √((R + r·cos t)² − d²)` ([`geom::spiric_radial`], the
    /// single spelling of the radicand): on the CAP the chart image is
    /// the affine chart's coordinates of `c + n·d + m·f(t) + a·r·sin t`
    /// with `n·d` folded into the constant term, and on the WALL the
    /// chart azimuth is `u₀ + σμ·atan2(f(t), d)` while the minor angle
    /// IS the parameter (`σ` the axis sign, `μ` the [`WallTorus`]'s). `f > 0` everywhere in the two-oval regime
    /// `|d| < R − r`, so `atan2(f, d) ∈ (0, π)` is smooth in `t`, never
    /// crosses `atan2`'s cut and never winds — which is why the
    /// azimuth channel needs no branch datum beyond its constant.
    ///
    /// **Why a variant and not a [`Pcurve::Fitted`] net.** Both images
    /// are closed forms of the carrier's own parameter, and the
    /// certified statement they support is an ALGEBRAIC IDENTITY
    /// ([`EnvelopeStatement::SpiricIdentity`] for the wall, the
    /// `span{1, f, sin}` closed form for the cap) rather than a bound
    /// on a fitting error: a fitted image certifies only to its fit,
    /// while these images are exact.
    Spiric {
        /// The carrier's major radius `R` (metres).
        major: T,
        /// The carrier's minor radius `r` (metres).
        minor: T,
        /// The carrier's signed plane stand-off `d` (metres).
        offset: T,
        /// Which chart kind this image is on (and, on a torus, which
        /// of the two tori), with its own chart-space coefficients.
        image: SpiricImage<T>,
    },
    /// The **exact chart image of a focal section**: a conic on a
    /// cone or torus chart whose projection onto the plane normal to
    /// the chart's axis is an ellipse with the AXIS AT A FOCUS. Two
    /// carriers have one: a plane×cone section ellipse on its cone, and
    /// a Villarceau circle on its torus.
    ///
    /// ```text
    /// u(t) = u0 + sense·(E + 2·atan2(β·sin E, 1 − β·cos E)),  E = t − t0
    /// v(t) = the second channel at t
    /// ```
    ///
    /// on the carrier's own parameter `t` (the conic's eccentric
    /// anomaly, measured from the vertex at `t0`).
    ///
    /// # The azimuth
    ///
    /// The projection's focus is on the axis, so the chart azimuth is
    /// the projected ellipse's true anomaly while `E` is its eccentric
    /// anomaly. Kepler's relation between the two, written cut-free, is
    /// `ν = E + 2·atan2(β·sin E, 1 − β·cos E)` with
    /// `β = e / (1 + √(1 − e²))` for the projection's eccentricity `e`,
    /// SIGNED: positive when the vertex at `E = 0` is the one nearer
    /// the axis. `|β| < 1`, so `1 − β·cos E > 0` and the `atan2` never
    /// reaches its cut; `ν` is strictly increasing, which is why the
    /// azimuth needs no branch datum beyond `u0`. At `β = 0` this is
    /// a rim's or parallel's `u0 + sense·E`.
    ///
    /// # The two instances
    ///
    /// - **Cone section**: the slant is the axial height over `cos α`,
    ///   a linear functional of the point, so `v` is first-degree along
    ///   the section: held as the section is, about the point it stores
    ///   ([`Channel::Along`], the height polynomial
    ///   [`geom::Position::height`] over `cos α`). `t0` is the vertex
    ///   the section's major frame names. On the cone the distance from the axis is
    ///   `tan α` times the height, affine on the cutting plane — the
    ///   focus–directrix property that puts the axis at a focus.
    /// - **Villarceau circle**, the second channel `v0 + vl·t`
    ///   ([`Channel::Free`], `vl = ±1`): the circle
    ///   of radius `R` centred `r` from the torus centre along `d̂ ⊥`
    ///   the axis, in the plane through the torus centre that holds `d̂`
    ///   and is tilted `asin(r/R)` off the equator. Its projection has
    ///   semi-major `R` and focal distance `r`, so its distance from
    ///   the axis is `R + r·cos E` measured from the vertex `t0` farthest
    ///   from the axis, `β = −r/(R + √(R² − r²))`, and the tube angle is
    ///   `v = vl·(t − t0)` exactly: `R + r·cos v` is that distance and
    ///   `r·sin v` the height.
    ///
    /// Every field is read off the carrier and the chart: no fit, and
    /// the image evaluates at every scalar.
    ///
    /// **Why a variant and not a [`Pcurve::Fitted`] net**: the image is
    /// a closed form of the carrier's own parameter, and its check-4
    /// statement is closed form too (`run_focal_section_checks`) —
    /// whereas a fitted image on a cone or torus chart has no
    /// certificate, since the chart's meters composite needs a root.
    FocalSection(FocalImage<T>),
    /// The **projected image** of a carrier with no closed-form image on
    /// an analytic chart — a spline carrier, or a circle on a sphere
    /// that is neither a parallel nor a meridian: the chart's own
    /// inverse applied to the carrier, `P(t) = ψ(C(t))`, evaluated from
    /// the carrier written in the chart's frame on one `atan2` branch
    /// per piece. Exact, not a fit; its envelope bounds the
    /// displacement over the whole span as the carrier's distance from
    /// the chart plus the stored data's fidelity to the carrier
    /// ([`EnvelopeStatement::MapResidualProjected`];
    /// `pcurve_cache::projected`'s docs carry the channels and the
    /// lemma). Boxed: it is the largest image by far, and every
    /// stored row would otherwise pay for it.
    Projected(Box<ProjectedImage<T>>),
}

/// The azimuth channel of a [`Pcurve::FocalSection`] image (variant
/// docs), at the eccentric anomaly `e = t − t0`.
fn focal_section_azimuth<T: Real>(u0: T, beta: T, sense: T, e: T) -> T {
    let (s, c) = e.sin_cos();
    // atan2: chart — the chart's own closed form
    let lead = (beta * s).atan2(T::one() - beta * c);
    u0 + sense * (e + lead + lead)
}

/// The chart box of a [`Pcurve::FocalSection`] image over `[t0, t1]`:
/// the azimuth's endpoint hull (it is monotone) and the second
/// channel's harmonic box.
fn focal_section_span_box<T: SpanLocate>(image: &FocalImage<T>, t0: T, t1: T) -> ChartWindow<T> {
    let second = channel_span(image.second, t0, t1);
    let (ua, ub) = (image.azimuth(t0), image.azimuth(t1));
    ChartWindow {
        u_min: ua.min(ub),
        u_max: ua.max(ub),
        v_min: second.0,
        v_max: second.1,
    }
}

/// The data of a [`Pcurve::FocalSection`] image: the azimuth's four
/// numbers and the second channel, read as the variant's docs state.
#[derive(Clone, Copy, Debug)]
pub struct FocalImage<T: Real> {
    /// The chart azimuth at the vertex, `E = 0`.
    pub u0: T,
    /// The carrier parameter at the vertex.
    pub t0: T,
    /// The second channel, `v(t)`: a cone section's slant, its height
    /// over `cos α` held as the section is ([`Channel::Along`]); a
    /// Villarceau circle's tube angle `v0 + vl·t` ([`Channel::Free`]).
    pub second: Channel<T>,
    /// The signed Kepler parameter, `|β| < 1`.
    pub beta: T,
    /// `+1` when the azimuth runs with the chart frame, `−1` against
    /// it; exactly `±1` on every minted image.
    pub sense: T,
}

impl<T: Real> FocalImage<T> {
    fn azimuth(&self, t: T) -> T {
        focal_section_azimuth(self.u0, self.beta, self.sense, t - self.t0)
    }

    fn second(&self, t: T) -> T {
        self.second.at(t)
    }

    /// **The section's eccentricity `e` and the ratio `√(1 − e²)` of its short
    /// semi-axis to its long one**, read off `β` with no cancellation however
    /// near `|β|` is to one ([`kepler`]).
    #[must_use]
    pub fn eccentricity_and_axes(&self) -> (T, T) {
        let (eccentricity, ratio, _) = kepler(self.beta);
        (eccentricity, ratio)
    }
}

/// Which chart a [`Pcurve::Spiric`] image lives on, and its chart-space
/// coefficients — the cutting plane and the two tori that hold a
/// `Curve3::Spiric`, and no others (a spiric lies on no cylinder, cone
/// or sphere, and [`PcurveCache::certify`] admits the variant on
/// `Plane` and `Torus` charts only).
#[derive(Clone, Copy, Debug)]
pub enum SpiricImage<T: Real> {
    /// The **plane cap**: `P(t) = p0 + pm·f(t) + pa·sin t`, with
    /// `f(t) = √((R + r·cos t)² − d²)`.
    ///
    /// Derived coefficient by coefficient through the plane's affine
    /// chart from the carrier's own form
    /// `C(t) = c + n·d + m·f(t) + a·(r·sin t)`:
    /// `p0 = chart(c + n·d − origin)`, `pm = chart(m)`,
    /// `pa = chart(a·r)`. Affine charts commute with the carrier's
    /// linear combination, so the image is exact and its residual
    /// against the carrier is a constant-coefficient combination of
    /// `{1, f, sin}` — the closed form check 4 bounds.
    Cap {
        /// The constant term in chart coordinates.
        p0: Point2<T>,
        /// The `f(t)` coefficient.
        pm: Vec2<T>,
        /// The `sin t` coefficient.
        pa: Vec2<T>,
    },
    /// The **torus wall**: `u(t) = u0 + μ·sense·atan2(f(t), d)`,
    /// `v(t) = v0 + sense·t`, with `μ` = [`WallTorus::mu`] of `torus`.
    ///
    /// Derived from the chart formula
    /// `S(u, v) = c′ + e(u)·(R + r cos v) + A·(r sin v)`. Two tori hold
    /// the oval (`spiric_off_own_chart`'s docs): the carrier's own,
    /// `c′ = c` ([`WallTorus::Own`], `μ = +1`), and its MIRROR through
    /// the cutting plane, `c′ = c + 2d·n` ([`WallTorus::Mirror`],
    /// `μ = −1`). About either, the carrier's point
    /// `c + n·d + m·f + a·(r sin t)` has radial part `μ·n·d + m·f` of
    /// length `R + r cos t`, and height `a·(r sin t)`. With `A = σ·a`
    /// (`σ = sense = ±1`, decided at the mint by
    /// `SpiricImageRead::ChartAxis`) the height gives `v = σ·t`, and the
    /// +90° direction from `μ·n` is `A × μn = σμ·m`, so the radial part
    /// has azimuth `φ_{μn} + σμ·atan2(f, d)`. So ONE sign `σ` rides
    /// both channels, the azimuth's opposed on the mirror, and the only
    /// derived numbers in the whole image are `u0` (one `atan2` of
    /// `μ·n` in the chart frame) and `v0` (`0` at the mint, `k·τ` after
    /// the loop walk's branch shift). That is what makes the wall's
    /// between-samples statement an identity rather than a bound:
    /// [`EnvelopeStatement::SpiricIdentity`].
    Wall {
        /// The chart azimuth at `f = d`'s angle zero — the azimuth of
        /// `μ·n` in the chart frame.
        u0: T,
        /// The minor-angle constant: `0` at the mint, `k·τ` after a
        /// branch shift.
        v0: T,
        /// `σ`: `+1` when the chart axis agrees with the carrier's,
        /// `−1` when it opposes; exactly `±1` on every minted image.
        sense: T,
        /// Which of the two tori that hold the oval the image maps
        /// through.
        torus: WallTorus,
    },
}

/// Which of the two tori that hold a spiric oval a
/// [`SpiricImage::Wall`] maps through: a tag, so a wall image names
/// exactly one of them and its azimuth sign is `σ·μ` by construction
/// rather than a second stored number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WallTorus {
    /// The carrier's own torus, centred at the carrier's centre `c`.
    Own,
    /// The carrier's torus mirrored through the cutting plane, centred
    /// at `c + 2d·n`.
    Mirror,
}

impl WallTorus {
    /// `μ`: `+1` on the own torus, `−1` on the mirror — the azimuth
    /// channel's sign relative to the minor-angle channel's.
    #[must_use]
    pub fn mu<T: Real>(self) -> T {
        match self {
            Self::Own => T::one(),
            Self::Mirror => T::zero() - T::one(),
        }
    }

    /// The torus's centre for a spiric of centre `c`, plane normal `n`
    /// and offset `d`: `c` or `c + n·(d + d)`. The ONE spelling both
    /// the mint and check 1 read, so check 1's centre comparand is
    /// bit-zero on a chart the mint was handed with this centre.
    #[must_use]
    pub fn center<T: Real>(self, c: Point3<T>, n: Vec3<T>, d: T) -> Point3<T> {
        match self {
            Self::Own => c,
            Self::Mirror => c + n * (d + d),
        }
    }
}

/// The chart parameter `g(t) ∈ [0, 1]` of an [`Pcurve::IsoArc`]
/// (variant docs for the derivation). Total: a malformed `breaks`
/// answers poison rather than panicking (D4).
pub(crate) fn iso_arc_g<T: SpanLocate>(
    t: T,
    t0: T,
    angle: T,
    breaks: &KnotVector,
    ends: &[T],
) -> T {
    let spans = iso_arc_spans(breaks);
    if spans == 0 || !(ends.is_empty() || ends.len() == spans + 1) {
        return T::from_f64(f64::NAN);
    }
    let m = T::integer(spans);
    let h = angle / m;
    // tan(h/4) through sin/cos — no transcendental beyond the scalar's
    // own `sin_cos` (the same door every harmonic pcurve uses).
    let tan_q = crate::edge_nurbs::sub_arc_tan_quarter(h);
    let x = (t - t0) / angle;
    // A poison parameter locates no span; `g` is poison in every
    // channel `x` carries.
    let Some(set) = x.locate_spans(breaks) else {
        return geom_core::spline::poison_from(x);
    };
    let degree = breaks.degree();
    let mut acc: Option<T> = None;
    for span in set.first.index()..=set.last.index() {
        let k = span.saturating_sub(degree);
        let kf = T::integer(span.saturating_sub(degree));
        let phi = (t - t0) - (kf + T::from_f64(0.5)) * h;
        let skew = match (ends.get(k), ends.get(k + 1)) {
            (Some(&a), Some(&b)) => Some(iso_arc_skew(a, b)),
            _ => None,
        };
        let (s, _) = sub_arc_place(phi, tan_q, skew);
        let g = (kf + s) / m;
        acc = Some(match acc {
            None => g,
            Some(a) => a.enclosure_hull(g),
        });
    }
    // **`g` is a chart parameter in `[0, 1]` BY DEFINITION** (variant
    // docs), and the identity above delivers exactly `0` and `1` at
    // the arc's two ends only when `m·(angle/m)` reproduces `angle` to
    // the bit — true for the angles the kernel BUILDS, false in
    // general for the ones it reads off a file. Left alone, the
    // overshoot is ~1 ulp of `g`, which lands the arc rim's chart
    // corner ~1 ulp off the chart's own boundary and makes the
    // rectangle certificate in `topo::props` — an EXACT f64 identity,
    // deliberately — fail on a rim that is otherwise perfect. Clamping
    // states the definition rather than approximating it: `locate_spans`
    // already saturates at the end spans, so no value outside `[0, 1]`
    // was ever a different POINT, only a different rounding of the
    // same one.
    //
    // **Off the arc** the map is a genuine extrapolation and `g` is
    // legitimately outside `[0, 1]`; the clamp saturates it, so a `t`
    // past an arc end reads that end's chart point. The arc-rim
    // certificate admits an edge whose span runs past its arc inside
    // the band, and pays the chord the clamp leaves there
    // (`run_iso_arc_checks`, `slack_span`).
    acc.map(|g| g.max(T::zero()).min(T::one()))
        .unwrap_or_else(|| T::from_f64(f64::NAN))
}

/// **A NURBS chart image's box over `[t0, t1]`**: the hull of its
/// restriction's control points, one Bézier stretch per knot span the
/// span crosses ([`projected::image_controls_over`]), read over the span
/// from `t0`'s lower bracket to `t1`'s upper, clipped to the domain, so
/// it holds every parameter either end may be. The convex-hull property
/// puts each stretch's image in its controls' box. `None` where an end
/// has no bracket or the clipped span is empty: the caller reads the
/// whole net.
fn net_span_box<T: SpanLocate>(image: &NurbsCurve2<T>, t0: T, t1: T) -> Option<ChartWindow<T>> {
    let (a, _) = t0.structure_ends().map(geom_core::Ends::pair)?;
    let (_, b) = t1.structure_ends().map(geom_core::Ends::pair)?;
    let (lo, hi) = image.domain();
    let range = geom_core::spline::ParamRange::new(a.max(lo), b.min(hi))?;
    point_hull(projected::image_controls_over(image, range)?)
}

/// The axis-aligned box of `points` in the chart, `None` for none: the
/// one fold a NURBS chart image's control points are boxed by, over its
/// whole net or over a span's restriction ([`net_span_box`]).
fn point_hull<T: Real>(points: impl IntoIterator<Item = Point2<T>>) -> Option<ChartWindow<T>> {
    points.into_iter().fold(None, |w, p| {
        Some(match w {
            None => ChartWindow {
                u_min: p.x,
                u_max: p.x,
                v_min: p.y,
                v_max: p.y,
            },
            Some(w) => ChartWindow {
                u_min: w.u_min.min(p.x),
                u_max: w.u_max.max(p.x),
                v_min: w.v_min.min(p.y),
                v_max: w.v_max.max(p.y),
            },
        })
    })
}

/// **The harmonic image's span box.** Per channel
/// `P(t) = c + l·t + T(t)` with `T(t) = a·cos t + b·sin t`; the box is
/// the SUM of the linear part's box and the trigonometric part's, each
/// true on its own:
///
/// - **linear**: `hull(c + l·t₀, c + l·t₁)` — exact, the part is monotone.
/// - **trigonometric**: with `M = hypot(a, b)` and `h = |t₁ − t₀|`, the
///   MEET of the chord enclosure `hull(T(t₀), T(t₁)) ± M·h²/8` (`|T″| =
///   |T| ≤ M`, and a C² function leaves its chord over a width-`h`
///   interval by at most `sup|T″|·h²/8`) and the ball `[−M, M]`, which
///   is the tighter once the span passes a few radians (a full turn's
///   chord charge is `M·π²/2`).
///
/// A channel with only one of the two parts — every image a
/// constructor mints — gets the meet of the whole channel's chord and
/// ball. **Restriction-monotone**: a sub-span's box lies inside the
/// span's. The linear
/// box is monotone exactly; the trigonometric box is pinned by
/// `tests/chart_box_span.rs`'s sub-span fuzz. Summing the parts rather
/// than taking one chord of the whole channel is what buys it: a
/// mixed channel's whole-channel chord is not monotone, and costs
/// `|T(t₁) − T(t₀)|` of tightness at most.
///
/// **At every scalar.** At `f64` each end is the round-to-nearest value
/// of a true bound, so it can miss the exact image by rounding error in
/// the chart coordinates, a rounding-scale miss that check 2's
/// headroom meters through the band. At `Interval` every operation
/// is outward-rounded and [`Real::min`]/[`Real::max`] are the envelope
/// extremes, so each end encloses the true bound for every `t₀`, `t₁`
/// in their enclosures.
fn harmonic_span_box<T: SpanLocate>(
    p0: Point2<T>,
    pa: Vec2<T>,
    pb: Vec2<T>,
    pl: Vec2<T>,
    t0: T,
    t1: T,
) -> ChartWindow<T> {
    let (u_min, u_max) = coefficient_span([p0.x, pa.x, pb.x, pl.x], t0, t1);
    let (v_min, v_max) = coefficient_span([p0.y, pa.y, pb.y, pl.y], t0, t1);
    ChartWindow {
        u_min,
        u_max,
        v_min,
        v_max,
    }
}

/// One channel's `(lo, hi)` over `[t0, t1]` from its four coefficients
/// ([`harmonic_span_box`]).
///
/// **A straight channel takes no root**: where the values of `a` and `b`
/// are both zero (an iso line's, a rim's) the box is the hull of the
/// channel's own values at the span's ends, the same numbers, with the
/// tangent a root at zero has not. The choice reads the values alone
/// (DL5.3). An end's tangent is then the image's at an end of the span, in
/// every parameter. For one that swings the channel, where the box turns a
/// corner, it lies between the box's two slopes: the box holds that end
/// value on both sides and meets it here. A swing so small that its
/// squares underflow (each coefficient under about `1e-162`) is not zero
/// in value, and its root still has no tangent.
///
/// **Both ends are held to the ball on both sides**, so the box is never
/// empty: at a crest or a trough an end's value is a rounding past the
/// amplitude, and a box of that point alone, cut on one side, would have its
/// ends the wrong way round. The hold keeps their order, and a sub-span's box
/// inside the span's.
fn coefficient_span<T: SpanLocate>([c, a, b, l]: [T; 4], t0: T, t1: T) -> (T, T) {
    let (s0, c0) = t0.sin_cos();
    let (s1, c1) = t1.sin_cos();
    let (l0, l1) = (c + l * t0, c + l * t1);
    let (e0, e1) = (a * c0 + b * s0, a * c1 + b * s1);
    if a.point_value() == Some(0.0) && b.point_value() == Some(0.0) {
        let (at0, at1) = (l0 + e0, l1 + e1);
        return (at0.min(at1), at0.max(at1));
    }
    let amp = harmonic_sup_scalar(a, b);
    let dip = crate::implicit::chord_dip_charge(amp, t1 - t0);
    let ball = |x: T| x.max(T::zero() - amp).min(amp);
    let (lo, hi) = (ball(e0.min(e1) - dip), ball(e0.max(e1) + dip));
    (l0.min(l1) + lo, l0.max(l1) + hi)
}

/// One channel's `(lo, hi)` over `[t0, t1]` ([`channels_span_box`]).
fn channel_span<T: SpanLocate>(ch: Channel<T>, t0: T, t1: T) -> (T, T) {
    match ch {
        Channel::Along(f) => f.extent(&geom::curves::boxes::ArcWindow::new(t0, t1)),
        ch => coefficient_span(ch.stated_coefficients(), t0, t1),
    }
}

/// **A harmonic image's span box, channel by channel**: an angle's or a
/// free channel's [`harmonic_span_box`]'s, and a conic's its height's
/// least and greatest over the window, read from the point it stores
/// ([`geom::ConicPoly::extent`]): an end as the polynomial reads it, a
/// crest or trough inside the window as its extremes are, so a
/// sub-span's box lies inside the span's.
fn channels_span_box<T: SpanLocate>(
    (u, v): (Channel<T>, Channel<T>),
    t0: T,
    t1: T,
) -> ChartWindow<T> {
    let ((u_min, u_max), (v_min, v_max)) = (channel_span(u, t0, t1), channel_span(v, t0, t1));
    ChartWindow {
        u_min,
        u_max,
        v_min,
        v_max,
    }
}

/// A harmonic image's four coefficient vectors `(p0, pa, pb, pl)`, of
/// `p0 + pa·cos t + pb·sin t + pl·t` ([`Pcurve::harmonic_form`]).
pub type HarmonicForm<T> = (Point2<T>, Vec2<T>, Vec2<T>, Vec2<T>);

/// A harmonic image's two channels read as its four coefficient
/// vectors ([`HarmonicForm`]), channel by channel
/// ([`Channel::coefficients`]): total, for a caller that already holds
/// the channels of a [`Pcurve::Harmonic`]. Restated about the centre, so
/// a conic's constant is derived: a datum (gated, `clippy.toml`).
#[expect(
    clippy::disallowed_methods,
    reason = "the datum door itself: a harmonic image restated about the centre"
)]
pub fn harmonic_form_of<T: Real>(u: Channel<T>, v: Channel<T>) -> HarmonicForm<T> {
    packed(u.coefficients(), v.coefficients())
}

/// Two channels' coefficients `(c, a, b, l)` packed as an image's four
/// coefficient vectors ([`HarmonicForm`]).
fn packed<T: Real>([cu, au, bu, lu]: [T; 4], [cv, av, bv, lv]: [T; 4]) -> HarmonicForm<T> {
    (
        Point2::new(cu, cv),
        Vec2::new(au, av),
        Vec2::new(bu, bv),
        Vec2::new(lu, lv),
    )
}

/// A harmonic image's rates `(pa, pb, pl)`, channel by channel
/// ([`Channel::rates`]): no position enters them.
pub(crate) fn harmonic_rates_of<T: Real>(
    u: Channel<T>,
    v: Channel<T>,
) -> (Vec2<T>, Vec2<T>, Vec2<T>) {
    let ([au, bu, lu], [av, bv, lv]) = (u.rates(), v.rates());
    (Vec2::new(au, av), Vec2::new(bu, bv), Vec2::new(lu, lv))
}

/// A harmonic image on a chart whose channels state their coefficients
/// (an angle's, a free channel's; [`Channel::stated_coefficients`]),
/// read as its four coefficient vectors.
fn stated_form_of<T: Real>(u: Channel<T>, v: Channel<T>) -> HarmonicForm<T> {
    packed(u.stated_coefficients(), v.stated_coefficients())
}

/// **A row or a column of a chart**: the coordinate held fixed and the
/// one value it is held at. What an iso image stores of where it lies
/// ([`Pcurve::IsoLine`], [`Pcurve::IsoArc`]): the value is the one a
/// mint placed, never a difference or a product of it.
#[derive(Clone, Copy, Debug)]
pub struct ChartLine<T> {
    /// The coordinate held fixed: [`ChartAxis::U`](crate::ssi::ChartAxis::U)
    /// for a column, [`ChartAxis::V`](crate::ssi::ChartAxis::V) for a row.
    pub axis: crate::ssi::ChartAxis,
    /// The value the line holds that coordinate at.
    pub value: T,
}

impl<T: Real> ChartLine<T> {
    /// The row `v = value`.
    pub fn row(value: T) -> Self {
        Self {
            axis: crate::ssi::ChartAxis::V,
            value,
        }
    }

    /// The column `u = value`.
    pub fn column(value: T) -> Self {
        Self {
            axis: crate::ssi::ChartAxis::U,
            value,
        }
    }

    /// The line's chart point where the moving coordinate is `along`.
    pub fn point(self, along: T) -> Point2<T> {
        match self.axis {
            crate::ssi::ChartAxis::U => Point2::new(self.value, along),
            crate::ssi::ChartAxis::V => Point2::new(along, self.value),
        }
    }

    /// The chart vector `along` the line: its held coordinate's component
    /// is the zero it is by structure.
    pub fn vector(self, along: T) -> Vec2<T> {
        match self.axis {
            crate::ssi::ChartAxis::U => Vec2::new(T::zero(), along),
            crate::ssi::ChartAxis::V => Vec2::new(along, T::zero()),
        }
    }

    /// The moving coordinate of the chart point `p`, the one the line
    /// does not hold.
    pub fn along(self, p: Point2<T>) -> T {
        match self.axis {
            crate::ssi::ChartAxis::U => p.y,
            crate::ssi::ChartAxis::V => p.x,
        }
    }

    /// The line under a map of the chart: its held value through the map
    /// of the axis it holds.
    fn mapped(self, map: ChartMap<T>) -> Self {
        let held = match self.axis {
            crate::ssi::ChartAxis::U => map.u,
            crate::ssi::ChartAxis::V => map.v,
        };
        Self {
            axis: self.axis,
            value: held.point(self.value),
        }
    }

    /// The map of the axis the line runs ALONG, the one it does not hold.
    fn along_map(self, map: ChartMap<T>) -> AxisMap<T> {
        match self.axis {
            crate::ssi::ChartAxis::U => map.v,
            crate::ssi::ChartAxis::V => map.u,
        }
    }
}

/// **The chart line an iso image lies on, and how it runs along it**
/// ([`Pcurve::held_line`]): the image's own [`ChartLine`], and the moving
/// channel's rate along the image's own parameter.
#[derive(Clone, Copy, Debug)]
pub struct HeldLine<T> {
    /// The line: the channel held fixed and the value it is held at.
    pub line: ChartLine<T>,
    /// The moving channel's rate: an `IsoLine`'s rate, an `IsoArc`'s
    /// whole displacement (its parameter increases with the carrier's).
    /// Its sign is the way the image runs along the line.
    pub rate: T,
}

impl<T: Real> Pcurve<T> {
    /// **Its stored numbers, each as its `Debug`**, in the order
    /// [`geom_core::scalar_map::stored_numbers`] reads a record's: a fit's
    /// by its held net, every other arm's by its walk. A reading for a row
    /// comparing two stored records, total where the walk is not (a fit
    /// walks to `None`).
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn stored_numbers(&self) -> Vec<String> {
        if let Pcurve::Fitted(held) = self {
            return Pcurve::General(Arc::clone(held_net::<T>(held))).stored_numbers();
        }
        geom_core::scalar_map::stored_numbers(self)
    }

    /// **The 2-D net a fitted or a general image draws**: a fit read as
    /// its door admitted it ([`Real::admitted`]), a stated net as stated.
    /// `None` for every closed form. A reading: what is built from it is
    /// no fit, and no door admits it.
    #[must_use]
    pub fn net(&self) -> Option<&Arc<NurbsCurve2<T>>> {
        match self {
            Pcurve::Fitted(held) => Some(held_net::<T>(held)),
            Pcurve::General(net) => Some(net),
            Pcurve::Harmonic { .. }
            | Pcurve::IsoLine { .. }
            | Pcurve::IsoArc { .. }
            | Pcurve::Spiric { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Projected(_) => None,
        }
    }

    /// **This image read on its carrier run back**
    /// ([`geom::Curve3::reversed`], whose point at `t` is the carrier's at
    /// `−t`): `q(t) = p(−t)`, for an iso line and a harmonic image, whose
    /// restatement negates each term odd in `t` and rounds nothing. `None`
    /// for every other image, a harmonic one that holds a conic's height
    /// ([`Channel::Along`]) among them.
    #[must_use]
    pub fn run_back(&self) -> Option<Self> {
        let channel = |c: &Channel<T>| match *c {
            Channel::Angle { phase, winding } => Some(Channel::Angle {
                phase,
                winding: -winding,
            }),
            Channel::Free { c, a, b, l } => Some(Channel::Free { c, a, b: -b, l: -l }),
            Channel::Along(_) => None,
        };
        match self {
            Pcurve::Harmonic { u, v } => Some(Pcurve::Harmonic {
                u: channel(u)?,
                v: channel(v)?,
            }),
            Pcurve::IsoLine { line, at0, rate } => Some(Pcurve::IsoLine {
                line: *line,
                at0: *at0,
                rate: -*rate,
            }),
            _ => None,
        }
    }

    /// **The chart line an iso image stores** ([`HeldLine`]): what an
    /// [`Pcurve::IsoLine`] or an [`Pcurve::IsoArc`] stores as its
    /// [`ChartLine`], with the rate it moves along it. `None` for every
    /// image that is not an iso image. A harmonic image may lie on a
    /// coordinate line too: [`Pcurve::coordinate_line`] is the reading
    /// of every image that does, and this one filters it to the iso
    /// variants (a spline chart's rows).
    pub fn held_line(&self) -> Option<HeldLine<T>> {
        let (line, rate) = match *self {
            Pcurve::IsoLine { line, rate, .. } => (line, rate),
            Pcurve::IsoArc { line, gd, .. } => (line, gd),
            _ => return None,
        };
        Some(HeldLine { line, rate })
    }

    /// **Whether the image's FORM is one no iso line of its chart takes**:
    /// a projected image (the chart's inverse of a carrier whose class
    /// reading showed none of the chart's iso classes), a focal section, a
    /// spiric, a fitted or a general one. A harmonic image is the form of
    /// rims, meridians and rulings and also of a section conic on its
    /// cylinder, and an iso line or arc is iso by its variant, so neither
    /// answers here. The form is what the mint chose when it minted the
    /// row, so this reads a stored fact and decides nothing.
    pub fn is_non_iso_form(&self) -> bool {
        match self {
            Pcurve::Projected(_)
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::Fitted(_)
            | Pcurve::General(_) => true,
            Pcurve::Harmonic { .. } | Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } => false,
        }
    }

    /// The row `v = const` [`Pcurve::IsoLine`] that runs from `u0` at `t0`
    /// to `u1` at `t1`, the span of the edge it is minted for: the map is
    /// `u0 + (u1 − u0)·(t − t0)/(t1 − t0)`, and `v` is held as given.
    #[must_use]
    pub fn iso_row(v: T, (u0, u1): (T, T), (t0, t1): (T, T)) -> Self {
        let rate = (u1 - u0) / (t1 - t0);
        Pcurve::IsoLine {
            line: ChartLine::row(v),
            at0: u0 - rate * t0,
            rate,
        }
    }

    /// [`Pcurve::iso_row`]'s transpose: the column `u = const` from `v0`
    /// at `t0` to `v1` at `t1`.
    #[must_use]
    pub fn iso_column(u: T, (v0, v1): (T, T), (t0, t1): (T, T)) -> Self {
        let rate = (v1 - v0) / (t1 - t0);
        Pcurve::IsoLine {
            line: ChartLine::column(u),
            at0: v0 - rate * t0,
            rate,
        }
    }

    /// **A suite's fixture line `p0 + pl·t` as the iso image it is**: the
    /// column `u = p0[0]` where `pl[0]` is the literal `0.0`, the row
    /// `v = p0[1]` where `pl[1]` is. `None` for a diagonal line, which is
    /// no iso image (a suite states it as [`Pcurve::General`]), and for a
    /// point. The fixture's `f64` literals are read here, never a scalar's
    /// value: an image's own axis is its [`ChartLine`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn iso_line_for_tests(p0: [f64; 2], pl: [f64; 2]) -> Option<Self> {
        let c = geom_core::test_support::fixture::<T>;
        match (pl[0] == 0.0, pl[1] == 0.0) {
            (true, false) => Some(Pcurve::IsoLine {
                line: ChartLine::column(c(p0[0])),
                at0: c(p0[1]),
                rate: c(pl[1]),
            }),
            (false, true) => Some(Pcurve::IsoLine {
                line: ChartLine::row(c(p0[1])),
                at0: c(p0[0]),
                rate: c(pl[0]),
            }),
            _ => None,
        }
    }

    /// An iso line read as `p0 + pl·t`: its chart point at `t = 0` and
    /// its constant chart velocity, whose held component is the zero it
    /// is by structure. `None` for every other variant.
    pub fn iso_line_form(&self) -> Option<(Point2<T>, Vec2<T>)> {
        match *self {
            Pcurve::IsoLine { line, at0, rate } => Some((line.point(at0), line.vector(rate))),
            _ => None,
        }
    }

    /// An arc rim's straight chart segment read as `p0 → p0 + pd`: its
    /// chart point at `g = 0` and its whole displacement. `None` for
    /// every other variant.
    pub fn iso_arc_segment(&self) -> Option<(Point2<T>, Vec2<T>)> {
        match *self {
            Pcurve::IsoArc { line, g0, gd, .. } => Some((line.point(g0), line.vector(gd))),
            _ => None,
        }
    }

    /// A harmonic image read as its four coefficient vectors
    /// `(p0, pa, pb, pl)` of `p0 + pa·cos t + pb·sin t + pl·t`, channel
    /// by channel ([`Channel::coefficients`]); `None` for every other
    /// variant. Restated about the centre, so a conic's constant is
    /// derived: a datum (gated, `clippy.toml`).
    #[expect(
        clippy::disallowed_methods,
        reason = "the datum door itself: a harmonic image restated about the centre"
    )]
    pub fn harmonic_form(&self) -> Option<HarmonicForm<T>> {
        let Pcurve::Harmonic { u, v } = *self else {
            return None;
        };
        Some(harmonic_form_of(u, v))
    }

    /// **A harmonic image's stated coefficients** `(p0, pa, pb, pl)`,
    /// channel by channel ([`Channel::stated`]); `None` for every other
    /// variant, and for a conic's image ([`Channel::Along`]), which
    /// states none about the centre.
    pub fn stated_form(&self) -> Option<HarmonicForm<T>> {
        let Pcurve::Harmonic { u, v } = *self else {
            return None;
        };
        Some(packed(u.stated()?, v.stated()?))
    }

    /// **A harmonic image's rates** `(pa, pb, pl)` of `cos t`, `sin t`
    /// and `t`, channel by channel ([`Channel::rates`]), which read no
    /// position; `None` for every other variant.
    pub fn harmonic_rates(&self) -> Option<(Vec2<T>, Vec2<T>, Vec2<T>)> {
        let Pcurve::Harmonic { u, v } = *self else {
            return None;
        };
        Some(harmonic_rates_of(u, v))
    }

    /// A harmonic image whose two channels are free, from its four
    /// coefficient vectors: a line's image on a plane, or a reader's own
    /// harmonic view. A conic's plane image is its two heights
    /// ([`Channel::Along`]); certification refuses this spelling of it
    /// ([`check_channels`]).
    pub fn free_harmonic(p0: Point2<T>, pa: Vec2<T>, pb: Vec2<T>, pl: Vec2<T>) -> Self {
        Pcurve::Harmonic {
            u: Channel::Free {
                c: p0.x,
                a: pa.x,
                b: pb.x,
                l: pl.x,
            },
            v: Channel::Free {
                c: p0.y,
                a: pa.y,
                b: pb.y,
                l: pl.y,
            },
        }
    }

    /// **Which door certifies this kind of image**: the one spelling of
    /// that routing, for every pass that certifies a row. The match has
    /// no wildcard, so a new kind states its door before it compiles.
    #[must_use]
    pub fn certifying_door(&self) -> CertifyingDoor {
        match self {
            Pcurve::Harmonic { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::IsoLine { .. }
            | Pcurve::IsoArc { .. } => CertifyingDoor::ClosedForm,
            Pcurve::Projected(_) => CertifyingDoor::Either,
            Pcurve::Fitted(_) | Pcurve::General(_) => CertifyingDoor::Fitted,
        }
    }

    /// **Whether only the fitted door derives this image's certificate**:
    /// a fitted or general image, and a projected image of a spline
    /// carrier's net on a curved chart, whose check 4 reads the net's
    /// hull terms through the fitted door
    /// (`projected::projected_envelope`). A projected net on a plane is
    /// certified without it (the mapped net's difference, exactly), as
    /// is every closed-form image. A pass that holds no fitted door
    /// certifies none of these, rather than run checks 1–3 to the
    /// refusal check 4 would end it in.
    #[must_use]
    pub fn needs_fitted_door(&self) -> bool {
        match self {
            Pcurve::Fitted(_) | Pcurve::General(_) => true,
            Pcurve::Projected(image) => {
                matches!(image.carrier, projected::FramedCarrier::Net(_))
                    && !matches!(image.chart, projected::ProjectedChart::Plane)
            }
            Pcurve::Harmonic { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::IsoLine { .. }
            | Pcurve::IsoArc { .. } => false,
        }
    }

    /// **Whether a derivation places this kind of image** over its edge's
    /// span (C4): a closed-form or projected image is derived again over
    /// any sub-span and named in its chart's window there, while a fitted,
    /// general or iso image has no angular placement and restricts. One
    /// fact each kind answers, so a new kind cannot fall to restriction
    /// silently: the match has no wildcard.
    #[must_use]
    pub fn is_placed(&self) -> bool {
        match self {
            Pcurve::Harmonic { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::Projected(_) => true,
            Pcurve::Fitted(_)
            | Pcurve::General(_)
            | Pcurve::IsoLine { .. }
            | Pcurve::IsoArc { .. } => false,
        }
    }

    /// **Whether this is a projected image.** Stated as an edge's own chart
    /// image, it is the one kind certified as a row is, against the image
    /// the mint places over the edge's span (C4), so its certificate refuses
    /// a copy a whole turn away. A closed form is bounded by its residual in
    /// space, which a turn does not move, and a net's image is named again
    /// by its certificate ([`crate::placed_on_net`]). The doors that map or
    /// re-span an edge derive such an image again ([`Pcurve::placed_again`]).
    #[must_use]
    pub fn is_projected(&self) -> bool {
        match self {
            Pcurve::Projected(_) => true,
            Pcurve::Harmonic { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::Fitted(_)
            | Pcurve::General(_)
            | Pcurve::IsoLine { .. }
            | Pcurve::IsoArc { .. } => false,
        }
    }

    /// The same image under a **map of the chart, axis by axis**
    /// ([`ChartMap`], `x ↦ ±x (+ shift)` on each axis): the constant
    /// term of a harmonic image, an iso line's or arc's start, and a
    /// NURBS image's control net take the map; the `cos`/`sin`/linear
    /// coefficients, an iso line's velocity and an iso arc's
    /// displacement take its linear part; a harmonic image's angle
    /// channel takes the shift on its phase and the reflection on its
    /// windings ([`Channel::mapped`]). Knots, weights, breaks and the
    /// carrier parameter are untouched, and every variant keeps its
    /// variant — a map of the chart moves an image, never its
    /// provenance. A NEW variant is a compile error here, not a
    /// fall-through.
    ///
    /// Exact: every variant is linear in its chart-space coefficients,
    /// so the coefficient-wise image IS the pointwise image of the
    /// curve, and a NURBS net goes through [`NurbsCurve2::map_points`]
    /// — the door a structural map takes instead of
    /// `NurbsCurve2::new`, since a pointwise map of a validated net has
    /// nothing left to validate.
    ///
    /// The map is axis by axis because those are the maps a chart's
    /// rows take — [`Pcurve::mirror_v`]'s reflection,
    /// [`Pcurve::shift_branch`]'s whole-period translation and the
    /// sphere's involution `(u + π, π − v)` — and because an axis map
    /// keeps an angle an angle, which a map mixing the axes would not.
    ///
    /// # Errors
    ///
    /// - [`ChartMapRefusal::WallReflected`]: [`SpiricImage::Wall`] rides
    ///   ONE `sense` on two channels (the azimuth's opposed on the mirror
    ///   torus, by its [`WallTorus`] tag rather than by a stored number),
    ///   so a map that reflects an axis has no wall image to land on: the
    ///   reflected channel would follow and the other would not. No torus
    ///   row takes a reflection (`(u, v) ↦ (u, −v)` reverses a torus
    ///   chart's orientation, and the torus whose frame realises it maps
    ///   the image to `(−u, −v)`), and `topo::revert` mirrors the rows of
    ///   plane faces only.
    /// - [`ChartMapRefusal::WindingUnnegatable`]: a reflection meets an
    ///   angle channel whose count has no negation in `i32`
    ///   ([`Channel::mapped`]).
    ///
    /// A map that reflects nothing refuses neither: [`Pcurve::translate`]
    /// is that map's total door.
    pub fn map_affine(&self, map: ChartMap<T>) -> Result<Self, ChartMapRefusal> {
        self.map_chart(
            map,
            |c, axis| c.mapped(axis).ok_or(ChartMapRefusal::WindingUnnegatable),
            || {
                if map.reflects() {
                    Err(ChartMapRefusal::WallReflected)
                } else {
                    Ok(())
                }
            },
            || ChartMapRefusal::Admitted,
        )
    }

    /// The same image translated by `(du, dv)` in the chart: a whole-
    /// period branch shift of either channel ([`Pcurve::shift_branch`])
    /// or a re-parameterising offset. [`Pcurve::map_affine`] with no
    /// reflection: a translation's linear part is the identity, so every
    /// variant that takes a map, a spiric wall's included, takes it
    /// exactly and no winding moves. `None` for a fitted image, which
    /// nothing maps (DL5.3): a lift reads it beside its deck element.
    #[must_use]
    pub fn translate(&self, du: T, dv: T) -> Option<Self> {
        let map = ChartMap {
            u: AxisMap::shift(du),
            v: AxisMap::shift(dv),
        };
        self.map_chart(
            map,
            |c, axis| Ok::<_, ()>(c.shifted(axis.point(T::zero()))),
            || Ok(()),
            || (),
        )
        .ok()
    }

    /// The one body of [`Pcurve::map_affine`] and
    /// [`Pcurve::translate`]: `channel` maps a harmonic channel, and
    /// `wall` says whether a spiric wall takes the map.
    fn map_chart<E>(
        &self,
        map: ChartMap<T>,
        channel: impl Fn(Channel<T>, AxisMap<T>) -> Result<Channel<T>, E>,
        wall: impl Fn() -> Result<(), E>,
        admitted: impl Fn() -> E,
    ) -> Result<Self, E> {
        let point = |p: Point2<T>| map.point(p);
        let vector = |d: Vec2<T>| map.vector(d);
        Ok(match self {
            Pcurve::Harmonic { u, v } => Pcurve::Harmonic {
                u: channel(*u, map.u)?,
                v: channel(*v, map.v)?,
            },
            Pcurve::Fitted(_) => return Err(admitted()),
            Pcurve::General(image) => Pcurve::General(Arc::new(image.map_points(point))),
            Pcurve::IsoLine { line, at0, rate } => {
                let along = line.along_map(map);
                Pcurve::IsoLine {
                    line: line.mapped(map),
                    at0: along.point(*at0),
                    rate: along.vector(*rate),
                }
            }
            Pcurve::IsoArc {
                line,
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => {
                let along = line.along_map(map);
                Pcurve::IsoArc {
                    line: line.mapped(map),
                    g0: along.point(*g0),
                    gd: along.vector(*gd),
                    t0: *t0,
                    angle: *angle,
                    breaks: breaks.clone(),
                    ends: ends.clone(),
                }
            }
            // The CAP image is linear in its chart-space coefficients
            // exactly as the harmonic one is — `p0` through `point`,
            // the `f` and `sin` coefficients through `vector` — and a
            // plane chart is where the reflection this map exists for
            // actually happens.
            //
            // The WALL image is not a general affine object and this
            // arm does not pretend otherwise. Its two channels ride
            // ONE `sense` (variant docs; the `WallTorus` tag fixes the
            // azimuth's sign relative to it), so a linear part that negates
            // the second channel alone has no wall image to land on:
            // the `v` channel would follow and the `u` channel would
            // not. What a torus chart's rows DO take is the two
            // whole-period branch translations — the azimuth shift
            // ([`Pcurve::shift_branch`]) and the minor-angle shift —
            // and both are exact here, since a translation's linear
            // part is the identity. Nothing hands this arm a
            // reflection: `topo::revert` mirrors the rows of PLANE
            // faces only and puts a non-plane chart's reversal on
            // `face.sense` instead, which is the same restriction the
            // iso arms record for a periodic shift of a non-periodic
            // chart.
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => Pcurve::Spiric {
                major: *major,
                minor: *minor,
                offset: *offset,
                image: match image {
                    SpiricImage::Cap { p0, pm, pa } => SpiricImage::Cap {
                        p0: point(*p0),
                        pm: vector(*pm),
                        pa: vector(*pa),
                    },
                    SpiricImage::Wall {
                        u0,
                        v0,
                        sense,
                        torus,
                    } => {
                        wall()?;
                        let p = point(Point2::new(*u0, *v0));
                        SpiricImage::Wall {
                            u0: p.x,
                            v0: p.y,
                            sense: *sense,
                            torus: *torus,
                        }
                    }
                },
            },
            // The two channels are separate functions of `t`, so a map
            // whose linear part is `diag(±1, ±1)` — every map a cone or
            // torus chart's rows take: the branch translations and the
            // reflection of either channel — lands exactly: the constant
            // pair through `point`, the azimuth's sense and the second
            // channel's amplitudes through `vector`. A linear part that mixes the
            // channels has no image of this form, and nothing hands one
            // to such a row.
            Pcurve::FocalSection(image) => {
                let along = |x: T| vector(Vec2::new(T::zero(), x)).y;
                let (u0, second) = match image.second {
                    Channel::Along(f) => {
                        // `v ↦ k·v + s`, read off the map at `v = 0` and
                        // its linear part on a unit step.
                        let p = point(Point2::new(image.u0, T::zero()));
                        (p.x, Channel::Along(f.scaled(along(T::one())).shifted(p.y)))
                    }
                    channel => {
                        let [c, a, b, l] = channel.stated_coefficients();
                        let p = point(Point2::new(image.u0, c));
                        let free = Channel::Free {
                            c: p.y,
                            a: along(a),
                            b: along(b),
                            l: along(l),
                        };
                        (p.x, free)
                    }
                };
                Pcurve::FocalSection(FocalImage {
                    u0,
                    second,
                    sense: vector(Vec2::new(image.sense, T::zero())).x,
                    ..*image
                })
            }
            // Every map a chart row takes has linear part `diag(1, ±1)`,
            // and the image's deck map absorbs it exactly.
            Pcurve::Projected(image) => {
                Pcurve::Projected(Box::new(image.map_affine(point, vector)))
            }
        })
    }

    /// **This image as the mint places it**: the image of `carrier` over
    /// `[t0, t1]` on `surface` ([`chart_pcurve_over`]), in the principal
    /// window (C4), read off the same singular ends this one is: a row
    /// off a pole end is derived off that end, at the parameter the row
    /// stores, and one off apex ends off those. What check 4 reads a
    /// stored row's placement against, and what a map that moves an
    /// image out of its window restates it as.
    ///
    /// # Errors
    ///
    /// As [`chart_pcurve`].
    pub fn placed_again(
        &self,
        carrier: &Curve3<T>,
        span: (T, T),
        surface: &Surface<T>,
        band: Band,
    ) -> Result<Self, PcurveCertifyError>
    where
        T: Decide,
    {
        let ends = match self {
            Self::Projected(image) => image.ends_read(),
            _ => projected::EndsRead::Stated(SingularEnds::default()),
        };
        chart_image(carrier, Some(span), ends, surface, band)
    }

    /// The same image under the chart reflection `(u, v) ↦ (u, −v)`,
    /// for every variant that HAS one (the section below names the one
    /// that does not) —
    /// the map a chart's OWN frame undergoes when its second axis is
    /// negated (a `Plane` whose stored `normal` is negated with
    /// `u_ref` fixed has `v_ref = normal × u_ref` negated with it), so
    /// the mirrored image on the mirrored chart names the same locus,
    /// point for point. [`Pcurve::map_affine`] with the second channel
    /// negated on points and vectors alike: a sign flip on every `v`
    /// coefficient, knots, weights, breaks and the carrier parameter
    /// untouched. An IEEE sign flip is a bitwise involution, so
    /// `mirror_v ∘ mirror_v` is the identity bit for bit.
    ///
    /// **Why a certificate of the source is a certificate of the
    /// result** — stated once, here; the doors that carry one across
    /// ([`crate::PcurveCache::mirrored_v`],
    /// [`crate::EdgeCurve::with_charts_v_mirrored`]) point back rather
    /// than restate. A certificate is a record of metred NORMS —
    /// sampled residuals `|S(P(tᵢ)) − C(tᵢ)|`, an envelope over the
    /// span, on the fitted lane a hull sup-norm — and stores nothing in
    /// a chart's coordinates, so the one caller (`topo::revert`, which
    /// reflects plane charts only) carries it across unchanged. On the mirrored chart
    /// the mirrored image evaluates to the same 3-D point at every
    /// parameter: `S'(u, −v) = origin + u_ref·u + (−v_ref)·(−v)`, and
    /// `(−a)·(−b)` is `a·b` exactly in IEEE arithmetic, so every
    /// coordinate is bit-identical up to the sign of a zero, which a
    /// distance squares away (a squared zero is `+0`). So every number the schedule would produce again is
    /// the number it produced, and the certificate travels verbatim —
    /// the same reading [`crate::EdgeCurve::with_remapped_surfaces`]
    /// lands under: a re-statement under which no metred value can
    /// move is not a geometry change. Where the signed zero does land
    /// is the IMAGE (a coefficient that was `+0` reads `−0` after the
    /// flip), which a `Debug` comparison sees and no certificate can.
    /// # The variant that has no reflection
    ///
    /// [`SpiricImage::Wall`] is the one image whose reflected locus is
    /// not representable: `u = u₀ + σμ·atan2(f, d)`, `v = v₀ + σ·t`
    /// ride ONE sign `σ`, and the reflection wants `u` fixed while `v`
    /// negates. Nor is the reflected locus a wall image on any torus:
    /// `(u, v) ↦ (u, −v)` reverses the chart's orientation, the torus
    /// whose frame realises a reversal (axis negated) takes the image
    /// to `(−u, −v)`, and re-tagging [`WallTorus`] would mint a
    /// certified-shaped row naming the OTHER torus while holding on
    /// neither. So this door answers `None` for it rather than a wrong
    /// locus — measured before it was written: the arm that silently
    /// kept `sense` returned an image whose `v` was wrong by the entire
    /// span while `mirror_v ∘ mirror_v` still held, so an involution
    /// row could not see it.
    ///
    /// `None` is unreachable through every door in the tree:
    /// `topo::revert` mirrors the rows of PLANE faces only and puts a
    /// non-plane chart's reversal on `face.sense` instead, and a wall
    /// image lives on a torus chart by construction (check 1 admits it
    /// nowhere else). A caller that reaches it is holding a row on a
    /// face it does not belong to.
    ///
    /// # Errors
    ///
    /// `None` for a [`SpiricImage::Wall`] image, per the paragraph
    /// above, and for a harmonic image whose angle channel stores a
    /// count with no negation in `i32`, and for a fitted image, which
    /// nothing maps ([`Pcurve::map_affine`]'s three refusals). Every other
    /// image answers `Some`, exactly.
    #[must_use]
    pub fn mirror_v(&self) -> Option<Self> {
        self.map_affine(ChartMap {
            u: AxisMap::identity(),
            v: AxisMap::reflect(),
        })
        .ok()
    }
}

/// The net a fitted row holds, read as its door admitted it
/// ([`Real::admitted`]).
pub(crate) fn held_net<T: Real>(held: &T::Admits<Arc<NurbsCurve2<T>>>) -> &Arc<NurbsCurve2<T>> {
    T::admitted(held)
}

/// A net image's chart box over `[t0, t1]` ([`Pcurve::chart_box`]'s net
/// arm).
pub(crate) fn net_box<T: SpanLocate>(image: &NurbsCurve2<T>, t0: T, t1: T) -> ChartWindow<T> {
    if let Some(w) = net_span_box(image, t0, t1) {
        return w;
    }
    // An empty net is unrepresentable through `NurbsCurve2::new`; a
    // degenerate window here would be a claim, so answer with the
    // inverted box, which contains nothing and escapes every window
    // loudly.
    point_hull(image.control().iter().copied()).unwrap_or_else(|| {
        let (lo, hi) = (T::one(), -T::one());
        ChartWindow {
            u_min: lo,
            u_max: hi,
            v_min: lo,
            v_max: hi,
        }
    })
}

impl<T: SpanLocate> Pcurve<T> {
    /// [`Pcurve::chart_box`] for the closed-form images —
    /// [`Pcurve::Harmonic`] and [`Pcurve::FocalSection`] — for a caller
    /// that reads the `None` of every other variant as its own answer (a
    /// lifted chain with such an image has no window), where
    /// [`Pcurve::chart_box`] would box it. The construction, its enclosure
    /// argument and its restriction monotonicity are
    /// `harmonic_span_box`'s and `focal_section_span_box`'s.
    pub fn closed_form_span_box(&self, t0: T, t1: T) -> Option<ChartWindow<T>> {
        match *self {
            Pcurve::Harmonic { u, v } => Some(channels_span_box((u, v), t0, t1)),
            Pcurve::FocalSection(ref image) => Some(focal_section_span_box(image, t0, t1)),
            _ => None,
        }
    }

    /// **The coordinate line the image lies on, and its rate along it**:
    /// the one definition of an image that holds one chart coordinate.
    /// An iso image's stored line ([`Pcurve::held_line`]), or a
    /// [`Pcurve::Harmonic`] one of whose channels is constant by
    /// structure (an angle of no windings, or a free channel whose
    /// `cos`, `sin` and linear coefficients are each the plain constant
    /// zero, carrying nothing else at a wrapper scalar) while the
    /// other moves linearly (an angle, whose rate is its windings', or a
    /// free channel with no `cos` or `sin` term, whose rate is its
    /// linear coefficient): the C5 table's rims, rulings and meridians.
    /// `u` is read first, so an image holding both is a column. `None`
    /// for every other image.
    pub fn coordinate_line(&self) -> Option<HeldLine<T>> {
        if let Some(held) = self.held_line() {
            return Some(held);
        }
        let Pcurve::Harmonic { u, v } = *self else {
            return None;
        };
        // Zero by structure: the scalar IS zero, carrying nothing else
        // (`SpanLocate::plain_constant`), so a coefficient that moves with
        // a parameter of the scalar is no zero.
        let zero = |x: T| x.plain_constant() == Some(0.0);
        let constant = |ch: Channel<T>| match ch {
            Channel::Angle { phase, winding: 0 } => Some(phase),
            Channel::Free { c, a, b, l } if zero(a) && zero(b) && zero(l) => Some(c),
            _ => None,
        };
        let rate = |ch: Channel<T>| match ch {
            Channel::Angle { winding, .. } => Some(angle_rate(winding)),
            Channel::Free { a, b, l, .. } if zero(a) && zero(b) => Some(l),
            Channel::Free { .. } | Channel::Along(_) => None,
        };
        let (line, moving) = match (constant(u), constant(v)) {
            (Some(at), _) => (ChartLine::column(at), v),
            (None, Some(at)) => (ChartLine::row(at), u),
            (None, None) => return None,
        };
        Some(HeldLine {
            line,
            rate: rate(moving)?,
        })
    }

    /// The chart point at the **carrier parameter** `t` (module docs:
    /// the parameter is not re-mapped). Fixed evaluation order (D9);
    /// total.
    pub fn eval(&self, t: T) -> Point2<T> {
        match self {
            Pcurve::Harmonic { u, v } => Point2::new(u.at(t), v.at(t)),
            Pcurve::Fitted(held) => held_net::<T>(held).eval(t),
            Pcurve::General(image) => image.eval(t),
            Pcurve::IsoLine { line, at0, rate } => line.point(*at0 + *rate * t),
            Pcurve::IsoArc {
                line,
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => {
                let g = iso_arc_g(t, *t0, *angle, breaks, ends);
                line.point(*g0 + *gd * g)
            }
            // One `sin_cos`, one `sqrt` (inside `spiric_radial`), one
            // `atan2` on the wall — the carrier's own evaluation order
            // (D9), read from the parameter alone.
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => {
                let (s, c) = t.sin_cos();
                let (_, f) = geom::spiric_radial(*major, *minor, *offset, c);
                match image {
                    SpiricImage::Cap { p0, pm, pa } => {
                        Point2::new(p0.x + pm.x * f + pa.x * s, p0.y + pm.y * f + pa.y * s)
                    }
                    SpiricImage::Wall {
                        u0,
                        v0,
                        sense,
                        torus,
                    } => {
                        let u_sense = *sense * torus.mu::<T>();
                        // atan2: chart — the chart's own closed form
                        Point2::new(*u0 + u_sense * f.atan2(*offset), *v0 + *sense * t)
                    }
                }
            }
            Pcurve::FocalSection(image) => Point2::new(image.azimuth(t), image.second(t)),
            Pcurve::Projected(image) => image.eval(t),
        }
    }

    /// A **conservative** chart-box enclosure of the pcurve over
    /// `[t₀, t₁]`: every point of the image over the span lies in it,
    /// so an extent read off it (check 2's azimuth headroom, the cone's
    /// `|v|` reach) can only be over-stated.
    /// A harmonic or iso-line image's box is `harmonic_span_box`'s, and
    /// a focal-section image's [`Pcurve::closed_form_span_box`]'s.
    ///
    /// **Restriction-monotone on every arm, and restriction-tight but
    /// for two fallbacks**: a sub-span's box lies inside the span's and
    /// shrinks with it, which a reader halving a span to clear a point
    /// needs (`topo`'s ring reader), except that an arc rim's span not
    /// decidedly inside its arc, and a net image's span with an end that
    /// has no bracket or that clips to nothing, read the whole row's box,
    /// which holds every sub-span's but does not shrink. The harmonic arm
    /// by its construction's docs; a net's restriction's controls are
    /// convex combinations of the span's; an arc rim's and a spiric's
    /// channels are monotone or harmonic over the span.
    pub fn chart_box(&self, t0: T, t1: T) -> ChartWindow<T> {
        match self {
            Pcurve::Harmonic { u, v } => channels_span_box((*u, *v), t0, t1),
            // The **convex-hull property**: a NURBS curve with positive
            // weights lies in the hull of its control polygon, so a
            // net's axis-aligned box contains its image — conservative
            // in the containment direction, exactly like the harmonic
            // arm, and a convexity fact rather than an evaluation. The
            // net read is the image's restriction to the span, one
            // Bézier stretch per knot span it crosses ([`net_span_box`]),
            // so the box shrinks with the span; the whole net's where
            // the span has no such restriction.
            Pcurve::Fitted(held) => net_box(held_net::<T>(held), t0, t1),
            Pcurve::General(image) => net_box(image, t0, t1),
            // A straight line is a harmonic image with no
            // trigonometric part, and its box is its endpoint hull.
            Pcurve::IsoLine { line, at0, rate } => {
                let zero = Vec2::new(T::zero(), T::zero());
                harmonic_span_box(line.point(*at0), zero, zero, line.vector(*rate), t0, t1)
            }
            // The arc rim's chart image is the SEGMENT `p0 → p0 + pd`
            // (`g` is monotone in `t`: `tan` is monotone on
            // `(−π/2, π/2)` and every sub-arc's `φ/2` stays inside it).
            //
            // A span decidedly inside the arc is boxed by its two ends'
            // images: `g` is monotone, so the sub-span's image is the
            // sub-segment between them, and the box shrinks with the
            // span. Any other span gets the WHOLE-SEGMENT box, sound at
            // every window and tight at the full span.
            Pcurve::IsoArc {
                line,
                g0,
                gd,
                t0: start,
                angle,
                ..
            } => {
                if iso_arc_inside((t0, t1), *start, *angle) {
                    let (a, b) = (self.eval(t0), self.eval(t1));
                    return ChartWindow {
                        u_min: a.x.min(b.x),
                        u_max: a.x.max(b.x),
                        v_min: a.y.min(b.y),
                        v_max: a.y.max(b.y),
                    };
                }
                let (p0, b) = (line.point(*g0), line.point(*g0 + *gd));
                ChartWindow {
                    u_min: p0.x.min(b.x),
                    u_max: p0.x.max(b.x),
                    v_min: p0.y.min(b.y),
                    v_max: p0.y.max(b.y),
                }
            }
            // Both images are built from `f(t)`, read over the span at
            // the ends of `cos t`'s range there (over a whole period
            // those are `ρ = R ∓ r`, `geom::spiric_f_range`'s), and from
            // one bounded trigonometric channel, `sin t`'s range over the
            // span. So:
            //
            // - *Cap*: `p0 + pm·[f_min, f_max] + pa·[s_min, s_max]` —
            //   the amplitude box, the harmonic arm's own shape with
            //   `f`'s range in place of a cosine's.
            // - *Wall*: `atan2(f, d)` is MONOTONE in `f` at fixed `d`
            //   (increasing for `d > 0`, decreasing for `d < 0`,
            //   constant at `d = 0`), so the hull of its two ENDPOINT
            //   values over `[f_min, f_max]` is its exact range; the
            //   `v` channel is affine in `t`, so its endpoints are
            //   exact too.
            //
            // Over the span in `f` and `sin t`, so the box shrinks with
            // the span and is the whole period's at a whole period.
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => {
                // `f` and `sin t` over the span, read as the carrier's
                // cover reads its window (`geom::spiric_window`, the one
                // home of the spiric's window reading).
                let geom::SpiricWindow { f: (fa, fb), sin } = geom::spiric_window(
                    *major,
                    *minor,
                    *offset,
                    &geom::curves::boxes::ArcWindow::new(t0, t1),
                );
                let (f_min, f_max) = (fa.min(fb), fa.max(fb));
                let (s_min, s_max) = sin;
                match image {
                    SpiricImage::Cap { p0, pm, pa } => {
                        let span = |k: T, a: T| {
                            let (lo, hi) = ((k * f_min).min(k * f_max), (k * f_min).max(k * f_max));
                            let (sa, sb) = (a * s_min, a * s_max);
                            (lo + sa.min(sb), hi + sa.max(sb))
                        };
                        let (du_lo, du_hi) = span(pm.x, pa.x);
                        let (dv_lo, dv_hi) = span(pm.y, pa.y);
                        ChartWindow {
                            u_min: p0.x + du_lo,
                            u_max: p0.x + du_hi,
                            v_min: p0.y + dv_lo,
                            v_max: p0.y + dv_hi,
                        }
                    }
                    SpiricImage::Wall {
                        u0,
                        v0,
                        sense,
                        torus,
                    } => {
                        let u_sense = *sense * torus.mu::<T>();
                        // atan2: chart — the chart's own closed form
                        let (a_lo, a_hi) = (f_min.atan2(*offset), f_max.atan2(*offset));
                        let (u_a, u_b) = (*u0 + u_sense * a_lo, *u0 + u_sense * a_hi);
                        let (v_a, v_b) = (*v0 + *sense * t0, *v0 + *sense * t1);
                        ChartWindow {
                            u_min: u_a.min(u_b),
                            u_max: u_a.max(u_b),
                            v_min: v_a.min(v_b),
                            v_max: v_a.max(v_b),
                        }
                    }
                }
            }
            // The azimuth is strictly monotone in `t` (variant docs), so
            // its two endpoint values are its exact range over the span;
            // the second channel is a harmonic one and takes the
            // harmonic arm's box. Both are restriction-monotone.
            Pcurve::FocalSection(image) => focal_section_span_box(image, t0, t1),
            // Per overlapped piece, the channels' ranges over the piece
            // clipped to the span (`projected`'s docs): tight under
            // restriction.
            Pcurve::Projected(image) => image.chart_box(t0, t1),
        }
    }

    /// The azimuth channel shifted by `k` whole periods, as a length
    /// only through [`Period::times`]: a lift of the row, which is what a
    /// joint's deck element applies (`topo`'s `Deck::apply`). A lift is
    /// the row with that element, never a row of its own (C4: a row is
    /// its placed image), so certification refuses a lifted image as a
    /// row. [`Pcurve::map_affine`] with the first channel of
    /// every POINT translated by `k·period` and every vector left as
    /// it is: a whole-period shift is a translation of the chart, so
    /// a harmonic image's constant term, an iso image's start and a
    /// NURBS image's control net move, while the `cos`/`sin`/linear
    /// coefficients, an iso velocity or displacement, knots, weights
    /// and the parameter do not. Exact and structure-preserving, and
    /// it moves the lift WITHOUT touching the parameter, which is why the
    /// shift is not a re-derivation: the row stays the placed one, and
    /// only the walk's deck element names a lift.
    ///
    /// **An iso image's held value is moved as a value, not by a sum**
    /// ([`Period::moved`]): a seam column held at one end of a closed
    /// spline chart's domain, lifted one period, is held at the other end
    /// itself, where a translation would hold it at `lo + (hi − lo)`.
    ///
    /// `None` for a fitted image, which nothing maps (DL5.3): a lift
    /// reads it beside its deck element.
    #[must_use]
    pub fn shift_branch(&self, k: i32, period: Period<T>) -> Option<Self> {
        self.shift_along(crate::ssi::ChartAxis::U, k, period)
    }

    /// [`Pcurve::shift_branch`] on the SECOND channel, for the charts
    /// closed in `v` (sphere, torus, a net closed in `v`).
    #[must_use]
    pub fn shift_branch_v(&self, k: i32, period: Period<T>) -> Option<Self> {
        self.shift_along(crate::ssi::ChartAxis::V, k, period)
    }

    /// The image moved `k` whole periods of the channel `axis`: an iso
    /// image holding that channel has its held value moved
    /// ([`Period::moved`]); every other image is translated by
    /// `k·period`.
    fn shift_along(&self, axis: crate::ssi::ChartAxis, k: i32, period: Period<T>) -> Option<Self> {
        let held = |line: ChartLine<T>| ChartLine {
            axis,
            value: period.moved(line.value, k),
        };
        match self {
            Pcurve::IsoLine { line, at0, rate } if line.axis == axis => Some(Pcurve::IsoLine {
                line: held(*line),
                at0: *at0,
                rate: *rate,
            }),
            Pcurve::IsoArc {
                line,
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } if line.axis == axis => Some(Pcurve::IsoArc {
                line: held(*line),
                g0: *g0,
                gd: *gd,
                t0: *t0,
                angle: *angle,
                breaks: breaks.clone(),
                ends: ends.clone(),
            }),
            _ => match axis {
                crate::ssi::ChartAxis::U => self.translate(period.times(k), T::zero()),
                crate::ssi::ChartAxis::V => self.translate(T::zero(), period.times(k)),
            },
        }
    }
}

impl Pcurve<f64> {
    /// **The image's speed along each chart axis** over the carrier span
    /// `[t₀, t₁]`: `(s_u, s_v)` with `|u′(t)| ≤ s_u` and `|v′(t)| ≤ s_v`
    /// there, in chart units per unit of the carrier's parameter. The
    /// third fact beside [`Pcurve::eval`] and [`Pcurve::chart_box`];
    /// each form's derivation is `speed`'s module docs.
    ///
    /// # Errors
    ///
    /// [`NoSpeedBound`]: a rational or out-of-domain net image (fitted
    /// or general: the bound reads the held net), a net whose derivative bound does not
    /// certify on a knot span that `[t₀, t₁]` meets, at one knot or more, an arc rim with no sub-arc, a closed form outside its
    /// regime, a projected image through its chart's singular set.
    pub fn speed_bound(&self, t0: f64, t1: f64) -> Result<(f64, f64), NoSpeedBound> {
        if !(t0.is_finite() && t1.is_finite() && t0 <= t1) {
            return Err(NoSpeedBound::NotASpan);
        }
        if !speed::finite_input(self) {
            return Err(NoSpeedBound::NonFinite);
        }
        match self {
            Pcurve::Harmonic { u, v } => Ok(speed::harmonic_speeds(*u, *v)),
            Pcurve::IsoLine { line, rate, .. } => {
                let pl = line.vector(*rate);
                Ok((pl.x.abs(), pl.y.abs()))
            }
            Pcurve::IsoArc {
                line,
                gd,
                angle,
                breaks,
                ends,
                ..
            } => speed::iso_arc_speeds(line.vector(*gd), *angle, breaks, ends),
            Pcurve::General(image) => speed::general_speeds(image, (t0, t1)),
            Pcurve::Fitted(held) => speed::general_speeds(held_net::<f64>(held), (t0, t1)),
            Pcurve::Spiric {
                major,
                minor,
                offset,
                image,
            } => speed::spiric_speeds((*major, *minor, *offset), image, (t0, t1)),
            Pcurve::FocalSection(image) => speed::focal_section_speeds(image),
            Pcurve::Projected(image) => speed::projected_speeds(image, (t0, t1)),
        }
    }
}

/// A chart-space axis-aligned box: the conservative enclosure of a
/// row's image over a span ([`Pcurve::chart_box`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct ChartWindow<T: Real> {
    /// Lower azimuth/first-parameter bound.
    pub u_min: T,
    /// Upper azimuth/first-parameter bound.
    pub u_max: T,
    /// Lower second-parameter bound.
    pub v_min: T,
    /// Upper second-parameter bound.
    pub v_max: T,
}

impl<T: Real> ChartWindow<T> {
    /// The hull of two windows (fixed order, D9).
    pub fn hull(self, other: Self) -> Self {
        Self {
            u_min: self.u_min.min(other.u_min),
            u_max: self.u_max.max(other.u_max),
            v_min: self.v_min.min(other.v_min),
            v_max: self.v_max.max(other.v_max),
        }
    }

    /// `sup |v|` over the window: the larger magnitude of its two `v`
    /// ends, which bounds `|v|` everywhere in between.
    fn v_reach(&self) -> T {
        self.v_min.abs().max(self.v_max.abs())
    }
}

/// Which certified statement a [`PcurveCertifyError`] names — one
/// variant per documented check (the [`crate::certify::CertCheck`]
/// idiom).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcurveCheck {
    /// The carrier-parameter interval's forward-span check.
    ParamSpan,
    /// `|S(P(tᵢ)) − C(tᵢ)|` at a schedule sample — metres through the
    /// map (module docs).
    MapResidual,
    /// The between-samples envelope — metres: the closed-form lanes'
    /// sum of terms, or the fitted lane's hull sup.
    Envelope,
    /// The closed-form envelope on a periodic chart, refused with this
    /// one term over the band on its own ([`EnvelopeTerm`]). A refusal
    /// no single term carries names [`PcurveCheck::Envelope`].
    EnvelopeTerm(EnvelopeTerm),
    /// The placement integer: the whole turns the image constant is
    /// placed by in its chart's window ([`Placement::turns`]).
    ChartWinding,
    /// A class or form selection at derivation (D3's lane choice): which
    /// closed form images the carrier on the chart — a rim, ruling,
    /// parallel or meridian, a section's nappe or sense, the winding `β`,
    /// the Villarceau ladder. Zero takes the closed form; in band and
    /// definite take the general lane, so a refusal under this check is
    /// one where no general lane is written yet for a carrier the chart's
    /// incidence test does not show off it (`incidence::class_escalated`
    /// takes that test's witness), and it ends lever-only
    /// "not yet" ([`crate::recourse::not_yet`]), never as a defect or a
    /// tolerance offer.
    ChartClass,
    /// The general lane's own reading at the mint, for a carrier the
    /// chart's incidence test does not show off it: a circle D3's lane
    /// choice sent there, or a spline, whose only image it is (the
    /// projected lane's sector and nappe readings, relabelled in one place,
    /// `general_lane_refusal`): the lane cannot image this pose yet, a
    /// capability gap, so it ends lever-only "not yet" like
    /// [`PcurveCheck::ChartClass`]. Check 4's reading of a STORED image
    /// stays [`PcurveCheck::Sector`].
    GeneralLane,
    /// An identity check on a stored image's copied data at check 4: the
    /// spiric image's scalars, sense and chart premise, the focal
    /// section's sense, `β` and tube rate. The kernel copies them
    /// exactly, so a miss is a defect.
    ImageIdentity,
    /// The pcurve's azimuth extent against one period.
    AzimuthPeriod,
    /// A projected image's tube-angle extent against one period on a
    /// torus chart (the projected lane's own gate).
    TubePeriod,
    /// A curved chart's incidence test (`chart_incidence`,
    /// `incidence_over_span_as`, the cone conic's apex-height read): whether
    /// the carrier lies on the chart. Only a genuine incidence reading
    /// raises it.
    ChartIncidence,
    /// A projected image's sector condition: each piece in one `atan2`
    /// sector, clear of the chart's singular set.
    Sector,
}

/// One term of check 4's envelope — a slot of the bound the lemmas on
/// [`EnvelopeStatement::MapResidualClosedForm`] and
/// [`EnvelopeStatement::MapResidualProjected`] state. The closed-form
/// envelope reads four **incidence** terms (`Centre` to
/// `Drift`: the carrier against the chart, read off the carrier's own
/// coefficients and the chart's data, with no image involved) and two
/// **fidelity** terms (`FidelityU`, `FidelityV`: the stored image
/// against the one `certify` re-derives from the carrier). The projected
/// envelope reads `Incidence`, `Fidelity` and the two channel
/// fidelities. Both keep one array and name a refusal in one order; the
/// certified bound adds every slot except that the closed-form lane on
/// a cylinder, sphere or torus reads the two channel fidelities as the
/// legs of one displacement (`EnvelopeTerms::total`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeTerm {
    /// The carrier's centre is off the chart's axis — off the sphere's
    /// centre for a sphere meridian, off the spine for a torus meridian
    /// (its radial and axial parts as one vector). The torus parallel's
    /// rides in `Radius`, read with its pair.
    Centre,
    /// The carrier is not the class's circle or radius:
    /// - a turning class's `cos t`/`sin t` pair against the image's —
    ///   its radius, its winding and its plane read as one pair — on
    ///   the cylinder, the cone rim, the sphere's parallel and meridian
    ///   (a pole start's included) and the torus's meridian;
    /// - the torus parallel's whole residual: its constant `−w_r +
    ///   e·h·κ` read with its pair (`constant_and_pair`);
    /// - a meridian's constant radial against the cylinder's radius,
    ///   and a cone ruling's anchor off its generator;
    /// - a still class's (winding decided Zero) image constant at its
    ///   full length: `ρ`, or the torus's `R + r` plus the tube gap.
    Radius,
    /// A linear term the class has no room for: a cylinder line's
    /// radial direction, a cone ruling's direction off its generator,
    /// any circle class's `l`.
    Line,
    /// The motion a class admitted by its own decision: a cylinder
    /// meridian's radial pair `σ(a_r, b_r)` (its radial amplitude
    /// decided Zero), a cylinder rim's axial pair (decided Zero and
    /// written zero), and a still class's whole pair `σ(a, b)`, axial
    /// part included (its winding decided Zero).
    Drift,
    /// The stored image's first channel against the placed one check 4
    /// re-derives, metered at the chart's arm for it: on the harmonic
    /// lane its constant's offset read as it is; on the focal-section,
    /// spiric and projected lanes, whose envelopes are 3-D, the offset
    /// past half the channel's period (`placement_terms`), which a
    /// lifted copy reads and a drift does not. Either way a whole period
    /// off is a lifted copy, no row. The projected lane adds its own deck
    /// map's term here too: its `u_off`'s distance from a whole number of
    /// periods (`off_period`), times the arm.
    FidelityU,
    /// The stored image's second channel, as [`EnvelopeTerm::FidelityU`]
    /// reads the first; a free (length) channel carries no placement
    /// term.
    FidelityV,
    /// A projected image's carrier against the chart: the chart's
    /// implicit form composed along the carrier, in metres.
    Incidence,
    /// A projected image's stored carrier against the one re-derived
    /// from the edge's, through the projection's Lipschitz bound.
    Fidelity,
}

impl EnvelopeTerm {
    /// Every term, in the order a refusal is attributed (and the slots
    /// are added).
    const ALL: [EnvelopeTerm; 8] = [
        EnvelopeTerm::Centre,
        EnvelopeTerm::Radius,
        EnvelopeTerm::Line,
        EnvelopeTerm::Drift,
        EnvelopeTerm::FidelityU,
        EnvelopeTerm::FidelityV,
        EnvelopeTerm::Incidence,
        EnvelopeTerm::Fidelity,
    ];

    /// The term's slot in [`EnvelopeTerm::ALL`]. An exhaustive match,
    /// so a variant added to the enum does not compile until it has a
    /// slot, and the assertion below fails the build until `ALL` lists
    /// it there.
    const fn slot(self) -> usize {
        match self {
            EnvelopeTerm::Centre => 0,
            EnvelopeTerm::Radius => 1,
            EnvelopeTerm::Line => 2,
            EnvelopeTerm::Drift => 3,
            EnvelopeTerm::FidelityU => 4,
            EnvelopeTerm::FidelityV => 5,
            EnvelopeTerm::Incidence => 6,
            EnvelopeTerm::Fidelity => 7,
        }
    }
}

const _: () = {
    let mut i = 0;
    while i < EnvelopeTerm::ALL.len() {
        assert!(
            EnvelopeTerm::ALL[i].slot() == i,
            "EnvelopeTerm::ALL is the slot order"
        );
        i += 1;
    }
};
/// The number a fitted-lane refusal carries, named for what it IS.
///
/// The fitted lane's definite refusals each measured something
/// different, so each rides its own named arm: flattening them onto one
/// anonymous number loses the only thing a reader needs, what the
/// number means. Both are quantities the image producer projected out
/// of an enclosure when it refused. A decided limb's own reading rides
/// [`PcurveCertifyError::FittedLimb`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FittedMagnitude {
    /// A certified foot point would not converge: the last distance the
    /// projection saw, in metres, at the schedule parameter it gave up
    /// on.
    LastFootDistance {
        /// The schedule parameter.
        t: f64,
        /// The last distance seen.
        last_distance: f64,
    },
    /// A certified foot point of an edge ENDPOINT would not converge:
    /// the last distance the projection saw, in metres. There is no
    /// schedule parameter — the endpoint is not a schedule position —
    /// so this arm carries none rather than a placeholder.
    EndpointFootDistance {
        /// The last distance seen.
        last_distance: f64,
    },
}

/// **The decision a fitted certificate's structural refusal ends by**
/// ([`PcurveCertifyError::FittedCertificate`]): the ending the SSI door
/// gives the refusal it flattened ([`crate::ssi::SsiError::ending`]), or,
/// for the image producer's own, the one its decision earns.
///
/// It names the SSI arm rather than holding the error: `SsiError` has no
/// `PartialEq`, which this crate's refusals derive. Each SSI arm named
/// here ends alike whatever its fields hold, so [`FittedEnding::ending`]
/// reads that arm's ending off a stand-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FittedEnding {
    /// A certificate class no enclosure is written for yet
    /// ([`crate::ssi::SsiError::UnsupportedCertificate`]): "not yet".
    NotYet,
    /// Limb 1's certified foot point would not settle on its locus
    /// ([`crate::ssi::SsiError::FootPointInconclusive`]): limb 1's own
    /// decision ([`SsiLimb::check`]).
    FootUnsettled,
    /// The kernel's own image producer refused, or the image stops short
    /// of the edge it is stored for: the door's defect.
    Defect,
}

impl FittedEnding {
    /// The ending at `at`.
    #[must_use]
    pub fn ending(self, at: impl Into<ReadAt>) -> String {
        self.end().render(at)
    }

    /// [`Self::ending`]'s [`crate::recourse::End`]: the SSI door's not
    /// yet for a certificate class or a foot it cannot settle
    /// ([`crate::ssi::SsiError::UnsupportedCertificate`],
    /// [`crate::ssi::SsiError::FootPointInconclusive`] end so), the door's
    /// defect otherwise.
    #[must_use]
    pub const fn end(self) -> crate::recourse::End<'static> {
        use crate::recourse::End;
        match self {
            Self::NotYet | Self::FootUnsettled => End::NotYet(RefusedArm::SignCertain(None)),
            Self::Defect => End::Unsized(Unsized::Defect, RefusedArm::SignCertain(None)),
        }
    }
}

/// The closed kind tag of a [`Pcurve`] variant (D3), for a refusal
/// that names the image it was handed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PcurveKind {
    /// [`Pcurve::Harmonic`].
    Harmonic,
    /// [`Pcurve::IsoLine`].
    IsoLine,
    /// [`Pcurve::IsoArc`].
    IsoArc,
    /// [`Pcurve::Spiric`].
    Spiric,
    /// [`Pcurve::FocalSection`].
    FocalSection,
    /// [`Pcurve::Fitted`].
    Fitted,
    /// [`Pcurve::General`].
    General,
    /// [`Pcurve::Projected`].
    Projected,
}

impl PcurveKind {
    /// The kind of an image.
    pub fn of<T: Real>(p: &Pcurve<T>) -> Self {
        match p {
            Pcurve::Harmonic { .. } => Self::Harmonic,
            Pcurve::IsoLine { .. } => Self::IsoLine,
            Pcurve::IsoArc { .. } => Self::IsoArc,
            Pcurve::Spiric { .. } => Self::Spiric,
            Pcurve::FocalSection(_) => Self::FocalSection,
            Pcurve::Fitted(_) => Self::Fitted,
            Pcurve::General(_) => Self::General,
            Pcurve::Projected(_) => Self::Projected,
        }
    }

    /// The kind's display name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Harmonic => "Harmonic",
            Self::IsoLine => "IsoLine",
            Self::IsoArc => "IsoArc",
            Self::Spiric => "Spiric",
            Self::FocalSection => "FocalSection",
            Self::Fitted => "Fitted",
            Self::General => "General",
            Self::Projected => "Projected",
        }
    }
}

/// Typed pcurve-certification failure (D4 ¶3): actionable, closed enum.
#[derive(Clone, Debug, PartialEq)]
// The variant roster `topo`'s sample-coverage row reads (this
// crate's `test-support` feature, test builds only).
#[cfg_attr(
    feature = "test-support",
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(PcurveCertifyErrorKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum PcurveCertifyError {
    /// The face's chart is outside the certified lane. Plane and
    /// cylinder charts have exact closed-form images for every carrier
    /// the C5 table mints; cone/sphere/torus charts and `Nurbs`
    /// surfaces keep derive-on-demand status until their consumers land
    /// (M5 PR 7 for SSI-produced pcurves, PR 11 for tessellation trim).
    /// This is a *routing decision*, permanent until a PR moves it —
    /// never a runtime fallback (C5).
    UnsupportedChart {
        /// The surface kind.
        chart: geom::SurfaceKind,
    },
    /// A carrier the chart's incidence test does not show off it went to
    /// the general lane (D3's lane choice, or a spline's only image), and
    /// no general image is there for it ([`LaneGap`] says why: none
    /// written for the pair, or the lane does not image this pose). A capability gap, never a defect: it
    /// ends lever-only "not yet" ([`PcurveCheck::ChartClass`] for an
    /// unwritten pair, [`PcurveCheck::GeneralLane`] for an uncovered pose).
    NoGeneralLane {
        /// The chart kind.
        chart: geom::SurfaceKind,
        /// The carrier kind.
        carrier: geom::CurveKind,
        /// Why there is no image.
        gap: LaneGap,
    },
    /// The carrier's incidence on its chart ([`PcurveCheck::ChartIncidence`])
    /// refused: decided off it (the edge is not on its face, a body defect
    /// no lane will ever image), read at a pose where the chart holds no
    /// curve of its kind, or in band. Read through [`IncidenceRead::of`].
    Incidence(IncidenceRefusal),
    /// The image offered is not the carrier's image: a harmonic image
    /// for a carrier with no `{1, cos, sin, t}` form, a spiric image
    /// whose stored scalars are not the carrier's, a fitted-grade image
    /// on an analytic chart. No constructor mints one, so it is a wiring
    /// defect or a hand-built image.
    ImageMismatch {
        /// The image kind.
        image: PcurveKind,
        /// What disagrees, named.
        why: &'static str,
    },
    /// A [`Pcurve::Fitted`] or [`Pcurve::General`] image was handed to
    /// the closed-form door ([`PcurveCache::certify`]), which certifies
    /// closed-form images only: a call at the wrong door, whose lever is
    /// the door the image certifies at.
    FittedGradeAtClosedFormDoor {
        /// The image kind.
        image: PcurveKind,
    },
    /// A [`Pcurve::Fitted`] or [`Pcurve::General`] image needed the
    /// fitted door with **none in hand** — at check 4 of the fitted
    /// lane, where [`crate::FittedLane`] derives its hull bound, or
    /// in the mint, before any check, where it derives a general image.
    /// The door is absent either because the scalar may not certify (a
    /// dual, D1 2026-08-19: certification arithmetic, C9, is not
    /// reachable from it) or because a caller at a certifying scalar
    /// withheld it; this crate cannot tell which, and the refusal says
    /// only what is true of both.
    FittedLaneUnsupported {
        /// The scalar the check ran at ([`geom_core::Real::NAME`]).
        scalar: &'static str,
    },
    /// A projected image's piece is not in one `atan2` sector: its hull
    /// reaches, or comes within the band of, the chart's singular set —
    /// a sphere's pole, the cone's axis or apex, a torus's tube core —
    /// or a stored piece leaves the half-plane its branch centre names.
    /// The derivation refines pieces up to a cap before refusing; a
    /// carrier through the singular set has no one-branch image.
    SectorRefused {
        /// The piece (or, for [`projected::SectorChannel::Lever`], the
        /// carrier's knot span) that refused.
        piece: u32,
        /// Which channel's sector refused.
        channel: projected::SectorChannel,
    },
    /// An iso image was offered outside the iso lane's certified
    /// inventory, with the exact boundary named. The refused set is:
    /// a non-boundary ROW
    /// under the arc-rim class (the seam class certifies an interior
    /// COLUMN by the de Boor collapse, `crate::nurbs_iso`, the cap class
    /// an interior row the same way on the transposed chart, and both
    /// refuse one outside the domain); an
    /// interior column or row of a chart whose weight net varies along both
    /// parameters (the collapsed row's weights are computed, so no
    /// stored carrier shares its space); a
    /// degenerate iso (its moving chart channel does not definitely move
    /// over the span; a line slanted in its chart is no iso image and is
    /// stated as a curve in UV, so no diagonal reaches this lane); an image that
    /// leaves the chart's parameter domain, where the hull bound does
    /// not hold; a carrier whose spline structure is not the traversed
    /// column's, or whose weights are not positive (the convex-hull
    /// hypothesis itself); a seam-class image over a non-spline
    /// carrier; a LINE carrier on a RATIONAL column or row (the Greville hull
    /// is a linear-precision fact the rational basis does not have). A
    /// rational CHART and an ARC-parameterized cap rim are not in that
    /// set — both certify, through the seam and arc-rim classes. Nor is
    /// an intersection locus that is not a boundary column: since
    /// PCURVE P-2 (#498) the mint derives its image and stores it as
    /// [`Pcurve::General`] instead of refusing. Typed and permanent until a unit moves it — never a
    /// runtime fallback (C5).
    IsoUnsupported {
        /// The refused class, named.
        what: &'static str,
    },
    /// The row or column read from the chart would not re-wrap as a
    /// curve —
    /// unreachable for a chart that already validated, and surfaced
    /// with the spline layer's own refusal rather than swallowed
    /// (D4 ¶2).
    ChartRow {
        /// The spline layer's typed refusal of the row read.
        source: Built<SplineError>,
    },
    /// A certificate limb of the fitted lane refused definitely: which
    /// limb, and what the classifier saw of its value
    /// ([`geom_core::MarginDiag`], for the message only), as
    /// `edge_nurbs`' `Limb` carries it: a point at `f64`, and at
    /// `Interval` the enclosure, rendered `[lo, hi] m`. What that value
    /// measures here is this door's to say
    /// ([`PcurveCertifyError::ending`]).
    FittedLimb {
        /// The limb that refused.
        limb: SsiLimb,
        /// What the classifier saw of its value.
        margin: geom_core::MarginDiag,
    },
    /// The wall's image of the locus stopped before there was an image
    /// to certify: where on the carrier, why, and the length the reading
    /// turned on, or the bound on its work that ran out
    /// ([`crate::WallImageStop`]).
    WallImage(crate::WallImageStop),
    /// The fitted lane's SSI certificate, or its image producer,
    /// refused structurally, **flattened to its actionable parts** rather
    /// than nested whole: which limb, why, the number measured, and the
    /// decision it ends by ([`FittedEnding`], the SSI door's ending of
    /// the refusal it flattened). A limb's decided refusal is
    /// [`PcurveCertifyError::FittedLimb`].
    FittedCertificate {
        /// The SSI limb that refused, when the refusal names one.
        limb: Option<SsiLimb>,
        /// The refusal's own reason.
        what: &'static str,
        /// The number this refusal measured, named for what it IS —
        /// `None` when the refusal is structural and measured nothing.
        ///
        /// Never an escalation's diagnostic: every value reaching here
        /// belongs to a definite refusal. Escalations are a separate
        /// variant ([`PcurveCertifyError::FittedEscalated`]), which
        /// carries the classifier's diagnostic whole.
        magnitude: Option<FittedMagnitude>,
        /// The decision the refusal ends by.
        ending: FittedEnding,
    },
    /// The general image's producer could not re-express its image on
    /// the carrier's own parameter domain: the domain door's refusal,
    /// carried whole, as the plane × NURBS lane carries it from the same
    /// producer ([`crate::PlaneNurbsRefusal::CarrierDomain`]).
    CarrierDomain(crate::edge_nurbs::CarrierDomainRefusal),
    /// The fitted lane's limb 2 has no certified net of the carrier
    /// over a span of the image's domain: the carrier-enclosure door's
    /// refusal, naming the carrier's kind and the span, carried whole as
    /// the edge certificate carries it
    /// ([`crate::PlaneNurbsRefusal::CarrierEnclosure`]).
    CarrierEnclosure(crate::CarrierEnclosureRefusal),
    /// A fitted-lane classification ESCALATED — D4 ¶3's
    /// escalate-never-guess, at the SSI door rather than at one of this
    /// module's own schedule checks. It ends by the SSI decision it
    /// names, as it does at the SSI door ([`SsiDecision::ending`]).
    ///
    /// The classifier's [`Indeterminate`] is carried WHOLE, so the
    /// margin, the band it was judged against and the predicate's name
    /// travel together: a margin without its band cannot be read.
    FittedEscalated {
        /// The SSI decision that escalated.
        decision: SsiDecision,
        /// The classifier's diagnostic, whole.
        cause: Indeterminate,
    },
    /// The stored carrier-parameter interval is not forward — the same
    /// `he_plus` contract [`crate::certify::CertifyError::IntervalNotForward`]
    /// enforces on the carrier itself.
    IntervalNotForward,
    /// The image stores windings no closed-form table holds — more than
    /// one turn per carrier period ([`Channel::Angle`]): a helix-like
    /// or multiply-wound image this lane cannot certify in closed form.
    /// Typed, never approximated.
    ChartWindingUnsupported,
    /// A harmonic image's channels are not its chart's: an angle where
    /// the chart's coordinate has no period, a free channel or a conic's
    /// height where it is an angle, or a conic's height off a plane
    /// ([`check_channels`]). Structure, compared with no decision.
    ChannelKindMismatch {
        /// The surface kind.
        chart: geom::SurfaceKind,
    },
    /// A harmonic row's stored windings are not the windings its
    /// carrier's derivation names on its chart (C4: windings are
    /// structure a certificate compares exactly). `[u, v]`, `None` for a
    /// free channel.
    WindingMismatch {
        /// The row's windings.
        stored: [Option<i32>; 2],
        /// The derivation's.
        derived: [Option<i32>; 2],
    },
    /// The pcurve's azimuth extent definitely exceeds one full period —
    /// the chart-side counterpart of
    /// [`crate::certify::CertifyError::WindingExceeded`].
    AzimuthPeriodExceeded,
    /// The edge's span sits on a mark of its chart's window more whole
    /// turns away than an `i32` counts (`Placement::turns`): its image
    /// names no copy the kernel can store.
    PlacementTurnsExceeded,
    /// A projected image's tube angle definitely sweeps more than one
    /// period on a torus chart. Only the projected lane emits it: the
    /// focal-section and spiric-wall lanes leave a span past a period to
    /// the edge certificate's `IntervalSpan::Winding`.
    TubePeriodExceeded,
    /// A stated image definitely misses its carrier at a point the
    /// bound's search located off the schedule
    /// (`closed_bound::verdict`): `|C(t) − S(P(t))|` read past the band
    /// there, at [`PcurveCheck::MapResidual`].
    MissLocated {
        /// What the classifier saw of the miss.
        margin: geom_core::MarginDiag,
    },
    /// A certified residual definitely exceeded the tolerance band: the
    /// pcurve does not represent the carrier through the map (D4 ¶2).
    ResidualExceeded {
        /// The check that failed.
        check: PcurveCheck,
        /// The schedule sample index (0 for span-wide checks).
        sample: u32,
    },
    /// A classification escalated (sliver band or poison) — D4 ¶3's
    /// escalate-never-guess.
    Escalated {
        /// The check that escalated.
        check: PcurveCheck,
        /// The schedule sample index.
        sample: u32,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// The linear band could not be built from the run's tolerance.
    Band(BandError),
}

impl PcurveCertifyError {
    /// Every arm's text but an escalation's, whose ending reads the door
    /// ([`PcurveCertifyError::render`]).
    fn write_payload(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnsupportedChart { chart } if crate::edge_nurbs::unprojected(*chart) => write!(
                f,
                "pcurve certification: only a parallel or a meridian is imaged on a {} chart \
                 yet; the geometry is valid",
                chart.name()
            ),
            Self::UnsupportedChart { chart } => write!(
                f,
                "pcurve certification: no {}-chart lane covers this pcurve — every \
                 analytic chart certifies its closed-form (Harmonic) classes, a NURBS \
                 chart routes through its description-driven \
                 iso/fitted lanes instead of this door, and an image outside the chart's \
                 harmonic family belongs to the fitted lane where one exists",
                chart.name()
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: LaneGap::Unwritten,
            } => write!(
                f,
                "pcurve certification: the {} carrier is on the {} chart but is none of its own \
                 curves, so no closed form images it, and its general image is not written yet \
                 for this pair",
                carrier.name(),
                chart.name()
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: LaneGap::Pose { piece, channel },
            } => write!(
                f,
                "pcurve certification: the {} carrier is on the {} chart but is none of its own \
                 curves, and its general (projected) image does not yet cover this pose: piece \
                 {piece}: {}. Recourse: {POSE_LEVER}",
                carrier.name(),
                chart.name(),
                channel.describe()
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: LaneGap::Envelope,
            } => write!(
                f,
                "pcurve certification: the {} carrier is on the {} chart but is none of its own \
                 curves, and its general (projected) image's certificate does not yet bound \
                 this pose. Recourse: {ENVELOPE_LEVER}",
                carrier.name(),
                chart.name(),
            ),
            Self::NoGeneralLane {
                chart,
                carrier,
                gap: LaneGap::Image,
            } => write!(
                f,
                "pcurve certification: the {} carrier is on the {} chart but is none of its own \
                 curves, and its general image does not yet follow it over this edge. \
                 Recourse: {IMAGE_LEVER}",
                carrier.name(),
                chart.name(),
            ),
            // The payload says what was read; the ending says what to do,
            // and it is the read's at the door ([`IncidenceRead::ending`]),
            // so no recourse is written here.
            Self::Incidence(refusal) => refusal.write_at::<PcurveCheck>(f),
            Self::ImageMismatch { image, why } => write!(
                f,
                "pcurve certification: the {} image offered is not its carrier's image at \
                 this door — {why}",
                image.name()
            ),
            Self::FittedGradeAtClosedFormDoor { image } => write!(
                f,
                "pcurve certification: a {} image is fitted-grade, and the closed-form door \
                 certifies closed-form images only",
                image.name()
            ),
            Self::FittedLaneUnsupported { scalar } => write!(
                f,
                "pcurve certification: a fitted chart image needs the fitted door at the \
                 {scalar} scalar, which derives such an image and certifies its \
                 between-samples bound, and none was in hand"
            ),
            Self::IsoUnsupported { what } => write!(
                f,
                "pcurve certification: the iso-line lane refuses this class — {what}"
            ),
            Self::ChartRow { source } => write!(
                f,
                "pcurve certification: the chart's control net, or the row or column read \
                 from it, is not valid spline structure — {source}"
            ),
            Self::FittedCertificate {
                limb,
                what,
                magnitude,
                ..
            } => write!(
                f,
                "pcurve certification: the fitted lane's certificate refused{} — {what}{}",
                match limb {
                    Some(l) => format!(" at {}", l.name()),
                    None => String::new(),
                },
                match magnitude {
                    Some(FittedMagnitude::LastFootDistance { t, last_distance }) => format!(
                        " (the projection's last distance was {last_distance:e} m at t = {t:e})"
                    ),
                    Some(FittedMagnitude::EndpointFootDistance { last_distance }) => format!(
                        " (the projection's last distance at the endpoint was {last_distance:e} m)"
                    ),
                    None => String::new(),
                }
            ),
            Self::MissLocated { margin } => write!(
                f,
                "pcurve certification: the image misses its carrier by {margin:e} m at a point \
                 located between the schedule's samples, past the tolerance band — the pcurve \
                 does not represent the carrier through the map (D4 ¶2)"
            ),
            Self::FittedLimb { limb, margin } => write!(
                f,
                "pcurve certification: the fitted lane's certificate refused at {} — a \
                 certificate limb exceeded ε (limb residual {margin:e} m)",
                limb.name()
            ),
            Self::WallImage(stop) => write!(
                f,
                "pcurve certification: the wall's image of the locus stopped — {stop}"
            ),
            Self::CarrierDomain(refusal) => {
                write!(f, "pcurve certification: {}", refusal.payload())
            }
            Self::CarrierEnclosure(refusal) => write!(
                f,
                "pcurve certification: the fitted lane's certificate refused at limb 2 — \
                 {refusal}"
            ),
            Self::FittedEscalated { decision, cause } => write!(
                f,
                "pcurve certification: the fitted lane's certificate escalated — {}",
                crate::recourse::undecided_at(cause, decision, None)
            ),
            Self::Escalated {
                check,
                sample,
                cause,
            } => check.write_escalated(f, *sample, cause),
            Self::IntervalNotForward => write!(
                f,
                "pcurve certification: the carrier-parameter interval is not forward — a \
                 pcurve shares the edge's he_plus-forward parameter (D1)"
            ),
            Self::ChartWindingUnsupported => write!(
                f,
                "pcurve certification: the image winds more than once per turn of its \
                 carrier — this lane certifies closed-form chart images only"
            ),
            Self::ChannelKindMismatch { chart } => write!(
                f,
                "pcurve certification: the image's channels are not the {} chart's \
                 — an angle is stored where the chart's coordinate has no period, or the \
                 other way round",
                chart.word()
            ),
            Self::WindingMismatch { stored, derived } => write!(
                f,
                "pcurve certification: the row winds {} times, and its carrier winds {} \
                 times on this chart",
                Windings(stored),
                Windings(derived)
            ),
            Self::SectorRefused { piece, channel } => write!(
                f,
                "pcurve certification: piece {piece} of the projected image is not in one \
                 atan2 sector — {}",
                channel.describe()
            ),
            Self::PlacementTurnsExceeded => write!(
                f,
                "pcurve certification: the edge's parameter span sits more than 2³¹ turns \
                 from its chart's window, and its image names no copy the kernel stores"
            ),
            Self::AzimuthPeriodExceeded => write!(
                f,
                "pcurve certification: the pcurve winds more than one full period around \
                 the chart (the winding gate, chart side)"
            ),
            Self::TubePeriodExceeded => write!(
                f,
                "pcurve certification: the projected image's tube angle sweeps more than \
                 one full period of the torus (the winding gate, tube side)"
            ),
            Self::ResidualExceeded { check, sample } => check.write_exceeded(f, *sample),
            Self::Band(e) => write!(f, "pcurve certification: {}", e.payload()),
        }
    }
}

/// The payload alone: the ending is read at the door that reports the
/// refusal ([`PcurveCertifyError::render`]).
/// A pair of per-channel winding counts as a sentence reads them,
/// `(1, unwound)`: a channel with no count reads `unwound`.
struct Windings<'a>(&'a [Option<i32>; 2]);

impl core::fmt::Display for Windings<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let one = |w: Option<i32>| w.map_or_else(|| "unwound".to_owned(), |n| n.to_string());
        write!(f, "({}, {})", one(self.0[0]), one(self.0[1]))
    }
}

impl core::fmt::Display for PcurveCertifyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.write_payload(f)
    }
}

impl crate::recourse::Ended for PcurveCertifyError {
    fn ended(&self, at: ReadAt) -> String {
        self.render(at)
    }
}

impl std::error::Error for PcurveCertifyError {}

impl PcurveCertifyError {
    /// **The chart and carrier kinds this refusal names**: the chart kind
    /// the description named and the carrier's, for a carrier read off
    /// its chart by a closed-form arm, decided or at a pose
    /// ([`IncidenceRefusal::kinds`]), and for a pair with no general image
    /// ([`Self::NoGeneralLane`]); `None` for every other refusal. A reader
    /// checks a refusal names the face and edge it was read of here,
    /// against the body's own kinds.
    #[must_use]
    pub fn chart_carrier_kinds(&self) -> Option<(geom::SurfaceKind, geom::CurveKind)> {
        match self {
            Self::Incidence(refusal) => refusal.kinds(),
            Self::NoGeneralLane { chart, carrier, .. } => Some((*chart, *carrier)),
            _ => None,
        }
    }

    /// The check this refusal restates, or `None` for a refusal no check
    /// of this door owns ([`Self::decision`]'s first half).
    #[must_use]
    pub fn refused_check(&self) -> Option<PcurveCheck> {
        self.decision().map(|(check, _)| check)
    }

    /// The margin this refusal's check refused by, where its verdict kept
    /// one ([`RefusedArm::SignCertain`]).
    pub(crate) fn refused_margin(&self) -> Option<geom_core::MarginDiag> {
        match self.decision() {
            Some((_, RefusedArm::SignCertain(margin))) => margin,
            _ => None,
        }
    }

    /// The check this refusal restates and the arm it refused on: its
    /// decision where that is a check of this door
    /// ([`Decision::Check`]), `None` for every other decision.
    fn decision(&self) -> Option<(PcurveCheck, RefusedArm<'_>)> {
        match self.decided() {
            Decision::Check(check, arm) => Some((check, arm)),
            Decision::SsiUndecided(..)
            | Decision::Ssi(_)
            | Decision::OneArc(_)
            | Decision::Fitted(_)
            | Decision::Lever(_)
            | Decision::Unsized(_)
            | Decision::NotYet
            | Decision::KernelLimit { .. } => None,
        }
    }

    /// **The decision this refusal is a refused arm of**, one per arm
    /// (D4 ¶1 (i)): the exhaustive match a new arm names its decision in
    /// before it compiles, which [`Self::ending`] and [`Self::decision`]
    /// both read.
    pub(crate) fn decided(&self) -> Decision<'_, PcurveCheck> {
        let definite = RefusedArm::SignCertain(None);
        match self {
            Self::Escalated { check, cause, .. } => {
                Decision::Check(general(*check), RefusedArm::Undecided(cause))
            }
            // An envelope's definite refusal is the miss measured under it
            // ([`envelope_verdict`]), and so ends as the miss.
            Self::ResidualExceeded {
                check: PcurveCheck::Envelope | PcurveCheck::EnvelopeTerm(_),
                ..
            } => Decision::Check(PcurveCheck::MapResidual, definite),
            Self::ResidualExceeded { check, .. } => Decision::Check(general(*check), definite),
            Self::MissLocated { margin } => Decision::Check(
                PcurveCheck::MapResidual,
                RefusedArm::SignCertain(Some(*margin)),
            ),
            // A carrier off its wall is limb 1's decided refusal, as the
            // certificate's own is; the other stops end as the SSI door
            // ends them.
            Self::WallImage(crate::WallImageStop::OffWall { margin, .. }) => {
                Decision::Ssi(crate::ssi::SsiError::CertificateLimb {
                    limb: SsiLimb::OnLocus,
                    margin: *margin,
                })
            }
            Self::WallImage(stop) => Decision::Ssi(crate::ssi::SsiError::WallImage(*stop)),
            Self::FittedLimb { limb, margin } => {
                match PcurveCheck::of_fitted_limb(*limb) {
                    Some(check) => Decision::Check(check, RefusedArm::SignCertain(Some(*margin))),
                    // A limb this door never decides ends as the SSI
                    // door ends it.
                    None => Decision::Ssi(crate::ssi::SsiError::CertificateLimb {
                        limb: *limb,
                        margin: *margin,
                    }),
                }
            }
            Self::IntervalNotForward => Decision::Check(PcurveCheck::ParamSpan, definite),
            Self::AzimuthPeriodExceeded => Decision::Check(PcurveCheck::AzimuthPeriod, definite),
            Self::PlacementTurnsExceeded => Decision::Check(PcurveCheck::ChartWinding, definite),
            Self::TubePeriodExceeded => Decision::Check(PcurveCheck::TubePeriod, definite),
            // The check and the arm its read carries, which a row
            // restates; it ends by the read ([`Self::ending`]).
            Self::Incidence(refusal) => Decision::Check(PcurveCheck::ChartIncidence, refusal.arm()),
            Self::NoGeneralLane {
                gap: LaneGap::Unwritten,
                ..
            } => Decision::Check(PcurveCheck::ChartClass, definite),
            Self::NoGeneralLane {
                gap: LaneGap::Pose { .. } | LaneGap::Envelope | LaneGap::Image,
                ..
            } => Decision::Check(PcurveCheck::GeneralLane, definite),
            // A stored image's copied structure: its identity, its
            // channels' kinds, its windings (C4), compared exactly.
            Self::ImageMismatch { .. }
            | Self::ChannelKindMismatch { .. }
            | Self::WindingMismatch { .. } => Decision::Check(PcurveCheck::ImageIdentity, definite),
            // A stored piece's sector condition decided refused (the
            // derivation's own refusal is relabelled `NoGeneralLane`).
            Self::SectorRefused { .. } => Decision::Check(PcurveCheck::Sector, definite),
            Self::FittedEscalated { decision, cause } => Decision::SsiUndecided(*decision, cause),
            // A lane choice (D3) or a lane's capability gap: a chart, an
            // iso class, a winding count or a carrier span no lane covers
            // yet.
            Self::UnsupportedChart { .. }
            | Self::IsoUnsupported { .. }
            | Self::ChartWindingUnsupported
            | Self::CarrierEnclosure(_) => Decision::NotYet,
            // A validated chart re-wraps every row it is read at.
            Self::ChartRow { .. } => Decision::Unsized(Unsized::Defect),
            Self::FittedCertificate { ending, .. } => Decision::Fitted(*ending),
            Self::CarrierDomain(_) => Decision::Lever(Lever::CarrierDomain),
            Self::FittedLaneUnsupported { .. } => Decision::Lever(Lever::FittedDoor),
            Self::FittedGradeAtClosedFormDoor { .. } => Decision::Lever(Lever::FittedGradeDoor),
            // The run's linear band: K·ε overflowed or rounded back onto
            // ε (`Band::linear`), so a smaller tolerance; a lever arm is
            // no linear band's, so a band its caller built, by its own.
            Self::Band(BandError::InvalidValue { .. } | BandError::Empty { .. }) => {
                Decision::Lever(Lever::Tolerance)
            }
            Self::Band(e @ BandError::InvalidLeverArm { .. }) => {
                Decision::Lever(Lever::Band(e.recourse()))
            }
        }
    }

    /// The ending this refusal's decision gives it, read at `at`
    /// ([`Self::decided`], through the one decision table's
    /// [`crate::recourse::Decision::ending`]); an incidence refusal ends
    /// by its read instead ([`IncidenceRead::ending`], E1d's door rule).
    #[must_use]
    pub fn ending(&self, at: impl Into<ReadAt>) -> String {
        let at = at.into();
        self.own_ending(at)
            .unwrap_or_else(|| self.decided().ending(at))
    }

    /// The ending this door reads off the refusal itself rather than off
    /// its decision, or `None`: an incidence refusal's read.
    pub(crate) fn own_ending(&self, at: ReadAt) -> Option<String> {
        IncidenceRead::of(self).map(|read| read.ending(at))
    }

    /// **This refusal's standing at `at`**, the class of its ending
    /// ([`crate::recourse::Standing`]): an incidence refusal's by its read
    /// ([`IncidenceRead::standing`]), every other by its decision
    /// ([`Self::decided`]).
    pub fn standing(&self, at: impl Into<ReadAt>) -> crate::recourse::Standing {
        let at = at.into();
        IncidenceRead::of(self)
            .map_or_else(|| self.decided().standing(at), |read| read.standing(at))
    }

    /// This refusal's text read at `at`: its payload ended by its
    /// decision's ending there ([`Self::ending`]), an escalation at the
    /// SSI door in that door's undecided sentence.
    #[must_use]
    pub fn render(&self, at: impl Into<ReadAt>) -> String {
        let at = at.into();
        match self {
            Self::FittedEscalated { decision, cause } => format!(
                "pcurve certification: the fitted lane's certificate escalated — {}",
                cause.undecided(decision, decision.ending(cause, at))
            ),
            _ => self.with_ending(&self.ending(at)),
        }
    }

    /// The refusal's text followed by `ending`: the one spelling of an
    /// escalation's text and of a payload with its ending.
    fn with_ending(&self, ending: &str) -> String {
        format!("{}. {ending}", self.payload())
    }

    /// The payload alone, as `Display` writes it.
    fn payload(&self) -> impl core::fmt::Display + '_ {
        core::fmt::from_fn(|f| self.write_payload(f))
    }

    /// Whether this is a definite refusal on a certified upper bound on
    /// the miss ([`PcurveCheck::bounds_a_miss`]): it says only that the
    /// certificate cannot show the image represents the carrier.
    #[must_use]
    pub fn refuses_on_a_bound(&self) -> bool {
        self.decision().is_some_and(|(check, arm)| {
            matches!(arm, RefusedArm::SignCertain(_)) && check.bounds_a_miss()
        })
    }
}

impl DoorCheck for PcurveCheck {
    /// The one ending a refusal of this check carries on `arm`, read at
    /// `at` (D4 ¶1 (i)). An incidence refusal ends by its read instead
    /// ([`PcurveCertifyError::ending`], [`IncidenceRead::ending`]).
    fn recourse(self, arm: RefusedArm<'_>, at: impl Into<ReadAt>) -> String {
        self.end(arm).render(at)
    }

    fn end(self, arm: RefusedArm<'_>) -> crate::recourse::End<'_> {
        use crate::recourse::End;
        match self.routing() {
            Routing::Sized(decision) => End::Sized(decision, arm),
            Routing::Unsized(decision) => End::Unsized(decision, arm),
            Routing::NotYet => End::NotYet(arm),
            Routing::Incidence => IncidenceRead::arm_end(arm),
        }
    }
}

pub use crate::recourse::{
    FITTED_GRADE_DOOR_RECOURSE, PENDING_SURFACE_RECOURSE, fitted_door_recourse,
};

/// How a refusal of a [`PcurveCheck`] ends: as a span decision read on
/// the image where the check restates one ([`SpanDecision`]), and
/// otherwise as a decision with no size.
#[derive(Clone, Copy)]
enum Routing {
    Sized(SizedDecision),
    Unsized(Unsized),
    /// Lever-only "not yet", never a defect or a tolerance: a lane choice
    /// with no general lane written ([`PcurveCheck::ChartClass`]), and a
    /// written general lane that cannot image this pose yet
    /// ([`PcurveCheck::GeneralLane`]).
    NotYet,
    /// A carrier's incidence on its chart ([`PcurveCheck::ChartIncidence`]):
    /// ended by its read ([`IncidenceRead::ending`]). A refusal that
    /// carries its read ends by it ([`PcurveCertifyError::ending`]); the
    /// check alone reads it back off the arm ([`IncidenceRead::arm_ending`]).
    Incidence,
}

impl PcurveCheck {
    /// The check's name in words, for a holder that names the check a
    /// refusal restates.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::ParamSpan => "parameter-span",
            Self::MapResidual => "map-residual",
            Self::Envelope | Self::EnvelopeTerm(_) => "between-samples envelope",
            Self::ChartWinding => "placement",
            Self::ChartClass => "chart-class",
            Self::GeneralLane => "general-lane",
            Self::ImageIdentity => "image-identity",
            Self::AzimuthPeriod => "azimuth-period",
            Self::TubePeriod => "tube-period",
            Self::ChartIncidence => "chart-incidence",
            Self::Sector => "sector",
        }
    }

    fn routing(self) -> Routing {
        match self {
            // The image's span is the edge's image-span check.
            Self::ParamSpan => match crate::CertCheck::ImageSpan.span() {
                Some((decision, side)) => Routing::Sized(decision.on(side)),
                None => unreachable!("ImageSpan is a span check"),
            },
            // The winding on a spline image, which can sweep past a period
            // no edge check counts (the projected lane's gate): a stored
            // contradiction.
            Self::AzimuthPeriod | Self::TubePeriod => {
                Routing::Sized(SpanDecision::Winding.on(StoredContradiction))
            }
            // A lane choice whose general lane is not written yet (D3), and
            // a written general lane's capability gap on this pose:
            // lever-only "not yet", never a defect, never a tolerance.
            Self::ChartClass | Self::GeneralLane => Routing::NotYet,
            // The placement integer and the stored copies the kernel
            // writes exactly.
            Self::ChartWinding | Self::ImageIdentity | Self::Sector => {
                Routing::Unsized(Unsized::Defect)
            }
            Self::ChartIncidence => Routing::Incidence,
            // A sample's residual is the miss at that sample, on a
            // fitted image as well as an exact one.
            Self::MapResidual => Routing::Unsized(Unsized::Fit),
            // The envelope and each of its terms bound a part of the
            // miss from above, and the parts share `t`, so they can
            // partly cancel: a loose bound contradicts nothing stored.
            Self::Envelope | Self::EnvelopeTerm(_) => {
                #[cfg(test)]
                if mutants::envelope_fit() {
                    return Routing::Unsized(Unsized::Fit);
                }
                Routing::Unsized(Unsized::Bound)
            }
        }
    }

    /// Whether this check refuses on a certified upper bound on a miss
    /// rather than on the miss: its refusal says only that the
    /// certificate cannot show the image represents the carrier.
    #[must_use]
    pub fn bounds_a_miss(self) -> bool {
        matches!(self.routing(), Routing::Unsized(Unsized::Bound))
    }

    /// What a decided SSI limb measures at this door, as the check it
    /// restates. The door decides it, not the limb: here the image `P`
    /// is the STORED one, so the hull's value at a break,
    /// `|S(P(t)) − C(t)|`, is the stored image's own miss there, where
    /// at the SSI door `P` is a witness and the same value over-reads
    /// the carrier's distance from the surface ([`SsiLimb::check`]).
    /// The hull's sup is the envelope over the window. A limb this door
    /// never decides is `None`: among them [`SsiLimb::ImageMiss`], the
    /// SSI door's tell, which this door does not run, since its image
    /// is the one under judgement and a miss at a break is that image's
    /// whichever side the carrier lies.
    fn of_fitted_limb(limb: SsiLimb) -> Option<Self> {
        match limb {
            SsiLimb::HullSupChart => Some(Self::Envelope),
            SsiLimb::HullValueChart => Some(Self::MapResidual),
            SsiLimb::OnLocus
            | SsiLimb::HullSup
            | SsiLimb::HullValue
            | SsiLimb::ImageMiss
            | SsiLimb::Tube => None,
        }
    }

    /// The plane × NURBS incidence limb this check of an exact image's
    /// certificate restates, where `OnPair`'s lane reads its wall side
    /// through that image ([`crate::plane_nurbs_incidence`]):
    /// [`Self::of_fitted_limb`] read back. The map residual is
    /// `|S(P(t)) − C(t)|` at a point, [`SsiLimb::HullValueChart`]'s
    /// quantity, and the chart's incidence read bounds that from below
    /// (a sample's distance from the chart), so it restates the same
    /// limb; the envelope (or one of its terms) bounds it over
    /// the span, [`SsiLimb::HullSupChart`]'s. `None` for a check that
    /// restates no limb.
    #[must_use]
    pub fn incidence_limb(self) -> Option<SsiLimb> {
        match self {
            Self::MapResidual | Self::ChartIncidence => Some(SsiLimb::HullValueChart),
            Self::Envelope | Self::EnvelopeTerm(_) => Some(SsiLimb::HullSupChart),
            Self::ParamSpan
            | Self::ChartWinding
            | Self::ChartClass
            | Self::GeneralLane
            | Self::ImageIdentity
            | Self::AzimuthPeriod
            | Self::TubePeriod
            | Self::Sector => None,
        }
    }
}

/// **Which sup-norm a certificate's envelope bounds.** The pcurve lanes
/// discharge C2.2 by different mechanisms over different quantities,
/// and a certificate that did not say which would be a number without a
/// statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvelopeStatement {
    /// `sup |S(P(t)) − C(t)|`, by the closed-form harmonic algebra —
    /// the [`Pcurve::Harmonic`] lane, or `span{1, f, sin}` for the
    /// spiric CAP ([`SpiricImage::Cap`]), where the difference is a
    /// constant-coefficient combination of the same three functions
    /// on both sides and its sup is `|k₀| + |k₁|·f_max + |k₂|`, or the
    /// [`Pcurve::FocalSection`] lane, whose mapped image is a harmonic
    /// plus a unit vector times a bounded scalar
    /// (`focal_section_envelope`).
    /// Nothing sampled, nothing hulled.
    ///
    /// On a PLANE chart the map is affine, so `S ∘ P` has the
    /// coefficients the image maps to, and the bound is the norms of
    /// their differences from the carrier's: `‖Δc‖ + σ(Δa, Δb) +
    /// ‖Δl‖·T`, with `T = max(|t₀|, |t₁|)` and
    /// `σ(x, y) = sup_t ‖x·cos t + y·sin t‖ = √(m + √(q² + (x·y)²))`,
    /// `m = (‖x‖² + ‖y‖²)/2`, `q = (‖x‖² − ‖y‖²)/2` — `√(x² + y²)` for
    /// scalars.
    ///
    /// # On a periodic chart: incidence plus fidelity
    ///
    /// There the image's azimuth is an angle, and pushing it back
    /// through `cos`/`sin` routes a fact about the carrier through a
    /// trigonometric identity no arithmetic sees through. So check 4
    /// re-derives the image `P_d` from the carrier inside `certify`
    /// (the derivation [`chart_pcurve`] runs, with the structure it
    /// selects: the class, `β`, `σ`, the cone's nappe) and splits
    ///
    /// ```text
    /// |S(P(t)) − C(t)| ≤ |S(P(t)) − S(P_d(t))| + |S(P_d(t)) − C(t)|
    ///                         fidelity                incidence
    /// ```
    ///
    /// (on the stored chart, read as the rotation its frame holds: the
    /// frame paragraph below).
    ///
    /// **Fidelity** meters the stored image against `P_d` through the
    /// chart's sup stretch along the chart segment between them, each
    /// channel's sup bounded by its coefficients as above, an angular
    /// channel's constant read as it is, with no whole period taken off
    /// (a row is its placed image, C4; and a sphere's image against
    /// `P_d`'s involution twin `(u + π, π − v)` where its structure names
    /// the twin: on a meridian its windings, on a parallel the sign of
    /// its azimuth offset's cosine). On the cylinder, the sphere and the
    /// torus `S_u ⊥ S_v` everywhere, so the segment's image is no longer
    /// than `√((arm_u·sup|Δu|)² + (arm_v·sup|Δv|)²)`. The cone's
    /// azimuth arm is read along a chord at the nearer slant, which is
    /// not orthogonal to the ruling it is joined to, so there the two
    /// channels add. It is zero, node for node, on the image the mint
    /// stores.
    ///
    /// **Incidence** bounds `S(P_d(t)) − C(t)` in the carrier's own
    /// coefficients (`C = c + a·cos t + b·sin t + l·t`) and the chart's
    /// data, and no image angle enters it: wherever the derivation took
    /// an azimuth `α = atan2(q·v_ref, q·u_ref)` of a radial vector `q`,
    /// `rad(α)` is `q/‖q‖` exactly, and every polar angle's cosine and
    /// sine are the quotients it was the `atan2` or `asin` of. Each
    /// distance from a radius is spelled `|p − ‖q‖| = |p² − q·q|/(p +
    /// ‖q‖)`, and each radial of length `p` along `q` is `q·(1 + k)`
    /// with `k = (p² − q·q)/((p + ‖q‖)·‖q‖)`, a polynomial numerator
    /// both. With `e` the axis, `x_r = x − e·(x·e)`, `w = c − (the
    /// chart's origin, apex or centre)`, `h = w·e`, and `T` as above,
    /// the lemma per arm — `S(P_d(t)) − C(t)` written out, then bounded
    /// by one triangle inequality per coefficient, a `cos t`/`sin t`
    /// pair read together by its `σ`. A turning class's pair is the
    /// image's coefficients less the carrier's, read whole, so its
    /// radius, its winding and its plane are one `σ`:
    ///
    /// - **Cylinder, moving** (`β = ±1`; the image's radial is
    ///   `R·(â_r·cos t + β·e×â_r·sin t)` and `R·â_r = a_r·(1 + k)`):
    ///   `−w_r + k·a_r·cos t + (β·e×a_r·(1 + k) − b_r)·sin t` (a conic,
    ///   `l = 0`) ⇒ **centre** `‖w_r‖` + **radius** `σ(k·a_r, β·e×a_r·(1 +
    ///   k) − b_r)`. The axial channel is the carrier's own and cancels.
    /// - **Cylinder, meridian** (radial motion decided Zero):
    ///   `(R·ŵ_r − w_r) − a_r·cos t −
    ///   b_r·sin t − l_r·t` ⇒ **radius** `|R − ‖w_r‖|` + **drift**
    ///   `σ(a_r, b_r)` + **line** `‖l_r‖·T`.
    /// - **Cone, rim** (slant `v = h·cos α + n·‖a_r‖·sin α`, the rim's
    ///   projection on its generators, `n` the nappe; `rad(u)·v` flips
    ///   with the nappe, so the image's radial is `ρ·â_r` on either,
    ///   `ρ = n·v·sin α`, at height `v·cos α`): `e·λ − w_r + (a_r·(1 +
    ///   k) − a)·cos t + (β·e×a_r·(1 + k) − b)·sin t − l·t`, the lift `λ
    ///   = v·cos α − h = sin α·(n·‖a_r‖·cos α − h·sin α)` ⇒ **centre**
    ///   `‖w_r‖` + **radius** the lift and the pair at
    ///   [`constant_and_pair`]'s sup — `√(λ² + σ²)` for a carrier in a
    ///   plane normal to the axis, where the pair is radial — + **line**
    ///   `‖l‖·T`.
    /// - **Cone, ruling** (a line; `q` the radial of whichever datum
    ///   the nappe was read off — the anchor `w` or the direction `l` —
    ///   signed by it, and `ĝ = cos α·e + sin α·q̂` the generator at
    ///   `rad(α_d) = q̂`): the image is `apex + ((w + l·t)·ĝ)·ĝ`, so
    ///   `−(w − (w·ĝ)·ĝ) − (l − (l·ĝ)·ĝ)·t` ⇒ **radius** `‖w − (w·ĝ)·ĝ‖`,
    ///   the anchor off the generator, + **line** `‖l − (l·ĝ)·ĝ‖·T`. A
    ///   datum `h·e + p·q̂ + m·e×q̂` is `√((p·cos α − h·sin α)² + m²)`
    ///   off it; the reference datum's is `||h|·sin α − ‖q‖·cos α|`.
    /// - **Sphere, parallel** (`ρ = √(r² − h²)` is `r·cos asin(h/r)`):
    ///   the cone rim's form with `ρ`, `k` spelled over `r² − h² −
    ///   a_r·a_r` ⇒ **centre** + **radius** + **line**.
    /// - **Sphere, meridian** (`δ = atan2(a·e, ‖a_r‖)` and `d̂` the
    ///   azimuth direction read, so `r·(cos δ·d̂ + sin δ·e) = a′·(1 + k)`
    ///   and `r·(cos δ·e − sin δ·d̂) = b′·(1 + k)` with `a′ = ‖a_r‖·d̂ +
    ///   (a·e)·e`, `b′ = ‖a_r‖·e − (a·e)·d̂`, `‖a′‖ = ‖b′‖ = ‖a‖`; `d̂ =
    ///   â_r` gives `a′ = a` and `b′ = Ja`, the quarter turn of `a` in its
    ///   meridian plane, and at a pole start (`a_r` decided Zero) `d̂ =
    ///   b̂_r`): `−w + (a′·(1 + k) − a)·cos t + (σ·b′·(1 + k) − b)·sin t
    ///   − l·t` ⇒ **centre** `‖w‖` + **radius** `σ(a′·(1 + k) − a,
    ///   σ·b′·(1 + k) − b)` + **line** — the whole residual, the pole
    ///   start's too.
    /// - **Torus, parallel** (`m = √(h² + (‖a_r‖ − R)²)`, the distance to
    ///   the tube's core; the image's radius and height are `R +
    ///   r·(‖a_r‖ − R)/m = ‖a_r‖ + (‖a_r‖ − R)·κ` and `h·(1 + κ)`, `κ =
    ///   r/m − 1 = (r² − m²)/((r + m)·m)`; `f = 1 + (‖a_r‖ − R)·κ/‖a_r‖`):
    ///   `C + A·cos t + B·sin t − l·t` with the constant `C = e·h·κ − w_r`
    ///   and `(A, B) = (a_r·f − a, β·e×a_r·f − b)` ⇒ **radius** `√(‖C‖² +
    ///   σ(A, B)² + 2·σ(C·A, C·B))` + **line**: `‖C + H(t)‖² = ‖C‖² +
    ///   ‖H(t)‖² + 2·C·H(t)` and `C·H(t)` is the scalar pair `(C·A, C·B)`,
    ///   so the bound holds at any tilt of the carrier's plane, and it is
    ///   `√(‖C‖² + σ²)` where `C ⊥ A, B` (an untilted parallel: `C` axial
    ///   up to the centre's offset, the pair radial).
    /// - **Torus, meridian** (`α` the azimuth of `w_r`; `x = a·ŵ_r`,
    ///   `n = √(x² + (a·e)²)`, `a* = x·ŵ_r + (a·e)·e`, `b* = σ·(x·e −
    ///   (a·e)·ŵ_r)`, `a* ⊥ b*`, both of norm `n`, so the image turns
    ///   `f·a*` and `f·b*` with `f = r/n`): `(R·ŵ_r − w) + (f·a* −
    ///   a)·cos t + (f·b* − b)·sin t − l·t` ⇒ **centre** `σ(R − ‖w_r‖,
    ///   h)`, the constant's radial and axial parts, + **radius** `σ(f·a*
    ///   − a, f·b* − b)` + **line**.
    ///
    /// A winding decided Zero on a moving class (a carrier whose radial
    /// part does not turn — no carrier of the chart) takes the image's
    /// constant radial `ρ·rad(α)` at its full length: **radius** `ρ`
    /// (the torus's `R + r` plus the tube) and **drift** `σ(a, b)`, the
    /// carrier's pair whole (its radial part alone on the cylinder,
    /// whose axial channel cancels),
    /// so even that class is bounded rather than refused
    /// unmeasured.
    ///
    /// **The frame.** Every arm above is a lemma about an orthonormal
    /// frame (`axis` and `u_ref` unit, `u_ref ⊥ axis`), as every meter
    /// in this lane is ([`chart_stretch_sup`]'s arms, `azimuth_lever`).
    /// The chart's frame is a [`geom::Frame`]: it means one rotation, the
    /// polar factor of its stored axes, and check 4 applies the lemma, and
    /// derives `P_d`, on the stored chart. At `f64` the stored axes are
    /// read as that rotation, as every reader reads them (they are within
    /// 8 units of roundoff of it by their mint, `geom_core`'s mint
    /// invariant, which nothing charges; what that leaves out of an `f64`
    /// envelope is stated at `periodic_envelope_shown`). At an enclosure
    /// scalar the frame
    /// is the enclosure of the rotation (its inclusion, [`geom_core::scalar_map::Included`]), so
    /// each arm and meter, evaluated over it, encloses its value on the
    /// rotation's chart.
    ///
    /// The terms combine as `EnvelopeTerms::total` (every slot added,
    /// the two channel fidelities as legs where the chart is
    /// orthogonal) and are decided once as `EnvelopeRead::Envelope`; a
    /// refusal names the first term that is over the band on its own
    /// ([`EnvelopeTerm`]). `envelope_lemma_fuzz` sweeps every arm: the
    /// total dominates the sampled residual of carriers and images moved
    /// off in one respect at a time, and on an exact carrier the
    /// closed-form tables compose back to the carrier.
    ///
    /// **On a harmonic row this envelope is the whole certified
    /// statement** (C4): the lemma above is proven once and pinned by
    /// that sweep, and the schedule that used to re-check it on every
    /// body runs only on the witness lane (`Witness::Inexact`), as a cross-check
    /// whose verdicts are not part of the certificate
    /// ([`PcurveCache::certify`] step 3).
    MapResidualClosedForm,
    /// `sup |S(P(t)) − C(t)|`, by the **tensor Bernstein composite**
    /// (`geom_core::spline::compose::tensor`) — the [`Pcurve::Fitted`]
    /// lane on a NURBS chart, where both sides of the comparison are
    /// splines and the difference is enclosed as ONE composite, so the
    /// cancellation survives into the bound.
    MapResidualComposite,
    /// `sup |S(P(t)) − C(t)|` for the two NURBS-chart iso rungs —
    /// [`Pcurve::IsoLine`] (M6-3) and [`Pcurve::IsoArc`] (M8-3, whose
    /// chart column is rational by construction) — by the traversed
    /// row's **control-difference hull**. The traversed iso is a curve
    /// in the chart's own spline space with an explicit control
    /// polygon — a BOUNDARY row is a copy of the control net (no
    /// arithmetic), an INTERIOR column is the de Boor collapse of the
    /// net at the fixed parameter (`crate::nurbs_iso`; exact in ℝ, and
    /// at the interval scalar each collapsed control point encloses the
    /// exact one, so the hull's upper end still bounds the sup) — so
    /// `S ∘ P` and the carrier-side comparison live in one spline space
    /// and the partition-of-unity hull `sup |Σ Nᵢ·Δcᵢ| ≤ max |Δcᵢ|`
    /// bounds their difference over the whole domain — nothing sampled.
    /// The hull needs the two curves to share a spline space and (when
    /// rational) strictly positive weights, not a non-rational chart;
    /// M8-3 moved that hypothesis from a blanket chart-level gate to
    /// the class arms that use it. The banded axis/side/domain snap
    /// slacks (the trilean-admitted ε-shell around the exact
    /// axis-aligned family, metered through the chart's derivative-net
    /// stretch bounds) are folded in explicitly, exactly as the
    /// harmonic lane's fidelity term carries its coefficients' drift; a
    /// boundary row pays its
    /// snap to the domain end, a collapsed row is taken at the stored
    /// parameter itself and pays the channel's drift alone. Every slack
    /// is exactly zero on the minted path.
    MapResidualIsoHull,
    /// **Zero, by an algebraic identity** — the [`SpiricImage::Wall`]
    /// lane, and the only statement in this enum that is not a bound
    /// on a computed difference.
    ///
    /// **The premises, and how each is established.** The wall image
    /// stores `major`, `minor`, `offset` and `sense`; check 1 compares
    /// the first three against the CARRIER's own fields and `sense`
    /// against `±1`, AND compares the CHART's centre, axis, `R` and
    /// `r` against the torus its [`WallTorus`] tag names — the
    /// carrier's own or its mirror through the cutting plane — because
    /// the identity is a statement about the map, so a chart that is
    /// not that torus is not an input this statement covers. All eight
    /// comparands are
    /// **banded**, not bit-equal: each is a metre margin whose
    /// `Sign::Zero` window is `|Δ| ≤ ε` (the C6 bit-equal read needs
    /// `T: Bounds`, and this is a `T: Decide` door). Whatever the band
    /// admits is carried into the envelope below rather than
    /// discarded, so the statement is true for every input the door
    /// accepts and not only for the ones a mint produces.
    ///
    /// Under those equalities `S(P(t)) − C(t)` is identically zero in
    /// exact arithmetic for every `t`: the chart formula
    /// `S(u, v) = c′ + e(u)·(R + r cos v) + A·(r sin v)` evaluated at
    /// `u = u₀ + σμ·atan2(f, d)`, `v = v₀ + σ·t` reproduces
    /// `c + n·d + m·f + a·(r sin t)` term for term, because
    /// `e(φ_{μn} + σμ·atan2(f, d))·ρ = μ·n·d + m·f` is the polar
    /// decomposition of that radial part about `c′ = c + (1 − μ)·d·n`
    /// and `A·sin(v₀ + σt) = a·sin t` for `v₀ ∈ τℤ` and `A = σ·a`.
    ///
    /// So the only numbers the identity does NOT fix are the two
    /// derived constants `u₀` and `v₀`, and neither can hide between
    /// samples: an error `δ` in `u₀` displaces every point by
    /// `ρ·2|sin(δ/2)| ≥ (R − r)·2|sin(δ/2)|`, and an error in `v₀`
    /// that is not a multiple of `τ` moves every point too — both are
    /// therefore visible at EVERY sample of the schedule, which is
    /// what certifies them. An error of a whole number of periods in
    /// either moves no point: that row is a lifted copy of the placed
    /// one, which the identity cannot see, and the placement terms
    /// added to this envelope refuse it (C4). The stored envelope is a statement about
    /// the algebra, not a measurement:
    /// [`PcurveCertificate::max_residual`] carries the schedule's own
    /// worst displacement as always.
    ///
    /// **What the envelope actually holds, per scalar.** At a POINT
    /// scalar it is exactly `0` on every minted image whose chart
    /// centre is spelled as check 1 spells it ([`WallTorus::center`]:
    /// `c` itself on the own torus, `c + n·(d + d)` on the mirror),
    /// because check 1's admitted drift is computed from differences
    /// that are then bit-zero. A producer that spells the mirror's
    /// centre another way (`c + 2d·n`, say) pays that spelling's
    /// rounding here, inside the band, as admitted drift. At a
    /// BRACKETED scalar it is the bracket's own width metered at the
    /// chart's arms, and not because anything moved: interval
    /// arithmetic cannot cancel a variable against itself, so
    /// `x − x` over a bracket of width `w` is `[−w, w]` rather than
    /// `[0, 0]`, and the drift term carries that through. The answer
    /// is still a true sup bound — the conservative direction — and it
    /// is the honest price of a banded structural gate at a scalar
    /// whose values are sets.
    SpiricIdentity,
    /// `sup |S(P(t)) − C(t)|` for a [`Pcurve::Projected`] image over the
    /// whole span: the carrier's distance from the chart (its implicit
    /// form composed along it, in metres through a per-span lever), plus
    /// the stored carrier's fidelity to the edge's through the
    /// projection's Lipschitz bound, plus the frame's defect and the deck
    /// map's distance from a deck transformation of the chart, each piece
    /// held in one `atan2` sector. The same quantity as
    /// [`Self::MapResidualClosedForm`]; the lemma is
    /// `pcurve_cache::projected`'s module docs.
    MapResidualProjected,
}

/// The certification record stored with a certified pcurve: the
/// schedule that ran, the worst sampled displacement, the
/// between-samples envelope and **which sup it bounds** — all metres
/// (module docs). Byte-identical across replays of the same
/// construction (D9).
#[derive(Clone, Copy, Debug)]
pub struct PcurveCertificate<T: Real> {
    /// The sample count of the schedule that ran ([`CERT_SAMPLES`]), or
    /// `0` where none ran: a [`Pcurve::Harmonic`] row certified at a
    /// scalar whose [`geom_core::Witness`] is `Exact` (`Interval`,
    /// `Sym<Interval>`), at a point or over a box alike. Its envelope
    /// is its whole certified statement; the schedule cross-checks it on
    /// the witness lane only.
    pub samples: u32,
    /// The maximum `|S(P(tᵢ)) − C(tᵢ)|` over the schedule (metres), `0`
    /// where none ran — **the sampled max only**. The between-samples statement is
    /// [`Self::envelope`], deliberately a separate field: folding them
    /// into one number would let a reader mistake a sup bound for a
    /// measurement or the reverse.
    pub max_residual: T,
    /// The certified sup bound on `|S(P(t)) − C(t)|` over the whole
    /// span (metres) — the C2.2 between-samples limb (module docs).
    /// It carries the drift the winding gate admits (see
    /// [`PcurveCache::certify`] step 4), so it is the number to quote for
    /// "how far can this cache be from its carrier". It is the bound the
    /// lane's posture states, not a sup above every rounding: a conic's
    /// plane image (`Channel::Along`) reads its miss from the jets'
    /// values as computed (`[simple.conditioned]`), and that reading can
    /// sit below the true sup, and below [`Self::max_residual`], at
    /// rounding level (2–7 % of a sup of 2e-17 to 9e-15 m on the rows
    /// measured). A reader that needs both limbs takes their max
    /// ([`Self::limbs`]).
    ///
    /// For a [`Pcurve::Fitted`] cache the *quantity* changes with the
    /// chart — read [`Self::statement`] before quoting this number.
    ///
    /// It is a bound, one number for the whole box, so it is kept as an
    /// `f64` and never becomes a `T` (`geom-core` README, DL5.2): an upper
    /// end of the number that check 4 decided ([`Held::ends`]), and no more
    /// than that verdict says of it at every member: the band's zero, or
    /// nothing where it is zero by identity.
    pub envelope: f64,
    /// Which sup-norm [`Self::envelope`] bounds.
    pub statement: EnvelopeStatement,
}

impl<T: Real> PcurveCertificate<T> {
    /// The edge's limbs 1 and 2 on this chart, as an edge certificate
    /// reads them off a row image's certificate: the residual at the
    /// samples, and the envelope between them.
    pub fn limbs(&self) -> (T, f64) {
        (self.max_residual, self.envelope)
    }
}

/// **What a row's four checks found, before any record is made of it**:
/// a [`PcurveCertificate`] whose envelope is still the number that check 4
/// decided ([`Held`]). The checks run at every scalar, a dual's included,
/// where a finding is made and no record is kept
/// ([`PcurveCache::through_the_door`]); a record is made of one only where
/// the scalar certifies ([`PcurveVerdict::certificate`]).
#[derive(Clone, Copy, Debug)]
pub struct PcurveVerdict<T: Real> {
    samples: u32,
    max_residual: T,
    envelope: PassedEnvelope<T>,
    statement: EnvelopeStatement,
}

/// **An envelope that check 4 has passed**: its number, and what the
/// verdict says of it. Made by the decision alone
/// ([`PassedEnvelope::at`]), so none is held that did not pass.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PassedEnvelope<T: Real> {
    envelope: Held<T>,
    /// No member of the box is past this: the zero of the band it passed
    /// at, or `0` where the scalar proved it zero.
    cap: f64,
}

impl<T: Decide> PassedEnvelope<T> {
    /// Decides `envelope`, an upper bound on a miss, under `name` at
    /// `band`, beside the miss `measured` at a point, which is read only
    /// where the envelope does not pass
    /// ([`geom_core::k_stats::decide_measured`]). The inner error is a miss
    /// that the point shows, and the outer one a row undecided between the
    /// two.
    fn at<N: geom_core::decision::Names>(
        name: N,
        envelope: Held<T>,
        measured: impl FnOnce() -> T,
        band: Band,
    ) -> Result<Result<Self, geom_core::MarginDiag>, N::Escalation> {
        geom_core::k_stats::decide_measured_keeping_proof(
            name,
            Margin::held(envelope).upper_bound(),
            || measured().without_tangent(),
            band,
        )
        .map(|sought| Self::of(envelope, sought, band))
    }

    /// `envelope` as `sought` decided it at `band`, or the miss that it shows.
    /// The proof is kept, as the cap, so the decision is one that sought it.
    fn of(
        envelope: Held<T>,
        sought: ProofSought,
        band: Band,
    ) -> Result<Self, geom_core::MarginDiag> {
        let decided = sought.decided();
        if decided.sign != Sign::Zero {
            return Err(decided.margin);
        }
        let cap = if sought.proven() { 0.0 } else { band.zero() };
        Ok(Self { envelope, cap })
    }
}

impl<T: CertifiedEnclosure> PassedEnvelope<T> {
    /// The `f64` that a record keeps: the number's certified upper end, or
    /// the verdict's cap where that is less. The two are read apart: where
    /// the envelope is zero by identity its bracket was not what decided,
    /// and can stand far wider than the band.
    fn upper_end(self) -> f64 {
        self.envelope
            .ends()
            .map_or(self.cap, |ends| ends.hi().min(self.cap))
    }
}

impl<T: Real> PcurveVerdict<T> {
    /// A verdict whose envelope is its own statement's bound.
    pub(crate) fn closed(
        samples: u32,
        max_residual: T,
        envelope: PassedEnvelope<T>,
        statement: EnvelopeStatement,
    ) -> Self {
        Self {
            samples,
            max_residual,
            envelope,
            statement,
        }
    }
}

impl<T: CertifiedEnclosure> PcurveVerdict<T> {
    /// **The record of these checks** ([`PcurveCertificate::envelope`] says
    /// what it keeps of the envelope).
    pub(crate) fn certificate(self) -> PcurveCertificate<T> {
        PcurveCertificate {
            samples: self.samples,
            max_residual: self.max_residual,
            envelope: self.envelope.upper_end(),
            statement: self.statement,
        }
    }
}

/// The image producer's body, shared by every certifying scalar
/// ([`crate::FittedLane::general_image`]): the one image of a carrier on
/// a wall ([`crate::carrier_image::carrier_image`]), which the edge
/// certificate and the trace read too.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a body of the fitted door, reached only through
// FittedLane::certified
pub(crate) fn general_image_lane<T: Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    wall: &NurbsSurface<T>,
    band: Band,
) -> Result<crate::carrier_image::Proposed<NurbsCurve2<f64>>, PcurveCertifyError> {
    crate::carrier_image::carrier_image(carrier, params, wall, band)
        .map_err(crate::carrier_image::ImageRefusal::into_lane)
}

/// The image's refusal, in the mint's vocabulary
/// ([`crate::carrier_image::ImageRefusal::into_lane`]).
impl crate::carrier_image::ImageLane for PcurveCertifyError {
    fn carrier_domain(refusal: crate::edge_nurbs::CarrierDomainRefusal) -> Self {
        Self::CarrierDomain(refusal)
    }
    // The mint names a foot by its parameter, as the trace does.
    fn foot(t: f64, _node: u32, last_distance: f64) -> Self {
        Self::FittedCertificate {
            limb: Some(SsiLimb::OnLocus),
            what: "the wall's foot path of this locus could not be followed, so it has no \
                   derived image to certify",
            magnitude: Some(FittedMagnitude::LastFootDistance { t, last_distance }),
            ending: FittedEnding::FootUnsettled,
        }
    }
    fn stop(stop: crate::WallImageStop) -> Self {
        Self::WallImage(stop)
    }
    fn unread(read: crate::ssi::SsiError) -> Self {
        ssi_refusal(read)
    }
    fn fit() -> Self {
        Self::FittedCertificate {
            limb: None,
            what: crate::edge_nurbs::PCURVE_FIT_REFUSAL,
            magnitude: None,
            ending: FittedEnding::Defect,
        }
    }
    // The image's own miss of the foot path at its finest: the lane's
    // gap, as a certificate's refusal of the image it derived is. The
    // sampled reading is not this door's magnitude: its limb 2 bounds
    // the image it holds, and holds none here.
    fn miss(_read: crate::ssi::SsiError) -> Self {
        Self::FittedCertificate {
            limb: Some(SsiLimb::ImageMiss),
            what: "the derived image still missed the wall's foot path of this locus where \
                   its chain could be refined no further",
            magnitude: None,
            ending: FittedEnding::NotYet,
        }
    }
}

/// The foot producer's body, shared by every certifying scalar
/// ([`crate::FittedLane::chart_foot`]).
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a body of the fitted door, reached only through
// FittedLane::certified
pub(crate) fn chart_foot_lane<T: Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    point: Point3<T>,
    wall: &NurbsSurface<T>,
    band: Band,
) -> Result<Vec<Point2<f64>>, PcurveCertifyError> {
    match crate::edge_nurbs::chart_foot(point, wall, band) {
        Ok(feet) => Ok(feet),
        Err(crate::edge_nurbs::PlaneNurbsRefusal::FootPointInconclusive {
            last_distance, ..
        }) => Err(PcurveCertifyError::FittedCertificate {
            limb: Some(SsiLimb::OnLocus),
            what: "an edge endpoint has no certified foot on this chart, so where its \
                   image sits cannot be measured",
            magnitude: Some(FittedMagnitude::EndpointFootDistance { last_distance }),
            ending: FittedEnding::FootUnsettled,
        }),
        Err(other) => {
            unreachable!("the chart foot producer refuses an unsettled foot alone: {other:?}")
        }
    }
}

/// The fitted door's body for a net's projected row
/// ([`crate::FittedLane`]): the stored image's piece hulls (its sector
/// and lever data), and the chart's canonical implicit form composed
/// along `twin_net`, the carrier written in the frame of `twin`, the
/// chart, over each knot span cut into the parts
/// `parts` reads it in and at `cuts`. Every value crosses into
/// certification arithmetic through
/// [`geom_core::Interval::from_certified`].
///
/// # Errors
///
/// [`PcurveCertifyError::ImageMismatch`] for a circle's or a line's image
/// (it takes no door) or a net the composite refuses.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a body of the fitted door, reached only through
// FittedLane::certified
pub(crate) fn projected_hull_lane<T: Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    image: &ProjectedImage<T>,
    twin_net: &NurbsCurve3<T>,
    twin: &Surface<T>,
    parts: Parts,
    cuts: &[f64],
) -> Result<projected::ProjectedHull, PcurveCertifyError> {
    use projected::{PieceHull, ProjectedHull};
    let cross = geom_core::Interval::from_certified;
    let refuse = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why,
    };
    let FramedCarrier::Net(net) = &image.carrier else {
        return Err(refuse("a circle's or a line's projected row takes no door"));
    };
    // The stored net at the certification scalar: control points, held
    // knots and weights, each through the certified enclosure of its
    // value (a lift: every point is kept).
    let lift = |n: &NurbsCurve3<T>| geom_core::scalar_map::Reads::read_brackets(n);
    let chart = match image.chart {
        ProjectedChart::Plane => ProjectedChart::Plane,
        ProjectedChart::Cylinder => ProjectedChart::Cylinder,
        ProjectedChart::Sphere => ProjectedChart::Sphere,
        ProjectedChart::Cone {
            sin,
            cos,
            radius,
            nappe,
        } => ProjectedChart::Cone {
            sin: cross(sin),
            cos: cross(cos),
            radius: cross(radius),
            nappe,
        },
        ProjectedChart::Torus { major } => ProjectedChart::Torus {
            major: cross(major),
        },
    };
    let lifted_net = Arc::new(lift(net));
    let lifted = ProjectedImage {
        chart,
        carrier: FramedCarrier::Net(Arc::clone(&lifted_net)),
        breaks: image.breaks.clone(),
        azimuth: image.azimuth.clone(),
        tube: image.tube.clone(),
        u_off: cross(image.u_off),
        v_off: cross(image.v_off),
        v_sign: cross(image.v_sign),
        pole: None,
        ends: projected::NetEnds::of(&lifted_net, image.ends.stated),
    };
    let (lower, uncertified) = (certified_lower, uncertified_over);
    let knots = image.breaks.knots();
    let pieces = (0..image.pieces())
        .map(|k| {
            let (a, b) = (knots[k + 1], knots[k + 2]);
            let fb = lifted.frame_box(
                k,
                geom_core::Interval::from_bounds(a, a),
                geom_core::Interval::from_bounds(b, b),
            );
            let ok = !uncertified(&lifted_net, (a, b));
            let tube_lo = match lifted.chart {
                ProjectedChart::Torus { major } => lower(lifted.tube_box(k, &fb, major).0.0, ok),
                _ => f64::INFINITY,
            };
            PieceHull {
                x_lo: lower(fb.x.0, ok),
                tube_lo,
            }
        })
        .collect();
    let spans = twin_span_hulls(&lift(twin_net), twin, image.chart.locus(), parts, cuts)?;
    Ok(ProjectedHull { pieces, spans })
}

/// An endpoint of a bracket that does not certify is an ordinary
/// number, not a bound: every read here asks first, and reads NaN for
/// one that does not. A piece or span the edge's interval meets refuses
/// on it (`projected::net_incidence`, the sector check); one outside the
/// interval is not the edge's.
fn certified_lower(v: geom_core::Interval, ok: bool) -> f64 {
    use geom_core::Bounds;
    v.ends()
        .filter(|_| ok)
        .map_or(f64::NAN, geom_core::Ends::lo)
}

/// [`certified_lower`]'s upper end.
fn certified_upper(v: geom_core::Interval, ok: bool) -> f64 {
    use geom_core::Bounds;
    v.ends()
        .filter(|_| ok)
        .map_or(f64::NAN, geom_core::Ends::hi)
}

/// Whether a control of `n` whose support meets `(a, b)` does not
/// certify. A net with such a control is corrupt, and it refuses
/// wherever that control's support reaches: a piece or part reads NaN
/// for every bound, whichever channel the control's refusal sits in —
/// not only where a box the bound is read off carries it.
fn uncertified_over(n: &NurbsCurve3<geom_core::Interval>, (a, b): (f64, f64)) -> bool {
    let (knots, p) = (
        n.knots_f64_interim().knots(),
        n.knots_f64_interim().degree(),
    );
    n.control().iter().enumerate().any(|(i, c)| {
        knots[i] < b
            && knots[i + p + 1] > a
            && !(c.x.is_certified() && c.y.is_certified() && c.z.is_certified())
    })
}

/// How many equal parts [`twin_span_hulls`] cuts each knot span of a
/// twin net into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Parts {
    /// The same count on every span.
    Each(usize),
    /// **Per span, the parts its own geometry needs**: the fewest, a
    /// power of two up to [`projected::INCIDENCE_CUTS`]
    /// ([`crate::props::taylor::pieces_where`]), on each of which the
    /// diagonal of the part's control box is at most
    /// [`crate::props::taylor::PIECE_TURN`] times the box's least
    /// distance from the chart's axis, on which the cone's apex and the
    /// sphere's poles lie. That is a chord over a radius, not a turn
    /// about the axis: the box's extent along the axis counts too. A
    /// short span far from the axis reads one part, and a long span or
    /// one by the axis the parts that ratio needs. On the plane, which
    /// has no axis, one. A span's count is read off that span's controls
    /// alone, so a chord reads the same parts however it is cut into
    /// spans or edges. The count is a schedule, compared in `f64` on the
    /// ends of the controls' brackets; each part's hull bounds `|f|`
    /// over that part at any count.
    ByTurn,
}

/// A Bézier part's control points and weights, in order.
type Controls = Vec<(geom_core::Vec3<geom_core::Interval>, geom_core::Interval)>;

/// The least and the greatest end of `xs`, `(∞, −∞)` over none; `None`
/// where one does not certify.
fn ends_hull(xs: impl IntoIterator<Item = geom_core::Interval>) -> Option<(f64, f64)> {
    use geom_core::Bounds as _;
    xs.into_iter()
        .try_fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            let x = x.ends()?;
            Some((lo.min(x.lo()), hi.max(x.hi())))
        })
}

impl Parts {
    /// The memo keys' one spelling of the rule.
    fn key(self) -> u64 {
        match self {
            Self::Each(n) => u64::try_from(n).unwrap_or(u64::MAX - 1),
            Self::ByTurn => u64::MAX,
        }
    }

    /// The parts of the knot span `(a, b)` of `net` on a chart of `form`,
    /// `whole` the span's own controls ([`projected::piece_controls`] over
    /// it), which its one-part reading reads.
    fn of(
        self,
        net: &NurbsCurve3<geom_core::Interval>,
        form: &CanonicalSurface,
        (a, b): (f64, f64),
        whole: impl FnOnce() -> Controls,
    ) -> usize {
        use geom_core::Bounds;
        let most = projected::INCIDENCE_CUTS;
        match (self, form) {
            (Self::Each(n), _) => n,
            (Self::ByTurn, CanonicalSurface::Plane) => 1,
            (Self::ByTurn, _) => {
                let whole = whole();
                crate::props::taylor::pieces_where(
                    (a, b),
                    most,
                    |p, q| {
                        if (p, q) == (a, b) {
                            return Some(Cow::Borrowed(whole.as_slice()));
                        }
                        geom_core::spline::ParamRange::new(p, q)
                            .map(|piece| Cow::Owned(projected::piece_controls(net, piece)))
                    },
                    |controls, _, _| {
                        let Some(controls) = controls.as_ref().filter(|c| !c.is_empty()) else {
                            return false;
                        };
                        let (axis, ..) = projected::part_floors(controls);
                        let extent = |at: fn(
                            &geom_core::Vec3<geom_core::Interval>,
                        ) -> geom_core::Interval| {
                            ends_hull(controls.iter().map(|(c, _)| at(c)))
                                .map_or(f64::NAN, |(lo, hi)| hi - lo)
                        };
                        let size = libm::hypot(
                            libm::hypot(extent(|c| c.x), extent(|c| c.y)),
                            extent(|c| c.z),
                        );
                        axis.ends().is_some_and(|axis| {
                            size <= crate::props::taylor::PIECE_TURN * axis.lo()
                        })
                    },
                )
            }
        }
    }
}

/// The parts of a carrier's twin net in certification arithmetic: the
/// chart's canonical implicit form composed along `twin_net` (the
/// carrier written in the frame of `twin`, the chart), each knot span cut into the equal parts `parts` reads it in
/// and at `cuts`, with each part's bound of `|f|`, the floors its metre
/// conversion reads, and its metre readings.
///
/// # Errors
///
/// [`PcurveCertifyError::ImageMismatch`] for a net the composite
/// refuses; [`PcurveCertifyError::UnsupportedChart`] off an analytic
/// chart.
fn twin_span_hulls<T: geom_core::CertifiedBounds>(
    twin_net: &NurbsCurve3<geom_core::Interval>,
    twin: &Surface<T>,
    locus: projected::Locus,
    parts: Parts,
    cuts: &[f64],
) -> Result<Vec<projected::SpanHull>, PcurveCertifyError> {
    let cross = geom_core::Interval::from_certified;
    let Some(meters) = projected::Meters::of(twin, locus, cross) else {
        return Err(PcurveCertifyError::UnsupportedChart { chart: twin.kind() });
    };
    // A sheet's form is its whole torus's: the conversion reads the
    // sheet's factor of it (`projected::Meters::over`).
    let form = meters.form();
    // The parts read the controls through their brackets, as the
    // composite does (`certified_coords`), and the knots on their
    // value channel. The net is at `Interval`, where the bracket
    // read is the value itself
    // ([`geom_core::scalar_map::Reads::read_brackets`]), and the memo's key
    // reads each control by its certified bracket, so the net as stored is
    // all that they read.
    let (knots, weights) = (
        twin_net.knots_f64_interim(),
        &twin_net.certified_weights()[..],
    );
    let input = span_memo::Input {
        twin_net,
        form: &form,
        meters,
        parts,
        cuts,
    };
    span_memo::read(&input, (knots, weights), || {
        spans_of(&input, (knots, weights))
    })
}

/// [`twin_span_hulls`]' parts, from the twin's canonical form and metre
/// conversion in certification arithmetic.
fn spans_of(
    input: &span_memo::Input<'_>,
    (knots, weights): (&KnotVector, &[geom_core::Interval]),
) -> Result<Vec<projected::SpanHull>, PcurveCertifyError> {
    let span_memo::Input {
        twin_net,
        form,
        meters,
        parts,
        cuts,
    } = *input;
    use geom_core::spline::compose::ComposedCurve;
    use projected::SpanHull;
    let refuse = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::Projected,
        why,
    };
    let (lower, upper, uncertified) = (certified_lower, certified_upper, uncertified_over);
    // The composite of the net, and the same composite with each knot
    // span cut into equal parts, and at `cuts`: the Bernstein hull over a
    // part is tighter than over the whole span (its excess falls as the
    // part's square). The parts are cut in the composite's own ring
    // (`ComposedCurve::cut`), not by refining the net through an
    // `f64` plan, which would re-round its controls and weights into a
    // neighbouring curve's. Each part reads the smaller of its own bound
    // and its span's, both bounds on `|f|` over the part; its floors are
    // read off its own controls. A part is restricted once: its controls,
    // the composite and the whole span's schedule read the same rows
    // (`ComposedSpans`), and a span read in one part is its own.
    let all_certified = twin_net
        .control()
        .iter()
        .all(|c| c.x.is_certified() && c.y.is_certified() && c.z.is_certified());
    let coords = twin_net.certified_coords();
    let curve = ComposedCurve::enclosed(knots, weights, &coords, form)
        .map_err(|_| refuse("the canonical composite refused the re-derived net"))?;
    let whole = curve.spans();
    let (whole_breaks, whole_sup, whole_f) = (
        whole.form().num.breaks(),
        whole.form().span_sup_bounds(),
        whole.form().span_bounds(),
    );
    let runs: Vec<f64> = knots.breakpoints().collect();
    let mut all_cuts: Vec<f64> = runs
        .windows(2)
        .enumerate()
        .flat_map(|(i, w)| {
            let per_span = parts.of(twin_net, form, (w[0], w[1]), || whole.controls(i));
            (1..per_span).map(move |j| {
                #[allow(clippy::cast_precision_loss)]
                let f = j as f64 / per_span as f64;
                w[0] + (w[1] - w[0]) * f
            })
        })
        .chain(cuts.iter().copied())
        .collect();
    all_cuts.sort_by(f64::total_cmp);
    all_cuts.dedup();
    let cut = (!all_cuts.is_empty()).then(|| curve.cut(&all_cuts));
    let read = cut.as_ref().unwrap_or(whole);
    let composite = read.form();
    let (breaks, part_sup, part_f, values) = (
        composite.num.breaks(),
        composite.span_sup_bounds(),
        composite.span_bounds(),
        composite.break_values(),
    );
    // A bound the composite could not certify is NaN, which `f64::min`
    // passes over while the other is certified, and which its consumer
    // refuses (`projected::net_incidence`) when neither is.
    let spans = part_sup
        .into_iter()
        .enumerate()
        .map(|(j, part)| {
            let range = (breaks[j], breaks[j + 1]);
            let held = holding_span(whole_breaks, range);
            let whole = held.map_or(f64::NAN, |i| whole_sup[i]);
            let controls = read.controls(j);
            let (rho, far, z) = projected::part_reach(&controls);
            let ok = all_certified || !uncertified(twin_net, range);
            let f_sup = if ok { part.min(whole) } else { f64::NAN };
            #[cfg(test)]
            let f_sup =
                mutants::by_turn_sampled(parts, (values[j], values[j + 1])).unwrap_or(f_sup);
            let (rho_lo, rho_hi, z) = (
                lower(rho, ok),
                upper(far, ok),
                (lower(z.0, ok), upper(z.1, ok)),
            );
            let share = meters.own_share(&controls);
            let meters_sup = meters.part_bound(
                f_sup,
                (rho_lo, rho_hi),
                z,
                |lever| lower(lever, true),
                |m| upper(share.map_or(m, |share| m * share), true),
            );
            // A Bézier part interpolates its end controls, so they are
            // its points at its ends.
            let floors = match (ok, controls.first(), controls.last()) {
                (true, Some(&(first, _)), Some(&(last, _))) => (
                    projected::distance_floor(meters, values[j], first),
                    projected::distance_floor(meters, values[j + 1], last),
                ),
                _ => (0.0, 0.0),
            };
            // Both enclosures hold `f` over the part, so their overlap
            // does; divided by the signed divisor's over the part's box,
            // it holds the part's signed distance.
            let signed = held
                .map(|i| (part_f[j], whole_f[i]))
                .filter(|_| ok)
                .and_then(|(part, whole)| {
                    let lo = lower(part, true).max(lower(whole, true));
                    let hi = upper(part, true).min(upper(whole, true));
                    let f = geom_core::Interval::from_bounds(lo, hi);
                    let rho = geom_core::Interval::from_bounds(rho_lo, rho_hi);
                    let height = geom_core::Interval::from_bounds(z.0, z.1);
                    let d = f / meters.signed_divisor(rho, height)?;
                    Some((lower(d, true), upper(d, true)))
                })
                .unwrap_or((f64::NAN, f64::NAN));
            SpanHull {
                range,
                f_sup,
                rho_lo,
                rho_hi,
                z,
                share: share.map_or(1.0, |share| upper(share, ok)),
                meters: meters_sup,
                floors,
                signed,
            }
        })
        .collect();
    Ok(spans)
}

/// **The first span of `breaks` holding `range`**: the least `i` with
/// `breaks[i] ≤ range.0` and `range.1 ≤ breaks[i + 1]`, or `None`. Over
/// ascending breaks the second clause holds from the first `i` it holds
/// at onward and the first clause up to the last, so the least `i` is
/// the first of the second clause's, found by bisection, if the first
/// clause holds there too. A NaN end fails both clauses, as it fails a
/// scan's. [`spans_of`] asks once per part, so a scan would cost the
/// parts times the spans.
fn holding_span(breaks: &[f64], range: (f64, f64)) -> Option<usize> {
    let i = breaks.partition_point(|&b| b < range.1).saturating_sub(1);
    match (breaks.get(i), breaks.get(i + 1)) {
        (Some(&lo), Some(&hi)) if lo <= range.0 && range.1 <= hi => Some(i),
        _ => None,
    }
}

/// **The span hulls' memo**: [`spans_of`] keyed by exactly what it
/// reads, for the projected rows' door and limb 2's rounds alike.
///
/// [`spans_of`] is certification arithmetic over the twin net, the
/// twin's canonical form and its metre conversion, all in `Interval`,
/// and the cuts. It takes no decision, so a hit skips no verdict, no
/// escalation and no decision count. [`twin_span_hulls`] crosses the
/// twin's scalars into the form and the conversion, and the net's
/// controls through their brackets, on every call before the memo is
/// read, so every `Interval` the parts read is `Def` where it certifies
/// and `Trv` where it does not ([`geom_core::Interval::from_certified`]):
/// its decoration is its certified bracket's presence, and a certified
/// one is keyed by that bracket's two ends. An uncertified control is
/// keyed as NaN, which is all the parts read of it: every part its
/// support reaches reads NaN (`uncertified_over`), and no other part
/// reads it. The knots enter on the value channel the
/// composite reads, each `f64` as its bits, and the weights by their
/// ends. The key is compared whole:
/// no hash stands for it, so a hit returns exactly what a miss computes
/// (D9). It is a bounded thread-local memo ([`crate::memo`]), so an entry
/// left from another operation is still that key's value, never stale.
///
/// Limb 2's round memo keys the scalar's witness kind beside its
/// brackets because its round forms the twin in the scalar inside the
/// memo; here the twin is crossed before it, so the witness kind is
/// already in the brackets.
mod span_memo {
    use super::{PcurveCertifyError, projected};
    use crate::memo::Words;
    use geom::NurbsCurve3;
    use geom_core::Interval;
    use geom_core::canonical_form::CanonicalSurface;
    use geom_core::spline::KnotVector;

    pub(super) type Spans = Result<Vec<projected::SpanHull>, PcurveCertifyError>;

    std::thread_local! {
        static MEMO: core::cell::RefCell<crate::memo::Memo<Words, Spans>> =
            core::cell::RefCell::new(crate::memo::Memo::new());
    }

    /// What [`super::spans_of`] reads besides its knots' value channel
    /// and its weights: the net crossed through its brackets, the twin's
    /// form and metre conversion, the parts per span and the cuts.
    #[derive(Clone, Copy)]
    pub(super) struct Input<'a> {
        pub(super) twin_net: &'a NurbsCurve3<Interval>,
        pub(super) form: &'a CanonicalSurface,
        pub(super) meters: projected::Meters<Interval>,
        pub(super) parts: super::Parts,
        pub(super) cuts: &'a [f64],
    }

    /// The parts at `input`: the memo's, or `compute`'s, which is then
    /// kept.
    pub(super) fn read(
        input: &Input<'_>,
        structure: (&KnotVector, &[Interval]),
        compute: impl FnOnce() -> Spans,
    ) -> Spans {
        crate::memo::read(&MEMO, key(input, structure), compute)
    }

    /// The input whole ([`Words`]).
    fn key(input: &Input<'_>, (knots, weights): (&KnotVector, &[Interval])) -> Words {
        use projected::Meters;
        let mut k = Words::new();
        match *input.form {
            CanonicalSurface::Plane => k.variant::<Interval>(0, &[]),
            CanonicalSurface::Cylinder { radius } => k.variant(1, &[radius]),
            CanonicalSurface::Sphere { radius } => k.variant(2, &[radius]),
            CanonicalSurface::Cone { radius, sin, cos } => k.variant(3, &[radius, sin, cos]),
            CanonicalSurface::Torus { major, minor } => k.variant(4, &[major, minor]),
            CanonicalSurface::Spheroid { equatorial, polar } => k.variant(5, &[equatorial, polar]),
        }
        match input.meters {
            Meters::Plane => k.variant::<Interval>(0, &[]),
            Meters::Cylinder { radius } => k.variant(1, &[radius]),
            Meters::Sphere { radius } => k.variant(2, &[radius]),
            Meters::Cone {
                radius,
                sin,
                cos,
                locus,
            } => {
                k.variant(3, &[radius, sin, cos]);
                k.word(locus.key());
            }
            Meters::Torus { major, minor } => k.variant(4, &[major, minor]),
            // The sign of `major` names the sheet.
            Meters::Spindle { major, minor } => k.variant(5, &[major, minor]),
            Meters::Spheroid { equatorial, polar } => k.variant(6, &[equatorial, polar]),
            // `round` is the greater of the two.
            Meters::Elliptic { semi, .. } => k.variant(7, &semi),
        }
        k.word(input.parts.key());
        k.count(knots.degree());
        k.floats(knots.knots());
        k.scalars(weights);
        k.count(input.twin_net.control().len());
        for c in input.twin_net.control() {
            k.scalars(&[c.x, c.y, c.z]);
        }
        k.floats(input.cuts);
        k
    }

    /// This thread's memo hits and misses so far.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn counts() -> (u64, u64) {
        crate::memo::counts(&MEMO)
    }

    /// Empties this thread's memo.
    #[cfg(test)]
    pub(crate) fn clear() {
        crate::memo::clear(&MEMO);
    }
}

/// Which locus limb 2 reads a cone against ([`limb2_offset_sup`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Limb2Locus {
    /// An edge's face: the nappe the carrier's middle over the window
    /// lies on.
    Face,
    /// The surface's carrier: the double cone.
    Carrier,
}

/// **One operand's limb-2 net**: the carrier written in the frame of the
/// operand's twin ([`limb2_twin`]) over the window's outer ends, the
/// locus it is read against, and the breaks and parts its rounds start
/// from ([`limb2_offset_sup`]'s docs).
struct Limb2Net<'c, T: Real> {
    carrier: &'c Curve3<T>,
    twin: Surface<T>,
    frame: crate::carrier_net::Frame,
    locus: projected::Locus,
    domain: (f64, f64),
    grid: Vec<f64>,
    per_span: Parts,
}

// bounds: limbs — 2026-11-29 under the C2 precedent (C7: the tangent witness reads limb 2),
// retroactive Ev review: the limb 2 per-operand net, at limb 2's bound
impl<'c, T: Decide + geom_core::Bounds + geom_core::CertifiedEnclosure> Limb2Net<'c, T> {
    /// The net of `carrier` over `window` against `surface`'s `locus`.
    ///
    /// # Errors
    ///
    /// [`PcurveCertifyError::UnsupportedChart`] off an analytic chart; a
    /// cone's nappe reading's ([`projected::face_locus`]).
    fn of(
        carrier: &'c Curve3<T>,
        window: (T, T),
        surface: &Surface<T>,
        locus: Limb2Locus,
        band: Band,
    ) -> Result<Self, PcurveCertifyError> {
        let Some((origin, e)) = projected::chart_frame(surface) else {
            return Err(PcurveCertifyError::UnsupportedChart {
                chart: surface.kind(),
            });
        };
        let locus = match locus {
            Limb2Locus::Face => projected::face_locus(
                surface,
                || (carrier.mid_point(window.0, window.1) - origin).dot(e[2]),
                band,
            )?,
            Limb2Locus::Carrier => projected::Locus::Carrier,
        };
        let twin = limb2_twin(surface);
        let Some((o, te)) = projected::form_frame(&twin) else {
            unreachable!("an analytic chart has a frame")
        };
        let frame = crate::carrier_net::Frame::of(o, te);
        let (domain, mut grid, per_span) = match carrier {
            Curve3::Nurbs(net) => (
                net.domain(),
                Vec::new(),
                Parts::Each(projected::INCIDENCE_CUTS),
            ),
            _ => {
                let (lo, hi) = crate::carrier_net::outer_ends(window);
                ((lo, hi), closed_form_grid(carrier, lo, hi), Parts::Each(1))
            }
        };
        // On a sheet, an end within `10⁻⁶ r` of the axis (read in `f64`, a
        // schedule's reading) is graded toward ([`apex_grading`]).
        if let Surface::Spindle { frame, sheet, .. } = *surface {
            let minor_radius = sheet.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis());
            let mid = |x: T| x.middle().unwrap_or(f64::NAN);
            let on_axis = |t: T| {
                let d = carrier.eval(t) - center;
                let rho2 = mid(d.dot(d)) - mid(d.dot(axis).powi(2)) / mid(axis.dot(axis));
                rho2 <= (1e-6 * mid(minor_radius)).powi(2)
            };
            grid.extend(apex_grading(
                crate::carrier_net::outer_ends(window),
                [on_axis(window.0), on_axis(window.1)],
            ));
        }
        Ok(Self {
            carrier,
            twin,
            frame,
            locus,
            domain,
            grid,
            per_span,
        })
    }

    /// The net's parts cut at `grid` and `cuts`, each knot span in
    /// `parts`, and the size of the net read.
    ///
    /// # Errors
    ///
    /// The carrier's enclosure's, or the composite's ([`twin_span_hulls`]).
    fn round(
        &self,
        grid: &[f64],
        cuts: &[f64],
        parts: Parts,
    ) -> Result<(projected::ProjectedHull, projected::NetSize), PcurveCertifyError> {
        let mut breaks: Vec<f64> = grid.iter().chain(cuts).copied().collect();
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        let net =
            crate::carrier_net::framed_carrier_net(self.carrier, self.domain, &breaks, &self.frame)
                .map_err(PcurveCertifyError::CarrierEnclosure)?;
        let curve = net.curve().ok_or(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Projected,
            why: "the carrier's net forms no curve",
        })?;
        let size = projected::NetSize {
            width: net.width(),
            extent: net.extent(),
        };
        let hull = projected::ProjectedHull {
            pieces: Vec::new(),
            spans: twin_span_hulls(&curve, &self.twin, self.locus, parts, net.cuts())?,
        };
        Ok((hull, size))
    }
}

/// How many rounds the touch's reader halves its uncleared parts before
/// it answers on the enclosure it has ([`touch_enclosure`]).
// work-bound: cap — the enclosure reached is wider than more would leave it, and a contact that it does not verify refuses
const TOUCH_ROUNDS: u32 = 12;

/// The most parts the touch's reader cuts a net into before it answers on
/// the enclosure it has ([`touch_enclosure`]). More of them can only
/// narrow that enclosure, so it is a number of its own, and limb 2's work
/// ([`crate::ssi::certify::SSI_HULL_WORK`]), which is part of the
/// construction, is not scaled with it.
// work-bound: cap — the enclosure reached is wider than more would leave it, and a contact that it does not verify refuses
const TOUCH_WORK: usize = 4096;

/// **The touch between samples: the pair's signed separation along a
/// tangent carrier** (C7), `s = c₁·d₁ + c₂·d₂` with `dᵢ` the carrier's
/// signed distance from operand `i` and `cᵢ = ±1` the side each is read
/// from, enclosed over `window` on one partition the two operands share.
/// Each operand's net is cut at the same breaks, so their parts are one
/// list of parameter ranges; per part each `dᵢ` is the part's signed
/// reading ([`projected::SpanHull::signed`]: the enclosure of `f` over the
/// signed divisor's), and their sum is enclosed in certification
/// arithmetic. A part whose `|s|` does not clear the band's zero is
/// halved, both operands' alike, for up to [`TOUCH_ROUNDS`] rounds; the
/// rounds stop early once a part's `|s|` lies wholly past the band's zero
/// (a measured separation no halving clears), a round takes the bound no
/// lower, or the net would pass [`TOUCH_WORK`] parts.
/// The reading
/// is the hull of every overlapped part's `s`: a certified enclosure of
/// the separation over the window, for its caller to decide at ε.
///
/// A closed-form carrier only: a spline's parts are its own knot spans,
/// which the two operands' nets need not share.
///
/// # Errors
///
/// With the operand it is read against (`0` or `1`, `0` where it is the
/// pair's): [`limb2_offset_sup`]'s setup's for either operand;
/// [`PcurveCertifyError::ImageMismatch`] for a spline carrier, parts the
/// two nets do not share, or a part whose signed reading does not
/// certify (its divisor not positive, its composite refused).
// bounds: limbs — 2026-11-29 under the C2 precedent (C7: the tangent witness reads limb 2),
// retroactive Ev review: the tangent touch read on the two operands' shared partition, at limb 2's
// bound
pub(crate) fn touch_enclosure<T: Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    window: (T, T),
    operands: [(&Surface<T>, bool); 2],
    band: Band,
) -> Result<geom_core::Interval, (usize, PcurveCertifyError)> {
    use geom_core::Interval;
    let refuse = |at: usize, why| {
        (
            at,
            PcurveCertifyError::ImageMismatch {
                image: PcurveKind::Projected,
                why,
            },
        )
    };
    if matches!(carrier, Curve3::Nurbs(_)) {
        return Err(refuse(
            0,
            "the touch's shared partition reads a closed-form carrier",
        ));
    }
    let [(s1, side1), (s2, side2)] = operands;
    let nets = [
        Limb2Net::of(carrier, window, s1, Limb2Locus::Face, band).map_err(|e| (0, e))?,
        Limb2Net::of(carrier, window, s2, Limb2Locus::Face, band).map_err(|e| (1, e))?,
    ];
    let sign = |on: bool| {
        if on {
            Interval::from_f64(1.0)
        } else {
            Interval::from_f64(-1.0)
        }
    };
    let (c1, c2) = (sign(side1), sign(side2));
    let mut cuts: Vec<f64> = Vec::new();
    let mut last: Option<f64> = None;
    let mut round = 0;
    loop {
        let (h1, _) = nets[0]
            .round(&nets[0].grid, &cuts, nets[0].per_span)
            .map_err(|e| (0, e))?;
        let (h2, _) = nets[1]
            .round(&nets[1].grid, &cuts, nets[1].per_span)
            .map_err(|e| (1, e))?;
        if !projected::share_parts(&h1, &h2) {
            return Err(refuse(0, "the two operands' nets do not share their parts"));
        }
        let parts = projected::window_of(&h1, window).map_err(|e| (0, e))?.parts;
        let mut hull: Option<Interval> = None;
        let mut sup = 0.0f64;
        let mut halve = Vec::new();
        // A part whose `|s|` lies wholly past the band's zero is a measured
        // separation no halving clears.
        let mut measured = false;
        for k in parts {
            let (a, b) = (h1.spans[k], h2.spans[k]);
            let read = |s: (f64, f64)| Interval::from_bounds(s.0, s.1);
            let (d1, d2) = (read(a.signed), read(b.signed));
            for (at, d) in [(0, d1), (1, d2)] {
                if !d.is_certified() {
                    return Err(refuse(at, "a part's signed distance does not certify"));
                }
            }
            let part = c1 * d1 + c2 * d2;
            let mag = certified_upper(part.abs(), true);
            sup = sup.max(mag);
            if !crate::ssi::certify::clears(mag, band) {
                halve.push(geom::bracket_mid(a.range));
                measured |= certified_lower(part.abs(), true) > band.zero();
            }
            hull = Some(hull.map_or(part, |h| h.enclosure_hull(part)));
        }
        let Some(hull) = hull else {
            return Err(refuse(0, "the window overlaps no part"));
        };
        // A round that took the bound no lower, or a net past the
        // rounds' work, ends them.
        let stalled = last.is_some_and(|before| sup >= before);
        let spent = h1.spans.len() + halve.len() > TOUCH_WORK;
        if halve.is_empty() || measured || round == TOUCH_ROUNDS || stalled || spent {
            return Ok(hull);
        }
        last = Some(sup);
        round += 1;
        cuts.extend(halve);
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
    }
}

/// **Limb 2's reader: an `Intersection` carrier's distance from an
/// analytic surface**, for a carrier of every kind — limb 2 of C2 for an
/// analytic operand ([`crate::analytic_edge_limbs`]). The carrier is read
/// through its net ([`crate::carrier_net::framed_carrier_net`]: a spline
/// is its own net, a line, circle, ellipse or spiric its certified
/// enclosing net), written in the frame of the surface's orthonormal
/// twin in certification arithmetic, the frame applied to the carrier's
/// own data before anything is combined, so each control rounds at its
/// distance from the operand's origin and never at its distance from the
/// world's. The twin's canonical composite along the net is converted to
/// metres per part (`Meters::certified`: the least of the readings the
/// chart has, a lever's among them where it is positive) and halved under limb 2's
/// budget ([`projected::offset_rounds`]): a spline's rounds insert their
/// breaks into its own net exactly, and a closed form's re-enclose the
/// spans they cut, over [`closed_form_grid`]'s first breaks. No round
/// reads a closed form's net past the window's outer ends; a spline is
/// read whole, its parts the window overlaps deciding. A curved closed
/// form is read first on its dyadic spans (`limb2_quick`), which may
/// reach past the window's ends (a bound over a span holding a piece of
/// the window bounds that piece); that reading passes only on cleared
/// parts that cover the window's outer ends with no gap, and hands
/// anything else to the rounds, so every refusal is the rounds'. A net
/// is read first with each knot span in the parts its own geometry
/// needs ([`Parts::ByTurn`]); that reading is the limb's where it
/// clears the band, and anything else goes to the rounds, every span in
/// [`projected::INCIDENCE_CUTS`] parts. No reading decides on its parts
/// at the scalar, so one set aside leaves nothing on the trail.
///
/// The reading carries the size of the net it stopped on
/// ([`projected::NetSize`]): the carrier's own enclosure width there,
/// below which no composite of it can bound anything, and its extent;
/// the stop that ended the rounds ([`crate::BoundStop`]); and the parts
/// that did not clear the band, for a search's refinement.
///
/// The edge reads a cone against its face's nappe, taken from the
/// window's middle ([`crate::pcurve_cache::Limb2Locus::Face`]); a search reads it against the
/// surface's whole carrier ([`crate::pcurve_cache::Limb2Locus::Carrier`]): a pair's section
/// is a section of carriers, which no face's extent enters (C5), so a
/// cone is read as the double cone it is.
///
/// # Errors
///
/// [`PcurveCertifyError::CarrierEnclosure`] for a span the carrier has
/// no certified net over; [`PcurveCertifyError::UnsupportedChart`] off
/// an analytic chart; as [`projected::offset_rounds`] otherwise.
// bounds: limbs — C2 2026-10-24 (PR 5652), limb 2 for every carrier kind: limb 2's one reader for
// every carrier
pub(crate) fn limb2_offset_sup<T: Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    window: (T, T),
    surface: &Surface<T>,
    locus: Limb2Locus,
    band: Band,
) -> Result<projected::OffsetRead, PcurveCertifyError> {
    let net = Limb2Net::of(carrier, window, surface, locus, band)?;
    let Limb2Net {
        locus,
        ref twin,
        ref frame,
        per_span,
        ..
    } = net;
    let domain = net.domain;
    let grid = &net.grid;
    let round_over = |grid: &[f64], cuts: &[f64], parts: Parts| net.round(grid, cuts, parts);
    let round_hull = |cuts: &[f64]| round_over(grid, cuts, per_span);
    // Every reading's memo key starts with the operands, so they are
    // written once; the rounds' key only where a round is first read (a
    // curved closed form whose first reading clears reads none).
    let mut operands = limb2_memo::operands(carrier, surface, locus);
    limb2_memo::derived(&mut operands, twin, frame);
    let operands = std::rc::Rc::new(operands);
    let key = core::cell::LazyCell::new(|| limb2_memo::Key::of(&operands, window, band).on(grid));
    // A curved closed form is read first on its dyadic spans, each
    // enclosed alone (`limb2_quick`); a reading that clears is the
    // limb's, and anything else goes to the rounds below.
    let cleared = |(hull, size)| {
        projected::offset_cleared(hull, size, window, band)
            .ok()
            .flatten()
    };
    let quick = if limb2_quick::enabled() {
        limb2_quick::read(carrier, domain, &operands, frame, twin, locus, band).and_then(cleared)
    } else {
        None
    };
    // A net is read first with each span in the parts its own geometry
    // needs (`Parts::ByTurn`); a reading that clears is the limb's, and
    // anything else goes to the rounds below, every span in
    // `INCIDENCE_CUTS` parts, so every refusal is the rounds'.
    let quick = quick.or_else(|| match carrier {
        Curve3::Nurbs(_) => limb2_memo::read(&key, Parts::ByTurn, &[], || {
            round_over(grid, &[], Parts::ByTurn)
        })
        .ok()
        .and_then(cleared),
        _ => None,
    });
    match quick {
        Some(read) => Ok(read),
        None => {
            // The rounds read through limb 2's memo (`limb2_memo`): a
            // round is a pure function of the key's inputs, its parts and
            // its cuts.
            let hull = |cuts: &[f64]| limb2_memo::read(&key, per_span, cuts, || round_hull(cuts));
            projected::offset_rounds(hull, window, band)
        }
    }
}

/// **Limb 2's round memo**: one round of the composite
/// ([`limb2_offset_sup`]'s `round_hull`: the carrier's framed net cut at
/// the round's breaks, and the twin's composite along it, converted to
/// metres per part) keyed by exactly what it reads.
///
/// **What the key holds, and why that is all.** The round reads the
/// carrier, the operand surface (its orthonormal twin, the frame and the
/// chart are derived from it, the chart also from the carrier's middle
/// over the window and from the band), the window, the band, the breaks
/// the rounds start from and the cuts, and nothing else: no decision is
/// taken in a round (the composite is certification arithmetic; the
/// chart's decisions are taken outside the memo, every call), so a hit
/// skips no verdict, no
/// escalation and no decision count. Each scalar of the carrier, the
/// surface and the window enters the key as its bracket's two ends' bits
/// and whether they certify ([`crate::memo::Words::scalars`], which says
/// what of a scalar it leaves out), beside the scalar's witness kind:
/// the twin is formed in the scalar, and an exact scalar (`Interval`, and
/// `Sym<Interval>`, whose value channel is `Interval`'s bit for bit)
/// rounds it outward where an inexact one (`f64`, `Probe`) rounds it to
/// nearest. **What is formed in the scalar is keyed by its own ends**
/// ([`limb2_memo::derived`], and the starting breaks): at
/// `Sym<Interval>` over a box a value's ends are its expression's, so
/// two operands whose numbers have the same ends can have twins whose
/// ends differ, and a twin's ends are no function of the operand's. The
/// round's output is `f64`
/// data with no symbolic node in it, so sharing one between `Interval`
/// and `Sym<Interval>` hands each the bits it would have computed. The
/// key is the whole input in words ([`crate::memo::Words`]), compared
/// whole: no hash stands for it, so no collision can return another
/// input's round (D9: a hit returns exactly what a miss computes).
///
/// **Where it lives**: a bounded thread-local memo ([`crate::memo`]),
/// so it needs no owner to thread through every door that attaches an
/// edge. A round is a pure function of its key, so an entry left from
/// another body or document is still that key's round, never stale.
mod limb2_memo {
    use super::{PcurveCertifyError, projected};
    use crate::memo::Words;
    use geom::{Curve3, Surface};
    use geom_core::CertifiedBounds;
    use geom_core::predicate::Band;
    use geom_core::scalar_map::numbers;

    pub(super) type Round =
        Result<(projected::ProjectedHull, projected::NetSize), PcurveCertifyError>;

    std::thread_local! {
        static MEMO: core::cell::RefCell<crate::memo::Memo<Words, Round>> =
            core::cell::RefCell::new(crate::memo::Memo::new());
    }

    /// The inputs every round of one reading shares: the operands
    /// ([`operands`]), the window and the band.
    pub(super) struct Key(Words);

    impl Key {
        pub(super) fn of<T: CertifiedBounds>(operands: &Words, window: (T, T), band: Band) -> Self {
            let mut k = operands.clone();
            k.scalars(&[window.0, window.1]);
            k.floats(&[band.zero(), band.escalate()]);
            Self(k)
        }

        /// The key of rounds that start from the breaks `grid`.
        pub(super) fn on(mut self, grid: &[f64]) -> Self {
            self.0.floats(grid);
            self
        }

        /// The key of the round reading each span in `parts`, cut at
        /// `cuts`.
        pub(super) fn round(&self, parts: super::Parts, cuts: &[f64]) -> Words {
            let mut k = self.0.clone();
            k.word(parts.key());
            k.floats(cuts);
            k
        }
    }

    /// A spline's knot structure: its runs' multiplicities, which name
    /// each knot's run and, at the clamped ends, the degree.
    fn structure(k: &mut Words, of: &geom_core::spline::KnotStructure) {
        k.counts(of.multiplicities());
    }

    /// [`structure`] of a surface's net, in both directions.
    fn structures<T: CertifiedBounds>(k: &mut Words, n: &geom::NurbsSurface<T>) {
        structure(k, n.knot_values_u().structure());
        structure(k, n.knot_values_v().structure());
    }

    /// A surface's kind, and what its kind holds that is no number of its
    /// own walk.
    fn shape<T: CertifiedBounds>(k: &mut Words, surface: &Surface<T>) {
        k.word(surface.kind() as u64);
        match surface {
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. } => {}
            Surface::Spindle { sheet, .. } => k.word(sheet.side() as u64),
            Surface::Nurbs(n) => structures(k, n),
            Surface::Approx(approx) => {
                structures(k, approx.fit());
                described(k, approx.description());
                let geom::ApproxWindow { u, v } = approx.window();
                k.floats(&[u.0, u.1, v.0, v.1]);
            }
        }
    }

    /// [`shape`] of what a fitted surface stands for.
    fn described<T: CertifiedBounds>(k: &mut Words, description: &geom::SurfaceDescription<T>) {
        match description {
            geom::SurfaceDescription::Offset { base, d: _ } => {
                k.word(0);
                structures(k, base);
            }
            geom::SurfaceDescription::Screw(swept) => {
                k.word(2);
                k.word(swept.curve.kind() as u64);
            }
            geom::SurfaceDescription::Blend(blend) => {
                let geom::BlendDescription {
                    form,
                    supports,
                    length: _,
                    witness: _,
                } = &**blend;
                k.word(1);
                k.word(*form as u64);
                for geom::BlendSupport { surface, side } in supports {
                    k.word(*side as u64);
                    shape(k, surface);
                }
            }
        }
    }

    /// **The operands a reading of either kind reads**: the scalar's
    /// witness kind, the carrier, the surface and the locus. A carrier or
    /// a surface is its kind, what its kind holds that is no number, and
    /// every number its own walk visits ([`numbers`]): a frame's three
    /// stored axes, though the third is the other two's to rounding, and
    /// on an ellipse held at its anchor the phase, two numbers one held at
    /// its centre does not have. A number a type gains is in the key when
    /// its walk visits it; a flag or a count it gains is not, until it is
    /// written here.
    pub(super) fn operands<T: CertifiedBounds>(
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        locus: projected::Locus,
    ) -> Words {
        let mut k = Words::new();
        k.word(T::WITNESS as u64);
        k.word(carrier.kind() as u64);
        match carrier {
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {}
            Curve3::Nurbs(n) => structure(&mut k, n.knot_values().structure()),
            Curve3::Periodic(n) => {
                structure(&mut k, n.whole_loop().knot_values().structure());
                // Its sense: no loop's one turn and two are both centred
                // on zero, so running it back moves one of them.
                let (one, two) = (n.base_span(), n.view_window());
                k.floats(&[one.0, one.1, two.0, two.1]);
            }
        }
        k.scalars(&numbers(carrier));
        shape(&mut k, surface);
        k.scalars(&numbers(surface));
        k.word(locus.key());
        k
    }

    /// **What a reading forms of its operands in the scalar**: the
    /// operand's twin and the frame the net is written in, each number at
    /// the ends the reading reads it by. [`operands`] does not state them
    /// (the memo's docs).
    pub(super) fn derived<T: CertifiedBounds>(
        k: &mut Words,
        twin: &Surface<T>,
        frame: &crate::carrier_net::Frame,
    ) {
        k.scalars(&numbers(twin));
        k.scalars(&frame.numbers());
    }

    /// The round of `key`'s inputs in `parts` cut at `cuts`: the memo's,
    /// or `compute`'s, which is then kept.
    pub(super) fn read(
        key: &Key,
        parts: super::Parts,
        cuts: &[f64],
        compute: impl FnOnce() -> Round,
    ) -> Round {
        crate::memo::read(&MEMO, key.round(parts, cuts), compute)
    }

    /// This thread's memo hits and misses so far.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn counts() -> (u64, u64) {
        crate::memo::counts(&MEMO)
    }

    /// Empties this thread's memo, so the next read of every key
    /// computes.
    #[cfg(test)]
    pub(crate) fn clear() {
        crate::memo::clear(&MEMO);
    }
}

/// **Limb 2's first reading of a curved closed form**: the carrier cut
/// at the dyadic points of its angle parameter (multiples of `τ/2ᵈ`),
/// each span enclosed alone as a degree-[`limb2_quick::ORDER`] Bézier
/// segment ([`crate::carrier_net::framed_span_net`]) in the operand's
/// twin frame and composed with the twin's canonical form as the rounds
/// compose each part ([`twin_span_hulls`]). A span whose bound does not
/// clear the band is replaced by its dyadic halves that meet the edge's
/// outer ends, and only those are recomposed.
///
/// **What it hands on.** Parts that clear the band and **cover** the
/// outer ends: sorted, each starting exactly where the one before ends,
/// the first starting at or before the lower end and the last ending at
/// or past the upper one ([`limb2_quick::covering`]). Anything else is
/// `None`, so the rounds decide: a span with no certified net or
/// composite, a halving that no longer halves the bound, a span at
/// [`limb2_quick::DEPTH`], more than [`limb2_quick::WORK`] spans, or a
/// covering with a gap. No span is ever dropped from the reading: a span
/// that cannot be halved further ends it with no pass.
///
/// **Past the window.** A span may reach past the outer ends: a bound
/// over a span holding a piece of the window bounds that piece. A span
/// past the ends whose halving no longer halves its bound (the carrier
/// past the edge's ends is not the edge's: a spiric past its oval has
/// no net there) is read again clipped to the ends, and halved clipped
/// from then on; a span past the ends that still halves keeps halving
/// unclipped, its halves that leave the ends dropped as not the edge's.
///
/// **Why the spans are dyadic and alone.** A span's reading is then a
/// function of the carrier, the operand, the chart (a cone's nappe,
/// which the chart takes from the window's middle, is in the key) and
/// the span's ends, so every edge that shares a carrier, an operand and
/// a nappe shares its spans inside both windows (a split edge's pieces,
/// an edge read at its attach and at rest, an edge re-attached over a
/// moved window), and they are read once ([`limb2_quick`]'s memo). The
/// degree is the Taylor remainder's lever: the remainder falls as the
/// span's `ORDER + 1`th power, so a higher degree reaches the band on a
/// few spans where [`crate::carrier_net::ORDER`] needs tens.
mod limb2_quick {
    use super::twin_span_hulls;
    use crate::pcurve_cache::projected::{NetSize, ProjectedHull, SpanHull};
    use geom::{Curve3, Surface};
    use geom_core::CertifiedBounds;
    use geom_core::predicate::Band;

    /// The Taylor degree of a span's net. The remainder of a span of
    /// length `h` is about `h^(ORDER+1)/(ORDER+1)!` times the carrier's
    /// size: at 12, a quarter turn of a unit circle carries
    /// `(π/2)¹³/13! ≈ 5.7e-8` and an eighth `≈ 7e-12`, so the finest
    /// band is reached within a halving or two, while the conversion's
    /// cost grows as the degree's square and its rounding with the
    /// binomials it divides by.
    // work-bound: unspendable — no loop: a degree
    pub(super) const ORDER: usize = 12;

    /// The first spans' level: quarter turns. A coarser span's remainder
    /// at [`ORDER`] is above every band on a unit carrier (a half turn
    /// carries `π¹³/13! ≈ 0.04`), so its composite would only be thrown
    /// away; a finer start composes spans a quarter turn would have
    /// cleared.
    // work-bound: unspendable — no loop: the level that the first spans are at
    const START: u32 = 2;

    /// The most spans one reading composes, memo hits included: a few
    /// rounds' worth of the rounds' own work (a round composes tens of
    /// spans), so a carrier the first reading cannot clear costs about
    /// that before the rounds decide.
    // work-bound: construction — the rounds decide in the reading's place, and the bound recorded is theirs
    pub(super) const WORK: usize = 256;

    /// The deepest level a span is halved to. [`dyadic`]'s step is
    /// `τ/2ᵈ` with `2ᵈ` a `u32`, so a level-30 span's halves are still
    /// representable, and a span at this level (`τ/2³⁰ ≈ 5.9e-9` rad)
    /// that does not clear ends the reading.
    // work-bound: construction — the rounds decide in the reading's place, and the bound recorded is theirs
    pub(super) const DEPTH: u32 = 30;

    /// One span's reading: its part, and its net's widths and box.
    #[derive(Clone, Copy)]
    pub(super) struct Part {
        pub(super) hull: SpanHull,
        width: f64,
        boxed: Option<[(f64, f64); 3]>,
    }

    type Key = (std::rc::Rc<crate::memo::Words>, u64, u64);

    std::thread_local! {
        static MEMO: core::cell::RefCell<crate::memo::Memo<Key, Option<Part>>> =
            core::cell::RefCell::new(crate::memo::Memo::new());
    }

    #[cfg(test)]
    std::thread_local! {
        static OFF: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    }

    /// Whether the first reading is taken: always, but under a test's
    /// `without`.
    pub(super) fn enabled() -> bool {
        #[cfg(test)]
        {
            !OFF.with(core::cell::Cell::get)
        }
        #[cfg(not(test))]
        {
            true
        }
    }

    /// `f` with the first reading not taken on this thread, so limb 2
    /// is its rounds alone.
    #[cfg(test)]
    pub(crate) fn without<R>(f: impl FnOnce() -> R) -> R {
        let was = OFF.with(|o| o.replace(true));
        let r = f();
        OFF.with(|o| o.set(was));
        r
    }

    /// This thread's span hits and misses so far.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn counts() -> (u64, u64) {
        crate::memo::counts(&MEMO)
    }

    /// A cleared part over `range`, for rows of [`covering`].
    #[cfg(test)]
    pub(crate) fn part_over(range: (f64, f64)) -> Part {
        Part {
            hull: SpanHull {
                range,
                f_sup: 0.0,
                rho_lo: 1.0,
                rho_hi: 1.0,
                z: (0.0, 0.0),
                share: 1.0,
                meters: 0.0,
                floors: (0.0, 0.0),
                signed: (0.0, 0.0),
            },
            width: 0.0,
            boxed: None,
        }
    }

    /// Empties this thread's memo, so the next read of every span
    /// computes.
    #[cfg(test)]
    pub(crate) fn clear() {
        crate::memo::clear(&MEMO);
    }

    /// Dyadic span `k` at level `d`, `[k·τ/2ᵈ, (k + 1)·τ/2ᵈ]`. Two
    /// neighbours' shared end is the same bits at every level: `τ/2ᵈ⁺¹`
    /// is `τ/2ᵈ` halved exactly, so `2j·τ/2ᵈ⁺¹` and `j·τ/2ᵈ` round the
    /// same real.
    fn dyadic(d: u32, k: i64) -> (f64, f64) {
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        let h = core::f64::consts::TAU / f64::from(1u32 << d);
        #[allow(clippy::cast_precision_loss)]
        ((k as f64) * h, ((k + 1) as f64) * h)
    }

    /// [`dyadic`] clipped to `[lo, hi]`; `None` where the clip is empty.
    fn clip(d: u32, k: i64, (lo, hi): (f64, f64)) -> Option<(f64, f64)> {
        let (a, b) = dyadic(d, k);
        let (a, b) = (a.max(lo), b.min(hi));
        (a < b).then_some((a, b))
    }

    /// The level-`d` spans meeting `[lo, hi]`; `None` past [`WORK`].
    fn cover(d: u32, (lo, hi): (f64, f64)) -> Option<Vec<(u32, i64)>> {
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        let h = core::f64::consts::TAU / f64::from(1u32 << d);
        let (first, last) = ((lo / h).floor(), (hi / h).ceil());
        #[allow(clippy::cast_precision_loss)]
        if !(first.is_finite() && last.is_finite()) || last - first > WORK as f64 {
            return None;
        }
        #[allow(clippy::cast_possible_truncation)]
        let (first, last) = (first as i64 - 1, last as i64 + 1);
        Some(
            (first..=last)
                .filter(|&k| clip(d, k, (lo, hi)).is_some())
                .map(|k| (d, k))
                .collect(),
        )
    }

    /// `(d, k)`'s halves that meet `[lo, hi]`, each descended (where
    /// read `clipped`) past any level where the clip leaves it whole, so
    /// every half read is a shorter span than its parent's. `None` where
    /// a half would be past [`DEPTH`], or none meets `[lo, hi]`: the
    /// span cannot be halved, and the reading ends.
    fn halves(d: u32, k: i64, domain: (f64, f64), clipped: bool) -> Option<Vec<(u32, i64)>> {
        let whole = if clipped { clip(d, k, domain) } else { None };
        let (mut d, mut k) = (d, k);
        loop {
            if d >= DEPTH {
                return None;
            }
            let kids: Vec<(u32, i64)> = [(d + 1, 2 * k), (d + 1, 2 * k + 1)]
                .into_iter()
                .filter(|&(e, j)| clip(e, j, domain).is_some())
                .collect();
            match kids.as_slice() {
                [] => return None,
                [(e, j)] if clip(*e, *j, domain) == whole => (d, k) = (*e, *j),
                _ => return Some(kids),
            }
        }
    }

    /// **The cleared parts as a covering of `[lo, hi]`**, sorted: the
    /// first starts at or before `lo`, each next one starts exactly where
    /// the one before ends, and the last ends at or past `hi`. `None`
    /// otherwise: a gap is a piece of the edge no part has read, which
    /// [`super::projected::window_of`] would read as the part before
    /// it, so a reading with one does not pass.
    pub(super) fn covering(mut parts: Vec<Part>, (lo, hi): (f64, f64)) -> Option<Vec<Part>> {
        parts.sort_by(|x, y| x.hull.range.0.total_cmp(&y.hull.range.0));
        let first = parts.first()?;
        let reaches_lo = first.hull.range.0 <= lo;
        if !reaches_lo {
            return None;
        }
        let mut reach = first.hull.range.1;
        for p in &parts[1..] {
            if p.hull.range.0 != reach {
                return None;
            }
            reach = p.hull.range.1;
        }
        (reach >= hi).then_some(parts)
    }

    /// [`super::limb2_offset_sup`]'s first reading (module docs): the
    /// parts covering `domain`, every one clearing the band, and the
    /// size of their nets; `None` otherwise. `operands` is the carrier,
    /// the surface, the locus, the twin and the frame as the span memo's
    /// key ([`super::limb2_memo::operands`], [`super::limb2_memo::derived`]).
    pub(super) fn read<T: CertifiedBounds>(
        carrier: &Curve3<T>,
        domain: (f64, f64),
        operands: &std::rc::Rc<crate::memo::Words>,
        frame: &crate::carrier_net::Frame,
        twin: &Surface<T>,
        locus: crate::pcurve_cache::projected::Locus,
        band: Band,
    ) -> Option<(ProjectedHull, NetSize)> {
        if !crate::carrier_net::has_span_nets(carrier) {
            return None;
        }
        let compute = |range: (f64, f64)| -> Option<Part> {
            let net = crate::carrier_net::framed_span_net(carrier, range, frame, ORDER).ok()?;
            let curve = net.curve()?;
            let hull = match twin_span_hulls(&curve, twin, locus, super::Parts::Each(1), &[])
                .ok()?
                .as_slice()
            {
                [one] => *one,
                _ => return None,
            };
            Some(Part {
                hull,
                width: net.width(),
                boxed: net.control_box(),
            })
        };
        let clears =
            |p: &Option<Part>| p.is_some_and(|p| crate::ssi::certify::clears(p.hull.meters, band));
        // Each pending span: its dyadic index, its parent's bound, and
        // whether it is read clipped to the window's outer ends. Not
        // `geom_core::bisect`'s walk: a span is replaced by one span (its
        // re-read clipped to the window) or by the one or two `halves`
        // the window keeps, where a bisect step halves into exactly two.
        let mut pending: Vec<((u32, i64), f64, bool)> = cover(START, domain)?
            .into_iter()
            .map(|dk| (dk, f64::INFINITY, false))
            .collect();
        let (mut cleared, mut work) = (Vec::new(), 0usize);
        while let Some(((d, k), parent, clipped)) = pending.pop() {
            work += 1;
            if work > WORK {
                return None;
            }
            let range = if clipped {
                clip(d, k, domain)?
            } else {
                dyadic(d, k)
            };
            let p = crate::memo::read(
                &MEMO,
                (operands.clone(), range.0.to_bits(), range.1.to_bits()),
                || compute(range),
            );
            if clears(&p) {
                cleared.extend(p);
                continue;
            }
            // A halving that no longer halves the bound is at the net's
            // rounding (or the bound is NaN, or the span has no net):
            // no deeper span clears. A span reaching past the window's
            // ends is then read again within them, since the carrier
            // past the edge's ends is not the edge's.
            let bound = p.map_or(f64::NAN, |p| p.hull.meters);
            let halved = bound <= 0.5 * parent;
            if !halved {
                if clipped || clip(d, k, domain) == Some(range) {
                    return None;
                }
                pending.push(((d, k), f64::INFINITY, true));
                continue;
            }
            pending.extend(
                halves(d, k, domain, clipped)?
                    .into_iter()
                    .map(|dk| (dk, bound, clipped)),
            );
        }
        let cleared = covering(cleared, domain)?;
        let widest = crate::carrier_net::widest;
        let boxed = cleared
            .iter()
            .try_fold([(f64::INFINITY, f64::NEG_INFINITY); 3], |acc, p| {
                let b = p.boxed?;
                Some(core::array::from_fn(|i| {
                    (acc[i].0.min(b[i].0), acc[i].1.max(b[i].1))
                }))
            });
        let size = NetSize {
            width: cleared.iter().map(|p| p.width).fold(0.0, widest),
            extent: boxed.map_or(f64::NAN, |b| crate::carrier_net::diagonal(&b)),
        };
        let hull = ProjectedHull {
            pieces: Vec::new(),
            spans: cleared.iter().map(|p| p.hull).collect(),
        };
        Some((hull, size))
    }
}

/// **Breaks graded toward a sheet's apexes**: at `2⁻ᵏ` of `[lo, hi]`
/// from each end `at_apex` marks. Only the part at an apex reads its
/// distance from the apex ([`projected::Meters::certified`]), which falls
/// only as that part shrinks; with these breaks the first round holds it
/// at `f64`'s spacing there, where the rounds' halving would take one
/// round per level. A schedule of cuts, not a decision: any cuts give a
/// sound bound.
fn apex_grading((lo, hi): (f64, f64), at_apex: [bool; 2]) -> Vec<f64> {
    // work-bound: unspendable — every level is cut, and how near the apex the last part comes turns on how many
    const LEVELS: i32 = 60;
    let length = hi - lo;
    [(at_apex[0], lo, 1.0), (at_apex[1], hi, -1.0)]
        .into_iter()
        .filter(|&(at, _, _)| at)
        .flat_map(|(_, end, toward)| {
            (1..=LEVELS).map(move |k| end + toward * length * 2f64.powi(-k))
        })
        .filter(|&c| lo < c && c < hi)
        .collect()
}

/// The breaks a closed-form carrier's first net is cut at inside
/// `[lo, hi]`: none for a line, whose degree-1 net is exact; for a
/// curved kind, equal spans of at most a [`crate::ssi::SSI_CERT_SPANS`]th
/// of a turn of its angle parameter, so a span's Taylor remainder is
/// bounded by the turn's fraction whatever the arc's length.
fn closed_form_grid<T: Real>(carrier: &Curve3<T>, lo: f64, hi: f64) -> Vec<f64> {
    if !carrier.is_curved() {
        return Vec::new();
    }
    #[allow(clippy::cast_precision_loss)]
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    let turn = core::f64::consts::TAU / crate::ssi::SSI_CERT_SPANS as f64;
    let reach = ((hi - lo) / turn).ceil();
    if !reach.is_finite() || reach < 2.0 {
        return Vec::new();
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = (reach as usize).min(crate::ssi::SSI_CERT_SPANS);
    #[allow(clippy::cast_precision_loss)]
    (1..n)
        .map(|k| lo + (hi - lo) * (k as f64 / n as f64))
        .collect()
}

/// **The chart the fitted door's composite reads**: a spline chart, its
/// own operand; or an analytic chart with the class of the bilinear patch
/// that agrees with it wherever the image runs ([`patch::PatchClass`]),
/// decided once by the image's route ([`StatedDoor`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum FittedChart<'a, T: Real> {
    /// A spline chart (a described NURBS wall, or an approximating
    /// surface's fit).
    /// With the channels it closes in, which its reader has asked.
    Spline(&'a Surface<T>, NetClosure),
    /// An analytic chart and its patch's class.
    Patch(&'a Surface<T>, patch::PatchClass),
}

/// The fitted door's body for check 4 ([`crate::FittedLane`]): limb 2
/// of C2 against this chart alone, a certified bound on
/// `sup |S(P(t)) − C(t)|` over the image's domain, its rounds halved as
/// `ssi::certify`'s limb 2 halves them.
/// The image must cover the edge's interval `params`: its domain is
/// read as `f64` structure against the interval's outer ends (C6).
///
/// # Errors
///
/// [`PcurveCertifyError::FittedCertificate`] when the bound refuses or
/// the image stops short of the edge;
/// [`PcurveCertifyError::CarrierEnclosure`] when the carrier has no
/// certified net over a span of the image's domain.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a body of the fitted door, reached only through
// FittedLane::certified
pub(crate) fn fitted_lane<T: Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    image: &NurbsCurve2<T>,
    chart: FittedChart<'_, T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<f64, PcurveCertifyError> {
    // The bound is over the image's domain, so the edge's interval must
    // lie inside it, for every carrier kind. Nothing upstream says so of
    // a spline: its evaluation clamps at its knot domain, so an edge's
    // end check reads `C(1)` at `t = 1.5` and passes. The domain ends
    // and the interval's outer ends are `f64` structure here (C6): the
    // knot domain is stored `f64`, and the outer ends are the edge
    // interval's evaluation bracket (`Bounds`), so the comparison decides
    // containment of every point the scalar admits and rounds nothing. A
    // bracket whose decoration refuses never reaches here: each caller
    // has refused it first, `run_fitted_checks` where its check 2 decides
    // `t1 − t0`, and `PcurveCache::trim_error` by asking both ends.
    let (d0, d1) = image.knots_f64_interim().domain();
    let (lo, hi) = crate::carrier_net::outer_ends((t0, t1));
    if !(d0 <= lo && hi <= d1) {
        return Err(PcurveCertifyError::FittedCertificate {
            limb: Some(SsiLimb::HullSupChart),
            what: "the image's domain stops short of the edge's interval, so its hull \
                   bound says nothing about the edge's ends",
            magnitude: None,
            ending: FittedEnding::Defect,
        });
    }
    use crate::ssi::certify::{CHART_HULL, Refused, carrier_chart_round, chart_grid, hull_limb};
    // Each round's composite against this chart alone, the carrier read
    // through the carrier-enclosure door over the image's domain, cut at
    // `cuts` besides the round's grid: a halving shrinks a closed form's
    // remainder too.
    let (pcoords, pweights) = (image.certified_coords(), image.certified_weights());
    let pimage = (image.knots_f64_interim(), &pweights[..], &pcoords[..]);
    // A spline chart is its own operand; an analytic one enters as the
    // bilinear patch of the class its route decided.
    let (scoords, sweights, held);
    // A spline chart, whose knot rectangle the image is held to below.
    let mut rectangle = None;
    let schart = match chart {
        FittedChart::Spline(surface, closure) => {
            let chart = match surface {
                Surface::Nurbs(n) => &**n,
                Surface::Approx(a) => a.fit(),
                Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::Cone(_)
                | Surface::Sphere { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Spheroid { .. }
                | Surface::Torus { .. }
                | Surface::Spindle { .. } => unreachable!(
                    "fitted_lane: its callers hand `FittedChart::Spline` only a spline chart"
                ),
            };
            scoords = chart.certified_coords();
            sweights = chart.certified_weights();
            rectangle = Some((chart, closure));
            (
                chart.knots_u_f64_interim(),
                chart.knots_v_f64_interim(),
                &sweights[..],
                &scoords[..],
            )
        }
        FittedChart::Patch(surface, class) => {
            let window = |lane: &[geom_core::Interval]| {
                ends_hull(lane.iter().copied()).unwrap_or((f64::NAN, f64::NAN))
            };
            let chart = geom_core::scalar_map::Reads::read_brackets(surface);
            held = patch::patch(
                class,
                &chart,
                (window(&pcoords[0]), window(&pcoords[1])),
                band,
            )
            .map_err(|refusal| match refusal {
                patch::PatchRefusal::NoWidth => PcurveCertifyError::FittedCertificate {
                    limb: Some(SsiLimb::HullSupChart),
                    what: "no window around the image's control coordinates has width: they \
                           are no finite numbers, or too large for one unit either side to \
                           be a different number",
                    magnitude: None,
                    ending: FittedEnding::Defect,
                },
                patch::PatchRefusal::Pieces => PcurveCertifyError::FittedCertificate {
                    limb: Some(SsiLimb::HullSupChart),
                    what: "the image turns through more of its chart's angle than the enclosing \
                           patch reads in pieces small enough to hold its remainder under the band",
                    magnitude: None,
                    ending: FittedEnding::NotYet,
                },
            })?;
            (&held.0, &held.1, &held.2[..], &held.3[..])
        }
    };
    // A patch is the chart exactly, so a spline carrier's composite
    // against it needs no grid beyond the two curves' own knots: the
    // rounds cut where the bound does not clear. A closed-form carrier's
    // Taylor net takes the grid wherever it is read.
    let grid = match (chart, carrier) {
        (FittedChart::Patch(..), Curve3::Nurbs(_)) => Vec::new(),
        _ => chart_grid(carrier, image.knots_f64_interim()),
    };
    let escape = rectangle
        .map(|(chart, closure)| {
            closure.stand(chart, image, (lo, hi));
            crate::ssi::certify::chart_escape(pimage, (lo, hi), (chart, closure), band)
        })
        .transpose()
        .map_err(ssi_refusal)?;
    let closed = escape.as_ref().map_or([false; 2], |escape| escape.closed);
    let stopped = crate::ssi::certify::subdivide(
        |cuts: &[f64]| carrier_chart_round(carrier, pimage, schart, closed, &grid, cuts),
        band,
    );
    let stopped = stopped.map_err(ssi_refusal)?;
    // The hull bound holds where the composite read the chart.
    let mut at = Refused::default();
    let reach = match &escape {
        Some(escape) => {
            crate::ssi::certify::chart_domain_limb::<T>(escape, &CHART_HULL, band, &mut at)
                .map_err(ssi_refusal)?
        }
        None => 0.0,
    };
    hull_limb::<T>(&CHART_HULL, stopped, reach, band, &mut at).map_err(ssi_refusal)
}

/// The hull limb's refusal, reduced to the parts this module's closed
/// enum carries: the limb, the reason, the offending margin, and the
/// ending the SSI door gives it ([`FittedEnding`]).
///
/// Its one producer is [`fitted_lane`], which runs limb 2's hull
/// against the row's chart and nothing else: the composite refuses
/// [`SsiError::UnsupportedCertificate`](crate::ssi::SsiError), and the
/// limb's verdict a definite [`SsiError::CertificateLimb`](crate::ssi::SsiError::CertificateLimb) or an
/// escalated `CertificateEscalated`. Those are the arms written out.
///
/// **Escalations leave by a different door.** They are the only
/// refusals carrying a margin the classifier judged, and that margin is
/// unreadable without the band it was judged against, so the
/// escalation travels whole, its limb with its `Indeterminate`, in
/// [`PcurveCertifyError::FittedEscalated`].
fn ssi_refusal(e: crate::ssi::SsiError) -> PcurveCertifyError {
    use crate::ssi::SsiError as E;
    let (limb, what, magnitude, ending) = match e {
        E::CertificateEscalated { limb, cause } => {
            return PcurveCertifyError::FittedEscalated {
                decision: SsiDecision::Limb(limb),
                cause,
            };
        }
        E::CertificateLimb { limb, margin } => {
            return PcurveCertifyError::FittedLimb { limb, margin };
        }
        E::UnsupportedCertificate { what } | E::HermiteCandidate { what } => {
            (None, what, None, FittedEnding::NotYet)
        }
        E::WallImage(stop) => return PcurveCertifyError::WallImage(stop),
        E::CarrierEnclosure(refusal) => return PcurveCertifyError::CarrierEnclosure(refusal),
        E::CarrierDomain(refusal) => return PcurveCertifyError::CarrierDomain(refusal),
        // Exhaustive BY VARIANT rather than by catch-all: a new
        // `SsiError` must be dispositioned here deliberately, and the
        // compiler is what enforces that. The hull limb raises none of
        // these (the trace's, the tube's, the foot projection's and the
        // marching doors' refusals); were one to reach here it is a
        // structural refusal whose full text lives at the SSI door, and
        // the kernel's defect here, since this door ran no march.
        E::Escalated { .. }
        | E::DegenerateCone { .. }
        | E::ChartRow { .. }
        | E::RefinementExhausted { .. }
        | E::TubeStraddles { .. }
        | E::FootPointInconclusive { .. }
        | E::TubeLadderEmpty { .. }
        | E::TubeProbeSilent { .. }
        | E::NodeGradesExhausted { .. }
        | E::ChartSpeed(_)
        | E::TubeDegenerate(_)
        | E::TubeNotOneArc { .. }
        | E::TransversalityBand { .. }
        | E::PairTangent { .. }
        | E::CoincidentTori
        | E::OperandNotFinite { .. }
        | E::ExhaustivenessInconclusive(_)
        | E::CellBudget { .. }
        | E::SectionSpent(_)
        | E::StepBudget { .. }
        | E::FloorUnresolvable(_)
        | E::StepCollapsed { .. }
        | E::StepUnusable { .. }
        | E::SeedRefinementFailed { .. }
        | E::SeedOffDomain { .. }
        | E::SeedInNode { .. }
        | E::NodeUnisolated { .. }
        | E::NodeTouches { .. }
        | E::StepRefinementFailed { .. }
        | E::SelfCrossingLocus { .. }
        | E::Fit(_)
        | E::TraceUnresolved { .. }
        | E::BoundaryGraze { .. }
        | E::BoundaryTangent { .. }
        | E::SideCoincidence { .. }
        | E::SideSignBudget { .. }
        | E::EndNotOnLocus { .. }
        | E::CrossingUnmatched { .. }
        | E::PairBoundaryUnresolved { .. }
        | E::PairRowTangent
        | E::SeedOutsideTube { .. }
        | E::SeedOutsideChartTube { .. }
        | E::ShortBranchUncertified { .. }
        | E::MarchStepInBand { .. }
        | E::MarchShortOfFit { .. }
        | E::DomainUnusable { .. }
        | E::WrongLane { .. }
        | E::InvalidMarchTol { .. }
        | E::MarchTolMismatch { .. } => (
            None,
            "the hull limb refused structurally (see geom_brep::SsiError for the full text \
             at the SSI door)",
            None,
            FittedEnding::Defect,
        ),
    };
    PcurveCertifyError::FittedCertificate {
        limb,
        what,
        magnitude,
        ending,
    }
}

/// A certified pcurve cache: the chart image, the carrier-parameter
/// interval it is certified over, and the [`RowCertificate`] of the run,
/// held as the scalar holds a record ([`Real::Carries`]): at a dual
/// nothing, by type. Constructible only through its certifying doors
/// ([`PcurveCache::certify`], [`PcurveCache::admit_fit`]) or from a cache one of them built —
/// the fields are private, so an uncertified pcurve is unrepresentable
/// (D4 ¶2 made structural, exactly as for [`crate::EdgeCurve`]).
///
/// `Clone`, not `Copy`, for the reason [`Pcurve`] is not.
#[derive(Clone, Debug)]
pub struct PcurveCache<T: Real> {
    pcurve: Pcurve<T>,
    param_start: T,
    param_end: T,
    certified: T::Carries<RowCertificate<T>>,
}

/// **What a chart row's checks certified, with what they read**: the
/// [`PcurveCertificate`] of the run and the support the checks read
/// besides the row itself, where they ran ([`RowSupport`]). A door that
/// asks the same checks of the same support reads the certificate
/// rather than derive it again. The support is never held without the
/// certificate it was read for, so the two are one record, which a row
/// holds as the scalar holds one ([`Real::Carries`]): a dual's place for
/// it holds nothing.
///
/// ```compile_fail,E0308
/// use geom_brep::RowCertificate;
/// use geom_core::{Dual64, Real};
/// fn held(record: RowCertificate<Dual64>) -> <Dual64 as Real>::Carries<RowCertificate<Dual64>> {
///     record
/// }
/// ```
///
/// at every count of tangent slots alike:
///
/// ```compile_fail,E0308
/// use geom_brep::RowCertificate;
/// use geom_core::{Dual64x4, Real};
/// fn held(
///     record: RowCertificate<Dual64x4>,
/// ) -> <Dual64x4 as Real>::Carries<RowCertificate<Dual64x4>> {
///     record
/// }
/// ```
///
/// A dual row's certificate is no reading either:
///
/// ```compile_fail,E0599
/// fn reads(row: &geom_brep::PcurveCache<geom_core::Dual64>) {
///     let _ = row.certificate();
/// }
/// ```
///
/// and the same reads at a certifying scalar:
///
/// ```
/// fn reads(row: &geom_brep::PcurveCache<f64>) -> f64 {
///     row.certificate().envelope
/// }
/// ```
#[derive(Clone, Debug)]
pub struct RowCertificate<T: Real> {
    certificate: PcurveCertificate<T>,
    support: Option<Arc<RowSupport<T>>>,
}

/// What a row door's checks found, with the support they ran on: a
/// [`RowCertificate`] before the scalar is asked to hold one.
struct RowVerdict<T: Real> {
    verdict: PcurveVerdict<T>,
    support: Option<Arc<RowSupport<T>>>,
}

impl<T: CertifiedEnclosure> RowVerdict<T> {
    /// The record of these checks ([`PcurveVerdict::certificate`]).
    fn certificate(self) -> RowCertificate<T> {
        RowCertificate {
            certificate: self.verdict.certificate(),
            support: self.support,
        }
    }
}

/// **A chart row in a record map** ([`geom_core::scalar_map`]): its
/// image and its span at the target, which the target certifies through
/// the door the image's kind names ([`RowImage::earned`]). The row's
/// [`RowCertificate`] is named and left behind: a dual holds none, by
/// type, and the target earns its own.
///
/// **No certificate crosses, by type**: an edge and a row map to what
/// their target certifies (an edge's spec, a row's image), a surface is
/// geometry that holds none (an approximating face's sits on its slot,
/// earned at the target), and no certificate kind a body stores
/// has a map of its own: an edge's certificate and its locus, a row's
/// certificate. Nor does the turn an edge's mint decided, which the
/// target's mint decides again.
///
/// ```compile_fail,E0277
/// fn crosses<X: geom_core::scalar_map::MapScalar<f64>>() {}
/// crosses::<geom_brep::Certificate<f64>>();
/// ```
///
/// ```compile_fail,E0277
/// fn crosses<X: geom_core::scalar_map::MapScalar<f64>>() {}
/// crosses::<geom_brep::SpanTurn<f64>>();
/// ```
///
/// ```compile_fail,E0277
/// fn crosses<X: geom_core::scalar_map::MapScalar<f64>>() {}
/// crosses::<geom_brep::LocusCertificate<f64>>();
/// ```
///
/// ```compile_fail,E0277
/// fn crosses<X: geom_core::scalar_map::MapScalar<f64>>() {}
/// crosses::<geom_brep::PcurveCertificate<f64>>();
/// ```
///
/// ```compile_fail,E0277
/// fn crosses<X: geom_core::scalar_map::MapScalar<f64>>() {}
/// crosses::<geom_brep::RowCertificate<f64>>();
/// ```
///
/// The records that hold them map to what the target certifies:
///
/// ```
/// fn crosses<X: geom_core::scalar_map::MapScalar<f64>>() {}
/// crosses::<geom_brep::EdgeCurve<f64>>();
/// crosses::<geom_brep::PcurveCache<f64>>();
/// crosses::<geom::Surface<f64>>();
/// ```
///
/// A fit crosses as no image: what the source admitted is no value at
/// the target, which fits its own through its lane (DL5.3).
#[derive(Clone, Debug)]
pub struct RowImage<T: Real> {
    /// The crossed image; `None` for a fit, which the target fits again.
    pcurve: Option<Pcurve<T>>,
    params: (T, T),
}

impl<T: Real> geom_core::scalar_map::MapScalar<T> for PcurveCache<T> {
    type At<U: Real> = RowImage<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, lift: &W) -> RowImage<W::To> {
        let Self {
            pcurve,
            param_start,
            param_end,
            certified: _,
        } = self;
        RowImage {
            pcurve: pcurve.walk(lift),
            params: (lift.of(*param_start), lift.of(*param_end)),
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: CertifiedEnclosure> PcurveCache<T> {
    /// **Which of this row's stored fields differ from `other`'s**, every
    /// field named: the image, the span and the support's carrier and
    /// surface by their stored numbers, the rest by `Debug`. At a
    /// certifying scalar alone, where a row holds its record.
    #[must_use]
    pub fn stored_differences<U: CertifiedEnclosure>(
        &self,
        other: &PcurveCache<U>,
    ) -> Vec<&'static str> {
        use geom_core::scalar_map::stored_numbers as n;
        let Self {
            pcurve,
            param_start,
            param_end,
            certified,
        } = self;
        let mut out = Vec::new();
        let mut differ = |name, same: bool| {
            if !same {
                out.push(name);
            }
        };
        differ(
            "pcurve",
            pcurve.stored_numbers() == other.pcurve.stored_numbers()
                && format!("{pcurve:?}") == format!("{:?}", other.pcurve),
        );
        differ(
            "params",
            n(&(*param_start, *param_end)) == n(&(other.param_start, other.param_end)),
        );
        let (ours, theirs) = (T::held(certified), U::held(&other.certified));
        differ(
            "certificate",
            format!("{:?}", ours.certificate) == format!("{:?}", theirs.certificate),
        );
        differ(
            "support",
            match (&ours.support, &theirs.support) {
                (None, None) => true,
                (Some(a), Some(b)) => {
                    let RowSupport {
                        carrier,
                        surface,
                        band,
                        fitted,
                        recorded,
                    } = &**a;
                    n(carrier) == n(&b.carrier)
                        && n(surface) == n(&b.surface)
                        && *band == b.band
                        && *fitted == b.fitted
                        && *recorded == b.recorded
                }
                _ => false,
            },
        );
        out
    }
}

impl<T: Decide> RowImage<T> {
    /// The crossed image; `None` for a fit, which crosses as no image.
    #[must_use]
    pub fn pcurve(&self) -> Option<&Pcurve<T>> {
        self.pcurve.as_ref()
    }

    /// The span.
    #[must_use]
    pub fn params(&self) -> (T, T) {
        self.params
    }

    /// **The row certified at this scalar** for `carrier` on `surface`
    /// at `band`: a crossed image through the door its kind names
    /// ([`PcurveCache::certify_stated_image`]), and a fit fitted again
    /// here by this scalar's lane ([`crate::FittedLaneOf::general_image`]).
    ///
    /// # Errors
    ///
    /// As [`PcurveCache::certify_stated_image`] for a crossed image; for a
    /// fit, the lane's own, and [`PcurveCertifyError::FittedLaneUnsupported`]
    /// where this scalar holds no lane.
    pub fn earned(
        &self,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<PcurveCache<T>, PcurveCertifyError> {
        match (&self.pcurve, fitted) {
            (Some(image), fitted) => PcurveCache::certify_stated_image(
                image,
                self.params,
                carrier,
                surface,
                band,
                fitted,
            ),
            #[cfg(any(test, feature = "test-support"))]
            (None, Some(_)) if dependent_mutants::earned_refuses_a_fit() => {
                Err(PcurveCertifyError::FittedLaneUnsupported { scalar: T::NAME })
            }
            (None, Some(lane)) => lane.general_image(carrier, self.params, surface, band),
            (None, None) => Err(PcurveCertifyError::FittedLaneUnsupported { scalar: T::NAME }),
        }
    }
}

/// **What a row's checks read besides the row**: the edge's carrier,
/// the chart's surface, the band, and whether check 4 read the image
/// through the fitted door ([`RowSupport::fitted_read`]). With the row's
/// image and span this is the whole input of the checks
/// ([`PcurveCache::certify`]'s four), so a certificate whose support
/// compares the same, by the comparison [`crate::LocusCertificate`]
/// reads ([`Curve3::same_numbers_by`], [`Surface::same_numbers_by`] with
/// [`Real::same_value`]), is the one deriving it again would return. A
/// harmonic row records none: its check 4 reads the incidence read's
/// witness, taken over the span its door was asked about.
#[derive(Clone, Debug)]
struct RowSupport<T: Real> {
    carrier: Curve3<T>,
    surface: Surface<T>,
    band: Band,
    fitted: bool,
    /// The decisions the row's checks recorded, which a read replays.
    recorded: Replayable,
}

impl<T: Decide> RowSupport<T> {
    /// Whether check 4 of `pcurve` reads it through the fitted door, the
    /// door held as `fitted` says: only an image that needs the door
    /// ([`Pcurve::needs_fitted_door`]) reads it, so for any other whether
    /// a pass held the door is no part of the support.
    fn fitted_read(pcurve: &Pcurve<T>, fitted: bool) -> bool {
        fitted && pcurve.needs_fitted_door()
    }

    /// The support of checks that read `carrier` on `surface` at `band`,
    /// `fitted` whether they held the fitted door, with the decisions
    /// they `recorded`; `None` for a harmonic row (the type's docs).
    fn of(
        pcurve: &Pcurve<T>,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: bool,
        recorded: Replayable,
    ) -> Option<Arc<Self>> {
        (!matches!(pcurve, Pcurve::Harmonic { .. })).then(|| {
            Arc::new(Self {
                carrier: carrier.clone(),
                surface: surface.clone(),
                band,
                fitted: Self::fitted_read(pcurve, fitted),
                recorded,
            })
        })
    }

    /// Whether these checks would read `pcurve` as they did: `carrier`
    /// on `surface` at `band`, the fitted door held as `fitted` says.
    fn holds(
        &self,
        pcurve: &Pcurve<T>,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: bool,
    ) -> bool {
        self.band == band
            && self.fitted == Self::fitted_read(pcurve, fitted)
            && self.carrier.same_numbers_by(carrier, T::same_value)
            && self.surface.same_numbers_by(surface, T::same_value)
    }
}

impl<T: Decide> PcurveCache<T> {
    /// The certificate `held`, this row's own record, where its checks
    /// read `carrier` on `surface` at `band` with the fitted door held as
    /// `fitted` says: the support they ran on, compared, never taken on a
    /// door's word.
    fn held_for<'h>(
        &self,
        held: &'h RowCertificate<T>,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: bool,
    ) -> Option<(PcurveCertificate<T>, &'h Replayable)> {
        held.support
            .as_ref()
            .filter(|support| support.holds(&self.pcurve, carrier, surface, band, fitted))
            .map(|support| (held.certificate, &support.recorded))
    }

    /// **This row, certified again by a door that keeps it**: its own
    /// certificate where its support is `carrier` on `surface` at `band`
    /// with `fitted` held as it was, and otherwise the image certified
    /// anew through the door its kind names
    /// ([`PcurveCache::certify_stated_image`]). At every scalar
    /// ([`PcurveCache::through_the_door`]): a dual holds no record, so it
    /// derives the image's anew, and refuses where its base does.
    ///
    /// # Errors
    ///
    /// As [`PcurveCache::certify_stated_image`].
    pub fn restated(
        &self,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<Self, PcurveCertifyError> {
        let read = Read {
            span: self.params(),
            carrier,
            surface,
            band,
        };
        let certified = Self::through_the_door(RowDoor::Restated(self, fitted, read))?;
        Ok(Self {
            pcurve: self.pcurve.clone(),
            param_start: self.param_start,
            param_end: self.param_end,
            certified,
        })
    }

    /// **The record of `image` certified through the door its kind names**
    /// ([`Pcurve::certifying_door`]) over `span`: what
    /// [`PcurveCache::certify_stated_image`] holds. The one home of the
    /// fitted door's absence: an image only that door certifies
    /// ([`Pcurve::needs_fitted_door`]) draws its refusal where `fitted`
    /// is `None` ([`fitted_record`], [`projected_record`]).
    fn stated_record(
        image: &Pcurve<T>,
        span: (T, T),
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<RowVerdict<T>, PcurveCertifyError> {
        match image {
            closed @ (Pcurve::Harmonic { .. }
            | Pcurve::FocalSection(_)
            | Pcurve::Spiric { .. }
            | Pcurve::IsoLine { .. }
            | Pcurve::IsoArc { .. }) => closed_form_record(closed, span, carrier, surface, band),
            fitted_image @ (Pcurve::Fitted(_) | Pcurve::General(_)) => {
                fitted_record(fitted_image, span, carrier, surface, band, fitted)
            }
            projected @ Pcurve::Projected(_) => {
                projected_record(projected, span, carrier, surface, band, fitted)
            }
        }
    }

    /// **A row door's record, held as the scalar holds one, and its
    /// verdict made at every scalar** (DUAL-DESIGN DL3: a finding the base
    /// scalar's build makes at a door that its finish does not repeat is
    /// made at that door in a dual build too). Where the scalar certifies,
    /// the door's checks run in its certify half ([`RowAtRest`]) and their
    /// record is held. Where it does not (a dual), the half runs nothing,
    /// and the door runs the same checks here, in the dual's arithmetic:
    /// a dual decides on its value channel, so the verdict is the base
    /// scalar's on the same values, and the record they make is dropped.
    /// No finish repeats a row door's checks, which is why the dual's
    /// side runs them.
    fn through_the_door<L: crate::FittedLaneOf<T>>(
        door: RowDoor<'_, T, L>,
    ) -> Result<T::Carries<RowCertificate<T>>, PcurveCertifyError> {
        let ran = core::cell::Cell::new(false);
        let certified = T::certified(RowAtRest {
            door,
            ran: Some(&ran),
        })?;
        if !ran.get() {
            door.on_the_value_channel()?;
        }
        Ok(certified)
    }

    /// **The refusal of a fitted or general image where the pass holds
    /// no fitted door**: check 4's,
    /// [`PcurveCertifyError::FittedLaneUnsupported`], after checks 1–3
    /// (`fitted_refusal_without_lane`), ended by the carrier's incidence
    /// read as every door's refusal is. No row is built.
    fn refused_without_the_fitted_door(
        image: &Pcurve<T>,
        span: (T, T),
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
    ) -> PcurveCertifyError {
        let refused = incidence_ended(
            carrier,
            span,
            span,
            surface,
            band,
            |e| e,
            |_| {
                Err::<(), _>(fitted_refusal_without_lane(
                    image, span, carrier, surface, band,
                ))
            },
        );
        match refused {
            Err(refusal) => refusal,
            Ok(()) => unreachable!("a refusal certifies nothing"),
        }
    }
}

/// **A proposed image's row record**, as its door
/// ([`PcurveCache::admit_fit`], [`PcurveCache::admit_line`]) hands it back
/// from the net entry: the row's certificate, held as the scalar holds
/// one.
struct RowAdmitted<T: Real>(T::Carries<RowCertificate<T>>);

impl<T: Real> geom_core::solved::net_certificate_roster::Listed for RowAdmitted<T> {}

/// What a row's checks read besides its image: the span, the edge's
/// carrier, the chart's surface and the band.
struct Read<'a, T: Real> {
    span: (T, T),
    carrier: &'a Curve3<T>,
    surface: &'a Surface<T>,
    band: Band,
}

/// Which door's checks a [`RowAtRest`] runs, with what they read.
enum RowDoor<'a, T: Real, L> {
    /// A stored row's at rest ([`RowAtRest::new`]), through the fitted
    /// door.
    AtRest(&'a PcurveCache<T>, Read<'a, T>),
    /// [`PcurveCache::certify`]'s.
    ClosedForm(&'a Pcurve<T>, Read<'a, T>),
    /// The door the image's kind names
    /// ([`PcurveCache::certify_stated_image`]).
    Stated(&'a Pcurve<T>, Option<L>, Read<'a, T>),
    /// [`PcurveCache::restated`]'s.
    Restated(&'a PcurveCache<T>, Option<L>, Read<'a, T>),
    /// A held record kept by a door that moves what its support read
    /// ([`PcurveCache::mirrored_v`]): the
    /// certificate restated, the support left behind, nothing checked.
    Kept(&'a T::Carries<RowCertificate<T>>),
}

impl<T: Real> Clone for Read<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for Read<'_, T> {}

impl<T: Real, L: Copy> Clone for RowDoor<'_, T, L> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real, L: Copy> Copy for RowDoor<'_, T, L> {}

impl<T: Decide, L: crate::FittedLaneOf<T>> RowDoor<'_, T, L> {
    /// **This door's checks at a scalar that holds no record**
    /// ([`PcurveCache::through_the_door`]), their record dropped: the
    /// building doors' checks, an image restated anew (there is no held
    /// record to read). A kept record checks nothing; a stored row at rest
    /// is the at-rest pass's, which a base-scalar build makes and no finish
    /// of a dual build runs today (`topo::copy_out::copied_out`, which
    /// would, has test callers only).
    fn on_the_value_channel(self) -> Result<(), PcurveCertifyError> {
        match self {
            Self::ClosedForm(pcurve, read) => {
                closed_form_record(pcurve, read.span, read.carrier, read.surface, read.band)
                    .map(drop)
            }
            Self::Stated(pcurve, lane, read) => PcurveCache::stated_record(
                pcurve,
                read.span,
                read.carrier,
                read.surface,
                read.band,
                lane,
            )
            .map(drop),
            Self::Restated(row, lane, read) => PcurveCache::stated_record(
                &row.pcurve,
                row.params(),
                read.carrier,
                read.surface,
                read.band,
                lane,
            )
            .map(drop),
            Self::AtRest(..) | Self::Kept(_) => Ok(()),
        }
    }
}

/// [`PcurveCache::certify`]'s record of `pcurve` over `span`.
fn closed_form_record<T: Decide>(
    pcurve: &Pcurve<T>,
    span: (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<RowVerdict<T>, PcurveCertifyError> {
    let (verdict, recorded) = closed_form_checks(pcurve, span.0, span.1, carrier, surface, band)?;
    Ok(RowVerdict {
        verdict,
        support: RowSupport::of(pcurve, carrier, surface, band, false, recorded),
    })
}

/// The fitted lane's record of a fitted or general `pcurve` over
/// `span`, through `lane` (`run_fitted_checks`); with no lane, its
/// refusal.
fn fitted_record<T: Decide>(
    pcurve: &Pcurve<T>,
    span: (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<RowVerdict<T>, PcurveCertifyError> {
    match pcurve {
        Pcurve::Fitted(_) | Pcurve::General(_) => {}
        Pcurve::Harmonic { .. }
        | Pcurve::FocalSection(_)
        | Pcurve::Spiric { .. }
        | Pcurve::IsoLine { .. }
        | Pcurve::IsoArc { .. }
        | Pcurve::Projected(_) => {
            unreachable!("the fitted lane is handed a fitted or general image (stated_record)")
        }
    }
    let Some(lane) = lane else {
        return Err(PcurveCache::refused_without_the_fitted_door(
            pcurve, span, carrier, surface, band,
        ));
    };
    // The door's record travels with its certificate, so a row holds the
    // decisions of the one run that certified it.
    let (verdict, recorded) = incidence_ended(
        carrier,
        span,
        span,
        surface,
        band,
        |e| e,
        |_| {
            let (out, record) =
                run_replayable(|| lane.fitted_checks(pcurve, span, carrier, surface, band));
            out.map(|verdict| (verdict, record))
        },
    )?;
    Ok(RowVerdict {
        verdict,
        support: RowSupport::of(pcurve, carrier, surface, band, true, recorded),
    })
}

/// [`PcurveCache::certify_projected`]'s record of a projected `pcurve`
/// over `span`.
fn projected_record<T: Decide>(
    pcurve: &Pcurve<T>,
    span: (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    lane: Option<impl crate::FittedLaneOf<T>>,
) -> Result<RowVerdict<T>, PcurveCertifyError> {
    let fitted = lane.is_some();
    let (verdict, recorded) = run_replayable(|| {
        projected::run_projected_checks(pcurve, span.0, span.1, carrier, surface, band, lane)
    });
    Ok(RowVerdict {
        verdict: verdict?,
        support: RowSupport::of(pcurve, carrier, surface, band, fitted, recorded),
    })
}

/// [`PcurveCache::certify`]'s checks of `pcurve` over `[t0, t1]`, with
/// the decisions they recorded.
fn closed_form_checks<T: Decide>(
    pcurve: &Pcurve<T>,
    t0: T,
    t1: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<(PcurveVerdict<T>, Replayable), PcurveCertifyError> {
    let span = (t0, t1);
    // The door's record travels with its certificate, so a row holds
    // the decisions of the one run that certified it.
    incidence_ended(
        carrier,
        span,
        span,
        surface,
        band,
        |e| e,
        |shown| {
            let (out, record) = run_replayable(|| match pcurve {
                Pcurve::Fitted(_) | Pcurve::General(_) => {
                    Err(PcurveCertifyError::FittedGradeAtClosedFormDoor {
                        image: PcurveKind::of(pcurve),
                    })
                }
                // The iso lane (M6-3): closed-form like the harmonic one —
                // no bracket obligation — so it shares this `Decide`-scalar
                // door.
                iso @ Pcurve::IsoLine { .. } => run_iso_checks(iso, t0, t1, carrier, surface, band),
                Pcurve::IsoArc {
                    line,
                    g0,
                    gd,
                    t0: at0,
                    angle,
                    breaks,
                    ends,
                } => run_iso_arc_checks(
                    *line, *g0, *gd, *at0, *angle, breaks, ends, t0, t1, carrier, surface, band,
                ),
                // EXHAUSTIVE by variant, never a catch-all (D3): a
                // catch-all here would route a NEW closed-form variant
                // into the harmonic checker silently, and the build would
                // not say a word. Adding a variant must be a
                // compiler-guided edit at every dispatch site.
                Pcurve::Harmonic { u, v } => {
                    run_harmonic_checks((*u, *v), t0, t1, carrier, surface, band, shown)
                }
                // The spiric lane: closed-form like the harmonic and iso
                // ones — no bracket obligation — so it shares this
                // `Decide`-scalar door.
                spiric @ Pcurve::Spiric { .. } => {
                    run_spiric_checks_as(spiric, t0, t1, carrier, surface, band)
                }
                section @ Pcurve::FocalSection(_) => {
                    run_focal_section_checks(section, t0, t1, carrier, surface, band)
                }
                // A circle's projected row certifies here at every scalar; a
                // net's needs the fitted door, which this door does not
                // hold ([`PcurveCache::certify_projected`]).
                projected @ Pcurve::Projected(_) => projected::run_projected_checks(
                    projected,
                    t0,
                    t1,
                    carrier,
                    surface,
                    band,
                    None::<geom_core::NoLane>,
                ),
            });
            out.map(|verdict| (verdict, record))
        },
    )
}

/// **An iso image's own refusal on a spline chart**, by the checks
/// [`PcurveCache::certify`] runs and without the carrier's incidence read
/// that ends them there (`incidence_ended`). `None` where the checks hold,
/// and for an image no spline chart states a row by.
pub(crate) fn iso_image_refusal<T: Decide>(
    pcurve: &Pcurve<T>,
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Option<PcurveCertifyError> {
    match pcurve {
        Pcurve::IsoLine { .. } => run_iso_checks(pcurve, t0, t1, carrier, surface, band).err(),
        Pcurve::IsoArc {
            line,
            g0,
            gd,
            t0: at0,
            angle,
            breaks,
            ends,
        } => run_iso_arc_checks(
            *line, *g0, *gd, *at0, *angle, breaks, ends, t0, t1, carrier, surface, band,
        )
        .err(),
        Pcurve::Harmonic { .. }
        | Pcurve::FocalSection(_)
        | Pcurve::Spiric { .. }
        | Pcurve::Projected(_)
        | Pcurve::Fitted(_)
        | Pcurve::General(_) => None,
    }
}

impl<T: CertifiedEnclosure> PcurveCache<T> {
    /// The certification record of the run that admitted this cache: a
    /// reading at a certifying scalar alone ([`RowCertificate`]).
    pub fn certificate(&self) -> &PcurveCertificate<T> {
        &T::held(&self.certified).certificate
    }
}

impl<T: Real> RowCertificate<T> {
    /// This record with its support dropped: the certificate a door
    /// keeps across a move that changes what the checks read.
    fn unsupported(&self) -> Self {
        Self {
            certificate: self.certificate,
            support: None,
        }
    }
}

impl<T: Real> PcurveCache<T> {
    /// `held` with its support dropped, where the scalar holds a record
    /// ([`RowDoor::Kept`]): the record a move keeps.
    fn kept(held: &T::Carries<RowCertificate<T>>) -> T::Carries<RowCertificate<T>> {
        match Self::keeping(held) {
            Ok(kept) => kept,
            Err(refusal) => unreachable!(
                "keeping a held record checks nothing, so refuses nothing: {refusal:?}"
            ),
        }
    }

    /// [`PcurveCache::kept`] through the scalar.
    fn keeping(
        held: &T::Carries<RowCertificate<T>>,
    ) -> Result<T::Carries<RowCertificate<T>>, PcurveCertifyError> {
        let kept = T::certified(RowAtRest::<T> {
            door: RowDoor::Kept(held),
            ran: None,
        })?;
        Ok(kept)
    }
}

impl<T: Real> PcurveCertificate<T> {
    /// Whether `other` is this certificate: every field, each scalar by
    /// [`Real::same_value`].
    #[must_use]
    pub fn same_as(&self, other: &Self) -> bool {
        let Self {
            samples,
            max_residual,
            envelope,
            statement,
        } = *self;
        samples == other.samples
            && max_residual.same_value(other.max_residual)
            && envelope.to_bits() == other.envelope.to_bits()
            && statement == other.statement
    }
}

/// **The door that certifies a kind of image** ([`Pcurve::certifying_door`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CertifyingDoor {
    /// The closed-form door, [`PcurveCache::certify`], at every scalar.
    ClosedForm,
    /// The fitted door alone: the closed-form door refuses the image.
    Fitted,
    /// The fitted door where a pass holds it, the closed-form door
    /// otherwise: a projected circle row certifies there at every scalar,
    /// and a projected net's refuses there for want of the fitted door.
    Either,
}

/// **A chart image as its derivation leaves it**: the image over its
/// carrier interval, or, where the derivation's lane choice already read
/// the image's certificate, that certificate, which holds the image and
/// its interval. A reader that certifies the image takes the certificate
/// rather than asking the same question again, and cannot see an image
/// beside a certificate that disagrees with it: there is no second copy.
#[derive(Clone, Debug)]
pub enum ChartImage<T: Real> {
    /// The image over the carrier interval `(t0, t1)`, not yet certified,
    /// as the derivation produced it in this walk: a refusal of its
    /// certificate may be its lane's gap ([`minted_refusal`]).
    Image {
        /// The chart image.
        pcurve: Pcurve<T>,
        /// The carrier interval's start.
        t0: T,
        /// The carrier interval's end.
        t1: T,
    },
    /// The image over `(t0, t1)`, not yet certified, as a description or
    /// a stored row states it: the derivation read it and produced
    /// nothing, so a refusal of its certificate is its own term, but for
    /// a fit's. A fit is the lane's proposal whoever holds it (DL5.2), so
    /// the arm decides and its refusal is the lane's gap
    /// ([`ChartImage::refused`]).
    Stated {
        /// The chart image.
        pcurve: Pcurve<T>,
        /// The carrier interval's start.
        t0: T,
        /// The carrier interval's end.
        t1: T,
    },
    /// The image with the certificate its lane choice read.
    Certified(PcurveCache<T>),
}

impl<T: Real> ChartImage<T> {
    /// The chart image.
    pub fn pcurve(&self) -> &Pcurve<T> {
        match self {
            Self::Image { pcurve, .. } | Self::Stated { pcurve, .. } => pcurve,
            Self::Certified(cache) => cache.pcurve(),
        }
    }

    /// The carrier interval the image is over.
    pub fn window(&self) -> (T, T) {
        match self {
            Self::Image { t0, t1, .. } | Self::Stated { t0, t1, .. } => (*t0, *t1),
            Self::Certified(cache) => cache.params(),
        }
    }

    /// **A refusal of this image's certificate, as its reader reports
    /// it**: the lane's gap ([`minted_refusal`]) where the image is the
    /// lane's proposal (one this walk derived, or a fit, whoever holds
    /// it: the arm decides, not the label), its own term otherwise.
    #[must_use]
    pub fn refused(
        &self,
        error: PcurveCertifyError,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
    ) -> PcurveCertifyError {
        let pcurve = self.pcurve();
        match self {
            Self::Image { .. } => minted_refusal(error, pcurve, carrier, surface),
            Self::Stated { .. } | Self::Certified(_) if matches!(pcurve, Pcurve::Fitted(_)) => {
                minted_refusal(error, pcurve, carrier, surface)
            }
            Self::Stated { .. } | Self::Certified(_) => error,
        }
    }

    /// The chart image, its certificate dropped.
    pub fn into_pcurve(self) -> Pcurve<T> {
        match self {
            Self::Image { pcurve, .. } | Self::Stated { pcurve, .. } => pcurve,
            Self::Certified(cache) => cache.pcurve,
        }
    }
}

impl<T: Real> PcurveCache<T> {
    /// The cached chart image.
    pub fn pcurve(&self) -> &Pcurve<T> {
        &self.pcurve
    }

    /// The carrier-parameter interval `(t₀, t₁)` this pcurve is
    /// certified over — the edge's own interval (spec §2).
    pub fn params(&self) -> (T, T) {
        (self.param_start, self.param_end)
    }

    /// The same certified cache with its image mirrored in `v`
    /// ([`Pcurve::mirror_v`]), for a chart whose second frame axis was
    /// negated — the interval and the certificate travel verbatim.
    ///
    /// Why the certificate is still the certificate is stated once,
    /// on [`Pcurve::mirror_v`]: a certificate stores norms and nothing
    /// in chart coordinates ([`PcurveCertificate`]'s fields are
    /// `samples`, `max_residual`, `envelope`, `statement` and the
    /// fitted lane's `ssi`), and every value the schedule metres is
    /// bit-identical on the mirrored chart. So this is the same kind
    /// of door as [`crate::EdgeCurve::with_remapped_surfaces`]: it
    /// cannot express a geometry change, only the one re-statement
    /// under which no metred value can move, which is why it hands
    /// out a certificate without a run.
    ///
    /// # Errors
    ///
    /// `None` exactly when [`Pcurve::mirror_v`] answers `None` — a
    /// [`SpiricImage::Wall`] image, which has no reflected locus; that
    /// door's own docs say why, and why no door in the tree reaches it.
    #[must_use]
    pub fn mirrored_v(&self) -> Option<Self> {
        Some(Self {
            pcurve: self.pcurve.mirror_v()?,
            param_start: self.param_start,
            param_end: self.param_end,
            certified: Self::kept(&self.certified),
        })
    }
}

impl<T: Decide> PcurveCache<T> {
    /// Certifies a **closed-form** image — [`Pcurve::Harmonic`],
    /// [`Pcurve::IsoLine`], [`Pcurve::IsoArc`], [`Pcurve::Spiric`] or
    /// [`Pcurve::FocalSection`] — of `carrier` on `surface` over
    /// `[t0, t1]`: the minting lane's door, at every `Decide` scalar.
    /// Which of the five is being certified selects the check-4
    /// statement and nothing else; the other three checks are one
    /// sequence.
    ///
    /// The checks run at every scalar, and refuse at every scalar
    /// ([`PcurveCache::through_the_door`]): the record they make is held
    /// where the scalar certifies, and at a dual dropped, so a dual row
    /// holds no [`RowCertificate`] and refuses where its base does
    /// (DUAL-DESIGN DL3).
    ///
    /// A [`Pcurve::Fitted`] image refuses here at every scalar, naming
    /// [`PcurveCache::certify_stated_image`]: the fitted lane's certificate
    /// is a hull bound, which needs a CERTIFYING scalar
    /// (`Decide + Bounds + CertifiedEnclosure`), and hiding that
    /// behind this signature
    /// would put the whole minting pipeline behind a bound it does not
    /// need (a dual body mints closed-form pcurves perfectly well).
    ///
    /// The check sequence (fixed order, D9; every margin in metres):
    ///
    /// 0. **Incidence**: the carrier is read on the chart before any
    ///    image is metered (`read_incidence`, the mint's own read, D3),
    ///    so a carrier off its face ends as that read, the stored culprit
    ///    at rest, and never as check 3's residual; check 3 then meters
    ///    the image's fidelity to a carrier on the face.
    /// 1. **Lane**: the chart and carrier kinds are ones this module
    ///    certifies in closed form. On a [`Pcurve::Harmonic`] image, the
    ///    **kind check**: each channel is its chart coordinate's kind, a
    ///    [`Channel::Angle`] where the coordinate is an angle and a
    ///    [`Channel::Free`] where it is not
    ///    ([`PcurveCertifyError::ChannelKindMismatch`]); and the stored
    ///    windings are counts a closed-form table holds, at most one
    ///    turn per carrier period
    ///    ([`PcurveCertifyError::ChartWindingUnsupported`]). Structure,
    ///    compared with no decision.
    /// 2. **Interval**: `t₁ − t₀` is definitely forward, metered
    ///    through the carrier's own rate. The image's angles span at
    ///    most one period because the carrier's interval does (the edge
    ///    certificate's `IntervalSpan::Winding`); a spline net's
    ///    projected image, whose parameter is no angle, has its own
    ///    period gate here.
    /// 3. **Schedule**: `|S(P(tᵢ)) − C(tᵢ)| ≤ ε` at the
    ///    [`CERT_SAMPLES`] schedule — evaluated through
    ///    `Surface::eval` and `Curve3::eval` directly, so the closed
    ///    form step 4 states is *verified* at the samples, never
    ///    trusted. On a [`Pcurve::Harmonic`] or [`Pcurve::FocalSection`]
    ///    image step 4 is the whole
    ///    certified statement and this step is its cross-check: it runs
    ///    on the witness lane ([`geom_core::Witness::Inexact`]: `f64`,
    ///    `Sym<f64>`), records no verdict, and is not run at an
    ///    exact-witness scalar (`Interval`, `Sym<Interval>`), at a point
    ///    or over a box.
    /// 4. **Envelope**: the between-samples sup bound over the whole
    ///    span ≤ ε, by the lane the variant selects.
    ///    - [`Pcurve::Harmonic`]: the closed-form bound
    ///      ([`EnvelopeStatement::MapResidualClosedForm`]) — on a
    ///      periodic chart the carrier's incidence with the chart plus
    ///      the stored image's fidelity to the image re-derived from the
    ///      carrier. The **winding compare** comes first: the stored
    ///      windings equal the derived name's exactly, or the row refuses
    ///      as [`PcurveCertifyError::WindingMismatch`]. Fidelity then
    ///      carries every drift the real coefficients admit (an ε-shell
    ///      around the exact harmonic family), so the stored envelope
    ///      bounds the pcurve actually certified; it is zero on every
    ///      minted cache, and exists so the certificate is honest for
    ///      every input `certify` admits, attach-path ones included. A
    ///      refusal names its term ([`PcurveCheck::EnvelopeTerm`]).
    ///    - [`Pcurve::IsoLine`] / [`Pcurve::IsoArc`]: the traversed
    ///      row's control-difference hull
    ///      ([`EnvelopeStatement::MapResidualIsoHull`]).
    ///    - [`Pcurve::Spiric`]: `span{1, f, sin t}` in closed form for
    ///      a cap image, and an algebraic IDENTITY for a wall image
    ///      ([`EnvelopeStatement::SpiricIdentity`]) — each plus the
    ///      drift its own check 1 admitted, and each zero on every
    ///      minted image, for the same reason fidelity is.
    ///    - [`Pcurve::FocalSection`]: the harmonic closed form of the
    ///      image's Kepler decomposition plus its remainder terms
    ///      (`focal_section_envelope`).
    ///    - [`Pcurve::Projected`]: the projected bound
    ///      ([`EnvelopeStatement::MapResidualProjected`]).
    ///
    ///    The spiric, focal-section and projected statements are 3-D and
    ///    cannot see a whole period of an angle channel, so each also
    ///    carries its **placement terms** (`placement_terms`, as
    ///    `FidelityU`/`FidelityV`): a lifted copy refuses there as on the
    ///    harmonic lane. Every lane decides its verdict once
    ///    (`envelope_verdict`).
    ///
    /// # Errors
    ///
    /// The first failing check, as a typed [`PcurveCertifyError`];
    /// [`PcurveCertifyError::ImageMismatch`] for a fitted or general
    /// image offered to this door.
    pub fn certify(
        pcurve: Pcurve<T>,
        t0: T,
        t1: T,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
    ) -> Result<Self, PcurveCertifyError> {
        let read = Read {
            span: (t0, t1),
            carrier,
            surface,
            band,
        };
        let certified = Self::through_the_door(RowDoor::<'_, T, geom_core::NoLane>::ClosedForm(
            &pcurve, read,
        ))?;
        Ok(Self {
            pcurve,
            param_start: t0,
            param_end: t1,
            certified,
        })
    }
}

impl<T: Decide> PcurveCache<T> {
    /// **The door a fit enters `T` by** ([`Pcurve::Fitted`], U2's admitted
    /// arm): the `f64` net a fit proposed, entered at `T` through the net
    /// entry ([`geom_core::solved::admit_net`]), held as that entry holds
    /// an admitted value ([`geom_core::Real::Admits`]), and admitted by
    /// the fitted lane's four checks against this chart. The row comes
    /// back with its certificate, whose envelope is what the checks
    /// bounded; no reader sees the fit before its certificate, and nothing
    /// else makes a `Fitted` row (DL5.3). A net a construction or a
    /// description states is no proposal: it is a [`Pcurve::General`]
    /// row, and certifies through [`PcurveCache::certify_stated_image`].
    ///
    /// The four checks, in the fixed order of [`PcurveCache::certify`],
    /// differ from the closed-form lane's in two places that are the
    /// whole content of the lane: check 1 admits any carrier on a spline
    /// chart, and check 4 is the hull bound on `|S(P(t)) − C(t)|` over
    /// the whole span against this chart alone
    /// ([`EnvelopeStatement::MapResidualComposite`]). The row reads no
    /// mate surface: an intersection carrier's uniqueness tube is the
    /// edge's certificate (C2). A refusal is ended by the carrier's
    /// incidence read (`incidence_ended`), so a carrier off its wall ends
    /// as that read and never as the image's own bound.
    ///
    /// - **certify**: every sampled map residual is coincident with
    ///   zero and the envelope, the hull sup bound, is within ε;
    /// - **refuse**: [`PcurveCertifyError::FittedCertificate`] (a
    ///   definite limb failure) or [`PcurveCertifyError::
    ///   IntervalNotForward`];
    /// - **escalate**: [`PcurveCertifyError::Escalated`] /
    ///   [`PcurveCertifyError::FittedEscalated`] (a sliver-band
    ///   verdict).
    ///
    /// It takes the lane itself, so it is declared over the certifying
    /// bound and is no function at a dual:
    ///
    /// ```compile_fail,E0277
    /// let _ = geom_brep::PcurveCache::<geom_core::Dual64>::admit_fit;
    /// ```
    ///
    /// ```
    /// let _ = geom_brep::PcurveCache::<f64>::admit_fit;
    /// ```
    ///
    /// # Errors
    ///
    /// The first failing check, as a typed [`PcurveCertifyError`];
    /// [`PcurveCertifyError::CarrierDomain`] where the net does not build
    /// at `T`.
    #[allow(clippy::too_many_arguments)] // one parameter per named quantity
    pub fn admit_fit(
        image: NurbsCurve2<f64>,
        t0: T,
        t1: T,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        lane: crate::FittedLane<T>,
    ) -> Result<Self, PcurveCertifyError>
    where
        T: geom_core::Certifies,
    {
        let enter = |image: &NurbsCurve2<f64>, lift: &geom_core::solved::NetLift<'_, T>| {
            Ok(Arc::new(crate::edge_nurbs::entered(image, lift)))
        };
        let check = |held: &T::Admits<Arc<NurbsCurve2<T>>>| {
            Self::admitted_row(
                &Pcurve::Fitted(held.clone()),
                (t0, t1),
                carrier,
                surface,
                band,
                lane,
            )
        };
        let (held, RowAdmitted(certified)) =
            geom_core::solved::admit_net(&image, enter, check)?.into_parts();
        #[cfg(test)]
        if mutants::fit_held_as_stated() {
            return Ok(Self {
                pcurve: Pcurve::General(Arc::clone(T::admitted(&held))),
                param_start: t0,
                param_end: t1,
                certified,
            });
        }
        Ok(Self {
            pcurve: Pcurve::Fitted(held),
            param_start: t0,
            param_end: t1,
            certified,
        })
    }

    /// **The first line of `candidates` its row's certificate admits**,
    /// with that certificate: the door a line placed by measured feet
    /// enters `T` by ([`crate::MeasuredLine`]). It is a proposal, as a fit
    /// is, so it is built at `T` inside the net entry
    /// ([`geom_core::solved::admit_net`]) and leaves only beside
    /// [`PcurveCache::certify`]'s record of it over the whole span.
    ///
    /// The three-point probe ([`crate::probe_pick`]'s reading, labelled
    /// `what`) stands in front: a wrong candidate passes on it before its
    /// certificate is asked. A candidate either read decides off passes to
    /// the next; one either read does not decide is kept, and refuses only
    /// where no later one is admitted ([`Answering::First`]: which line
    /// answers is the answer). `Ok(None)` where every candidate passed.
    ///
    /// [`Answering::First`]: geom_core::ladder::Answering::First
    ///
    /// # Errors
    ///
    /// The ladder's ranked [`Indeterminate`], where no candidate is
    /// admitted and one did not decide.
    pub(crate) fn admit_line(
        what: impl geom_core::Names,
        candidates: Vec<crate::MeasuredLine<T>>,
        (t0, t1): (T, T),
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
    ) -> Result<Option<Self>, Indeterminate>
    where
        T: geom_core::Certifies,
    {
        use geom_core::ladder::{Answering, Rung, climb};
        let read = Read {
            span: (t0, t1),
            carrier,
            surface,
            band,
        };
        let miss = crate::edge_nurbs::probe_miss(carrier, (t0, t1 - t0), surface);
        climb(Answering::First, candidates, |line| {
            let enter = |line: &crate::MeasuredLine<T>,
                         lift: &geom_core::solved::NetLift<'_, T>| {
                Ok(line.entered((t0, t1), lift))
            };
            let check = |held: &T::Admits<Pcurve<T>>| {
                let pcurve = T::admitted(held);
                match Rung::decide(what, miss(pcurve), band, |d| {
                    (d.sign == Sign::Zero).then_some(())
                }) {
                    Rung::Answers(()) | Rung::Aborts(()) => {}
                    Rung::Passes => return Err(Rung::Passes),
                    Rung::InBand(cause)
                    | Rung::Blocked(cause)
                    | Rung::Unsettled(cause)
                    | Rung::Capped(cause) => return Err(Rung::kept(cause)),
                }
                Self::through_the_door(RowDoor::<'_, T, geom_core::NoLane>::ClosedForm(
                    pcurve, read,
                ))
                .map(RowAdmitted::<T>)
                .map_err(|refusal| match refusal.decided() {
                    Decision::Check(_, RefusedArm::Undecided(cause))
                    | Decision::SsiUndecided(_, cause) => Rung::kept(*cause),
                    _ => Rung::Passes,
                })
            };
            match geom_core::solved::admit_net(&line, enter, check) {
                Ok(admitted) => {
                    let (held, RowAdmitted(certified)) = admitted.into_parts();
                    Rung::Answers(Self {
                        pcurve: T::admitted(&held).clone(),
                        param_start: t0,
                        param_end: t1,
                        certified,
                    })
                }
                Err(passed) => passed,
            }
        })
        .into_reading()
    }

    /// The fitted lane's record of `pcurve` over `span`, held as the
    /// net entry's certificate ([`RowAdmitted`]).
    fn admitted_row(
        pcurve: &Pcurve<T>,
        span: (T, T),
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        lane: crate::FittedLane<T>,
    ) -> Result<RowAdmitted<T>, PcurveCertifyError>
    where
        T: geom_core::Certifies,
    {
        let read = Read {
            span,
            carrier,
            surface,
            band,
        };
        Self::through_the_door(RowDoor::Stated(pcurve, Some(lane), read)).map(RowAdmitted::<T>)
    }

    /// Certifies a **projected** image ([`Pcurve::Projected`]) with the
    /// fitted door in hand: a spline carrier's row reads its hull terms
    /// through `lane` at check 4 (certification arithmetic, C9), and a
    /// circle's reads nothing from it. `None` is check 4's refusal for a
    /// net's row, [`PcurveCertifyError::FittedLaneUnsupported`], after
    /// checks 1–3 have run.
    ///
    /// # Errors
    ///
    /// The first failing check, as a typed [`PcurveCertifyError`];
    /// [`PcurveCertifyError::ImageMismatch`] for an image of another
    /// variant.
    pub fn certify_projected(
        image: ProjectedImage<T>,
        t0: T,
        t1: T,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        lane: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<Self, PcurveCertifyError> {
        let pcurve = Pcurve::Projected(Box::new(image));
        let read = Read {
            span: (t0, t1),
            carrier,
            surface,
            band,
        };
        let certified = Self::through_the_door(RowDoor::Stated(&pcurve, lane, read))?;
        Ok(Self {
            pcurve,
            param_start: t0,
            param_end: t1,
            certified,
        })
    }
}

// bounds: certify-half — 2026-12-03 (PR 8100), the certify half: a stored row's record, read or
// derived in RowAtRest's run; the bracket read is the envelope's end, after its verdict
impl<T: geom_core::Certifies + CertifiedEnclosure> PcurveCache<T> {
    /// [`PcurveCache::restated`]'s record, `held` this row's own: its
    /// certificate where its support is the one asked about, its support
    /// kept, and otherwise the image's certified anew.
    fn restated_record(
        &self,
        held: &RowCertificate<T>,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        fitted: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<RowCertificate<T>, PcurveCertifyError> {
        if self
            .held_for(held, carrier, surface, band, fitted.is_some())
            .is_none()
        {
            return Self::stated_record(
                &self.pcurve,
                self.params(),
                carrier,
                surface,
                band,
                fitted,
            )
            .map(|found| found.certificate());
        }
        // Read as the door its kind names runs: a projected row's checks
        // alone ([`PcurveCache::certify_projected`]); every other kind's
        // ended by the carrier's incidence over the row's span, as
        // [`PcurveCache::recertify`] reads it there.
        let certificate = match self.pcurve {
            Pcurve::Projected(_) => {
                self.door_checks(Some(held), carrier, surface, band, fitted, None)?
            }
            _ => self.recertify_held(Some(held), carrier, self.params(), surface, band, fitted)?,
        };
        Ok(RowCertificate {
            certificate,
            support: held.support.clone(),
        })
    }

    /// The certification at rest — the tier-3 validator's per-half-edge
    /// pass, for EITHER lane. Same checks, same schedule, same errors,
    /// each derived here. The at-rest half ([`RowAtRest`]), which opens
    /// the row's own record where the scalar holds one, reads the row's
    /// certificate where the checks' support is the one it was derived on
    /// (the carrier, the surface, the band and whether the fitted door is
    /// held, compared), and derives it everywhere else.
    ///
    /// The carrier's incidence on the chart is read over `(t0, t1)`, the
    /// edge's own interval (`incidence_ended`): first on an analytic chart;
    /// on a spline chart where the row refuses, or where the row's span
    /// is not shown to cover the edge's, since the row's certificate
    /// bounds the carrier over the row's span alone. The read is about
    /// the edge, not the row. A row stored over another span (a foreign arc of the
    /// same locus, a row cut short) is the row's defect, which its own
    /// checks name (check 1's identity, `topo`'s row interval); read over
    /// the row's span, the carrier past its edge's ends would wear an
    /// incidence ending instead.
    ///
    /// `lane` is the fitted door: the at-rest half names it
    /// ([`RowAtRest`]). The arms whose check 4 reads it are those of
    /// [`Pcurve::needs_fitted_door`]: the `Fitted | General` arm, where
    /// [`PcurveCache::admit_fit`] does, and a projected net on a
    /// curved chart ([`PcurveCache::certify_projected`]). There `None`
    /// is check 4's refusal, [`PcurveCertifyError::FittedLaneUnsupported`]
    /// naming the scalar by [`geom_core::Real::NAME`], after checks 1–3
    /// have run (unlogged for a fitted or general row,
    /// `fitted_refusal_without_lane`); whether it is held is part of the row's support.
    ///
    /// # Errors
    ///
    /// As [`PcurveCache::certify`] / [`PcurveCache::admit_fit`],
    /// and [`PcurveCertifyError::FittedLaneUnsupported`] for a fitted
    /// cache with no door.
    pub fn recertify(
        &self,
        carrier: &Curve3<T>,
        (t0, t1): (T, T),
        surface: &Surface<T>,
        band: Band,
        lane: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<PcurveCertificate<T>, PcurveCertifyError> {
        self.recertify_held(None, carrier, (t0, t1), surface, band, lane)
    }

    /// [`PcurveCache::recertify`], with this row's own record `held`
    /// where the caller opened it ([`RowAtRest`]).
    fn recertify_held(
        &self,
        held: Option<&RowCertificate<T>>,
        carrier: &Curve3<T>,
        (t0, t1): (T, T),
        surface: &Surface<T>,
        band: Band,
        lane: Option<impl crate::FittedLaneOf<T>>,
    ) -> Result<PcurveCertificate<T>, PcurveCertifyError> {
        let row = (self.param_start, self.param_end);
        incidence_ended(
            carrier,
            (t0, t1),
            row,
            surface,
            band,
            |e| e,
            |shown| self.door_checks(held, carrier, surface, band, lane, shown),
        )
    }

    /// **The row's own checks** (all four, as the door its kind names
    /// runs them) of this row against `carrier` on `surface` at `band`,
    /// `shown` the incidence read's witness where one was taken: its
    /// certificate read where its support compares the same, its record
    /// replayed, and derived everywhere else
    /// (`locus_certificate::read_or_derive`).
    fn door_checks(
        &self,
        held: Option<&RowCertificate<T>>,
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        band: Band,
        lane: Option<impl crate::FittedLaneOf<T>>,
        shown: Option<incidence::Incident>,
    ) -> Result<PcurveCertificate<T>, PcurveCertifyError> {
        let span = (self.param_start, self.param_end);
        let checks = move || match &self.pcurve {
            Pcurve::Fitted(_) | Pcurve::General(_) => match lane {
                Some(lane) => lane.fitted_checks(&self.pcurve, span, carrier, surface, band),
                None => Err(fitted_refusal_without_lane(
                    &self.pcurve,
                    span,
                    carrier,
                    surface,
                    band,
                )),
            },
            iso @ Pcurve::IsoLine { .. } => run_iso_checks(
                iso,
                self.param_start,
                self.param_end,
                carrier,
                surface,
                band,
            ),
            Pcurve::IsoArc {
                line,
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => run_iso_arc_checks(
                *line,
                *g0,
                *gd,
                *t0,
                *angle,
                breaks,
                ends,
                self.param_start,
                self.param_end,
                carrier,
                surface,
                band,
            ),
            spiric @ Pcurve::Spiric { .. } => run_spiric_checks_as(
                spiric,
                self.param_start,
                self.param_end,
                carrier,
                surface,
                band,
            ),
            section @ Pcurve::FocalSection(_) => run_focal_section_checks(
                section,
                self.param_start,
                self.param_end,
                carrier,
                surface,
                band,
            ),
            projected @ Pcurve::Projected(_) => projected::run_projected_checks(
                projected,
                self.param_start,
                self.param_end,
                carrier,
                surface,
                band,
                lane,
            ),
            // Exhaustive by variant (see `certify`).
            Pcurve::Harmonic { u, v } => run_harmonic_checks(
                (*u, *v),
                self.param_start,
                self.param_end,
                carrier,
                surface,
                band,
                shown,
            ),
        };
        let derive = move || checks().map(|found| found.certificate());
        crate::locus_certificate::read_or_derive(
            Certified::Row,
            held.and_then(|held| self.held_for(held, carrier, surface, band, lane.is_some()))
                .map(|(held, recorded)| crate::locus_certificate::Held::own(held, recorded)),
            derive,
            |held| match derive() {
                Ok(again) if held.same_as(&again) => None,
                Ok(_) => Some("another certificate".to_owned()),
                Err(_) => Some("a refusal".to_owned()),
            },
        )
    }
}

/// **A chart row's certification, as a certify half**
/// ([`geom_core::CertifyHalf`]): a stored row's at rest
/// ([`RowAtRest::new`]: [`PcurveCache::recertify`] of the row against its
/// edge's carrier over the edge's span, on the face's chart at a band,
/// through the fitted door, its own certificate read where its support
/// is the same), and the checks of each door that builds a row. A door
/// or a pass that runs at every scalar hands it to the scalar
/// ([`geom_core::Real::certified`]), so a row's record is held where the
/// scalar certifies and nowhere else: a dual row holds no certificate.
/// A door's checks still run at every scalar: at a dual the door runs
/// them itself on the value channel and drops their record
/// ([`PcurveCache::through_the_door`]). The at-rest pass alone is not
/// run at a dual: a base-scalar build makes it, and no finish of a dual
/// build runs it today (`topo::copy_out::copied_out`, which would, has
/// test callers only).
///
/// Its fields are its own: construction makes one
/// ([`RowAtRest::new`]) and can only hand it on.
///
/// The at-rest fitted door is named here, as `FittedLane::certified()`:
/// a certifying scalar's [`crate::FittedLane`] has one value, which is
/// what its `topo::AtRestPolicy::fitted_lane` answers (pinned in
/// `topo/tests/a_dual_runs_no_row_certification_at_rest.rs`).
pub struct RowAtRest<'a, T: Real, L = geom_core::NoLane> {
    door: RowDoor<'a, T, L>,
    /// Set where the half runs: a door that runs at every scalar reads it
    /// to learn that the scalar holds no record ([`PcurveCache::through_the_door`]).
    ran: Option<&'a core::cell::Cell<bool>>,
}

impl<'a, T: Real> RowAtRest<'a, T> {
    /// The certification of the stored `row` against its edge's
    /// `carrier` over the edge's own interval `span`, on the face's
    /// chart `surface`, deciding against `band`.
    pub const fn new(
        row: &'a PcurveCache<T>,
        carrier: &'a Curve3<T>,
        span: (T, T),
        surface: &'a Surface<T>,
        band: Band,
    ) -> Self {
        Self {
            door: RowDoor::AtRest(
                row,
                Read {
                    span,
                    carrier,
                    surface,
                    band,
                },
            ),
            ran: None,
        }
    }
}

/// **[`RowAtRest`], keeping of its certificate the envelope alone**: how far
/// the row's image stands from its edge, at most, over the edge's span
/// ([`PcurveCertificate::envelope`]), in metres.
pub struct RowEnvelope<'a, T: Real>(pub RowAtRest<'a, T>);

impl<T: Real> geom_core::CertifyHalf<T> for RowEnvelope<'_, T> {
    type Record = f64;
    type Finding = PcurveCertifyError;

    // bounds: certify-half — 2026-12-29, the clause on CertifyHalf::run, which makes a half no
    // function at a dual; runs RowAtRest and reads its record's envelope
    fn run(self) -> Result<f64, PcurveCertifyError>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        let held = self.0.run()?;
        Ok(held.certificate.envelope)
    }
}

impl<T: Real, L: crate::FittedLaneOf<T>> geom_core::CertifyHalf<T> for RowAtRest<'_, T, L> {
    type Record = RowCertificate<T>;
    type Finding = PcurveCertifyError;

    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half: RowAtRest's run restates the
    // clause CertifyHalf declares and reads no bracket; it dispatches on the row door
    fn run(self) -> Result<RowCertificate<T>, PcurveCertifyError>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        if let Some(ran) = self.ran {
            ran.set(true);
        }
        match self.door {
            RowDoor::AtRest(row, read) => {
                let held = T::held(&row.certified);
                let certificate = row.recertify_held(
                    Some(held),
                    read.carrier,
                    read.span,
                    read.surface,
                    read.band,
                    Some(crate::FittedLane::certified()),
                )?;
                Ok(RowCertificate {
                    certificate,
                    support: held.support.clone(),
                })
            }
            RowDoor::ClosedForm(pcurve, read) => {
                closed_form_record(pcurve, read.span, read.carrier, read.surface, read.band)
                    .map(|found| found.certificate())
            }
            RowDoor::Stated(pcurve, lane, read) => PcurveCache::stated_record(
                pcurve,
                read.span,
                read.carrier,
                read.surface,
                read.band,
                lane,
            )
            .map(|found| found.certificate()),
            RowDoor::Restated(row, lane, read) => row.restated_record(
                T::held(&row.certified),
                read.carrier,
                read.surface,
                read.band,
                lane,
            ),
            RowDoor::Kept(held) => Ok(T::held(held).unsupported()),
        }
    }
}

/// A 3-D curve in the certified basis: `c + a·cos t + b·sin t + l·t`.
/// Both `S ∘ P` and `C` land here for every pair in the lane (module
/// docs), which is what makes the envelope closed-form.
#[derive(Clone, Copy, Debug)]
struct Harmonic3<T: Real> {
    c: Point3<T>,
    a: Vec3<T>,
    b: Vec3<T>,
    l: Vec3<T>,
}

/// The amplitude of a conic `form`'s motion off the cylinder axis
/// `axis`, in metres (its harmonic coefficients are displacements): its
/// radial `cos t`/`sin t` pair at its exact sup. A conic that turns on
/// the chart has `‖a_r‖ ≈ R`; one read in band has its winding margin
/// `‖a_r × b_r‖/R ≤ R` in the band too, so no carrier the moving class
/// could certify is read there. A line's reading is [`ruling_miss`].
fn radial_amplitude<T: Real>(form: &Harmonic3<T>, axis: Vec3<T>) -> T {
    let radial = |v: Vec3<T>| v - axis * v.dot(axis);
    let (a_r, b_r) = (radial(form.a), radial(form.b));
    let amplitude = harmonic_sup(a_r, b_r);
    #[cfg(test)]
    let amplitude = mutants::radial_amplitude(a_r, b_r).unwrap_or(amplitude);
    amplitude
}

/// The carrier in the certified basis. Total for the analytic kinds;
/// `Nurbs` carriers are refused at the lane check.
#[expect(
    clippy::disallowed_methods,
    reason = "the periodic charts' lane reads a conic's harmonic about its centre: owed a reading from the point it stores (work/curve/the-periodic-charts-certified-lane-reads-a-conics-harmonic-about-its-centre.md)"
)]
fn carrier_harmonic<T: Real>(carrier: &Curve3<T>) -> Option<Harmonic3<T>> {
    match carrier {
        &Curve3::Line(geom::Line { origin, dir }) => Some(Harmonic3 {
            c: origin,
            a: Vec3::zero(),
            b: Vec3::zero(),
            l: dir.get(),
        }),
        Curve3::Circle(_) | Curve3::Ellipse(_) => carrier.conic().map(|k| {
            let (a, b) = k.semi_diameters();
            Harmonic3 {
                c: k.frame().origin(),
                a,
                b,
                l: Vec3::zero(),
            }
        }),
        // A spiric has no `{1, cos, sin, t}` form (its `m` channel is
        // `√((R + r cos v)² − d²)`), so every chart arm of
        // [`chart_pcurve`] refuses it here, typed: its exact chart
        // images are the data-free `Pcurve` variant of the spiric
        // unit's second PR, which precedes this gate when it lands.
        Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_) => None,
    }
}

/// The side of a cone's apex a ruling or rim lies on, as a cone
/// derivation decides it on the height. A sign, not a winding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nappe {
    /// Above the apex, along the axis.
    Pos,
    /// Below it.
    Neg,
}

impl Nappe {
    /// The side as the unit sign it multiplies a direction by.
    fn value<T: Real>(self) -> T {
        match self {
            Nappe::Pos => T::one(),
            Nappe::Neg => T::zero() - T::one(),
        }
    }
}

/// **The windings a closed-form table derives**: `−1`, `0` or `1` whole
/// periods of the chart's angle per carrier period. Its one home: a
/// decided orientation names a count in it ([`winding_of`]), and a
/// stored count is read against it ([`angle_windings`]).
const WINDING_TABLE: core::ops::RangeInclusive<i32> = -1..=1;

/// The winding a decided orientation names, sign for sign, in
/// [`WINDING_TABLE`]: the one place a sign becomes a count. A count
/// reversed is the reversed sign's (`Sign::flip`), or, on a stored
/// channel, [`Channel::mapped`]'s.
fn winding_of(sign: Sign) -> i32 {
    match sign {
        Sign::Negative => -1,
        Sign::Zero => 0,
        Sign::Positive => 1,
    }
}

/// The sense a cylinder's moving conic turns about the axis, the only
/// windings its arm admits ([`Derivation::CylinderMoving`]): a decided
/// orientation that is not zero.
#[derive(Clone, Copy, Debug)]
enum Turning {
    /// Counter-clockwise about the axis.
    Forward,
    /// Clockwise.
    Backward,
}

impl Turning {
    /// The winding the image stores: its sign's, read through
    /// [`winding_of`].
    fn winding(self) -> i32 {
        winding_of(match self {
            Self::Forward => Sign::Positive,
            Self::Backward => Sign::Negative,
        })
    }
}

/// The windings a harmonic image on a periodic chart stores, read off
/// its channels by type: the azimuth's always, the second angle's where
/// the chart has one. `None` where the first channel is not an angle
/// (the image is no periodic chart's: a plane's channels are free and
/// carry no windings), or where a count winds more than once per
/// carrier period, which no closed-form table holds. Structure, read
/// with no decision.
fn angle_windings<T: Real>(u: Channel<T>, v: Channel<T>) -> Option<ChartWindings> {
    let in_table = |w: i32| WINDING_TABLE.contains(&w).then_some(w);
    Some(ChartWindings {
        u: in_table(u.winding()?)?,
        v: match v.winding() {
            None => None,
            Some(w) => Some(in_table(w)?),
        },
    })
}

/// A plane chart's image of a harmonic form: the map is affine, so the
/// coefficients map through one by one. Total.
fn plane_image<T: Real>(
    (p0, pa, pb, pl): HarmonicForm<T>,
    origin: Point3<T>,
    normal: Vec3<T>,
    u_ref: Vec3<T>,
) -> Harmonic3<T> {
    let v_ref = normal.cross(u_ref);
    Harmonic3 {
        c: origin + (u_ref * p0.x + v_ref * p0.y),
        a: u_ref * pa.x + v_ref * pa.y,
        b: u_ref * pb.x + v_ref * pb.y,
        l: u_ref * pl.x + v_ref * pl.y,
    }
}

/// **A first-degree vector function's sup over a window** of half-width
/// `w` about its middle `m`, from its value, first and second
/// derivatives there: exactly
/// `D(m + s) = D(m) + D″(m)·(1 − cos s) + D′(m)·sin s`, read at the
/// window's `|s|` at their norms, or over the whole turn as the mean's
/// norm and the pair's exact sup ([`harmonic_sup`]), or by the sup of each
/// component ([`first_degree_sup`]), whichever is the least. The numbers are
/// taken as computed (`[simple.conditioned]`): posing them about `m`, from the
/// point the conic stores, keeps their rounding at the window's scale.
fn first_degree_sup_vec<T: Real>(d: [Vec3<T>; 3], w: T) -> T {
    let half = T::from_f64(0.5);
    let reach = w.min(T::pi() * half).sin();
    let bend = (w.min(T::pi()) * half).sin().powi(2) * T::from_f64(2.0);
    let local = d[0].norm() + d[2].norm() * bend + d[1].norm() * reach;
    let turn = (d[0] + d[2]).norm() + harmonic_sup(d[2], d[1]);
    let each = Vec3::new(
        first_degree_sup(d.map(|v| v.x), w),
        first_degree_sup(d.map(|v| v.y), w),
        first_degree_sup(d.map(|v| v.z), w),
    );
    local.min(turn).min(each.norm())
}

/// **Check 4 on a plane for a conic's image** ([`Channel::Along`]): a
/// bound on `sup |S(P(t)) − C(t)|` over `span`, read in the chart's own
/// frame. With `w = C − O`, `S(P) − C = u·(F_u − G_u) + v·(F_v − G_v) −
/// (w − u·G_u − v·G_v)`, where `F` are the image's channels and
/// `G_u`, `G_v`, `G_n` the carrier's heights along the chart's axes from
/// its origin, each a polynomial along the conic about the point it
/// stores; the last term is `n·G_n`, the frame read as the rotation it
/// holds ([`EnvelopeStatement::MapResidualClosedForm`]'s frame
/// paragraph). Each difference
/// is a first-degree function of `t`, bounded about the span's middle
/// from its jets there ([`first_degree_sup_vec`]), and is exactly zero where
/// the image's channel is the carrier's own height, the same numbers
/// formed the same way.
fn plane_along_envelope<T: Real>(
    position: geom::Position<T>,
    (fu, fv): (HeightAlong<T>, HeightAlong<T>),
    frame: geom::Frame<T>,
    (t0, t1): (T, T),
) -> T {
    let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    let v_ref = normal.cross(u_ref);
    let half = T::from_f64(0.5);
    let m = (t0 + t1) * half;
    let w = (t1 - t0).abs() * half;
    let jets = |axis: Vec3<T>| position.height(origin, axis).jet_at(m);
    let (gu, gv, gn) = (jets(u_ref), jets(v_ref), jets(normal));
    let (ju, jv) = (fu.jet_at(m), fv.jet_at(m));
    // The miss in the chart's frame, `(F_u − G_u, F_v − G_v, −G_n)`, and
    // the carrier's offset `w` there, each a first-degree vector function.
    let miss: [Vec3<T>; 3] = core::array::from_fn(|k| {
        Vec3::new(
            ju[k].value - gu[k].value,
            jv[k].value - gv[k].value,
            T::zero() - gn[k].value,
        )
    });
    first_degree_sup_vec(miss, w)
}

/// The chart image `S ∘ P` in the certified basis. The rows' own
/// reference (certification reads the plane's arm alone,
/// [`plane_image`], and every periodic chart's through check 4's lemma).
///
/// - **Plane chart**: the map is affine, so the pcurve's coefficients
///   map through one by one.
/// - **Cylinder chart**: the azimuth channel is `α + β·t` with
///   `β ∈ {−1, 0, +1}` (the stored windings, [`Channel::Angle`],
///   [`angle_windings`]). For `β = 0` the
///   radial vector is constant and folds into the constant term; for
///   `β = ±1` the angle-sum identity
///   `cos(α + βt) = cos α·cos t − β·sin α·sin t` puts the radial
///   channel exactly in the basis.
#[cfg(test)]
fn chart_image_harmonic<T: Real>(pcurve: &Pcurve<T>, surface: &Surface<T>) -> Option<Harmonic3<T>> {
    // The closed-form image is the closed-form lane's business; a
    // fitted image has no harmonic decomposition by construction.
    let Pcurve::Harmonic { u, v } = *pcurve else {
        return None;
    };
    let (p0, pa, pb, pl) = harmonic_form_of(u, v);
    // A periodic chart reads the image's windings by type; a plane's
    // channels carry none.
    let windings = || angle_windings(u, v);
    match *surface {
        Surface::Plane { frame } => {
            let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            Some(plane_image((p0, pa, pb, pl), origin, normal, u_ref))
        }
        Surface::EllipticCylinder { frame, section } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let (along_u, along_v) = (
                frame.u_ref() * section.semi_u(),
                frame.v_ref() * section.semi_v(),
            );
            let (sa, ca) = p0.x.sin_cos();
            let at = along_u * ca + along_v * sa;
            let on = along_v * ca - along_u * sa;
            Some(match windings()?.u {
                0 => Harmonic3 {
                    c: origin + at + axis * p0.y,
                    a: axis * pa.y,
                    b: axis * pb.y,
                    l: axis * pl.y,
                },
                winding => Harmonic3 {
                    c: origin + axis * p0.y,
                    a: at + axis * pa.y,
                    b: on * angle_rate::<T>(winding) + axis * pb.y,
                    l: axis * pl.y,
                },
            })
        }
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            let cv = axis.cross(u_ref);
            let (sa, ca) = p0.x.sin_cos();
            // radial(α) and tangential(α) in the chart frame.
            let rad = u_ref * ca + cv * sa;
            let tang = u_ref * (T::zero() - sa) + cv * ca;
            match windings()?.u {
                0 => Some(Harmonic3 {
                    c: origin + rad * radius.get() + axis * p0.y,
                    a: axis * pa.y,
                    b: axis * pb.y,
                    l: axis * pl.y,
                }),
                winding => Some(Harmonic3 {
                    c: origin + axis * p0.y,
                    a: rad * radius.get() + axis * pa.y,
                    b: tang * (radius.get() * angle_rate::<T>(winding)) + axis * pb.y,
                    l: axis * pl.y,
                }),
            }
        }
        // The M6-3 completion (walk row 4): the cone/sphere/torus
        // closed-form tables. Every arm below is the SNAPPED image —
        // affine angular channels with winding-valued slopes.
        Surface::Cone(cone) => {
            let (axis, u_ref) = (cone.axis(), cone.u_ref());
            let (s_ha, c_ha) = cone.slope().sin_cos();
            let cv = axis.cross(u_ref);
            let (sa, ca) = p0.x.sin_cos();
            let rad = u_ref * ca + cv * sa;
            match windings()?.u {
                // Fixed azimuth: S is AFFINE in v along the ruling
                // direction, so any harmonic v channel maps through
                // exactly, coefficient by coefficient (the slant-line
                // meridian class, `v` a length).
                0 => {
                    let d = axis * c_ha + rad * s_ha;
                    Some(Harmonic3 {
                        c: cone.ruling_base(rad) + d * p0.y,
                        a: d * pa.y,
                        b: d * pb.y,
                        l: d * pl.y,
                    })
                }
                // Moving azimuth: the rim-circle class at constant
                // slant v₀ — the cone's radius there, about the axis point
                // at height v₀·cos α.
                winding => {
                    let tang = u_ref * (T::zero() - sa) + cv * ca;
                    let rho = cone.radius_along(p0.y);
                    Some(Harmonic3 {
                        c: cone.held_point() + axis * (p0.y * c_ha),
                        a: rad * rho,
                        b: tang * (rho * angle_rate::<T>(winding)),
                        l: Vec3::zero(),
                    })
                }
            }
        }
        Surface::Sphere { frame, .. } | Surface::Torus { frame, .. } => {
            let radius = match *surface {
                Surface::Sphere { radius, .. } => radius.get(),
                Surface::Torus { ring, .. } => ring.minor_radius(),
                _ => unreachable!("the arm matched a sphere or a torus"),
            };
            let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            // One body for both charts: the torus IS the sphere's
            // algebra with the spine offset `rad·R` added (R = 0
            // recovers the sphere — the sphere arm passes 0).
            let major = match *surface {
                Surface::Torus { ring, .. } => ring.major_radius(),
                _ => T::zero(),
            };
            let cv = axis.cross(u_ref);
            let (sa, ca) = p0.x.sin_cos();
            let rad = u_ref * ca + cv * sa;
            let (sd, cd) = p0.y.sin_cos();
            let windings = windings()?;
            match (windings.u, windings.v.unwrap_or(0)) {
                // Moving azimuth, constant polar v₀: the PARALLEL /
                // polar-circle class — a circle of radius
                // R + r·cos v₀ (sphere: r·cos v₀) at height r·sin v₀.
                (winding @ (-1 | 1), 0) => {
                    let tang = u_ref * (T::zero() - sa) + cv * ca;
                    let rho = major + radius * cd;
                    Some(Harmonic3 {
                        c: center + axis * (radius * sd),
                        a: rad * rho,
                        b: tang * (rho * angle_rate::<T>(winding)),
                        l: Vec3::zero(),
                    })
                }
                // Constant azimuth, moving polar (σ = ±1): the
                // MERIDIAN class — cos(δ+σt)/sin(δ+σt) expanded by the
                // angle-sum identity, exactly as the cylinder's
                // azimuth arm.
                (0, sigma @ (-1 | 1)) => {
                    let s = angle_rate::<T>(sigma);
                    Some(Harmonic3 {
                        c: center + rad * major,
                        a: rad * (radius * cd) + axis * (radius * sd),
                        b: (axis * cd - rad * sd) * (radius * s),
                        l: Vec3::zero(),
                    })
                }
                // Both channels constant: the image is one point; a
                // genuine carrier never certifies against it (the
                // schedule residuals refuse), so the honest form is
                // returned rather than a refusal invented here.
                (0, 0) => Some(Harmonic3 {
                    c: center + rad * (major + radius * cd) + axis * (radius * sd),
                    a: Vec3::zero(),
                    b: Vec3::zero(),
                    l: Vec3::zero(),
                }),
                // Both channels moving: azimuth-NON-harmonic (the
                // sphere's general circles, the torus Villarceau
                // class) — no closed form exists; the fitted lane or a
                // typed refusal owns it.
                // (`angle_windings` holds every count in `{−1, 0, 1}`.)
                _ => None,
            }
        }
        // The sphere's classes with the polar radius along the axis.
        Surface::Spheroid { frame, radii } => {
            let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
            let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let cv = axis.cross(u_ref);
            let (sa, ca) = p0.x.sin_cos();
            let rad = u_ref * ca + cv * sa;
            let (sd, cd) = p0.y.sin_cos();
            let windings = windings()?;
            match (windings.u, windings.v.unwrap_or(0)) {
                (winding @ (-1 | 1), 0) => {
                    let tang = u_ref * (T::zero() - sa) + cv * ca;
                    Some(Harmonic3 {
                        c: center + axis * (c * sd),
                        a: rad * (a * cd),
                        b: tang * (a * cd * angle_rate::<T>(winding)),
                        l: Vec3::zero(),
                    })
                }
                (0, sigma @ (-1 | 1)) => Some(Harmonic3 {
                    c: center,
                    a: rad * (a * cd) + axis * (c * sd),
                    b: (axis * (c * cd) - rad * (a * sd)) * angle_rate::<T>(sigma),
                    l: Vec3::zero(),
                }),
                (0, 0) => Some(Harmonic3 {
                    c: center + rad * (a * cd) + axis * (c * sd),
                    a: Vec3::zero(),
                    b: Vec3::zero(),
                    l: Vec3::zero(),
                }),
                _ => None,
            }
        }
        // A spline chart's image has no harmonic decomposition —
        // neither the payload's nor an approximating surface's fit. A
        // spindle sheet's harmonic lane is not built.
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => None,
    }
}

/// Both angular channels' windings for a chart (M6-3, walk row 4): the
/// azimuth channel's `β` always, plus the POLAR/MERIDIONAL channel's
/// `σ` where the second chart parameter is itself an angle (sphere `v`,
/// torus `v`). `None` = the second channel is a length (cylinder/cone
/// `v`, plane both) and its slope is unconstrained.
#[derive(Clone, Copy, Debug)]
struct ChartWindings {
    u: i32,
    v: Option<i32>,
}

/// The azimuth lever arm of a chart, in metres per radian — the safe
/// OVER-statement per kind (module docs' sphere note), and the one home
/// of [`chart_stretch_sup`]'s azimuth column: cylinder `r`, sphere `r`
/// (true arm `r·cos v ≤ r`), elliptic cylinder its longer semi-axis,
/// spheroid its equatorial radius `a` (true
/// arm `a·cos v`), torus `R + r` (the outer equator's), cone
/// `r + v_sup·sin α`, `r` its held radius — the cone has no
/// surface-level constant, so the caller supplies the pcurve box's own
/// `|v|` sup, which dominates the local arm `|r + v·sin α|` everywhere
/// the object being metered lives.
/// `v_sup` is read on the cone only.
fn azimuth_lever<T: Real>(surface: &Surface<T>, v_sup: T) -> T {
    match *surface {
        Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => radius.get(),
        Surface::EllipticCylinder { section, .. } => section.greatest(),
        Surface::Spheroid { radii, .. } => radii.equatorial_radius(),
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            let (major_radius, minor_radius) = surface.revolved_radii();
            major_radius + minor_radius
        }
        Surface::Cone(cone) => cone.radius_along(v_sup),
        // Non-periodic charts have no azimuth, so there is no lever to
        // answer — not even 1. Every caller asks on a periodic chart
        // only: `chart_sup_arms_at` on the cone arm, and the harmonic lane's
        // fidelity term and the focal and spiric lanes behind their own
        // non-periodic exclusion.
        Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => unreachable!(
            "azimuth_lever: a {} chart has no azimuth, and every caller asks on a \
             periodic chart only",
            surface.kind().name()
        ),
    }
}

/// The inf of [`azimuth_lever`] over a chart window whose second
/// parameter spans `[v_lo, v_hi]`, the arm's under-statement per kind:
/// cylinder `r` (exact); elliptic cylinder its shorter semi-axis; sphere `r·cos v` at the window's largest `|v|`
/// (`v` is a latitude, so `cos` decreases in `|v|` up to the pole, where
/// it reads zero); torus `R − r` (`R + r·cos v ≥ R − r` at every `v`);
/// cone the least `|r + v·sin α|` over the window, zero where it
/// straddles the apex; spindle sheet `R + r·cos v` at the
/// window's largest `|v|` (`cos` decreases in `|v|` up to `π`, and the
/// sheet's apexes read zero). Never negative: a window on a pole or an
/// apex reads zero.
///
/// # Panics
///
/// On a chart with no azimuth: a plane or a spline chart.
pub fn azimuth_lever_inf<T: Real>(surface: &Surface<T>, v_lo: T, v_hi: T) -> InfSpeed<T> {
    let arm = match *surface {
        Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } => surface
            .section_radii()
            .map_or_else(|| T::from_f64(f64::NAN), |(least, _)| least),
        // The equator's radius, which is the greatest lever.
        Surface::Sphere { .. } | Surface::Spheroid { .. } => {
            let half_turn = T::pi() * T::from_f64(0.5);
            azimuth_lever(surface, T::zero()) * v_lo.abs().max(v_hi.abs()).min(half_turn).cos()
        }
        Surface::Torus { ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            major_radius - minor_radius
        }
        Surface::Spindle { sheet, .. } => {
            let (major_radius, minor_radius) = sheet.radii();
            major_radius + minor_radius * v_lo.abs().max(v_hi.abs()).min(T::pi()).cos()
        }
        Surface::Cone(cone) => cone
            .radius_along(v_lo)
            .max(T::zero() - cone.radius_along(v_hi)),
        Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => unreachable!(
            "azimuth_lever_inf: a {} chart has no azimuth, and every caller asks on a \
             periodic chart only",
            surface.kind().name()
        ),
    };
    InfSpeed::new(arm.max(T::zero()))
}

/// The rate that meters this carrier's parameter into metres over its
/// whole length — the lever arm the period checks and the iso-arc,
/// spiric and fitted lanes' span checks use (the [`crate::certify`]
/// convention: radians × the conservative radius). The harmonic and
/// focal-section lanes' span checks read [`span_rate`], the floor over
/// the span itself.
/// A NURBS net answers its certified speed lower bound, the same
/// meter [`crate::certify`]'s span check uses, so a parameter span
/// crosses to model space through the kind's real metric everywhere.
/// The bound is POISON on a degenerate net, so the two lanes a NURBS
/// carrier can reach — fitted and iso — gate it through
/// [`param_rate_gate`] before metering anything through it. The
/// harmonic and ARC-RIM lanes take the rate bare because neither can
/// receive one: `carrier_harmonic` answers `None` for a net, and the
/// ARC-RIM class refuses any carrier that is not a `Curve3::Circle`.
/// A new caller that CAN see a net must take the gate.
fn param_rate<T: SpanLocate>(carrier: &Curve3<T>) -> InfSpeed<T> {
    match *carrier {
        Curve3::Line(_) => InfSpeed::new(T::one()),
        Curve3::Nurbs(ref n) => n.speed_lower_bound(),
        Curve3::Periodic(ref p) => p.speed_lower_bound(),
        Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
            match geom::carrier_speed::speed_floor(carrier) {
                Some(floor) => floor,
                None => unreachable!("`speed_floor` answers every periodic carrier"),
            }
        }
    }
}

/// The rate check 2 meters the span `t0..t1` at: a circle's or an
/// ellipse's speed floor over the span itself
/// ([`geom::carrier_speed::speed_inf_between`], never below the carrier's
/// global floor), so a short arc on a steep ellipse's flank is metered
/// at its own speed, not the minor semi-axis; every other carrier's
/// [`param_rate`].
fn span_rate<T: SpanLocate>(carrier: &Curve3<T>, t0: T, t1: T) -> InfSpeed<T> {
    match carrier {
        Curve3::Circle(_) | Curve3::Ellipse(_) => {
            geom::carrier_speed::speed_inf_between(carrier, t0, t1)
        }
        _ => param_rate(carrier),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod elliptic_lever_rows {
    use super::{azimuth_lever, azimuth_lever_inf, farthest_at};
    use geom::{Frame, SectionAxes, Surface};
    use geom_core::{Point3, Tol, Vec3};

    fn wall(frame: Frame<f64>, (a, b): (f64, f64)) -> Surface<f64> {
        Surface::EllipticCylinder {
            frame,
            section: SectionAxes::fixture(a, b, Tol::witness()),
        }
    }

    const SECTIONS: [(f64, f64); 2] = [(10.0, 1.0), (1.0, 10.0)];

    /// **The azimuth levers hold the chart's rate from either side**, each
    /// attained, on a `10 : 1` section either way round.
    ///
    /// Mutants: either lever the other semi-axis.
    #[test]
    fn the_azimuth_levers_hold_the_rate_from_either_side() {
        for section in SECTIONS {
            let w = wall(
                Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                section,
            );
            let rates = (0..=64).map(|i| {
                let u = f64::from(i) * core::f64::consts::TAU / 64.0;
                w.deriv_u(u, 0.0).norm()
            });
            let (lo, hi) = rates.fold((f64::INFINITY, 0.0_f64), |(lo, hi), r| {
                (lo.min(r), hi.max(r))
            });
            assert!((azimuth_lever(&w, 0.0) - hi).abs() < 1e-12);
            assert!((azimuth_lever_inf(&w, 0.0, 1.0).get() - lo).abs() < 1e-12);
        }
    }

    /// **The incidence read's reach holds every coordinate its distance is
    /// computed from**: the sample's offset from the anchor and the longer
    /// semi-axis beside it.
    ///
    /// Mutant: the shorter semi-axis.
    #[test]
    fn the_incidence_reach_holds_the_longer_semi_axis() {
        for section in SECTIONS {
            let w = wall(
                Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                section,
            );
            let (far, reach) = farthest_at(&w, [0.0], |_| w.eval(0.3, 4.0));
            assert!(far < 1e-12, "a point of the wall: {far}");
            let offset = (w.eval(0.3, 4.0) - Point3::origin()).norm();
            assert!(reach >= offset + 10.0, "{reach} at {section:?}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod span_rate_rows {
    use super::{Curve3, param_rate, span_rate};
    use geom_core::{Point3, Size, Vec3};

    /// **[`span_rate`] is a lower bound on the speed over the span, read
    /// at the span's own speed**: on an ellipse of semi-axes 10 and 1, at
    /// spans from 1e-9 to 2 radians starting all round it, the rate is at
    /// most the speed sampled densely over the span and at least the
    /// global floor; on the flank it is the flank's speed, about 7 times
    /// the floor. A circle's is its radius, [`param_rate`]'s.
    #[test]
    fn span_rate_bounds_the_speed_over_the_span() {
        let (a, b) = (10.0_f64, 1.0_f64);
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.3, -0.2, 0.1), Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(a),
            Size::fixture(b),
        ));
        let speed = |t: f64| (a * a * t.sin().powi(2) + b * b * t.cos().powi(2)).sqrt();
        let floor = param_rate(&ellipse).get();
        for i in 0..64 {
            let t0 = f64::from(i) * 0.1;
            for width in [1e-9, 1e-4, 0.05, 0.5, 2.0] {
                let t1 = t0 + width;
                let rate = span_rate(&ellipse, t0, t1).get();
                let least = (0..=256)
                    .map(|j| speed(t0 + width * f64::from(j) / 256.0))
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    rate <= least,
                    "[{t0}, {t1}]: rate {rate:e} above the least sampled speed {least:e}"
                );
                assert!(rate >= floor, "[{t0}, {t1}]: rate {rate:e} below the floor");
            }
        }
        let flank = core::f64::consts::FRAC_PI_4;
        let rate = span_rate(&ellipse, flank, flank + 1e-9).get();
        assert!(
            rate > 7.0 * floor,
            "a short span on the flank reads its own speed: {rate:e}"
        );
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            Size::fixture(0.7),
            Vec3::unit_x(),
        );
        for (t0, t1) in [(0.0, 1e-9), (1.0, 1.5), (0.0, 6.0)] {
            assert_eq!(
                span_rate(&circle, t0, t1).get(),
                param_rate(&circle).get(),
                "a circle's span rate is its radius over [{t0}, {t1}]"
            );
        }
    }
}

/// The collapsed-arm gate for [`param_rate`] (the
/// [`crate::certify`] idiom, `enters`' shape): the rate is metres per
/// parameter unit, so what a classifier may see is the LENGTH it
/// subtends over the carrier's own parameter extent — a NURBS net's
/// knot-domain length, and the unit parameter the closed-form kinds
/// state their rate over. A collapsed (zero/negative) or poison rate
/// cannot convert a span to metres and no forward verdict may be
/// fabricated from one; refusing here keeps that failure distinct
/// from a backwards span, which the metered span check names.
///
/// # Errors
///
/// [`Indeterminate`] under `PcurveInterval::Meter`: carrying the
/// decided margin when the subtended length is decided non-positive,
/// and the classifier's own escalation when it is in band or poison.
fn param_rate_gate<T: Decide>(
    carrier: &Curve3<T>,
    band: Band,
) -> Result<InfSpeed<T>, Indeterminate> {
    let rate = param_rate(carrier);
    let extent = match *carrier {
        Curve3::Nurbs(ref n) => {
            let (d0, d1) = n.knot_values().domain();
            d1 - d0
        }
        _ => T::one(),
    };
    geom_core::k_stats::decide_positive(PcurveInterval::Meter, Margin::metered(extent, rate), band)
        .map_err(geom_core::decision::Escalation::erased)?;
    Ok(rate)
}

/// How a residual's decision is recorded: as a verdict of the
/// certified statement ([`decide`]), or as check 4's cross-check on a
/// harmonic row, which refuses as a verdict would and records none
/// (`k_stats::check_unlogged`, audit row F20: a point build would
/// otherwise log rows a box build cannot, and the driver compares the
/// two row for row).
#[derive(Clone, Copy)]
enum Record {
    Verdict,
    CrossCheck,
}

/// Folds a residual into the running max and classifies it against the
/// band (the `certify::check_residual` idiom, one module over), recorded
/// as `record` says.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F20): the Harmonic row's cross-check at the driver's point witness"
)]
fn check_residual_as<N: geom_core::decision::Names, T: Decide>(
    record: Record,
    name: N,
    check: PcurveCheck,
    sample: u32,
    residual: Margin<T>,
    band: Band,
    max_residual: &mut T,
) -> Result<(), PcurveCertifyError> {
    *max_residual = max_residual.max(residual.value().abs());
    let decided = match record {
        Record::Verdict => decide(name, residual, band),
        Record::CrossCheck => {
            geom_core::k_stats::check_unlogged(name, residual.value(), band, "F20")
        }
    };
    match decided {
        Ok(Sign::Zero) => Ok(()),
        Ok(Sign::Positive | Sign::Negative) => Err(PcurveCertifyError::ResidualExceeded {
            check: general(check),
            sample,
        }),
        Err(cause) => Err(PcurveCertifyError::Escalated {
            check: general(check),
            sample,
            cause: N::erase(cause),
        }),
    }
}

/// **A harmonic image's channels against its chart and its carrier**,
/// structure compared with no decision, the one rule every door that
/// reads a harmonic row asks: an angle where the chart's coordinate is
/// one, and elsewhere a free channel or a conic's height
/// ([`Channel::Along`]); a conic's height only on a plane, of degree
/// one, and only for a conic carrier, whose plane image is exactly its
/// two heights (one spelling of one image: a conic's plane image stated
/// about its centre is refused, as is a conic's height on a line). A
/// caller with no carrier in hand (`None`) is held to the chart's rule.
///
/// # Errors
///
/// [`PcurveCertifyError::ChannelKindMismatch`] where a channel is not
/// its chart's; [`PcurveCertifyError::ImageMismatch`] where the channels
/// are not the carrier's spelling.
pub fn check_channels<T: Real>(
    (u, v): (Channel<T>, Channel<T>),
    surface: &Surface<T>,
    carrier: Option<&Curve3<T>>,
) -> Result<(), PcurveCertifyError> {
    let chart = surface.kind();
    let mismatch = Err(PcurveCertifyError::ChannelKindMismatch { chart });
    let Some((period_u, period_v)) = surface.angle_periods() else {
        return mismatch;
    };
    let angle = |c: Channel<T>| c.winding().is_some();
    if (angle(u), angle(v)) != (period_u.is_some(), period_v.is_some()) {
        return mismatch;
    }
    let along = |c: Channel<T>| match c {
        Channel::Along(f) => Some(f.degree()),
        _ => None,
    };
    let plane = matches!(surface, Surface::Plane { .. });
    let (au, av) = (along(u), along(v));
    if (au.is_some() || av.is_some()) && !plane {
        return mismatch;
    }
    if au.is_some_and(|d| d > 1) || av.is_some_and(|d| d > 1) {
        return Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Harmonic,
            why: "a conic's height channel is of degree one",
        });
    }
    let conic = carrier.map(|c| c.conic().is_some());
    match (
        plane,
        conic,
        au.is_some() && av.is_some(),
        au.is_some() || av.is_some(),
    ) {
        (true, Some(true), false, _) => Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Harmonic,
            why: "a conic's plane image is its two heights along the chart's axes, held as the \
                  conic is",
        }),
        (true, Some(false), _, true) => Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Harmonic,
            why: "a conic's height channel is no image of a carrier that is no conic",
        }),
        _ => Ok(()),
    }
}

/// The shared pcurve-certification engine (sequence documented on
/// [`PcurveCache::certify`]).
fn run_harmonic_checks<T: Decide>(
    (u, v): (Channel<T>, Channel<T>),
    t0: T,
    t1: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    shown: Option<incidence::Incident>,
) -> Result<PcurveVerdict<T>, PcurveCertifyError> {
    let pcurve = &Pcurve::Harmonic { u, v };
    // ---- Check 1: the certified lane. ----
    let chart = surface.kind();
    // The closed-form lane is the analytic charts'; a spline chart —
    // the payload's or an approximating surface's fit — goes through
    // the fitted lane instead.
    if !crate::edge_nurbs::is_analytic(surface) {
        return Err(PcurveCertifyError::UnsupportedChart { chart });
    }
    let Some((period_u, _)) = surface.angle_periods() else {
        // A spline chart has no closed-form lane (refused above too).
        return Err(PcurveCertifyError::UnsupportedChart { chart });
    };
    check_channels((u, v), surface, Some(carrier))?;
    // `chart_pcurve` mints a harmonic image only from a carrier's own
    // harmonic form, so a carrier without one (a spline, a spiric) was
    // handed an image it never had.
    let Some(carrier_form) = carrier_harmonic(carrier) else {
        return Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Harmonic,
            why: "the carrier has no {1, cos, sin, t} form, so no harmonic image is its own",
        });
    };
    let reach = t0.abs().max(t1.abs());
    // The windings the row stores, on a periodic chart (a plane's
    // channels carry none); a count no closed-form table holds (more
    // than one turn per carrier period) has no image here.
    if period_u.is_some() {
        let windings = angle_windings(u, v).ok_or(PcurveCertifyError::ChartWindingUnsupported)?;
        // Both angular channels moving is the sphere's general circle
        // and the torus's Villarceau class: azimuth-non-harmonic, so no
        // harmonic image exists; the projected image owns the first and
        // the focal section the second.
        if windings.u != 0 && windings.v.is_some_and(|w| w != 0) {
            return Err(PcurveCertifyError::UnsupportedChart { chart });
        }
    }

    let mut max_residual = T::zero();

    // ---- Check 2: the parameter interval, metered into metres. ----
    let rate = span_rate(carrier, t0, t1);
    let span = t1 - t0;
    let span_escalated = |cause: Indeterminate| PcurveCertifyError::Escalated {
        check: PcurveCheck::ParamSpan,
        sample: 0,
        cause,
    };
    match decide(PcurveInterval::Forward, Margin::metered(span, rate), band)
        .map_err(|e| span_escalated(e.erased()))?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(PcurveCertifyError::IntervalNotForward),
    }
    // ---- Check 3: the schedule, the closed form's cross-check. ----
    // Check 4's envelope is the whole certified statement of a harmonic
    // row (C4); the schedule cross-checks its tables on the witness lane
    // (`Witness::Inexact`), and is not run at an exact-witness scalar.
    let samples = match T::WITNESS {
        geom_core::Witness::Inexact => {
            schedule_residuals(
                Record::CrossCheck,
                pcurve,
                Stations::Computed(t0, t1),
                carrier,
                surface,
                band,
                &mut max_residual,
            )?;
            CERT_SAMPLES
        }
        geom_core::Witness::Exact => 0,
    };

    // ---- Check 4: the closed-form between-samples envelope. ----
    // A plane chart is affine, so the image's coefficients map through
    // and their differences from the carrier's are the bound. A
    // periodic chart's is frame plus incidence plus fidelity (the lemma
    // on `EnvelopeStatement::MapResidualClosedForm`).
    let (envelope, terms) = match *surface {
        Surface::Plane { frame } => match (u, v, carrier.conic()) {
            (Channel::Along(fu), Channel::Along(fv), Some(conic)) => (
                Held::read(plane_along_envelope(
                    conic.position(),
                    (fu, fv),
                    frame,
                    (t0, t1),
                )),
                None,
            ),
            _ => {
                let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let image_form = plane_image(stated_form_of(u, v), origin, normal, u_ref);
                let d_c = image_form.c - carrier_form.c;
                let d_a = image_form.a - carrier_form.a;
                let d_b = image_form.b - carrier_form.b;
                let d_l = image_form.l - carrier_form.l;
                (
                    Held::read(d_c.norm() + harmonic_sup(d_a, d_b) + d_l.norm() * reach),
                    None,
                )
            }
        },
        _ => {
            let terms = periodic_envelope_shown(
                (u, v),
                carrier,
                carrier_form,
                surface,
                (t0, t1),
                reach,
                band,
                shown,
            )?;
            (terms.total(), Some(terms))
        }
    };
    // Not folded into `max_residual`: that field is the sampled max,
    // and the two statements stay separate (the certificate's field
    // docs).
    let placement = terms.map_or((T::zero(), T::zero()), |terms| terms.2);
    let sampled = || largest_sampled_miss(pcurve, (t0, t1), carrier, surface, band);
    let envelope = envelope_verdict(envelope, (placement, sampled), band, || {
        terms.map_or(PcurveCheck::Envelope, |terms| terms.named(band))
    })?;

    Ok(PcurveVerdict::closed(
        samples,
        max_residual,
        envelope,
        EnvelopeStatement::MapResidualClosedForm,
    ))
}

/// What [`derive_harmonic`] selected beside the image it built: the
/// class arm and its decided windings. Check 4 states incidence for
/// this structure, so the structure is the derivation's own and is
/// never decided a second time.
#[derive(Clone, Copy, Debug)]
enum Derivation {
    Plane,
    /// A conic turning about the wall's axis. Its winding is never zero:
    /// a conic whose orientation reads Zero is no class of the wall and
    /// takes the general lane.
    CylinderMoving {
        sense: Turning,
        /// What the axial gate read of the carrier's plane
        /// ([`cylinder_rim_axial`]).
        axial: Axial,
    },
    CylinderMeridian,
    /// `anchored`: the nappe was read off the anchor's height, not the
    /// direction's. `nappe` is the side of the apex it lies on.
    ConeRuling {
        anchored: bool,
        nappe: Nappe,
    },
    ConeRim {
        nappe: Nappe,
        beta: i32,
    },
    SphereParallel {
        beta: i32,
    },
    /// `pole`: the azimuth was read off `b`'s radial part, `a`'s having
    /// decided Zero. `far`: the edge lies on the far half of its great
    /// circle from that direction, so the image reads the azimuth off
    /// its negation (the span's midpoint decides the half). `sigma`: the
    /// image's polar rate.
    SphereMeridian {
        pole: bool,
        sigma: i32,
        far: bool,
    },
    TorusParallel {
        beta: i32,
    },
    TorusMeridian {
        sigma: i32,
    },
    /// An ellipse on a cone or a Villarceau circle on a torus: the
    /// image is a [`Pcurve::FocalSection`], which its own lane
    /// certifies, never a harmonic one.
    FocalSection,
}

/// How [`EnvelopeTerms::total`] reads the two channel fidelities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FidelityLegs {
    /// `FidelityU` and `FidelityV` are `arm·sup|Δ|` of one chart
    /// segment's two channels on a chart whose `S_u ⊥ S_v` everywhere
    /// (a cylinder of either kind, the sphere, the spheroid, the torus): the segment's image is no
    /// longer than `√(arm_u²·Δu² + arm_v²·Δv²)`, so they are read as the
    /// two legs of one displacement.
    Orthogonal,
    /// They add: the cone's two legs are not orthogonal (`fidelity`),
    /// and the projected envelope's `FidelityV` carries more than its
    /// channel.
    Summed,
}

impl FidelityLegs {
    /// The legs of the closed-form lane's fidelity on `surface`, by its
    /// kind alone.
    fn of<T: Real>(surface: &Surface<T>) -> Self {
        let legs = match surface {
            Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. } => Self::Orthogonal,
            _ => Self::Summed,
        };
        #[cfg(test)]
        let legs = mutants::fidelity_legs(surface, legs);
        legs
    }
}

/// Check 4's envelope on a periodic chart, one running sum per
/// [`EnvelopeTerm`] and how the two channel fidelities combine; the
/// certified bound is [`EnvelopeTerms::total`]. A closed form's terms are
/// formed at `T` and a net's are computed from its hull's `f64` bounds;
/// each sum records whether one of those went in ([`Held`]). Beside them, the row's placement
/// pair ([`past_half_a_period`]), a measured offset and no bound
/// ([`envelope_verdict`]).
#[derive(Clone, Copy)]
struct EnvelopeTerms<T: Real>([Held<T>; EnvelopeTerm::ALL.len()], FidelityLegs, (T, T));

/// Which name of the placed image a stored row is: the derivation's own,
/// or on a sphere its involution twin `(u + π, π − v)`. The projected
/// lane decides it once, as structure (`ProjectedRead::VSign`), and
/// returns it beside its terms; [`placement_terms`] takes it from there.
/// The focal-section and spiric lanes live on no sphere and name the
/// derivation's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImageName {
    /// The derivation's own name.
    Derived,
    /// The sphere's involution twin of it.
    Twin,
}

impl<T: Decide> EnvelopeTerms<T> {
    fn new() -> Self {
        Self(
            [Held::read(T::zero()); EnvelopeTerm::ALL.len()],
            FidelityLegs::Summed,
            (T::zero(), T::zero()),
        )
    }

    /// Adds a term read at the scalar.
    fn add(&mut self, term: EnvelopeTerm, value: T) {
        self.add_held(term, Held::read(value));
    }

    /// Adds a term formed at the scalar that is a bound: a channel's
    /// displacement metered at the chart's greatest arm over the box.
    fn add_bound(&mut self, term: EnvelopeTerm, value: T) {
        self.add_held(term, Held::bound_read(value));
    }

    /// Adds a term a bound may have gone into.
    fn add_held(&mut self, term: EnvelopeTerm, value: Held<T>) {
        let slot = &mut self.0[term.slot()];
        *slot = *slot + value;
    }

    /// The certified bound: every slot added, except that
    /// [`FidelityLegs::Orthogonal`] reads the two channel fidelities as
    /// the legs of one displacement, `√(FidelityU² + FidelityV²)`.
    fn total(&self) -> Held<T> {
        let (u, v) = (
            EnvelopeTerm::FidelityU.slot(),
            EnvelopeTerm::FidelityV.slot(),
        );
        let legs = self.1 == FidelityLegs::Orthogonal;
        let rest = self
            .0
            .iter()
            .enumerate()
            .filter(|&(slot, _)| !legs || (slot != u && slot != v))
            .fold(Held::read(T::zero()), |sum, (_, &term)| sum + term);
        let total = if legs {
            rest + harmonic_sup_held(self.0[u], self.0[v])
        } else {
            rest
        };
        #[cfg(test)]
        let total = mutants::fidelity(&self.0).unwrap_or(total);
        total
    }

    /// The first term, in [`EnvelopeTerm::ALL`]'s order, that does not
    /// decide Zero on its own — what a refused envelope names. `None`
    /// when every term fits the band alone and only their sum does not.
    fn first_over(&self, band: Band) -> Option<EnvelopeTerm> {
        EnvelopeTerm::ALL.into_iter().find(|&term| {
            !matches!(
                decide(
                    EnvelopeRead::Term,
                    Margin::held(self.0[term.slot()]).upper_bound(),
                    band
                ),
                Ok(Sign::Zero)
            )
        })
    }

    /// The check a refusal of these terms' envelope names.
    fn named(&self, band: Band) -> PcurveCheck {
        self.first_over(band)
            .map_or(PcurveCheck::Envelope, PcurveCheck::EnvelopeTerm)
    }
}

/// How far a channel's offset `d` from the placed image is past half its
/// `period`, `(|d| − p/2)⁺`: zero in a channel with none.
fn past_half_a_period<T: Decide>(d: T, period: Option<Period<T>>) -> T {
    match period {
        Some(p) => (d.abs() - p.half()).max(T::zero()),
        None => T::zero(),
    }
}

/// [`periodic_envelope_shown`] with no incidence read taken.
#[cfg(test)]
fn periodic_envelope<T: Decide>(
    stored: (Channel<T>, Channel<T>),
    carrier: &Curve3<T>,
    carrier_form: Harmonic3<T>,
    surface: &Surface<T>,
    span: (T, T),
    reach: T,
    band: Band,
) -> Result<EnvelopeTerms<T>, PcurveCertifyError> {
    periodic_envelope_shown(
        stored,
        carrier,
        carrier_form,
        surface,
        span,
        reach,
        band,
        None,
    )
}

/// Check 4 on a periodic chart: the carrier's incidence under the
/// structure [`derive_harmonic`] selects for it, plus the stored
/// image's fidelity to the image it derives. An incidence read the
/// certification already took on the stored chart (`shown`) is
/// carried to the re-derivation rather than read again.
///
/// **What the terms leave out at `f64`.** They read the chart's and the
/// carrier's stored axes as the rotations they hold, so an `f64`
/// envelope can stand under the carrier's true distance from the
/// surface by each frame's distance from its rotation times the lever it
/// acts over. The chain holds two frames, the chart's and the
/// carrier's; each column stands within the mint invariant's 4 u of its
/// rotation's (`geom_core::RigidMotion`'s "The mint invariant"), levered
/// by a point's offset from that frame's origin, at most the session
/// box's diagonal `D = 2√3·SESSION_BOX_EXTENT`. So the bound is
/// `2·4·u·D`, about `3.1e-12` m (`√3` more counting a point's three
/// coordinates on three columns). A point read through one stored frame
/// and placed back, its arithmetic's rounding included, measures
/// within 8 u of its lever on the frames found (`geom_core`'s
/// `mint_rows::a_point_read_through_a_stored_frame_and_placed_back_is_within_the_floor`),
/// inside the floor's 32 u, which is an empirical ceiling there. It is
/// rounding of the stored numbers, which
/// the admission floor ([`geom_core::tolerance::ADMISSION_FLOOR`], the
/// one statement about `f64` rounding) has to cover; no term charges it.
/// At `Interval` each frame is the enclosure of its rotation, so each
/// term, evaluated over it, encloses its value on the rotations' charts.
#[allow(clippy::too_many_arguments)]
fn periodic_envelope_shown<T: Decide>(
    stored: (Channel<T>, Channel<T>),
    carrier: &Curve3<T>,
    carrier_form: Harmonic3<T>,
    surface: &Surface<T>,
    span: (T, T),
    reach: T,
    band: Band,
    shown: Option<incidence::Incident>,
) -> Result<EnvelopeTerms<T>, PcurveCertifyError> {
    // The carrier's incidence is the stored chart's read, which the
    // certification took before any check (`shown`), and is not read again.
    let place = Placement::over(span, carrier, surface);
    let place = shown.map_or(place, |read| place.shown(read));
    let (derived, derivation) = derive_harmonic(carrier, surface, place, band)?;
    // The derivation's image is harmonic on every arm but the focal
    // section's (`Derivation::FocalSection`), which images as its own
    // variant.
    let Pcurve::Harmonic { u: du, v: dv } = derived else {
        return Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Harmonic,
            why: "an ellipse on a cone or a Villarceau circle on a torus images as a focal \
                  section, not a harmonic",
        });
    };
    let mut terms = EnvelopeTerms::new();
    incidence(carrier_form, surface, derivation, reach, &mut terms);
    fidelity(stored, (du, dv), surface, span, reach, band, &mut terms)?;
    Ok(terms)
}

/// `surface` with its frame replaced by `frame`, its own data kept
/// ([`limb2_twin`]'s rebuild).
fn chart_in_frame<T: Real>(surface: &Surface<T>, frame: geom::Frame<T>) -> Surface<T> {
    match *surface {
        Surface::Plane { .. } => Surface::Plane { frame },
        Surface::Cylinder { radius, .. } => Surface::Cylinder { frame, radius },
        Surface::EllipticCylinder { section, .. } => Surface::EllipticCylinder { frame, section },
        Surface::Cone(cone) => Surface::Cone(cone.placed(frame)),
        Surface::Sphere { radius, .. } => Surface::Sphere { frame, radius },
        Surface::Spheroid { radii, .. } => Surface::Spheroid { frame, radii },
        Surface::Torus { ring, .. } => Surface::Torus { frame, ring },
        Surface::Spindle { sheet, .. } => Surface::Spindle { frame, sheet },
        Surface::Nurbs(_) | Surface::Approx(_) => {
            unreachable!("a spline chart has no frame to replace")
        }
    }
}

/// **Limb 2's twin**: the chart about its own stored axis, with its
/// reference direction taken from that axis alone. Limb 2 reads only the chart's
/// canonical form, which on a plane is the height along the normal and on
/// a surface of revolution a function of the height and the distance from
/// the axis, so the reference direction it is framed by enters no
/// reading but the frame's own rounding. Taken from the surface's
/// parameterisation reference, that direction would carry the
/// reference's construction spread at an enclosure scalar into every
/// control of the framed net; taken from the axis, it is exact wherever
/// the axis is. The reference is the coordinate axis least along the
/// surface's, read on the axis's value channel (a selection of a basis,
/// no decision), its part normal to the axis formed in the scalar.
///
/// An elliptic cylinder's form reads its section's directions, so its
/// twin keeps them.
// sole-bounds: selection — limb 2's twin frame takes its reference direction as the coordinate axis
// least along the surface's axis, compared on the axis's bracket midpoints: a selection of a basis,
// no decision, and the frame it builds reads only the chart's canonical form, so which axis is
// chosen moves the frame's rounding, never what the chart is
pub(crate) fn limb2_twin<T: geom_core::Bounds>(surface: &Surface<T>) -> Surface<T> {
    if let Surface::EllipticCylinder { .. } = surface {
        return surface.clone();
    }
    let Some(stated) = surface.frame() else {
        unreachable!("limb2_twin: a spline chart has no frame")
    };
    let (origin, axis) = (stated.origin(), stated.axis());
    let size = |x: T| x.middle().unwrap_or(f64::NAN).abs();
    let (ax, ay, az) = (size(axis.x), size(axis.y), size(axis.z));
    let (zero, one) = (T::zero(), T::one());
    let basis = if ax <= ay && ax <= az {
        Vec3::new(one, zero, zero)
    } else if ay <= az {
        Vec3::new(zero, one, zero)
    } else {
        Vec3::new(zero, zero, one)
    };
    let u_ref = basis - axis * axis.dot(basis);
    // Class A, nothing decided: the stored axis is held as it is, and the
    // basis axis least along it has a part square to it of at least
    // `√(2/3)`, squared about the axis.
    let axis = stated.axis_unit();
    debug_assert!(
        geom_core::RigidMotion::square_to_rounding(axis, u_ref),
        "limb 2's reference is square to its axis"
    );
    chart_in_frame(
        surface,
        geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            origin, axis, u_ref,
        )),
    )
}

/// The unit generator `cos α·e + sin α·q̂` of a cone of half-angle
/// `α` about `e`, at the azimuth of the radial `q`: the chart's
/// `S(u, v) = apex + v·ĝ` along the ruling at `rad(u) = q̂`.
fn ruling_generator<T: Real>(axis: Vec3<T>, slope: geom::ConeSlope<T>, q: Vec3<T>) -> Vec3<T> {
    let (s_ha, c_ha) = slope.sin_cos();
    axis * c_ha + q * (s_ha / q.norm())
}

/// **The ruling a line is read against** ([`ruling_miss`]).
#[derive(Clone, Copy, Debug)]
pub enum Ruling<T: Real> {
    /// A cylinder's ruling through the line's origin, along the unit axis.
    Axis(Vec3<T>),
    /// A cone's generator.
    Generator {
        /// A point that the generator runs through: its foot on the circle
        /// the cone is held at ([`geom::Cone::ruling_base`]).
        through: Point3<T>,
        /// The generator's unit direction.
        g: Vec3<T>,
    },
}

/// **Whether a line is a ruling of its chart**, the one reading the mint's
/// class arms, props' boundary parse and the boolean share: the line's
/// greatest distance from `ruling` over the edge's span `[t0, t1]`, in
/// metres. A distance from a line is convex along a line, so the greatest
/// is at an end of the span and the reading is exact. The line's
/// direction is a `UnitVec3`, so its parameter is metres along it.
///
/// The ruling is anchored where the closed form that a Zero reading
/// selects places its image: on a cylinder, the ruling through the line's
/// `origin` (the meridian form's azimuth), whose distance at `t` is
/// `|t|·‖dir × axis‖`, so the reading is `‖dir × axis‖` metered over the
/// span's reach from the origin; on a cone, the generator the arm names,
/// whose distance is the closed form's whole miss. The meridian form
/// images the cylinder's ruling at the chart's radius, so its arm adds
/// the origin's radial gap to read that form's miss. The metered rate is exact, so the
/// product is the distance itself and is decided on either side. A
/// caller that images nothing, and so asks only whether the edge lies
/// along a ruling, passes the line anchored at the span's start (props).
pub fn ruling_miss<T: Real>(
    &geom::Line { origin, dir }: &geom::Line<T>,
    (t0, t1): (T, T),
    ruling: Ruling<T>,
) -> Margin<T> {
    #[cfg(test)]
    let (t0, t1) = if mutants::ruling_per_parameter() {
        (T::zero(), T::one())
    } else {
        (t0, t1)
    };
    match ruling {
        Ruling::Axis(axis) => {
            let reach = t0.abs().max(t1.abs());
            #[cfg(test)]
            let reach = if mutants::ruling_unplaced() {
                (t1 - t0).abs()
            } else {
                reach
            };
            Margin::metered(reach, InfSpeed::new(dir.get().cross(axis).norm()))
        }
        Ruling::Generator { through, g } => {
            let off = |t: T| (origin + dir.get() * t - through).cross(g).norm();
            #[cfg(test)]
            if mutants::ruling_unplaced() {
                return Margin::of(off(T::zero()) + dir.get().cross(g).norm() * (t1 - t0).abs());
            }
            Margin::of(off(t0).max(off(t1)))
        }
    }
}

/// A rim's slant: the projection `h·cos α + (n·ρ − r)·sin α` of a point
/// at height `h` over the held point and radius `ρ` on the generator
/// through it, `n` the nappe and `r` the held radius. On the cone it is
/// the point's `v`; off it, the image misses the rim by its distance from
/// the cone.
fn rim_slant<T: Real>(cone: &geom::Cone<T>, h: T, rho: T, nappe: Nappe) -> T {
    let (s_ha, c_ha) = cone.slope().sin_cos();
    h * c_ha + (rho * nappe.value() - cone.radius()) * s_ha
}

/// `|p − ‖q‖|`, spelled `|p² − q·q| / (p + ‖q‖)` so the numerator is a
/// polynomial in the carrier's and the chart's data and `√(p²) = p` is
/// never asked of the arithmetic: [`geom_core::radius_gap`]'s identity
/// for a length `p` that is no stored radius and whose square the
/// caller holds in its own spelling `p_sq` (a root's radicand, a
/// magnitude's signed square, a product). `p ≥ 0`; a chart's own radius
/// is read through [`wall_gap`].
fn norm_gap<T: Real>(p: T, p_sq: T, q: Vec3<T>) -> T {
    (p_sq - q.dot(q)).abs() / (p + q.norm())
}

/// **A point's distance from a chart of radius `radius`**, `w` its offset
/// from the chart's centre or axis: `|‖w‖ − radius|` through
/// [`geom_core::Vec3::radius_gap`], so a point built at
/// `centre + radius·x`, `x` a unit direction, reads the zero form. The
/// radius is positive wherever the surface is at rest (check 1's
/// `radius > 0`); the `abs` is of the whole quotient so that a radius
/// `−R` that reaches here all the same reads `‖w‖ + R`, never on.
fn wall_gap<T: Real>(radius: T, w: Vec3<T>) -> T {
    #[cfg(test)]
    if mutants::distance_raw_norm() {
        return (w.norm() - radius).abs();
    }
    w.radius_gap(radius).abs()
}

/// **A cylinder ruling's direction in the chart's angular frame**
/// (`cv`, `u_ref`): its radial offset `w_r` over the chart's radius. A
/// ruling built at `origin + radius·x` reads `x`'s own components, with
/// no sign asked of the radius; wherever the radius is positive it is
/// `w_r`'s angle.
fn ruling_direction<T: Real>(w_r: Vec3<T>, radius: T, cv: Vec3<T>, u_ref: Vec3<T>) -> Azimuth<T> {
    #[cfg(test)]
    if mutants::ruling_azimuth_unscaled() {
        return Azimuth::of(w_r.dot(cv), w_r.dot(u_ref));
    }
    Azimuth::of(w_r.dot(cv) / radius, w_r.dot(u_ref) / radius)
}

/// `p/‖q‖ − 1`, the factor that stretches `q` to length `p` (`q·(1 + k)`
/// has norm `p`), its numerator [`norm_gap`]'s polynomial. `p ≥ 0`,
/// `q ≠ 0`.
fn stretch<T: Real>(p: T, p_sq: T, q: Vec3<T>) -> T {
    let n = q.norm();
    (p_sq - q.dot(q)) / ((p + n) * n)
}

/// `sup_t ‖c + a·cos t + b·sin t‖`, bounded with no orthogonality
/// assumed: `‖c + H(t)‖² = ‖c‖² + ‖H(t)‖² + 2·c·H(t)`, and `c·H(t)` is
/// the scalar pair `(c·a, c·b)`, so the sup is at most `√(‖c‖² + σ(a,
/// b)² + 2·σ(c·a, c·b))`. That is `√(‖c‖² + σ²)` where `c ⊥ a, b` and
/// never over `‖c‖ + σ`, its value at the worst alignment.
fn constant_and_pair<T: Real>(c: Vec3<T>, a: Vec3<T>, b: Vec3<T>) -> T {
    let two = T::one() + T::one();
    let cross = harmonic_sup_scalar(c.dot(a), c.dot(b));
    (c.norm_squared() + harmonic_sup(a, b).powi(2) + two * cross).sqrt()
}

/// **A sphere's or a spheroid's parallel's radius as its image reads
/// it**: `R·cos v`, `R` the equatorial radius, with `v = asin(x)` and `x`
/// the height over the polar radius ([`PoledChart::sine`]), the quotient the derivation takes,
/// spelled `R·√((1 − x)(1 + x))`, with its square.
///
/// Near the pole `asin` is conditioned by `R/ρ`: an ulp of `x` moves the
/// image's parallel by `ε·R²/ρ`, so `√(R² − h²)`, read off the carrier's
/// own height, can miss the radius the image actually turns at by more
/// than the band (the pinned envelope sweep's trial 2273: `1.05e-8`
/// against the image's `1.35e-8`). The image's radius is read here off
/// the same `x`, where `1 − x` is exact for `x` near 1, so it carries
/// only the round trip through `asin`, `cos` and `sin`: a few ulps of `R`,
/// which the caller charges beside it (`rounding_charge(R + |h|)`, eight
/// ulps), together with the image's height `R·sin v` off `h`.
fn polar_read_radius<T: Real>(radius: T, x: T) -> (T, T) {
    let rho_sq = radius.powi(2) * ((T::one() - x) * (T::one() + x));
    (rho_sq.sqrt(), rho_sq)
}

/// **A chart that closes over its poles, read as a sphere of its
/// equatorial radius**: a sphere is one, and a spheroid is one once its
/// heights are squashed by `a/c`. The squash keeps every azimuth and every
/// latitude, so the two kinds share their classes and their images'
/// angles, and a height is read back at its own length.
#[derive(Clone, Copy)]
struct PoledChart<T: Real> {
    frame: geom::Frame<T>,
    equatorial: T,
    polar: T,
    /// `None` on a sphere, whose heights are read as they are.
    squash: Option<T>,
}

impl<T: Real> PoledChart<T> {
    fn of(surface: &Surface<T>) -> Self {
        match *surface {
            Surface::Sphere { frame, radius } => Self {
                frame,
                equatorial: radius.get(),
                polar: radius.get(),
                squash: None,
            },
            Surface::Spheroid { frame, radii } => Self {
                frame,
                equatorial: radii.equatorial_radius(),
                polar: radii.polar_radius(),
                squash: Some(radii.equatorial_radius() / radii.polar_radius()),
            },
            _ => unreachable!("PoledChart: only a sphere and a spheroid close over their poles"),
        }
    }

    /// The sine of the latitude at height `h`.
    fn sine(self, h: T) -> T {
        h / self.polar
    }

    /// A height on the sphere the chart is read as.
    fn squashed(self, h: T) -> T {
        self.squash.map_or(h, |ratio| h * ratio)
    }

    /// That sphere's height, on the chart.
    fn stretched(self, h: T) -> T {
        self.squash.map_or(h, |ratio| h / ratio)
    }

    /// An offset from the centre, its height squashed.
    fn squashed_point(self, v: Vec3<T>) -> Vec3<T> {
        self.squash.map_or(v, |ratio| {
            let axis = self.frame.axis();
            v + axis * (v.dot(axis) * (ratio - T::one()))
        })
    }
}

/// A rim's or a parallel's **class circle** against the carrier's
/// `(a, b)`: the image turns `ρ·â_r` at the decided winding, so its
/// `cos t` and `sin t` coefficients are `a_r·(1 + k)` and
/// `β·e×a_r·(1 + k)` with `k` the [`stretch`] to `ρ`, and the pair's
/// difference from the carrier's is read whole — radius, winding and
/// the plane's tilt at one exact sup. Each coefficient's difference is
/// spelled as the radius defect `q·k` plus the unstretched defect `q −
/// (the carrier's)`, so neither repeats the carrier's coefficient and a
/// bracketed scalar pays each part's own width. `axial` is false where
/// the chart's axial channel is the carrier's own and cancels (the
/// cylinder, whose `(a, b)` arrive radial). `lift`, where the image
/// stands off the carrier's plane by a constant `axis·lift`, is read
/// with the pair at [`constant_and_pair`]'s sup: the two are legs of one
/// displacement where the pair is radial. A winding decided Zero reads
/// the image's constant radial at its full length and the carrier's
/// pair as drift, the lift beside them.
fn class_circle<T: Decide>(
    terms: &mut EnvelopeTerms<T>,
    beta: i32,
    (rho, rho_sq): (T, T),
    (a, b): (Vec3<T>, Vec3<T>),
    axis: Vec3<T>,
    axial: bool,
    lift: Option<T>,
) {
    let (a_r, b_r, aa, bb) = if axial {
        let (aa, bb) = (a.dot(axis), b.dot(axis));
        (a - axis * aa, b - axis * bb, aa, bb)
    } else {
        (a, b, T::zero(), T::zero())
    };
    match beta {
        0 => {
            terms.add(EnvelopeTerm::Radius, rho + lift.map_or(T::zero(), T::abs));
            let drift = harmonic_sup(a, b);
            #[cfg(test)]
            let drift = mutants::zero_winding(a_r, b_r, (aa, bb)).unwrap_or(drift);
            terms.add(EnvelopeTerm::Drift, drift);
        }
        _ => {
            let k = stretch(rho, rho_sq, a_r);
            let turn = axis.cross(a_r) * angle_rate::<T>(beta);
            let (cos_part, sin_part) = (a_r * k - axis * aa, turn * k + (turn - b_r) - axis * bb);
            let pair = harmonic_sup(cos_part, sin_part);
            #[cfg(test)]
            let pair =
                mutants::class_circle((rho, rho_sq), a_r, b_r, turn, (aa, bb)).unwrap_or(pair);
            let pair = match lift {
                Some(lift) => {
                    let c = axis * lift;
                    let two = T::one() + T::one();
                    let cross = harmonic_sup_scalar(c.dot(cos_part), c.dot(sin_part));
                    (c.norm_squared() + pair.powi(2) + two * cross).sqrt()
                }
                None => pair,
            };
            terms.add(EnvelopeTerm::Radius, pair);
        }
    }
}

/// A sphere meridian's azimuth direction `d̂`: the direction of `â_r`, or
/// of `b̂_r` at a pole start, read as that radial part's length along
/// `m = e × n`, the one horizontal direction in the carrier's plane
/// (normal `n = a × b`, chart axis `e`). The class holds a centred great
/// circle whose plane contains the axis, so `a` and `b`, and their radial
/// parts, lie in that plane. A radial part is a cancellation
/// (`v − e·(v·e)`) whose error is an ulp of the radius, so where it is
/// short (a start near the pole) its own direction is off by that ulp
/// over its length, across the plane and toward the axis; `m` is read off
/// the long `e` and `n`, and the short part sets only a length along it.
/// The derivation reads its azimuth off `d̂`, and [`incidence()`] models the
/// image with it, so the two read the one direction.
fn sphere_meridian_direction<T: Real>(form: &Harmonic3<T>, axis: Vec3<T>, pole: bool) -> Vec3<T> {
    let part = if pole { form.b } else { form.a };
    let radial = part - axis * part.dot(axis);
    #[cfg(test)]
    if mutants::sphere_meridian_unprojected() {
        return radial.normalize();
    }
    let m = axis.cross(form.a.cross(form.b));
    (m * (m.dot(radial) / m.norm_squared())).normalize()
}

/// Check 4's **incidence** terms: a bound on `sup |S(P_d(t)) − C(t)|`
/// for the image `P_d` that [`derive_harmonic`] builds from `form`
/// under `derivation`, in the carrier's own coefficients and the
/// chart's data alone — no image angle enters it. The lemma per arm
/// is on [`EnvelopeStatement::MapResidualClosedForm`].
fn incidence<T: Decide>(
    form: Harmonic3<T>,
    surface: &Surface<T>,
    derivation: Derivation,
    reach: T,
    terms: &mut EnvelopeTerms<T>,
) {
    use EnvelopeTerm::{Centre, Drift, Line, Radius};
    if let Some(wall) = RoundWall::of(surface) {
        return cylinder_incidence(mapped_form(&wall, form), &wall, derivation, reach, terms);
    }
    let Harmonic3 { c, a, b, l } = form;
    match (surface, derivation) {
        (&Surface::Cone(cone), Derivation::ConeRuling { .. } | Derivation::ConeRim { .. }) => {
            let (axis, held) = (cone.axis(), cone.radius());
            let (s_ha, c_ha) = cone.slope().sin_cos();
            let radial = |v: Vec3<T>| v - axis * v.dot(axis);
            let w = c - cone.held_point();
            let (h, w_r) = (w.dot(axis), radial(w));
            match derivation {
                Derivation::ConeRuling { anchored, nappe } => {
                    // The image is `B + ((w − r·q̂ + l·t)·ĝ)·ĝ`, `B` the
                    // generator's foot on the held circle and `r` its
                    // radius, so its miss is the anchor's and the
                    // direction's parts off the generator, each read in
                    // the frame `(ĝ, N̂, e × q̂)` with `N̂ = cos α·q̂ −
                    // sin α·e`: a datum `h·e + p·q̂ + m·(e × q̂)` is
                    // `√((p·cos α − h·sin α)² + m²)` off it, its parts
                    // radial-sized rather than its whole length, and the
                    // anchor's `p` is read less `r`. The reference datum
                    // has `m = 0` and `p = n·‖q‖`, so its own is the
                    // polynomial gap `|n·(h·sin α + r·cos α) − ‖q‖·cos α|`,
                    // `n·(h·sin α + r·cos α)` positive on its nappe.
                    let datum = |x: Vec3<T>| (x.dot(axis), radial(x));
                    let (anchor, direction) = (datum(w), datum(l));
                    let zero = T::zero();
                    let ((h_ref, r_ref), foot, other, other_foot) = if anchored {
                        (anchor, held, direction, zero)
                    } else {
                        (direction, zero, anchor, held)
                    };
                    let rise = (h_ref * s_ha + foot * c_ha) * nappe.value();
                    let own = norm_gap(rise, rise.powi(2), r_ref * c_ha);
                    let q = r_ref * nappe.value();
                    let q_len = q.norm();
                    let (h_o, r_o) = other;
                    let off = harmonic_sup_scalar(
                        (r_o.dot(q) / q_len - other_foot) * c_ha - h_o * s_ha,
                        r_o.cross(q).norm() / q_len,
                    );
                    let (w_off, l_off) = if anchored { (own, off) } else { (off, own) };
                    terms.add(Radius, w_off);
                    terms.add(Line, l_off * reach);
                }
                Derivation::ConeRim { nappe, beta } => {
                    let r = radial(a).norm();
                    let v0 = rim_slant(&cone, h, r, nappe);
                    let rho = cone.radius_along(v0) * nappe.value();
                    // The image's height `v0·cos α` less the carrier's,
                    // `sin α·((n·r − r₀)·cos α − h·sin α)`, `r₀` the held
                    // radius, with no `h`-sized
                    // difference; it stands along the axis, normal to
                    // the radial pair.
                    let lift = s_ha * ((r * nappe.value() - held) * c_ha - h * s_ha);
                    terms.add(Centre, w_r.norm());
                    terms.add(Line, l.norm() * reach);
                    class_circle(
                        terms,
                        beta,
                        (rho, rho.powi(2)),
                        (a, b),
                        axis,
                        true,
                        Some(lift),
                    );
                }
                _ => unreachable!("incidence: the cone arm matched its own derivations"),
            }
        }
        (
            Surface::Sphere { .. } | Surface::Spheroid { .. },
            Derivation::SphereParallel { .. } | Derivation::SphereMeridian { .. },
        ) => {
            let poled = PoledChart::of(surface);
            let radius = poled.equatorial;
            let (center, axis) = (poled.frame.origin(), poled.frame.axis());
            let radial = |v: Vec3<T>| v - axis * v.dot(axis);
            let w = c - center;
            let (h, w_r) = (w.dot(axis), radial(w));
            let a_r = radial(a);
            let aa = a.dot(axis);
            terms.add(Line, l.norm() * reach);
            match derivation {
                Derivation::SphereParallel { beta } => {
                    let (rho, rho_sq) = polar_read_radius(radius, poled.sine(h));
                    terms.add(Centre, w_r.norm());
                    class_circle(terms, beta, (rho, rho_sq), (a, b), axis, true, None);
                    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                    terms.add(Radius, geom_core::rounding_charge(radius + h.abs()));
                }
                Derivation::SphereMeridian { pole, sigma, far } => {
                    // The image turns `(1 + k)·(a′·cos t + σ·b′·sin t)` with
                    // `a′ = ‖a_r‖·d̂ + (a·e)·e` and `b′ = ‖a_r‖·e − (a·e)·d̂`
                    // (`‖a′‖ = ‖b′‖ = ‖a‖`; on a spheroid each height
                    // is squashed or stretched by its radii's ratio, [`PoledChart`]), `d̂` the azimuth direction the
                    // derivation read ([`sphere_meridian_direction`]): `â_r`
                    // in the carrier's plane, where `a′` is `a` up to that
                    // plane's part of `a_r`, or `b̂_r` at a pole start. A pole start with `b_r` zero too
                    // is no circle; its `b̂_r` is NaN or an entire enclosure,
                    // which refuses at the envelope's decision.
                    // On the far half the derivation read `d̂` negated, and
                    // `‖a_r‖` with it: the same `a′`, `b′`.
                    let flip = if far { T::zero() - T::one() } else { T::one() };
                    let s_r = a_r.norm() * flip;
                    let d = sphere_meridian_direction(&form, axis, pole) * flip;
                    let jb = (axis * poled.stretched(s_r) - d * poled.squashed(aa))
                        * angle_rate::<T>(sigma);
                    let k = stretch(radius, radius.powi(2), poled.squashed_point(a));
                    terms.add(Centre, w.norm());
                    let ja = d * s_r + axis * aa;
                    let cos_part = ja * k + (ja - a);
                    #[cfg(test)]
                    let cos_part = if pole {
                        mutants::pole_start_under(a, k).unwrap_or(cos_part)
                    } else {
                        cos_part
                    };
                    let pair = harmonic_sup(cos_part, jb * k + (jb - b));
                    #[cfg(test)]
                    // The derivation's own σ, before the far half reversed
                    // it: reversed back through `Channel::mapped`, the one
                    // place a reflection touches a stored count.
                    let read = if far {
                        Channel::<T>::Angle {
                            phase: T::zero(),
                            winding: sigma,
                        }
                        .mapped(AxisMap::reflect())
                        .and_then(Channel::winding)
                        // A table winding always has a negation.
                        .unwrap_or(sigma)
                    } else {
                        sigma
                    };
                    #[cfg(test)]
                    let pair = mutants::sphere_meridian(
                        pole,
                        radius,
                        (a, b),
                        (a_r, radial(b)),
                        (aa, b.dot(axis)),
                        read,
                        jb,
                    )
                    .unwrap_or(pair);
                    terms.add(Radius, pair);
                }
                _ => unreachable!("incidence: the sphere arm matched its own derivations"),
            }
        }
        (
            &Surface::Torus { frame, .. } | &Surface::Spindle { frame, .. },
            Derivation::TorusParallel { .. } | Derivation::TorusMeridian { .. },
        ) => {
            let (major_radius, minor_radius) = surface.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let radial = |v: Vec3<T>| v - axis * v.dot(axis);
            let w = c - center;
            let (h, w_r) = (w.dot(axis), radial(w));
            let a_r = radial(a);
            let aa = a.dot(axis);
            let minor_sq = minor_radius.powi(2);
            terms.add(Line, l.norm() * reach);
            match derivation {
                Derivation::TorusParallel { beta } => {
                    let rho = a_r.norm();
                    let core = rho - major_radius;
                    let m_sq = h.powi(2) + core.powi(2);
                    let m = m_sq.sqrt();
                    let tube = (minor_sq - m_sq).abs() / (minor_radius + m);
                    let (b_r, bb) = (radial(b), b.dot(axis));
                    match beta {
                        0 => {
                            terms.add(Centre, w_r.norm());
                            terms.add(Radius, tube + major_radius + minor_radius);
                            let drift = harmonic_sup(a, b);
                            #[cfg(test)]
                            let drift = mutants::zero_winding(a_r, b_r, (aa, bb)).unwrap_or(drift);
                            terms.add(Drift, drift);
                        }
                        _ => {
                            // `κ = r/m − 1`: the image's radius is `ρ + core·κ`
                            // and its height `h·(1 + κ)`, so its constant
                            // stands `−w_r + e·h·κ` off the carrier's, one
                            // vector read with the pair (`constant_and_pair`).
                            // A carrier on the tube's core (`m = 0`) has no
                            // image; `κ` is then NaN or an entire enclosure,
                            // which refuses at the envelope's decision.
                            let kappa = (minor_sq - m_sq) / ((minor_radius + m) * m);
                            let k = core * kappa / rho;
                            let turn = axis.cross(a_r) * angle_rate::<T>(beta);
                            let (constant, cos_part, sin_part) = (
                                axis * (h * kappa) - w_r,
                                a_r * k - axis * aa,
                                turn * k + (turn - b_r) - axis * bb,
                            );
                            let whole = constant_and_pair(constant, cos_part, sin_part);
                            #[cfg(test)]
                            let whole = mutants::torus_parallel(w_r, tube, b_r, turn, (aa, bb))
                                .or_else(|| {
                                    mutants::torus_parallel_constant(constant, cos_part, sin_part)
                                })
                                .unwrap_or(whole);
                            terms.add(Radius, whole);
                        }
                    }
                }
                Derivation::TorusMeridian { sigma } => {
                    let wr_sq = w_r.dot(w_r);
                    let aw = a.dot(w_r);
                    let n_sq = aw.powi(2) / wr_sq + aa.powi(2);
                    // `|R|·ŵ_r − w`: its radial and axial parts, one
                    // vector (a lemon's centre sits `|R|` across the axis).
                    let spine = norm_gap(major_radius.abs(), major_radius.powi(2), w_r);
                    let centre = harmonic_sup_scalar(spine, h);
                    #[cfg(test)]
                    let centre = mutants::torus_meridian_centre(spine, h).unwrap_or(centre);
                    terms.add(Centre, centre);
                    // `a*` and `b*`, the image's `cos t` and `sin t`
                    // coefficients up to the factor `r/n = 1 + k`. An `a`
                    // with no part in the meridian plane (`n = 0`) has no
                    // image; `k` is then NaN or an entire enclosure, which
                    // refuses at the envelope's decision.
                    let n = n_sq.sqrt();
                    let k = (minor_sq - n_sq) / ((minor_radius + n) * n);
                    let a_star = w_r * (aw / wr_sq) + axis * aa;
                    // `b*` turns `a*` in the meridian's half-plane, the
                    // centre's or, on a lemon, the opposite one: `σ = sgn R`,
                    // decided at rest on both kinds (`geom::meridian_side`).
                    let sign = geom::meridian_side(major_radius);
                    let (aw_side, side) = (aw * sign, w_r * sign);
                    let b_star =
                        (axis * aw_side - side * aa) / wr_sq.sqrt() * angle_rate::<T>(sigma);
                    let pair = harmonic_sup(a_star * k + (a_star - a), b_star * k + (b_star - b));
                    #[cfg(test)]
                    let pair = mutants::torus_meridian(
                        (minor_radius, minor_sq),
                        (n, n_sq),
                        a_r - w_r * (aw / wr_sq),
                        b_star - b,
                    )
                    .unwrap_or(pair);
                    terms.add(Radius, pair);
                }
                _ => unreachable!("incidence: the torus arm matched its own derivations"),
            }
        }
        _ => unreachable!(
            "incidence: derive_harmonic answers a {} chart with that chart's own derivations, \
             and the plane's envelope is not incidence",
            surface.kind().name()
        ),
    }
}

/// **The principal windows** a periodic chart's angles are placed in
/// ([`Window`]): an azimuth or a torus's tube angle in `(−1, τ − 1]`
/// ([`ANGLE_WINDOW_START`], whose doc has the census that chose it),
/// about the centre `π − 1`; a sphere's latitude in `(1 − π, 1 + π]`
/// ([`LATITUDE_WINDOW_START`]), about `1`, which holds every latitude
/// the chart's points have, so each of those is named as itself. A
/// row's angle at its span's midpoint is taken into its window by
/// deciding the turns off it through a [`Period`]'s marks
/// ([`Placement::turns`]). A net's channels keep their knot domain, read at
/// the midpoint too (`crate::chart_cover`).
pub use geom_core::period::Period;
pub use geom_core::period::{BranchMiss, WalkStop};

/// Check 4's **placement** terms on the lanes whose envelope is a 3-D
/// statement — the focal-section, spiric and projected ones. Their
/// envelopes compare `S(P(t))` with `C(t)` in space, and `S` is periodic
/// in each angular channel, so a row stored a whole period off its placed
/// image (a lifted copy, no row: C4) meets the carrier exactly and those
/// envelopes cannot see it. So the stored row is compared in the chart
/// with the image the mint places over the same span
/// ([`chart_pcurve_over_ends`], off the stored row's own pole end where it
/// reads one; `Placement::over`): the two chart points at
/// `t₀`, each **angle** channel's offset read past half its own period
/// ([`Surface::angle_periods`]), `(|Δ| − p/2)⁺`, metered at the chart's sup
/// stretch, as `(FidelityU, FidelityV)` in metres. Below half a period a
/// stored row's drift moves its point in space, which the lane's own
/// envelope already reads, so this term reads none of it and no drift is
/// counted twice. At a whole period or more the point does not move, the
/// lane's envelope reads nothing, and this term reads at least half the
/// period times the channel's arm. No whole-period integer is read: the
/// term is a continuous function of the offset. A **free** channel (a
/// length: a cylinder's or cone's `v`) has no period and no lifted copy;
/// every offset in it moves the point, which the lane's envelope reads,
/// so it carries no placement term.
///
/// A term is the offset of one pair of points and no bound on one, metered
/// at the arm: past the band it shows the row is a lifted copy
/// ([`envelope_verdict`]). An envelope that adds it is a bound still.
///
/// On a sphere a point has two names, `P_d` and its involution twin
/// `(u + π, π − v)`, half a period apart in `u`; the row is read against
/// the `name` its lane decided as structure (the projected lane's
/// `ProjectedRead::VSign`: the twin negates the second channel's
/// sign), never the nearer by offset, which would let a copy a whole
/// period off read as the twin half a period away. On a
/// plane no channel is an angle and there is no lifted copy to read:
/// both terms are zero, and nothing is derived.
fn placement_terms<T: Decide>(
    stored: &Pcurve<T>,
    name: ImageName,
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<(T, T), PcurveCertifyError> {
    let Some((period_u, period_v)) = surface.angle_periods() else {
        return Err(PcurveCertifyError::UnsupportedChart {
            chart: surface.kind(),
        });
    };
    if period_u.is_none() && period_v.is_none() {
        return Ok((T::zero(), T::zero()));
    }
    let (arm_u, arm_v) = chart_sup_arms_at(surface, &stored.chart_box(t0, t1));
    let derived = stored.placed_again(carrier, (t0, t1), surface, band)?;
    let at = stored.eval(t0);
    let offsets = |image: &Pcurve<T>| {
        let p = image.eval(t0);
        (
            past_half_a_period(at.x - p.x, period_u),
            past_half_a_period(at.y - p.y, period_v),
        )
    };
    // The row is read against the name its lane decided it is; only the
    // projected lane on a sphere names a twin (`ProjectedRead::VSign`).
    let named = match name {
        ImageName::Derived => derived,
        ImageName::Twin => {
            let Ok(twin) = derived.map_affine(ChartMap::sphere_involution()) else {
                unreachable!(
                    "only a projected image is named a twin, and its deck map takes every chart map"
                )
            };
            twin
        }
    };
    let (du, dv) = offsets(&named);
    Ok((arm_u.to_meters(du), arm_v.to_meters(dv)))
}

/// **What a row reads of a [`Held`] number**: the ends it certifies
/// ([`Held::ends`]), NaN where it certifies nothing.
#[cfg(test)]
pub(crate) trait HeldEnds: Copy {
    /// Its lower end.
    fn lo(self) -> f64;
    /// Its upper end.
    fn hi(self) -> f64;
}

#[cfg(test)]
impl<T: CertifiedEnclosure> HeldEnds for Held<T> {
    fn lo(self) -> f64 {
        self.ends().map_or(f64::NAN, geom_core::Ends::lo)
    }

    fn hi(self) -> f64 {
        self.ends().map_or(f64::NAN, geom_core::Ends::hi)
    }
}

/// **Check 4's verdict**, the one spelling every lane decides its
/// envelope through (`EnvelopeRead::Envelope`). An envelope bounds the miss
/// from above, so it certifies at `Zero` and shows no miss past it. What
/// shows one is a point of the pair, measured only where the envelope has
/// not answered ([`geom_core::k_stats::decide_measured`]): the row's
/// `placement`, the offset of one pair of chart points
/// ([`placement_terms`], [`crate::chart_cover::off_placement`]), and
/// `sampled`, the largest of its residuals in space. With neither past the
/// band, the row is undecided between the two.
///
/// A refusal is told at the placement's channel where that shows the miss,
/// and else at the check that `named` names: the envelope term over the band
/// alone where the lane keeps its terms apart (the harmonic and projected
/// lanes, [`EnvelopeTerms::named`]), its placement term where the lane's own
/// statement is one 3-D number (the focal-section and spiric lanes,
/// [`placement_named`]), and the whole [`PcurveCheck::Envelope`] where it is
/// one hull bound ([`hull_verdict`]).
fn envelope_verdict<T: Decide>(
    envelope: Held<T>,
    (placement, sampled): ((T, T), impl FnOnce() -> T),
    band: Band,
    named: impl FnOnce() -> PcurveCheck,
) -> Result<PassedEnvelope<T>, PcurveCertifyError> {
    let measured = || placement.0.max(placement.1).max(sampled());
    match PassedEnvelope::at(EnvelopeRead::Envelope, envelope, measured, band) {
        Ok(Ok(passed)) => Ok(passed),
        Ok(Err(_)) => Err(PcurveCertifyError::ResidualExceeded {
            check: general(naming(|| {
                over_a_channel(placement, band, |read| read == Some(Sign::Positive))
                    .unwrap_or_else(named)
            })),
            sample: 0,
        }),
        Err(cause) => Err(PcurveCertifyError::Escalated {
            check: general(naming(named)),
            sample: 0,
            cause: cause.erased(),
        }),
    }
}

/// [`incidence()`] on a cylinder of either kind, read of the carrier's
/// harmonic form on the round `wall`, and each miss of it on the stored one
/// ([`RoundWall::own_radial`]).
fn cylinder_incidence<T: Decide>(
    Harmonic3 { c, a, b, l }: Harmonic3<T>,
    wall: &RoundWall<T>,
    derivation: Derivation,
    reach: T,
    terms: &mut EnvelopeTerms<T>,
) {
    use EnvelopeTerm::{Centre, Drift, Line, Radius};
    let (origin, axis, radius) = (wall.frame.origin(), wall.frame.axis(), wall.radius);
    let radial = |v: Vec3<T>| v - axis * v.dot(axis);
    let own = |v: Vec3<T>| wall.own_radial(v);
    let (w_r, a_r, b_r) = (radial(c - origin), radial(a), radial(b));
    match derivation {
        Derivation::CylinderMoving { sense, axial } => {
            terms.add(Centre, own(w_r).norm());
            if axial == Axial::Dropped {
                terms.add(Drift, harmonic_sup_scalar(a.dot(axis), b.dot(axis)));
            }
            let (beta, rho) = (sense.winding(), (radius, radius.powi(2)));
            if wall.stretch.is_none() {
                class_circle(terms, beta, rho, (a_r, b_r), axis, false, None);
            } else {
                terms.add(Radius, turned_miss(wall, beta, (a_r, b_r)));
            }
        }
        // Only a line reaches the meridian with a linear part:
        // the moving arm is a conic's, whose `l` is zero.
        _ => {
            terms.add(Line, own(radial(l)).norm() * reach);
            terms.add(
                Radius,
                match wall.stretch {
                    None => wall_gap(radius, w_r),
                    Some(_) => wall.ruling_miss(w_r),
                },
            );
            terms.add(Drift, harmonic_sup(own(a_r), own(b_r)));
        }
    }
}

/// **At least the distance of every point of a conic from an elliptic
/// wall**: from the wall's section wound with it, whichever way is nearer,
/// as check 4 meters a rim ([`cylinder_incidence`]): how far the centre
/// stands off the axis, and the pair off the section's. `None` for a
/// carrier with no harmonic form.
pub(crate) fn conic_miss<T: Real>(carrier: &Curve3<T>, wall: &RoundWall<T>) -> Option<T> {
    let Harmonic3 { c, a, b, .. } = mapped_form(wall, carrier_harmonic(carrier)?);
    let axis = wall.frame.axis();
    let radial = |v: Vec3<T>| v - axis * v.dot(axis);
    let centre = wall.own_radial(radial(c - wall.frame.origin())).norm();
    let off = |beta| turned_miss(wall, beta, (radial(a), radial(b)));
    Some(centre + off(1).min(off(-1)))
}

/// How far a conic's radial pair on the image stands from the section
/// circle turned `beta` with it, read on the wall.
fn turned_miss<T: Real>(wall: &RoundWall<T>, beta: i32, pair: (Vec3<T>, Vec3<T>)) -> T {
    let rho = (wall.radius, wall.radius.powi(2));
    let (cos_part, sin_part) = turned_off(beta, rho, pair, wall.frame.axis());
    harmonic_sup(wall.own_radial(cos_part), wall.own_radial(sin_part))
}

/// The class circle's image off the carrier's radial pair `(a_r, b_r)`,
/// coefficient by coefficient ([`class_circle`]), at a winding that turns.
fn turned_off<T: Real>(
    beta: i32,
    (rho, rho_sq): (T, T),
    (a_r, b_r): (Vec3<T>, Vec3<T>),
    axis: Vec3<T>,
) -> (Vec3<T>, Vec3<T>) {
    let k = stretch(rho, rho_sq, a_r);
    let turn = axis.cross(a_r) * angle_rate::<T>(beta);
    (a_r * k, turn * k + (turn - b_r))
}

/// [`envelope_verdict`] of the lanes whose envelope is one hull bound, with
/// no terms to name, and whose samples check 3 decided before it at every
/// scalar (the iso, iso-arc, fitted and patch lanes).
fn hull_verdict<T: Decide>(
    bound: Held<T>,
    placement: (T, T),
    band: Band,
) -> Result<PassedEnvelope<T>, PcurveCertifyError> {
    envelope_verdict(bound, (placement, T::zero), band, || PcurveCheck::Envelope)
}

/// The first channel, `u` before `v`, whose placement term's reading `over`
/// holds of, `None` a reading that is undecided.
fn over_a_channel<T: Decide>(
    (u, v): (T, T),
    band: Band,
    over: impl Fn(Option<Sign>) -> bool,
) -> Option<PcurveCheck> {
    [(u, EnvelopeTerm::FidelityU), (v, EnvelopeTerm::FidelityV)]
        .into_iter()
        .find_map(|(x, term)| {
            let read = decide(EnvelopeRead::Term, Margin::of(x), band).ok();
            over(read).then_some(PcurveCheck::EnvelopeTerm(term))
        })
}

/// The check a refused envelope of a lane that carries [`placement_terms`]
/// names: the placement term that is not zero alone, else the lane's own
/// envelope.
fn placement_named<T: Decide>(placement: (T, T), band: Band) -> PcurveCheck {
    over_a_channel(placement, band, |read| read != Some(Sign::Zero))
        .unwrap_or(PcurveCheck::Envelope)
}

/// **The check that a refusal decided already is told at**: what `read`
/// decides to choose it is on no record, which holds the refusal.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a refused envelope's terms, read again only to name the check"
)]
fn naming(read: impl FnOnce() -> PcurveCheck) -> PcurveCheck {
    geom_core::k_stats::sealed(read).dropped_under("F88")
}

/// Check 4's **fidelity** terms: the stored image `P` against the
/// re-derived `P_d`, channel by channel, metered at the chart's sup
/// stretch — `|S(P(t)) − S(P_d(t))| ≤ arm_u·sup|Δu| + arm_v·sup|Δv|`
/// along the chart segment between the two. Each offset is read as it
/// is: a row is its placed image (C4), so a row a whole period off is a
/// lifted copy and its term reads the period. A sphere point has two
/// harmonic names, `P_d` and its
/// involution twin `(u + π, π − v)`, and the stored image is measured
/// against the name its structure says it is: on a meridian its
/// windings, on a parallel the sign of its azimuth offset's cosine
/// (`EnvelopeRead::FidelityTwin`).
fn fidelity<T: Decide>(
    (su, sv): (Channel<T>, Channel<T>),
    (du, dv): (Channel<T>, Channel<T>),
    surface: &Surface<T>,
    (t0, t1): (T, T),
    reach: T,
    band: Band,
    terms: &mut EnvelopeTerms<T>,
) -> Result<(), PcurveCertifyError> {
    let (p0, pa, pb, pl) = stated_form_of(su, sv);
    let (q0, qa, qb, ql) = stated_form_of(du, dv);
    let stored_windings = [su.winding(), sv.winding()];
    // The cone's two legs below are not orthogonal, so its channels add
    // (`FidelityLegs::of`): with `ρ(v) = r + v·sin α` the signed radius,
    // `ê(u)` the radial and `θ` the azimuth gap, the chord
    // `ρ₁·(ê(u₂) − ê(u₁))` along the parallel at `v₁` and the ruling
    // `(v₂ − v₁)·(cos α·axis + sin α·ê(u₂))` meet with cross term
    // `2·ρ₁·(v₂ − v₁)·sin α·(1 − cos θ)`. `(v₂ − v₁)·sin α = ρ₂ − ρ₁`,
    // so it is `≥ 0` when the two radii share a nappe's sign and `ρ₁` is
    // the lesser.
    terms.1 = FidelityLegs::of(surface);
    // On a cone, `S(u, v) = held + v·cos α·axis + ρ(v)·ê(u)`, so one
    // parallel's points stand `|ρ(v)|·chord(u₁ − u₂)` apart, one ruling's
    // `|v₁ − v₂|`, and by way of either parallel `|S(u₁, v₁) − S(u₂, v₂)|
    // ≤ |v₁ − v₂| + min(|ρ(v₁)|, |ρ(v₂)|)·|u₁ − u₂|`: either image's
    // radius levers the azimuth, and the lesser is enough. An image's
    // `|ρ|` is at most `r + sup|v|·sin α`, `r ≥ 0`, so the lever at the
    // lesser of the two boxes' reaches holds the lesser radius.
    let (arm_u, arm_v) = chart_sup_arms_over(surface, || {
        harmonic_span_box(p0, pa, pb, pl, t0, t1)
            .v_reach()
            .min(harmonic_span_box(q0, qa, qb, ql, t0, t1).v_reach())
    });
    // The stored row is placed as its derivation is (C4: the mint and
    // check 4 place one image over one span, `Placement`), so its
    // constants ARE the derived ones, or on a sphere those of the
    // derivation's involution twin `(u + π, π − v)`, the same placed
    // image's other name: no whole period is decided, the offsets are read
    // as they are, and a row stored a whole period off is a lifted copy,
    // no row (it refuses as its channel's term). Where the polar channel
    // winds (a meridian), the windings say which name the row is, as
    // structure: the twin's polar winding is the derivation's negated.
    // Where it does not (a parallel), which name is nearer is one sign,
    // the cosine of the azimuth offset `Δ` (`EnvelopeRead::FidelityTwin`):
    // positive, the row is `P_d`; negative, its twin. The cosine is
    // metered at the azimuth's rate (metres per radian), and its unit holds
    // there: `|cos Δ|` lies between `(2/π)·d` and `d`, `d` the angular
    // distance from `Δ` to the nearest half-way mark `π/2 + kπ`, so the
    // metered cosine is that distance in metres to within `2/π`, and with
    // a positive rate its decided sign is the cosine's own.
    // - Decided `Zero`, the row sits on a half-way mark, a quarter turn
    //   off both names: it is read as `P_d` (D9's tie-break), and the
    //   quarter turn refuses as its azimuth's term at either name, so the
    //   tie-break names no row.
    // - Undecided, the twin read escalates typed, at the azimuth's term:
    //   no name is guessed, so the refusal names its own cause.
    let over_poles = surface.closes_over_poles();
    let involution = ChartMap::sphere_involution();
    let named_twin = match (sv.winding(), dv.winding()) {
        (Some(stored), Some(derived)) if over_poles && derived != 0 => {
            Some(Some(stored) == dv.mapped(involution.v).and_then(Channel::winding))
        }
        _ => None,
    };
    let twin = match named_twin {
        Some(twin) => twin,
        None if over_poles => match decide(
            EnvelopeRead::FidelityTwin,
            Margin::metered_sup((p0.x - q0.x).cos(), arm_u),
            band,
        ) {
            Ok(Sign::Negative) => true,
            Ok(Sign::Positive | Sign::Zero) => false,
            Err(cause) => {
                return Err(PcurveCertifyError::Escalated {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityU),
                    sample: 0,
                    cause: cause.erased(),
                });
            }
        },
        None => false,
    };
    // The twin is the derived row under the sphere's involution
    // (`ChartMap::sphere_involution`, the map `topo`'s walk names a twin
    // by, channel by channel as `Pcurve::map_affine` maps it), so
    // `Channel::mapped` is the one place its reflection touches a
    // winding.
    // The derived counts are `winding_of`'s, in `WINDING_TABLE`, so the
    // reflection always has a negation; a count without one would be a
    // count no closed-form table holds, which is what
    // `ChartWindingUnsupported` names.
    let (nu, nv) = if twin {
        du.mapped(involution.u)
            .zip(dv.mapped(involution.v))
            .ok_or(PcurveCertifyError::ChartWindingUnsupported)?
    } else {
        (du, dv)
    };
    let (q0, qa, qb, ql) = stated_form_of(nu, nv);
    // The windings are structure (C4): the row's are the windings of
    // the name it is measured against, the derivation's or, on a
    // sphere, its twin's.
    let derived_windings = [nu.winding(), nv.winding()];
    if stored_windings != derived_windings {
        return Err(PcurveCertifyError::WindingMismatch {
            stored: stored_windings,
            derived: derived_windings,
        });
    }
    // The offsets at one point, read past half a period: the row's
    // placement, which the sups below bound and do not show.
    let (period_u, period_v) = surface.angle_periods().unwrap_or((None, None));
    terms.2 = (
        arm_u.to_meters(past_half_a_period(su.at(t0) - nu.at(t0), period_u)),
        arm_v.to_meters(past_half_a_period(sv.at(t0) - nv.at(t0), period_v)),
    );
    let du = (p0.x - q0.x).abs()
        + harmonic_sup_scalar(pa.x - qa.x, pb.x - qb.x)
        + (pl.x - ql.x).abs() * reach;
    let dv = (p0.y - q0.y).abs()
        + harmonic_sup_scalar(pa.y - qa.y, pb.y - qb.y)
        + (pl.y - ql.y).abs() * reach;
    terms.add_bound(EnvelopeTerm::FidelityU, arm_u.to_meters(du));
    terms.add_bound(EnvelopeTerm::FidelityV, arm_v.to_meters(dv));
    Ok(())
}

/// **A focal-section image's structure**, decided in band, the one
/// spelling of it for every door that reads one: its second channel's
/// kind ([`PcurveCertifyError::ImageMismatch`] past it: a cone section's
/// slant is its height held as the section is, [`Channel::Along`] of
/// degree one, and a Villarceau circle's tube angle a
/// [`Channel::Free`]); its sense `±1` and its tube rate `±1` on a torus
/// (`tube` its minor radius), each a residue metered at its channel's
/// rate; `|β| < 1`, read by its sign alone.
/// Returns the azimuth's arm, metres per radian over the image's box,
/// with the two unit signs it decided.
pub(super) fn focal_section_identity<T: Decide>(
    pcurve: &Pcurve<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    tube: Option<T>,
    band: Band,
) -> Result<FocalIdentity<T>, PcurveCertifyError> {
    let Pcurve::FocalSection(image) = *pcurve else {
        unreachable!("focal_section_identity: its callers hold a focal-section image")
    };
    let esc = |check| {
        move |cause| PcurveCertifyError::Escalated {
            check,
            sample: 0,
            cause,
        }
    };
    let mismatch = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::FocalSection,
        why,
    };
    match (tube, image.second) {
        (None, Channel::Along(f)) if f.degree() == 1 => {}
        (None, _) => {
            return Err(mismatch(
                "a cone section's slant is its height over cos α, held as the section is and of \
                 degree one",
            ));
        }
        (Some(_), Channel::Free { .. }) => {}
        (Some(_), _) => {
            return Err(mismatch(
                "a Villarceau circle's tube angle is a free channel, `v0 + vl·t`",
            ));
        }
    }
    let boxed = pcurve.chart_box(t0, t1);
    let v_sup = boxed.v_reach();
    let arm = azimuth_lever(surface, v_sup);
    let sense = UnitDecided {
        value: image.sense,
        residue: image.sense.abs() - T::one(),
    };
    match decide(
        FocalSectionRead::Sense,
        Margin::metered_sup(sense.residue, SupSpeed::new(arm)),
        band,
    )
    .map_err(|e| esc(PcurveCheck::ImageIdentity)(e.erased()))?
    {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            return Err(mismatch(
                "the stored sense is not ±1, so the image winds no section",
            ));
        }
    }
    // `1 − |β|` is the least modulus of the true-anomaly map's `atan2`
    // argument `(β·sin E, 1 − β·cos E)`, a point on the circle of radius
    // `|β|` about `(1, 0)`: the map is cut-free exactly where it is
    // positive, whatever its size, so its sign alone is read.
    match decide(
        FocalSectionRead::Beta,
        Margin::sign_of(T::one() - image.beta.abs()),
        Band::enclosure_sign(),
    )
    .map_err(|e| esc(PcurveCheck::ImageIdentity)(e.erased()))?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => {
            return Err(mismatch(
                "the stored |β| is not below 1, so the true-anomaly map is not cut-free",
            ));
        }
    }
    let mut tube_rate = None;
    if let Some(r) = tube {
        // A tube angle is a free channel `v0 + vl·t`; a conic's height
        // channel is a cone section's slant, no tube angle.
        let Some([_, _, _, vl]) = image.second.stated() else {
            return Err(mismatch(
                "the stored second channel is a section's slant, so the image is no \
                 Villarceau circle's",
            ));
        };
        let rate = UnitDecided {
            value: vl,
            residue: vl.abs() - T::one(),
        };
        match decide(
            FocalSectionRead::TubeRate,
            Margin::metered_sup(rate.residue, SupSpeed::new(r)),
            band,
        )
        .map_err(|e| esc(PcurveCheck::ImageIdentity)(e.erased()))?
        {
            Sign::Zero => tube_rate = Some(rate),
            Sign::Positive | Sign::Negative => {
                return Err(mismatch(
                    "the stored tube rate is not ±1, so the image is no Villarceau circle's",
                ));
            }
        }
    }
    Ok(FocalIdentity {
        arm,
        sense,
        tube_rate,
    })
}

/// **A focal-section image's decided identity**: the azimuth's arm and
/// the unit signs `focal_section_identity` decided (the tube rate only
/// on a torus).
#[derive(Clone, Copy, Debug)]
pub(super) struct FocalIdentity<T> {
    pub(super) arm: T,
    pub(super) sense: UnitDecided<T>,
    pub(super) tube_rate: Option<UnitDecided<T>>,
}

/// **The focal-section lane's four checks** — the harmonic lane's
/// order and meters. As on a harmonic row (C4), check 4's envelope is
/// the whole certified statement and check 3 its cross-check.
///
/// 1. **Lane**: the chart is a cone or a torus and the carrier the conic
///    that instance images — an [`geom::Curve3::Ellipse`] on a cone, a
///    [`geom::Curve3::Circle`] on a torus; `sense` is a unit sign
///    (`FocalSectionRead::Sense`, metered at the chart's azimuth
///    rate), `β` is definitely inside `(−1, 1)`
///    (`FocalSectionRead::Beta`) — the premise of the cut-free
///    azimuth — and on a torus `vl` is a unit sign
///    (`FocalSectionRead::TubeRate`, metered at `r`).
/// 2. **Interval**: `t₁ − t₀` definitely forward, metered through the
///    carrier's rate. No period gate: the carrier (an ellipse, a
///    circle) has its interval held to one period by the edge
///    certificate (`IntervalSpan::Winding`), and the image's azimuth
///    advances monotonically one turn per carrier period (the true
///    anomaly's), its tube angle at the unit rate check 1 decides, so
///    neither spans more than one period where the carrier does not.
/// 3. **Schedule**: the shared [`CERT_SAMPLES`] residuals, the closed
///    form's cross-check on the witness lane
///    ([`geom_core::Witness::Inexact`]), recording no verdict.
/// 4. **Envelope**: [`focal_section_envelope`]'s lemma —
///    [`EnvelopeStatement::MapResidualClosedForm`].
fn run_focal_section_checks<T: Decide>(
    pcurve: &Pcurve<T>,
    t0: T,
    t1: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<PcurveVerdict<T>, PcurveCertifyError> {
    let esc = |check| {
        move |cause| PcurveCertifyError::Escalated {
            check,
            sample: 0,
            cause,
        }
    };
    let mismatch = |why| PcurveCertifyError::ImageMismatch {
        image: PcurveKind::FocalSection,
        why,
    };
    // ---- Check 1: the lane. ----
    let Pcurve::FocalSection(image) = *pcurve else {
        unreachable!(
            "run_focal_section_checks: both callers match `Pcurve::FocalSection` to reach it"
        )
    };
    let tube = match (surface, carrier) {
        (Surface::Cone(_), Curve3::Ellipse(..)) => None,
        (Surface::Torus { ring, .. }, Curve3::Circle(..)) => {
            let minor_radius = ring.minor_radius();
            Some(minor_radius)
        }
        (Surface::Cone(_) | Surface::Torus { .. }, _) => {
            return Err(mismatch(
                "a focal-section image is a cone's ellipse or a torus's circle, and the \
                 carrier is neither on this chart",
            ));
        }
        _ => {
            return Err(PcurveCertifyError::UnsupportedChart {
                chart: surface.kind(),
            });
        }
    };
    focal_section_identity(pcurve, (t0, t1), surface, tube, band)?;
    let v_sup = pcurve.chart_box(t0, t1).v_reach();

    let mut max_residual = T::zero();

    // ---- Check 2: the parameter interval, metered into metres. ----
    let rate = span_rate(carrier, t0, t1);
    let span = t1 - t0;
    match decide(PcurveInterval::Forward, Margin::metered(span, rate), band)
        .map_err(|e| esc(PcurveCheck::ParamSpan)(e.erased()))?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(PcurveCertifyError::IntervalNotForward),
    }

    // ---- Check 3: the schedule, the closed form's cross-check. ----
    let samples = match T::WITNESS {
        geom_core::Witness::Inexact => {
            schedule_residuals(
                Record::CrossCheck,
                pcurve,
                Stations::Computed(t0, t1),
                carrier,
                surface,
                band,
                &mut max_residual,
            )?;
            CERT_SAMPLES
        }
        geom_core::Witness::Exact => 0,
    };

    // ---- Check 4: the closed-form envelope over the whole span. ----
    // The 3-D envelope cannot see a whole period of either channel, so
    // the row's placement is its own pair of terms (`placement_terms`).
    let placement = placement_terms(pcurve, ImageName::Derived, (t0, t1), carrier, surface, band)?;
    // A bound formed at `T`: a closed form whose cone arm is the image's
    // height reach over its chart box, and whose placement terms are metered
    // by the chart's sup arms over that box.
    let envelope = Held::bound_read(
        focal_section_envelope(&image, carrier, surface, v_sup, (t0, t1))
            + placement.0
            + placement.1,
    );
    let sampled = || largest_sampled_miss(pcurve, (t0, t1), carrier, surface, band);
    let envelope = envelope_verdict(envelope, (placement, sampled), band, || {
        placement_named(placement, band)
    })?;

    Ok(PcurveVerdict::closed(
        samples,
        max_residual,
        envelope,
        EnvelopeStatement::MapResidualClosedForm,
    ))
}

/// **The focal-section envelope lemma**: a bound on
/// `sup |S(P(t)) − C(t)|` over a span with `|t| ≤ reach`, for the
/// stored image `P` on a cone or torus chart `S` whose second channel
/// stays within `|v| ≤ v_sup` there, in the image's fields, the chart's
/// data and the carrier: on a cone the heights of the point it stores,
/// on a torus its harmonic form `c + a·cos t + b·sin t + l·t`.
///
/// Term by term, with `σ` the sign of `sense`, `E = t − t0`,
/// `E_max = reach + |t0|`, and `e = 2β/(1 + β²)` and
/// `q = √(1 − e²)` formed with no cancellation ([`kepler`]):
///
/// - **Frame.** Everything below is on the chart `S` read as the rotation
///   its frame holds, frame `(n̂, ê₁, ê₂ = n̂ × ê₁)` its axis and seam
///   ([`EnvelopeStatement::MapResidualClosedForm`]'s frame paragraph).
/// - **Sense drift.** Reading `σ` for `sense` moves the azimuth by
///   `||sense| − 1|·|ν|`, `|ν| ≤ E_max + π` (`ν − E` is an `atan2`
///   off its cut), and `d1` below by the same factor of its
///   coefficient; both are levered by the azimuth arm `L`
///   (`max(r + sin α·v_sup, |A|)` on a cone, `R + r` on a torus):
///   `L·||sense| − 1|·(E_max + π + 1)`. Two parts of it are required by
///   the split and covered by slack elsewhere, so no row isolates them:
///   the `+ 1` is `d1`'s share, and `|ν − E| + q·|sin E| < π` over every
///   `β` and `E` (its sup tends to `π` as `|β| → 1`), so the azimuth
///   term's `π` already holds it; and the cone's `|A|` arm bounds only that share
///   (`d1`'s coefficient is `A·q`), while the point itself moves
///   by `|r + sin α·v(t)| ≤ r + sin α·v_sup` per radian.
/// - **The focal decomposition.** With `d0 = ρ̂(u0)` and
///   `d1 = sense·(n̂ × d0)`, `ρ̂(u0 + σν) = cos ν·d0 + sin ν·d1`, and
///   Kepler's identities `cos ν = (cos E − e)/(1 − e·cos E)`,
///   `sin ν = q·sin E/(1 − e·cos E)` give, for any `A`,
///   `A·(1 − e·cos E)·ρ̂(u(t)) = A·((cos E − e)·d0 + q·sin E·d1)`:
///   harmonic in `E`, so in `t`. Each instance splits its radial factor
///   as `A·(1 − e·cos E)` plus a remainder times the unit `ρ̂(u(t))`:
///   - *Cone*, `S(u, v) = c + n̂·cos α·v + ρ̂(u)·(r + sin α·v)`: read
///     about the vertex, from the point the section stores, by
///     [`focal_cone_vertex_envelope`], which carries the split and its
///     terms; it stands in for the coefficient terms below.
///   - *Torus*, `S(u, v) = O + (R + r·cos v)·ρ̂(u) + r·sin v·n̂`,
///     `A = R`, the tube angle a free channel
///     `v0 + va·cos t + vb·sin t + vl·t` ([`focal_section_identity`]
///     refuses another kind), with
///     `v_r = v0 + vl·t0` the tube angle at the vertex.
///     **Meridional drift**: `v(t) = v_r + vl·E + va·cos t + vb·sin t`,
///     and reading `v* = v_r + s·E` (`s` the sign of `vl`) instead
///     moves the point by `r·(√(va² + vb²) + ||vl| − 1|·E_max)`
///     (`|∂S/∂v| = r`). Then `R + r·cos v* = R·(1 − e·cos E) +
///     (r·cos v_r + R·e)·cos E − s·r·sin v_r·sin E` and
///     `r·sin v* = r·sin v_r·cos E + s·r·cos v_r·sin E`, so
///     `S(P*(t)) = H(t) + (…)·ρ̂(u(t))` with
///     `H = O + R·((cos E − e)·d0 + q·sin E·d1) + r·(sin v_r·cos E + s·cos v_r·sin E)·n̂`,
///     whose `s` is read as `vl` at `r·||vl| − 1|` more, and the
///     **meridional-phase remainder** `√((r·cos v_r + R·e)² + r²·sin² v_r)`
///     — zero in ℝ exactly when the vertex is on the outer equator and
///     `e = −r/R`, the Villarceau circle's.
/// - **Coefficients** (the torus's). `H` is `h_c + h_a·cos t + h_b·sin t + h_l·t`
///   (rotating `cos E`, `sin E` by `t0`), so
///   `sup |H − C| ≤ |h_c − c| + σ(h_a − a, h_b − b) + |h_l − l|·reach`,
///   `σ` the exact sup of a `cos t`/`sin t` pair
///   ([`EnvelopeStatement::MapResidualClosedForm`]).
///
/// On a torus every term is rounding-scale on a minted image, so the
/// envelope is the exact image's distance from the carrier plus the
/// drift every banded check-1 gate admitted.
///
/// The torus's coefficient terms are full-period sups by construction: a short
/// arc pays the far side's coefficient error. That is the contract; on
/// the suites' certificates it costs at most about 2.2× against the
/// span's own miss (`focal-section-envelope-bounds-the-whole-ellipse-not-the-span`).
fn focal_section_envelope<T: Real>(
    image: &FocalImage<T>,
    curve: &Curve3<T>,
    surface: &Surface<T>,
    v_sup: T,
    span: (T, T),
) -> T {
    let reach = span.0.abs().max(span.1.abs());
    let one = T::one();
    let (axis, u_ref) = match *surface {
        Surface::Cone(cone) => (cone.axis(), cone.u_ref()),
        Surface::Torus { frame, .. } => (frame.axis(), frame.u_ref()),
        _ => unreachable!("focal_section_envelope: check 1 admits cone and torus charts only"),
    };
    let FocalImage {
        u0,
        t0,
        second,
        beta,
        sense,
    } = *image;
    let (su, cu) = u0.sin_cos();
    let cv = axis.cross(u_ref);
    let d0 = u_ref * cu + cv * su;
    let d1 = (cv * cu - u_ref * su) * sense;
    let e_max = reach + t0.abs();
    let sense_drift = |lever: T| lever * (sense.abs() - one).abs() * (e_max + T::pi() + one);
    match *surface {
        // A cone section reads about its vertex.
        Surface::Cone(cone) => {
            let Channel::Along(slant) = second else {
                unreachable!(
                    "focal_section_envelope: focal_section_identity refuses a cone's slant \
                     that is not its height"
                )
            };
            // `|r + v·sin α|`'s sup over `|v| ≤ v_sup`.
            let radial = cone.radius_along(v_sup);
            let lever = |a_len: T| radial.max(a_len.abs());
            focal_cone_vertex_envelope((curve, slant), &cone, (d0, d1, t0), beta, span, |a_len| {
                sense_drift(lever(a_len))
            })
        }
        // A Villarceau circle,
        // `H = k + x·cos E + y·sin E`, about the torus centre, against
        // the carrier's harmonic form, with the terms outside `H`.
        Surface::Torus { frame, ring, .. } => {
            let Some(carrier) = carrier_harmonic(curve) else {
                unreachable!("carrier_harmonic: a circle has its harmonic form")
            };
            let (ecc, root, _) = kepler(beta);
            let (st, ct) = t0.sin_cos();
            let big = ring.major_radius();
            let r = ring.minor_radius();
            let center = frame.origin();
            let [v0, va, vb, vl] = second.stated_coefficients();
            let v_r = v0 + vl * t0;
            let (sv, cv_r) = v_r.sin_cos();
            let tube_drift = (vl.abs() - one).abs();
            let meridional = r * (harmonic_sup_scalar(va, vb) + tube_drift * (e_max + one));
            let phase = harmonic_sup_scalar(r * cv_r + big * ecc, r * sv);
            let k = center - d0 * (big * ecc);
            let x = d0 * big + axis * (r * sv);
            let y = d1 * (big * root) + axis * (r * vl * cv_r);
            // cos E = cos t·cos t0 + sin t·sin t0, sin E = sin t·cos t0 − cos t·sin t0.
            let h_a = x * ct - y * st;
            let h_b = x * st + y * ct;
            (k - carrier.c).norm()
                + harmonic_sup(h_a - carrier.a, h_b - carrier.b)
                + carrier.l.norm() * reach
                + meridional
                + phase
                + sense_drift(big + r)
        }
        _ => unreachable!("focal_section_envelope: check 1 admits cone and torus charts only"),
    }
}

/// **The Kepler parameters of a focal image's `β`**: `e = 2β/(1 + β²)`,
/// `q = √(1 − e²) = (1 − β)(1 + β)/(1 + β²)` and
/// `1 − e = (1 − β)²/(1 + β²)`, each a product of factors with no
/// cancellation, so each carries a few `u` of its own size however near
/// `|β|` is to one (`(1 − β²)/(1 + β²)` would carry `u/(1 − β²)`).
fn kepler<T: Real>(beta: T) -> (T, T, T) {
    let one = T::one();
    let den = one + beta.powi(2);
    (
        (beta + beta) / den,
        (one - beta) * (one + beta) / den,
        (one - beta).powi(2) / den,
    )
}

/// **A first-degree trigonometric function's sup `|D|` over a window** of
/// half-width `w` about its middle, from its value, first and second
/// derivatives there: the exact sup, but for the rounding of its own few
/// operations. It is the larger of the function's top and its negative's.
///
/// The top over the turn is the mean and the amplitude. Over a stretch of no
/// more than half a turn, it is the larger end's value where no peak is
/// between, and a peak `δ` in from an end stands over it by
/// `A·(1 − cos δ) = D′·tan(δ/2)`, `D′` the slope at that end. The nearer end is
/// within half the stretch and has the lesser slope, so the larger end's value
/// and `min(D′₊(start), −D′₋(end))·tan(h/2)`, `h` that half, is over the peak,
/// and adds nothing where no peak is between. So the lesser of the two tops is
/// the exact one in either case, with nothing decided. The window is two such
/// stretches, one to each side of its middle. The turn's top is charged its
/// rounding, whose terms are of the amplitude's size and not the window's.
fn first_degree_sup<T: Real>([value, slope, second]: [T; 3], w: T) -> T {
    let half = T::from_f64(0.5);
    let w = w.min(T::pi());
    let (sin, cos) = w.sin_cos();
    let bend = (w * half).sin().powi(2) * T::from_f64(2.0);
    let lift = (w * half * half).tan();
    let pair = crate::harmonic::harmonic_sup_scalar(second, slope);
    let top = |value: T, slope: T, second: T| {
        let rise = |x: T| x.max(T::zero());
        let side = |slope: T| {
            let end = value + (second * bend + slope * sin);
            let falling = T::zero() - (slope * cos + second * sin);
            value.max(end) + rise(slope).min(rise(falling)) * lift
        };
        let over_turn = value + second + pair;
        let over_turn = over_turn + rounding_charge(value.abs() + second.abs() + pair);
        side(slope).max(side(T::zero() - slope)).min(over_turn)
    };
    let less = |x: T| T::zero() - x;
    // Over a box the two tops' lower ends may both be under zero, and `|D|` is not.
    top(value, slope, second)
        .max(top(less(value), less(slope), less(second)))
        .max(T::zero())
}

/// **The focal-section envelope on a cone, read about the vertex**
/// ([`focal_section_envelope`]'s cone arm). With `E = t − t0`, `A` any
/// length and `e`, `q` the image's own (from `β`, [`kepler`]), Kepler's
/// identities put `A·(1 − e·cos E)·ρ̂(u(t))` at
/// `A·(1 − e)·d0 + A·(cos E − 1)·d0 + A·q·sin E·d1`, so, exactly,
/// `S(P(t)) = H(t) + R(t)·ρ̂(u(t))` with
///
/// - `H = c + n̂·cos α·v(t) + A·(1 − e)·d0 + A·(cos E − 1)·d0 + A·q·sin E·d1`,
/// - `R = r + sin α·v(t) − A·(1 − e) + A·e·(cos E − 1)`,
///
/// `c` the point the cone is held at and `r` its radius there.
///
/// `H − C` (`C` read from the point the carrier stores,
/// [`geom::Position::height`]) is a first-degree vector function of
/// `t` and `R` a scalar one, each bounded over the span about its
/// middle ([`first_degree_sup_vec`], [`first_degree_sup`]); `cos E − 1`
/// is read as `−2·sin²(E/2)`, so a short span's is not a difference of
/// near-equal numbers. The slant `v` is the section's height over the
/// held point, over `cos α`, held as the section is (`HeightAlong`).
///
/// The identity holds for every `A`, so the envelope is the less of
/// two:
///
/// - the image's own, `A = (r + sin α·v_V)/(1 − e)` (`v_V` the slant at
///   the vertex), whose `A·(1 − e)` is the vertex's own radial: near a
///   parabola the azimuth turns `≈ E·√(2/(1 − e))` over a short span,
///   and the image's `β`, rounded, would otherwise be read once in
///   `H − C` and again in `R`;
/// - the radius's mean over the vertex and its opposite (on a section
///   `r + v·sin α = A·(1 − e·cos E)`, so the two average `A`),
///   read with no division, so it holds where the image's `1 − e` is
///   no section's: a slant moved at the vertex is then read in `R`
///   alone.
///
/// **Rounding.** Every form here is posed well-conditioned and, at
/// `f64`, computed as if exact (geom-core's README, "Float rounding"):
/// `e`, `q` and `1 − e` in product form ([`kepler`]), `cos E − 1` as
/// `−2·sin²(E/2)`, the slant and the carrier read about the arc. The
/// site charges no rounding of its own. What it does charge is the
/// carrier's heights' distance from the carrier's stored numbers
/// ([`geom::ConicPoly::jet_at`]'s `error`, their formation and
/// evaluation at an anchor's scale beside it, at a far centre's where
/// the carrier stores its centre), read through the window as the jets
/// are (`1`, `1 − cos w`, `sin w`): a bound answers for the truth of the
/// stored numbers. The slant's coefficients are the image's own stored
/// numbers, so its jet carries no such term.
/// `drift` is the sense drift at the azimuth's lever `A`.
fn focal_cone_vertex_envelope<T: Real>(
    (curve, v): (&Curve3<T>, HeightAlong<T>),
    cone: &geom::Cone<T>,
    (d0, d1, t0): (Vec3<T>, Vec3<T>, T),
    beta: T,
    (s0, s1): (T, T),
    drift: impl Fn(T) -> T,
) -> T {
    let Some(conic) = curve.conic() else {
        unreachable!("focal_cone_vertex_envelope: a cone's focal image is a section ellipse's")
    };
    let two = T::from_f64(2.0);
    let half = T::from_f64(0.5);
    let (ecc, root, short) = kepler(beta);
    let v_v = v.at(t0);
    let vertex = cone.radius_along(v_v);
    let (n, held) = (cone.axis(), cone.held_point());
    let (sin_a, cos_a) = cone.slope().sin_cos();
    let m = (s0 + s1) * half;
    let w = (s1 - s0).abs() * half;
    let reach = w.min(T::pi() * half).sin();
    let bend = (w.min(T::pi()) * half).sin().powi(2) * two;
    let phi = m - t0;
    let (sp, cp) = phi.sin_cos();
    let bent = T::zero() - two * (phi * half).sin().powi(2);
    let cos_less_one = [bent, T::zero() - sp, T::zero() - cp];
    let sin_e = [sp, cp, T::zero() - sp];
    let vj = v.jet_at(m);
    let position = conic.position();
    let height = |e: Vec3<T>| position.height(held, e).jet_at(m);
    let (gx, gy, gz) = (
        height(Vec3::unit_x()),
        height(Vec3::unit_y()),
        height(Vec3::unit_z()),
    );
    let g = |i: usize| Vec3::new(gx[i].value, gy[i].value, gz[i].value);
    let g_error = |i: usize| Vec3::new(gx[i].error, gy[i].error, gz[i].error).norm();
    let through = |e: [T; 3]| e[0] + e[2] * bend + e[1] * reach;
    let bound = |big_a: T| {
        let c = big_a * short;
        // The point's reach along `d0`, `A·(cos E − e)`, and its radius,
        // `A·(1 − e·cos E)`. Each is read about the vertex, near which
        // its two parts are small beside `A`; an enclosure meets that
        // with the spelling that enters `A` and `e` once, tighter away
        // from the vertex. Both are one function of the stored `β`.
        let along = |i: usize| match i {
            0 => T::meet_readings(c + big_a * bent, || big_a * (cp - ecc)),
            _ => big_a * cos_less_one[i],
        };
        let radius = |i: usize| match i {
            0 => T::meet_readings(c - big_a * ecc * bent, || big_a * (T::one() - ecc * cp)),
            _ => T::zero() - big_a * ecc * cos_less_one[i],
        };
        let h =
            |i: usize| n * (cos_a * vj[i].value) + d0 * along(i) + d1 * (big_a * root * sin_e[i]);
        let miss: [Vec3<T>; 3] = core::array::from_fn(|i| h(i) - g(i));
        let rem = |i: usize| match i {
            0 => cone.radius_along(vj[0].value) - radius(0),
            _ => sin_a * vj[i].value - radius(i),
        };
        first_degree_sup_vec(miss, w)
            + first_degree_sup([rem(0), rem(1), rem(2)], w)
            + through([g_error(0), g_error(1), g_error(2)])
            + drift(big_a)
    };
    let own = vertex / short;
    let mean = cone.radius_along((v_v + v.at(t0 + T::pi())) * half);
    bound(own).min(bound(mean))
}

/// **A spiric image's copies of its carrier's three scalars**, decided
/// against them in band, each a metre comparand: `Zero` is the carrier's
/// own, past the band the image's structure read wrong
/// ([`PcurveCertifyError::ImageMismatch`]), in band the image's identity
/// escalated. The one spelling of this identity, for every door that
/// reads a stated spiric image.
pub(super) fn spiric_copies<T: Decide>(
    (major, minor, offset): (T, T, T),
    (c_major, c_minor, c_offset): (T, T, T),
    band: Band,
) -> Result<(), PcurveCertifyError> {
    for (name, diff) in [
        (SpiricImageRead::Major, major - c_major),
        (SpiricImageRead::Minor, minor - c_minor),
        (SpiricImageRead::Offset, offset - c_offset),
    ] {
        match decide(name, Margin::of(diff), band).map_err(|cause| {
            PcurveCertifyError::Escalated {
                check: PcurveCheck::ImageIdentity,
                sample: 0,
                cause: cause.erased(),
            }
        })? {
            Sign::Zero => {}
            Sign::Positive | Sign::Negative => {
                return Err(PcurveCertifyError::ImageMismatch {
                    image: PcurveKind::Spiric,
                    why: "the image's major radius, minor radius or offset is not the carrier's",
                });
            }
        }
    }
    Ok(())
}

/// **A stored unit sign, decided**: `value` is `±1` to within the band,
/// its residue `|value| − 1` decided `Zero` by the identity that returns
/// it. The one way to hold one, so the sign it is read for
/// (`closed_bound::unit_winding`) is read after that identity, never
/// before.
#[derive(Clone, Copy, Debug)]
pub(super) struct UnitDecided<T> {
    pub(super) value: T,
    pub(super) residue: T,
}

/// **A spiric wall image's sense**, `σ = ±1`: its residue `|sense| − 1`
/// decided `Zero` at the chart's azimuth rate over `reach`, the one
/// spelling of that identity. Returns the residue.
pub(super) fn spiric_sense<T: Decide>(
    sense: T,
    surface: &Surface<T>,
    reach: T,
    band: Band,
) -> Result<UnitDecided<T>, PcurveCertifyError> {
    let residue = sense.abs() - T::one();
    match decide(
        SpiricImageRead::Sense,
        Margin::metered_sup(residue, SupSpeed::new(azimuth_lever(surface, reach))),
        band,
    )
    .map_err(|cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::ImageIdentity,
        sample: 0,
        cause: cause.erased(),
    })? {
        Sign::Zero => Ok(UnitDecided {
            value: sense,
            residue,
        }),
        Sign::Positive | Sign::Negative => Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Spiric,
            why: "the wall image's sense is not a unit sign",
        }),
    }
}

/// **The spiric lane's four checks** — the harmonic lane's order, the
/// harmonic lane's meters, and two different check-4 statements, one
/// per [`SpiricImage`].
///
/// 1. **Lane**: the carrier is a [`geom::Curve3::Spiric`]; the chart is
///    the one its image kind lives on ([`SpiricImage::Cap`] on a plane,
///    [`SpiricImage::Wall`] on a torus, and nothing else — a spiric
///    lies on no cylinder, cone or sphere); the image's three stored
///    scalars are the CARRIER's (`SpiricImageRead::Major`,
///    `SpiricImageRead::Minor`, `SpiricImageRead::Offset`, each a metre
///    comparand required Zero), a wall's `sense` is a unit sign
///    (`SpiricImageRead::Sense`, metered at the chart's azimuth rate),
///    and — for a wall — the CHART is the torus its [`WallTorus`] tag
///    names, the carrier's own or its mirror through the cutting plane
///    (`SpiricImageRead::ChartCenter`, `_chart_major`, `_chart_minor`,
///    `_chart_tilt`; a chart that is the OTHER of the two tori is
///    read by `SpiricImageRead::ChartOther` and refused as a mismatched
///    image), which is the premise the identity maps through.
///    Every one of those gates is BANDED, not bit-equal: `Sign::Zero`
///    admits `|Δ| ≤ ε` and escalates above it. Whatever they admit
///    inside the band is measured, not discarded — it is carried into
///    check 4 as the envelope's own term, and it is exactly zero on
///    every minted image whose scalars are bit-for-bit the carrier's
///    and whose chart centre is spelled as [`WallTorus::center`]
///    spells it.
/// 2. **Interval**: `t₁ − t₀` definitely forward, metered through the
///    carrier's rate (the minor radius — a spiric's speed floor, its
///    variant docs). On the torus the two angular channels are gated
///    against one period as the harmonic lane gates them: the minor
///    angle at the chart's `minor_radius` and the azimuth at
///    [`azimuth_lever`]. The azimuth extent is `≤ π` by STRUCTURE
///    (`atan2`'s range on `f > 0`) and is metered anyway rather than
///    asserted.
/// 3. **Schedule**: the shared [`CERT_SAMPLES`] residuals, evaluated
///    through `Surface::eval` and `Curve3::eval` — so nothing below is
///    trusted, it is verified.
/// 4. **Envelope**: per image.
///    - *Cap*: `S(P(t)) − C(t) = k₀ + k₁·f(t) + k₂·sin t` with
///      CONSTANT vector coefficients (the plane chart is affine and
///      both sides are the same three functions of `t`), so
///      `sup ≤ |k₀| + |k₁|·f_max + |k₂|` in closed form —
///      [`EnvelopeStatement::MapResidualClosedForm`], the harmonic
///      lane's own statement with `f` in place of a unit cosine.
///    - *Wall*: the map is the algebraic identity the variant docs
///      derive, whose only derived numbers are `u₀` and `v₀` and
///      whose residues are visible at every sample —
///      [`EnvelopeStatement::SpiricIdentity`], envelope `0` plus the
///      drift check 1 admitted.
fn run_spiric_checks_as<T: Decide>(
    pcurve: &Pcurve<T>,
    t0: T,
    t1: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<PcurveVerdict<T>, PcurveCertifyError> {
    let &Pcurve::Spiric {
        major,
        minor,
        offset,
        ref image,
    } = pcurve
    else {
        unreachable!("run_spiric_checks: both callers match `Pcurve::Spiric` to reach it")
    };
    // ---- Check 1: the certified lane. ----
    let Curve3::Spiric {
        frame,
        ring,
        offset: c_offset,
    } = *carrier
    else {
        return Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Spiric,
            why: "the carrier is not a spiric, so no spiric image is its own",
        });
    };
    let r_major = ring.major_radius();
    let r_minor = ring.minor_radius();
    let (c_c, a_c, n_c) = (frame.origin(), frame.axis(), frame.u_ref());
    let chart = surface.kind();
    // The image kind IS the chart kind, exhaustively: a spiric lies on
    // its own cutting plane and on the two tori that hold it (its own
    // and that torus's mirror through the plane; which one is check 1's
    // gate below), and on no other analytic chart at all.
    match (image, surface) {
        (SpiricImage::Cap { .. }, Surface::Plane { .. })
        | (SpiricImage::Wall { .. }, Surface::Torus { .. }) => {}
        _ => return Err(PcurveCertifyError::UnsupportedChart { chart }),
    }
    // The three scalars the image carries are the carrier's own —
    // copies, so the image can evaluate from `t` alone. A difference
    // is a metre comparand and must be Zero; what the band admits is
    // measured below.
    let (d_major, d_minor, d_offset) = (major - r_major, minor - r_minor, offset - c_offset);
    spiric_copies((major, minor, offset), (r_major, r_minor, c_offset), band)?;
    let reach = t0.abs().max(t1.abs());
    // The wall's sense is a unit sign, the azimuth's turn per radian of
    // the carrier: its residue is metered at the chart's azimuth rate, a
    // sup (`azimuth_lever`), the side a residue required Zero takes.
    // The azimuth channel's sign is `μ·sense` with `μ` the exact
    // `±1` of the image's `WallTorus` tag, so this one residue is the
    // residue of both channels.
    let sense_drift = match *image {
        SpiricImage::Wall { sense, .. } => spiric_sense(sense, surface, reach, band)?.residue.abs(),
        SpiricImage::Cap { .. } => T::zero(),
    };
    // **The wall's own premise: the chart IS the torus its tag
    // names** — the carrier's own or its mirror through the cutting
    // plane (centre moved `2·offset` along `n`; `spiric_off_own_chart`'s
    // docs), each centre spelled by `WallTorus::center`. The image's scalars
    // being the carrier's says nothing about the SURFACE the identity
    // maps through, and the identity is a statement about that map —
    // so a chart whose centre, axis or radii have drifted from that
    // torus would otherwise store "zero, by an algebraic identity"
    // over a real displacement. Four banded comparands, the harmonic
    // torus arm's posture one lane over, each an audit row; the
    // residues ride into check 4 exactly as the image's do, and each
    // is bit-zero when the chart is the named torus.
    //
    // The CAP arm needs none of this: its check-4 coefficients `k₀`,
    // `k₁`, `k₂` are built FROM the chart, so a drifted plane shows up
    // in the envelope as a number rather than as an unstated premise.
    let chart_drift = match (*image, surface) {
        (
            SpiricImage::Wall { torus, .. },
            &Surface::Torus {
                frame: torus_frame,
                ring,
                ..
            },
        ) => {
            let s_major = ring.major_radius();
            let s_minor = ring.minor_radius();
            let (s_center, s_axis) = (torus_frame.origin(), torus_frame.axis());
            let arm = crate::ExtentBall::of_covered(surface.cover().as_ref().ok()).lever();
            let torus_center = |t: WallTorus| t.center(c_c, n_c, c_offset);
            // The axis is gated for PARALLELISM only — a sine of unit
            // vectors, levered over the chart torus's ball. Which
            // of the two directions it takes is `sense`'s decision at
            // the mint, and a wrong sign is a whole-span displacement
            // the schedule sees at every sample.
            let sin_tilt = s_axis.cross(a_c).norm();
            let d_center = s_center - torus_center(torus);
            let gates = [
                (SpiricImageRead::ChartCenter, Margin::norm3(d_center)),
                (SpiricImageRead::ChartMajor, Margin::of(s_major - r_major)),
                (SpiricImageRead::ChartMinor, Margin::of(s_minor - r_minor)),
                (SpiricImageRead::ChartTilt, Margin::levered(sin_tilt, arm)),
            ];
            // Read as an identity ladder (`geom_core::ladder`): a gate
            // decided apart answers past an earlier in-band one.
            match read_identity(gates, band) {
                IdentityLadder::Zero(_) => {}
                IdentityLadder::Undecided(cause) => {
                    return Err(identity_escalated(cause.erased()));
                }
                IdentityLadder::Apart { at, .. } => {
                    // Not the named torus. Only a CENTRE apart can leave
                    // the chart the OTHER torus that holds the oval: a
                    // radius or tilt apart is apart from both, so the
                    // other torus's ladder is read only on the centre.
                    let neither = spiric_off_own_chart(
                        "the chart torus is neither the carrier's own nor its mirror \
                         through the cutting plane, and a spiric oval lies on no other \
                         torus",
                    )
                    .refusal(surface, carrier);
                    if at != 0 {
                        return Err(neither);
                    }
                    let d_other = s_center
                        - torus_center(match torus {
                            WallTorus::Own => WallTorus::Mirror,
                            WallTorus::Mirror => WallTorus::Own,
                        });
                    let data = gates
                        .into_iter()
                        .skip(1)
                        .chain([(SpiricImageRead::ChartOther, Margin::norm3(d_other))]);
                    return Err(match read_identity(data, band) {
                        IdentityLadder::Zero(_) => PcurveCertifyError::ImageMismatch {
                            image: PcurveKind::Spiric,
                            why: "the wall image names one of the two tori that hold the \
                                  oval, and the chart is the other",
                        },
                        IdentityLadder::Apart { .. } => neither,
                        IdentityLadder::Undecided(cause) => identity_escalated(cause.erased()),
                    });
                }
            }
            // Each residue at its own arm, in metres: a moved centre
            // moves every point by its own length; a wrong `R` moves
            // the radial channel by `|ΔR|`; a wrong `r` moves BOTH the
            // radial and the axial channel, so it pays twice; a frame
            // rotated by `θ` moves a point at radius `≤ R + r` by
            // `(R + r)·θ`, and `θ ≤ (π/2)·sin θ` on `[0, π/2]`.
            d_center.norm()
                + (s_major - r_major).abs()
                + (s_minor - r_minor).abs() * T::from_f64(2.0)
                + arm.length() * sin_tilt * T::pi() * T::from_f64(0.5)
        }
        _ => T::zero(),
    };

    let mut max_residual = T::zero();

    // ---- Check 2: the parameter interval, metered into metres. ----
    let rate = param_rate(carrier);
    let span = t1 - t0;
    match decide(PcurveInterval::Forward, Margin::metered(span, rate), band).map_err(|cause| {
        PcurveCertifyError::Escalated {
            check: PcurveCheck::ParamSpan,
            sample: 0,
            cause: cause.erased(),
        }
    })? {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(PcurveCertifyError::IntervalNotForward),
    }
    // No period gate on a wall image: its carrier (a spiric) has its
    // interval held to one period by the edge certificate
    // (`IntervalSpan::Winding`); the minor angle moves at the unit
    // `sense` check 1 decides, so it spans what the carrier does, and
    // the azimuth `u0 + μ·sense·atan2(f, d)` swings under `π` over the
    // whole period (`f > 0` over the two-oval regime).

    // ---- Check 3: the schedule, in metres through the map. ----
    schedule_residuals(
        Record::Verdict,
        pcurve,
        Stations::Computed(t0, t1),
        carrier,
        surface,
        band,
        &mut max_residual,
    )?;

    // ---- Check 4: the between-samples statement, one per image. ----
    //
    // Both arms carry the SAME drift term for the three scalars check 1
    // admitted: the image evaluates `f′` from its stored triple and the
    // carrier evaluates `f` from its own, so a residue in the triple is
    // a residue in `f`, bounded over the whole period by
    //   `|f′ − f| ≤ (|ρ′² − ρ²| + |d′² − d²|) / (f′_min + f_min)`
    // — the `|√A − √B| = |A − B| / (√A + √B)` identity, with
    //   `|ρ′² − ρ²| ≤ (ρ′_max + ρ_max)·(|ΔR| + |Δr|)`  and
    //   `|d′² − d²| ≤ (|d′| + |d|)·|Δd|`.
    // Every factor is exactly zero on a minted image, where the triple
    // is the carrier's own bits, so both statements below are the exact
    // ones their docs claim there and the term is the honest price of a
    // banded gate rather than a bit-equal one.
    let (f_min_i, _) = geom::spiric_f_range(major, minor, offset);
    let (f_min_c, f_max_c) = geom::spiric_f_range(r_major, r_minor, c_offset);
    let rho_sum = (major + minor) + (r_major + r_minor);
    let f_drift = (rho_sum * (d_major.abs() + d_minor.abs())
        + (offset.abs() + c_offset.abs()) * d_offset.abs())
        / (f_min_i + f_min_c);
    let envelope = match *image {
        SpiricImage::Cap { p0, pm, pa } => {
            let Surface::Plane { frame } = *surface else {
                return Err(PcurveCertifyError::UnsupportedChart { chart });
            };
            let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let v_ref = normal.cross(u_ref);
            let lift = |p: Vec2<T>| u_ref * p.x + v_ref * p.y;
            let m_c = a_c.cross(n_c);
            // `S(P(t)) − C(t) = k₀ + (k₁ − m)·f + k₁·(f′ − f) + k₂·sin t`
            // with `k₀`, `k₁`, `k₂` constant vectors — the affine
            // chart carries the carrier's own combination through
            // coefficient by coefficient (variant docs).
            let k0 = (origin + (u_ref * p0.x + v_ref * p0.y)) - (c_c + n_c * c_offset);
            let k1 = lift(pm);
            let k2 = lift(pa) - a_c * r_minor;
            k0.norm() + (k1 - m_c).norm() * f_max_c + k1.norm() * f_drift + k2.norm()
        }
        SpiricImage::Wall { .. } => {
            let Surface::Torus { ring, .. } = *surface else {
                return Err(PcurveCertifyError::UnsupportedChart { chart });
            };
            let chart_minor = ring.minor_radius();
            // The identity's own residue is zero; what is left is the
            // drift check 1 admitted, carried through the two channels
            // it reaches.
            //
            // *Azimuth*: the image's azimuth is `atan2(f′, d′)` and the
            // carrier's radial part has azimuth `atan2(f, d)`; two
            // planar vectors `(f′, d′)`, `(f, d)` subtend an angle at
            // most `(π/2)·|Δ| / min(|·|)` (the `2sin(φ/2) ≥ (2/π)φ`
            // bound on `[0, π]`), and moving a chart point by `δu`
            // moves it by at most `ρ_max·|δu|`.
            //
            // *`sense`, BOTH channels.* A residue `η` in `|sense|`
            // moves the minor angle by at most `η·reach` at
            // `|∂S/∂v| = r`, AND it moves the azimuth: the channel is
            // `u₀ + μ·sense·atan2(f, d)` (`μ = ±1` exactly, the tag's)
            // and `atan2(f, d) ∈ (0, π)` over the whole two-oval
            // regime, so `|δu| ≤ η·π` at the chart's outer arm. The
            // `u` half is what the over-strict `over_lever` gate used
            // to mask — with the door metering the way its dimension
            // asks, the band admits `η` up to `ε/(R + r)` and this term
            // is what keeps the certificate honest over that window.
            //
            // *The chart's own drift* rides in from check 1, already
            // in metres.
            let rho_min = (f_min_i.powi(2) + offset.powi(2))
                .sqrt()
                .min((f_min_c.powi(2) + c_offset.powi(2)).sqrt());
            let d_theta = T::pi() * T::from_f64(0.5) * (f_drift + d_offset.abs()) / rho_min;
            // The chart torus's ball: the farthest a point of it stands
            // from its centre, the arm an angular drift moves it over.
            let arm = crate::ExtentBall::of_covered(surface.cover().as_ref().ok())
                .lever()
                .length();
            arm * d_theta
                + chart_minor * sense_drift * reach
                + arm * sense_drift * T::pi()
                + chart_drift
        }
    };
    // The wall's identity cannot see a whole period of either channel,
    // so the row's placement is its own pair of terms
    // (`placement_terms`); the cap's plane has none to read.
    let placement = placement_terms(pcurve, ImageName::Derived, (t0, t1), carrier, surface, band)?;
    // A bound formed at `T`: a closed form whose wall arm is the lever of the
    // chart torus's extent ball, and whose placement terms are metered by the
    // chart's sup arms.
    let envelope = Held::bound_read(envelope + placement.0 + placement.1);
    let sampled = || largest_sampled_miss(pcurve, (t0, t1), carrier, surface, band);
    let envelope = envelope_verdict(envelope, (placement, sampled), band, || {
        placement_named(placement, band)
    })?;

    Ok(PcurveVerdict::closed(
        CERT_SAMPLES,
        max_residual,
        envelope,
        match image {
            SpiricImage::Cap { .. } => EnvelopeStatement::MapResidualClosedForm,
            SpiricImage::Wall { .. } => EnvelopeStatement::SpiricIdentity,
        },
    ))
}

/// Why a chart kind has no surface-level sup pair — the refusal
/// [`chart_stretch_sup`] answers instead of minting a [`SupSpeed`] it
/// cannot honour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoChartSup {
    /// A cone's azimuth stretch is `|r + v·sin α|`, which grows without
    /// bound down the ruling: no surface-level constant dominates it,
    /// so no `u` component exists to mint. The arm is a function of
    /// the caller's own `v` reach, which is what [`chart_sup_arms_at`]
    /// supplies (`r + v_sup·sin α`). The `v` channel still has an exact
    /// answer and [`chart_stretch_sup_v`] is the door for it.
    ConeAzimuthGrowsWithV,
}

/// **`(sup |S_u|, sup |S_v|)`** — the chart's UPPER stretch bounds:
/// the lever arms that turn a chart-space overshoot into metres, one
/// per chart parameter, valid over the WHOLE chart.
///
/// # What this bounds, and what it must not be used for
///
/// Each component **dominates** the true local stretch everywhere on
/// the chart: `|S_u(u, v)| ≤ arm_u` and `|S_v(u, v)| ≤ arm_v` at
/// every `(u, v)` of the chart's domain. That is what a [`SupSpeed`]
/// asserts, so the kind that cannot honour it **refuses**: a cone has
/// no surface-level azimuth arm and this door answers
/// [`NoChartSup::ConeAzimuthGrowsWithV`] rather than a number. A cone
/// caller goes through [`chart_sup_arms_at`], which supplies
/// `r + v_sup·sin α` from the row's own box, or through
/// [`chart_stretch_sup_v`] for the `v` channel alone, which is exact
/// on every kind.
///
/// Subject to that, the pair is **sup-side by construction and is NOT
/// a lower bound**. Quoting it where an `inf` is wanted is unsound,
/// and the two uses split like this:
///
/// - **ESCAPE metering (sound).** A claim of the form *"this
///   chart-space displacement does not move the point out of the
///   band"* — a spline chart's loop continuity, an azimuth-period
///   headroom. Over-stating the arm inflates the metred displacement,
///   which can only make the in-band verdict HARDER to obtain: the
///   error direction refuses, it never falsely certifies.
/// - **POSITIVE-extent claims (UNSOUND).** A claim of the form *"this
///   chart-space region has definitely-positive model-space extent"*.
///   An over-stated arm inflates the extent and would certify a
///   model-space sliver as definitely positive. That direction needs
///   certified LOWER bounds — [`chart_stretch_inf`] — which are a
///   different derivation behind a different name; nothing here may
///   be read as one.
///
/// A sphere's true azimuth arm is `r·cos v ≤ r`, so quoting `r`
/// **over**-states the escape and can only make an in-band verdict harder —
/// the safe direction, and the same posture the cylinder arm takes
/// exactly. A plane chart's parameters are already metres, so its
/// arms are exactly `(1, 1)` by construction rather than by default.
pub fn chart_stretch_sup<T: SpanLocate>(
    surface: &Surface<T>,
) -> Result<(SupSpeed<T>, SupSpeed<T>), NoChartSup> {
    // [`azimuth_lever`] reads no `v` reach off a cylinder, sphere or
    // torus, the kinds that ask it here.
    let azimuth = || SupSpeed::new(azimuth_lever(surface, T::zero()));
    match *surface {
        // The cone's azimuth arm is the caller's to supply; its `v`
        // channel is answered by [`chart_stretch_sup_v`].
        Surface::Cone(_) => Err(NoChartSup::ConeAzimuthGrowsWithV),
        Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } => {
            Ok((azimuth(), SupSpeed::new(T::one())))
        }
        // The sphere/torus second parameter IS an angle (M6-3): its
        // arm is the polar / meridional radius.
        Surface::Sphere { radius, .. } => Ok((azimuth(), SupSpeed::new(radius.get()))),
        // `√(a² sin² v + c² cos² v)` is at most the greater radius.
        Surface::Spheroid { radii, .. } => Ok((azimuth(), SupSpeed::new(radii.greatest()))),
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            let (_, minor_radius) = surface.revolved_radii();
            Ok((azimuth(), SupSpeed::new(minor_radius)))
        }
        // A described NURBS chart's honest arms are its derivative-net
        // stretch bounds (`sup |S_u|`, `sup |S_v|`) — over-statements
        // of the local stretch, the safe direction exactly as the
        // sphere's.
        //
        // **RATIONAL charts take the same arms since M8-3**, and they
        // must: an arm under-states only in the UNSAFE direction here
        // (its consumers meter escapes: a spline chart's joint gap,
        // `topo::pcurves`' `spline_gap_closes`, and the iso lane's
        // knot-deviation and overshoot terms; a smaller arm makes an
        // escape easier to admit), and before M8-3 the unit arms
        // were harmless only because the iso lane's own rational gate
        // refused before any rational chart reached this function.
        // That gate is gone, so the arm has to be real —
        // `nurbs_stretch_bounds` reads the rational quotient bound
        // (`NurbsSurface::stretch_sup`) for exactly this.
        //
        // The catch-all is SPLIT: an approximating surface's arms are
        // its FIT's derivative-net bounds — the same statement about
        // the same chart. Unit arms would under-state in the unsafe
        // direction here (see the rational note above).
        Surface::Nurbs(ref payload) => Ok(nurbs_stretch_bounds(payload)),
        Surface::Approx(ref a) => Ok(approx_stretch_bounds(surface, a)),
        // A plane chart's parameters are already metres.
        Surface::Plane { .. } => Ok((SupSpeed::new(T::one()), SupSpeed::new(T::one()))),
    }
}

/// **Whether a spline net closes in `channel`**: its first boundary row
/// (column) and its last are one curve at equal parameters, decided at zero
/// distance at `band` (`ChartClosure::UClosed`, `ChartClosure::VClosed`).
/// Asked at each control point of the [`sides_apart`] bound, so a zero is a
/// zero of the curves' distance; two sides whose points agree and whose
/// weights do not are two curves, and leave the net open. One rule for both
/// channels and every reader, so a chart's periods and the channels its
/// images may leave the knot rectangle in cannot drift apart.
///
/// Any other answer is "open", an in-band one included; that fold is
/// `work/pcert/chart-u-period-folds-an-in-band-net-closure-into-no-period.md`'s,
/// for both channels.
pub fn spline_net_closes<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    channel: crate::ChartAxis,
    band: Band,
) -> bool {
    let Some(gaps) = sides_apart(payload, channel) else {
        return false;
    };
    let name = match channel {
        crate::ChartAxis::U => ChartClosure::UClosed,
        crate::ChartAxis::V => ChartClosure::VClosed,
    };
    gaps.into_iter()
        .all(|gap| matches!(decide(name, Margin::of(gap), band), Ok(Sign::Zero)))
}

/// **Whether a spline net is decided open in `channel`**: some control
/// point of its first boundary row (column) stands decided apart from the
/// matching one of its last, at `band` (`ChartClosure::UOpen`,
/// `ChartClosure::VOpen`). Each pair is an attempt at the one question.
///
/// **It reads the net, not the curves its ends draw.** Where the two ends'
/// weights are proportional, points apart are curves apart, and the chart
/// has no period. Under other weights one curve has other control points,
/// and a tube closed that way is called open
/// (`work/parting/a-tube-whose-ends-are-one-curve-on-two-nets-reads-as-open.md`).
///
/// It is not [`spline_net_closes`] denied: a net whose two sides stand in
/// the band of each other is decided neither way, and nor is one whose sides
/// agree in their points and part by their weights. A reader for whom taking
/// a closed channel as open would be wrong asks this one.
pub fn spline_net_opens<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    channel: crate::ChartAxis,
    band: Band,
) -> bool {
    let Some(gaps) = side_gaps(payload, channel) else {
        return false;
    };
    let (name, pair) = match channel {
        crate::ChartAxis::U => (ChartClosure::UOpen, ChartClosure::UClosed),
        crate::ChartAxis::V => (ChartClosure::VOpen, ChartClosure::VClosed),
    };
    let ended = |ending| Ended { ending, report: () };
    let Ok(read) = read_in_turn(name, gaps, |gap| {
        Ok::<_, core::convert::Infallible>(
            decide(pair, Margin::of(gap), band)
                .map_err(|diag| ended(diag.into()))
                .and_then(|sign| match sign {
                    Sign::Positive => Ok(sign),
                    Sign::Zero | Sign::Negative => Err(ended(AttemptEnd::Unread)),
                }),
        )
    });
    read == Ok(Sign::Positive)
}

/// Where a net's two boundary rows (columns) in `channel` are: how many
/// control points each has, the step from one to the next, and from a point of
/// the first to its match in the last. `None` where the net has one row there.
fn sides<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    channel: crate::ChartAxis,
) -> Option<(usize, usize, usize)> {
    let (nu, nv) = payload.control_counts();
    // Rows are stored `u` first: `(iu, iv)` at `iu · nv + iv`.
    match channel {
        crate::ChartAxis::U if nu >= 2 => Some((nv, 1, (nu - 1) * nv)),
        crate::ChartAxis::V if nv >= 2 => Some((nu, nv, nv - 1)),
        crate::ChartAxis::U | crate::ChartAxis::V => None,
    }
}

/// The distance between each control point of a net's first boundary row
/// (column) and the matching one of its last, in `channel`; `None` where
/// the net has one row there.
fn side_gaps<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    channel: crate::ChartAxis,
) -> Option<impl Iterator<Item = T> + '_> {
    let (count, step, across) = sides(payload, channel)?;
    let control = payload.control();
    Some((0..count).map(move |i| control[i * step].distance(control[i * step + across])))
}

/// **How far apart a net's two boundary rows (columns) in `channel` stand,
/// as curves at equal parameters**: at each control point a length, the
/// greatest of them a bound on the distance; `None` where the net has one row
/// there.
///
/// The rows share one basis `N`. With points `P`, `Q` and weights `a`, `b`,
/// and `C` the curve of the points `P` under the weights `b`,
///
/// - the last row is off `C` by a mean of the `Q_j − P_j`, so by the greatest
///   of their lengths at most;
/// - `C` is off the first row by
///   `½ Σ N_j N_k (b_j a_k − a_j b_k)(P_j − P_k)` over
///   `½ Σ N_j N_k (b_j a_k + a_j b_k)`, so by the greatest
///   `|b_j a_k − a_j b_k| / (b_j a_k + a_j b_k) · |P_j − P_k|` at most, over
///   the pairs that share a knot span, whose places are the degree apart at
///   most. With `q = (b_k / b_j)(a_j / a_k)` the share is `|1 − q| / (1 + q)`.
///
/// Each length is its point's own gap and that greatest share of the weights.
/// The share is nought, to a rounding, where the weights are in one
/// proportion, and where the side is one point.
///
/// `q` divides within a side, so a side's own scale cancels and only weights
/// of *one* side can leave the scalar's range. A `q` that overflows gives a
/// share that is no number, which decides nothing, so the net is not closed;
/// one that underflows gives the whole of `|P_j − P_k|`. A quotient that lost
/// digits below the least normal number needs a factor past the greatest to
/// bring `q` near one, so no torn side reads as a small share.
///
/// Of a weight that is an interval the share encloses every member's, so a
/// net closes only where each member's seam does.
pub(crate) fn sides_apart<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    channel: crate::ChartAxis,
) -> Option<Vec<T>> {
    let (count, step, across) = sides(payload, channel)?;
    let gaps = side_gaps(payload, channel)?;
    let (control, weights) = (payload.control(), payload.held_weights());
    let pair = |j: usize| (weights[j * step], weights[j * step + across]);
    // Weights that are one number each side leave no share, and the points'
    // gaps are read as they are.
    if (0..count).all(|j| geom_core::is_exact_zero(pair(j).0 - pair(j).1)) {
        return Some(gaps.collect());
    }
    let degree = match channel {
        crate::ChartAxis::U => payload.knot_values_v().degree(),
        crate::ChartAxis::V => payload.knot_values_u().degree(),
    };
    let share = (0..count)
        .flat_map(|j| (j + 1..count.min(j + degree + 1)).map(move |k| (j, k)))
        .map(|(j, k)| {
            let ((aj, bj), (ak, bk)) = (pair(j), pair(k));
            let q = (bk / bj) * (aj / ak);
            (T::one() - q).abs() / (T::one() + q) * control[j * step].distance(control[k * step])
        })
        .fold(T::zero(), |most, share| most.max(share));
    Some(gaps.map(|gap| gap + share).collect())
}

/// The SECOND component of [`chart_stretch_sup`] alone — `sup |S_v|`,
/// which every described chart kind has, the cone included.
///
/// [`chart_stretch_sup`] refuses the cone over the `u` channel only: a
/// cone's `v` is a SLANT LENGTH along the ruling, so `|S_v| = 1`
/// exactly, everywhere. The tag is minted here because here it is
/// true. Every other kind answers the pair's second component, which
/// is where that answer lives.
///
/// The direction argument is [`chart_stretch_sup`]'s in every
/// respect: this is the escape side, unsafe for a positive-extent
/// claim.
///
pub fn chart_stretch_sup_v<T: SpanLocate>(surface: &Surface<T>) -> SupSpeed<T> {
    match chart_stretch_sup(surface) {
        Ok((_, v)) => v,
        Err(NoChartSup::ConeAzimuthGrowsWithV) => SupSpeed::new(T::one()),
    }
}

/// [`chart_stretch_sup`] over a chart window — the door that can answer
/// the refusal the surface-level one cannot: the cone's azimuth arm
/// becomes `r + v_sup·sin α`, with `v_sup` the window's `|v|` reach
/// (dominating the local arm everywhere in the window — the safe
/// direction); every other kind answers as [`chart_stretch_sup`], a
/// sup over the whole chart and so over any window of it.
pub fn chart_sup_arms_at<T: SpanLocate>(
    surface: &Surface<T>,
    window: &ChartWindow<T>,
) -> (SupSpeed<T>, SupSpeed<T>) {
    chart_sup_arms_over(surface, || window.v_reach())
}

/// [`chart_sup_arms_at`] for a caller whose `|v|` sup is not one
/// window's reach; `v_sup` is read on a cone only.
fn chart_sup_arms_over<T: SpanLocate>(
    surface: &Surface<T>,
    v_sup: impl FnOnce() -> T,
) -> (SupSpeed<T>, SupSpeed<T>) {
    match chart_stretch_sup(surface) {
        Ok(pair) => pair,
        Err(NoChartSup::ConeAzimuthGrowsWithV) => (
            SupSpeed::new(azimuth_lever(surface, v_sup())),
            SupSpeed::new(T::one()),
        ),
    }
}

/// **What bounds a screw's wall's partials**, read on one of its spans
/// ([`geom::surfaces::screw_fit::ScrewNet::stretch`]) for all of them; `None` on another
/// approximating surface. A wall whose net does not read as its screw's is
/// reported.
fn screw_stretch<T: SpanLocate>(
    surface: &Surface<T>,
    a: &geom::ApproxSurface<T>,
) -> Option<geom::surfaces::screw_fit::WallStretch> {
    a.screw()?;
    let read = a.screw_net().and_then(|net| net.stretch());
    if read.is_none() {
        geom::surfaces::screw::screw_took_general_route(surface, "the stretch of a chart");
    }
    read
}

/// A spline chart's net, and the sups of its partials
/// ([`stretched_chart`]).
pub(crate) type StretchedChart<'a, T> = (&'a geom::NurbsSurface<T>, (SupSpeedEnds, SupSpeedEnds));

/// A spline surface's chart with its [`chart_stretch_ends`]; `None` on an
/// analytic one.
pub(crate) fn stretched_chart<T: Decide>(surface: &Surface<T>) -> Option<StretchedChart<'_, T>> {
    Some((surface.spline_chart()?, chart_stretch_ends(surface)?))
}

/// [`stretch_ends`] of a spline surface's chart, a screw's wall's read off
/// one of its spans as [`chart_stretch_sup`] reads it; `None` on an analytic
/// one.
#[must_use]
pub fn chart_stretch_ends<T: Decide>(surface: &Surface<T>) -> Option<(SupSpeedEnds, SupSpeedEnds)> {
    surface.spline_chart()?;
    let (u, v) = chart_stretch_sup(surface).ok()?;
    Some((SupSpeedEnds::of(u), SupSpeedEnds::of(v)))
}

/// [`nurbs_stretch_bounds`] of an approximating surface's fit.
fn approx_stretch_bounds<T: SpanLocate>(
    surface: &Surface<T>,
    a: &geom::ApproxSurface<T>,
) -> (SupSpeed<T>, SupSpeed<T>) {
    screw_stretch(surface, a).map_or_else(
        || nurbs_stretch_bounds(a.fit()),
        |read| {
            // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — a bound: the
            // most that a wall's partials are, certified over one span
            (
                SupSpeed::new(T::from_f64(read.sup.0)),
                SupSpeed::new(T::from_f64(read.sup.1)),
            )
        },
    )
}

/// `(sup |S_u|, sup |S_v|)` bounds for a NURBS chart — **rational
/// nets included** — read off the chart's own statement,
/// [`geom::NurbsSurface::stretch_sup`] (the quotient bound on the
/// dyadic pieces of each nonempty cell). One door for the whole file: [`chart_stretch_inf`]'s sup
/// components read the same call, so `chart_stretch_sup(s).0` and
/// `chart_stretch_inf(s).sup_u` are one computation by construction
/// (`chart_stretch_inf`'s spline arm calls this function).
fn nurbs_stretch_bounds<T: Real>(s: &geom::NurbsSurface<T>) -> (SupSpeed<T>, SupSpeed<T>) {
    s.stretch_sup()
}

/// `(sup |S_u|, sup |S_v|)` of a spline chart, each by its ends over the
/// box ([`SupSpeedEnds`]): what meters a slack or a gap on it. It reads the
/// chart's own statement, as [`chart_stretch_sup`] does.
#[must_use]
pub fn stretch_ends<T: Decide>(s: &geom::NurbsSurface<T>) -> (SupSpeedEnds, SupSpeedEnds) {
    let (u, v) = nurbs_stretch_bounds(s);
    (SupSpeedEnds::of(u), SupSpeedEnds::of(v))
}

/// A span in a chart's parameter, crossed to metres by a rate that is a
/// bound: a bound itself, for an envelope to add.
fn metered_slack<T: Real>(span: T, rate: SupSpeedEnds) -> Held<T> {
    Held::read(span) * Held::bound(rate.greatest().get())
}

/// The INF-side reading of a spline chart's derivative nets — the
/// certified quantities a positive-extent claim needs, where
/// [`chart_stretch_sup`] is the escape side's single sup pair.
///
/// See [`chart_stretch_inf`] for what each field bounds and for the
/// assembly a caller owes before using them as lever arms.
#[derive(Clone, Copy, Debug)]
pub struct ChartStretchInf<T> {
    /// A certified lower bound on `|S_u|` over the WHOLE chart, or
    /// exactly zero when none is certified (the derivative net
    /// crosses zero — a fold, a collapsed row, a stationary column).
    pub inf_u: T,
    /// The same for `|S_v|`.
    pub inf_v: T,
    /// `sup |S_u|` — [`chart_stretch_sup`]'s first component, carried
    /// here so the assembly reads one consistent pair of brackets.
    pub sup_u: T,
    /// The same for `|S_v|`.
    pub sup_v: T,
    /// A certified lower bound on the AREA element `|S_u × S_v|`, or
    /// exactly zero when none is certified. This is the term that
    /// knows about skew: two nearly-parallel derivative columns have
    /// large norms and a vanishing cross product.
    pub area_inf: T,
}

/// **The certified LOWER stretch reading of a chart** — the direction
/// [`chart_stretch_sup`] is explicitly not, for the claims it is
/// explicitly unsafe for.
///
/// # The floors, read per piece
///
/// A derivative's norm is not bounded below by its smallest control
/// difference (a net whose columns cancel has combinations of every
/// norm down to zero), so the inf is read **along a direction, per
/// piece**: on each exact dyadic piece of each nonempty cell, `S_u` is
/// a convex combination of its coefficient ratios `a_k/b_k`
/// (`N_u/W²` raised to one degree), so for the unit `d` of the piece's
/// `Σ a_k`, `‖S_u‖ ≥ S_u·d ≥ min_k (a_k·d)/b_k`
/// ([`geom::NurbsSurface::stretch_floor`]; the proof is
/// `geom_core::spline::derivative`'s). Each piece picks its own `d`, so
/// a chart that turns — a rational half-cylinder — reads positive where
/// one direction for the whole chart would read zero. A **zero-crossing
/// net** — a wall with a fold — has some ratio on the far side of its
/// piece's `d`, or no direction at all, and gets exactly zero. That zero
/// is the honest answer and the caller must refuse on it: no positive
/// bound is invented for a net whose derivative genuinely vanishes.
///
/// `area_inf` is the same read of the area element
/// `S_u × S_v = M̃/W³` ([`geom::NurbsSurface::area_floor`]). A chart
/// whose two derivative directions can align somewhere gets zero here
/// even though both per-axis infs are healthy — which is exactly the
/// case the per-axis pair alone cannot see.
///
/// # The assembly a caller owes: per-axis infs are not lever arms
///
/// A chart is not required to be orthogonal, and on a skew chart the
/// two per-axis infs do **not** lower-bound the metric: `S_u du` and
/// `S_v dv` can partially cancel, so a chart displacement can be
/// shorter in metres than either axis' inf suggests. What lower-bounds
/// the metric is the Jacobian's **smallest singular value**, and these
/// five numbers bound it. Normalize the chart by the per-axis infs
/// (`ũ = u·inf_u`, `ṽ = v·inf_v`) so the question is scale-free, and
/// for the normalized Gram matrix write
///
/// ```text
/// T = (sup_u/inf_u)² + (sup_v/inf_v)²      ≥ trace
/// D = (area_inf/(inf_u·inf_v))²            ≤ det
/// λ_min ≥ 2D / (T + √(T² − 4D))            (the stable form of
///                                           (T − √(T²−4D))/2)
/// ```
///
/// — valid because `λ_min` of a 2×2 SPD matrix decreases in the trace
/// and increases in the determinant, so a sup trace with an inf
/// determinant is the conservative corner. The lever arms are then
/// `(inf_u·ρ, inf_v·ρ)` with `ρ = √λ_min ≤ 1`, and on an ORTHOGONAL
/// chart of constant stretch `ρ` is exactly 1, so the arms are the
/// per-axis infs verbatim — anisotropy included.
///
/// The assembly is left to the caller deliberately: its divisions are
/// only well-conditioned once `inf_u` and `inf_v` are **definitely**
/// positive, which is a band question this function has no band to
/// ask.
///
/// # Which scalar makes this rigorous
///
/// Every step above is floating point, and at `f64` every step rounds
/// to **nearest**: the answer is a lower bound *up to a few ulps*,
/// not a below-rounded one, so a value that is a bound in exact
/// arithmetic can come back a fraction of an ulp high. That is
/// immaterial against a band whose tightest setting is 1e-12 against
/// arms of order 1, and it is not an argument. Under the **interval
/// scalar** every step rounds outward and the returned bracket's
/// floor is a genuine certified lower bound — which is the lane a
/// caller leaning on these numbers should ask for, and the reason
/// the caller reads the FLOOR rather than the bracket.
///
/// Analytic charts do not come through here: every one of them is
/// orthogonal by construction with a closed-form inf, and their arms
/// are window-dependent besides. The tree's other inf-side surface
/// bound, `offset_meters`' `‖S_u × S_v‖` floor, is `f64`-only and
/// reads `patch_bound`'s per-cell hulls, so it is a sharper answer to
/// a narrower question and not reusable here.
pub fn chart_stretch_inf<T: SpanLocate>(surface: &Surface<T>) -> ChartStretchInf<T> {
    let zero = ChartStretchInf {
        inf_u: T::zero(),
        inf_v: T::zero(),
        sup_u: T::zero(),
        sup_v: T::zero(),
        area_inf: T::zero(),
    };
    match *surface {
        Surface::Nurbs(ref payload) => nurbs_stretch_inf(payload),
        Surface::Approx(ref a) => match screw_stretch(surface, a) {
            Some(read) => {
                let sup = approx_stretch_bounds(surface, a);
                let (sup_u, sup_v) = (sup.0.get(), sup.1.get());
                // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — a bound:
                // the least that a wall's partials and area element are, certified over one span
                let least = [read.inf.0, read.inf.1, read.area_inf].map(T::from_f64);
                ChartStretchInf {
                    inf_u: clamped_floor(least[0], sup_u),
                    inf_v: clamped_floor(least[1], sup_v),
                    sup_u,
                    sup_v,
                    area_inf: clamped_floor(least[2], sup_u * sup_v),
                }
            }
            None => nurbs_stretch_inf(a.fit()),
        },
        // The analytic charts' infs are closed-form and window-
        // dependent; this door answers about derivative NETS only, and
        // an all-zero reading is the refusing answer, never a claim.
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Torus { .. }
        | Surface::Spindle { .. } => zero,
    }
}

/// A signed floor of a norm, clamped to `[0, cap]`: a negative floor (a
/// piece straddling its own direction) clamps to zero, and a poison one
/// — a piece whose numerator cancels outright, or a refused statement —
/// is exactly zero. The cap is a sup of the same quantity, so a reading
/// can never leak an inflated arm.
fn clamped_floor<T: Real>(floor: T, cap: T) -> T {
    if floor.is_poison() {
        T::zero()
    } else {
        floor.max(T::zero()).min(cap)
    }
}

/// [`chart_stretch_inf`]'s spline arm — the derivation lives there.
fn nurbs_stretch_inf<T: Real>(s: &geom::NurbsSurface<T>) -> ChartStretchInf<T> {
    let (sup_u, sup_v) = nurbs_stretch_bounds(s);
    let (sup_u, sup_v) = (sup_u.get(), sup_v.get());
    ChartStretchInf {
        inf_u: clamped_floor(s.stretch_floor(true), sup_u),
        inf_v: clamped_floor(s.stretch_floor(false), sup_v),
        sup_u,
        sup_v,
        area_inf: clamped_floor(s.area_floor(), sup_u * sup_v),
    }
}

/// **The stations check 3 reads**: the shared schedule's samples.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Stations<T> {
    /// [`sample_param`] over `[t0, t1]`, computed at the scalar.
    Computed(T, T),
    /// The ends as held, every other station the `f64` schedule over
    /// `domain` entered as the point it is
    /// ([`crate::certify::held_station`]): at an enclosure scalar the
    /// image and the carrier are read at one point, so the read's
    /// width is their evaluation's and not the station's arithmetic
    /// taken twice through a steep map.
    Held {
        /// The span's `f64` ends. The caller passes them in the order of
        /// `held`; the stated route's are the sorted outer ends of a span
        /// already decided forward ([`stated::EdgeSpan`]).
        domain: (f64, f64),
        /// The span's ends at the scalar.
        held: (T, T),
    },
}

impl<T: Real> Stations<T> {
    /// Station `i` of [`CERT_SAMPLES`].
    fn at(self, i: u32) -> T {
        match self {
            Self::Computed(t0, t1) => sample_param(t0, t1, i),
            Self::Held { domain, held } => {
                crate::certify::held_station(domain, held, i, CERT_SAMPLES)
            }
        }
    }
}

/// Check 3 for every lane: `|S(P(tᵢ)) − C(tᵢ)|` at the shared
/// schedule's `stations`, in metres through the map, recorded as
/// `record` says: a verdict on every lane whose statement it is part
/// of, and the cross-check of check 4's closed form on a harmonic row.
fn schedule_residuals<T: Decide>(
    record: Record,
    pcurve: &Pcurve<T>,
    stations: Stations<T>,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    max_residual: &mut T,
) -> Result<(), PcurveCertifyError> {
    let miss = |t| station_miss(pcurve, t, carrier, surface, band);
    schedule_misses(record, stations, miss, band, max_residual)
}

/// [`schedule_residuals`], a station's miss `miss`.
fn schedule_misses<T: Decide>(
    record: Record,
    stations: Stations<T>,
    miss: impl Fn(T) -> T,
    band: Band,
    max_residual: &mut T,
) -> Result<(), PcurveCertifyError> {
    for i in 0..CERT_SAMPLES {
        check_residual_as(
            record,
            EnvelopeRead::MapResidual,
            PcurveCheck::MapResidual,
            i,
            Margin::of(miss(stations.at(i))),
            band,
            max_residual,
        )?;
    }
    Ok(())
}

/// `|S(P(t)) − C(t)|` at the station `t`, in metres through the map.
fn station_miss<T: Decide>(
    pcurve: &Pcurve<T>,
    t: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> T {
    let chart_point = pcurve.eval(t);
    let mapped = match pcurve {
        // A net's image runs in the chart's cover, past a seam too.
        Pcurve::Fitted(_) | Pcurve::General(_) => {
            crate::chart_cover::eval_in_cover(surface, chart_point, band)
        }
        // An analytic chart's map is periodic, and an iso lane holds
        // its image to the knot domain.
        Pcurve::Harmonic { .. }
        | Pcurve::FocalSection(_)
        | Pcurve::Spiric { .. }
        | Pcurve::IsoLine { .. }
        | Pcurve::IsoArc { .. }
        | Pcurve::Projected(_) => surface.eval(chart_point.x, chart_point.y),
    };
    mapped.distance(carrier.eval(t))
}

/// **The largest of the row's residuals at the schedule's stations**, for
/// [`envelope_verdict`]: a miss measured, and so no more than the row's. A
/// station that reads poison measures nothing.
fn largest_sampled_miss<T: Decide>(
    pcurve: &Pcurve<T>,
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> T {
    let stations = Stations::Computed(t0, t1);
    (0..CERT_SAMPLES)
        .map(|i| station_miss(pcurve, stations.at(i), carrier, surface, band))
        .filter(|miss| !miss.is_poison())
        .fold(T::zero(), T::max)
}

/// **An escape's positive part**: `max(gap, 0)`, the one home of the
/// one-sided containment gates in this file (the iso rows'
/// `IsoImageRead::Domain`).
/// Containment is one-sided: a box or a parameter inside its bound by
/// any amount is contained, and the clearance between two conservative
/// boxes is nothing built, so only the escape is decided against the
/// band. NaN propagates ([`Real::max`]).
///
/// Metered through an infinite sup arm (a sup whose quotient
/// overflows, or a weight a refinement rounded to zero), a contained
/// gap is `0·∞ = NaN` and refuses, fail-loud
/// (`escape_tests::a_contained_gap_through_an_infinite_arm_refuses`).
///
/// **An escape is a term of a bound only where the gap is not shown to be
/// closed.** Shown below zero it is zero at every member of a box, and is
/// written so: `max(gap, 0)` of a gap that holds a solved parameter (where a
/// plane cuts an edge) is zero by its value alone, and beside a hull that is
/// zero by its expression alone the sum would be shown zero by neither. The
/// pick is off the record, since both are the one number (ledger row F98).
fn escape<T: Decide>(gap: T) -> T {
    use geom_core::k_stats::{Pick, respell};
    match respell(IsoImageRead::Inside, Margin::of(gap), "F98") {
        Pick::Negative => T::zero(),
        Pick::Positive | Pick::Tie => gap.max(T::zero()),
    }
}

/// How far the farthest of `points` leaves `[lo, hi]`, each end's gap an
/// [`escape`] of its own: a point at one end ties there, and must not keep
/// the room at the other from being shown.
fn leaves<T: Decide>((lo, hi): (T, T), points: [T; 2]) -> T {
    points
        .into_iter()
        .flat_map(|p| [lo - p, p - hi])
        .fold(T::zero(), |far, gap| far.max(escape(gap)))
}

/// **The fitted lane's four checks** (M6-2), in the same fixed order as
/// the closed-form lane's — what differs is check 1's admission rule
/// and check 4's mechanism.
///
/// 1. **Lane**: a SPLINE chart. An analytic chart holds no fitted
///    image: its image of a carrier with no closed form is the
///    projected one. The carrier's kind decides nothing here.
/// 2. **Interval**: the same forward-span check.
/// 3. **Schedule**: identical, and shared code.
/// 4. **Envelope**: the hull bound on `|S(P(t)) − C(t)|` over the
///    image's domain, by the tensor composite against this chart alone
///    ([`EnvelopeStatement::MapResidualComposite`]), derived here at
///    rest wherever the row's support has moved
///    ([`PcurveCache::recertify`]). A spline carrier enters as its
///    own net, a closed-form one as its enclosing net
///    (`crate::carrier_net`). The row reads no mate surface: an
///    intersection carrier's uniqueness tube is the edge's certificate
///    (C2). `lane` is the fitted door that derives it.
///
/// Checks 1–3 are [`fitted_defects`], which reads no door, so a
/// defective image draws the same refusal at every scalar; a pass that
/// holds no lane runs them through [`fitted_refusal_without_lane`].
/// The net a fitted-lane row draws ([`Pcurve::net`]); the lane's
/// checks are handed only the two net arms.
fn fitted_net<T: Real>(pcurve: &Pcurve<T>) -> &Arc<NurbsCurve2<T>> {
    let Some(net) = pcurve.net() else {
        unreachable!("the fitted lane's checks are handed a fitted or a general image")
    };
    net
}

pub(crate) fn run_fitted_checks<T: geom_core::Certifies>(
    pcurve: &Pcurve<T>,
    span: (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
    lane: crate::FittedLane<T>,
) -> Result<PcurveVerdict<T>, PcurveCertifyError> {
    // Which channels the chart closes in: asked once for the row, whether or
    // not the image leaves its rectangle, since that can turn on a rounding.
    let closure = NetClosure::of_surface(surface, band);
    let max_residual = fitted_defects(pcurve, span, carrier, (surface, closure), band)?;
    let image = fitted_net(pcurve);
    // ---- Check 4: the envelope, RE-DERIVED. ----
    let hull_sup = Held::bound(lane.fitted_certificate(
        carrier,
        image,
        FittedChart::Spline(surface, closure),
        span,
        band,
    )?);
    // The envelope is banded exactly as the closed-form lane's is, and
    // for the same reason: a certificate whose own bound exceeds ε is
    // not a certificate. It is NOT folded into `max_residual` (the
    // sampled max and the sup bound stay separate statements).
    // The bound reads the chart in its cover, where every copy of the image
    // is one curve, so it cannot see which copy the row is.
    let [off_u, off_v] = crate::chart_cover::off_placement(image, span, surface, closure);
    let envelope = hull_verdict(hull_sup, (off_u, off_v), band)?;
    for (off, term) in [
        (off_u, EnvelopeTerm::FidelityU),
        (off_v, EnvelopeTerm::FidelityV),
    ] {
        let check = PcurveCheck::EnvelopeTerm(term);
        match decide(EnvelopeRead::Envelope, Margin::of(off), band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => {
                return Err(PcurveCertifyError::ResidualExceeded { check, sample: 0 });
            }
            Err(cause) => {
                return Err(PcurveCertifyError::Escalated {
                    check,
                    sample: 0,
                    cause: cause.erased(),
                });
            }
        }
    }

    Ok(PcurveVerdict::closed(
        CERT_SAMPLES,
        max_residual,
        envelope,
        EnvelopeStatement::MapResidualComposite,
    ))
}

/// **What a fitted or general row refuses at a scalar that holds no
/// fitted lane**: its own defect where checks 1–3 find one
/// ([`fitted_defects`]), and [`PcurveCertifyError::FittedLaneUnsupported`]
/// where they find none, check 4 being the lane's. The checks decide as
/// they do with a lane and their decisions are kept out of the verdict
/// log (ledger row F47): no certificate is stated here, so no verdict
/// of one is recorded.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F47): checks 1-3 of the fitted lane at a scalar that holds none, where no certificate is stated and the row is refused whatever they read"
)]
pub(crate) fn fitted_refusal_without_lane<T: Decide>(
    pcurve: &Pcurve<T>,
    span: (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> PcurveCertifyError {
    let defects = geom_core::k_stats::unlogged("F47", || {
        let closure = NetClosure::of_surface(surface, band);
        fitted_defects(pcurve, span, carrier, (surface, closure), band)
    });
    match defects {
        Err(defect) => defect,
        Ok(_) => PcurveCertifyError::FittedLaneUnsupported { scalar: T::NAME },
    }
}

/// **Checks 1–3 of the fitted lane**, and the greatest sample residual
/// they read: the chart is a spline chart and no placeholder, the span
/// runs forward, and the image meets its carrier at the shared
/// schedule's stations. Each evaluates and decides at `T`; none reads a
/// bracket and none builds a certificate.
fn fitted_defects<T: Decide>(
    pcurve: &Pcurve<T>,
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    (surface, closure): (&Surface<T>, NetClosure),
    band: Band,
) -> Result<T, PcurveCertifyError> {
    // ---- Check 1: the lane. ----
    if crate::edge_nurbs::is_analytic(surface) {
        return Err(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::of(pcurve),
            why: "an analytic chart holds no fitted-grade image: its image of a carrier \
                  with no closed form is the projected one",
        });
    }
    // ---- Check 2: the parameter interval, metered into metres. ----
    let span = t1 - t0;
    // The span crosses to model space through the carrier kind's own
    // metric rate, gated definitely-positive first so a collapsed or
    // poison meter can never fabricate a forward verdict.
    let span_escalated = |cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::ParamSpan,
        sample: 0,
        cause,
    };
    let rate = param_rate_gate(carrier, band).map_err(span_escalated)?;
    match decide(PcurveInterval::Forward, Margin::metered(span, rate), band)
        .map_err(|e| span_escalated(e.erased()))?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(PcurveCertifyError::IntervalNotForward),
    }

    // ---- Check 3: the schedule, in metres through the map. ----
    let mut max_residual = T::zero();
    // A net's image runs in the chart's cover, past a seam too.
    let miss = |t| {
        crate::chart_cover::eval_closed(surface, pcurve.eval(t), closure, band)
            .distance(carrier.eval(t))
    };
    let stations = Stations::Computed(t0, t1);
    schedule_misses(Record::Verdict, stations, miss, band, &mut max_residual)?;
    Ok(max_residual)
}

/// The arc-rim class' sub-arc in the scalar, and its one decided
/// margin: the ONE spelling of `h = angle / spans` and `cos(h/2)`, which
/// both the margin and `Ĉ`'s tangent points read.
struct ArcRimWeight<T> {
    /// The sub-arc angle `h`.
    h: T,
    /// `sin(h/2)`, which [`arc_rim_weight_miss`] reads.
    sin_half: T,
    /// `cos(h/2)`, the rational-quadratic arc's interior weight.
    cos_half: T,
    /// The chart column's held interior weight `w` (its second, the
    /// first sub-arc's; the pattern check has read every other as `1`
    /// or this one on the value channel) less `cos(h/2)`. A column
    /// built over the same angle as the circle, in the scalar, is
    /// `w − w`: at `Sym` a symbolic Zero, which the weight held as an
    /// `f64` constant (`from_f64` of its value) is not. Poison for a
    /// column with fewer than three weights.
    margin: T,
}

/// **The arc pattern's interior weight at unit end weight**: the
/// column's first sub-arc's [`arc_rim_normal_weight`]. `None` for a
/// column with fewer than three weights.
fn arc_rim_ratio<T: Real>(column: &NurbsCurve3<T>) -> Option<T> {
    match column.held_weights().get(..3)? {
        &[w0, w1, w2] => Some(arc_rim_normal_weight(w0, w1, w2)),
        _ => None,
    }
}

/// **A sub-arc's interior weight at unit end weights**, `w₁/√(w₀·w₂)`:
/// a rational quadratic is the same curve under one positive scale of
/// its weights and under a Möbius change of its parameter, which
/// together take `w₀, w₁, w₂` to `1, w₁/√(w₀·w₂), 1`. Where the two end
/// weights are one value it is `w₁/w₀`, which keeps a held pattern's
/// weight a symbolic identity at `Sym`.
pub(crate) fn arc_rim_normal_weight<T: Real>(w0: T, w1: T, w2: T) -> T {
    if geom_core::is_exact_zero(w0 - w2) {
        w1 / w0
    } else {
        w1 / (w0 * w2).sqrt()
    }
}

/// **A column's held weights at its sub-arc joints**: its even-indexed
/// control points, an arc rim image's `ends` where they are not
/// [`one_value`].
pub(crate) fn joint_weights<T: Real>(column: &NurbsCurve3<T>) -> Vec<T> {
    column.held_weights().iter().step_by(2).copied().collect()
}

/// **Whether held weights are one value**: each equal to the first,
/// read as structure ([`geom_core::is_exact_zero`] of the difference).
/// Of weights that are numbers this is their own equality, on the value
/// channel at `Sym`. Of a weight that is not one it is `false`, whatever
/// the others are, and the row is read by the ends it states.
pub(crate) fn one_value<T: Real>(weights: &[T]) -> bool {
    weights
        .split_first()
        .is_none_or(|(&first, rest)| rest.iter().all(|&w| geom_core::is_exact_zero(w - first)))
}

/// **A sub-arc's Möbius ratio** `λ = √(a/b)` between the end weights `a`
/// at its start and `b` at its end ([`Pcurve::IsoArc`]'s `ends`): the
/// chart parameter is `λs / (λs + 1 − s)` of the standard one, whose
/// rate against it lies between `λ` and `1/λ`.
#[must_use]
pub fn iso_arc_skew<T: Real>(a: T, b: T) -> T {
    (a / b).sqrt()
}

/// **Where the angle `phi` from a sub-arc's middle lies in its knot span**,
/// in the span's own `[0, 1]`, and the denominator of that place in the
/// standard one: `λs / (λs + 1 − s)`, `λ` the span's [`iso_arc_skew`]
/// (`skew`, `None` at one end weight, where it is `s` over 1) and `s`
/// [`crate::edge_nurbs::sub_arc_fraction_at_angle`].
pub(crate) fn sub_arc_place<T: Real>(phi: T, tan_q: T, skew: Option<T>) -> (T, T) {
    let s = crate::edge_nurbs::sub_arc_fraction_at_angle(phi, tan_q);
    skew.map_or((s, T::one()), |skew| {
        let under = skew * s + T::one() - s;
        (skew * s / under, under)
    })
}

fn arc_rim_weight<T: SpanLocate>(
    column: &NurbsCurve3<T>,
    angle: T,
    spans: usize,
) -> ArcRimWeight<T> {
    let h = angle / T::integer(spans);
    let (sin_half, cos_half) = (h * T::from_f64(0.5)).sin_cos();
    let margin = match arc_rim_ratio(column) {
        Some(w) => w - cos_half,
        None => T::from_f64(f64::NAN),
    };
    ArcRimWeight {
        h,
        sin_half,
        cos_half,
        margin,
    }
}

/// **The miss a sub-arc's weight error costs**: a sup bound on
/// `|Ĉ_w(s) − Ĉ_c(s)|` over the sub-arc, where `Ĉ_w` is the sub-arc of
/// radius `R` and half-angle `α = h/2` built at normalized interior
/// weight `w` and `Ĉ_c` the circle's own, `c = cos α`, both read at one
/// parameter `s`. That is the arc-rim certificate's third term: the map
/// places `C(t)` at `Ĉ_c(g(t))`, while the chart's column is `Ĉ_w`. A
/// Möbius change of parameter that depends on the end weights alone
/// moves both curves alike, so the bound holds at any held end weights.
///
/// Both curves lie on the segment from `Q(s)`, the end points' weighted
/// mean, to the tangent point `P₁`, at fractions `bw/(a + bw)` and
/// `bc/(a + bc)` (`a = (1−s)² + s²`, `b = 2s(1−s)`). With `v = (2s−1)²`
/// the miss is exactly
///
/// ```text
/// R·|w − c|·sin α·(1 − v)·√(tan²α·(1 + v)² + 4v)
///   / (((1 + w) + v(1 − w))·((1 + c) + v(1 − c)))
/// ```
///
/// radial at the middle (`v = 0`, `R·|w − c|·(1 − c²)/(c(1 + w)(1 + c))`)
/// and mostly tangential off it on a short sub-arc. Over `v ∈ [0, 1]`,
/// `(1 − v)²(1 + v)² ≤ 1`, `v(1 − v)² ≤ 4/27` and each factor below is at
/// least `1 + min(x, 1)` for a positive weight `x`, so
///
/// ```text
/// miss ≤ R·|w − c|·sin α·√(tan²α + 16/27) / ((1 + min(w, 1))·(1 + min(c, 1)))
/// ```
///
/// within 13% of the sup at every `α` (`scripts/oracles/iso_arc_weight_miss_mpmath.py`).
/// It grows as `1/c`: under the radius alone up to a sub-arc of about
/// 129°, over it past that. Where the scalar reads `c ≤ 0` there is no
/// positive-weight arc to compare: the lever is the `f64` infinity,
/// which at `f64` refuses the envelope and at `Interval` is no interval,
/// so the envelope escalates (an Interval `c` straddling zero hulls in
/// that same arm and escalates too). A computed `c` just above zero is
/// charged through its finite lever: `h = π` in `f64` reads
/// `c = 6·10⁻¹⁷`.
fn arc_rim_weight_miss<T: Real>(radius: T, sin_half: T, cos_half: T, w: T) -> T {
    let one = T::one();
    #[cfg(test)]
    let tangent = if mutants::arc_rim_tangent_under() {
        T::from_f64(12.0 / 27.0)
    } else {
        T::from_f64(16.0 / 27.0)
    };
    #[cfg(not(test))]
    let tangent = T::from_f64(16.0 / 27.0);
    let lever = sin_half * (sin_half.powi(2) + tangent * cos_half.powi(2)).sqrt()
        / (cos_half * (one + w.min(one)) * (one + cos_half.min(one)));
    radius * (w - cos_half).abs() * cos_half.select_le_zero(T::from_f64(f64::INFINITY), lever)
}

/// **The turn a chart column's arc weight states**: `m` sub-arcs of
/// `h = 2·acos(w)` each, `w` the column's first sub-arc's interior
/// weight at unit end weights, `w₁/√(w₀·w₂)` (`w₁/w₀` where the two end
/// weights are one value). The inverse of [`arc_rim_weight`]'s
/// `w = cos(h/2)`, read by the arc rim's measured image
/// (`edge_nurbs::arc_rim_measured`). `None` for a column with fewer
/// than three weights, or whose weight is not decided below 1: a
/// polynomial column (`w = 1`) states no turn.
pub(crate) fn arc_rim_turn<T: Decide>(
    column: &NurbsCurve3<T>,
    spans: usize,
    band: Band,
) -> Option<T> {
    let w = arc_rim_ratio(column)?;
    match decide(IsoImageRead::ArcWeight, Margin::of(T::one() - w), band) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero | Sign::Negative) | Err(_) => return None,
    }
    let m = T::integer(spans);
    Some(T::from_f64(2.0) * w.acos() * m)
}

/// **An arc rim's sub-arc count**: one per span of its `breaks`.
#[must_use]
pub fn iso_arc_spans(breaks: &KnotVector) -> usize {
    breaks.control_count().saturating_sub(1)
}

/// **Whether the span `[t0, t1]` lies decidedly inside an arc rim's arc**
/// `[start, start + angle]`, for every member of each end: where the
/// chart parameter `g` is the arc's own monotone map, not clamped.
pub(crate) fn iso_arc_inside<T: SpanLocate>((t0, t1): (T, T), start: T, angle: T) -> bool {
    match (
        t0.structure_ends().map(geom_core::Ends::pair),
        t1.structure_ends().map(geom_core::Ends::pair),
        start.structure_ends().map(geom_core::Ends::pair),
        (start + angle).structure_ends().map(geom_core::Ends::pair),
    ) {
        (Some((a, _)), Some((_, b)), Some((_, s0)), Some((s1, _))) => a >= s0 && b <= s1,
        _ => false,
    }
}

/// **The ARC-RIM iso class** (M8-3) — certification of a
/// [`Pcurve::IsoArc`], to the same bar as every other minted pcurve.
///
/// The four checks in the same fixed order as [`run_iso_checks`]; only
/// check 4 differs, and it is the whole content of the class.
///
/// # The envelope chain
///
/// With `P(t) = (g(t), v_side)` and `B` the chart's own boundary
/// COLUMN at the snapped side,
///
/// ```text
/// sup |S(P(t)) − C(t)|
///   ≤ |S(g, v) − B(g)|          (the v-snap slack, exactly `side_of`'s)
///   + |B(g)    − Ĉ(g)|          (the RATIONAL control-difference hull)
///   + |Ĉ(g(t)) − C(t)|          (the weight's miss, `arc_rim_weight_miss`)
/// ```
///
/// `Ĉ` is the carrier circle re-expressed in **B's own spline space**
/// — B's knots and B's weights, control points from the closed form
/// (`on(θ)` and the tangent intersection `on(θ)/cos(h/2)`). Sharing
/// the weights is what makes the middle term a convex combination:
/// `B − Ĉ = Σ Rᵢ(u)·(bᵢ − ĉᵢ)` with `Rᵢ ≥ 0` summing to 1 (the
/// rational hull property, positive weights), hence
/// `sup|B − Ĉ| ≤ maxᵢ|bᵢ − ĉᵢ|`. Sampling could not do this job: a
/// second-order between-samples bound at nine samples is `O(10⁻²) m`,
/// six decades past useful.
///
/// The structure `Ĉ` assumes — degree 2, uniform clamped knots with
/// one span per sub-arc on `[0, 1]`, weights `1, w, 1, w, …, 1` up to
/// one scale, or end weights the image states as its `ends` — is read
/// as EXACT `f64` structure (C6) and refused typed when it does not
/// hold, so an imported rational chart that is not this construction
/// cannot slip through. A column at unequal end weights is the same
/// arc through each sub-arc's Möbius change of parameter, which the
/// image's map applies, so `Ĉ` keeps its control points and shares
/// `B`'s weights. That each sub-arc's `w` at unit end weights really is
/// `cos(h/2)` is the DECIDED margin, metered into metres by the radius;
/// where it is, the third term is zero by the variant's own identity,
/// and the margin the band admits is paid as that term's sup bound.
#[allow(clippy::too_many_arguments)] // one parameter per named quantity
#[allow(clippy::too_many_lines)] // one class, kept whole like its siblings
fn run_iso_arc_checks<T: Decide>(
    line: ChartLine<T>,
    g0: T,
    gd: T,
    at0: T,
    angle: T,
    breaks: &KnotVector,
    ends: &[T],
    t0: T,
    t1: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<PcurveVerdict<T>, PcurveCertifyError> {
    // ---- Check 1: the certified lane. ----
    // The iso lane is the SPLINE chart's — an approximating surface's
    // fit is one, on the same `(u, v)`, so it enters here rather than
    // being refused as an unimplemented chart.
    let Some(chart) = stretched_chart(surface) else {
        return Err(PcurveCertifyError::UnsupportedChart {
            chart: surface.kind(),
        });
    };
    let Curve3::Circle(circle) = carrier else {
        return Err(PcurveCertifyError::IsoUnsupported {
            what: "an arc-rim iso over a non-Circle carrier — the class IS the circle's \
                   rational-quadratic reparameterization",
        });
    };

    // ---- Check 2: the parameter interval, metered into metres. ----
    //
    // This class's carrier is a `Curve3::Circle` by construction
    // (refused just above otherwise), so `param_rate` is the RADIUS
    // and `span·rate` is arc length — a genuine metre, and a rate that
    // cannot be poison, which is why no meter gate stands here.
    let span = t1 - t0;
    match decide(
        PcurveInterval::Forward,
        Margin::metered(span, param_rate(carrier)),
        band,
    )
    .map_err(|cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::ParamSpan,
        sample: 0,
        cause: cause.erased(),
    })? {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(PcurveCertifyError::IntervalNotForward),
    }
    let slack_span = iso_arc_span_slack((t0, t1), (at0, angle), carrier, band)?;

    // ---- Check 3: the schedule, in metres through the map. ----
    let pcurve = Pcurve::IsoArc {
        line,
        g0,
        gd,
        t0: at0,
        angle,
        breaks: breaks.clone(),
        ends: ends.into(),
    };
    let mut max_residual = T::zero();
    schedule_residuals(
        Record::Verdict,
        &pcurve,
        Stations::Computed(t0, t1),
        carrier,
        surface,
        band,
        &mut max_residual,
    )?;

    // ---- Check 4: the rational control-difference hull. ----
    let envelope = iso_arc_envelope(
        (line.point(g0), line.vector(gd)),
        (at0, angle),
        (breaks, ends),
        circle,
        chart,
        slack_span,
        band,
    )?;
    // A bound: the hull of a control net held at `T`, and the slacks, each
    // metered by the wall's sup stretch ([`chart_stretch_ends`]).
    let envelope = hull_verdict(envelope, (T::zero(), T::zero()), band)?;

    Ok(PcurveVerdict::closed(
        CERT_SAMPLES,
        max_residual,
        envelope,
        EnvelopeStatement::MapResidualIsoHull,
    ))
}

/// What an arc rim's edge pays for running past its image's arc within
/// the band ([`run_iso_arc_checks`]'s check 2).
fn iso_arc_span_slack<T: Decide>(
    (t0, t1): (T, T),
    (at0, angle): (T, T),
    carrier: &Curve3<T>,
    band: Band,
) -> Result<T, PcurveCertifyError> {
    // **The edge's span lies in the image's arc**, `at0 ≤ t0` and
    // `t1 ≤ at0 + angle`, each decided in metres along the arc: the
    // envelope below bounds the miss over the image's own arc, where
    // `Ĉ(g(t)) = C(t)`. A span inside the band of an arc end reads as on
    // it, and pays its overshoot: the map clamps at the arc's end, so
    // the miss there is the chord to it, at most the overshoot's arc
    // length. The circle's rate is its radius exactly, so the one
    // metre reading serves both the decision and the payment.
    let rate = param_rate(carrier);
    let mut slack_span = T::zero();
    for room in [t0 - at0, at0 + angle - t1] {
        slack_span = slack_span.max(rate.to_meters(escape(-room)));
        match decide(IsoImageRead::ArcSpan, Margin::metered(room, rate), band).map_err(|cause| {
            PcurveCertifyError::Escalated {
                check: PcurveCheck::ParamSpan,
                sample: 0,
                cause: cause.erased(),
            }
        })? {
            Sign::Positive | Sign::Zero => {}
            Sign::Negative => {
                return Err(PcurveCertifyError::IsoUnsupported {
                    what: "an arc rim whose edge runs past its image's arc — the arc-rim \
                           class bounds the miss over the image's own arc, and its map \
                           holds nothing off it",
                });
            }
        }
    }
    Ok(slack_span)
}

/// **Check 4 of [`run_iso_arc_checks`] before its verdict**: the arc-rim
/// class's bound on `sup |S(P(t)) − C(t)|`, for the image that runs from
/// `p0` by `pd` over the arc `(at0, angle)`, its sub-arc `breaks` and end
/// weights as [`Pcurve::IsoArc`] states them, and `slack_span` the
/// overshoot its check 2 admitted.
#[allow(clippy::too_many_lines)] // one bound, kept whole
fn iso_arc_envelope<T: Decide>(
    (p0, pd): (Point2<T>, Vec2<T>),
    (at0, angle): (T, T),
    (breaks, ends): (&KnotVector, &[T]),
    circle: &geom::Circle<T>,
    (payload, (stretch_u, stretch_v)): StretchedChart<'_, T>,
    slack_span: T,
    band: Band,
) -> Result<Held<T>, PcurveCertifyError> {
    let radius = circle.radius();
    let esc = |cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::Envelope,
        sample: 0,
        cause,
    };
    let bad = |what: &'static str| PcurveCertifyError::IsoUnsupported { what };
    // The chart's OWN domain (`side_of`'s note, #327), as the chart
    // holds it.
    let (cu0, cu1) = payload.knot_values_u().domain();
    let (cv0, cv1) = payload.knot_values_v().domain();
    // The moving channel is u and the fixed one v (the cap class'
    // geometry).
    let Some((end, slack_v)) = side_of(
        p0.y,
        cv0,
        cv1,
        stretch_v,
        metered_slack(pd.y.abs(), stretch_v),
        band,
        &esc,
    )?
    else {
        return Err(bad(
            "an arc rim on a row that is not a chart boundary — the arc-rim class compares \
             the chart's boundary column against the circle's rational-quadratic form, and \
             no construction mints a rim off a boundary",
        ));
    };
    let b = crate::nurbs_iso::boundary_iso_v(payload, end)
        .map_err(|source| PcurveCertifyError::ChartRow { source })?;
    // --- The construction's EXACT structure (C6). ---
    let spans = iso_arc_spans(breaks);
    if spans == 0 || b.knots_f64_interim().degree() != 2 {
        return Err(bad(
            "an arc rim whose chart column is not a quadratic — the rational-quadratic \
             arc construction is the only one this class certifies",
        ));
    }
    // The column's knots as the chart holds them, against the uniform
    // sub-arc breaks over the chart's own held domain, both in `T`.
    let kn = b.knot_values().values();
    let expected: Vec<T> = {
        let m = T::integer(spans);
        let mut v = vec![cu0, cu0, cu0];
        for k in 1..spans {
            let t = cu0 + (cu1 - cu0) * T::integer(k) / m;
            v.push(t);
            v.push(t);
        }
        v.extend([cu1, cu1, cu1]);
        v
    };
    if kn.len() != expected.len() {
        return Err(bad(
            "an arc rim whose chart column knots are not the uniform sub-arc structure \
             (degree 2, one double knot per sub-arc over the chart's own u domain)",
        ));
    }
    // **The knot values, METERED rather than compared bitwise (#327).**
    // The kernel's own arc walls carry knots it computed, so `k/m`
    // holds to the bit and this margin is identically zero. An
    // IMPORTED wall carries the file's printed knots — dm1's are
    // `√3, 2√3, 3√3` each rounded on its own, so the interior breaks
    // miss exact thirds of the domain by ~2·10⁻¹⁴ — and demanding
    // bitwise uniformity there refuses the construction for its
    // PRINTING rather than for its geometry. What the uniform breaks
    // are load-bearing for is the map `g ↦ u`: within a span both the
    // assumed and the true parameterization are affine, so a knot off
    // by `Δ` moves the chart point by at most `Δ` in `u`, hence by at
    // most `Δ·stretch_u` in metres. That quantity is DECIDED here and
    // then PAID into the envelope below — never assumed away.
    //
    // **A posture change, called out.** This check used to be an exact
    // `f64` comparison, whose only outcomes
    // were "structure holds" and a definite typed refusal. Routing it
    // through `decide` adds a third — a knot deviation inside the
    // ambiguity band ESCALATES rather than refusing definitely. That
    // is the correct posture for a quantity metered into metres, and
    // the one every other margin in this class already has, but it is
    // a new outcome on this path.
    let mut knot_dev = T::zero();
    for (a, b) in kn.iter().zip(&expected) {
        knot_dev = knot_dev.max((*a - *b).abs());
    }
    match decide(
        IsoImageRead::Boundary,
        Margin::metered_sup_between(knot_dev, stretch_u),
        band,
    )
    .map_err(|e| esc(e.erased()))?
    {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            return Err(bad(
                "an arc rim whose chart column knots are not the uniform sub-arc \
                 structure (degree 2, one double knot per sub-arc over the chart's own \
                 u domain)",
            ));
        }
    }
    let slack_knots = metered_slack(knot_dev, stretch_u);
    let held = b.held_weights();
    if held.len() != 2 * spans + 1 {
        return Err(bad(
            "an arc rim whose chart column weights are not the arc pattern",
        ));
    }
    // The pattern is `c, c·w, c, …, c` for one positive scale `c`: one
    // scale leaves the rational basis unchanged, so the column is the
    // arc `1, w, 1, …`, and `Ĉ` below, built at unit end weight, shares
    // its basis. Each half of the pattern is one value ([`one_value`]),
    // which reads the weights' VALUE channel at `Sym`, not their plain
    // constants: a held arc's
    // interior weight is `cos(h/2)` in the scalar, no plain constant at
    // `Sym`, and the pattern's equalities are value identities decided
    // at the witness only
    // (`work/inlane/held-value-equalities-decided-on-the-value-channel.md`);
    // the margin below reads the column's held `w₁/w₀`.
    //
    // A column whose end weights are not one constant is the same arc
    // through a Möbius change of each sub-arc's parameter, which the
    // image states as its `ends` (variant docs). Its end weights are
    // the image's exactly, once the traversal is read below; its
    // interior weights may be anything, and each sub-arc's normalized
    // `wₖ/√(eₖ·eₖ₊₁)` is decided against `cos(h/2)` on its own.
    let row_ends = joint_weights(&b);
    let interior: Vec<T> = held.iter().skip(1).step_by(2).copied().collect();
    if ends.is_empty() && !(one_value(&row_ends) && one_value(&interior)) {
        return Err(bad(
            "an arc rim whose chart column weights are not `c, c·w, c, …` with ONE \
             interior ratio — the uniform sub-arc construction",
        ));
    }
    // --- The decided margins: `w = cos(h/2)`. ---
    let ArcRimWeight {
        h,
        sin_half,
        cos_half,
        margin,
    } = arc_rim_weight(&b, angle, spans);
    // Each sub-arc's normalized weight `w` beside its margin `w − cos(h/2)`.
    let weights: Vec<(T, T)> = if ends.is_empty() {
        let w = arc_rim_ratio(&b).unwrap_or_else(|| T::from_f64(f64::NAN));
        vec![(w, margin)]
    } else {
        (0..spans)
            .map(|k| {
                let w = arc_rim_normal_weight(held[2 * k], held[2 * k + 1], held[2 * k + 2]);
                (w, w - cos_half)
            })
            .collect()
    };
    // Each decided margin is paid into the envelope below at the miss
    // it costs ([`arc_rim_weight_miss`]): `Ĉ` shares B's weights, so the
    // hull does not see a weight that is not `cos(h/2)`.
    let mut slack_weight = T::zero();
    for &(w, _) in &weights {
        slack_weight = slack_weight.max(arc_rim_weight_miss(radius, sin_half, cos_half, w));
    }
    #[cfg(test)]
    if mutants::arc_rim_weight_unpaid() {
        slack_weight = T::zero();
    }
    for (_, margin) in weights {
        match decide(
            IsoImageRead::Boundary,
            Margin::metered(margin, InfSpeed::new(radius)),
            band,
        )
        .map_err(|e| esc(e.erased()))?
        {
            Sign::Zero => {}
            Sign::Positive | Sign::Negative => {
                return Err(bad(
                    "an arc rim whose chart column weight is not `cos(h/2)` for its sub-arc \
                     angle — the column is not this circle's rational-quadratic form",
                ));
            }
        }
    }
    // --- `Ĉ` in B's own space, and the hull. ---
    //
    // Angles are measured from the RIM'S OWN start, `at0` — the
    // carrier's angle at `g = 0` — not from the carrier frame's zero.
    // A rim that begins at a nonzero phase is the same construction
    // rotated, and the class certifies it as such; keying the control
    // points to absolute zero would have refused it with a message
    // blaming the weight pattern for what is really a phase.
    // A tangent intersection is the arc's middle point pushed out from
    // the centre by `1/cos(h/2)`, stated from that point as
    // `C(m) − C″(m)·(1 − cos(h/2))/cos(h/2)` (`C″` reads no position).
    use geom::Conic;
    let push = sin_half.powi(2) / (cos_half * (T::one() + cos_half));
    let on = |a: T| circle.point_at(at0 + a);
    let tangent = |a: T| on(a) - circle.second_derivative_at(at0 + a) * push;
    let mut chat: Vec<Point3<T>> = Vec::with_capacity(2 * spans + 1);
    chat.push(on(T::zero()));
    for k in 0..spans {
        let base = h * T::integer(k);
        chat.push(tangent(base + h * T::from_f64(0.5)));
        chat.push(on(base + h));
    }
    // **The u-DIRECTION (#327).** `Ĉ` is built in `B`'s control order,
    // which runs along the chart's INCREASING u. An imported rim whose
    // carrier winds against the chart traverses `u: cu1 → cu0` (the
    // mint's reversed `IsoArc`), and its `g = 0` sits at `B`'s LAST
    // control point — so the comparison list is the same one, read
    // backwards. Which case this is, is read off the placement, and
    // the `slack_affine` below is what PAYS for the reading: a
    // placement that is neither traversal pays its whole distance.
    // Which traversal this is, is the SAME two-way boundary question
    // `side_of` answers for the fixed channel — asked of the moving
    // one's start, and refused typed when the answer is neither.
    let Some((reversed, slack_start)) =
        side_of(p0.x, cu0, cu1, stretch_u, Held::read(T::zero()), band, &esc)?
    else {
        return Err(bad(
            "an arc rim whose u-start is on neither domain end — the class is a \
             FULL-DOMAIN traversal of the chart's column, forward or reversed, and a \
             start that is not a domain end is neither",
        ));
    };
    let forward = !reversed;
    if !forward {
        chat.reverse();
    }
    let mut slack_ends = Held::read(T::zero());
    if !ends.is_empty() {
        let mut row = row_ends;
        if !forward {
            row.reverse();
        }
        let numbers = ends.iter().chain(&row).all(|w| w.point_value().is_some());
        let same = ends.len() == row.len()
            && (!numbers
                || ends
                    .iter()
                    .zip(&row)
                    .all(|(a, b)| geom_core::is_exact_zero(*a - *b)));
        if same && !numbers {
            let apart = arc_places_apart(ends, &row);
            slack_ends = metered_slack(apart * (cu1 - cu0) / T::integer(spans), stretch_u);
        }
        if !same {
            return Err(bad(
                "an arc rim whose image's end weights are not its chart column's, in its \
                 traversal — its map is not the column's parameter",
            ));
        }
    }
    if chat.len() != b.control().len() {
        return Err(bad(
            "an arc rim whose chart column control count is not the sub-arc construction's",
        ));
    }
    let mut hull = T::zero();
    for (pb, pc) in b.control().iter().zip(&chat) {
        hull = hull.max((*pb - *pc).norm());
    }
    // No domain-overshoot term: `g ∈ [0, 1]` by construction and the
    // column's domain is exactly `[0, 1]` (checked as structure just
    // above), so the iso-line class's `over·stretch` slack is
    // identically zero here rather than merely small.
    //
    // **The admitted-input slack** (R1 MINOR-1). The chain above
    // compares `B(g)` against `Ĉ(g)`, i.e. it reads the pcurve's u
    // channel AS `g`. Every mint satisfies that bitwise (`p0 = (0, v)`,
    // `pd = (1, 0)`), but `certify` is a public door and admits any
    // placement, so the difference has to be PAID rather than assumed:
    // `u(t) − g(t) = p0.x + (pd.x − 1)·g` is affine in `g ∈ [0, 1]`, so
    // its sup is at an endpoint — `max(|p0.x|, |p0.x + pd.x − 1|)` —
    // and `stretch_u` meters it into metres. Identically zero on the
    // minted path, exactly as the iso-line class's `slack_param` and
    // the harmonic class's fidelity term are.
    let far = if forward {
        (p0.x + pd.x - cu1).abs()
    } else {
        (p0.x + pd.x - cu0).abs()
    };
    let slack_affine = geom_core::Arithmetic::max(slack_start, metered_slack(far, stretch_u));
    #[cfg(test)]
    let slack_span = if mutants::arc_rim_span_unpaid() {
        T::zero()
    } else {
        slack_span
    };
    Ok(Held::bound_read(hull)
        + slack_v
        + slack_affine
        + slack_ends
        + slack_knots
        + Held::read(slack_weight)
        + Held::read(slack_span))
}

/// **How far two rational curves on one net stand apart for their weights
/// alone**, at most: `net` under `a` and under `b`, over one knot vector.
/// Zero where the two rows are one value in every channel.
///
/// With `Rᵢ` the rational basis of `a`, `R′ᵢ` that of `b` and `W′` the
/// denominator of `b`, `Rᵢ − R′ᵢ = (Nᵢ·δᵢ − Rᵢ·Σₖ Nₖ·δₖ)/W′` for
/// `δ = a − b`. The differences sum to zero, so any point `x` may be taken
/// from the net, and `|Σᵢ (Rᵢ − R′ᵢ)·(cᵢ − x)| ≤
/// 2·maxᵢ |cᵢ − x|·maxᵢ |δᵢ| / minᵢ bᵢ`. `x` is the net's first point.
fn weight_rows_apart<T: Decide>(a: &[T], b: &[T], net: &[Point3<T>]) -> T {
    let (Some(x), Some(&first)) = (net.first(), b.first()) else {
        return T::zero();
    };
    if a.iter().zip(b).all(|(a, b)| a.same_in_every_channel(*b)) {
        return T::zero();
    }
    let reach = net.iter().fold(T::zero(), |r, p| r.max((*p - *x).norm()));
    let apart = a
        .iter()
        .zip(b)
        .fold(T::zero(), |d, (a, b)| d.max((*a - *b).abs()));
    let least = b.iter().fold(first, |l, w| l.min(*w));
    T::from_f64(2.0) * reach * apart / least
}

/// **How far one place of an arc's image stands from another's for their
/// end weights alone**, at most, as a share of the sub-arc: `a` and `b` the
/// two rows of the sub-arcs' joint weights. Zero where they are one value
/// in every channel.
///
/// A sub-arc's end weights `e₀`, `e₁` place `t` at `λt/(1 − t + λt)` with
/// `λ = √(e₁/e₀)`. That moves with `ln λ` at `s·(1 − s) ≤ ¼`, `s` the place,
/// and `ln λ` parts between the two rows by at most the greatest `|Δe|` over
/// the least weight.
fn arc_places_apart<T: Decide>(a: &[T], b: &[T]) -> T {
    let Some(&first) = b.first() else {
        return T::zero();
    };
    if a.iter().zip(b).all(|(a, b)| a.same_in_every_channel(*b)) {
        return T::zero();
    }
    let (apart, least) = a.iter().zip(b).fold((T::zero(), first), |(d, l), (a, b)| {
        (d.max((*a - *b).abs()), l.min(*a).min(*b))
    });
    T::from_f64(0.25) * apart / least
}

/// Which boundary a banded-constant chart channel sits on, if either,
/// plus the slack the admission costs: `w` is the channel value at
/// `t0`, `(lo, hi)` the channel's own DOMAIN ends, `drift` its
/// whole-span motion bound, `arm` the stretch that meters both into
/// metres. `Zero` at `lo` → `Some((false, slack))`, the start row; at
/// `hi` → `Some((true, slack))`, the end row; two definite non-zero
/// verdicts → `None`, NOT a boundary — a value strictly inside the
/// domain or outside it, which this decider does not distinguish. A
/// decider, not a refusal: what a non-boundary value means differs
/// per class (the seam class meters it against the domain and
/// collapses the row inside; the cap and arc classes have no
/// construction off a boundary), so each call site owns its own text.
/// Escalations escalate. Shared by the iso-line and iso-arc classes.
///
/// **What a definite verdict shows is of the parameter**: `arm` bounds
/// the metres from above, so one past the band shows `w` off that end,
/// and not the chart's row at `w` past the band from the boundary row.
/// The refusals that follow from it ([`IsoImageRead::Domain`]'s and an
/// arc rim's knots' too, metered alike) name a parameter and a lane that
/// is not built, never a body in error.
///
/// **The drift.** An iso line's held channel is its [`ChartLine`]'s one
/// value, which does not move by structure, so the iso-line classes pass
/// a zero drift and the slack is the snap to the boundary alone. The
/// arc-rim class still reads every arc as a row and passes its segment's
/// `v` displacement, which is zero for a row arc and the whole travel
/// for a column arc.
///
/// **The domain, not the unit square (#327).** On a chart whose
/// domain is `[0, 1]²`, `(lo, hi) = (0, 1)`; no chart need be on it: a reversed one (`NurbsSurface::reversed_u`) is on
/// `[−hi, −lo]`, and a chart the kernel IMPORTED carries the file's
/// own parameterization (dm1's cylinder wall is `u ∈ [0, 3√3]`),
/// where testing against a literal `1` asks about an interior column.
fn side_of<T: Decide>(
    w: T,
    lo: T,
    hi: T,
    arm: SupSpeedEnds,
    drift: Held<T>,
    band: Band,
    esc: &impl Fn(Indeterminate) -> PcurveCertifyError,
) -> Result<Option<(bool, Held<T>)>, PcurveCertifyError> {
    if let Sign::Zero = decide(
        IsoImageRead::Boundary,
        // span-end-gap: chart-domain — the chart coordinate against its domain's low end, metered
        // at the chart's sup arm; no carrier span
        Margin::metered_sup_between(w - lo, arm),
        band,
    )
    .map_err(|e| esc(e.erased()))?
    {
        return Ok(Some((false, metered_slack((w - lo).abs(), arm) + drift)));
    }
    if let Sign::Zero = decide(
        IsoImageRead::Boundary,
        // span-end-gap: chart-domain — the chart coordinate against its domain's high end, metered
        // at the chart's sup arm; no carrier span
        Margin::metered_sup_between(w - hi, arm),
        band,
    )
    .map_err(|e| esc(e.erased()))?
    {
        return Ok(Some((true, metered_slack((w - hi).abs(), arm) + drift)));
    }
    Ok(None)
}

/// **The iso lane's four checks** (M6-3), same fixed order as the
/// closed-form lane's. What differs: check 1 admits any described-NURBS
/// chart — the blanket non-rational gate it used to carry came off in
/// M8-3, which moved the rationality hypothesis into the class arms of
/// check 4, where it is load-bearing per class (the seam class needs
/// strictly positive weights and one shared spline space; its LINE limb
/// needs one constant weight, for linear precision). Check 4's
/// sup bound is the traversed row's control-difference hull
/// ([`EnvelopeStatement::MapResidualIsoHull`]) with the banded
/// axis/side/domain snap slacks folded in — the harmonic lane's
/// fidelity idiom transposed. Every slack is exactly zero on the
/// minted path (the builder mints exact `0`/`1` chart values).
///
/// **Which channel is held is the image's structure** ([`ChartLine`]),
/// so no axis is decided here: the seam class runs on the chart for a
/// column and on its transpose for a row, and the held channel has no
/// drift to pay. **An end is the map's value**: check 3's first and last
/// stations read the image at its edge's two span ends, so a map that
/// runs to where its carrier does not is refused there, and the envelope
/// is the map's alone.
#[allow(clippy::too_many_lines)] // one check sequence, kept whole like its two siblings
fn run_iso_checks<T: Decide>(
    pcurve: &Pcurve<T>,
    t0: T,
    t1: T,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<PcurveVerdict<T>, PcurveCertifyError> {
    // ---- Check 1: the certified lane. ----
    // The iso lane is the SPLINE chart's — an approximating surface's
    // fit is one, on the same `(u, v)`, so it enters here rather than
    // being refused as an unimplemented chart.
    let Some(chart) = stretched_chart(surface) else {
        return Err(PcurveCertifyError::UnsupportedChart {
            chart: surface.kind(),
        });
    };

    // ---- Check 2: the parameter interval, metered into metres. ----
    let span = t1 - t0;
    // The metered span, gated on its meter first — the fitted lane's
    // shape exactly.
    let span_escalated = |cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::ParamSpan,
        sample: 0,
        cause,
    };
    let rate = param_rate_gate(carrier, band).map_err(span_escalated)?;
    match decide(PcurveInterval::Forward, Margin::metered(span, rate), band)
        .map_err(|e| span_escalated(e.erased()))?
    {
        Sign::Positive => {}
        Sign::Zero | Sign::Negative => return Err(PcurveCertifyError::IntervalNotForward),
    }

    let &Pcurve::IsoLine { line, at0, rate } = pcurve else {
        unreachable!("run_iso_checks reads an IsoLine: both its callers dispatch on the variant")
    };

    // ---- Check 3: the schedule, in metres through the map. ----
    let mut max_residual = T::zero();
    schedule_residuals(
        Record::Verdict,
        pcurve,
        Stations::Computed(t0, t1),
        carrier,
        surface,
        band,
        &mut max_residual,
    )?;

    // ---- Check 4: the control-difference hull envelope, by class. ----
    let envelope = iso_envelope(chart, (line, at0, rate), (t0, t1), carrier, band)?;
    // A bound: the hull of a control net held at `T`, and the slacks, each
    // metered by the wall's sup stretch ([`chart_stretch_ends`]).
    let envelope = hull_verdict(envelope, (T::zero(), T::zero()), band)?;

    Ok(PcurveVerdict::closed(
        CERT_SAMPLES,
        max_residual,
        envelope,
        EnvelopeStatement::MapResidualIsoHull,
    ))
}

/// **Check 4 of [`run_iso_checks`] before its verdict**: the seam
/// class's bound on `sup |S(P(t)) − C(t)|`.
fn iso_envelope<T: Decide>(
    (payload, (stretch_u, stretch_v)): StretchedChart<'_, T>,
    (line, at0, rate): (ChartLine<T>, T, T),
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    band: Band,
) -> Result<Held<T>, PcurveCertifyError> {
    let span = t1 - t0;
    let esc = |cause| PcurveCertifyError::Escalated {
        check: PcurveCheck::Envelope,
        sample: 0,
        cause,
    };
    // The moving channel moves: its extent over the span, in metres
    // through its own stretch, is decided past the band.
    let moves = match line.axis {
        crate::ssi::ChartAxis::U => decide(
            IsoImageRead::AxisV,
            Margin::metered_sup_between(rate.abs() * span, stretch_v),
            band,
        ),
        crate::ssi::ChartAxis::V => decide(
            IsoImageRead::AxisU,
            Margin::metered_sup_between(rate.abs() * span, stretch_u),
            band,
        ),
    };
    if let Sign::Zero = moves.map_err(|e| esc(e.erased()))? {
        return Err(PcurveCertifyError::IsoUnsupported {
            what: "a DEGENERATE iso line (its moving chart channel does not definitely \
                   move over the span)",
        });
    }
    // The SEAM class, on the chart for a column (`u` held, `v`
    // traversing the carrier's own parameter) and on its transpose for a
    // row (a row of the chart is a column of its transpose: a line rim or
    // a spline row, on a boundary row, a control-net copy, or an interior
    // one, the collapse). With `u*` the column's parameter (a domain end
    // for a boundary column, the held value itself for a collapsed one):
    // sup |S(P(t)) − C(t)| ≤
    //   |S(u, v(t)) − S(u*, v(t))|        (u snap slack)
    // + |S(u*, v(t)) − B(v(t))|           (exactly 0: B IS S(u*, ·))
    // + |B(v(t)) − C(v(t))|               (control hull, same basis)
    // + |C(v(t)) − C(t)|                  (parameter-map slack).
    match line.axis {
        crate::ssi::ChartAxis::U => seam_envelope(
            payload,
            (line.value, at0, rate),
            (t0, t1),
            carrier,
            (stretch_u, stretch_v),
            band,
            &esc,
        ),
        crate::ssi::ChartAxis::V => seam_envelope(
            &payload.transposed(),
            (line.value, at0, rate),
            (t0, t1),
            carrier,
            (stretch_v, stretch_u),
            band,
            &esc,
        ),
    }
}

/// What a [`Traversed`] column's weights are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowWeights {
    /// The net's own numbers, or ones: a carrier may share them bitwise.
    Stored,
    /// Sums over a net whose weights vary along both parameters: a rounding
    /// off the ones they stand for, so what a carrier's part from them by is
    /// charged.
    Computed,
}

/// A column that a seam-class image traverses ([`traversed_column`]).
struct Traversed<T: Real> {
    row: NurbsCurve3<T>,
    /// What the image's fixed channel pays for the snap to it.
    slack: Held<T>,
    weights: RowWeights,
}

/// The column `S(u_start, ·)` a seam-class image traverses, and the
/// slack its fixed channel pays: a boundary column is a control-net
/// COPY and pays the boundary snap `|u_start − side|·stretch`; an
/// interior column is the de Boor COLLAPSE at `u_start` itself, so
/// there is nothing to snap and no slack.
///
/// Which of the two bounds the column is a lane choice (D3): one in band
/// of a side takes the lane one clear of it takes, the collapse, with
/// that lane's own refusals.
fn traversed_column<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    u_start: T,
    stretch_u: SupSpeedEnds,
    band: Band,
    esc: &impl Fn(Indeterminate) -> PcurveCertifyError,
) -> Result<Traversed<T>, PcurveCertifyError> {
    let (cu0, cu1) = payload.knot_values_u().domain();
    let still = Held::read(T::zero());
    match side_of(u_start, cu0, cu1, stretch_u, still, band, esc) {
        Ok(Some((end, slack_u))) => crate::nurbs_iso::boundary_iso_u(payload, end)
            .map(|row| Traversed {
                row,
                slack: slack_u,
                weights: RowWeights::Stored,
            })
            .map_err(|source| PcurveCertifyError::ChartRow { source }),
        Ok(None) | Err(_) => {
            let constant = payload.weights_constant();
            let weights = if constant.u || constant.v {
                RowWeights::Stored
            } else {
                RowWeights::Computed
            };
            collapsed_column(payload, u_start, stretch_u, band, esc).map(|row| Traversed {
                row,
                slack: still,
                weights,
            })
        }
    }
}

/// The column of the chart at `u_start` by the de Boor collapse, which
/// bounds the chart on its domain only: outside it the collapse is the
/// end span's polynomial EXTENSION, which the evaluator reads too but
/// which lies off the chart's domain, so how far outside is metered
/// through the stretch the boundary decide uses, and refused typed.
fn collapsed_column<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    u_start: T,
    stretch_u: SupSpeedEnds,
    band: Band,
    esc: &impl Fn(Indeterminate) -> PcurveCertifyError,
) -> Result<NurbsCurve3<T>, PcurveCertifyError> {
    let (cu0, cu1) = payload.knot_values_u().domain();
    let outside = leaves((cu0, cu1), [u_start; 2]);
    match decide(
        IsoImageRead::Domain,
        Margin::metered_sup_between(outside, stretch_u),
        band,
    )
    .map_err(|e| esc(e.erased()))?
    {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            return Err(PcurveCertifyError::IsoUnsupported {
                what: "the iso line's fixed channel sits outside the chart's \
                       u domain — not a boundary column, and the collapsed row \
                       bounds the chart on its domain only",
            });
        }
    }
    crate::nurbs_iso::interior_iso_u_of_any_weights(payload, u_start).map_err(|error| match error {
        crate::nurbs_iso::IsoRowError::Structure { source } => {
            PcurveCertifyError::ChartRow { source }
        }
        crate::nurbs_iso::IsoRowError::Interior { .. }
        | crate::nurbs_iso::IsoRowError::Escalated { .. }
        | crate::nurbs_iso::IsoRowError::WeightsNotSeparable { .. } => {
            unreachable!(
                "interior_iso_u_of_any_weights decides nothing and refuses no parameter or weights"
            )
        }
    })
}

/// **The SEAM class's envelope**: `u` held at `u_start`, `v = v0 + rate·t`
/// traversing the carrier's own parameter, on `payload`'s chart (run on
/// the transposed chart, it is a row's: a row is a column of the
/// transpose). With `u*` the column's parameter (a domain end for a
/// boundary column, `u_start` itself for a collapsed one):
/// sup |S(P(t)) − C(t)| ≤
///   |S(u_start, v(t)) − S(u*, v(t))|  (u snap slack)
/// + |S(u*, v(t)) − B(v(t))|           (exactly 0: B IS S(u*, ·))
/// + |B(v(t)) − C(v(t))|               (control hull, same basis)
/// + |C(v(t)) − C(t)|                  (parameter-map slack).
fn seam_envelope<T: Decide>(
    payload: &geom::NurbsSurface<T>,
    (u_start, v0, rate): (T, T, T),
    (t0, t1): (T, T),
    carrier: &Curve3<T>,
    (stretch_u, stretch_v): (SupSpeedEnds, SupSpeedEnds),
    band: Band,
    esc: &impl Fn(Indeterminate) -> PcurveCertifyError,
) -> Result<Held<T>, PcurveCertifyError> {
    let span = t1 - t0;
    // **The LINE-carrier limb** (#388): a straight ruling
    // edge whose carrier was promoted to `Curve3::Line`
    // upstream (D7 curve recognition) claims the same
    // boundary column a spline seam claims, and the bound is
    // a linear-precision hull. With `B` the traversed
    // column (constant weights, gated below), `t(v)` the
    // affine inverse of the image's `v(t)`, and
    // `M(v) := C(t(v))` — affine in `v`, a line composed
    // with an affine map — the B-spline basis reproduces `M`
    // exactly on the Greville abscissae, so on the column's
    // own knot domain
    //   |B(v) − M(v)| = |Σ Nᵢ(v)·(bᵢ − M(ξᵢ))|
    //                 ≤ maxᵢ |bᵢ − M(ξᵢ)|   (the hull),
    // and sup |S(P(t)) − C(t)| ≤ slack_u + hull + the banded
    // domain-excursion fold — each term an inequality, no
    // sampling. A RATIONAL column (`constant_weight` answers `None`)
    // refuses typed: linear precision is a polynomial-basis fact.
    if let Some(geom::Line { origin, dir }) = carrier.as_line() {
        let Traversed {
            row: b,
            slack: slack_u,
            ..
        } = traversed_column(payload, u_start, stretch_u, band, esc)?;
        if b.constant_weight().is_none() {
            return Err(PcurveCertifyError::IsoUnsupported {
                what: "a LINE seam on a RATIONAL chart column: the Greville hull \
                           is a linear-precision fact and the rational basis has none \
                           — a line ruling whose column is rational needs its line \
                           re-expressed in that column's own space, the arc-rim \
                           class's construction",
            });
        }
        let (p, kn) = (b.knots_f64_interim().degree(), b.knot_values().values());
        let mut hull = T::zero();
        // The moving channel is decided to move (`run_iso_checks`),
        // so the `t_at` division is over a nonzero rate. The hull
        // runs over the FULL column —
        // for an image trimmed to part of the domain that is
        // a superset bound: sound and conservative, and no
        // measured caller exercises the partial case.
        for (i, cp) in b.control().iter().enumerate() {
            // The Greville abscissa of the held knots, summed in
            // order from the first (`f64`'s sum from `-0.0` is that).
            let window = &kn[i + 1..=i + p];
            let xi = window[1..].iter().fold(window[0], |a, k| a + *k) / T::integer(p);
            let t_at = (xi - v0) / rate;
            hull = hull.max((*cp - (origin + dir.get() * t_at)).norm());
        }
        // Domain containment, the siblings' gate verbatim on
        // this class's moving channel: the hull bound holds on
        // the column's own knot domain only.
        let v_at_0 = v0 + rate * t0;
        let v_at_1 = v0 + rate * t1;
        let over = leaves(b.knot_values().domain(), [v_at_0, v_at_1]);
        match decide(
            IsoImageRead::Domain,
            Margin::metered_sup_between(over, stretch_v),
            band,
        )
        .map_err(|e| esc(e.erased()))?
        {
            Sign::Zero => {}
            Sign::Positive | Sign::Negative => {
                return Err(PcurveCertifyError::IsoUnsupported {
                    what: "the iso line leaves the chart's parameter domain — the \
                               hull bound holds on the domain only",
                });
            }
        }
        return Ok(Held::bound_read(hull) + slack_u + metered_slack(over, stretch_v));
    }
    let Curve3::Nurbs(c) = carrier else {
        return Err(PcurveCertifyError::IsoUnsupported {
            what: "a seam-class iso line over a non-spline carrier — no \
                       construction mints one",
        });
    };
    // **The re-derivation** (M8-3) of the chart-level rational
    // gate this class used to carry. The control-difference
    // hull below needs `B − C = Σ Rᵢ·(bᵢ − cᵢ)` with the `Rᵢ`
    // non-negative and summing to 1. For a POLYNOMIAL pair
    // that is the B-spline partition of unity; for a RATIONAL
    // pair it is the rational basis `Rᵢ = NᵢwᵢΣ⁻¹`, which is
    // the same partition of unity **provided the two curves
    // share knots AND weights** — checked immediately below,
    // structurally and exactly (C6) — **and the weights are
    // strictly positive**, which is the convex-hull hypothesis
    // itself and is checked here. So the hull is valid for
    // rational seams too, and the blanket chart-level gate
    // this class used to carry was over-broad: what is
    // load-bearing is the shared spline space, not the
    // weights being 1.
    if !c
        .held_weights()
        .iter()
        .all(|w| w.structure_positive() && w.is_bounded())
    {
        return Err(PcurveCertifyError::IsoUnsupported {
            what: "a seam carrier with a non-positive or non-finite weight — the \
                       rational convex-hull property is exactly the hypothesis that \
                       fails there",
        });
    }
    // Which way the image runs the column: a wrap edge a
    // construction laid against the column's own direction (D1)
    // is carried by the column run back — on any exact reflection
    // of its knots — and is compared against the traversed row
    // read backwards.
    let backward = match decide(
        IsoImageRead::SeamSense,
        Margin::metered_sup_between(rate * span, stretch_v),
        band,
    )
    .map_err(|e| esc(e.erased()))?
    {
        Sign::Positive => false,
        Sign::Negative => true,
        Sign::Zero => {
            return Err(PcurveCertifyError::IsoUnsupported {
                what: "a DEGENERATE iso line (neither chart channel definitely moves \
                           over the span)",
            });
        }
    };
    // The traversed column: a boundary row is a control-net
    // COPY and pays the boundary snap `|u_start − side|·stretch`;
    // an interior column is the de Boor COLLAPSE at `u_start`
    // itself, so there is nothing to snap. Both rows are `S(u_start, ·)` in
    // the chart's own `v` space, which is all the hull below
    // ever used.
    let Traversed {
        row: b,
        slack: slack_u,
        weights,
    } = traversed_column(payload, u_start, stretch_u, band, esc)?;
    let computed = weights == RowWeights::Computed;
    // One spline space: the knots bitwise, or — run back — the
    // carrier's knots the row's EXACT reflection (a reflection
    // rebuilt in `f64` is not that space); and the weights, read
    // the same way, either bitwise (a boundary row's, or a collapsed
    // row's with the net's weights constant along `u`) or both
    // constant (`constant_weight`: each is its own polynomial).
    // Weights that are not numbers are not shown to be shared, since
    // equal enclosures may hold two values, and a collapsed row's that vary
    // along both parameters are computed, a rounding off the ones they stand
    // for: what the two rows differ by is charged below, and nothing is
    // refused for it here.
    let numbers = (b.point_weights().zip(c.point_weights())).filter(|_| !computed);
    let shared_weights = match numbers {
        Some((b, c)) if backward => b.iter().rev().eq(c),
        Some((b, c)) => b == c,
        None => b.held_weights().len() == c.held_weights().len(),
    } || (b.constant_weight().is_some() && c.constant_weight().is_some());
    let shared_knots = if backward {
        b.knots_f64_interim()
            .is_reflection_of(c.knots_f64_interim())
    } else {
        b.knots_f64_interim().knots() == c.knots_f64_interim().knots()
            && b.knots_f64_interim().degree() == c.knots_f64_interim().degree()
    };
    if !shared_knots || !shared_weights {
        return Err(PcurveCertifyError::IsoUnsupported {
            what: "the seam carrier is not the chart's own column (its knot/weight \
                       structure differs from the traversed row's) — the hull \
                       comparison needs one spline space",
        });
    }
    // One spline space means one control count, so the backward
    // index `n − 1 − i` is in range for every `i`.
    let n = b.control().len();
    let mut hull = T::zero();
    for (i, pc) in c.control().iter().enumerate() {
        let pb = b.control()[if backward { n - 1 - i } else { i }];
        hull = hull.max((pb - *pc).norm());
    }
    if numbers.is_none() {
        let row = b.held_weights();
        let mut row: Vec<T> = (0..n)
            .map(|i| row[if backward { n - 1 - i } else { i }])
            .collect();
        // Weights say a curve up to one factor, and computed ones carry the
        // net's own: they are compared at the carrier's. At `f64` the bound is
        // a figure, short by what its own arithmetic rounds, as each term of
        // this sum is there; an enclosure's end holds that too.
        if computed && let (Some(&own), Some(&theirs)) = (row.first(), c.held_weights().first()) {
            let scale = theirs / own;
            row = row.into_iter().map(|w| w * scale).collect();
        }
        hull = hull + weight_rows_apart(&row, c.held_weights(), c.control());
    }
    // Parameter map v(t) = v0 + rate·t vs the identity, or
    // vs `S − t` on a column run back (the reflection's sum, the
    // row's first knot plus the carrier's last): the difference is
    // affine, so its extremes are at the endpoints; metered through
    // the carrier's own rate bound.
    let v_at_0 = v0 + rate * t0;
    let v_at_1 = v0 + rate * t1;
    let along = |t: T| {
        if backward {
            b.knot_values().domain().0 + c.knot_values().domain().1 - t
        } else {
            t
        }
    };
    let slack_param = metered_slack(
        (v_at_0 - along(t0)).abs().max((v_at_1 - along(t1)).abs()),
        SupSpeedEnds::of(c.speed_upper_bound()),
    );
    // Domain containment: the hull and rate bounds hold on the knot
    // domains only — the image's `v` on the row's, the span on the
    // carrier's (one domain, unless the carrier is reflected).
    let over = leaves(b.knot_values().domain(), [v_at_0, v_at_1])
        .max(leaves(c.knot_values().domain(), [t0, t1]));
    match decide(
        IsoImageRead::Domain,
        Margin::metered_sup_between(over, stretch_v),
        band,
    )
    .map_err(|e| esc(e.erased()))?
    {
        Sign::Zero => {}
        Sign::Positive | Sign::Negative => {
            return Err(PcurveCertifyError::IsoUnsupported {
                what: "the iso line leaves the chart's parameter domain — the \
                           hull bound holds on the domain only",
            });
        }
    }
    Ok(Held::bound_read(hull) + slack_u + slack_param + metered_slack(over, stretch_v))
}

/// **Where a derivation places its angular phases** (C4): over the
/// edge's span, in its channel's principal window ([`Window`]: from
/// [`ANGLE_WINDOW_START`] for an angle, [`LATITUDE_WINDOW_START`] for a
/// sphere's latitude). It
/// carries the span's midpoint; a phase is the angle its channel reads
/// at the image's own origin, placed so that the channel lies in the
/// window at that midpoint ([`Placement::phase`]). Where the carrier's
/// parameter starts then moves no stored image: a carrier stated whole
/// periods off reads the same placed image.
///
/// **What holds across scalars.** Each scalar names the copy its own
/// reading of the marks decides, and those can differ just outside a
/// mark's band, where one scalar's margin is decided and another's
/// enclosure still straddles the mark and takes the lower branch: an
/// `f64` row and its `Interval` twin may then sit a whole turn apart.
/// Either is a placement of the same curve, whole turns from the other,
/// and certified as itself; what does not hold is that two scalars'
/// rows are the same numbers there, and no reader compares rows across
/// scalars.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Placement<T> {
    mid: T,
    levers: Levers<T>,
    /// The span the placement reads, which the carrier's incidence test
    /// asks about ([`incidence::incident_as`]).
    span: (T, T),
    /// The carrier's incidence read already taken on the chart this
    /// placement re-derives on (`Placement::shown`): the test returns it
    /// rather than reading the carrier again.
    shown: Option<incidence::Incident>,
}

/// **Which angle a placement names**, and so the window it is named in
/// and the lever its marks are read at ([`Placement`]'s one lever rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Along {
    /// The chart's azimuth, about its axis.
    Azimuth,
    /// A torus's tube angle, about its core circle.
    Tube,
    /// A sphere's latitude.
    Latitude,
    /// A spindle sheet's tube angle, about its tube circle.
    Sheet,
}

/// **The levers a placement's marks are read at**, one per angle, each
/// a metre length where the angle moves the geometry (D4), with one home
/// ([`Placement::over`]): the azimuth at the farthest the carrier reaches
/// from the chart's axis at the span's ends and midpoint (so an edge
/// through the axis at its midpoint, a ruling across a cone's apex, still
/// has the length its ends give it), and, for a span wholly on the axis (a
/// pole or apex vertex read over no length), at the farthest its carrier
/// reaches over its own interval; only a carrier wholly on the axis has
/// none.
///
/// **What the azimuth lever is.** A point's azimuth rate is its distance
/// from the axis, so over the span the rate runs from its inf (zero, on
/// an edge through the axis) to its sup, the span's largest reach. Three
/// samples of the reach are a floor on that sup, not on the rate
/// everywhere: the lever is the least the span's farthest point moves per
/// radian. That is the side a placement needs and no more, since every
/// outcome of its marks names a placement of the same curve: either side
/// of a decided mark, or the tie-break on one in band, are whole turns
/// apart ([`Placement`], *What holds across scalars*). The lever only
/// sets how wide the band about each mark reads, and a floor never
/// decides a mark apart that the span's largest movement would leave in
/// band. An elliptic cylinder's rate is no distance from its axis, but both
/// run between the section's semi-axes, so the reach is within their ratio
/// of the rate, which is as wide a band about each mark as either makes. The tube angle at the torus's or the spindle sheet's minor
/// radius; the latitude at the sphere's radius. A chart without one of
/// those angles carries `1` in its slot, which no arm reads (no arm
/// places a tube angle off a torus or a sheet, or a latitude off a
/// sphere).
#[derive(Clone, Copy, Debug)]
struct Levers<T> {
    azimuth: T,
    tube: T,
    latitude: T,
}

impl Along {
    /// The window the angle is read and named in.
    fn window(self) -> Window {
        match self {
            Along::Azimuth | Along::Tube => Window::Angle,
            Along::Latitude => Window::Latitude,
            Along::Sheet => Window::Sheet,
        }
    }
}

impl<T: Real> Placement<T> {
    /// The span's midpoint.
    pub(crate) fn mid(self) -> T {
        self.mid
    }
}

impl<T: Decide> Placement<T> {
    /// Placement of `carrier`'s image on `surface` over the edge's span
    /// `[t0, t1]`, its levers read there ([`Levers`]).
    pub(crate) fn over((t0, t1): (T, T), carrier: &Curve3<T>, surface: &Surface<T>) -> Self {
        let mid = geom::mid_param(t0, t1);
        let azimuth = projected::chart_frame(surface).map_or_else(T::one, |(origin, e)| {
            let reach = |t: T| {
                let q = carrier.eval(t) - origin;
                (q - e[2] * q.dot(e[2])).norm()
            };
            let at = |(a, b): (T, T)| reach(a).max(reach(geom::mid_param(a, b))).max(reach(b));
            let over_span = at((t0, t1));
            // A span on the axis (a vertex at a pole or the apex, read over
            // no length) still has its carrier's direction: the reach of
            // the carrier over its own interval. Only a carrier wholly on
            // the axis has none.
            if geom_core::structure_nonzero(over_span) {
                over_span
            } else {
                at(own_interval(carrier))
            }
        });
        let (tube, latitude) = match *surface {
            Surface::Torus { .. } | Surface::Spindle { .. } => {
                let (_, minor_radius) = surface.revolved_radii();
                (minor_radius, T::one())
            }
            Surface::Sphere { radius, .. } => (T::one(), radius.get()),
            // The meridian's speed is at most the greater radius.
            Surface::Spheroid { radii, .. } => (T::one(), radii.greatest()),
            _ => (T::one(), T::one()),
        };
        Self {
            mid,
            levers: Levers {
                azimuth,
                tube,
                latitude,
            },
            span: (t0, t1),
            shown: None,
        }
    }

    /// This placement carrying the carrier's incidence read already
    /// taken on the chart, so a re-derivation (check 4's, on the stored
    /// chart) takes the class arms behind that read rather
    /// than reading the carrier a second time.
    fn shown(self, read: incidence::Incident) -> Self {
        Self {
            shown: Some(read),
            ..self
        }
    }

    /// Placement over the carrier's own interval ([`own_interval`]), for
    /// a caller holding no edge.
    pub(crate) fn own(carrier: &Curve3<T>, surface: &Surface<T>) -> Self {
        Self::over(own_interval(carrier), carrier, surface)
    }

    /// The phase of the `along` channel whose direction at the image's
    /// origin is `dir` and which moves by `offset(t)` from there by
    /// parameter `t`: `dir`'s angle read in the channel's window
    /// (`Azimuth::principal_in`), less the whole turns that put
    /// `phase + offset(mid)` in its window
    /// ([`Placement::turns`]); none leaves the principal angle as it was
    /// read.
    pub(crate) fn phase(
        self,
        along: Along,
        dir: Azimuth<T>,
        offset: impl FnOnce(T) -> T,
        band: Band,
    ) -> Result<T, PcurveCertifyError> {
        // The read's one jump is the cut of the window it is named in.
        let read = dir.principal_in(along.window(), band);
        let turns = self.turns(along, read + offset(self.mid), band)?;
        Ok(if turns == 0 {
            read
        } else {
            read - Period::angle().times(turns)
        })
    }

    /// The whole turns to take off the `along` angle `at`, read at the
    /// span's midpoint, to name it in its window (the angular one, or a
    /// sphere's latitude's, [`Window`]); for an image whose channels are
    /// read piece by piece (the projected one), the turns its deck origin
    /// takes. The turns are decided through the half-period marks about
    /// the window's centre (C4: a whole-period choice a reader tells apart
    /// goes through the marks), metered at the angle's lever ([`Levers`]).
    /// A lever of zero (an edge wholly on the axis, a pole's zero-radius
    /// parallel; at `Interval`, an enclosure reaching zero) moves nothing,
    /// so every copy is the same curve and the angle as read is kept, at
    /// every scalar alike; a lever in the band reads its marks in band,
    /// where the copy is the tie-break's.
    /// On a mark (the window's cut) both copies are the image, and the
    /// lower is taken, which puts the midpoint at the window's closed end:
    /// a tie-break (D9).
    pub(crate) fn turns(self, along: Along, at: T, band: Band) -> Result<i32, PcurveCertifyError> {
        let refused = |cause| PcurveCertifyError::Escalated {
            check: PcurveCheck::ChartWinding,
            sample: 0,
            cause,
        };
        let window = along.window();
        let lever = match along {
            Along::Azimuth => self.levers.azimuth,
            Along::Tube | Along::Sheet => self.levers.tube,
            Along::Latitude => self.levers.latitude,
        };
        // A zero lever (or an enclosure reaching zero, the structure
        // decision of `structure_nonzero`) is an angle that moves
        // nothing, a pole's zero-radius parallel: every copy names the same
        // points, and the angle as read is the copy (D9's tie-break).
        if !geom_core::structure_nonzero(lever) {
            return Ok(0);
        }
        let centre = window.centre::<T>();
        match Period::angle().decide(
            PlacementRead::ChartPlacement,
            at - centre,
            |g| Margin::metered(g, InfSpeed::new(lever)),
            band,
        ) {
            Ok(k) => Ok(k),
            Err(WalkStop {
                astride: Some([lower, _]),
                ..
            }) => Ok(lower),
            // A midpoint that names no mark (its gap no finite number), or
            // one on a mark past every turn an `i32` counts: refused, never
            // read as the angle it was (fail-loud).
            Err(WalkStop {
                miss: BranchMiss::Undecided(cause),
                astride: None,
            }) => Err(refused(cause)),
            Err(WalkStop {
                miss: BranchMiss::OnMark(_),
                astride: None,
            }) => Err(PcurveCertifyError::PlacementTurnsExceeded),
        }
    }
}

/// A carrier's own parameter interval, for a derivation no edge spans:
/// one turn `[0, τ]` of a periodic carrier, a spline's knot domain, and
/// a unit `[0, 1]` of a line, whose placement reads its lever at the
/// interval's points ([`Levers`]).
pub(crate) fn own_interval<T: Real>(carrier: &Curve3<T>) -> (T, T) {
    match carrier {
        Curve3::Line(_) => (T::zero(), T::one()),
        Curve3::Circle(..) | Curve3::Ellipse(..) | Curve3::Spiric { .. } => (T::zero(), T::tau()),
        Curve3::Nurbs(net) => net.knot_values().domain(),
        // One turn from the base knot.
        Curve3::Periodic(p) => p.base_span_in(),
    }
}

/// Derives the **exact closed-form chart image** of `carrier` on
/// `surface` — the constructor every minted cache goes through, and the
/// derive-on-demand answer for the faces that store nothing (planar
/// faces keep M2's status, C4 verbatim).
///
/// Total arithmetic with one named trilean (the periodic chart's
/// orientation): degenerate or incoherent inputs produce a pcurve whose
/// certification fails loudly rather than a guess (the established
/// posture — nothing here decides what certification can check).
///
/// The image is **placed** over the edge's span in the chart's
/// principal window (C4). A face's walk that reads it another whole
/// period over reads the row with a deck element (`topo::pcurves`),
/// never a second row. No per-sample unwrapping exists anywhere in
/// this lane.
///
/// # Errors
///
/// [`PcurveCertifyError::UnsupportedChart`] for a spline chart;
/// [`PcurveCertifyError::Incidence`] for a carrier the chart's
/// incidence test shows off it, read in band
/// ([`IncidenceRead::Undecided`]) where that test lands in the sliver
/// band. A carrier the test does not show off the chart whose class
/// reading shows none of the chart's own classes takes the general lane
/// (D3's lane choice) where one is written ([`projected::has_lane`]: a
/// circle or an ellipse on a sphere, cylinder, cone or torus, a line on a
/// cylinder or a cone, a spline on any analytic chart), and otherwise
/// refuses lever-only "not yet": `Escalated` ([`PcurveCheck::ChartClass`])
/// with the class reading's cause where it was in band, and
/// [`PcurveCertifyError::NoGeneralLane`] ([`LaneGap::Unwritten`]) where it
/// was definite.
/// Where the projected lane is taken, a conic's or a line's lane choice
/// or a spline's only image, the lane's own capability gap also ends "not yet":
/// `Escalated` ([`PcurveCheck::GeneralLane`]) where its sector or nappe
/// reading is in band, and [`PcurveCertifyError::NoGeneralLane`]
/// ([`LaneGap::Pose`]) where its partition finds no sector
/// (`general_lane_refusal`).
pub fn chart_pcurve<T: Decide>(
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<Pcurve<T>, PcurveCertifyError> {
    chart_image(
        carrier,
        None,
        projected::EndsRead::Stated(SingularEnds::default()),
        surface,
        band,
    )
}

/// [`chart_pcurve`] for an edge over `[t0, t1]`: the same image for
/// every class but a circle's or a line's projected image, which is
/// partitioned over the edge's own interval rather than over the
/// carrier's own. The door a caller holding the edge's interval takes (the mint,
/// the site mint).
///
/// # Errors
///
/// As [`chart_pcurve`].
pub fn chart_pcurve_over<T: Decide>(
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
    surface: &Surface<T>,
    band: Band,
) -> Result<Pcurve<T>, PcurveCertifyError> {
    chart_image(
        carrier,
        Some((t0, t1)),
        projected::EndsRead::Stated(SingularEnds::default()),
        surface,
        band,
    )
}

/// [`chart_pcurve_over`] for an edge whose producer states which of its
/// ends lie on the chart's singular set (`ends`, decided where the loop
/// walk decides those ends' joints): a conic's projected image on a sphere
/// reads its azimuth at a pole end off the reduced radial
/// ([`projected::PoleEnd`], [`PoleEnd::stated`]), and a spline carrier's
/// on a cone or a sphere at each end on the apex or the pole off its end
/// span's reduced radial (`projected`'s module docs, "An end on the
/// apex"). Every other image
/// is [`chart_pcurve_over`]'s.
///
/// # Errors
///
/// As [`chart_pcurve`].
pub fn chart_pcurve_over_ends<T: Decide>(
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
    ends: SingularEnds,
    surface: &Surface<T>,
    band: Band,
) -> Result<Pcurve<T>, PcurveCertifyError> {
    chart_image(
        carrier,
        Some((t0, t1)),
        projected::EndsRead::Stated(ends),
        surface,
        band,
    )
}

fn chart_image<T: Decide>(
    carrier: &Curve3<T>,
    span: Option<(T, T)>,
    ends: projected::EndsRead<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<Pcurve<T>, PcurveCertifyError> {
    let place = span.map_or_else(
        || Placement::own(carrier, surface),
        |span| Placement::over(span, carrier, surface),
    );
    // The spiric's two exact images come FIRST, because the kind has no
    // `{1, cos, sin, t}` form at all: `carrier_harmonic` answers `None`
    // for it and would turn the one carrier with a closed image on two
    // charts into a blanket refusal.
    if matches!(carrier, Curve3::Spiric { .. }) {
        return spiric_chart_pcurve(carrier, surface, place, band);
    }
    // A spline carrier has no closed form on any chart: its image is the
    // projected one, after the incidence test shows it not off the chart.
    // That image is its only lane rather than a lane choice, but a sector
    // the lane cannot partition is the same capability gap as a circle's,
    // so it ends the same way ([`general_lane_refusal`]).
    if let Curve3::Nurbs(net) = carrier {
        if !projected::has_lane(carrier, surface) {
            return Err(PcurveCertifyError::UnsupportedChart {
                chart: surface.kind(),
            });
        }
        if let Incidence::Off(margin) = net_sampled_incidence(net, span, surface, band)? {
            return Err(
                OffChart("the spline carrier does not lie on the chart").with_margin(
                    OffMargin::Past(margin),
                    surface,
                    carrier,
                ),
            );
        }
        return projected::project_ending(carrier, span, ends, surface, band)
            .map(|image| Pcurve::Projected(Box::new(image)))
            .map_err(|refused| {
                general_lane_refusal(refused, LaneImage::Projected, carrier, surface)
            });
    }
    match derive_class(carrier, surface, place, band) {
        Ok((image, _)) => Ok(image),
        Err(Underived::Refused(e)) => Err(e),
        // D3's lane choice: a class not shown, on a carrier the incidence
        // test does not show off the chart, takes the general lane where
        // one is written ([`projected::has_lane`]); every other pair
        // refuses lever-only "not yet" ([`PcurveCheck::ChartClass`]):
        // with the class reading's cause where it was in band.
        Err(Underived::General { shown, undecided }) => match undecided {
            _ if projected::has_lane(carrier, surface) => {
                projected::project_ending(carrier, span, ends, surface, band)
                    .map(|image| Pcurve::Projected(Box::new(image)))
                    .map_err(|refused| {
                        general_lane_refusal(refused, LaneImage::Projected, carrier, surface)
                    })
            }
            Some(cause) => Err(incidence::class_escalated(shown, cause)),
            None => Err(PcurveCertifyError::NoGeneralLane {
                chart: surface.kind(),
                carrier: carrier.kind(),
                gap: LaneGap::Unwritten,
            }),
        },
    }
}

/// **The mint's own image refused by its certificate, as the lane's
/// gap** (D3): the image a lane choice takes because no class was shown,
/// just derived for the edge, refused by its certificate where the lane
/// does not yet certify the pose. It ends "not yet" as the lane's other
/// gaps do ([`general_lane_refusal`], the one place they are relabelled):
///
/// - a conic's or a line's projected image ([`chart_pcurve_over`]), on
///   its sector, its metre conversion's lever or its envelope;
/// - a fit on a spline chart ([`Pcurve::Fitted`]: `topo`'s mint, at
///   `general_image_lane`'s: the carrier's one image on the wall), on any
///   bound of its miss ([`LaneImage::Fitted`]). A stated net
///   ([`Pcurve::General`]) is no lane's choice: its refusal is its own
///   term.
///
/// Read by the doors that certify an image they just derived (the
/// mint's walk, `topo::pcurves`), never by one that re-certifies a
/// stored row: there an envelope refusal says the row is wrong (a copy
/// lifted off its deck, an image moved off its carrier, a row of another
/// carrier) and ends as its own term. Every other image passes through,
/// a spline's net among them, whose only image this is.
#[must_use]
pub fn minted_refusal<T: Real>(
    refused: PcurveCertifyError,
    image: &Pcurve<T>,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
) -> PcurveCertifyError {
    let lane = match image {
        Pcurve::Projected(_)
            if matches!(
                carrier,
                Curve3::Circle(..) | Curve3::Ellipse(..) | Curve3::Line(_)
            ) =>
        {
            LaneImage::Projected
        }
        Pcurve::Fitted(_) => LaneImage::Fitted,
        _ => return refused,
    };
    #[cfg(test)]
    if lane == LaneImage::Fitted && mutants::general_image_class_gate(carrier) == Some(false) {
        return refused;
    }
    #[cfg(test)]
    if mutants::lane_envelope_bound() {
        return refused;
    }
    general_lane_refusal(refused, lane, carrier, surface)
}

/// [`minted_refusal`] of a net the lane fitted and its door refused
/// before admitting it, so no `Pcurve::Fitted` exists to key on: the net
/// is a proposal (a fit in all but admission), so its refusal is relabelled
/// as a fit's ([`LaneImage::Fitted`]), and only its kind is read, never
/// its net.
pub(crate) fn minted_general_refusal<T: Real>(
    refused: PcurveCertifyError,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
) -> PcurveCertifyError {
    #[cfg(test)]
    if mutants::general_image_class_gate(carrier) == Some(false) {
        return refused;
    }
    #[cfg(test)]
    if mutants::lane_envelope_bound() {
        return refused;
    }
    general_lane_refusal(refused, LaneImage::Fitted, carrier, surface)
}

/// Which general image a refusal [`general_lane_refusal`] relabels was
/// certifying: what its sampled residual reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LaneImage {
    /// The projected image: its point at a sample is the chart's own
    /// reading of the carrier's point, so the sampled residual is the
    /// carrier's distance and stays the carrier's.
    Projected,
    /// A fit on a spline chart ([`Pcurve::Fitted`]): its point at a sample is a
    /// foot its producer measured, so the sampled residual, like the
    /// hull's, bounds the carrier's distance from above, and only the
    /// chart's incidence read, taken before the image, shows a carrier
    /// off.
    Fitted,
}

/// The lever of a [`LaneGap::Pose`]: the one sentence both
/// [`PcurveCertifyError::NoGeneralLane`]'s and
/// [`crate::CertifyError::NoGeneralLane`]'s Display give it.
pub(crate) const POSE_LEVER: &str = "a carrier through a pole, the cone's apex or the torus's \
     core has no one-branch image there; split the edge at it, or re-aim the chart's axis away \
     from it";

/// **Why D3's lane choice found no general image** for a carrier the
/// chart's incidence test does not show off it
/// ([`PcurveCertifyError::NoGeneralLane`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneGap {
    /// No general lane is written for this (chart, carrier) pair
    /// ([`projected::has_lane`]); an analytic chart's alone, since a
    /// spline chart's general lane is its `General` image.
    Unwritten,
    /// The lane is written for the pair but does not image this pose: its
    /// partition found no piece sector ([`projected::SectorChannel`])
    /// within its refinement cap.
    Pose {
        /// The piece whose sector failed.
        piece: u32,
        /// The channel that failed.
        channel: projected::SectorChannel,
    },
    /// The lane images this pose, but its certificate does not bound the
    /// image's miss inside the band: check 4's envelope, an upper bound on
    /// the miss, refused it ([`ENVELOPE_LEVER`]).
    Envelope,
    /// A spline chart's lane images this carrier, but its fit, made
    /// through the carrier's feet at the structure their
    /// measured miss asked for, does not follow the carrier inside the
    /// band: the certificate's bound on the image's miss refused it
    /// ([`IMAGE_LEVER`]).
    Image,
}

/// The lever of a [`LaneGap::Envelope`]: the one sentence both
/// [`PcurveCertifyError::NoGeneralLane`]'s and
/// [`crate::CertifyError::NoGeneralLane`]'s Display give it.
pub(crate) const ENVELOPE_LEVER: &str = "the general image's certificate bounds the carrier's \
     miss from above, and over this edge that bound does not fit inside the band; a shorter \
     edge, away from the chart's singular set, reads a tighter one";

/// The lever of a [`LaneGap::Image`]: the one sentence both
/// [`PcurveCertifyError::NoGeneralLane`]'s and
/// [`crate::CertifyError::NoGeneralLane`]'s Display give it.
pub(crate) const IMAGE_LEVER: &str = "the image of a carrier on a spline chart is \
     fitted through the carrier's feet, and over this edge its fit does not follow the carrier \
     inside the band; a shorter edge reads a finer one";

/// **The general lane's refusal at the mint**: the one place a
/// general-lane refusal is relabelled, read from both of `chart_image`'s
/// calls of the lane (a circle's lane choice and a spline's only image)
/// and, through [`minted_refusal`], from the mint's certificate of a
/// lane choice's own fresh image; nothing in `projected` learns of
/// either. The lane's own capability gap on a carrier the incidence test
/// does not show off the chart ends "not yet"
/// ([`PcurveCheck::GeneralLane`]):
///
/// - its partition's sector reading (and, for a cone net or circle, the
///   nappe `chart_of` reads at its midpoint), and check 4's sector and
///   metre-conversion lever: in band as an escalation of that check,
///   decided as [`LaneGap::Pose`];
/// - check 4's envelope (an upper bound on the miss,
///   [`PcurveCheck::bounds_a_miss`]), which only the certificate reads: in
///   band as the same escalation, decided as [`LaneGap::Envelope`].
///
/// A spline chart's fit ([`LaneImage::Fitted`]) is the
/// lane's own fit, so every bound its certificate reads on the image's
/// miss ends as that lane's gap: its sampled residual, the hull's two
/// limbs at their value and their sup, and its envelope, in band as the
/// same escalation and decided as [`LaneGap::Image`].
///
/// Every other refusal stays as it is: the deck's placement
/// (`Placement::turns`) refuses only a poisoned midpoint or one past every
/// turn an `i32` counts, and the kind and chart refusals are fenced off
/// before the call: for the projected image by [`projected::has_lane`],
/// and for a fit by its producer, which images on a spline
/// chart alone (`general_image_lane`), and by [`minted_refusal`], which
/// hands this a minted image alone.
fn general_lane_refusal<T: Real>(
    refused: PcurveCertifyError,
    lane: LaneImage,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
) -> PcurveCertifyError {
    let gap = |gap| PcurveCertifyError::NoGeneralLane {
        chart: surface.kind(),
        carrier: carrier.kind(),
        gap,
    };
    let general = lane == LaneImage::Fitted;
    let hull = |limb| matches!(limb, SsiLimb::HullValueChart | SsiLimb::HullSupChart);
    match refused {
        PcurveCertifyError::Escalated {
            check: PcurveCheck::MapResidual,
            sample,
            cause,
        } if general => PcurveCertifyError::Escalated {
            check: PcurveCheck::GeneralLane,
            sample,
            cause,
        },
        PcurveCertifyError::FittedEscalated {
            decision: SsiDecision::Limb(limb),
            cause,
        } if general && hull(limb) => PcurveCertifyError::Escalated {
            check: PcurveCheck::GeneralLane,
            sample: 0,
            cause,
        },
        PcurveCertifyError::ResidualExceeded {
            check: PcurveCheck::MapResidual,
            ..
        } if general => gap(LaneGap::Image),
        PcurveCertifyError::FittedLimb { limb, .. } if general && hull(limb) => gap(LaneGap::Image),
        PcurveCertifyError::Escalated {
            check: PcurveCheck::Sector,
            sample,
            cause,
        } => PcurveCertifyError::Escalated {
            check: PcurveCheck::GeneralLane,
            sample,
            cause,
        },
        PcurveCertifyError::Escalated {
            check: check @ (PcurveCheck::Envelope | PcurveCheck::EnvelopeTerm(_)),
            sample,
            cause,
        } if check.bounds_a_miss() => PcurveCertifyError::Escalated {
            check: PcurveCheck::GeneralLane,
            sample,
            cause,
        },
        PcurveCertifyError::SectorRefused { piece, channel } => {
            gap(LaneGap::Pose { piece, channel })
        }
        PcurveCertifyError::ResidualExceeded {
            check: check @ (PcurveCheck::Envelope | PcurveCheck::EnvelopeTerm(_)),
            ..
        } if check.bounds_a_miss() => gap(if general {
            LaneGap::Image
        } else {
            LaneGap::Envelope
        }),
        other => other,
    }
}

/// The largest exact distance from `surface` ([`chart_distance`]) of
/// `at(t)` at the parameters `ts`: an evenly spaced schedule
/// ([`sample_schedule`]) or a line's ends and critical points
/// (`line_incidence`). A poisoned distance is carried to the decision rather than dropped by
/// `max`. Returned with the samples' reach: their largest offset from
/// the chart's anchor, plus the chart's own size, the scale every
/// coordinate the distance is computed from is rounded at.
fn farthest_at<T: Real>(
    surface: &Surface<T>,
    ts: impl IntoIterator<Item = T>,
    at: impl Fn(T) -> Point3<T>,
) -> (T, T) {
    let placed = surface.frame().zip(geom::cover::own_size(surface));
    // As [`chart_distance`]'s.
    let (frame, size) = placed.unwrap_or_else(|| {
        unreachable!("farthest_at: the incidence test reads a chart with a distance")
    });
    ts.into_iter().fold((T::zero(), size), |(far, reach), t| {
        let p = at(t);
        let far = farther(far, chart_distance(surface, p));
        (far, reach.max((p - frame.origin()).norm() + size))
    })
}

/// [`INCIDENCE_SAMPLES`] + 1 evenly spaced parameters of `[t0, t1]`, its
/// ends included.
fn sample_schedule<T: Real>((t0, t1): (T, T)) -> impl Iterator<Item = T> {
    (0..=INCIDENCE_SAMPLES).map(move |i| T::station(t0, t1, i, INCIDENCE_SAMPLES))
}

/// **The mint's incidence read alone** (D3), for a door that meters an
/// image it was handed rather than one the mint derived (a description's
/// stated image, a stored one restated at rest), or that decides an
/// edge's place on its face with no image at all (`topo`'s planar tier):
/// whether `carrier` lies on `surface`'s chart over `[t0, t1]`, read as
/// [`chart_pcurve`] reads it before it images, in the carrier's own
/// frame and less its rounding, so a carrier off its face ends as that
/// read and never as another decider's arithmetic. A conic is on its chart
/// where the edge is, whether or not the rest of its turn is
/// ([`incidence::incident_read`]). On a spline chart, a bounded patch, the
/// read is by the chart's control hulls (`spline_incidence`).
///
/// # Errors
///
/// The read's refusal, [`PcurveCertifyError::Incidence`]: read off for
/// a definite miss, at a pose for a pose, and in band
/// ([`IncidenceRead::Undecided`]) otherwise. On a spline chart, read off
/// for a carrier a sample of which is shown off the chart, and in band
/// where none is and some sample is read in band, unsettled at the walk's
/// caps, or unreadable (a net that does not cut, a weight not shown
/// positive).
pub fn read_incidence<T: Decide>(
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
    surface: &Surface<T>,
    band: Band,
) -> Result<(), PcurveCertifyError> {
    read_shown(carrier, (t0, t1), surface, band).map(drop)
}

/// [`read_incidence`], with the read's witness where the closed-form
/// test took it ([`incidence::Incident`]): the one read of the carrier on
/// its chart that a certification carries to check 4's re-derivation
/// (`Placement::shown`). `None` where no closed-form test reads (a
/// spline chart's hull read, or a spline carrier's own test), which has
/// no class arm to carry it to.
fn read_shown<T: Decide>(
    carrier: &Curve3<T>,
    span: (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Result<Option<incidence::Incident>, PcurveCertifyError> {
    #[cfg(test)]
    if surface.spline_chart().is_some() && mutants::spline_shown_unread() {
        return Ok(None);
    }
    span_incidence(carrier, span, surface, band).map(|read| read.shown)
}

/// What [`span_incidence`] read of a carrier on its chart.
struct SpanIncidence<T> {
    /// The read's witness ([`read_shown`]).
    shown: Option<incidence::Incident>,
    /// Where the read is a line's on an analytic chart, the supremum of the
    /// line's distance from the chart over the span, with its decision
    /// ([`incidence::incident_read`]).
    line: Option<(T, ProofSought)>,
}

/// [`read_incidence`]'s one body.
fn span_incidence<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Result<SpanIncidence<T>, PcurveCertifyError> {
    if let Curve3::Nurbs(net) = carrier
        && surface.spline_chart().is_none()
    {
        return match net_sampled_incidence(net, Some((t0, t1)), surface, band)? {
            Incidence::Off(margin) => Err(OffChart("the spline carrier does not lie on the chart")
                .with_margin(OffMargin::Past(margin), surface, carrier)),
            Incidence::On => Ok(SpanIncidence {
                shown: None,
                line: None,
            }),
        };
    }
    let place = Placement::over((t0, t1), carrier, surface);
    let (shown, line) = incidence::incident_read(carrier, surface, place, band)?;
    let shown = surface.spline_chart().is_none().then_some(shown);
    Ok(SpanIncidence { shown, line })
}

/// **A certificate door, ended by the carrier's incidence read** (D3):
/// the one home of when each door reads whether `carrier` lies on
/// `surface`'s chart over `asked` (the span the door is asked about),
/// with `door` the door's own checks over `certified` (the span its
/// certificate covers).
///
/// - **An analytic chart** reads before `door`, which is handed the
///   read's witness for check 4's re-derivation ([`read_shown`]).
/// - **A spline chart** reads on refusal: `door` runs first, and the read
///   ends its refusal where the read refuses, a carrier shown off its
///   wall as an [`IncidenceRefusal`] read off and one in band of it in the
///   read's lever, never as the image's own bound. Where `certified` is
///   shown to cover `asked` a door that holds is taken as it stands;
///   anywhere else the read is taken over `asked`, whatever the door
///   answered. An edge's lanes judge their refusals by both walls of the
///   edge, and rank a definite one before a read in band
///   (`certify`'s `spline_lane_refusal`, which says why the rules differ).
///
/// That skip is sound for a door whose certificate that holds bounds the
/// carrier within the band of the wall over `certified`, as the pcurve
/// certificate doors' envelopes do (a sup over the span); a door whose
/// meter is sampled bounds nothing between its samples, so it holds no
/// certificate this rule may take as it stands.
///
/// `refused` carries the read's refusal into the door's own vocabulary.
fn incidence_ended<T: Decide, R, E>(
    carrier: &Curve3<T>,
    asked: (T, T),
    certified: (T, T),
    surface: &Surface<T>,
    band: Band,
    refused: impl Fn(PcurveCertifyError) -> E,
    door: impl FnOnce(Option<incidence::Incident>) -> Result<R, E>,
) -> Result<R, E> {
    let read = || read_shown(carrier, asked, surface, band);
    if surface.spline_chart().is_none() {
        return door(read().map_err(&refused)?);
    }
    let got = door(None);
    if got.is_err() || !covers(certified, asked) {
        read().map_err(refused)?;
    }
    got
}

/// **A certificate door, ended by the carrier's incidence read** (D3),
/// for a door that takes no witness: the one home's rule
/// (`incidence_ended`), which reads an analytic chart before `door` and a
/// spline chart where `door` refuses or where `certified` is not shown to
/// cover `asked`. Its caller is a stored fitted image restated at a
/// scalar with no fitted door ([`PcurveCache::certify_stated_image`]).
///
/// # Errors
///
/// `door`'s refusal, or the read's carried into `door`'s vocabulary by
/// `refused`.
pub fn incidence_ended_unwitnessed<T: Decide, R, E>(
    carrier: &Curve3<T>,
    asked: (T, T),
    certified: (T, T),
    surface: &Surface<T>,
    band: Band,
    refused: impl Fn(PcurveCertifyError) -> E,
    door: impl FnOnce() -> Result<R, E>,
) -> Result<R, E> {
    incidence_ended(carrier, asked, certified, surface, band, refused, |_| {
        door()
    })
}

/// Whether `certified` is shown to hold `asked`: `c0 ≤ a0 ≤ a1 ≤ c1`, each
/// step read in exact order ([`geom_core::k_stats::param_order`]), so a
/// reversed span asked about is not held by a forward one. An order that
/// does not decide, as an enclosure straddling an end reads, is not shown.
fn covers<T: Decide>((c0, c1): (T, T), (a0, a1): (T, T)) -> bool {
    [(a0, c0), (a1, a0), (c1, a1)].into_iter().all(|(s, t)| {
        matches!(
            geom_core::k_stats::param_order(PlacementRead::SpanCovered, s, t),
            Ok(Sign::Positive | Sign::Zero)
        )
    })
}

/// **The mint's incidence read of one point** (D3): whether `point` lies
/// on `surface`'s chart, read by the same decider as a carrier's
/// ([`read_incidence`]), in the point's own frame (the chart's anchor
/// slid to its foot nearest the point) and less its rounding, so a
/// corner far from its plane's anchor is read on where it lies on, at
/// every distance. `topo`'s planar tier reads a flat face's corners here.
/// On a spline chart the point is read by the chart's control hulls
/// (`spline_incidence`), walked once.
///
/// # Errors
///
/// As [`read_incidence`]: [`PcurveCertifyError::Incidence`], read off
/// for a definite miss and in band ([`IncidenceRead::Undecided`])
/// otherwise.
pub fn read_point_incidence<T: Decide>(
    point: Point3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<(), PcurveCertifyError> {
    point_incidence(point, surface, band).map(drop)
}

/// [`read_point_incidence`]'s one body: its verdict, and on an analytic
/// chart the point's distance from it with its decision
/// ([`incidence::point_read`]).
fn point_incidence<T: Decide>(
    point: Point3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<Option<(T, ProofSought)>, PcurveCertifyError> {
    incidence::point_read(point, surface, band)?.map_err(|margin| point_off(margin, point, surface))
}

/// The refusal of a point read off the chart.
fn point_off<T: geom_core::Real>(
    margin: geom_core::MarginDiag,
    point: Point3<T>,
    surface: &Surface<T>,
) -> PcurveCertifyError {
    OffChart(
        "the point is not on the chart: its distance from it is past the band (a point is read \
         as a line through it in no direction, so the carrier kind named is that probe's)",
    )
    .with_margin(
        OffMargin::Past(margin),
        surface,
        &incidence::point_probe(point),
    )
}

/// **A read's held distance as a record, minted where the scalar
/// certifies** ([`crate::Recorded`]): the distance a read decided zero,
/// with its decision. The read itself is generic and runs at every
/// scalar; only the record is a certify half, so a dual reads the same
/// verdict and holds none (the `geom-core` README, DL5.3).
struct Mint<T>(Option<(T, ProofSought)>);

impl<T: geom_core::Real> geom_core::CertifyHalf<T> for Mint<T> {
    type Record = Option<crate::Recorded<T>>;
    type Finding = PcurveCertifyError;
    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half (geom-core README DL5.3): the
    // clause on CertifyHalf::run, which makes a half no function at a dual; reads no bracket
    fn run(self) -> Result<Self::Record, PcurveCertifyError>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        Ok(self
            .0
            .map(|(value, sought)| crate::Recorded::of(value, sought)))
    }
}

/// **[`read_incidence`], its residual held where the scalar
/// certifies**: the one read, its verdict, and on a certifying scalar the
/// record of what it decided ([`Mint`]): for a line read on an analytic
/// chart, the supremum of its distance from the chart over the span with
/// how its zero was decided ([`crate::Recorded`]); `None` for every other
/// read.
///
/// # Errors
///
/// As [`read_incidence`].
pub fn read_incidence_held<T: Decide>(
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
    surface: &Surface<T>,
    band: Band,
) -> Result<T::Carries<Option<crate::Recorded<T>>>, PcurveCertifyError> {
    let read = span_incidence(carrier, (t0, t1), surface, band)?;
    let record = T::certified(Mint(read.line))?;
    Ok(record)
}

/// **A bound on how far a conic stands from a plane over `span`**, held where
/// the scalar certifies: `None` for any other carrier or chart, where the
/// bound is not finite, and at a point scalar, whose value is a rounded
/// reading and no bound. It is the bound the incidence read decides where a
/// conic's turn does not show it on the plane ([`conic_height_sup`]); where the
/// turn does, that read is of samples, which bound nothing between them.
///
/// The bound is its enclosure's upper end. Nothing is decided here.
pub fn conic_off_plane<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
) -> T::Carries<Option<f64>> {
    let read = match (surface, carrier.conic(), T::WITNESS) {
        (Surface::Plane { frame }, Some(conic), geom_core::Witness::Exact) => {
            Some(conic_height_sup(conic.position(), frame, (t0, t1)))
        }
        _ => None,
    };
    let Ok(bound) = upper_end(read);
    bound
}

/// **A bound on how far a conic at `position` stands from the plane at `frame`
/// over the span `(t0, t1)`**, in metres. Its height along the plane's normal
/// is a first-degree trigonometric function, whose sup over the span is
/// [`first_degree_sup`]'s; what the height's numbers and the sum were rounded
/// by is added, so that it bounds the exact height at a point scalar too.
fn conic_height_sup<T: Real>(
    position: geom::Position<T>,
    frame: &geom::Frame<T>,
    (t0, t1): (T, T),
) -> T {
    let half = T::from_f64(0.5);
    let (middle, w) = ((t0 + t1) * half, (t1 - t0).abs() * half);
    let [value, first, second, _] = position.height(frame.origin(), frame.axis()).jet_at(middle);
    let (reach, bend) = (w.min(T::one()), (w.powi(2) * half).min(T::from_f64(2.0)));
    let over = |[v, f, s]: [T; 3]| v + f * reach + s * bend;
    let jets = [value, first, second];
    let rounded = over(jets.map(|d| d.error)) + rounding_charge(over(jets.map(|d| d.value.abs())));
    first_degree_sup(jets.map(|d| d.value), w) + rounded
}

/// `x`'s [`UpperEnd`], held where the scalar certifies.
fn upper_end<T: Real>(x: Option<T>) -> Result<T::Carries<Option<f64>>, core::convert::Infallible> {
    let bound = T::certified(UpperEnd(x))?;
    Ok(bound)
}

/// A number's certified upper end, where it is finite ([`conic_off_plane`]).
struct UpperEnd<T>(Option<T>);

impl<T: geom_core::Real> geom_core::CertifyHalf<T> for UpperEnd<T> {
    type Record = Option<f64>;
    type Finding = core::convert::Infallible;
    // bounds: certify-half — 2026-12-28, the clause on CertifyHalf::run, which makes a half no
    // function at a dual; reads the upper end of the number it holds
    fn run(self) -> Result<Self::Record, core::convert::Infallible>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        let ends = self.0.and_then(|x| x.certified_bracket());
        Ok(ends.map(|ends| ends.hi()).filter(|hi| hi.is_finite()))
    }
}

/// **[`read_point_incidence`], its residual held where the scalar
/// certifies**: the one read, its verdict, and on a certifying scalar the
/// record of what it decided ([`Mint`]): on an analytic chart, the point's
/// distance from it with how its zero was decided ([`crate::Recorded`]);
/// `None` on a spline chart.
///
/// # Errors
///
/// As [`read_point_incidence`].
pub fn read_point_incidence_held<T: Decide>(
    point: Point3<T>,
    surface: &Surface<T>,
    band: Band,
) -> Result<T::Carries<Option<crate::Recorded<T>>>, PcurveCertifyError> {
    let held = point_incidence(point, surface, band)?;
    let record = T::certified(Mint(held))?;
    Ok(record)
}

/// The sampled incidence test of a spline carrier: [`chart_incidence`]'s,
/// at [`INCIDENCE_SAMPLES`] points of the edge's interval `span`, or of
/// the knot domain where none is given: the net past the edge's ends is
/// not the edge's. A lower bound on the net's distance from the chart,
/// so its `Off` is definite and its `On` shows only that no sample is
/// off; the bound over the span is [`read_net_bound`].
///
/// **On a plane, at an enclosure scalar, the samples' distance is also held
/// under the control points'** ([`plane_net_reach`]), and the smaller is read:
/// both bound it. A sample point is evaluated at a parameter that is an
/// enclosure, which is wide where the knots are close together; a control
/// point has no parameter. A read off takes both past the band, so no control
/// point alone reads the curve off.
fn net_sampled_incidence<T: Decide>(
    net: &NurbsCurve3<T>,
    span: Option<(T, T)>,
    surface: &Surface<T>,
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    let span = span.unwrap_or_else(|| net.knot_values().domain());
    let ts = sample_schedule(span);
    let sampled = charged_distance(surface, ts, |t| net.eval(t), T::zero(), band);
    let distance = match T::WITNESS {
        geom_core::Witness::Exact => {
            plane_net_reach(net, span, surface).map_or(sampled, |reach| sampled.min(reach))
        }
        _ => sampled,
    };
    Ok(
        match decided_distance(ChartIncidence::Spline, distance, band)? {
            Ok(_) => Incidence::On,
            Err(margin) => Incidence::Off(margin),
        },
    )
}

/// **The farthest from a plane that the control points `net`'s curve over
/// `span` rests on stand**, which no point of the curve there is past. `None`
/// for any other chart, and where the span is not shown to lie inside the knot
/// domain.
///
/// The distance from a plane, signed, is affine in the point. So along the curve
/// it is the spline of the control points' signed distances, on the same knots
/// and weights: at each parameter a mean of them, weighted by `Nᵢwᵢ / Σ Nⱼwⱼ`.
/// - **Inside the knot domain** no `Nᵢ` is negative, and a net's weights are
///   positive by construction ([`NurbsCurve3::new`]), so the mean is no farther
///   from zero than the farthest of them. Past the domain the curve is the end
///   span's polynomial run on ([`NurbsCurve3::eval`]), where some `Nᵢ` are
///   negative and the curve leaves its control points behind.
/// - Every `Nᵢ` is zero on the span but those of the knot spans it meets.
///
/// Each distance is computed in the scalar's own arithmetic, which at an
/// enclosure scalar holds its rounding.
fn plane_net_reach<T: Decide>(net: &NurbsCurve3<T>, span: (T, T), chart: &Surface<T>) -> Option<T> {
    if !flat(chart) {
        return None;
    }
    let knots = net.knot_values();
    let (lo, hi) = knots.domain();
    let ends = |t: T| t.structure_ends().map(geom_core::Ends::pair);
    let (from, to) = (ends(span.0)?, ends(span.1)?);
    if !(ends(lo)?.1 <= from.0 && from.1 <= to.0 && to.1 <= ends(hi)?.0) {
        return None;
    }
    let first = knots.locate(span.0)?.0.span().first_control();
    let last = *knots.locate(span.1)?.1.span().window().end();
    let under = net.control().get(first..=last)?;
    let far = under.iter().map(|&p| chart_distance(chart, p));
    Some(far.fold(T::zero(), farther))
}

/// Whether the chart is a plane: a signed height over it is affine in the
/// point, as [`plane_net_reach`] asks.
fn flat<T: Real>(surface: &Surface<T>) -> bool {
    matches!(surface, Surface::Plane { .. })
}

/// The larger of two distances; a poisoned one is carried, not dropped by
/// `max`.
fn farther<T: Real>(far: T, d: T) -> T {
    if far.is_poison() || d.is_poison() {
        d + far
    } else {
        far.max(d)
    }
}

/// **A spline net's incidence on an analytic chart, bounded over the
/// span** (D3): the sampled read ([`read_incidence`]), whose definite
/// miss at a sample ends as it does at every door (its reading in band,
/// a lower bound or an enclosure that does not decide, shows neither
/// side), then limb 2's reading of the net's distance from the chart
/// over `[t0, t1]`
/// ([`limb2_offset_sup`]: the chart's canonical composite along the net,
/// a bound per part converted to metres, the parts halved where the bound
/// does not clear), decided as the edge certificate decides limb 2
/// ([`crate::edge_nurbs::limb2`]). So a net off its chart between every
/// sample does not read on. `offset` is that reader at the certifying
/// scalar ([`limb2_offset_sup`] itself), handed in by the certificate's
/// engine, which holds the scalar's bracket bound; it is read over
/// `window` only where the sampled read showed no miss.
///
/// - The bound within the band: on, and the bound is the answer, in
///   metres.
/// - A measured miss past the band at a break: off
///   ([`IncidenceRead::Off`]).
/// - Anything else (a floor or a bound in the band, an enclosure that
///   neither clears nor misses, a composite with no certified bound):
///   in band ([`IncidenceRead::Undecided`]), the read's lever. An upper
///   bound past the band shows no miss, so it never reads off.
///
/// # Errors
///
/// [`PcurveCertifyError::Incidence`], read off or in band as above.
pub(crate) fn read_net_bound<T: Decide>(
    carrier: &Curve3<T>,
    window: (T, T),
    surface: &Surface<T>,
    band: Band,
    offset: impl FnOnce(
        &Curve3<T>,
        (T, T),
        &Surface<T>,
        Band,
    ) -> Result<projected::OffsetRead, PcurveCertifyError>,
) -> Result<f64, PcurveCertifyError> {
    debug_assert!(
        surface.spline_chart().is_none() && carrier.kind() == geom::CurveKind::Nurbs,
        "read_net_bound reads a spline net on an analytic chart"
    );
    let sampled = read_incidence(carrier, window.0, window.1, surface, band);
    #[cfg(test)]
    if mutants::net_bound_sampled() {
        return sampled.map(|()| 0.0);
    }
    if let Err(sampled) = sampled
        && !matches!(&sampled, PcurveCertifyError::Incidence(r) if !r.read().is_definite())
    {
        return Err(sampled);
    }
    let read = offset(carrier, window, surface, band);
    let bound = read.as_ref().map_or(f64::NAN, projected::OffsetRead::upper);
    crate::edge_nurbs::limb2(carrier, window, surface, read, band)
        .map(|_| bound)
        .map_err(|refusal| net_bound_refusal::<T>(refusal, surface, carrier, band))
}

/// **What [`read_net_bound`] ends a refusal of limb 2 as**: a measured
/// miss off the chart; anything limb 2 decided in band, its escalation;
/// an upper bound that does not clear, or no certified bound at all, a
/// distance undecided from zero to the bound
/// (`EnvelopeRead::NetBoundStraddle`), since an upper bound shows no miss
/// and the sampled read showed none; a carrier with no certified net (its
/// data not finite), unreadable. "No bound" is an infinite one.
fn net_bound_refusal<T: Decide>(
    refusal: crate::edge_nurbs::AnalyticRung3Refusal,
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    band: Band,
) -> PcurveCertifyError {
    use crate::edge_nurbs::AnalyticRung3Refusal as R;
    let unshown = |bound: f64| {
        let bound = if bound.is_nan() { f64::INFINITY } else { bound };
        match geom_core::k_stats::decide_reported(
            EnvelopeRead::NetBoundStraddle,
            Margin::<T>::at_most(bound),
            band,
        ) {
            Err(cause) => cause,
            Ok(_) => unreachable!("limb 2 reads its limit only on a bound it did not decide zero"),
        }
    };
    incidence_escalated(match refusal {
        R::Limb { margin, .. } => {
            return OffChart(
                "the spline carrier's distance from the chart is past the band over its span",
            )
            .with_margin(OffMargin::Past(margin), surface, carrier);
        }
        R::Stalled { cause, .. } | R::Escalated { cause, .. } => cause,
        R::KernelLimit { bound, .. } => unshown(bound).erased(),
        R::NoOffsetBound { .. } => unshown(f64::INFINITY).erased(),
        R::CarrierEnclosure(_) => spline_incidence::unreadable(band),
        R::NoTubeEnclosure { .. }
        | R::PastReach { .. }
        | R::TubeStraddles { .. }
        | R::TubeNotOneArc { .. }
        | R::Unsupported { .. }
        | R::Tube(_)
        | R::OutsideVocabulary => unreachable!(
            "net_bound_refusal: limb 2 against one operand refuses its bound, its miss or its \
             net, never the tube's or the pair's: {refusal:?}"
        ),
    })
}

/// The two iso families of an analytic chart: `U` the `u = const`
/// lines (a cylinder's or cone's rulings, a sphere's or torus's
/// meridians), `V` the `v = const` lines (rims and parallels).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsoFamily {
    /// `u = const`.
    U,
    /// `v = const`.
    V,
}

/// **What [`chart_iso_family`] read**: the family, and the Zero its
/// class gates decided, the largest of them
/// ([`geom_core::MarginDiag::worst`]). A door that acts on the family
/// records that Zero (the boolean's edge join, `[coincidence.door]`); a
/// door that only picks a form reads `family`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IsoReading {
    /// The family.
    pub family: IsoFamily,
    /// The Zero the class gates decided, `None` where none did. The
    /// incidence test's margin is not here: what it measured is read
    /// only by certification (`geom-core` DL5.3).
    pub zero: Option<geom_core::MarginDiag>,
}

/// Why [`chart_iso_family`] names no family.
#[derive(Clone, Debug, PartialEq)]
pub enum IsoFamilyRefusal {
    /// The chart image's derivation refused ([`chart_pcurve`]'s).
    Image(PcurveCertifyError),
    /// The cylinder arm's class reading was in the band
    /// (`ChartClass::RadialMoving`): a ruling or a moving carrier,
    /// undecided; or it was whether a conic round it is level
    /// (`ChartClass::CylinderAxial`). The mint takes the general form
    /// there (D3), which lies on no family, so the family is the
    /// question. Its sentence is the question ([`ISO_FAMILY_CLAUSE`]) and
    /// the payload, with no ending; the join, which holds it, reads the
    /// escalation and writes its own sentence on the same clause.
    Undecided(Indeterminate),
}

/// What the chart-class reading of [`chart_iso_family`] asks of an
/// edge, after "whether": the one spelling of that question.
pub const ISO_FAMILY_CLAUSE: &str = "runs along a ruling of its chart or around it";

/// `at` ends the image's own refusal at the door that reads it; `None`
/// writes the payload alone, as `Display` does.
impl IsoFamilyRefusal {
    fn write(&self, f: &mut core::fmt::Formatter<'_>, at: Option<ReadAt>) -> core::fmt::Result {
        match self {
            Self::Image(e) => write!(f, "{}", crate::recourse::read_at(e, at)),
            Self::Undecided(diag) => write!(
                f,
                concat!("whether the edge {}", geom_core::undecided!(), ": {}"),
                ISO_FAMILY_CLAUSE,
                diag.payload()
            ),
        }
    }
}

crate::ended_by_write!(IsoFamilyRefusal);

/// The iso family the image of `carrier` over the edge's span `[t0, t1]`
/// on `surface`'s chart lies on, read off the class arm
/// [`chart_pcurve_over`]'s derivation selects for it, so the family is
/// the mint's own structure. The span is the edge's: a sheet's meridian
/// circle leaves the sheet past its apexes, so only the part an edge holds
/// is on it, and a line's ruling reading is metered over it. `None` for a
/// planar chart, a spiric carrier, a spline one whose image is the projected
/// one, and an image on no family (a cylinder's
/// oblique section or a line shown off its rulings, a cone's tilted
/// section or a line shown off its generators, a torus's Villarceau
/// circle).
///
/// # Errors
///
/// [`IsoFamilyRefusal::Image`] with [`chart_pcurve_over`]'s refusal, and
/// [`IsoFamilyRefusal::Undecided`] where the cylinder's or the cone's
/// ruling reading, or a cylinder's level one, is in the band, where the
/// mint takes the general form.
pub fn chart_iso_family<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Result<Option<IsoReading>, IsoFamilyRefusal> {
    // A carrier shown none of the chart's classes where the pair has a general
    // lane takes the general image, on no family. No chart has a class for a
    // spline, so it is asked of the lane alone.
    let general = || projected::has_lane(carrier, surface);
    match carrier {
        Curve3::Spiric { .. } => return Ok(None),
        Curve3::Nurbs(_) if general() => return Ok(None),
        _ => {}
    }
    let place = Placement::over((t0, t1), carrier, surface);
    let mut zero = None;
    let derivation = match derive_class_zero(carrier, surface, place, band, &mut zero) {
        Ok((_, derivation)) => derivation,
        // A ruling reading in band; any other class reading in band
        // keeps its own ending.
        Err(Underived::General {
            undecided: Some(cause),
            ..
        }) if matches!(
            cause.decided::<ChartClass>(),
            Some(ChartClass::RadialMoving | ChartClass::ConeRuling)
        ) =>
        {
            return Err(IsoFamilyRefusal::Undecided(cause));
        }
        // A line off a cylinder's rulings, a circle off a cone's rims or a
        // torus's circles.
        Err(Underived::General {
            undecided: None, ..
        }) if general() => return Ok(None),
        Err(underived) => return Err(IsoFamilyRefusal::Image(harmonic_refusal(underived))),
    };
    let family = match derivation {
        Derivation::CylinderMeridian
        | Derivation::ConeRuling { .. }
        | Derivation::SphereMeridian { .. }
        | Derivation::TorusMeridian { .. } => Some(IsoFamily::U),
        // A cross-section, by the axial gate; an oblique section's
        // sinusoid lies on no family.
        Derivation::CylinderMoving { axial, .. } => match axial {
            Axial::Section | Axial::Dropped => Some(IsoFamily::V),
            Axial::Tilted => None,
            Axial::Undecided(cause) => return Err(IsoFamilyRefusal::Undecided(cause)),
        },
        Derivation::ConeRim { .. }
        | Derivation::SphereParallel { .. }
        | Derivation::TorusParallel { .. } => Some(IsoFamily::V),
        Derivation::Plane | Derivation::FocalSection => None,
    };
    Ok(family.map(|family| IsoReading { family, zero }))
}

/// Which revolved circle a torus-family chart is: the ring torus or a
/// spindle sheet. The two share their parametrisation (a signed `R` on
/// the sheet), so the formulas they share take one arm, and what parts
/// them (the sheet's tube angle in [`Window::Sheet`], its meridian
/// circle leaving it past its apexes, its oblique circles on the
/// general lane) reads this, decided once here over every kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RevolvedTube {
    Ring,
    Sheet,
}

impl RevolvedTube {
    /// `None` off a revolved circle.
    fn of<T: Real>(surface: &Surface<T>) -> Option<Self> {
        match surface {
            Surface::Torus { .. } => Some(Self::Ring),
            Surface::Spindle { .. } => Some(Self::Sheet),
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }
}

/// [`chart_pcurve`]'s harmonic arms, answering the image together with
/// the structure selections that produced it ([`Derivation`]) — the
/// one body both the mint and check 4's re-derivation run.
///
/// **Every arm reads incidence first** (D3): whether the carrier lies on
/// the chart is read by the chart's incidence test
/// ([`incidence::incident_as`]) before any class or kind gate reads it, and
/// every arm images, or takes the general lane, only behind the witness
/// that test returns ([`incidence::Incident`]).
fn derive_class<T: Decide>(
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    place: Placement<T>,
    band: Band,
) -> Result<(Pcurve<T>, Derivation), Underived> {
    derive_class_zero(carrier, surface, place, band, &mut None)
}

/// A class gate: [`decide`], its Zero noted in `zero`, the larger of
/// the two kept ([`IsoReading::zero`]).
fn class_gate<N: geom_core::decision::Names, T: Decide>(
    name: N,
    margin: Margin<T>,
    band: Band,
    zero: &mut Option<geom_core::MarginDiag>,
) -> Result<Sign, N::Escalation> {
    let decided = geom_core::k_stats::decide_reported(name, margin, band)?;
    if decided.sign == Sign::Zero {
        *zero = geom_core::MarginDiag::worst_of(*zero, Some(decided.margin));
    }
    Ok(decided.sign)
}

/// [`derive_class`], noting in `zero` each Zero its class gates decide
/// ([`IsoReading::zero`]). The incidence test's margin is not noted:
/// what it measured is read only by certification (`geom-core` DL5.3).
#[expect(
    clippy::disallowed_methods,
    reason = "a rim is read about the centre a circle stores (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn derive_class_zero<T: Decide>(
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    place: Placement<T>,
    band: Band,
    zero: &mut Option<geom_core::MarginDiag>,
) -> Result<(Pcurve<T>, Derivation), Underived> {
    let Some(form) = carrier_harmonic(carrier) else {
        return Err(Underived::Refused(PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Harmonic,
            why: "a spline carrier has no {1, cos, sin, t} form; its image is the projected one",
        }));
    };
    match *surface {
        Surface::Plane { frame } => {
            let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            // The affine chart images exactly any carrier the test does not
            // show off the plane, one there over its span alone included.
            incidence::incident_as(carrier, surface, place, band)?;
            let v_ref = normal.cross(u_ref);
            // A conic's coordinates are its heights along the chart's
            // axes, read from the point it stores, so the image is held
            // as the conic is. A line's map through one by one (the chart
            // is affine).
            if let Some(conic) = carrier.conic() {
                let position = conic.position();
                return Ok((
                    Pcurve::Harmonic {
                        u: Channel::Along(position.height(origin, u_ref)),
                        v: Channel::Along(position.height(origin, v_ref)),
                    },
                    Derivation::Plane,
                ));
            }
            let chart = |v: Vec3<T>| Vec2::new(v.dot(u_ref), v.dot(v_ref));
            let w = form.c - origin;
            Ok((
                Pcurve::free_harmonic(
                    Point2::new(w.dot(u_ref), w.dot(v_ref)),
                    chart(form.a),
                    chart(form.b),
                    chart(form.l),
                ),
                Derivation::Plane,
            ))
        }
        Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } => {
            let shown = incidence::own_curve(carrier, surface, place, band)?;
            let Some(wall) = RoundWall::of(surface) else {
                unreachable!("the arm matched a cylinder")
            };
            cylinder_class(
                (carrier, mapped_form(&wall, form)),
                &wall,
                shown,
                place,
                band,
                zero,
            )
        }
        // The cone chart (M6-3, walk row 4): closed forms for the three
        // classes a cone carries at rest — RIM circles (⊥ axis,
        // centred on it: azimuth `α + β·t`, slant constant), RULING
        // lines (azimuth constant, slant affine — `v` is a length, so
        // its slope is unconstrained) and tilted SECTION ellipses
        // (azimuth-non-harmonic: the [`Pcurve::FocalSection`] image).
        // Derivations are structure selection; the full residual
        // certification follows every derivation and is what makes a
        // wrong pick fail loudly.
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let (held, axis, u_ref) = (cone.held_point(), cone.axis(), cone.u_ref());
            let shown = incidence::own_curve(carrier, surface, place, band)?;
            let (s_ha, c_ha) = slope.sin_cos();
            let cv = axis.cross(u_ref);
            match *carrier {
                Curve3::Line(geom::Line { origin, dir }) => {
                    // The RULING class. The azimuth branch IS the
                    // nappe: a point at v < 0 sits at spatial azimuth
                    // u + π (the mirror nappe — the Seam docs' case),
                    // so `u = azimuth(radial · sign v)`, the sign read
                    // from whichever height datum is definite (the
                    // anchor's, else the slope's; a line with neither
                    // is height-constant — no ruling of any cone).
                    // `v(t)` is the line's projection on that azimuth's
                    // generator `ĝ`, affine in `t`, so the image misses
                    // the line by its distance from the generator.
                    let w = origin - held;
                    let radial = |v: Vec3<T>| v - axis * v.dot(axis);
                    let (h0, hs) = (w.dot(axis), dir.get().dot(axis));
                    // Read off the origin, the nappe names the same image
                    // from any origin on the line: `radial · sign h` is one
                    // direction at every point of a ruling through the
                    // apex, so where the parameter starts moves nothing.
                    let (r_ref, h_sign, anchored) =
                        match decide(ChartClass::ConeNappe, Margin::of(cone.above_apex(h0)), band)
                            .map_err(|e| incidence::undecided(shown)(e.erased()))?
                        {
                            Sign::Positive => (radial(w), Nappe::Pos, true),
                            Sign::Negative => (radial(w), Nappe::Neg, true),
                            Sign::Zero => {
                                match geom_core::k_stats::decide_flagged_reported(
                                    ChartClass::ConeNappe,
                                    hs,
                                    band,
                                    "F13",
                                )
                                .map_err(|e| incidence::undecided(shown)(e.erased()))?
                                {
                                    Decided {
                                        sign: Sign::Positive,
                                        ..
                                    } => (radial(dir.get()), Nappe::Pos, false),
                                    Decided {
                                        sign: Sign::Negative,
                                        ..
                                    } => (radial(dir.get()), Nappe::Neg, false),
                                    // The apex plane meets the cone at
                                    // its radius `h·tan α = 0`: the apex
                                    // alone.
                                    Decided {
                                        sign: Sign::Zero,
                                        margin,
                                        ..
                                    } => {
                                        return Err(Underived::Refused(
                                            OffChart(
                                                "the line is not shown off the plane through the \
                                             apex ⊥ the axis, which meets the cone only at the \
                                             apex",
                                            )
                                            .with_margin(
                                                OffMargin::InBand(margin),
                                                surface,
                                                carrier,
                                            ),
                                        ));
                                    }
                                }
                            }
                        };
                    let r_dir = r_ref * h_sign.value();
                    // An anchor on the axis off the apex names no
                    // generator: the only ruling through an axis point is
                    // the apex's, so the line is no ruling.
                    let Ok((outward, _)) = r_dir.checked_direction() else {
                        return Err(incidence::general_lane(shown, None));
                    };
                    let through = cone.ruling_base(outward);
                    let g = ruling_generator(axis, slope, r_dir);
                    // Whether the line is that generator (D3's lane
                    // choice): shown, the generator's closed form; in band
                    // or definite, the general lane.
                    let reading = class_gate(
                        ChartClass::ConeRuling,
                        ruling_miss(
                            &geom::Line { origin, dir },
                            place.span,
                            Ruling::Generator { through, g },
                        ),
                        band,
                        zero,
                    );
                    #[cfg(test)]
                    let reading = if mutants::cone_ruling_gate() {
                        Ok(Sign::Zero)
                    } else {
                        reading
                    };
                    match reading {
                        Ok(Sign::Zero) => {}
                        Err(cause) => {
                            return Err(incidence::general_lane(shown, Some(cause.erased())));
                        }
                        Ok(Sign::Positive | Sign::Negative) => {
                            return Err(incidence::general_lane(shown, None));
                        }
                    }
                    let alpha = place.phase(
                        Along::Azimuth,
                        Azimuth::of(r_dir.dot(cv), r_dir.dot(u_ref)),
                        |_| T::zero(),
                        band,
                    )?;
                    Ok((
                        Pcurve::Harmonic {
                            u: Channel::fixed_angle(alpha),
                            v: Channel::Free {
                                c: (origin - through).dot(g),
                                a: T::zero(),
                                b: T::zero(),
                                l: dir.get().dot(g),
                            },
                        },
                        Derivation::ConeRuling {
                            anchored,
                            nappe: h_sign,
                        },
                    ))
                }
                Curve3::Circle(the_circle @ geom::Circle { .. }) => {
                    let frame = the_circle.frame();
                    let center = frame.origin();
                    // Rim class: carrier plane ⊥ axis (a, b axial parts
                    // zero — already metres) and centred on the axis.
                    // Those are the only circles on a right circular
                    // cone: a plane section at angle β to the axis has
                    // eccentricity cos β / cos α, zero only at β = 90°,
                    // and the section ⊥ the axis at height `h` is the
                    // circle of radius `|h|·tan α` centred on it.
                    //
                    // The two gates read first-order quantities — the
                    // tilt at the radius, the centre's offset — while a
                    // circle tilted off a rim leaves the cone only to
                    // second order (`ρθ²`), and on a wide cone a rim's
                    // in-band tilt moves its centre by `tan α` times
                    // the axial margin. So a failure is not a verdict:
                    // the incidence test decides it.
                    let (aa, ba) = (form.a.dot(axis), form.b.dot(axis));
                    let radial = |v: Vec3<T>| v - axis * v.dot(axis);
                    let w_r = radial(center - held);
                    let rim = match class_gate(
                        ChartClass::ConeAxial,
                        Margin::of(harmonic_sup_scalar(aa, ba)),
                        band,
                        zero,
                    )
                    .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Sign::Zero => {
                            class_gate(ChartClass::ConeCentered, Margin::norm3(w_r), band, zero)
                                .map_err(|e| incidence::undecided(shown)(e.erased()))?
                        }
                        tilted @ (Sign::Positive | Sign::Negative) => tilted,
                    };
                    match rim {
                        Sign::Zero => {}
                        Sign::Positive | Sign::Negative => {
                            return Err(incidence::general_lane(shown, None));
                        }
                    }
                    let a_r = radial(form.a);
                    // A mirror-nappe rim stands under the apex (Seam
                    // docs), and its
                    // chart azimuth is the SPATIAL azimuth + π
                    // (radial(u)'s factor flips sign) — the same nappe rule
                    // as the ruling arm, decided on the height.
                    let h = (center - held).dot(axis);
                    let nappe = match geom_core::k_stats::decide_reported(
                        ChartClass::ConeNappe,
                        Margin::of(cone.above_apex(h)),
                        band,
                    )
                    .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Decided {
                            sign: Sign::Positive,
                            ..
                        } => Nappe::Pos,
                        Decided {
                            sign: Sign::Negative,
                            ..
                        } => Nappe::Neg,
                        // A rim whose height is not shown off the apex's
                        // is not shown to be a circle at all: the apex
                        // plane meets the cone only at the apex.
                        Decided {
                            sign: Sign::Zero,
                            margin,
                            ..
                        } => {
                            return Err(Underived::Refused(
                                OffChart(
                                    "the rim's height is not shown away from the apex's, where \
                                     the apex plane meets the cone only at the apex",
                                )
                                .with_margin(
                                    OffMargin::InBand(margin),
                                    surface,
                                    carrier,
                                ),
                            ));
                        }
                    };
                    let a_dir = a_r * nappe.value();
                    let orient = a_r.cross(radial(form.b)).dot(axis);
                    // β metered at the rim's own radius — the honest
                    // local lever. The spatial traversal rate equals
                    // the chart azimuth rate on either nappe (the +π
                    // offset is constant), so β needs no nappe sign.
                    let rho = a_r.norm();
                    let v0 = rim_slant(&cone, h, rho, nappe);
                    let beta = winding_of(
                        decide(
                            ChartClass::Orientation,
                            Margin::over_lever(orient, rho),
                            band,
                        )
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?,
                    );
                    let alpha = place.phase(
                        Along::Azimuth,
                        Azimuth::of(a_dir.dot(cv), a_dir.dot(u_ref)),
                        |m| angle_rate::<T>(beta) * m,
                        band,
                    )?;
                    Ok((
                        Pcurve::Harmonic {
                            u: Channel::Angle {
                                phase: alpha,
                                winding: beta,
                            },
                            v: Channel::constant(v0),
                        },
                        Derivation::ConeRim { nappe, beta },
                    ))
                }
                Curve3::Ellipse(conic_k) => {
                    // The tilted-section class: the exact
                    // [`Pcurve::FocalSection`] image (variant docs for
                    // the derivation). The slant is the axial height
                    // over cos α; the azimuth is the true anomaly of
                    // the radial projection `r0 + ra·cos t + rb·sin t`,
                    // whose focus is the axis.
                    // The image is read about the major vertex, where
                    // the focus is on the `t = t0` side: a carrier seamed
                    // at a minor vertex is read a quarter turn on. The
                    // major direction is the principal one the cone's
                    // axis has a component along (a section's minor axis
                    // is perpendicular to it), which a near-circle's
                    // semi-axes, rounding past each other, cannot say.
                    let Some(frame) = carrier.section_frame(axis) else {
                        unreachable!("an Ellipse carrier has a major frame")
                    };
                    let (e_u, major, minor) = (frame.major_dir, frame.major, frame.minor);
                    let e_v = conic_k.axis().cross(e_u);
                    // A vector's radial part, as its components along the
                    // chart's two radial axes.
                    let radial = |v: Vec3<T>| Vec2::new(v.dot(u_ref), v.dot(cv));
                    // The section's height over the held point, from the
                    // point it stores ([`geom::Position::height`]), and
                    // its vertex at `t0`, the anchor of a section
                    // `plane_cone_section` mints.
                    let height = geom::Conic::position(&conic_k).height(held, axis);
                    let w = geom::Conic::point_at(&conic_k, frame.phase) - held;
                    // The incidence test above decided the ellipse's
                    // lowest point past the band off the apex's height,
                    // so every point's height is definite, its vertex's
                    // among them: an ellipse at the apex height refuses
                    // there, as reaching past it.
                    let ns: T = match decide(
                        ChartClass::ConeNappe,
                        Margin::of(cone.above_apex(height.at(frame.phase))),
                        band,
                    )
                    .map(Sign::nonzero)
                    {
                        Ok(Some(side)) => side.unit(),
                        Ok(None) | Err(_) => unreachable!(
                            "cone_conic_incidence decided the ellipse's lowest point past the \
                             band off the apex's height, so its vertex's height is definite"
                        ),
                    };
                    let (r_v, along, across) = (radial(w), radial(e_u), radial(e_v));
                    // Signed eccentricity: positive when the axis (the
                    // focus) is on the vertex's side. A section has two
                    // readings of it, so any weight between them reads it:
                    // - its focus, `1 − r_v·ra/|ra|²`, where `ra = a·along`
                    //   runs from the projection's centre to its vertex
                    //   `r_v`;
                    // - its rise, `−n·tan α·(e_u·axis)/|along|`: the radius
                    //   `n·tan α·h` swings by `−e·|ra|` as the height does.
                    // The focus carries the vertex's position, an
                    // enclosure's widest datum, and the rise only the major
                    // direction, so a round section leans on the rise. Near
                    // a parabola the envelope levers `1 − e`, which the
                    // focus reads at its own size and the rise does not:
                    // the weight falls as `(1 − e²)³` there, and as `cos²α`
                    // on a flat cone, where `tan α` levers the rise. The
                    // weight is itself an enclosure, so the mean is met with
                    // the spelling that enters it once.
                    // Total arithmetic: a carrier that is no section of this
                    // cone yields a `β` the schedule and envelope refuse in
                    // metres.
                    let run = along.norm();
                    let focus = T::one() - r_v.dot(along) / (major * run.powi(2));
                    let rise = T::zero() - ns * (s_ha / c_ha) * e_u.dot(axis) / run;
                    let weight = c_ha.powi(2) * (T::one() - rise.powi(2)).powi(3);
                    let ecc = T::meet_readings((T::one() - weight) * focus + weight * rise, || {
                        focus + weight * (rise - focus)
                    });
                    // On a section `√(1 − ecc²)` is the projection's axis
                    // ratio (its axes are square: the major axis lies in the
                    // plane of the cone's axis, `e_v` normal to it), read so
                    // without the root's `1/k` gain on `ecc`'s rounding near
                    // a parabola. Off the cone the two part at first order (a
                    // centre `δ` along `e_u` parts them by `δ/(A·k)`); either
                    // way the envelope measures the image against the carrier.
                    let ratio = minor * across.norm() / (major * run);
                    let beta = ecc / (T::one() + ratio);
                    let orient = along.perp_dot(across) * minor;
                    let sense = match geom_core::k_stats::decide_reported(
                        ChartClass::Orientation,
                        Margin::over_lever(orient, run),
                        band,
                    )
                    .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    .sign
                    .nonzero()
                    {
                        Some(side) => side.unit(),
                        // The class rate read Zero: not this class, and no
                        // reading of incidence: the general lane, behind the test.
                        None => return Err(incidence::general_lane(shown, None)),
                    };
                    // The vertex at `t = 0` lies along `ra` from the axis:
                    // `r0 = −e·ra` (the focus), so `r0 + ra = (1 − e)·ra`,
                    // and `1 − e > 0` because this arm takes only a
                    // `Curve3::Ellipse` (`|e| < 1`). Its azimuth is read
                    // off `ra` alone, because the sum cancels to `A·k²/2`
                    // near a parabola and would turn any off-plane
                    // rounding in the centre by `1/k²`.
                    let start = along * ns;
                    // The slant is the height over `cos α`, a polynomial
                    // along the section about the point it stores.
                    let image = |u0| FocalImage {
                        u0,
                        t0: frame.phase,
                        second: Channel::Along(height.divided(c_ha)),
                        beta,
                        sense,
                    };
                    // The azimuth moves by the true anomaly from `t0`: the
                    // image read from `u0 = 0` is that motion.
                    let u0 = place.phase(
                        Along::Azimuth,
                        Azimuth::of(start.y, start.x),
                        |m| Pcurve::FocalSection(image(T::zero())).eval(m).x,
                        band,
                    )?;
                    Ok((Pcurve::FocalSection(image(u0)), Derivation::FocalSection))
                }
                Curve3::Nurbs(_) | Curve3::Spiric { .. } | Curve3::Periodic(_) => unreachable!(
                    "chart_pcurve: spirics route to spiric_chart_pcurve and splines refuse \
                     at carrier_harmonic, both before the chart match"
                ),
            }
        }
        // The sphere chart (M5 S13, certified since M6-3): closed
        // forms for the two azimuth-affine circle classes — POLAR
        // circles (carrier plane ⊥ the polar axis: azimuth `α + β·t`,
        // polar constant) and MERIDIAN-class great circles (carrier
        // plane contains the polar axis: azimuth constant, polar
        // `δ + σ·t`). The GENERAL circle (neither class) is
        // azimuth-non-harmonic: this arm hands it on as such, and its
        // chart image is the projected one (`chart_image`).
        //
        // Since M6-3 this arm is CERTIFIED (run_harmonic_checks admits
        // the sphere chart) and sphere faces mint stored caches. The
        // meridian arm's DERIVED anchor is read in the latitude window
        // (`Azimuth::of(aa, reach)`, `reach` negative on the far half, so
        // the READ ranges over the whole circle; the PLACED anchor lies in
        // [−π/2, π/2]), but the traversed arc
        // is NOT confined to it: a POLE-CROSSING meridian arc
        // CERTIFIES — `S(u, v)` extends smoothly past |v| = π/2 (the
        // chart formula covers the far meridian at the same u), so
        // the harmonic image is exact over the whole span (executed:
        // `review_m6_3_chart_probes::probe_pole_crossing_meridian_arc_
        // certifies`, envelope < 1e-12). What the far side changes is
        // which REPRESENTATION a loop walk needs: past the pole the
        // same points also carry the involution twin `(u+π, π−v)`,
        // and the walk selects between the two by certified
        // continuity (`topo::pcurves::sphere_twin`) — never snapped.
        Surface::Sphere { .. } | Surface::Spheroid { .. } => {
            let poled = PoledChart::of(surface);
            let carrier_frame = poled.frame;
            let radius = poled.equatorial;
            let (center, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            let shown = incidence::own_curve(carrier, surface, place, band)?;
            // Only circles are the sphere's classes: a bounded surface
            // holds no line, and its plane sections are circles. A line or
            // an ellipse the test did not show off the sphere (one within
            // ε of it) is no class of it: the general lane. A spheroid's
            // plane sections are ellipses, its meridians among them, and
            // which of its classes one is the gates below read.
            if !matches!(
                (carrier, surface),
                (Curve3::Circle(..), _) | (Curve3::Ellipse(..), Surface::Spheroid { .. })
            ) {
                return Err(incidence::general_lane(shown, None));
            }
            let cv = axis.cross(u_ref);
            let w = form.c - center;
            let (aa, ba, wa) = (form.a.dot(axis), form.b.dot(axis), w.dot(axis));
            let radial = |v: Vec3<T>| v - axis * v.dot(axis);
            let (a_r, b_r, w_r) = (radial(form.a), radial(form.b), radial(w));
            // Which class: does the carrier plane contain the polar
            // axis' direction? (Metered in meters at the chart radius.)
            match class_gate(
                ChartClass::SphereAxial,
                Margin::of(harmonic_sup_scalar(aa, ba)),
                band,
                zero,
            )
            .map_err(|e| incidence::undecided(shown)(e.erased()))?
            {
                Sign::Zero => {
                    // POLAR-circle class: a,b ⊥ axis, and the centre on
                    // the axis — checked, not assumed. Failing that, the
                    // circle is a general one, and the incidence test
                    // decides: the axial gate reads the tilt at the
                    // circle's radius `ρ` and this one at its height
                    // `h`, so near a pole an on-sphere circle tilted
                    // inside the first band fails the second.
                    match class_gate(ChartClass::SphereCentered, Margin::norm3(w_r), band, zero)
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Sign::Zero => {}
                        Sign::Positive | Sign::Negative => {
                            return Err(incidence::general_lane(shown, None));
                        }
                    }
                    // Metered at the parallel's own radius: at the equator's a
                    // small parallel near a pole reads shorter than it is.
                    let orient = a_r.cross(b_r).dot(axis);
                    let beta = winding_of(
                        decide(
                            ChartClass::Orientation,
                            Margin::over_lever(orient, a_r.norm()),
                            band,
                        )
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?,
                    );
                    let alpha = place.phase(
                        Along::Azimuth,
                        Azimuth::of(a_r.dot(cv), a_r.dot(u_ref)),
                        |m| angle_rate::<T>(beta) * m,
                        band,
                    )?;
                    let polar = poled.sine(wa).asin();
                    Ok((
                        Pcurve::Harmonic {
                            u: Channel::Angle {
                                phase: alpha,
                                winding: beta,
                            },
                            v: Channel::fixed_angle(polar),
                        },
                        Derivation::SphereParallel { beta },
                    ))
                }
                Sign::Positive | Sign::Negative => {
                    // MERIDIAN class: the carrier plane must contain the
                    // axis (its own axis ⊥ polar) and be centered.
                    // Failing either, the circle is a GENERAL one —
                    // on the sphere or off it, which the incidence
                    // test decides.
                    //
                    // Over the equatorial radius the triple product is a
                    // length. It is `|a_r × b_r|`, the product of the
                    // carrier's farthest and least reach across the axis
                    // from its centre. A section through the centre meets
                    // the equator's plane, so the farthest is the equatorial
                    // radius, and the quotient is the least: how far the
                    // carrier stands off the nearest plane through the axis.
                    let coax = Margin::over_lever(form.a.cross(form.b).dot(axis), radius);
                    let meridian = class_gate(ChartClass::SphereMeridian, coax, band, zero)
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?;
                    let centred = match meridian {
                        Sign::Zero => {
                            class_gate(ChartClass::SphereCentered, Margin::norm3(w), band, zero)
                                .map_err(|e| incidence::undecided(shown)(e.erased()))?
                        }
                        Sign::Positive | Sign::Negative => meridian,
                    };
                    match centred {
                        Sign::Zero => {}
                        Sign::Positive | Sign::Negative => {
                            return Err(incidence::general_lane(shown, None));
                        }
                    }
                    // v(t) = σ·t + δ with sin δ = aa/r, cos δ = ‖a_r‖/r
                    // (placed below, once σ is known), and the constant
                    // azimuth direction d̂ read off whichever radial part
                    // is structurally nonzero.
                    let use_a = match decide(ChartClass::SpherePoleFrame, Margin::norm3(a_r), band)
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Sign::Positive | Sign::Negative => true,
                        Sign::Zero => false,
                    };
                    let d_hat = sphere_meridian_direction(&form, axis, !use_a);
                    // σ: the polar rate at t = 0 is v′(0) = σ, and
                    // e′(0)·axis = ba, with e·axis = r·sin v ⇒
                    // ba = r·cos δ·σ. At a pole start (cos δ = 0) the
                    // radial consistency b_r = −σ·sin δ·r·d̂ decides
                    // instead. Both margins metered in meters.
                    let sigma_margin = if use_a {
                        ba
                    } else {
                        T::zero() - b_r.dot(d_hat) * aa / poled.polar
                    };
                    let sigma_sign = match geom_core::k_stats::decide_reported(
                        ChartClass::SpherePolarRate,
                        Margin::of(sigma_margin),
                        band,
                    )
                    .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Decided {
                            sign: sign @ (Sign::Positive | Sign::Negative),
                            ..
                        } => sign,
                        // The class rate read Zero: not this class, and no
                        // reading of incidence: the general lane, behind the test.
                        Decided {
                            sign: Sign::Zero, ..
                        } => return Err(incidence::general_lane(shown, None)),
                    };
                    let sigma = winding_of(sigma_sign);
                    // The half of the great circle the edge lies on is
                    // the one its span's midpoint is on, never the one its
                    // carrier's `t = 0` point happens to be on (C4: where
                    // the parameter starts moves no stored image). The
                    // half is read against `d̂` turned first to the chart's
                    // own side (toward `u_ref`, or toward `axis × u_ref`
                    // where that is in band; `d̂` is a unit horizontal, so
                    // not both), so every start of the carrier reads the
                    // same number. On the other half the same meridian
                    // reads with `d̂` negated, `σ` negated and `δ` at
                    // `π − δ`. A midpoint on the pole, or within the band
                    // of it, is on neither half decidedly, and either half
                    // names the edge there (the twin joint reads it): it
                    // takes the chart's side, a D9 tie-break.
                    let (s_m, c_m) = place.mid().sin_cos();
                    let at_mid = radial(form.a * c_m + form.b * s_m);
                    // The ladder over the frame's two axes
                    // ([`geom_core::ladder::climb`]): `u_ref` chooses where it
                    // decides, `cv` only where it does not (`First`).
                    // Neither deciding is the tie-break's case, not a
                    // refusal.
                    let turned = geom_core::ladder::climb(
                        geom_core::ladder::Answering::First,
                        [u_ref, cv],
                        |along| {
                            geom_core::ladder::Rung::decide(
                                ChartClass::SphereMeridianFrame,
                                Margin::levered(
                                    d_hat.dot(along),
                                    crate::curvature_arm::equatorial_arm(surface),
                                ),
                                band,
                                |d| match d.sign {
                                    Sign::Negative => Some(true),
                                    Sign::Positive => Some(false),
                                    Sign::Zero => None,
                                },
                            )
                        },
                    )
                    .into_reading()
                    .ok()
                    .flatten()
                    .unwrap_or(false);
                    let chart_side = if turned {
                        d_hat * (T::zero() - T::one())
                    } else {
                        d_hat
                    };
                    let other = matches!(
                        decide(
                            ChartClass::SphereMeridianSide,
                            Margin::of(at_mid.dot(chart_side)),
                            band,
                        ),
                        Ok(Sign::Negative)
                    );
                    let far = turned != other;
                    let (d_hat, sigma, reach) = if far {
                        let flipped = winding_of(sigma_sign.flip());
                        (
                            d_hat * (T::zero() - T::one()),
                            flipped,
                            T::zero() - a_r.norm(),
                        )
                    } else {
                        (d_hat, sigma, a_r.norm())
                    };
                    let alpha = place.phase(
                        Along::Azimuth,
                        Azimuth::of(d_hat.dot(cv), d_hat.dot(u_ref)),
                        |_| T::zero(),
                        band,
                    )?;
                    // The polar angle moves along the meridian: read and
                    // placed in the latitude window at the span's midpoint.
                    // On the far half the read is `π − δ`, anywhere on
                    // `(π/2, 3π/2)`, and the window's cut, at `1 ± π`, is
                    // generic there; a midpoint on the chart's points is
                    // named as itself ([`Window::Latitude`]).
                    let delta = place.phase(
                        Along::Latitude,
                        Azimuth::of(poled.squashed(aa), reach),
                        |m| angle_rate::<T>(sigma) * m,
                        band,
                    )?;
                    Ok((
                        Pcurve::Harmonic {
                            u: Channel::fixed_angle(alpha),
                            v: Channel::Angle {
                                phase: delta,
                                winding: sigma,
                            },
                        },
                        Derivation::SphereMeridian {
                            pole: !use_a,
                            sigma,
                            far,
                        },
                    ))
                }
            }
        }
        // The torus chart (M6-3, walk row 4): closed forms for the
        // three circle families a ring torus holds — PARALLELS (⊥ axis,
        // centred on it: azimuth `α + β·t`, meridional constant),
        // MERIDIANS (plane containing the axis, centre on the spine:
        // azimuth constant, meridional `δ + σ·t`) and VILLARCEAU
        // circles, azimuth-non-harmonic, whose image is the
        // [`Pcurve::FocalSection`] (`torus_oblique_circle`). A spindle
        // sheet holds the same parallels and meridians, its tube angle
        // named in [`Window::Sheet`], and its oblique circles take the
        // general lane.
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = surface.revolved_radii();
            let (t_center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let Some(tube) = RevolvedTube::of(surface) else {
                unreachable!("the arm matched a torus or a sheet")
            };
            let tube_angle = match tube {
                RevolvedTube::Sheet => Along::Sheet,
                RevolvedTube::Ring => Along::Tube,
            };
            let oblique = |shown| match tube {
                RevolvedTube::Sheet => Err(incidence::general_lane(shown, None)),
                RevolvedTube::Ring => torus_oblique_circle(carrier, surface, place, band, shown),
            };
            let shown = incidence::own_curve(carrier, surface, place, band)?;
            let cv = axis.cross(u_ref);
            // A bounded surface holds no line, and a torus's plane
            // sections are bicircular quartics, whose conic components
            // are circles. A line or an ellipse the test did not show off
            // the torus is no class of it: the general lane, as on the
            // sphere arm.
            if !matches!(carrier, Curve3::Circle(..)) {
                return Err(incidence::general_lane(shown, None));
            }
            let w = form.c - t_center;
            let radial = |v: Vec3<T>| v - axis * v.dot(axis);
            let (aa, ba) = (form.a.dot(axis), form.b.dot(axis));
            let (a_r, b_r, w_r) = (radial(form.a), radial(form.b), radial(w));
            // Which family: carrier plane ⊥ the axis? (Metres — the
            // axial parts of a and b are displacements.)
            match class_gate(
                ChartClass::TorusAxial,
                Margin::of(harmonic_sup_scalar(aa, ba)),
                band,
                zero,
            )
            .map_err(|e| incidence::undecided(shown)(e.erased()))?
            {
                Sign::Zero => {
                    // PARALLEL: centred on the axis, checked. Failing it,
                    // the circle is not a parallel, but it is not shown
                    // off the torus either: near the tube's top a
                    // centre offset `δ` leaves the torus only by
                    // `δ²/2r`, so a definite offset can sit on the
                    // chart within the band. The incidence test decides.
                    match class_gate(ChartClass::TorusCentered, Margin::norm3(w_r), band, zero)
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Sign::Zero => {}
                        Sign::Positive | Sign::Negative => return oblique(shown),
                    }
                    let rho = a_r.norm();
                    let orient = a_r.cross(b_r).dot(axis);
                    let beta = winding_of(
                        decide(
                            ChartClass::Orientation,
                            Margin::over_lever(orient, rho),
                            band,
                        )
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?,
                    );
                    let alpha = place.phase(
                        Along::Azimuth,
                        Azimuth::of(a_r.dot(cv), a_r.dot(u_ref)),
                        |m| angle_rate::<T>(beta) * m,
                        band,
                    )?;
                    // v₀ from the height/radius pair: R + r·cos v =
                    // ρ, r·sin v = h — the tube angle of the two
                    // residual-certified coordinates, placed in the
                    // window like the azimuth (a parallel holds it).
                    let v0 = place.phase(
                        tube_angle,
                        Azimuth::tube(w.dot(axis), rho, major_radius),
                        |_| T::zero(),
                        band,
                    )?;
                    Ok((
                        Pcurve::Harmonic {
                            u: Channel::Angle {
                                phase: alpha,
                                winding: beta,
                            },
                            v: Channel::fixed_angle(v0),
                        },
                        Derivation::TorusParallel { beta },
                    ))
                }
                Sign::Positive | Sign::Negative => {
                    // MERIDIAN: the carrier plane must contain the
                    // axis direction and the centre must sit on the
                    // spine (radius R from the axis) — the second is
                    // certified by the residual schedule; the first is
                    // the class gate.
                    let coax = Margin::over_lever(form.a.cross(form.b).dot(axis), minor_radius);
                    match class_gate(ChartClass::TorusMeridian, coax, band, zero)
                        .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Sign::Zero => {}
                        // Oblique circles DO lie on a torus (the
                        // Villarceau class), and the incidence test
                        // separates them from circles off it.
                        Sign::Positive | Sign::Negative => return oblique(shown),
                    }
                    // The meridian's half-plane: its centre's, or on a
                    // lemon the opposite one, where `R < 0` lies
                    // (`geom::meridian_side`, decided at rest).
                    let side = w_r * geom::meridian_side(major_radius);
                    let alpha = place.phase(
                        Along::Azimuth,
                        Azimuth::of(side.dot(cv), side.dot(u_ref)),
                        |_| T::zero(),
                        band,
                    )?;
                    let (sa, ca) = alpha.sin_cos();
                    let rad = u_ref * ca + cv * sa;
                    // δ from the t = 0 point's meridional components;
                    // σ from the t-derivative's (b's) — the relations
                    // a·axis = r·sin δ·?… spelled from
                    // e(t) = spine + a·cos t + b·sin t:
                    //   r·cos v = (e − spine)·rad, r·sin v = (e − spine)·axis
                    // with v = δ + σ·t ⇒ δ = atan2(a·axis, a·rad) and
                    // σ·r = b·axis·cos δ − b·rad·sin δ. With `ℓ` the
                    // length of `(a·axis, a·rad)`, `ℓ·cos δ = a·rad` and
                    // `ℓ·sin δ = a·axis`, so σ's margin is read off that
                    // one direction, `(b·axis·a·rad − b·rad·a·axis)/ℓ`,
                    // and `δ` is computed once, placed, below.
                    let a_rad = a_r.dot(rad);
                    let tube = Azimuth::of(aa, a_rad);
                    let sigma = match geom_core::k_stats::decide_reported(
                        ChartClass::TorusMeridionalRate,
                        Margin::over_lever(ba * a_rad - b_r.dot(rad) * aa, tube.length()),
                        band,
                    )
                    .map_err(|e| incidence::undecided(shown)(e.erased()))?
                    {
                        Decided {
                            sign: sign @ (Sign::Positive | Sign::Negative),
                            ..
                        } => winding_of(sign),
                        // The class rate read Zero: not this class, and no
                        // reading of incidence: the general lane, behind the test.
                        Decided {
                            sign: Sign::Zero, ..
                        } => return Err(incidence::general_lane(shown, None)),
                    };
                    // The tube angle placed in the window at the span's
                    // midpoint; σ, read off the direction above, is the
                    // same on either copy.
                    let delta =
                        place.phase(tube_angle, tube, |m| angle_rate::<T>(sigma) * m, band)?;
                    Ok((
                        Pcurve::Harmonic {
                            u: Channel::fixed_angle(alpha),
                            v: Channel::Angle {
                                phase: delta,
                                winding: sigma,
                            },
                        },
                        Derivation::TorusMeridian { sigma },
                    ))
                }
            }
        }
        Surface::Nurbs(_) => Err(Underived::Refused(PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Nurbs,
        })),
        // The closed-form pcurve mint is the analytic charts'. An
        // approximating surface's chart is a spline's, so it has no
        // harmonic image to mint — the fitted lane owns it.
        Surface::Approx(_) => Err(Underived::Refused(PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Approx,
        })),
    }
}

/// A carrier's harmonic form on the round `wall`.
fn mapped_form<T: Real>(
    wall: &RoundWall<T>,
    Harmonic3 { c, a, b, l }: Harmonic3<T>,
) -> Harmonic3<T> {
    Harmonic3 {
        c: wall.point(c),
        a: wall.vector(a),
        b: wall.vector(b),
        l: wall.vector(l),
    }
}

/// [`derive_class`] on a cylinder of either kind: the class of `carrier`
/// read of its harmonic `form` on the round `wall` ([`RoundWall`]).
fn cylinder_class<T: Decide>(
    (carrier, form): (&Curve3<T>, Harmonic3<T>),
    wall: &RoundWall<T>,
    shown: incidence::Incident,
    place: Placement<T>,
    band: Band,
    zero: &mut Option<geom_core::MarginDiag>,
) -> Result<(Pcurve<T>, Derivation), Underived> {
    let (frame, radius) = (&wall.frame, wall.radius);
    let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    let cv = axis.cross(u_ref);
    let radial = |v: Vec3<T>| v - axis * v.dot(axis);
    let w = form.c - origin;
    // The axial channel is exact for every carrier kind (`v` is
    // a linear functional of the point); only the azimuth
    // channel needs a case.
    let a_r = radial(form.a);
    let b_r = radial(form.b);
    // The azimuth channel. A carrier whose radial part is
    // constant (`a_r = b_r = l_r = 0`) is a meridian: β = 0,
    // α from the constant radial part. Otherwise the radial
    // part must be the chart circle traversed once — the
    // section/rim case — and β is its orientation against the
    // chart frame.
    let w_r = radial(w);
    // A line reads the meridian form's own miss, check 4's two
    // terms for it: how far it leaves the ruling through its
    // origin over the span ([`ruling_miss`]), and how far that
    // ruling stands off the wall, the form imaging it at the
    // chart's radius. A conic reads its radial oscillation's
    // amplitude.
    let moving = match carrier {
        Curve3::Line(line) => {
            let standoff = match wall.stretch {
                None => wall_gap(radius, w_r),
                Some(_) => wall.ruling_miss(w_r),
            };
            #[cfg(test)]
            let standoff = if mutants::meridian_standoff_unread() {
                T::zero()
            } else {
                standoff
            };
            let miss = match wall.stretch {
                None => ruling_miss(line, place.span, Ruling::Axis(axis)).value(),
                Some(_) => {
                    let (t0, t1) = place.span;
                    wall.own_radial(radial(form.l)).norm() * t0.abs().max(t1.abs())
                }
            };
            Margin::of(miss + standoff)
        }
        _ => Margin::of(radial_amplitude(&form, axis)),
    };
    let reading = class_gate(ChartClass::RadialMoving, moving, band, zero);
    #[cfg(test)]
    let reading = match reading {
        Err(_) if mutants::radial_fold() => Ok(Sign::Zero),
        reading => reading,
    };
    match reading {
        // A ruling shown (Zero) takes the meridian form. Its
        // constant azimuth is read here only: a moving carrier's
        // centre may sit on the axis, where its radial part names
        // no direction to place.
        Ok(Sign::Zero) => Ok((
            Pcurve::Harmonic {
                u: Channel::fixed_angle(place.phase(
                    Along::Azimuth,
                    ruling_direction(wall.toward_foot(w_r), radius, cv, u_ref),
                    |_| T::zero(),
                    band,
                )?),
                v: Channel::Free {
                    c: w.dot(axis),
                    a: form.a.dot(axis),
                    b: form.b.dot(axis),
                    l: form.l.dot(axis),
                },
            },
            Derivation::CylinderMeridian,
        )),
        // A ruling not shown is D3's lane choice: in band, the
        // general lane; and definite, too, for a line, whose only
        // class here is the ruling.
        Err(cause) => Err(incidence::general_lane(shown, Some(cause.erased()))),
        Ok(Sign::Positive | Sign::Negative) if matches!(carrier, Curve3::Line(_)) => {
            Err(incidence::general_lane(shown, None))
        }
        Ok(Sign::Positive | Sign::Negative) => {
            // The moving case, a conic's: radial(t) = a_r·cos t +
            // b_r·sin t. α is the azimuth of `a_r`; β is the
            // orientation of (a_r, b_r) against the chart's own
            // frame, a named trilean metered at the radius. A
            // conic whose orientation reads Zero lies in a plane
            // along the axis (a cross-section's and an oblique
            // section's orientation is the radius): its azimuth
            // swings and returns, no class of the cylinder, so
            // it takes the general lane, as on the cone.
            let orient = a_r.cross(b_r).dot(axis);
            let sense = match decide(
                ChartClass::Orientation,
                Margin::over_lever(orient, radius),
                band,
            ) {
                Ok(Sign::Positive) => Turning::Forward,
                Ok(Sign::Negative) => Turning::Backward,
                Ok(Sign::Zero) => return Err(incidence::general_lane(shown, None)),
                Err(cause) => {
                    return Err(incidence::general_lane(shown, Some(cause.erased())));
                }
            };
            let beta = sense.winding();
            let alpha = place.phase(
                Along::Azimuth,
                Azimuth::of(a_r.dot(cv), a_r.dot(u_ref)),
                |m| angle_rate::<T>(beta) * m,
                band,
            )?;
            // Level or oblique is a choice of form for one image: the
            // oblique one keeps the axial terms, and is exact of a level
            // carrier too, so in band it is taken.
            let (a, b) = (form.a.dot(axis), form.b.dot(axis));
            let (a, b, axial) = cylinder_rim_axial(a, b, band, zero)
                .unwrap_or_else(|cause| (a, b, Axial::Undecided(cause)));
            Ok((
                Pcurve::Harmonic {
                    u: Channel::Angle {
                        phase: alpha,
                        winding: beta,
                    },
                    v: Channel::Free {
                        c: w.dot(axis),
                        a,
                        b,
                        l: form.l.dot(axis),
                    },
                },
                Derivation::CylinderMoving { sense, axial },
            ))
        }
    }
}

/// Why [`derive_class`] built no closed-form image: a refusal, or a
/// carrier the chart's incidence test does not show off the chart whose
/// class reading shows none of the chart's own classes, for D3's lane
/// choice to send to the general lane ([`chart_image`]).
enum Underived {
    Refused(PcurveCertifyError),
    /// No closed form images the carrier, and the chart's incidence test
    /// does not show it off the chart (`shown`, the test's witness): a
    /// class reading answered in band (`undecided`, its cause) or
    /// definitely not one of the chart's own classes (`None`). D3's lane
    /// choice takes the general lane for both where one is written, and
    /// refuses "not yet" where none is ([`chart_image`]).
    General {
        shown: incidence::Incident,
        undecided: Option<Indeterminate>,
    },
}

impl From<PcurveCertifyError> for Underived {
    fn from(e: PcurveCertifyError) -> Self {
        Self::Refused(e)
    }
}

/// **What the cylinder's axial gate read of a moving carrier's plane**
/// ([`cylinder_rim_axial`]).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Axial {
    /// Decided off the plane ⊥ the axis: an oblique section.
    Tilted,
    /// In band: imaged as an oblique section, which is exact either way.
    /// Whether it is level is still the question to a reader that asks.
    Undecided(Indeterminate),
    /// A cross-section whose axial terms are exactly zero.
    Section,
    /// A cross-section whose axial terms were a rounding off zero,
    /// decided `Zero` and written zero: what they held is the envelope's
    /// `Drift`.
    Dropped,
}

/// **A moving carrier's axial `cos t` and `sin t` terms on a cylinder's
/// chart**, `(a, b)`, and what the class gate
/// `ChartClass::CylinderAxial` read of twice their sup ([`class_gate`], its
/// Zero noted in `zero`): the cone arm's `ChartClass::ConeAxial` read
/// on the cylinder, at every scalar. A cross-section's are written zero;
/// an oblique section's are as given.
///
/// The terms are dot products of the carrier's frame with the axis, so
/// on a frame turned off the axes a rim's are a rounding off zero: a
/// point at `f64`, an enclosure at `Interval`. The dropped drift is at
/// most half of ε, so the envelope that is charged it keeps the other half
/// for the image's own rounding, and check 4 charges it to the envelope's
/// `Drift` ([`Axial::Dropped`]). A wall's producer holds the same rule:
/// `geom`'s `surfaces::elliptic::reads_round` stores a swept circle's wall
/// circular where twice the circle's rise along it reads Zero, so its rims
/// are level here, and the two move together.
///
/// # Errors
///
/// The gate's reading in band: whether the carrier is a cross-section
/// is the question.
fn cylinder_rim_axial<T: Decide>(
    a: T,
    b: T,
    band: Band,
    zero: &mut Option<geom_core::MarginDiag>,
) -> Result<(T, T, Axial), Indeterminate> {
    let sign = class_gate(
        ChartClass::CylinderAxial,
        Margin::of(harmonic_sup_scalar(a, b) * T::from_f64(2.0)),
        band,
        zero,
    )
    .map_err(geom_core::decision::Escalation::erased)?;
    Ok(match sign {
        Sign::Positive | Sign::Negative => (a, b, Axial::Tilted),
        Sign::Zero if geom_core::is_exact_zero(a) && geom_core::is_exact_zero(b) => {
            (a, b, Axial::Section)
        }
        Sign::Zero => (T::zero(), T::zero(), Axial::Dropped),
    })
}

/// [`derive_class`] for a caller that wants a closed-form image or a
/// refusal: a circle or line no class images has none.
fn derive_harmonic<T: Decide>(
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    place: Placement<T>,
    band: Band,
) -> Result<(Pcurve<T>, Derivation), PcurveCertifyError> {
    derive_class(carrier, surface, place, band).map_err(harmonic_refusal)
}

/// [`derive_harmonic`]'s refusal for an [`Underived`]: the general lane
/// is no closed form.
fn harmonic_refusal(underived: Underived) -> PcurveCertifyError {
    match underived {
        Underived::Refused(e) => e,
        // The class reading is in band: not shown either way, so a
        // closed form re-read here is undecided, never a contradiction.
        Underived::General {
            shown,
            undecided: Some(cause),
        } => incidence::class_escalated(shown, cause),
        Underived::General {
            undecided: None, ..
        } => PcurveCertifyError::ImageMismatch {
            image: PcurveKind::Harmonic,
            why: "the carrier is none of the chart's own classes, so it has no closed-form \
                  image; its image is the general one",
        },
    }
}

/// The margin a [`PcurveCertifyError::Incidence`]'s incidence
/// read decided, and which side of the band it fell: the carrier's
/// sampled distance from the chart, or its height off a degenerate pose
/// (the cone's apex plane, which meets the cone only at the apex).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OffMargin {
    /// Decided past the band: the carrier is off the chart by this
    /// margin (its distance, or its height past the pose).
    Past(geom_core::MarginDiag),
    /// A band-decided Zero: the carrier is not shown away from the pose,
    /// so at this tolerance it is read as there, and no carrier of its
    /// kind lies on the chart there. It is not shown off the chart either.
    InBand(geom_core::MarginDiag),
}

impl OffMargin {
    /// The margin the decision read, on either side of the band.
    #[must_use]
    pub fn diag(self) -> geom_core::MarginDiag {
        match self {
            Self::Past(m) | Self::InBand(m) => m,
        }
    }
}

/// **How a carrier's incidence on its chart was read**: the one
/// classifier every door's incidence ending matches on
/// ([`IncidenceRead::of`], [`IncidenceRead::ending`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IncidenceRead {
    /// Decided off the chart: past the band, or with no margin to quote.
    Off(Option<geom_core::MarginDiag>),
    /// A band-decided Zero at a degenerate pose ([`OffMargin::InBand`]):
    /// at this tolerance the carrier sits where the chart holds no curve
    /// of its kind; it is not shown off the chart.
    AtPose(geom_core::MarginDiag),
    /// The incidence test landed in the band
    /// ([`IncidenceRefusal::undecided`]).
    Undecided(Indeterminate),
}

impl IncidenceRead {
    /// **The one incidence classifier**: the read a refusal carries, or
    /// `None` for a refusal of anything else. Every reader of an incidence
    /// refusal reads it here (the edge certificate's through
    /// [`crate::CertifyError::incidence_read`], which agrees arm for arm),
    /// and decides definite or in band by [`Self::is_definite`].
    #[must_use]
    pub fn of(error: &PcurveCertifyError) -> Option<Self> {
        match error {
            PcurveCertifyError::Incidence(refusal) => Some(refusal.read()),
            _ => None,
        }
    }

    /// The read a decided incidence refusal's margin names.
    #[must_use]
    pub fn of_margin(margin: Option<OffMargin>) -> Self {
        match margin {
            Some(OffMargin::InBand(m)) => Self::AtPose(m),
            None => Self::Off(None),
            Some(OffMargin::Past(m)) => Self::Off(Some(m)),
        }
    }

    /// The refused arm the read carries.
    #[must_use]
    pub fn arm(&self) -> RefusedArm<'_> {
        match *self {
            Self::Off(margin) => RefusedArm::SignCertain(margin),
            Self::AtPose(m) => RefusedArm::SignCertain(Some(m)),
            Self::Undecided(ref cause) => RefusedArm::Undecided(cause),
        }
    }

    /// **An incidence decision's ending read off its refused arm alone**,
    /// for a refusal that does not carry its read: a sign-certain arm is a
    /// definite miss, a band-decided Zero a pose, an undecided arm
    /// undecided, each through [`Self::ending`]; a straddle, two readable
    /// bounds neither showing the carrier off nor on, the undecided read's
    /// lever. A refusal that carries its read ([`Self::of`]) ends by it
    /// instead: off and at a pose both refuse sign-certain, so only the
    /// read tells them apart.
    #[must_use]
    pub fn arm_ending(arm: RefusedArm<'_>, at: impl Into<ReadAt>) -> String {
        Self::arm_end(arm).render(at)
    }

    /// [`Self::arm_ending`]'s [`crate::recourse::End`], which its
    /// standing reads too.
    #[must_use]
    pub fn arm_end(arm: RefusedArm<'_>) -> crate::recourse::End<'_> {
        use crate::recourse::End;
        match arm {
            RefusedArm::SignCertain(margin) => End::Unsized(
                crate::recourse::Unsized::Defect,
                RefusedArm::SignCertain(margin),
            ),
            RefusedArm::Zero(crate::recourse::Classified { margin, .. }) => {
                let arm = RefusedArm::SignCertain(Some(margin));
                if IncidenceRead::AtPose(margin).is_definite() {
                    End::Unsized(crate::recourse::Unsized::Defect, arm)
                } else {
                    End::Lever(crate::recourse::INCIDENCE_AT_POSE, arm)
                }
            }
            RefusedArm::Undecided(cause) => {
                if IncidenceRead::Undecided(*cause).is_definite() {
                    End::Unsized(crate::recourse::Unsized::Defect, arm)
                } else {
                    End::Lever(crate::recourse::INCIDENCE_UNSHOWN, arm)
                }
            }
            RefusedArm::Straddle => End::Lever(crate::recourse::INCIDENCE_UNSHOWN, arm),
        }
    }

    /// **The one ending of an incidence refusal**, read at `at` (D3, D4
    /// ¶1 (iv)): a definite miss is a contradiction between what the edge
    /// states and its geometry, ended by the door that reads it (the
    /// kernel's defect at a build, the stored culprit at rest, the
    /// damaged file at the import door, with no ε_in offer: the margin it
    /// may carry is a pose's height, not the miss); a read in band, at a
    /// pose or undecided, is a reading of the geometry, ending in its
    /// lever at every door, never a defect, unless its margin could not
    /// be read: that reads nothing about the geometry and ends in the
    /// defect ending. No ending reads who placed the carrier.
    #[must_use]
    pub fn ending(self, at: impl Into<ReadAt>) -> String {
        self.end().render(at)
    }

    /// **[`Self::ending`]'s [`crate::recourse::End`]**, which
    /// [`Self::standing`] reads too.
    #[must_use]
    pub fn end(&self) -> crate::recourse::End<'_> {
        use crate::recourse::End;
        let arm = self.arm();
        match self {
            Self::AtPose(_) if !self.is_definite() => {
                End::Lever(crate::recourse::INCIDENCE_AT_POSE, arm)
            }
            Self::Undecided(_) if !self.is_definite() => {
                End::Lever(crate::recourse::INCIDENCE_UNSHOWN, arm)
            }
            // A definite miss, or a margin that could not be read.
            Self::Off(_) | Self::AtPose(_) | Self::Undecided(_) => {
                End::Unsized(crate::recourse::Unsized::Defect, arm)
            }
        }
    }

    /// **The standing of [`Self::ending`]** at `at`: a read in band ends
    /// in its lever, in band; a definite read aborts
    /// ([`Self::is_definite`]).
    pub fn standing(&self, at: impl Into<ReadAt>) -> crate::recourse::Standing {
        self.end().standing(at)
    }

    /// **Whether this read is definite**: a miss decided off the chart,
    /// or a read whose margin could not be read, which says nothing of
    /// the geometry's pose and which no lever makes readable (as every
    /// unsized decision's unreadable arm, [`crate::recourse::Unsized::recourse`]).
    /// A definite read ends in the door's defect ending
    /// ([`Self::ending`]) and is a torn row to a reader that walks one
    /// (topo's boolean loop walk); a read in band is neither. The one
    /// policy every reader of an incidence refusal uses.
    #[must_use]
    pub fn is_definite(self) -> bool {
        match self {
            Self::Off(_) => true,
            Self::AtPose(m) => m.is_invalid(),
            Self::Undecided(cause) => cause.margin.is_invalid(),
        }
    }
}

/// **A refusal of a carrier's incidence on its chart**: the payload of
/// [`PcurveCertifyError::Incidence`] and [`crate::CertifyError::Incidence`].
/// Its fields are private, so a reader asks it what was read
/// ([`Self::read`]), which kinds it names ([`Self::kinds`]) and why
/// ([`Self::why`]), and no reader can tell a miss from a read in band by
/// its shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IncidenceRefusal(IncidenceShape);

/// The three ways an incidence test refuses.
#[derive(Clone, Copy, Debug, PartialEq)]
enum IncidenceShape {
    /// A closed-form arm concluded the pair has no common locus: decided
    /// off the chart, or a band-decided Zero at a degenerate pose.
    Decided {
        chart: geom::SurfaceKind,
        carrier: geom::CurveKind,
        why: &'static str,
        margin: Option<OffMargin>,
    },
    /// The sampled test's residual decided past the band: a definite miss
    /// that names no pose. `residual` is what the edge certificate saw of
    /// it, quoted on its refused arm.
    Exceeded {
        sample: u32,
        residual: Option<geom_core::MarginDiag>,
    },
    /// The test did not decide: it landed in the band, or, `unsettled`,
    /// stopped before it read where the carrier lies.
    Undecided {
        sample: u32,
        cause: Indeterminate,
        unsettled: bool,
    },
}

impl IncidenceRefusal {
    /// A carrier a closed-form arm read off `chart`, or at a pose on it
    /// where no carrier of its kind lies, by `margin` where the decision
    /// read one ([`OffMargin`]).
    #[must_use]
    pub fn off_chart(
        chart: geom::SurfaceKind,
        carrier: geom::CurveKind,
        why: &'static str,
        margin: Option<OffMargin>,
    ) -> Self {
        Self(IncidenceShape::Decided {
            chart,
            carrier,
            why,
            margin,
        })
    }

    /// The sampled test's residual decided past the band at `sample`, by
    /// `residual` where the reader quotes it.
    #[must_use]
    pub fn exceeded(sample: u32, residual: Option<geom_core::MarginDiag>) -> Self {
        Self(IncidenceShape::Exceeded { sample, residual })
    }

    /// The test landed in the band at `sample`.
    #[must_use]
    pub fn undecided(sample: u32, cause: Indeterminate) -> Self {
        Self(IncidenceShape::Undecided {
            sample,
            cause,
            unsettled: false,
        })
    }

    /// The test stopped at its caps, or on a datum it cannot read, before
    /// it read where the carrier lies, by `cause`: [`Self::undecided`] to
    /// every reader but [`Self::shown_in_band`].
    pub(crate) fn unsettled(cause: Indeterminate) -> Self {
        Self(IncidenceShape::Undecided {
            sample: 0,
            cause,
            unsettled: true,
        })
    }

    /// **Whether the carrier is shown in the band of its chart**, neither
    /// on it nor off: at a pose the band decided, or by a reading that lies
    /// in the band. A test that stopped at its caps, a reading that straddles
    /// the band's edge and one that could not be read show nothing of the
    /// kind, though each ends in the same lever or the defect ending
    /// ([`IncidenceRead::ending`]).
    #[must_use]
    pub fn shown_in_band(&self) -> bool {
        match self.0 {
            IncidenceShape::Decided {
                margin: Some(OffMargin::InBand(margin)),
                ..
            } => !margin.is_invalid(),
            IncidenceShape::Undecided {
                cause, unsettled, ..
            } => !unsettled && cause.in_band(),
            IncidenceShape::Decided { .. } | IncidenceShape::Exceeded { .. } => false,
        }
    }

    /// **What the test read**, the one classification every reader of an
    /// incidence refusal decides on.
    #[must_use]
    pub fn read(&self) -> IncidenceRead {
        match self.0 {
            IncidenceShape::Decided { margin, .. } => IncidenceRead::of_margin(margin),
            IncidenceShape::Exceeded { .. } => IncidenceRead::Off(None),
            IncidenceShape::Undecided { cause, .. } => IncidenceRead::Undecided(cause),
        }
    }

    /// The chart kind the description named and the carrier's, where the
    /// refusal names them (a closed-form arm's conclusion); `None` for a
    /// sampled test's, which names neither.
    #[must_use]
    pub fn kinds(&self) -> Option<(geom::SurfaceKind, geom::CurveKind)> {
        match self.0 {
            IncidenceShape::Decided { chart, carrier, .. } => Some((chart, carrier)),
            IncidenceShape::Exceeded { .. } | IncidenceShape::Undecided { .. } => None,
        }
    }

    /// Why a closed-form arm concluded it, in the arm's words; `None` for
    /// a sampled test's refusal.
    #[must_use]
    pub fn why(&self) -> Option<&'static str> {
        match self.0 {
            IncidenceShape::Decided { why, .. } => Some(why),
            IncidenceShape::Exceeded { .. } | IncidenceShape::Undecided { .. } => None,
        }
    }

    /// The arm of [`PcurveCheck::ChartIncidence`] (and the edge
    /// certificate's [`crate::CertCheck::ChartIncidence`]) it refused on.
    pub(crate) fn arm(&self) -> RefusedArm<'_> {
        match &self.0 {
            IncidenceShape::Decided { margin, .. } => {
                RefusedArm::SignCertain(margin.map(OffMargin::diag))
            }
            IncidenceShape::Exceeded { residual, .. } => RefusedArm::SignCertain(*residual),
            IncidenceShape::Undecided { cause, .. } => RefusedArm::Undecided(cause),
        }
    }

    /// The payload's text at the door whose checks are `C`: a
    /// closed-form arm's read in that door's words, and the sampled
    /// test's as that door says its incidence check escalated or
    /// exceeded.
    pub(crate) fn write_at<C: IncidenceDoor>(
        &self,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        match self.0 {
            IncidenceShape::Decided {
                chart,
                carrier,
                why,
                margin,
            } => C::write_decided(f, (chart, carrier), why, margin),
            IncidenceShape::Exceeded { sample, .. } => C::INCIDENCE.write_exceeded(f, sample),
            IncidenceShape::Undecided {
                sample, ref cause, ..
            } => C::INCIDENCE.write_escalated(f, sample, cause),
        }
    }
}

/// **A certification door whose refusals carry [`IncidenceRefusal`]**:
/// its checks, which name the incidence test ([`Self::INCIDENCE`]), and
/// its words for a check's escalation, a check's residual past the band,
/// and a closed-form arm's incidence read. The payload's text
/// ([`IncidenceRefusal::write_at`]) and the general arms' guard
/// ([`general`]) read each door through it.
pub(crate) trait IncidenceDoor: Copy + PartialEq {
    /// The door's incidence check.
    const INCIDENCE: Self;

    /// This check's escalation at `sample`, as the door's payload says it.
    fn write_escalated(
        self,
        f: &mut core::fmt::Formatter<'_>,
        sample: u32,
        cause: &Indeterminate,
    ) -> core::fmt::Result;

    /// This check's residual past the band at `sample`, as the door's
    /// payload says it.
    fn write_exceeded(self, f: &mut core::fmt::Formatter<'_>, sample: u32) -> core::fmt::Result;

    /// A closed-form arm's read of a carrier off its chart (`margin`
    /// `None` or [`OffMargin::Past`]) or at a pose on it
    /// ([`OffMargin::InBand`]), in the door's words.
    fn write_decided(
        f: &mut core::fmt::Formatter<'_>,
        kinds: (geom::SurfaceKind, geom::CurveKind),
        why: &'static str,
        margin: Option<OffMargin>,
    ) -> core::fmt::Result;
}

/// **`check` as a general arm (`Escalated`, `ResidualExceeded`) carries
/// it**: never the door's incidence check, which every mint refuses as
/// the door's `Incidence` variant. Asserted where a general arm is minted
/// from a check held in a variable, and again where a refusal is decided
/// (`decided()`), so an incidence refusal spelled as a general arm fails
/// loud rather than read as another check's refusal.
pub(crate) fn general<C: IncidenceDoor>(check: C) -> C {
    assert!(
        check != C::INCIDENCE,
        "an incidence refusal minted as a general arm: mint it as the door's Incidence variant"
    );
    check
}

impl IncidenceDoor for PcurveCheck {
    const INCIDENCE: Self = Self::ChartIncidence;

    fn write_escalated(
        self,
        f: &mut core::fmt::Formatter<'_>,
        sample: u32,
        cause: &Indeterminate,
    ) -> core::fmt::Result {
        write!(
            f,
            "pcurve certification: {self:?} at sample {sample} escalated: {}",
            cause.payload()
        )
    }

    fn write_exceeded(self, f: &mut core::fmt::Formatter<'_>, sample: u32) -> core::fmt::Result {
        write!(
            f,
            "pcurve certification: {self:?} at sample {sample} definitely exceeds the \
             tolerance band — the pcurve does not represent the carrier through the map \
             (D4 ¶2; the residual is a 3-D displacement in metres)"
        )
    }

    fn write_decided(
        f: &mut core::fmt::Formatter<'_>,
        (chart, carrier): (geom::SurfaceKind, geom::CurveKind),
        why: &'static str,
        margin: Option<OffMargin>,
    ) -> core::fmt::Result {
        match margin {
            None | Some(OffMargin::Past(_)) => write!(
                f,
                "pcurve certification: the {} carrier does not lie on the {} chart — \
                 {why}{}. The edge is not on its face",
                carrier.name(),
                chart.name(),
                margin
                    .map(|m| format!(" (margin {:e} m)", m.diag()))
                    .unwrap_or_default()
            ),
            // Not shown off the chart: the carrier is read AT a pose where
            // no carrier of its kind lies on it, which says nothing about
            // whether the edge is on its face.
            Some(OffMargin::InBand(m)) => write!(
                f,
                "pcurve certification: the {} carrier is no curve of the {} chart at this \
                 tolerance — {why} (margin {m:e} m, within the band)",
                carrier.name(),
                chart.name(),
            ),
        }
    }
}

/// A closed-form arm's conclusion that the carrier cannot lie on the
/// chart, with why ([`IncidenceRefusal::off_chart`]).
#[derive(Clone, Copy, Debug)]
struct OffChart(&'static str);

impl OffChart {
    fn refusal<T: Real>(self, surface: &Surface<T>, carrier: &Curve3<T>) -> PcurveCertifyError {
        PcurveCertifyError::Incidence(IncidenceRefusal::off_chart(
            surface.kind(),
            carrier.kind(),
            self.0,
            None,
        ))
    }

    /// The refusal quoting the margin the decision read (D4 ¶1 (i)): a
    /// reading not shown away from a degenerate pose
    /// ([`OffMargin::InBand`]), or one decided past it
    /// ([`OffMargin::Past`]).
    fn with_margin<T: Real>(
        self,
        margin: OffMargin,
        surface: &Surface<T>,
        carrier: &Curve3<T>,
    ) -> PcurveCertifyError {
        PcurveCertifyError::Incidence(IncidenceRefusal::off_chart(
            surface.kind(),
            carrier.kind(),
            self.0,
            Some(margin),
        ))
    }
}

/// What a chart's incidence test decided about a carrier
/// ([`chart_incidence`]): not shown off the chart, or definitely off it.
#[derive(Clone, Copy, Debug)]
enum Incidence {
    /// Not shown off the chart.
    On,
    /// Off the chart, by the margin the test decided.
    Off(geom_core::MarginDiag),
}

/// The escalation an identity check on a stored image's copied data
/// raises at check 4 ([`PcurveCheck::ImageIdentity`]).
fn identity_escalated(cause: Indeterminate) -> PcurveCertifyError {
    PcurveCertifyError::Escalated {
        check: PcurveCheck::ImageIdentity,
        sample: 0,
        cause,
    }
}

/// The side `part`, a direction's part along a unit tangent, turns at the
/// lever `arm`, decided under `name`: its magnitude past the band, then
/// its sign.
///
/// # Errors
///
/// `name`'s escalation where either reading is in band or poison.
fn decided_sense<N: geom_core::decision::Names, T: Decide>(
    name: N,
    part: T,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<T, N::Escalation> {
    geom_core::k_stats::decide_positive(name, Margin::levered(part.abs(), arm), band)?;
    // A part whose magnitude decided positive decides a side, so the
    // gate's rejection of Zero is never reached.
    geom_core::k_stats::decide_nonzero(name, Margin::levered(part, arm), band)
        .map(geom_core::NonzeroSign::unit)
}

/// A circle on a torus chart that is neither a parallel nor a meridian:
/// a Villarceau circle, imaged as a [`Pcurve::FocalSection`], or no
/// circle of the torus.
///
/// **Incidence** ([`chart_incidence`], `ChartIncidence::Torus`):
/// a sampled point definitely off the torus refuses the circle as off
/// it; otherwise it is not shown off, and the gates decide its class.
///
/// **The Villarceau gates**, each a banded metre margin required Zero:
/// the centre `r` from the torus centre (`_offset`) in the equatorial
/// plane (`_equator`), the carrier plane through the torus centre
/// (`_plane`) and tilted `asin(r/R)` off the equator (`_tilt`, levered
/// at `R`), and the radius `R` (`_radius`). Together they pin the
/// Villarceau circle: the centre lies on the line where the plane meets
/// the equator. Not shown off the torus but past any gate is a circle no
/// closed form images — a circle ⊥ the axis centred `δ` off it leaves the
/// tube's crest by only `δ²/2r` — so D3's lane choice sends it to the
/// general lane, which is not written for a circle on a torus: it refuses
/// lever-only "not yet" (unit E4). How far off the torus a gate's failure
/// puts a circle depends on the gate and the torus (the gate site's
/// comment): about the gate's own margin for each gate on a ring torus,
/// so the incidence test reads such a circle first, but much less for the
/// plane gate near a horn torus, where a circle past that gate reaches
/// the gates. The gates are what tell the class from a circle that only
/// meets the torus within the band.
///
/// **The image** (variant docs): the vertex is the point
/// `centre + R·d̂` farthest from the axis (`d̂` the unit radial of the
/// centre), on the outer equator, so `t0` is its carrier parameter,
/// `u0` its chart azimuth and `v0 = −vl·t0` puts the tube angle `0`
/// there. `vl` and `sense` are the signs of the carrier's tangent there,
/// `R·(n × d̂)`, along the axis (`VillarceauRead::TubeRate`,
/// `±r`) and along the azimuth (`ChartClass::Orientation`,
/// `±√(R² − r²)`), each levered at `R`; each magnitude is first decided
/// positive, which fails only where the tube `r`, or `√(R² − r²)`, is at
/// the band's scale (the comment at `decided_sense`).
///
/// # Errors
///
/// [`PcurveCertifyError::Incidence`] off the torus;
/// [`Underived::General`] not shown off it and no Villarceau circle
/// shown (in band: with the ladder's cause), through the incidence door
/// ([`incidence::general_lane`]); [`PcurveCertifyError::Incidence`] read
/// in band ([`IncidenceRead::Undecided`]) when the incidence test lands
/// in the sliver band; and [`PcurveCertifyError::Escalated`]
/// ([`PcurveCheck::ChartClass`]) when a tangent's sign is not decided,
/// the class not shown (the comment at `decided_sense`).
#[expect(
    clippy::disallowed_methods,
    reason = "the Villarceau gates decide on the centre a circle stores: owed a reading as a datum (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn torus_oblique_circle<T: Decide>(
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    place: Placement<T>,
    band: Band,
    shown: incidence::Incident,
) -> Result<(Pcurve<T>, Derivation), Underived> {
    let (
        &Curve3::Circle(circle),
        &Surface::Torus {
            frame: torus_frame,
            ring,
        },
    ) = (carrier, surface)
    else {
        unreachable!("torus_oblique_circle: the torus arm reads a circle carrier")
    };
    let (big, r) = (ring.major_radius(), ring.minor_radius());
    let (c, n) = (circle.frame().origin(), circle.axis());
    let (center, axis, u_ref) = (
        torus_frame.origin(),
        torus_frame.axis_unit(),
        torus_frame.u_ref(),
    );
    let radius = circle.radius();
    // The circle's plane and its tangent turn about the circle: the
    // tilt and the sense parts are levered at its curvature arm.
    let arm = crate::circle_curvature_arm(&circle);
    let w = c - center;
    let w_r = geom::Line {
        origin: center,
        dir: axis,
    }
    .offset(c);
    let gates = [
        (VillarceauRead::Offset, Margin::of(w_r.norm() - r)),
        (VillarceauRead::Equator, Margin::of(w.dot(axis.get()))),
        (VillarceauRead::Plane, Margin::of(n.dot(w))),
        (
            VillarceauRead::Tilt,
            Margin::levered(n.cross(axis.get()).norm() - r / big, arm),
        ),
        (VillarceauRead::Radius, Margin::of(radius - big)),
    ];
    // Read as an identity ladder (`geom_core::ladder`), the spiric chart's
    // rule: a gate decided apart answers past an earlier in-band one.
    // What reaches these gates through `chart_pcurve`, as measured:
    // - On `R = 2`, `r = 0.7`, a circle's first-order departure from the
    //   torus at the 65 incidence samples has a one-dimensional null space
    //   (a turn about the axis, which moves no gate), and the least
    //   departure that puts any one gate at `m` is `m` for the offset,
    //   equator and radius, `0.9985·m` for the plane and `0.9966·m` for
    //   the tilt at its farthest sample: a gate past the band is read about
    //   as far off the torus by the incidence test, which decides first.
    //   Only in that sliver at the band's zero does a gate decide, and
    //   there the tilt chooses the lane: in band, the general lane
    //   (`pcurve_villarceau::a_tilt_just_past_the_band_takes_the_general_lane`).
    //   Both lanes' images of such a circle refuse in band when certified
    //   (the closed form on its map residual, the general lane on its
    //   incidence term), so there the choice names the refusal and decides
    //   no outcome.
    // - Near a horn torus the plane gate is cheaper. On `R = 2`,
    //   `R − r = 1e-6`, band `(1e-9, 1e-8)`, the Villarceau circle moved
    //   along its own normal by `3e-9` to `1e-8` escalates here on
    //   `_plane` (`pcurve_villarceau::a_plane_gate_in_band_near_the_horn_…`),
    //   and by `3e-8` is not shown off the torus, no Villarceau circle,
    //   and refused "not yet" (`NoGeneralLane`).
    // - The masking order needs a gate read before `_plane` (`_offset`,
    //   `_equator`) in band with `_plane` past it. On that near-horn pose,
    //   with `_plane` at `3e-8` or `5e-8`, `2e-9` or `5e-9` of offset or
    //   of equator departs about its own margin (`2.6e-9` for `2e-9` of
    //   offset, `2.03e-9` for `2e-9` of equator),
    //   and the incidence test escalates on it before the gates read
    //   anything.
    // `ladder`'s rows hold the rule itself.
    match read_identity(gates, band) {
        IdentityLadder::Zero(_) => {}
        // Not a Villarceau circle, and not shown off the torus (the
        // incidence test above): no closed form images it, so D3's lane
        // choice sends it to the general lane, which a circle on a torus
        // does not have yet ("not yet", unit E4).
        IdentityLadder::Apart { .. } => {
            return Err(incidence::general_lane(shown, None));
        }
        IdentityLadder::Undecided(cause) => {
            return Err(incidence::general_lane(shown, Some(cause.erased())));
        }
    }
    let d = w_r.normalize();
    let tangent = n.cross(d);
    // The tangent's two parts, levered at the circle's radius (`R`, by
    // `_radius`), are `R·sin θ` (`r` on a Villarceau circle) and
    // `R·cos θ` (`√(R² − r²)`), `θ` the plane's tilt. The router reaches here by two routes:
    // - Both class gates apart. `ChartClass::TorusAxial` read the
    //   tube-rate part's own number, `R·sin θ`, apart.
    //   `ChartClass::TorusMeridian` read `(a × b)·e / r = (R/r)·R·cos θ`
    //   apart. `R·cos θ` at the band's scale forces `R − r ≤ (K·ε)²/2R`,
    //   where `R/r` is one to below rounding, so the readings agree.
    // - The parallel arm: `_axial` Zero (`R·sin θ ≤ ε`) and
    //   `ChartClass::TorusCentered` apart (`‖w_r‖ ≥ K·ε`). Passing the
    //   gates above then needs `‖w_r‖ ≤ r + ε` (`_offset`) and
    //   `r ≤ R·sin θ + ε` (`_tilt`), so `‖w_r‖ ≤ 3·ε`: this route reaches
    //   here only at `K ≤ 3`, up to rounding, and there the tube-rate part
    //   decides Zero (measured at `R = 2`, `r = 1.8e-9`, band
    //   `(1e-9, 2e-9)`).
    // Neither part is an incidence reading: the test above did not show
    // the circle off the torus. Each route, read by its own gates:
    // - the parallel route (`_axial` Zero, `_centered` apart) reaches here
    //   only at `K ≤ 3`, and there the tube-rate part is a class reading of
    //   a circle at the band's scale: a Zero or in-band reading is the
    //   class not shown, a lane choice, "not yet" (`ChartClass`, Ev on
    //   PR 5113; `pcurve_villarceau::a_tube_rate_gates_rejected_zero_is_a_class_reading`);
    // - the both-apart route reads two numbers its gates already decided
    //   apart, so its parts decide too, up to rounding: nothing in band
    //   reaches the refusal from it, and a rounding-level reading would
    //   be the same class not shown.
    // So both end as the class reading; no check of its own is owed
    // (check 4's re-read of a class in band ends `ChartClass` too,
    // `check_4_class_rows`).
    let reread = |cause| incidence::class_escalated(shown, cause);
    let part = |along: Vec3<T>| tangent.dot(along);
    let vl = decided_sense(VillarceauRead::TubeRate, part(axis.get()), arm, band)
        .map_err(|e| reread(e.erased()))?;
    let sense = decided_sense(
        ChartClass::Orientation,
        part(axis.get().cross(d)),
        arm,
        band,
    )
    .map_err(|e| reread(e.erased()))?;
    let Some(form) = carrier_harmonic(carrier) else {
        unreachable!("carrier_harmonic: a circle has its harmonic form")
    };
    // Read through `Azimuth::principal`, so a direction of no length (an
    // undefined `t0`) reads `0` here as everywhere.
    let t0 = Azimuth::of(d.dot(form.b), d.dot(form.a)).principal(band);
    let cv = axis.get().cross(u_ref);
    // The tube angle, `vl·(t − t0)` from the carrier's own parameter, is
    // an angle of the chart like the azimuth: placed in the window at the
    // span's midpoint, levered at the tube's radius.
    let v_read = T::zero() - vl * t0;
    let v0 = match place.turns(Along::Tube, v_read + vl * place.mid(), band)? {
        0 => v_read,
        k => v_read - Period::angle().times(k),
    };
    let image = |u0| FocalImage {
        u0,
        t0,
        second: Channel::Free {
            c: v0,
            a: T::zero(),
            b: T::zero(),
            l: vl,
        },
        beta: T::zero() - r / (big + (big.powi(2) - r.powi(2)).sqrt()),
        sense,
    };
    // The azimuth placed in the window at the span's midpoint, levered at
    // the major radius: `d` is a unit direction, and the circle's points
    // sit about the core circle `R` from the axis.
    let u0 = place.phase(
        Along::Azimuth,
        Azimuth::of(d.dot(cv), d.dot(u_ref)),
        |m| Pcurve::FocalSection(image(T::zero())).eval(m).x,
        band,
    )?;
    Ok((Pcurve::FocalSection(image(u0)), Derivation::FocalSection))
}

/// Why a circle off a torus chart is off it: one sample of it is past the
/// band from the torus.
const TORUS_OFF: &str = "the carrier's points are not on the torus (its distance from the torus \
                         at a sample is past the band)";

/// The carrier parameters [`chart_incidence`] samples over one turn.
// work-bound: unspendable — every sample is read, and what a miss between them can hide turns on how many
const INCIDENCE_SAMPLES: u32 = 64;

/// How far `p` stands off a cylinder's wall: a round one's `|‖w‖ − r|`
/// ([`wall_gap`]), and a floor on an elliptic one's
/// ([`crate::elliptic_stand_off`]).
fn cylinder_miss<T: Real>(wall: &Surface<T>, p: Point3<T>) -> T {
    match *wall {
        Surface::Cylinder { frame, radius } => {
            let (_, w) = crate::implicit::axial_radial(p, frame.origin(), frame.axis());
            wall_gap(radius.get(), w)
        }
        Surface::EllipticCylinder { frame, section } => {
            crate::elliptic_stand_off(frame, section, p).abs()
        }
        _ => unreachable!("cylinder_miss: the caller matched a cylinder"),
    }
}

/// The exact distance of `p` from an analytic curved chart: the sphere's
/// and the cylinder's `|‖w‖ − R|`, `w` the point's offset from the centre
/// or the axis ([`wall_gap`]), the double cone's `|elevation|`
/// ([`crate::implicit::cone_elevation`], exact on the double cone), the
/// torus's `|√((ρ − R)² + h²) − r|`. On a spindle sheet the torus's
/// form is the distance from the sheet's whole revolved circle, which
/// holds the sheet, so it bounds the sheet's from below: the one-sided
/// reading [`incidence_over_span_as`] decides. An elliptic cylinder's is
/// a floor too, the distance itself to first order
/// ([`crate::elliptic_stand_off`]). A spheroid's is the
/// distance to one of its points ([`geom::cover::to_spheroid`]), since a
/// carrier is read on the chart by it: from above by a thirtieth at most,
/// at depths to half the least radius of curvature.
fn chart_distance<T: Real>(surface: &Surface<T>, p: Point3<T>) -> T {
    match *surface {
        Surface::Sphere { frame, radius, .. } => wall_gap(radius.get(), p - frame.origin()),
        Surface::Cone(cone) => crate::implicit::cone_elevation(&cone, None, p).abs(),
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = surface.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let (h, w) = crate::implicit::axial_radial(p, center, axis);
            ((w.norm() - major_radius).powi(2) + h.powi(2)).sqrt() - minor_radius
        }
        .abs(),
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            ((p - origin).dot(normal) / normal.norm()).abs()
        }
        Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } => cylinder_miss(surface, p),
        Surface::Spheroid { frame, radii } => geom::cover::to_spheroid(frame, radii, p),
        Surface::Nurbs(_) | Surface::Approx(_) => {
            unreachable!("chart_distance: the incidence test reads a chart with a distance")
        }
    }
}

/// **The incidence test of a closed conic on its chart**: the sampled
/// test ([`incidence_over_span_as`]) over `turn`: one turn `[0, τ]`, whose
/// end repeats its start, or a sheet's own span.
///
/// # Errors
///
/// As [`incidence_over_span_as`].
fn chart_incidence<N: geom_core::decision::Names, T: Decide>(
    name: N,
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    turn: (T, T),
    slack: T,
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    incidence_over_span_as(name, surface, turn, |t| carrier.eval(t), slack, band)
}

/// **A carrier's sampled incidence test**: [`incidence_at`] over the
/// [`sample_schedule`] of `span`.
///
/// # Errors
///
/// As [`incidence_at`].
fn incidence_over_span_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    surface: &Surface<T>,
    span: (T, T),
    at: impl Fn(T) -> Point3<T>,
    slack: T,
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    incidence_at(name, surface, sample_schedule(span), at, slack, band)
}

/// **A carrier's incidence test at the parameters `ts`**, decided
/// one-sidedly: `Off` only when the carrier is definitely off the chart
/// somewhere. The largest exact distance from the chart of its points
/// at `ts` ([`farthest_at`]), less the rounding of the coordinates it is
/// computed from, bounds its distance from below, so a `Positive`
/// verdict on it is certified. (On a spheroid the distance is itself from
/// above, [`chart_distance`], so a `Positive` there certifies only that the
/// carrier is off by all but a thirtieth of the band's far edge.) Where `ts` holds every parameter the
/// distance can peak at (a line's, `line_incidence`) it is the
/// distance's supremum, so `Zero` shows the carrier within the band;
/// where `ts` is a schedule of samples, `Zero` says only that the
/// carrier is not shown off. Either is `On` here — the image the caller
/// derives is then measured by its certificate, and a carrier that is no
/// class of the chart takes D3's lane choice ([`incidence::general_lane`]).
/// The one decider of a closed conic's, a line's and a spline's tests.
///
/// # Errors
///
/// [`PcurveCertifyError::Incidence`] read in band
/// ([`IncidenceRead::Undecided`]) when the distance lands in the sliver
/// band, or is poisoned.
fn incidence_at<N: geom_core::decision::Names, T: Decide>(
    name: N,
    surface: &Surface<T>,
    ts: impl IntoIterator<Item = T>,
    at: impl Fn(T) -> Point3<T>,
    slack: T,
    band: Band,
) -> Result<Incidence, PcurveCertifyError> {
    Ok(
        match decided_distance(name, charged_distance(surface, ts, at, slack, band), band)? {
            Ok(_) => Incidence::On,
            Err(margin) => Incidence::Off(margin),
        },
    )
}

/// **[`incidence_at`] of a point or a line, whose distance a certifying
/// read holds** ([`Mint`]): the distance it decides and its decision where it
/// is not read off (`Ok`), the margin where it is (`Err`). The proof of its
/// zero is kept with it, and is sought. `heights` are given for a point or a line against a plane
/// ([`distance_from_plane`]).
///
/// # Errors
///
/// As [`incidence_at`].
fn incidence_read_at<N: geom_core::decision::Names, T: Decide>(
    name: N,
    surface: &Surface<T>,
    (ts, heights): (impl IntoIterator<Item = T>, Option<&[T]>),
    at: impl Fn(T) -> Point3<T>,
    slack: T,
    band: Band,
) -> Result<Result<(T, ProofSought), geom_core::MarginDiag>, PcurveCertifyError> {
    let charged = charged_distance(surface, ts, at, slack, band);
    match heights {
        Some(heights) => distance_from_plane(name, charged, heights, band),
        None => kept_distance(name, charged, band),
    }
}

/// **A charged distance's decision**: its margin, where it is not read off
/// (`Ok`) and where it is (`Err`).
///
/// # Errors
///
/// As [`incidence_at`].
fn decided_distance<N: geom_core::decision::Names, T: Decide>(
    name: N,
    charged: T,
    band: Band,
) -> Result<Result<geom_core::MarginDiag, geom_core::MarginDiag>, PcurveCertifyError> {
    let Decided { sign, margin, .. } =
        geom_core::k_stats::decide_reported(name, Margin::of(charged), band)
            .map_err(|e| incidence_escalated(N::erase(e)))?;
    Ok(match sign {
        Sign::Positive => Err(margin),
        Sign::Zero | Sign::Negative => Ok(margin),
    })
}

/// [`decided_distance`] of a distance that is held with its decision
/// ([`incidence_read_at`]), the proof of its zero sought.
fn kept_distance<N: geom_core::decision::Names, T: Decide>(
    name: N,
    charged: T,
    band: Band,
) -> Result<Result<(T, ProofSought), geom_core::MarginDiag>, PcurveCertifyError> {
    let sought = geom_core::k_stats::decide_keeping_proof(name, Margin::of(charged), band)
        .map_err(|e| incidence_escalated(N::erase(e)))?;
    Ok(match sought.decided() {
        Decided {
            sign: Sign::Positive,
            margin,
            ..
        } => Err(margin),
        _ => Ok((charged, sought)),
    })
}

/// **What a carrier is to a plane**, as [`distance_from_plane`] answers it.
/// Each answer carries the distance, with the margin that decided it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OnPlane {
    /// Within the band of it.
    On,
    /// Past the band of it.
    Off,
}

impl geom_core::k_stats::Answer for OnPlane {
    fn says(self) -> geom_core::k_stats::Says {
        geom_core::k_stats::Says {
            sign: match self {
                Self::On => Sign::Zero,
                Self::Off => Sign::Positive,
            },
            beside: [None, None],
        }
    }

    fn carries(self) -> bool {
        true
    }
}

/// **A point's or a line's distance from a plane, decided**
/// ([`kept_distance`]): `heights` are the point's signed height over the
/// plane as it is stored, or the line's at its span's two ends, which bound
/// it between them.
///
/// Over a box the algebra can prove a height zero and not prove so of its
/// size, which is a root, nor of the height over the plane slid to the
/// carrier (`incidence::anchored`), which has a quotient in it. The
/// distance is then a wide number, and a corner or an edge that is on its
/// face at every member would be left undecided. So at an enclosure scalar
/// the distance is one question asked through the reader door: by its
/// number, and where that does not decide, by whether every height is
/// `Zero`. The record holds the one answer, which is what a point scalar's
/// record holds. A point scalar proves nothing, and its distance is decided
/// as it is.
///
/// # Errors
///
/// As [`incidence_at`].
fn distance_from_plane<N: geom_core::decision::Names, T: Decide>(
    name: N,
    distance: T,
    heights: &[T],
    band: Band,
) -> Result<Result<(T, ProofSought), geom_core::MarginDiag>, PcurveCertifyError> {
    use geom_core::k_stats::{Answered, AttemptEnd, Ended, Unanswered, read_in_turn_with};
    if T::WITNESS == geom_core::Witness::Inexact {
        return kept_distance(name, distance, band);
    }
    let decide = |x: T| {
        geom_core::k_stats::decide_keeping_proof(name, Margin::of(x), band).map_err(|e| Ended {
            ending: AttemptEnd::Undecided(N::erase(e)),
            report: (),
        })
    };
    let by_distance = || {
        decide(distance).map(|sought| match sought.decided().sign {
            Sign::Zero => Answered::with(OnPlane::On, (distance, sought)),
            Sign::Positive | Sign::Negative => Answered::with(OnPlane::Off, (distance, sought)),
        })
    };
    // Every height is read before one ends the reading. The decision handed on
    // is of a height that the algebra did not prove, where there is one.
    let by_height = || {
        let read: Vec<_> = heights.iter().map(|&height| decide(height)).collect();
        let read = read.into_iter().collect::<Result<Vec<_>, _>>()?;
        let shown = read.iter().find(|d| !d.proven()).or(read.first());
        shown
            .filter(|_| read.iter().all(|d| d.decided().sign == Sign::Zero))
            .map(|d| Answered::with(OnPlane::On, (distance, *d)))
            .ok_or(Ended {
                ending: AttemptEnd::Unread,
                report: (),
            })
    };
    let read = read_in_turn_with(name, [false, true], |heights_too, _| {
        Ok::<_, core::convert::Infallible>(if heights_too {
            by_height()
        } else {
            by_distance()
        })
    });
    match read {
        Ok(Ok(Answered {
            answer,
            value: Some((distance, sought)),
        })) => Ok(match answer {
            OnPlane::On => Ok((distance, sought)),
            OnPlane::Off => Err(sought.decided().margin),
        }),
        Ok(Ok(Answered { value: None, .. })) => {
            unreachable!("both answers carry the distance")
        }
        Ok(Err(Unanswered::Escalated { escalation, .. })) => Err(incidence_escalated(escalation)),
        Ok(Err(Unanswered::Unrecorded { .. })) => {
            unreachable!("the distance's own reading decides or escalates")
        }
        Err(never) => match never {},
    }
}

/// **The distance [`incidence_at`] decides**: the largest distance from
/// the chart of the carrier's points at `ts`, less its rounding at a point
/// scalar (the charge `incidence_at` states). Arithmetic only: it decides
/// nothing.
fn charged_distance<T: Decide>(
    surface: &Surface<T>,
    ts: impl IntoIterator<Item = T>,
    at: impl Fn(T) -> Point3<T>,
    slack: T,
    band: Band,
) -> T {
    let (farthest, reach) = farthest_at(surface, ts, at);
    // The distance is computed from coordinates rounded at the samples'
    // reach, after a move into the carrier's frame that rounded by
    // `slack` (`incidence::anchored`): together the rounding `c`. It is
    // decided less that rounding, on a lower bound of the exact
    // distance, so a carrier on the chart reads Zero wherever it sits
    // and a miss is decided off only past its rounding. A miss inside
    // the rounding (a placement whose own ulp passes the band) is not
    // shown off here; the image it gets is measured by its certificate.
    //
    // The charge is `2c · far / (far + zero)`, a multiple of the
    // distance rather than `c` alone: a distance the symbolic tier
    // proves identically zero over a parameter box (`geom_core::sym`)
    // must stay a zero form once charged, or the box lane reads the
    // enclosure and escalates a theorem. It is the lower bound all the
    // same. A definite off reading has `charged ≥ escalate`, so
    // `far ≥ escalate ≥ zero`, the fraction is at least a half and the
    // charge at least `c`: `charged ≤ far − c`. On the chart `far ≤ c`:
    // if `c ≥ zero` the charge is at least `far` and `charged ≤ 0`;
    // otherwise `charged ≤ far < zero`. Either way it reads Zero.
    //
    // It is written as the distance times one factor, so an interval
    // enclosure `[a, b]` of the distance is charged at `a` for its lower
    // end and at `b` for its upper, rather than pairing `b` with the
    // charge at `a`; and clamped at zero (`max(0, 0)` is a zero form
    // too), so an on reading's enclosure does not straddle a negative
    // escalation.
    //
    // At an enclosure scalar ([`geom_core::Witness::Exact`]: `Interval`,
    // `Sym<Interval>`) none of this is charged: the move into the
    // carrier's frame and the distance are computed in the enclosure's
    // own arithmetic, which already holds the exact value, so the
    // distance is decided as it is, and its width is the lane's honest
    // reading.
    match T::WITNESS {
        geom_core::Witness::Exact => farthest,
        geom_core::Witness::Inexact if farthest.is_poison() => farthest,
        geom_core::Witness::Inexact => {
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            let c = slack + rounding_charge(T::from_f64(2.0) * reach);
            let zero = band.zero_width().at::<T>();
            (farthest * (T::one() - T::from_f64(2.0) * c / (farthest + zero))).max(T::zero())
        }
    }
}

/// **The one door to the general lane** (D3): a lane choice picks between
/// images of a carrier ON the chart, so before a class reading that did
/// not show one of the chart's own classes may take the general lane, or
/// refuse "not yet" ([`PcurveCheck::ChartClass`]), the chart's incidence
/// test must not have shown the carrier off the chart. The witness of
/// that ([`Incident`](incidence::Incident)) is built here and nowhere
/// else, so an arm that skips the test cannot build
/// [`Underived::General`] or a class escalation.
mod incidence {
    use super::{
        ChartClass, ChartIncidence, Curve3, Decide, Incidence, Indeterminate, OffChart,
        PcurveCertifyError, PcurveCheck, Placement, Surface, Underived, chart_incidence,
        cone_conic_incidence,
    };
    use geom_core::{Band, Margin, Sign};

    use geom_core::k_stats::{AttemptEnd, ProofSought};

    /// The carrier's incidence test on its chart did not show it off the
    /// chart, and over how much of it. Built only by [`incident_read`]. It
    /// holds no margin and no distance: a residual is held only where the
    /// scalar certifies (`geom-core` DL5.3: no dual reaches a certificate),
    /// as a record minted from [`incident_read`]'s distance (`super::Mint`).
    #[derive(Clone, Copy, Debug)]
    pub(super) struct Incident(Extent);

    /// **How much of the carrier is on the chart**: two answers, since an edge
    /// may be on a wall that its carrier leaves past the edge's ends. A slanted
    /// cut of one rod runs on the wall of another beside their touch, and is
    /// the section of the first alone.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Extent {
        /// A conic over its whole turn, so it is the chart's own curve; and
        /// every other carrier, whose closed forms ask no more than the span.
        Carrier,
        /// A conic over the edge's span and not shown so over its turn, so it
        /// is none of the chart's own curves.
        SpanAlone,
    }

    impl geom_core::k_stats::Answer for Extent {
        fn says(self) -> geom_core::k_stats::Says {
            use super::ConicExtent;
            use geom_core::decision::Names;
            let alone = (ConicExtent::SpanAlone.predicate(), Sign::Positive);
            geom_core::k_stats::Says {
                sign: Sign::Zero,
                beside: [(self == Self::SpanAlone).then_some(alone), None],
            }
        }
    }

    /// **The read in the carrier's own frame.** The carrier and the
    /// chart are moved together by the carrier's own anchor (a conic's or
    /// spiric's centre; a line's point at the middle of `span`, its
    /// parameter shifted by that middle, so no sample is more than half
    /// the span from it), so the carrier's points are
    /// evaluated at its own size; the chart's axis is made unit; and a
    /// plane's or cylinder's anchor, which the chart reads up to a slide
    /// in its plane or along its axis, is slid to its foot nearest the
    /// carrier. A move keeps every distance; the surface an axisymmetric
    /// chart denotes reads its axis's direction only (its length is a
    /// frame defect the at-rest margin bounds, which a distance taken
    /// through it would lever by the sample's height); and every
    /// coordinate the sampled distance is then computed from is of the
    /// carrier's size off the chart, wherever the chart's anchor sat.
    ///
    /// Returned with the move's own rounding, a first-order running
    /// bound ([`geom_core::running`]): the read charges it
    /// (`incidence_over_span_as`), so data exactly on the chart read Zero,
    /// and a miss the move's rounding could hide is not decided. A
    /// sphere's or torus's centre is within the chart's own size of any
    /// carrier on it, and a cone's apex slides nowhere, so theirs are
    /// read from where they sit. `None` for a spline carrier or chart,
    /// read where it is.
    ///
    /// The line's anchor is the middle of its span, not its origin: an
    /// enclosure's offset from an anchor at one end and its run from that
    /// end each carry the chart's width separately, where taken from the
    /// middle neither is longer than half the span. The anchor's own
    /// rounding (at `f64`) is in the offset's, so in the slack, and the
    /// moved line's origin is the anchor exactly.
    ///
    /// Returned as the moved carrier, the moved chart, the slack, and
    /// the shift the moved carrier's parameter is read less (`mid` for a
    /// line, zero otherwise).
    fn anchored<T: geom_core::Real>(
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        (t0, t1): (T, T),
    ) -> Option<(Curve3<T>, Surface<T>, T, T)> {
        use geom_core::running::{Rounded, cross, exact_vec};
        let mid = match carrier {
            Curve3::Line(_) => geom::mid_param(t0, t1),
            _ => T::zero(),
        };
        let k = match *carrier {
            Curve3::Line(geom::Line { origin, dir }) => {
                // bare-rounding: re-pose — a door read in a computation owed a re-posing.
                let [ox, oy, oz] = exact_vec(origin - geom_core::Point3::origin());
                // bare-rounding: re-pose — a door read in a computation owed a re-posing.
                let [dx, dy, dz] = exact_vec(dir.get());
                // bare-rounding: re-pose — a door read in a computation owed a re-posing.
                let m = Rounded::exact(mid);
                [ox + dx * m, oy + dy * m, oz + dz * m]
            }
            Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                exact_vec(stored_point(carrier)? - geom_core::Point3::origin())
            }
            _ => return None,
        };
        let mut moved = surface.clone();
        let anchor = moved.frame().map(|f| f.origin())?;
        // The anchor's offset from the carrier's, with its rounding.
        // bare-rounding: re-pose — a door read in a computation owed a re-posing.
        let [ax, ay, az] = exact_vec(anchor - geom_core::Point3::origin());
        let [kx, ky, kz] = k;
        let mut off = [ax - kx, ay - ky, az - kz];
        // Slid to about its foot nearest the carrier, along the chart:
        // on the axis by `axis·λ`, in the plane by `normal × q`, each a
        // move the chart is blind to for ANY `λ` or `q` (a point of the
        // axis line, of the plane). So `λ` and `q` are the foot's, taken
        // in plain arithmetic, nothing decided and nothing charged for
        // them: only the move by them is the chart's, and its rounding is
        // the offset's (`Rounded`). A degenerate direction poisons them,
        // and the poisoned read escalates.
        let plain = |r: [Rounded<T>; 3]| geom_core::Vec3::new(r[0].value, r[1].value, r[2].value);
        let by = |off: [Rounded<T>; 3], v: [Rounded<T>; 3]| {
            [off[0] + v[0], off[1] + v[1], off[2] + v[2]]
        };
        match *surface {
            // At an enclosure scalar the foot itself, `n·(off·n)/(n·n)`:
            // its arithmetic encloses the exact foot, which is on the
            // plane, so nothing need be tracked (and a sum of the offset
            // and its large in-plane part would widen it).
            Surface::Plane { frame, .. } if T::WITNESS == geom_core::Witness::Exact => {
                let normal = frame.axis();
                let foot = normal * (plain(off).dot(normal) / normal.dot(normal));
                // bare-rounding: re-pose — a door read in a computation owed a re-posing.
                off = exact_vec(foot);
            }
            Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                let q = normal.cross(plain(off)) / normal.dot(normal);
                // bare-rounding: re-pose — a door read in a computation owed a re-posing.
                off = by(off, cross(exact_vec(normal), exact_vec(q)));
            }
            Surface::Cylinder { frame, .. } | Surface::EllipticCylinder { frame, .. } => {
                let axis = frame.axis();
                // bare-rounding: re-pose — a door read in a computation owed a re-posing.
                let lambda = Rounded::exact(T::zero() - plain(off).dot(axis) / axis.dot(axis));
                // bare-rounding: re-pose — a door read in a computation owed a re-posing.
                let [x, y, z] = exact_vec(axis);
                off = by(off, [x * lambda, y * lambda, z * lambda]);
            }
            _ => {}
        }
        // bare-rounding: re-pose — a door read in a computation owed a re-posing.
        let error = geom_core::running::summed_bound(off);
        let anchor = geom_core::Point3::new(off[0].value, off[1].value, off[2].value);
        if let Some(frame) = moved.frame_mut() {
            *frame = frame.with_origin(anchor);
        }
        // The carrier's own anchor lands on the origin exactly: its one
        // placement stood there (a map that keeps the placement, so an
        // ellipse held on its arc is held on it still), where `k − k`
        // would be zero at `f64` and at an enclosure scalar twice `k`'s
        // width wide.
        let origin = geom_core::Point3::origin();
        let carrier = match *carrier {
            Curve3::Line(geom::Line { dir, .. }) => Curve3::line(origin, dir),
            Curve3::Circle(c) => Curve3::Circle(c.placed(|at| at.with_origin(origin))),
            Curve3::Ellipse(e) => Curve3::Ellipse(e.mapped(|at| at.with_origin(origin))),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => Curve3::Spiric {
                frame: frame.with_origin(origin),
                ring,
                offset,
            },
            _ => unreachable!("anchored: the carrier's kind is the one its anchor was read off"),
        };
        Some((carrier, moved, error, mid))
    }

    /// **The point a curved carrier stores**: a circle's or a spiric's
    /// centre, an ellipse's centre or the point of its arc it is held at
    /// ([`geom::CurveDatum::Anchor`]), read off its stored data. The
    /// anchor of a move that keeps every distance ([`anchored`]), which
    /// any point would serve: this one lands the carrier's placement on
    /// the origin with no rounding.
    fn stored_point<T: geom_core::Real>(carrier: &Curve3<T>) -> Option<geom_core::Point3<T>> {
        use geom::{CurveDatum, DatumValue};
        match carrier
            .data()
            .named(CurveDatum::Anchor)
            .or_else(|| carrier.data().named(CurveDatum::Center))
        {
            Some(DatumValue::Point(p)) => Some(p),
            _ => None,
        }
    }

    /// A point as the anchored read takes it: a line through it, whose
    /// origin is the frame's anchor and whose direction nothing reads.
    pub(super) fn point_probe<T: geom_core::Real>(point: geom_core::Point3<T>) -> Curve3<T> {
        Curve3::line(point, geom_core::UnitVec3::exact_x())
    }

    /// **The chart's incidence test of one point** ([`super::read_point_incidence`]):
    /// the point's distance from an analytic chart, decided by
    /// [`incidence_at`](super::incidence_at)'s body in the point's own
    /// frame ([`anchored`]), that distance and its decision where it is not
    /// read off; from a spline chart, by its control hulls
    /// (`spline_incidence`), which hold no distance. `Err` is the margin of
    /// a point read off.
    ///
    /// # Errors
    ///
    /// As [`super::read_point_incidence`].
    pub(super) fn point_read<T: Decide>(
        point: geom_core::Point3<T>,
        surface: &Surface<T>,
        band: Band,
    ) -> Result<Result<Option<(T, ProofSought)>, geom_core::MarginDiag>, PcurveCertifyError> {
        if let Some(chart) = surface.spline_chart() {
            #[cfg(test)]
            if super::mutants::spline_shown_unread() {
                return Ok(Ok(None));
            }
            return Ok(
                match super::spline_incidence::spline_point_incidence_as(
                    crate::pcurve_cache::ChartIncidence::SplinePoint,
                    chart,
                    point,
                    band,
                )? {
                    Incidence::On => Ok(None),
                    Incidence::Off(margin) => Err(margin),
                },
            );
        }
        let probe = point_probe(point);
        let (moved, slack) = match anchored(&probe, surface, (T::zero(), T::zero())) {
            Some((_, moved, slack, _)) => (moved, slack),
            None => (surface.clone(), T::zero()),
        };
        let heights = heights_over(surface, [point]);
        Ok(super::incidence_read_at(
            crate::pcurve_cache::ChartIncidence::Point,
            &moved,
            (
                super::sample_schedule((T::zero(), T::zero())),
                heights.as_ref().map(<[T; 1]>::as_slice),
            ),
            |_| geom_core::Point3::origin(),
            slack,
            band,
        )?
        .map(Some))
    }

    /// **The signed heights of `points` over `surface`**, lengths, where it
    /// is a plane.
    fn heights_over<T: geom_core::Real, const N: usize>(
        surface: &Surface<T>,
        points: [geom_core::Point3<T>; N],
    ) -> Option<[T; N]> {
        matches!(surface, Surface::Plane { .. })
            .then(|| points.map(|p| crate::implicit::implicit_residual(surface, p)))
    }

    /// [`incident_read`]'s verdict alone.
    pub(super) fn incident_as<T: Decide>(
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        place: Placement<T>,
        band: Band,
    ) -> Result<Incident, PcurveCertifyError> {
        incident_read(carrier, surface, place, band).map(|(shown, _)| shown)
    }

    /// **[`incident_as`] ahead of a chart's closed forms**, which image the
    /// chart's own curves: a conic on the chart over the span alone is none
    /// of them, however near, and takes the general lane.
    ///
    /// # Errors
    ///
    /// The read's refusal, or [`Underived::General`].
    pub(super) fn own_curve<T: Decide>(
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        place: Placement<T>,
        band: Band,
    ) -> Result<Incident, Underived> {
        let shown = incident_as(carrier, surface, place, band)?;
        match shown.0 {
            Extent::Carrier => Ok(shown),
            Extent::SpanAlone => Err(general_lane(shown, None)),
        }
    }

    /// **A bound on how far a conic stands from its chart over the edge's
    /// `span`**, in metres: the form's range along it
    /// ([`crate::implicit::range_over_span`]), which holds every point
    /// between the span's ends, converted on the chart's levers. It is a
    /// bound from above, where [`chart_incidence`]'s distance is of samples
    /// and less its rounding, so a zero of it shows the edge on the chart.
    ///
    /// `None` where no bound is written (a spheroid, whose conics have no
    /// general image either, and a sheet, which reads its span by samples),
    /// and on a cone where the span is not clear of the apex's height.
    ///
    /// # Errors
    ///
    /// The cone's clearance undecided.
    fn conic_off_chart<T: Decide>(
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        span: (T, T),
        band: Band,
    ) -> Result<Option<T>, AttemptEnd> {
        use super::projected::{Locus, Meters};
        use crate::implicit::{conic_form_sup, range_over_span};
        let Some(conic) = carrier.conic() else {
            return Ok(None);
        };
        let position = conic.position();
        // The conic's least distance from the axis over the span.
        let near = |origin, axis| {
            let off = position.squared_distance(origin, Some(axis));
            range_over_span(&off, span).0.max(T::zero()).sqrt()
        };
        let (rho, axial) = match surface {
            Surface::Plane { frame } => {
                return Ok(Some(super::conic_height_sup(position, frame, span)));
            }
            Surface::Cone(cone) => {
                let height = position.height(cone.apex(), cone.axis());
                let (lo, hi) = range_over_span(&height, span);
                let clear = lo.max(T::zero() - hi);
                let clears = Margin::of(clear);
                match geom_core::k_stats::decide(ChartClass::ConeNappe, clears, band)? {
                    Sign::Positive => {}
                    Sign::Zero | Sign::Negative => return Ok(None),
                }
                (near(cone.apex(), cone.axis_unit()), clear)
            }
            Surface::Torus { frame, .. } => (near(frame.origin(), frame.axis_unit()), T::zero()),
            // The others' conversions hold a floor of their own.
            _ => (T::zero(), T::zero()),
        };
        let form = conic_form_sup(surface, conic, span);
        let meters = Meters::of(surface, Locus::Carrier, |x| x);
        let (Some(form), Some(meters)) = (form, meters) else {
            return Ok(None);
        };
        // Every lever is positive here: a cone's is at least its axial part,
        // cleared above, and a ring torus's `(ρ + R)² − r²` at least
        // `R² − r²`.
        let Ok::<_, core::convert::Infallible>(metres) = meters.over_at(form, rho, axial, Ok);
        Ok(Some(metres))
    }

    /// **A conic's incidence test**: whether the edge is on the chart, and
    /// whether its conic is there too. The turn is read first, by samples
    /// that every arc of the conic shares ([`chart_incidence`]; on a cone
    /// [`cone_conic_incidence`]). Where it does not show the conic on, the
    /// edge is asked about alone, by a bound over its span
    /// ([`conic_off_chart`]): an arc on its face whose conic leaves the face
    /// past the arc's ends is on the face.
    ///
    /// # Errors
    ///
    /// Where the edge is not shown on the chart: in band where either
    /// reading is, and otherwise by the edge's own samples
    /// ([`edge_samples`]). A conic off the chart says nothing of an arc of
    /// it, and nor does a bound past the band. So where a sample of the edge is
    /// off, the refusal is what the turn's reading refused with, and where none
    /// is, it is in band. Where the edge has no bound it is the turn's too.
    fn conic_incidence<T: Decide>(
        (name, over_turn): (ChartIncidence, impl Fn() -> Result<(), PcurveCertifyError>),
        (carrier, surface): (&Curve3<T>, &Surface<T>),
        span: (T, T),
        slack: T,
        band: Band,
    ) -> Result<Incident, PcurveCertifyError> {
        use geom_core::k_stats::{Answered, Ended, read_in_turn_with};
        // A refusal is decided over the run's whole box, or has no bound at
        // any member of it.
        let mut past = None;
        let mut over_span = || match conic_off_chart(carrier, surface, span, band)? {
            None => Err(AttemptEnd::Decided),
            Some(off) => {
                let read = geom_core::k_stats::decide_reported(name, Margin::of(off + slack), band)
                    .map_err(|e| AttemptEnd::Undecided(e.erased()))?;
                match read.sign {
                    Sign::Zero | Sign::Negative => Ok(()),
                    Sign::Positive => {
                        past = Some(read);
                        Err(AttemptEnd::Decided)
                    }
                }
            }
        };
        let read = read_in_turn_with(name, [Extent::Carrier, Extent::SpanAlone], |extent, _| {
            let read = match extent {
                // What it left undecided is its ending, by the door's own frame.
                Extent::Carrier => over_turn().map_err(|report| Ended {
                    ending: AttemptEnd::Decided,
                    report: Some(Box::new(report)),
                }),
                Extent::SpanAlone => over_span().map_err(|ending| Ended {
                    ending,
                    report: None,
                }),
            };
            Ok::<_, core::convert::Infallible>(read.map(|()| Answered::<_, ()>::bare(extent)))
        });
        let Ok(read) = read;
        let attempts = match read {
            Ok(on) => return Ok(Incident(on.answer)),
            // reader_door: refusal — the edge was not shown on, and what follows picks the refusal that says why
            Err(unanswered) => unanswered.into_attempts(),
        };
        let undecided = attempts.iter().find_map(|(ending, report)| match ending {
            AttemptEnd::Undecided(cause) => Some((*cause, report.clone())),
            AttemptEnd::Unsettled | AttemptEnd::Unread | AttemptEnd::Decided => None,
        });
        Err(match undecided {
            Some((_, Some(report))) => *report,
            Some((cause, None)) => super::incidence_escalated(cause),
            None => {
                let Some((_, Some(report))) = attempts.into_iter().next() else {
                    unreachable!("the turn's reading ends with its refusal")
                };
                let Some(past) = past else {
                    return Err(*report);
                };
                match edge_samples((name, slack, band), (carrier, surface), span)? {
                    super::Decided {
                        sign: Sign::Positive,
                        ..
                    } => *report,
                    // The samples are under the edge's distance and the bound is over it.
                    under => super::incidence_unsettled(
                        geom_core::k_stats::straddle(name, under, past, band).erased(),
                    ),
                }
            }
        })
    }

    /// The edge's distance from its chart at the samples of its span, decided:
    /// it is under the edge's own.
    ///
    /// # Errors
    ///
    /// The samples read in band.
    fn edge_samples<T: Decide>(
        (name, slack, band): (ChartIncidence, T, Band),
        (carrier, surface): (&Curve3<T>, &Surface<T>),
        span: (T, T),
    ) -> Result<super::Decided, PcurveCertifyError> {
        let samples = super::sample_schedule(span);
        let off = super::charged_distance(surface, samples, |t| carrier.eval(t), slack, band);
        geom_core::k_stats::decide_reported(name, Margin::of(off), band)
            .map_err(|e| super::incidence_escalated(e.erased()))
    }

    /// **The chart's incidence test of `carrier`**: a carrier shown off
    /// the chart refuses, read off its chart (`IncidenceRead::Off`), one whose
    /// test lands in band escalates [`PcurveCheck::ChartIncidence`], and only
    /// one not shown off it is [`Incident`]. A closed conic is read over its
    /// turn, and where that does not show it on, over the span
    /// ([`conic_incidence`]); a line is sampled over the placement's span, the
    /// only part of it the image states, and so is every carrier on a spline
    /// chart, a bounded patch read by its control hulls (`spline_incidence`).
    ///
    /// Beside the witness is the distance the test decided and its decision
    /// where the read is a line's on an analytic chart (the supremum of its
    /// distance from the chart over the span), and `None` for every other
    /// read, a read already taken (`Placement::shown`) included.
    pub(super) fn incident_read<T: Decide>(
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        place: Placement<T>,
        band: Band,
    ) -> Result<(Incident, Option<(T, ProofSought)>), PcurveCertifyError> {
        let on = Incident(Extent::Carrier);
        // A placement carrying the read already taken on this chart is
        // not read again (`Placement::shown`).
        if let Some(shown) = place.shown {
            return Ok((shown, None));
        }
        #[cfg(test)]
        if super::mutants::skip_incidence() {
            return Ok((on, None));
        }
        // A spline chart is a bounded patch, so the read is the span's
        // whatever the carrier ([`super::spline_incidence`]).
        if let Some(chart) = surface.spline_chart() {
            let name = match surface {
                Surface::Approx(_) => crate::pcurve_cache::ChartIncidence::Approx,
                _ => crate::pcurve_cache::ChartIncidence::Nurbs,
            };
            return match super::spline_incidence::spline_incidence_as(
                name, chart, carrier, place.span, band,
            )? {
                Incidence::On => Ok((on, None)),
                Incidence::Off(margin) => Err(OffChart(
                    "the carrier's points are not on the spline chart (a sample's distance from \
                     its control hulls is past the band)",
                )
                .with_margin(super::OffMargin::Past(margin), surface, carrier)),
            };
        }
        // Read in the chart's own frame, so a sample's distance carries
        // the rounding of the carrier's size, not of its placement.
        let anchored = anchored(carrier, surface, place.span);
        let stored = (carrier, surface);
        let (carrier, surface, slack, shift) = anchored
            .as_ref()
            .map_or((carrier, surface, T::zero(), T::zero()), |(c, s, e, m)| {
                (c, s, *e, *m)
            });
        // The chart's incidence row per surface, spelled where the census
        // reads it.
        let (name, off_why) = match (carrier, surface) {
            (Curve3::Circle(..) | Curve3::Ellipse(..), Surface::Cone(_)) => {
                let over_turn = || cone_conic_incidence(carrier, surface, slack, band);
                let read = (ChartIncidence::Cone, over_turn);
                return conic_incidence(read, (carrier, surface), place.span, slack, band)
                    .map(|shown| (shown, None));
            }
            (Curve3::Line(_), _) => {
                let (t0, t1) = place.span;
                let heights = heights_over(stored.1, [t0, t1].map(|t| stored.0.eval(t)));
                let span = (t0 - shift, t1 - shift);
                return line_incidence(carrier, surface, (span, heights), slack, band)
                    .map(|line| (on, Some(line)));
            }
            (_, Surface::Sphere { .. }) => (
                crate::pcurve_cache::ChartIncidence::Sphere,
                "the carrier's points are not at the sphere's radius from its centre",
            ),
            (_, Surface::Spheroid { .. }) => (
                crate::pcurve_cache::ChartIncidence::Spheroid,
                "the carrier's points are not on the spheroid (a bound under its distance from \
                 a sample is past the band)",
            ),
            (_, Surface::Torus { .. }) => {
                (crate::pcurve_cache::ChartIncidence::Torus, super::TORUS_OFF)
            }
            (_, Surface::Spindle { .. }) => (
                crate::pcurve_cache::ChartIncidence::Spindle,
                "the carrier's points are not on the spindle sheet's revolved circle (their \
                 distance from it at a sample is past the band)",
            ),
            (_, Surface::Cylinder { .. }) => (
                crate::pcurve_cache::ChartIncidence::Cylinder,
                "the carrier's points are not at the cylinder's radius from its axis",
            ),
            (_, Surface::EllipticCylinder { .. }) => (
                crate::pcurve_cache::ChartIncidence::EllipticCylinder,
                "the carrier's points are not on the elliptic cylinder's wall",
            ),
            (_, Surface::Plane { .. }) => (
                crate::pcurve_cache::ChartIncidence::Plane,
                "the carrier's points are not on the plane",
            ),
            _ => unreachable!(
                "incident: a spline carrier on an analytic chart takes its own test \
                 (`net_sampled_incidence`)"
            ),
        };
        // A sheet's meridian circle leaves the sheet past its apexes, so
        // a sheet reads only the edge's span.
        let turn = match super::RevolvedTube::of(surface) {
            Some(super::RevolvedTube::Sheet) => place.span,
            Some(super::RevolvedTube::Ring) | None => (T::zero(), T::tau()),
        };
        let over_turn = || match chart_incidence(name, carrier, surface, turn, slack, band)? {
            Incidence::On => Ok(()),
            Incidence::Off(margin) => {
                Err(OffChart(off_why).with_margin(super::OffMargin::Past(margin), surface, carrier))
            }
        };
        if carrier.conic().is_none() {
            return over_turn().map(|()| (on, None));
        }
        let read = (name, over_turn);
        conic_incidence(read, (carrier, surface), place.span, slack, band)
            .map(|shown| (shown, None))
    }

    /// A line's incidence test: [`super::incidence_at`] at the
    /// placement's `span` ends and at every parameter between where the
    /// line's distance from the chart can peak
    /// ([`super::line_incidence`]), so the read is the distance's
    /// supremum over the span. `heights` are the line's over a plane as it
    /// is stored, at the span's two ends ([`super::distance_from_plane`]).
    fn line_incidence<T: Decide>(
        carrier: &Curve3<T>,
        surface: &Surface<T>,
        (span, heights): ((T, T), Option<[T; 2]>),
        slack: T,
        band: Band,
    ) -> Result<(T, ProofSought), PcurveCertifyError> {
        let Curve3::Line(line) = carrier else {
            unreachable!("line_incidence: the line arm reads a line")
        };
        super::incidence_read_at(
            crate::pcurve_cache::ChartIncidence::Line,
            surface,
            (
                line_params(line, surface, span),
                heights.as_ref().map(<[T; 2]>::as_slice),
            ),
            |t| carrier.eval(t),
            slack,
            band,
        )?
        .map_err(|margin| line_off(margin, surface, carrier))
    }

    /// **The parameters a line's distance from the chart can peak at over
    /// `span`**: its ends and the critical parameters between
    /// ([`super::line_incidence`]), so the farthest of them is the
    /// distance's supremum.
    fn line_params<T: Decide>(line: &geom::Line<T>, surface: &Surface<T>, span: (T, T)) -> Vec<T> {
        let (t0, t1) = span;
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place: a
        //   sample schedule's fraction: a line's critical parameter read at its data's middles, a
        //   place in the span to read the distance at; a definite Off does not rely on its value,
        //   the supremum (a Zero read as within the band) relies on its placement
        let inner: Vec<T> = super::line_incidence::critical_fractions(line, surface, span)
            .into_iter()
            .map(|l| t0 + (t1 - t0) * T::from_f64(l))
            .collect();
        #[cfg(test)]
        let inner = if super::mutants::sampled_line_incidence() {
            super::sample_schedule(span).collect()
        } else {
            inner
        };
        [t0, t1].into_iter().chain(inner).collect()
    }

    /// The refusal of a line read off the chart.
    fn line_off<T: geom_core::Real>(
        margin: geom_core::MarginDiag,
        surface: &Surface<T>,
        carrier: &Curve3<T>,
    ) -> PcurveCertifyError {
        OffChart(
            "the line's points are not on the chart (its distance from the chart is past the \
             band somewhere in its span)",
        )
        .with_margin(super::OffMargin::Past(margin), surface, carrier)
    }

    /// [`general_lane`] for a class reading that landed in band: the
    /// refusal every class gate's in-band read takes.
    pub(super) fn undecided(shown: Incident) -> impl Fn(Indeterminate) -> Underived {
        move |cause| general_lane(shown, Some(cause))
    }

    /// **The general lane, behind the incidence test** (D3's lane
    /// choice): [`Underived::General`] for a carrier the test did not show
    /// off the chart (`shown`, its witness), carrying the class reading's
    /// cause where it was in band.
    pub(super) fn general_lane(shown: Incident, undecided: Option<Indeterminate>) -> Underived {
        Underived::General { shown, undecided }
    }

    /// The escalation of a class reading that did not show one of the
    /// chart's own classes, on a carrier [`incident_as`] did not show off
    /// the chart, where the pair has no general lane written
    /// ([`PcurveCheck::ChartClass`]): lever-only "not yet".
    pub(super) fn class_escalated(_shown: Incident, cause: Indeterminate) -> PcurveCertifyError {
        PcurveCertifyError::Escalated {
            check: PcurveCheck::ChartClass,
            sample: 0,
            cause,
        }
    }

    #[cfg(test)]
    #[allow(clippy::unwrap_used)]
    mod anchored_rows {
        use geom_core::{Point3, Vec3};

        /// **The anchored read's slack is its three offsets' bounds
        /// summed.** A circle read on a sphere does not slide, so each
        /// channel of the offset is one difference of two exact
        /// coordinates, charged `u` of its result; the slack is the sum of
        /// the three, which a reading of the widest alone falls short of.
        #[test]
        fn the_anchored_slack_sums_its_offsets_bounds() {
            let (centre, anchor) = (Point3::new(0.1, 0.7, 0.3), Point3::new(1.3, -0.45, 1.3));
            let carrier = geom::Curve3::circle(
                centre,
                Vec3::unit_z(),
                geom_core::Size::fixture(0.5),
                Vec3::unit_x(),
            );
            let sphere = geom::Surface::Sphere {
                frame: geom::Frame::new(anchor, Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
            };
            let (_, _, slack, _) = super::anchored(&carrier, &sphere, (0.0, 1.0)).unwrap();
            let u = geom_core::UNIT_ROUNDOFF;
            let charge = |a: f64, k: f64| u * (a - k).abs();
            let want = charge(anchor.x, centre.x)
                + charge(anchor.y, centre.y)
                + charge(anchor.z, centre.z);
            assert!(
                charge(anchor.x, centre.x) < want / 2.0,
                "the fixture's widest channel is not the sum"
            );
            assert_eq!(slack, want, "the slack is the offsets' bounds summed");
        }
    }
}

/// The escalation of a genuine incidence reading landing in the sliver
/// band: the sampled test (`incidence_over_span_as`) and the spiric wall's
/// centre read. No class gate raises it (a class reading in band is
/// [`PcurveCheck::ChartClass`]'s, through the incidence door).
fn incidence_escalated(cause: Indeterminate) -> PcurveCertifyError {
    PcurveCertifyError::Incidence(IncidenceRefusal::undecided(0, cause))
}

/// [`incidence_escalated`] for a test that stopped before it read where the
/// carrier lies ([`IncidenceRefusal::shown_in_band`]).
fn incidence_unsettled(cause: Indeterminate) -> PcurveCertifyError {
    PcurveCertifyError::Incidence(IncidenceRefusal::unsettled(cause))
}

/// The exact chart image of a [`geom::Curve3::Spiric`] — on its cutting
/// plane and on the two tori that hold it, and a typed refusal for every
/// other chart.
///
/// **Plane cap.** The chart is affine, so the carrier's own
/// combination `C(t) = (c + n·d) + m·f(t) + (a·r)·sin t` maps through
/// coefficient by coefficient: the constant point through the chart's
/// point map, `m` and `a·r` through its linear part
/// ([`SpiricImage::Cap`]'s docs).
///
/// **Torus wall.** Two decisions ([`SpiricImage::Wall`]'s derivation).
/// `sense = σ`, the sign of the cosine of the chart axis against the
/// carrier's (`SpiricImageRead::ChartAxis`): `+1` when they agree, `−1`
/// when they oppose. The incidence test has read the whole oval on the
/// chart by then, and a torus that holds the oval has its axis parallel
/// to the carrier's, so the cosine is `±1` and only its sign is read; an
/// exact zero refuses — a torus whose axis is perpendicular to the
/// carrier's holds no oval of it ([`spiric_off_own_chart`]). `torus`, which of the two tori
/// holding the oval the chart is: [`WallTorus::Own`] when its centre is
/// the carrier's (`SpiricImageRead::MintCenter`), else
/// [`WallTorus::Mirror`] — check 1 then gates the centre against
/// [`WallTorus::center`] of the tag, so a chart that is neither torus
/// refuses there. `u₀` is one `atan2` of `μ·n` in the chart frame;
/// `v₀` is zero at the mint and gains `k·τ` only from the loop walk's
/// branch shift.
///
/// Nothing here is a class decision beyond the sign and the tag: the
/// chart's incidence test reads the oval on the plane or the torus first
/// (a torus that is neither of its two is off it), then the image is
/// built, and [`PcurveCache::certify`] measures it against the chart and
/// the carrier.
///
/// # Errors
///
/// The incidence test's for a plane or torus the oval is not shown on
/// ([`incidence::incident_as`]); [`spiric_off_own_chart`]'s for a cylinder,
/// cone or sphere chart and for a torus whose axis is perpendicular to
/// the carrier's;
/// [`PcurveCertifyError::UnsupportedChart`] for a spline or
/// approximating chart, whose images are description-driven.
fn spiric_chart_pcurve<T: Decide>(
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    place: Placement<T>,
    band: Band,
) -> Result<Pcurve<T>, PcurveCertifyError> {
    let Curve3::Spiric {
        frame: carrier_frame,
        ring: torus_ring,
        offset,
    } = *carrier
    else {
        unreachable!("spiric_chart_pcurve: the one caller, `chart_pcurve`, routes spirics only")
    };
    let major_radius = torus_ring.major_radius();
    let minor_radius = torus_ring.minor_radius();
    let (center, axis, n) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    let spiric = |image| Pcurve::Spiric {
        major: major_radius,
        minor: minor_radius,
        offset,
        image,
    };
    // D3: whether the oval lies on the chart is read first, by the
    // chart's incidence test, before the cap or the wall is imaged.
    if matches!(surface, Surface::Plane { .. } | Surface::Torus { .. }) {
        incidence::incident_as(carrier, surface, place, band)?;
    }
    match *surface {
        Surface::Plane { frame } => {
            let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            let v_ref = normal.cross(u_ref);
            let chart = |v: Vec3<T>| Vec2::new(v.dot(u_ref), v.dot(v_ref));
            let w = (center + n * offset) - origin;
            let m = axis.cross(n);
            Ok(spiric(SpiricImage::Cap {
                p0: Point2::new(w.dot(u_ref), w.dot(v_ref)),
                pm: chart(m),
                pa: chart(axis * minor_radius),
            }))
        }
        Surface::Torus { frame, .. } => {
            let (chart_center, chart_axis, chart_u) = (frame.origin(), frame.axis(), frame.u_ref());
            let cv = chart_axis.cross(chart_u);
            // Both readings place the oval on one of the tori that hold
            // it, so their far or Zero arm is the chart's incidence, never
            // a lane choice. The incidence test above read the oval's
            // whole turn on this ring torus (a spiric's placement is never
            // the edge's alone), so the chart holds the oval and its axis
            // is the carrier's or the opposite one: the cosine is `±1`, a
            // sense with no length, read for its sign alone. An exact zero
            // is a perpendicular axis, which holds no oval (no margin to
            // quote); an enclosure that holds zero or a poisoned read shows
            // nothing about the axes. An oval small enough (its minor
            // radius just past `Kε`) can lie within the band of a large
            // torus whose axis is not its own; the centre gate below and
            // check 1 then refuse it, so that corner ends as a refusal, never
            // as a wrong image. The centre's reading in the sliver is the
            // chart's distance from the own torus, an incidence reading
            // ([`PcurveCheck::ChartIncidence`]).
            let perpendicular = || {
                spiric_off_own_chart(
                    "the chart torus's axis is perpendicular to the carrier's, and a spiric \
                     oval lies only on tori parallel to its own",
                )
                .refusal(surface, carrier)
            };
            let sigma = decide(
                SpiricImageRead::ChartAxis,
                Margin::sign_of(chart_axis.dot(axis)),
                Band::enclosure_sign(),
            )
            .map_err(|cause| {
                // No claim that the axes are perpendicular, and no lever
                // makes the read decide (the defect ending).
                spiric_off_own_chart(if cause.source().margin.is_invalid() {
                    "the chart torus's axis could not be read against the carrier's (its \
                     reading was poisoned)"
                } else {
                    "the chart torus's axis could not be read against the carrier's (its \
                     enclosure holds zero)"
                })
                .refusal(surface, carrier)
            })?
            .nonzero()
            .ok_or_else(perpendicular)?
            .unit::<T>();
            let torus = match decide(
                SpiricImageRead::MintCenter,
                Margin::norm3(chart_center - WallTorus::Own.center(center, n, offset)),
                band,
            )
            .map_err(|e| incidence_escalated(e.erased()))?
            {
                Sign::Zero => WallTorus::Own,
                Sign::Positive | Sign::Negative => WallTorus::Mirror,
            };
            let toward = n * torus.mu::<T>();
            // The tube angle, `σ·t` from the carrier's own parameter, is an
            // angle of the chart: placed in the window at the span's
            // midpoint, levered at the tube's radius.
            let v0 = match place.turns(Along::Tube, sigma * place.mid(), band)? {
                0 => T::zero(),
                k => T::zero() - Period::angle().times(k),
            };
            let wall = |u0| SpiricImage::Wall {
                u0,
                v0,
                sense: sigma,
                torus,
            };
            // The azimuth placed in the window at the span's midpoint, the
            // image read from `u0 = 0` being its motion there, levered at
            // the major radius (`n·μ` is a unit direction).
            let u0 = place.phase(
                Along::Azimuth,
                Azimuth::of(toward.dot(cv), toward.dot(chart_u)),
                |m| spiric(wall(T::zero())).eval(m).x,
                band,
            )?;
            Ok(spiric(wall(u0)))
        }
        Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. } => {
            let verdict = spiric_off_own_chart(
                "a spiric oval is an irreducible quartic, and every planar curve on a \
                 cylinder, cone, sphere or spheroid is a conic",
            );
            Err(verdict.refusal(surface, carrier))
        }
        Surface::Nurbs(_) => Err(PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Nurbs,
        }),
        Surface::Approx(_) => Err(PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Approx,
        }),
        Surface::Spindle { .. } => Err(PcurveCertifyError::UnsupportedChart {
            chart: geom::SurfaceKind::Spindle,
        }),
    }
}

/// A conic carrier on a cone chart that is not a rim: off the cone, or
/// not shown off it ([`chart_incidence`]).
///
/// Its lowest point's height from the apex, the larger of its height's
/// least and its depth's least ([`geom::ConicPoly::extremes`], read from
/// the point the conic stores), is decided first (`ChartClass::ConeNappe`): a conic that reaches the
/// apex's height leaves its nappe, and the apex plane meets the cone only
/// at the apex, so no circle or ellipse on the cone does.
///
/// # Errors
///
/// [`PcurveCertifyError::Incidence`]: at a pose where `z_min` lands in
/// the sliver band, and read in band ([`IncidenceRead::Undecided`]) where
/// the sampled distance does.
fn cone_conic_incidence<T: Decide>(
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    slack: T,
    band: Band,
) -> Result<(), PcurveCertifyError> {
    let (Some(conic), &Surface::Cone(cone)) = (carrier.conic(), surface) else {
        unreachable!("cone_conic_incidence: the cone arm reads a conic carrier")
    };
    // The conic's height above the apex, read from the point it stores:
    // its least `|h|` is its least height on one side, `lo`, or less its
    // greatest on the other, `−hi`; the larger of the two is negative
    // where the conic crosses the apex's height. With `h = c + amp·cos(·)`
    // it is `|c| − amp` in every case, the crossing included (`c ≥ 0`:
    // `lo = c − amp ≥ −c − amp = −hi`; `c < 0`: the mirror), so the
    // sliver reads the same magnitude as the centre's form, posed about
    // the stored point.
    let (lo, hi) = conic
        .position()
        .height(cone.held_point(), cone.axis())
        .extremes();
    let (lo, hi) = (cone.above_apex(lo), cone.above_apex(hi));
    let z_min = lo.max(T::zero() - hi);
    // A pose reading: in the sliver the conic is not shown away from the
    // apex's height, the pose the in-band Zero below names, so it ends in
    // the pose lever too (`OffMargin::InBand`), never "not shown on the
    // face" of a conic that may lie on it.
    let near_apex = OffChart(
        "the conic's lowest point is not shown away from the apex's height, where the apex \
         plane meets the cone only at the apex",
    );
    match geom_core::k_stats::decide_reported(ChartClass::ConeNappe, Margin::of(z_min), band)
        .map_err(|cause| {
            near_apex.with_margin(OffMargin::InBand(cause.source().margin), surface, carrier)
        })? {
        Decided {
            sign: Sign::Positive,
            ..
        } => {}
        Decided {
            sign: Sign::Negative,
            margin,
            ..
        } => {
            return Err(OffChart(
                "the conic reaches past the apex's height, and the apex plane meets the cone \
                 only at the apex",
            )
            .with_margin(OffMargin::Past(margin), surface, carrier));
        }
        Decided {
            sign: Sign::Zero,
            margin,
            ..
        } => {
            return Err(near_apex.with_margin(OffMargin::InBand(margin), surface, carrier));
        }
    }
    let turn = (T::zero(), T::tau());
    match chart_incidence(ChartIncidence::Cone, carrier, surface, turn, slack, band)? {
        Incidence::On => Ok(()),
        Incidence::Off(margin) => Err(OffChart(
            "the conic's points are not on the cone (its distance from the cone at a sample is \
             past the band)",
        )
        .with_margin(OffMargin::Past(margin), surface, carrier)),
    }
}

/// A spiric met with a chart that holds no oval of it: off the chart.
///
/// A spiric's offset is nonzero ([`geom::Curve3::spiric`] refuses a
/// plane through the axis, whose ovals are `Circle`s), so its oval is
/// an irreducible bicircular quartic (genus 1, the variant docs), and a
/// curve containing one oval of it contains all of it (Bézout). A
/// cylinder, cone or sphere meets the cutting plane in a conic, which
/// holds no such quartic. Another torus meets it in a bicircular
/// quartic too, and matching the two equations coefficient by
/// coefficient in the plane's frame forces a parallel axis, the same
/// `R` and `r`, and a centre either the carrier's or its MIRROR through
/// the plane (`center + 2·offset·n`). So the oval lies on its cutting
/// plane and on those two tori, each of which [`SpiricImage`] images,
/// and on no other analytic chart.
fn spiric_off_own_chart(why: &'static str) -> OffChart {
    OffChart(why)
}

// Check 4's per-arm lemma, swept, in a module of its own so the per-file
// test gate can skip the sweep without skipping the deterministic rows.
mod closed_bound;
mod held_row;
pub(crate) mod patch;
pub mod projected;
mod rate;
mod speed;
pub(crate) mod spline_incidence;
mod stated;
mod trig;
mod trim_error;
pub use held_row::HeldRow;
pub use projected::{
    FramedCarrier, PoleEnd, ProjectedChart, ProjectedImage, SectorChannel, SingularEnds,
    reads_singular_ends,
};
pub use rate::NoSecondRate;
pub use speed::{NoSpeedBound, harmonic_range};
pub(crate) use stated::{EdgeSpan, StatedDoor};

#[cfg(test)]
mod envelope_lemma_fuzz;
#[cfg(any(test, feature = "test-support"))]
mod test_support_channel_moves;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support_focal_oracle;

/// The rows' door to the channel-taking checks: a harmonic image's two
/// channels, or a panic naming the row that handed something else.
#[cfg(test)]
#[allow(clippy::panic)]
fn channels_of<T: Real>(image: &Pcurve<T>) -> (Channel<T>, Channel<T>) {
    match *image {
        Pcurve::Harmonic { u, v } => (u, v),
        _ => panic!("the row hands a harmonic image"),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod across_seam_rows;
mod allowance;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod analytic_image_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod analytic_net_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod apex_end_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod bisected_reads_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod by_turn_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod carrier_image_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod circle_lane_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod closed_image_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
pub(crate) mod closed_seam_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cone_at_a_circle_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cone_line_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cut_column_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cylinder_line_rows;
#[cfg(any(test, feature = "test-support"))]
pub(crate) mod dependent_mutants;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod ellipse_lane_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod harmonic_sup_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod image_record_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod iso_arc_weight_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod iso_arc_weight_search;
#[cfg(test)]
#[allow(clippy::expect_used)]
mod kept_proof_rows;
mod lifted;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod limb_bound_rows;
mod line_incidence;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod line_incidence_rows;
#[cfg(test)]
pub(crate) mod mutants;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod placement_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod pole_end_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod radial_pair_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod radial_reader_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rate_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod respanned_image_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod ruling_reading_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod speed_net_rows;
#[cfg(test)]
#[allow(
    warnings,
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
mod speed_net_search;
pub use allowance::FitAllowance;
pub use lifted::LiftedImage;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod speed_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod fitted_arm_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod plane_net_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod run_back_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod spline_door_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod stated_image_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod stretched_net_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod trim_error_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};
    use geom_core::Tol;

    use super::*;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A pcurve escalation renders at the door it is read at**
    /// ([`PcurveCertifyError::render`]): its defect ending names the
    /// kernel at a build, the kernel or the file at rest, and the file at
    /// the import door; its `Display` names none. Red if a door's render
    /// reads a build.
    #[test]
    fn a_pcurve_escalation_renders_at_its_door() {
        use geom_core::{FileCoincidence, KERNEL_DEFECT_ENDING, KERNEL_LIMIT_RECOURSE, MarginDiag};

        let error = PcurveCertifyError::Escalated {
            check: PcurveCheck::ChartWinding,
            sample: 0,
            cause: Indeterminate {
                margin: MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
                terminal_sliver: false,
            },
        };
        assert!(
            error
                .render(crate::recourse::Reading::Build)
                .ends_with(KERNEL_DEFECT_ENDING),
            "{error_at}",
            error_at = error.render(crate::recourse::Reading::Build)
        );
        for (at, want) in [
            (ReadAt::Run(Reading::Build), KERNEL_DEFECT_ENDING),
            // Read at rest and not decided, it is reported as undecided
            // (ONEHOME fork 259): at a point, the last resort.
            (ReadAt::Run(Reading::AtRest), KERNEL_LIMIT_RECOURSE),
            // The import door reads as rest does.
            (
                ReadAt::File(FileCoincidence::new(1e-6)),
                KERNEL_LIMIT_RECOURSE,
            ),
        ] {
            let text = error.render(at);
            assert!(text.ends_with(want), "{at:?}: {text}");
        }
    }

    /// **Each pcurve check's sized decision names its refused side**
    /// (D4 ¶1 (iv)): the image's span and its period gates are each a
    /// stored contradiction, and past ε_in at the import door a reading
    /// in band wholly on it names the file. The table and the roster are
    /// exhaustive matches, so a check or envelope term added without a
    /// row does not compile; red if a side is flipped or the door names
    /// the kernel.
    #[test]
    fn each_pcurve_check_names_its_refused_side() {
        use crate::recourse::RefusedSide;
        use geom_core::{DAMAGED_FILE_ENDING, FileCoincidence, MarginDiag};

        let stored = Some(RefusedSide::StoredContradiction);
        let want = |check: PcurveCheck| match check {
            PcurveCheck::ParamSpan | PcurveCheck::AzimuthPeriod | PcurveCheck::TubePeriod => stored,
            PcurveCheck::MapResidual
            | PcurveCheck::Envelope
            | PcurveCheck::EnvelopeTerm(_)
            | PcurveCheck::ChartWinding
            | PcurveCheck::ChartClass
            | PcurveCheck::GeneralLane
            | PcurveCheck::ImageIdentity
            | PcurveCheck::ChartIncidence
            | PcurveCheck::Sector => None,
        };
        let in_band = Indeterminate {
            margin: MarginDiag::value(-2e-6),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let past = RefusedArm::Undecided(&in_band);
        let file = FileCoincidence::new(1e-6);
        // One list spells both the roster iterated and an exhaustive
        // match over it.
        macro_rules! every_check {
            ($($check:ident),+; $($term:ident),+) => {{
                let _ = |check: PcurveCheck| match check {
                    $(PcurveCheck::$check)|+ | PcurveCheck::EnvelopeTerm(_) => (),
                };
                let _ = |term: EnvelopeTerm| match term {
                    $(EnvelopeTerm::$term)|+ => (),
                };
                [$(PcurveCheck::$check),+]
                    .into_iter()
                    .chain([$(EnvelopeTerm::$term),+].map(PcurveCheck::EnvelopeTerm))
            }};
        }
        let checks = every_check!(
            ParamSpan, MapResidual, Envelope, ChartWinding, ChartClass, GeneralLane,
            ImageIdentity, AzimuthPeriod, TubePeriod, ChartIncidence, Sector;
            Centre, Radius, Line, Drift, FidelityU, FidelityV, Incidence, Fidelity
        );
        for check in checks {
            let side = match check.routing() {
                Routing::Sized(decision) => {
                    assert_eq!(
                        decision.recourse(past, file),
                        DAMAGED_FILE_ENDING,
                        "{check:?} past ε_in at the import door"
                    );
                    Some(decision.side)
                }
                Routing::Unsized(_) | Routing::NotYet | Routing::Incidence => None,
            };
            assert_eq!(side, want(check), "{check:?}");
        }
    }

    /// **A sphere parallel's twin read is one sign, and undecided it
    /// escalates typed.** A parallel of radius 0.5 on a sphere, its
    /// stored azimuth moved `Δ` off the placed image's, at `f64` and at
    /// `Interval`:
    /// - `Δ = π/2 + 3·zero/r`: the levered cosine sits in the band, so the
    ///   twin read escalates at the azimuth's term, naming
    ///   `EnvelopeRead::FidelityTwin`, rather than guess a name;
    /// - `Δ = π/2`: decided `Zero` on the half-way mark, read as `P_d`
    ///   (D9), and the quarter turn refuses as the azimuth's term;
    /// - `Δ = π`: the twin's azimuth, `v` left as it is, so the row is the
    ///   twin's quarter of a latitude off and refuses at the latitude's
    ///   term.
    #[test]
    fn a_sphere_parallels_twin_read_escalates_typed_in_band() {
        use geom_core::Interval;
        let (r, lat) = (0.5, 0.4_f64);
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let parallel = Curve3::circle(
            Point3::new(0.0, 0.0, r * lat.sin()),
            Vec3::unit_z(),
            geom_core::Size::fixture(r * lat.cos()),
            Vec3::unit_x(),
        );
        let span = (0.2, 2.9);
        let f = <Interval as Real>::from_f64;
        let at = |du: f64| {
            let row = chart_pcurve_over(&parallel, span.0, span.1, &sphere, band()).unwrap();
            let a = PcurveCache::certify(
                row.translate(du, 0.0).expect("a closed form takes the map"),
                span.0,
                span.1,
                &parallel,
                &sphere,
                band(),
            )
            .map(|_| ());
            let (ci, si) = (
                parallel.fixture_at(geom_core::lift::Stated(f)),
                sphere.fixture_at(geom_core::lift::Stated(&f)),
            );
            let row = chart_pcurve_over(&ci, f(span.0), f(span.1), &si, band()).unwrap();
            let b = PcurveCache::certify(
                row.translate(f(du), f(0.0))
                    .expect("a closed form takes the map"),
                f(span.0),
                f(span.1),
                &ci,
                &si,
                band(),
            )
            .map(|_| ());
            [a, b]
        };
        let azimuth = PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityU);
        let map_residual = |got: &Result<(), PcurveCertifyError>| {
            matches!(
                got,
                Err(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::MapResidual,
                    ..
                })
            )
        };
        // At `f64` the schedule (check 3) samples the quarter turn first.
        let [f64_row, interval] = at(FRAC_PI_2 + 3.0 * band().zero() / r);
        assert!(map_residual(&f64_row), "in band, f64: {f64_row:?}");
        assert!(
            matches!(
                interval,
                Err(PcurveCertifyError::Escalated { check, ref cause, .. })
                    if check == azimuth && cause.predicate == EnvelopeRead::FidelityTwin.erased()
            ),
            "in band, Interval: {interval:?}"
        );
        let [f64_row, interval] = at(FRAC_PI_2);
        assert!(map_residual(&f64_row), "on the mark, f64: {f64_row:?}");
        assert!(
            matches!(interval, Err(PcurveCertifyError::ResidualExceeded { check, .. }) if check == azimuth),
            "on the mark, Interval: {interval:?}"
        );
        let [f64_row, interval] = at(PI);
        assert!(
            map_residual(&f64_row),
            "the twin's azimuth, f64: {f64_row:?}"
        );
        assert!(
            matches!(
                interval,
                Err(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityV),
                    ..
                })
            ),
            "the twin's azimuth, Interval: {interval:?}"
        );
    }

    /// `(p0, pa, pb, pl, t0, t1)` — harmonic images over spans that
    /// cover every shape the span box has an argument for: a rim edge
    /// starting at `t = 0`, one not starting there, a negative-direction
    /// span, spans past π and past a whole turn (the ball arm), a short
    /// span (the chord arm), and a negative-`t` mixed image.
    type HarmonicRow = ([f64; 2], [f64; 2], [f64; 2], [f64; 2], f64, f64);
    #[rustfmt::skip]
    const SPAN_BOX_ROWS: [HarmonicRow; 9] = [
        ([0.0, 0.3], [0.0; 2], [0.0; 2], [1.0, 0.0], 0.0, 0.383_972_435_438_752_5),
        ([0.0, 0.3], [0.0; 2], [0.0; 2], [1.0, 0.0], 2.0, 2.5),
        ([0.0, 0.3], [0.0; 2], [0.0; 2], [-1.0, 0.0], 2.5, 2.0),
        ([0.1, 0.2], [0.0, 0.5], [0.0, -0.3], [1.0, 0.0], 0.3, 0.3 + TAU),
        ([1.0, -2.0], [2.0, 0.5], [-0.7, 1.5], [0.0; 2], -1.0, 3.0),
        ([0.4, 0.0], [0.2, -0.1], [0.05, 0.3], [-0.5, 2.0], -3.0, -2.2),
        ([0.0; 2], [1.0, 0.0], [0.0, 1.0], [0.0; 2], 0.0, 3.0 * TAU),
        ([0.0; 2], [1.0, 0.0], [0.0, 1.0], [0.0; 2], 5.0, -1.0),
        ([0.5, 0.5], [0.3, -0.2], [0.1, 0.4], [0.7, 0.0], 1.0, 1.001),
    ];

    fn harmonic_row<T: Real>(row: &HarmonicRow) -> (Pcurve<T>, T, T) {
        let (p0, pa, pb, pl, t0, t1) = *row;
        let f = T::from_f64;
        let v = |c: [f64; 2]| Vec2::new(f(c[0]), f(c[1]));
        (
            Pcurve::free_harmonic(Point2::new(f(p0[0]), f(p0[1])), v(pa), v(pb), v(pl)),
            f(t0),
            f(t1),
        )
    }

    /// The parameters a row is sampled at: both ends and 4000 even
    /// steps between them, in the span's own direction.
    fn span_samples(t0: f64, t1: f64) -> impl Iterator<Item = f64> {
        const N: u32 = 4000;
        (0..=N).map(move |i| {
            if i == N {
                t1
            } else {
                t0 + (t1 - t0) * f64::from(i) / f64::from(N)
            }
        })
    }

    /// **The span box ENCLOSES the image at `f64`**, densely sampled
    /// on every row, and is at most its own charge looser than the
    /// sampled range: each end lies within `min(M·h²/8 + s, 2M)` of the
    /// sampled extreme (`M = hypot(a, b)` per channel) — the chord
    /// arm's dip and the ball arm's full swing, plus, on a channel
    /// mixing a linear and a trigonometric part, the trigonometric
    /// part's endpoint swing `s = |T(t₁) − T(t₀)|` the sum of the two
    /// parts' boxes gives up. A linear channel has `M = 0`, so its box
    /// is exactly its endpoint hull.
    #[test]
    fn the_harmonic_span_box_encloses_its_image_and_is_no_looser_than_its_charge() {
        for row in &SPAN_BOX_ROWS {
            let (pcurve, t0, t1) = harmonic_row::<f64>(row);
            let b = pcurve.chart_box(t0, t1);
            let (mut u, mut v) = ((f64::MAX, f64::MIN), (f64::MAX, f64::MIN));
            for t in span_samples(t0, t1) {
                let p = pcurve.eval(t);
                u = (u.0.min(p.x), u.1.max(p.x));
                v = (v.0.min(p.y), v.1.max(p.y));
            }
            let h = (t1 - t0).abs();
            let (_, pa, pb, pl, ..) = *row;
            let charge = |a: [f64; 2], b: [f64; 2], i: usize| {
                let m = a[i].hypot(b[i]);
                let trig = |t: f64| a[i] * t.cos() + b[i] * t.sin();
                let swing = if pl[i] == 0.0 {
                    0.0
                } else {
                    (trig(t1) - trig(t0)).abs()
                };
                (m * h * h / 8.0 + swing).min(2.0 * m)
            };
            let rounding = 1e-12;
            for (lo, hi, sampled, charge, what) in [
                (b.u_min, b.u_max, u, charge(pa, pb, 0), "u"),
                (b.v_min, b.v_max, v, charge(pa, pb, 1), "v"),
            ] {
                assert!(
                    lo <= sampled.0 + rounding && hi >= sampled.1 - rounding,
                    "row {row:?}: the {what} box [{lo}, {hi}] misses the sampled image {sampled:?}"
                );
                assert!(
                    sampled.0 - lo <= charge + rounding && hi - sampled.1 <= charge + rounding,
                    "row {row:?}: the {what} box [{lo}, {hi}] is looser than its charge {charge} \
                     over the sampled image {sampled:?}"
                );
            }
        }
    }

    /// **The span box ENCLOSES the image at `Interval`**: on every row
    /// no sample's image enclosure lies certainly outside the box. The
    /// true point is in both, so a box end's bracket past the far end
    /// of the image's is a miss; the near ends may cross by rounding.
    #[test]
    fn the_harmonic_span_box_encloses_its_image_at_interval() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        for row in &SPAN_BOX_ROWS {
            let (pcurve, t0, t1) = harmonic_row::<Interval>(row);
            let b = pcurve.chart_box(t0, t1);
            for t in span_samples(row.4, row.5) {
                let p = pcurve.eval(Interval::from_f64(t));
                for (lo, hi, at, what) in
                    [(b.u_min, b.u_max, p.x, "u"), (b.v_min, b.v_max, p.y, "v")]
                {
                    assert!(
                        lo.lo() <= at.hi() && hi.hi() >= at.lo(),
                        "row {row:?}, t = {t}: the {what} box [{}, {}] misses the image's \
                         enclosure [{}, {}]",
                        lo.lo(),
                        hi.hi(),
                        at.lo(),
                        at.hi()
                    );
                }
            }
        }
    }

    /// The chart-side winding gate ends in the edge certifier's winding
    /// lever on both arms: a definite excess in the lever alone at a build
    /// and as `CertifyError::WindingExceeded` does at rest, where both are
    /// a contradiction of what is stored, and an in-band headroom as
    /// `CertCheck::ParamWinding`'s undecided arm does (D4 ¶1 (iv)). Its
    /// side is a stored contradiction, not unminted: a spline image can
    /// sweep past a period from input no door refuses.
    #[test]
    fn the_azimuth_gate_ends_in_the_edge_winding_lever() {
        use crate::CertCheck;
        use crate::certify::CertifyError;
        use crate::recourse::DoorCheck;
        let cause = Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: ProjectedRead::AzimuthPeriod.erased(),
            terminal_sliver: false,
        };
        assert_eq!(
            PcurveCertifyError::AzimuthPeriodExceeded.ending(Reading::Build),
            format!("Recourse: {}", SpanDecision::Winding.lever()),
            "definite, at a build"
        );
        assert_eq!(
            Some(PcurveCertifyError::AzimuthPeriodExceeded.ending(Reading::AtRest)),
            CertifyError::WindingExceeded.ending(Reading::AtRest),
            "definite, at rest"
        );
        for reading in [Reading::Build, Reading::AtRest] {
            let escalated = PcurveCertifyError::Escalated {
                check: PcurveCheck::AzimuthPeriod,
                sample: 0,
                cause,
            };
            assert_eq!(
                escalated.ending(reading),
                CertCheck::ParamWinding.recourse(RefusedArm::Undecided(&cause), reading),
                "in band, {reading:?}"
            );
        }
    }

    /// **Both escalation arms tell a gate's rejected sign.** Each renders
    /// its cause's payload before its decision's ending, and the payload
    /// carries the word of a reading a verdict was reached on: a gate's
    /// rejection past the band reads "a decided sign this decision cannot
    /// use" there, whatever ending follows.
    #[test]
    fn both_escalation_arms_tell_a_gates_rejected_sign() {
        use crate::ssi::{SsiDecision, TraceDecision};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cause = geom_core::k_stats::gate_rejection(
            geom_core::test_support::StandIn::Reading,
            geom_core::Decided {
                sign: geom_core::Sign::Negative,
                margin: geom_core::MarginDiag::value(-5e-8),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
            band,
            geom_core::SizedPass::Positive,
        )
        .erased();
        let told = "margin -5e-8 lies past the ambiguity band (1e-9, 1e-8) — a decided sign this \
                    decision cannot use. ";
        let escalated = PcurveCertifyError::Incidence(crate::IncidenceRefusal::undecided(0, cause))
            .render(crate::recourse::Reading::Build);
        assert!(
            escalated.contains(&format!("escalated: {told}Recourse:")),
            "`Escalated`: {escalated}"
        );
        let fitted = PcurveCertifyError::FittedEscalated {
            decision: SsiDecision::Trace(TraceDecision::ClosureReturn),
            cause,
        }
        .render(crate::recourse::Reading::Build);
        assert!(
            fitted.contains(&format!(" is undecided: {told}")),
            "`FittedEscalated`: {fitted}"
        );
    }

    /// A unit-frame cylinder of radius `r` about `+z`, seam at `+x`.
    fn cylinder(r: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        }
    }

    /// The tilted plane×cylinder section ellipse of `cylinder(r)` cut
    /// at height `h` by a plane tilted `tilt` off the axis (the corpus
    /// shape (i) configuration, built by hand here).
    fn tilted_section(r: f64, h: f64, tilt: f64) -> Curve3<f64> {
        // The section plane's normal is (sin tilt, 0, cos tilt); the
        // ellipse's minor axis is +y (in the cross-section plane), its
        // major axis is the tilt direction (cos tilt, 0, -sin tilt)
        // ... with semi-axis r/cos(tilt).
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, h),
                Vec3::new(tilt.sin(), 0.0, tilt.cos()),
                Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
            ),
            geom_core::Size::fixture(r / tilt.cos()),
            geom_core::Size::fixture(r),
        ))
    }

    /// The chart image of a tilted section on its cylinder chart is the
    /// exact sinusoid graph `(t, h + r·tan(tilt)·cos t)` — derived, not
    /// fitted, and certified in metres through the map.
    #[test]
    fn tilted_section_on_cylinder_is_the_exact_sinusoid_graph() {
        let (r, h, tilt) = (0.5, 0.5, 0.3);
        let cyl = cylinder(r);
        let carrier = tilted_section(r, h, tilt);
        let p = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let Some((p0, pa, pb, pl)) = p.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert!(p0.x.abs() < 1e-15, "azimuth anchored at the major axis");
        assert!((p0.y - h).abs() < 1e-15);
        assert!((pl.x - 1.0).abs() < 1e-15, "one azimuth turn per period");
        assert!(pl.y.abs() < 1e-15);
        // v(t) = h − (major·sin tilt)·cos t = h − r·tan(tilt)·cos t
        // (the ellipse's major direction tilts DOWN the axis by
        // construction, so the graph's amplitude is signed).
        assert!((pa.y + r * tilt.tan()).abs() < 1e-15);
        assert!(pb.y.abs() < 1e-15);
        assert!(pa.x.abs() < 1e-15 && pb.x.abs() < 1e-15);
        // And it certifies over the half-arc the corpus cuts.
        let cache = PcurveCache::certify(p, 0.0, PI, &carrier, &cyl, band()).unwrap();
        assert!(cache.certificate().max_residual < 1e-14);
        assert!(cache.certificate().envelope < 1e-14);
    }

    /// A rim circle on its cylinder chart is the `v = const` line —
    /// closed form, kept exact (spec §4).
    #[test]
    fn rim_circle_on_cylinder_is_the_v_const_line() {
        let (r, h) = (0.5, 1.0);
        let cyl = cylinder(r);
        let carrier = Curve3::circle(
            Point3::new(0.0, 0.0, h),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let p = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let Some((p0, pa, pb, pl)) = p.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert!(p0.x.abs() < 1e-15 && (p0.y - h).abs() < 1e-15);
        assert!(pa.y.abs() < 1e-15 && pb.y.abs() < 1e-15 && pl.y.abs() < 1e-15);
        assert!((pl.x - 1.0).abs() < 1e-15);
        let cache = PcurveCache::certify(p, 0.0, FRAC_PI_2, &carrier, &cyl, band()).unwrap();
        assert!(cache.certificate().envelope < 1e-15);
    }

    /// A rim traversed the other way (the split lane's axis-flipped
    /// frame) is the `β = −1` winding — named, not approximated.
    #[test]
    fn reversed_rim_takes_the_negative_winding() {
        let (r, h) = (0.5, 1.0);
        let cyl = cylinder(r);
        let carrier = Curve3::circle(
            Point3::new(0.0, 0.0, h),
            -Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let p = chart_pcurve_over(&carrier, 0.0, FRAC_PI_2, &cyl, band()).unwrap();
        let Some((_, _, _, pl)) = p.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert!((pl.x + 1.0).abs() < 1e-15);
        PcurveCache::certify(p, 0.0, FRAC_PI_2, &carrier, &cyl, band()).unwrap();
    }

    /// A meridian (seam) line on a cylinder chart is the `u = const`
    /// line: the azimuth channel is a single stored `α`, so there is no
    /// branch to choose per sample — the wrong unwrap is
    /// unrepresentable (module docs).
    #[test]
    fn meridian_line_on_cylinder_is_the_u_const_line() {
        let r = 0.5;
        let cyl = cylinder(r);
        let carrier = Curve3::line(Point3::new(r, 0.0, 0.0), geom_core::UnitVec3::exact_z());
        let p = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let Some((p0, pa, pb, pl)) = p.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert!(p0.x.abs() < 1e-15 && p0.y.abs() < 1e-15);
        assert!(pa.x.abs() < 1e-15 && pb.x.abs() < 1e-15 && pl.x.abs() < 1e-15);
        assert!((pl.y - 1.0).abs() < 1e-15);
        PcurveCache::certify(p, 0.0, 1.0, &carrier, &cyl, band()).unwrap();
    }

    /// The SAME seam edge, on the SAME surface, carries two DIFFERENT
    /// chart curves — the `u = 0` and `u = 2π` branches. This is the
    /// under-keying counterexample in miniature (the body-level row
    /// lives in `topo`): a per-edge-per-face key cannot hold both. Only
    /// the placed one is a row (C4: a row is its placed image); the other
    /// is its lifted copy, the row with a deck element, and certification
    /// refuses it as a row, the whole period read as its offset.
    #[test]
    fn a_seam_edge_carries_two_different_branches_of_one_surface() {
        let r = 0.5;
        let cyl = cylinder(r);
        let carrier = Curve3::line(Point3::new(r, 0.0, 0.0), geom_core::UnitVec3::exact_z());
        let base = chart_pcurve(&carrier, &cyl, band()).unwrap();
        // chart-branch: mover — a certification row moving an image a period, to show the
        // certificate follows
        let wrapped = base
            .shift_branch(1, Period::new(TAU))
            .expect("a closed form takes the map");
        let wrapped_for_shift = wrapped.clone();
        let Some((a, _, _, _)) = base.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        let Some((b, _, _, _)) = wrapped.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert!((b.x - a.x - TAU).abs() < 1e-15, "different chart curves");
        // The placed branch certifies; the lifted copy does not, as a
        // row: which lift a half-edge's loop walks is its joints' deck
        // elements (`topo::pcurves`), never a second row.
        PcurveCache::certify(base, 0.0, 1.0, &carrier, &cyl, band()).unwrap();
        let lifted = PcurveCache::certify(wrapped_for_shift, 0.0, 1.0, &carrier, &cyl, band());
        assert!(
            matches!(
                lifted,
                Err(PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityU),
                    ..
                })
            ),
            "a whole-period shift is no row: {lifted:?}"
        );
    }

    /// A conic in a plane chart maps coefficient by coefficient (the
    /// chart map is affine) and certifies to rounding.
    #[test]
    fn conic_in_a_plane_chart_is_exact() {
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()),
        };
        let carrier = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.1, -0.2, 0.5), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(0.7),
            geom_core::Size::fixture(0.3),
        ));
        let p = chart_pcurve(&carrier, &plane, band()).unwrap();
        let cache = PcurveCache::certify(p, 0.2, 2.0, &carrier, &plane, band()).unwrap();
        assert!(cache.certificate().max_residual < 1e-15);
        assert!(cache.certificate().envelope < 1e-15);
    }

    /// `p`'s harmonic channels with `du` added to the first's constant
    /// and `dv` to the second's four coefficients `(c, a, b, l)`: a
    /// corruption a row makes of a derived image. An angle channel takes
    /// a constant only; its slope is its windings, which no corruption
    /// of a number reaches.
    fn bumped(p: &Pcurve<f64>, du: f64, dv: [f64; 4]) -> Pcurve<f64> {
        let Pcurve::Harmonic { u, v } = *p else {
            panic!("a harmonic image")
        };
        let bump = |c: Channel<f64>, d: [f64; 4]| match c {
            Channel::Angle { phase, winding } => {
                assert_eq!(
                    d[1..],
                    [0.0; 3],
                    "an angle takes no trigonometric or linear part"
                );
                Channel::Angle {
                    phase: phase + d[0],
                    winding,
                }
            }
            Channel::Free { c, a, b, l } => Channel::Free {
                c: c + d[0],
                a: a + d[1],
                b: b + d[2],
                l: l + d[3],
            },
            Channel::Along(f) => {
                assert_eq!(d[1..], [0.0; 3], "a conic's height takes a constant only");
                Channel::Along(f.shifted(d[0]))
            }
        };
        Pcurve::Harmonic {
            u: bump(u, [du, 0.0, 0.0, 0.0]),
            v: bump(v, dv),
        }
    }

    /// A perturbed stored pcurve FAILS certification. Every coefficient
    /// of the certified family is visible to the nine-sample schedule
    /// (four coefficients, nine samples), and the closed-form envelope
    /// bounds the whole span — so there is no "between the samples"
    /// hiding place to construct (module docs).
    #[test]
    fn a_corrupted_pcurve_fails_typed() {
        let (r, h, tilt) = (0.5, 0.5, 0.3);
        let cyl = cylinder(r);
        let carrier = tilted_section(r, h, tilt);
        let good = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let nudge = 1e-3;
        let corruptions = [
            bumped(&good, nudge, [0.0; 4]),
            bumped(&good, 0.0, [nudge, 0.0, 0.0, 0.0]),
            bumped(&good, 0.0, [0.0, nudge, 0.0, 0.0]),
            bumped(&good, 0.0, [0.0, 0.0, nudge, 0.0]),
        ];
        for (i, bad) in corruptions.into_iter().enumerate() {
            let out = PcurveCache::certify(bad, 0.0, PI, &carrier, &cyl, band());
            assert!(
                matches!(out, Err(PcurveCertifyError::ResidualExceeded { .. })),
                "corruption {i} certified: {out:?}"
            );
        }
    }

    /// **Windings are structure, compared exactly** (C4; `[ev]` PR 5113's
    /// first decision). On a rim (derived winding 1) and a seam line
    /// (derived 0) of a cylinder, the row whose azimuth stores the derived
    /// count certifies, at `f64` and at `Interval`; every count one off it
    /// refuses at both lanes. At `Interval` check 3's schedule is not run,
    /// so the refusal is the compare's own: `WindingMismatch`, naming
    /// both counts, reached in check 4's fidelity term. At `f64` check
    /// 3's cross-check reads the one-off image first, and refuses it as
    /// its residual (`ResidualExceeded` at `MapResidual`). A count no
    /// closed-form table holds (the rim's 2) refuses at check 1 as
    /// `ChartWindingUnsupported`, at both lanes.
    #[test]
    fn a_rows_windings_are_compared_exactly() {
        use geom_core::Interval;
        let f = Interval::from_f64;
        let rim = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(0.5),
            Vec3::unit_x(),
        );
        let seam = Curve3::line(Point3::new(0.5, 0.0, 0.0), geom_core::UnitVec3::exact_z());
        for (name, carrier, derived) in [("rim", rim, 1), ("seam", seam, 0)] {
            let Pcurve::Harmonic {
                u: Channel::Angle { phase, winding },
                v,
            } = chart_pcurve(&carrier, &cylinder(0.5), band()).unwrap()
            else {
                panic!("{name}: a cylinder row's azimuth is an angle")
            };
            assert_eq!(winding, derived, "{name}: the derived count");
            let at = |w: i32| Pcurve::Harmonic {
                u: Channel::Angle { phase, winding: w },
                v,
            };
            let lift_channel = |c: Channel<f64>| match c {
                Channel::Angle { phase, winding } => Channel::Angle {
                    phase: f(phase),
                    winding,
                },
                Channel::Free { c, a, b, l } => Channel::Free {
                    c: f(c),
                    a: f(a),
                    b: f(b),
                    l: f(l),
                },
                Channel::Along(g) => Channel::Along(g.fixture_at(&geom_core::lift::Embed)),
            };
            let lift = |p: Pcurve<f64>| {
                let (u, v) = channels_of(&p);
                Pcurve::Harmonic {
                    u: lift_channel(u),
                    v: lift_channel(v),
                }
            };
            let (cyl, carrier_iv) = (
                cylinder(0.5).fixture_at(geom_core::lift::Stated(&f)),
                carrier.fixture_at(geom_core::lift::Stated(f)),
            );
            for stored in [derived - 1, derived, derived + 1] {
                let at_f64 =
                    PcurveCache::certify(at(stored), 0.0, PI, &carrier, &cylinder(0.5), band());
                let at_iv = PcurveCache::certify(
                    lift(at(stored)),
                    f(0.0),
                    f(PI),
                    &carrier_iv,
                    &cyl,
                    band(),
                );
                if stored == derived {
                    assert!(
                        at_f64.is_ok() && at_iv.is_ok(),
                        "{name}: the derived count certifies: {at_f64:?} / {at_iv:?}"
                    );
                    continue;
                }
                // A count no closed-form table holds refuses at check 1, at
                // both lanes, before anything is read.
                if stored.abs() > 1 {
                    assert!(
                        matches!(at_f64, Err(PcurveCertifyError::ChartWindingUnsupported))
                            && matches!(at_iv, Err(PcurveCertifyError::ChartWindingUnsupported)),
                        "{name}, stored {stored}: check 1 refuses: {at_f64:?} / {at_iv:?}"
                    );
                    continue;
                }
                assert!(
                    matches!(
                        at_f64,
                        Err(PcurveCertifyError::ResidualExceeded {
                            check: PcurveCheck::MapResidual,
                            ..
                        })
                    ),
                    "{name}, stored {stored}: f64 refuses at check 3: {at_f64:?}"
                );
                assert!(
                    matches!(
                        at_iv,
                        Err(PcurveCertifyError::WindingMismatch {
                            stored: [Some(s), None],
                            derived: [Some(d), None],
                        }) if s == stored && d == derived
                    ),
                    "{name}, stored {stored}: Interval refuses at the compare: {at_iv:?}"
                );
            }
        }
    }

    /// **A row's channels are its chart's.** The same rim's image with
    /// its azimuth stored as a free channel, and a plane's circle with
    /// its first coordinate stored as an angle, each refuse as the
    /// channels' mismatch at check 1, before any number is read.
    #[test]
    fn a_rows_channels_are_its_charts() {
        let cyl = cylinder(0.5);
        let rim = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(0.5),
            Vec3::unit_x(),
        );
        let Some((p0, pa, pb, pl)) = chart_pcurve(&rim, &cyl, band()).unwrap().harmonic_form()
        else {
            panic!("a rim images harmonic")
        };
        let out = PcurveCache::certify(
            Pcurve::free_harmonic(p0, pa, pb, pl),
            0.0,
            PI,
            &rim,
            &cyl,
            band(),
        );
        assert!(
            matches!(
                out,
                Err(PcurveCertifyError::ChannelKindMismatch {
                    chart: geom::SurfaceKind::Cylinder
                })
            ),
            "{out:?}"
        );
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let Pcurve::Harmonic { u, v } = chart_pcurve(&rim, &plane, band()).unwrap() else {
            panic!("a circle in a plane images harmonic")
        };
        let [c, ..] = u.coefficients();
        let angled = Pcurve::Harmonic {
            u: Channel::fixed_angle(c),
            v,
        };
        let out = PcurveCache::certify(angled, 0.0, PI, &rim, &plane, band());
        assert!(
            matches!(
                out,
                Err(PcurveCertifyError::ChannelKindMismatch {
                    chart: geom::SurfaceKind::Plane
                })
            ),
            "{out:?}"
        );
    }

    /// The envelope is a genuine sup bound over the whole span, not a
    /// sampled max: it dominates a dense resampling of the residual.
    #[test]
    fn the_envelope_dominates_a_dense_resampling() {
        let (r, h, tilt) = (0.5, 0.5, 0.3);
        let cyl = cylinder(r);
        let carrier = tilted_section(r, h, tilt);
        let good = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let Some((_, pa, _, _)) = good.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        // A deliberately imperfect pcurve, so the envelope is not a
        // degenerate zero.
        let bad = bumped(&good, 0.0, [0.0, pa.y * 0.01, 0.0, 0.0]);
        let Some(image) = chart_image_harmonic(&bad, &cyl) else {
            panic!("lane")
        };
        let cform = carrier_harmonic(&carrier).unwrap();
        let envelope = (image.c - cform.c).norm()
            + (image.a - cform.a).norm()
            + (image.b - cform.b).norm()
            + (image.l - cform.l).norm() * PI;
        for k in 0..=2048 {
            let t = PI * (f64::from(k) / 2048.0);
            let q = bad.eval(t);
            let d = cyl.eval(q.x, q.y).distance(carrier.eval(t));
            assert!(d <= envelope, "sample {d:e} exceeds envelope {envelope:e}");
        }
    }

    /// The dense-resampling sup of a pcurve against its carrier — an
    /// independent oracle for the envelope rows (no closed form on
    /// either side of the comparison).
    fn true_sup(p: &Pcurve<f64>, s: &Surface<f64>, c: &Curve3<f64>, t0: f64, t1: f64) -> f64 {
        let mut sup: f64 = 0.0;
        for k in 0..=8192 {
            let t = t0 + (t1 - t0) * (f64::from(k) / 8192.0);
            let q = p.eval(t);
            sup = sup.max(s.eval(q.x, q.y).distance(c.eval(t)));
        }
        sup
    }

    /// A minted image's angle channel has no trigonometric part and
    /// its windings' rate, and its envelope pays nothing for them.
    #[test]
    fn a_minted_shape_cache_pays_no_snap_slack() {
        let (r, h, tilt) = (0.5, 0.5, 0.3);
        let cyl = cylinder(r);
        let carrier = tilted_section(r, h, tilt);
        let p = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let Some((_, pa, pb, pl)) = p.harmonic_form() else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert_eq!((pa.x, pb.x), (0.0, 0.0));
        assert_eq!(pl.x, 1.0);
        let cache = PcurveCache::certify(p, 0.0, PI, &carrier, &cyl, band()).unwrap();
        assert!(cache.certificate().envelope < 1e-14);
    }

    /// The review probe's second attack, kept: tuned near-cancelling
    /// harmonic + linear corruptions cannot hide under the envelope
    /// (the residual lives in `span{1, cos, sin, t}`, and the envelope
    /// reads its constant and linear parts at their size and its
    /// `cos`/`sin` pair at its exact sup, so the oracle's termwise sum
    /// here is over it), and certification refuses them.
    #[test]
    fn cancellation_cannot_beat_the_envelope() {
        let (r, h, tilt) = (0.5, 0.5, 0.3);
        let cyl = cylinder(r);
        let carrier = tilted_section(r, h, tilt);
        let good = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let d = 1e-4;
        let combos = [
            (d, -d, 0.0, 0.0),
            (d, -d, 2.0 * d / PI, -d),
            (-d, d, -2.0 * d / PI, d),
            (d, d, -2.0 * d / PI, 0.0),
        ];
        for (ca, cb, cl, c0) in combos {
            let bad = bumped(&good, 0.0, [c0, ca, cb, cl]);
            let env = c0.abs() + ca.abs() + cb.abs() + cl.abs() * PI;
            let sup = true_sup(&bad, &cyl, &carrier, 0.0, PI);
            assert!(
                sup <= env * (1.0 + 1e-12),
                "sup {sup:e} beats envelope {env:e} for ({ca},{cb},{cl},{c0})"
            );
            assert!(
                PcurveCache::certify(bad, 0.0, PI, &carrier, &cyl, band()).is_err(),
                "an off-by-1e-4 pcurve certified"
            );
        }
    }

    /// The term [`EnvelopeTerms::first_over`] names for an image moved by
    /// `100·ε` in one respect — what a refused check 4 carries on a
    /// periodic chart.
    fn named_term(stored: &Pcurve<f64>, carrier: &Curve3<f64>, s: &Surface<f64>) -> EnvelopeTerm {
        let form = carrier_harmonic(carrier).unwrap();
        let terms = periodic_envelope(channels_of(stored), carrier, form, s, (0.0, PI), PI, band())
            .unwrap();
        terms
            .first_over(band())
            .unwrap_or_else(|| panic!("no term over the band alone: {:?}", terms.0))
    }

    /// **A refused envelope is a bound, read at rest as one.** A rim
    /// whose stored image drifts axially by `l·(t − t_mid)` over a short
    /// window far from `t = 0` misses by at most `|l|·w/2`, under the
    /// band, yet its fidelity term levers the drift by the window's
    /// reach from the origin, and reads past the band. That shows no
    /// miss, so the row is undecided, and ends at rest in the
    /// kernel-limit recourse. The rim's image moved up
    /// its axis by `100·ε`, whose sample residual is the miss itself,
    /// ends in the defect ending; the rim itself moved off the axis is
    /// read off its face before any meter.
    #[test]
    fn a_refused_envelope_reads_as_a_bound_at_rest() {
        use crate::recourse::{Reading, defect_ending};
        let r = 0.5;
        let cyl = cylinder(r);
        let rim = |center: Point3<f64>| {
            Curve3::circle(
                center,
                Vec3::unit_z(),
                geom_core::Size::fixture(r),
                Vec3::unit_x(),
            )
        };
        let carrier = rim(Point3::origin());
        // The drift's true miss is half the zero band; the term levers
        // it by about `2·t0/w` past that.
        let (t0, w) = (100.0, 0.1);
        let good = chart_pcurve_over(&carrier, t0, t0 + w, &cyl, band()).unwrap();
        let l = band().zero() / w;
        let mid = t0 + w / 2.0;
        let drifting = bumped(&good, 0.0, [-(l * mid), 0.0, 0.0, l]);
        assert!(
            l * w / 2.0 < band().zero(),
            "the drift's true miss is inside the zero band"
        );
        let loose = PcurveCache::certify(drifting, t0, t0 + w, &carrier, &cyl, band())
            .map(|_| ())
            .expect_err("the drift's fidelity term refuses");
        assert!(
            matches!(
                &loose,
                PcurveCertifyError::Escalated {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityV),
                    cause,
                    ..
                } if cause.edge_reach().above && !cause.terminal_sliver
            ),
            "undecided on the axial fidelity, past the band: {loose:?}"
        );
        assert_eq!(
            loose.ending(Reading::AtRest),
            geom_core::KERNEL_LIMIT_RECOURSE,
            "a loose envelope contradicts nothing stored"
        );
        assert!(
            loose
                .render(crate::recourse::Reading::Build)
                .contains("escalated"),
            "{loose_at}",
            loose_at = loose.render(crate::recourse::Reading::Build)
        );
        // The rim moved off the axis by 100·ε: the mint reads it off the
        // cylinder (D3), and so does the row stored for the rim,
        // certified against it: the read comes before any meter.
        let off = rim(Point3::new(100.0 * Tol::witness().eps(), 0.0, 0.0));
        assert!(matches!(
            chart_pcurve(&off, &cyl, band())
                .as_ref()
                .map_err(IncidenceRead::of),
            Err(Some(IncidenceRead::Off(_)))
        ));
        let image = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let read = PcurveCache::certify(image.clone(), 0.0, PI, &off, &cyl, band())
            .map(|_| ())
            .expect_err("a rim off the axis by 100·ε refuses");
        assert!(
            matches!(IncidenceRead::of(&read), Some(IncidenceRead::Off(Some(_)))),
            "the stored row's rim is read off its face: {read:?}"
        );
        // The rim on its face and its image moved up the axis by 100·ε:
        // the read passes it, and the samples meter the image's miss.
        let moved = bumped(&image, 0.0, [100.0 * Tol::witness().eps(), 0.0, 0.0, 0.0]);
        let miss = PcurveCache::certify(moved, 0.0, PI, &carrier, &cyl, band())
            .map(|_| ())
            .expect_err("an image moved by 100·ε refuses");
        assert!(
            matches!(
                miss,
                PcurveCertifyError::ResidualExceeded {
                    check: PcurveCheck::MapResidual,
                    ..
                }
            ),
            "its samples read the miss: {miss:?}"
        );
        assert_eq!(
            miss.ending(Reading::AtRest),
            defect_ending(Reading::AtRest),
            "a sample's residual is the miss"
        );
    }

    /// **A refused envelope names the fidelity that failed.** Each row
    /// moves the stored image off the one derived from the rim in exactly
    /// one respect, and the term the refusal carries is that respect's.
    /// (A carrier moved off the cylinder past the band is read off it by
    /// check 4's own re-derivation first; its terms in band are the
    /// envelope sweep's, `envelope_lemma_fuzz`.)
    #[test]
    fn a_refused_envelope_names_the_fidelity_that_failed() {
        let r = 0.5;
        let cyl = cylinder(r);
        let d = 100.0 * Tol::witness().eps();
        let carrier = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let good = chart_pcurve(&carrier, &cyl, band()).unwrap();
        for (stored, term) in [
            (bumped(&good, d, [0.0; 4]), EnvelopeTerm::FidelityU),
            (
                bumped(&good, 0.0, [d, 0.0, 0.0, 0.0]),
                EnvelopeTerm::FidelityV,
            ),
        ] {
            assert_eq!(named_term(&stored, &carrier, &cyl), term);
        }
    }

    /// **Check 4 refusing on its own carries its term.** The stored
    /// height is `0.6·ε` below the carrier's and rises `0.6·ε/π` per
    /// radian fast, so the two drifts cancel at the end of the span and
    /// no schedule sample sees more than `0.6·ε`; the envelope adds
    /// them, `1.2·ε`, and refuses naming the axial channel's fidelity.
    /// (The azimuth's slope is its windings, which no drift reaches.)
    #[test]
    fn an_envelope_over_the_band_between_samples_names_its_term() {
        let r = 0.5;
        let cyl = cylinder(r);
        let carrier = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let off = 0.6 * Tol::witness().eps();
        let stored = bumped(
            &chart_pcurve(&carrier, &cyl, band()).unwrap(),
            0.0,
            [-off, 0.0, 0.0, off / PI],
        );
        let out = PcurveCache::certify(stored, 0.0, PI, &carrier, &cyl, band());
        assert!(
            matches!(
                out,
                Err(PcurveCertifyError::Escalated {
                    check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityV),
                    ..
                })
            ),
            "{out:?}"
        );
    }

    /// A small circle in the plane tangent to the wall, which holds the
    /// axis, of radius `√(R·ε)/2`: it leaves the wall by its sagitta,
    /// `ε/8`, so the mint's incidence read admits it, and its radial
    /// part moves without winding (its orientation reads Zero), which is
    /// none of the cylinder's classes: the derivation hands it to the
    /// general lane, whose projected image certifies at both scalars.
    #[test]
    fn a_moving_carrier_with_no_winding_takes_the_general_lane() {
        let r = 0.5;
        let cyl = cylinder(r);
        let carrier = Curve3::circle(
            Point3::new(r, 0.0, 0.0),
            Vec3::unit_x(),
            geom_core::Size::fixture(0.5 * (r * band().zero()).sqrt()),
            Vec3::unit_y(),
        );
        let place = super::Placement::own(&carrier, &cyl);
        assert!(
            matches!(
                derive_class(&carrier, &cyl, place, band()),
                Err(Underived::General {
                    undecided: None,
                    ..
                })
            ),
            "the orientation reads Zero: no class"
        );
        super::circle_lane_rows::certifies_projected(
            "a circle tangent to the wall",
            &carrier,
            (0.0, PI),
            &cyl,
        );
    }

    /// The chart-derivation pins across the frontier's two flips
    /// (S9 lineage: `frontier_charts_refuse_typed` until M6-3): the
    /// sphere and cone closed-form classes DERIVE, and the surviving
    /// refusals are class-named carriers outside every honest route —
    /// never a silent fallback (C5).
    #[test]
    fn chart_closed_forms_derive_and_offlane_classes_refuse_typed() {
        // CONSTRUCTION arm, flipped from the sphere-chart refusal pin
        // (M5 S13; the S9 pattern): the equator on its own sphere
        // chart is the closed-form azimuth-linear image u = t, v = 0.
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let carrier = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let Some((p0, pa, pb, pl)) = chart_pcurve(&carrier, &sphere, band())
            .unwrap()
            .harmonic_form()
        else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert!(p0.x.abs() < 1e-15 && p0.y.abs() < 1e-15);
        assert!((pl.x - 1.0).abs() < 1e-15 && pl.y.abs() < 1e-15);
        assert!(pa.x.abs() < 1e-15 && pa.y.abs() < 1e-15);
        assert!(pb.x.abs() < 1e-15 && pb.y.abs() < 1e-15);
        // A tilted circle's azimuth is non-harmonic: its image is the
        // projected one, never a fit.
        let tilt = 0.6_f64;
        let tilted = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(tilt.sin(), 0.0, tilt.cos()),
            geom_core::Size::fixture(1.0),
            Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
        );
        let got = chart_pcurve(&tilted, &sphere, band());
        assert!(
            matches!(got, Ok(Pcurve::Projected(_))),
            "a tilted great circle lies on the sphere: {got:?}"
        );
        // The incidence test splits the two gates' failures: a
        // vertical SMALL circle (plane x = 0.6, radius 0.8) lies on
        // the unit sphere and fails only the centring gate; the same
        // tilted plane's circle at radius 0.5 lies off it.
        let vertical = Curve3::circle(
            Point3::new(0.6, 0.0, 0.0),
            Vec3::unit_x(),
            geom_core::Size::fixture(0.8),
            Vec3::unit_z(),
        );
        let got = chart_pcurve(&vertical, &sphere, band());
        assert!(
            matches!(got, Ok(Pcurve::Projected(_))),
            "a vertical small circle lies on the sphere: {got:?}"
        );
        for (what, off) in [
            (
                "tilted, wrong radius",
                Curve3::circle(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(tilt.sin(), 0.0, tilt.cos()),
                    geom_core::Size::fixture(0.5),
                    Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
                ),
            ),
            (
                "vertical, wrong radius",
                Curve3::circle(
                    Point3::new(0.6, 0.0, 0.0),
                    Vec3::unit_x(),
                    geom_core::Size::fixture(0.7),
                    Vec3::unit_z(),
                ),
            ),
        ] {
            let err = chart_pcurve(&off, &sphere, band()).unwrap_err();
            assert!(
                matches!(
                    err,
                    PcurveCertifyError::Incidence(r)
                        if r.why().is_some_and(|why| why.contains("the sphere's radius"))
                ),
                "{what}: the incidence test answers: {err:?}"
            );
        }
        // SECOND flip (M6-3, the S9 pattern again): the cone chart's
        // frontier refusal is retired — a genuine rim circle now
        // derives its closed form (azimuth `α + β·t`, slant constant
        // v₀ = h / cos α).
        let ha = 0.5_f64;
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(ha),
        ));
        let h = 2.0_f64;
        let rim = Curve3::circle(
            Point3::new(0.0, 0.0, h),
            Vec3::unit_z(),
            geom_core::Size::fixture(h * ha.tan()),
            Vec3::unit_x(),
        );
        let Some((p0, _, _, pl)) = chart_pcurve(&rim, &cone, band()).unwrap().harmonic_form()
        else {
            panic!("the closed-form lane stores harmonic images")
        };
        assert!(p0.x.abs() < 1e-15 && (p0.y - h / ha.cos()).abs() < 1e-12);
        assert!((pl.x - 1.0).abs() < 1e-15 && pl.y.abs() < 1e-15);
        // What stays refused on the cone chart, TYPED: an ellipse is
        // not a rim, and the incidence test says whether it is a
        // section (uncovered — `tests/chart_incidence.rs` builds one)
        // or off the cone, as this hand-placed one is.
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.2, 0.0, 2.0),
                Vec3::new(0.3_f64.sin(), 0.0, 0.3_f64.cos()),
                Vec3::new(0.3_f64.cos(), 0.0, -0.3_f64.sin()),
            ),
            geom_core::Size::fixture(1.2),
            geom_core::Size::fixture(1.0),
        ));
        let err = chart_pcurve(&ellipse, &cone, band()).unwrap_err();
        assert!(
            matches!(
                err,
                PcurveCertifyError::Incidence(r)
                    if r.kinds() == Some((geom::SurfaceKind::Cone, geom::CurveKind::Ellipse))
                        && r.why().is_some_and(|why| why.contains("not on the cone"))
            ),
            "{err:?}"
        );
    }

    /// **A line in the cone's apex plane over a sub-band span is not
    /// called off its face.** Over a fifth of the zero band of its length
    /// about the apex (`2e-10` at the default ε),
    /// the incidence test does not show the line off the cone, and the
    /// apex-plane reading lands its band-decided Zero: at this tolerance
    /// the line sits where the apex plane meets the cone only at the apex.
    /// The refusal carries that in-band margin ([`OffMargin::InBand`]), and
    /// its Display does not say the edge is off its face. At `f64` and at
    /// `Interval`, at every ε.
    #[test]
    fn an_apex_plane_line_on_a_sub_band_span_is_not_called_off_its_face() {
        fn read<T: Decide>(at: impl Fn(f64) -> T) -> PcurveCertifyError {
            let cone = Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(0.5),
            ))
            .fixture_at(geom_core::lift::Stated(&at));
            let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x())
                .fixture_at(geom_core::lift::Stated(&at));
            let half = 0.1 * band().zero();
            chart_pcurve_over(&line, at(-half), at(half), &cone, band())
                .expect_err("the apex plane meets the cone only at the apex")
        }
        for (lane, err) in [
            ("f64", read(|x| x)),
            (
                "Interval",
                read(<geom_core::Interval as geom_core::Real>::from_f64),
            ),
        ] {
            assert!(
                matches!(
                    err,
                    PcurveCertifyError::Incidence(r)
                        if matches!(r.read(), IncidenceRead::AtPose(_))
                            && r.why().is_some_and(|why| why.contains("the plane through the apex"))
                ),
                "{lane}: {err:?}"
            );
            let shown = err.render(crate::recourse::Reading::Build);
            assert!(
                !shown.contains("not on its face") && shown.contains("within the band"),
                "{lane}: {shown}"
            );
        }
    }

    /// **The carrier refusals split by meaning**: a carrier that cannot
    /// lie on the chart is read off it (`IncidenceRead::Off`), a pair it can hold that a
    /// closed form images certifies. Each
    /// row builds its case, and the off-chart rows' geometric claims
    /// are argued at their sites in `chart_pcurve`.
    #[test]
    fn uncovered_and_off_chart_carriers_refuse_apart() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let (major, minor) = (2.0_f64, 1.0_f64);
        let torus = Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        };
        let circle = |center: Point3<f64>, axis: Vec3<f64>, radius: f64, u_ref: Vec3<f64>| {
            Curve3::Circle(geom::Circle::new(
                geom::Frame::new(center, axis, u_ref),
                geom_core::Size::fixture(radius),
            ))
        };
        // Each row names its site by a word only that site's `why`
        // carries, so a row answered by a different site goes red.
        let off: [(&str, &str, Curve3<f64>, &Surface<f64>); 6] = [
            (
                "a line in the cone's apex plane",
                "the line's points are not on the chart",
                Curve3::line(Point3::new(1.0, 0.0, 0.0), geom_core::UnitVec3::exact_y()),
                &cone,
            ),
            (
                "a tilted circle on a cone",
                "not on the cone",
                circle(
                    Point3::new(0.0, 0.0, 2.0),
                    Vec3::new(0.3_f64.sin(), 0.0, 0.3_f64.cos()),
                    1.0,
                    Vec3::unit_y(),
                ),
                &cone,
            ),
            (
                "a cone rim centred off the axis",
                "not on the cone",
                circle(
                    Point3::new(0.1, 0.0, 2.0),
                    Vec3::unit_z(),
                    1.0,
                    Vec3::unit_x(),
                ),
                &cone,
            ),
            (
                "a line through the sphere's centre",
                "the line's points are not on the chart",
                Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x()),
                &sphere,
            ),
            (
                "a polar circle centred off the sphere's axis",
                "the sphere's radius",
                circle(
                    Point3::new(0.1, 0.0, 0.5),
                    Vec3::unit_z(),
                    0.5,
                    Vec3::unit_x(),
                ),
                &sphere,
            ),
            (
                "an ellipse in the torus's equatorial plane",
                "not on the torus",
                Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    geom_core::Size::fixture(2.5),
                    geom_core::Size::fixture(2.0),
                )),
                &torus,
            ),
        ];
        for (what, site, carrier, surface) in off {
            let err = chart_pcurve(&carrier, surface, band()).unwrap_err();
            assert!(
                matches!(err, PcurveCertifyError::Incidence(r) if r.why().is_some_and(|why| why.contains(site))),
                "{what}: expected the site saying {site:?}, got {err:?}"
            );
        }

        // A Villarceau circle: the bitangent plane through the centre,
        // tilted by asin(r/R), cuts the torus in two circles of radius
        // R centred ±r off the axis. It lies on the torus — measured
        // here — and is neither a parallel nor a meridian.
        let tilt = (minor / major).asin();
        let villarceau = circle(
            Point3::new(minor, 0.0, 0.0),
            Vec3::new(0.0, -tilt.sin(), tilt.cos()),
            major,
            Vec3::unit_x(),
        );
        for k in 0..16 {
            let p = villarceau.eval(f64::from(k) * TAU / 16.0);
            let rho = p.x.hypot(p.y);
            let implicit = (rho - major).powi(2) + p.z.powi(2) - minor * minor;
            assert!(implicit.abs() < 1e-12, "on the torus: {implicit:e}");
        }
        let nurbs = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                vec![Point3::origin(), Point3::new(1.0, 0.0, 0.0)],
                vec![1.0, 1.0],
            )
            .unwrap(),
        ));
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let got = chart_pcurve(&villarceau, &torus, band());
        assert!(
            matches!(got, Ok(Pcurve::FocalSection(_))),
            "a Villarceau circle images as a focal section: {got:?}"
        );
        let got = chart_pcurve(&nurbs, &plane, band());
        assert!(
            matches!(got, Ok(Pcurve::Projected(_))),
            "a spline on a plane images as its mapped net: {got:?}"
        );
        // Near the tube's top an off-axis centre `δ` leaves the torus
        // only by `δ²/2r`, so a circle ⊥ the axis centred off it — past
        // the centring band — is not shown off the chart, and no closed
        // form images it: it takes the general lane, the projected image.
        let delta = 2.0 * Tol::witness().k() * Tol::witness().eps();
        let crest = circle(
            Point3::new(delta, 0.0, minor),
            Vec3::unit_z(),
            major,
            Vec3::unit_x(),
        );
        let got = chart_pcurve(&crest, &torus, band());
        assert!(
            matches!(got, Ok(Pcurve::Projected(_))),
            "a crest parallel centred off the axis: {got:?}"
        );
    }

    /// Each split arm names its condition, the pair it was raised on,
    /// and a recourse — a floor on the vocabulary, as the sibling
    /// `every_*_arm_names_a_recourse` rows are. An incidence refusal's
    /// recourse is its ending, the read's at the door: none in its payload.
    #[test]
    fn every_carrier_refusal_arm_names_its_pair_and_a_recourse() {
        use geom::{CurveKind, SurfaceKind};
        let rows: Vec<(PcurveCertifyError, Vec<&str>)> = vec![
            (
                PcurveCertifyError::Incidence(crate::IncidenceRefusal::off_chart(
                    SurfaceKind::Sphere,
                    CurveKind::Line,
                    "WHY",
                    None,
                )),
                vec!["sphere", "line", "WHY"],
            ),
            (
                PcurveCertifyError::Incidence(crate::IncidenceRefusal::off_chart(
                    SurfaceKind::Cone,
                    CurveKind::Circle,
                    "WHY",
                    Some(OffMargin::Past(geom_core::MarginDiag::value(4e-10))),
                )),
                vec![
                    "cone",
                    "circle",
                    "WHY",
                    "(margin 4e-10 m)",
                    "not on its face",
                ],
            ),
            (
                PcurveCertifyError::Incidence(crate::IncidenceRefusal::off_chart(
                    SurfaceKind::Cone,
                    CurveKind::Line,
                    "WHY",
                    Some(OffMargin::InBand(geom_core::MarginDiag::value(4e-10))),
                )),
                vec!["cone", "line", "WHY", "(margin 4e-10 m, within the band)"],
            ),
            (
                PcurveCertifyError::ImageMismatch {
                    image: PcurveKind::Spiric,
                    why: "WHY",
                },
                vec!["Spiric", "WHY"],
            ),
        ];
        for (err, payload) in rows {
            let msg = err.render(crate::recourse::Reading::Build);
            for word in payload {
                assert!(msg.contains(word), "{word} missing from: {msg}");
            }
            assert!(
                test_utils::refusal::recourse_markers(&msg) >= 1,
                "no recourse in: {msg}"
            );
            // The payload carries no recourse: its ending is the door's,
            // an incidence refusal's through the one map, an image's that
            // is not its carrier's the door's defect.
            let text = core::fmt::from_fn(|f| err.write_payload(f)).to_string();
            assert!(!text.contains("Recourse"), "{text}");
            for at in [Reading::Build, Reading::AtRest] {
                let want = match IncidenceRead::of(&err) {
                    Some(read) => read.ending(at),
                    None => crate::recourse::defect_ending(at).to_owned(),
                };
                assert_eq!(err.ending(at), want, "{err:?} at {at:?}");
            }
            assert!(!msg.contains("repair the body"), "{msg}");
        }
    }

    /// **An incidence refusal ends by the door that reads it, and a read
    /// in band in its lever** (D3, D4 ¶1 (iv)), through the one map: a
    /// definite miss (with no margin, or past a pose) is the kernel's
    /// defect at a build, the stored culprit at rest and the damaged file
    /// at import, with no ε_in offer; a read at a pose or undecided is
    /// the geometry's lever at every door, never a defect, unless its
    /// margin was poisoned: an unreadable margin reads nothing about the
    /// pose and ends in the defect ending, as every unsized decision's
    /// does. `render` ends each the same way. A kernel build's miss read
    /// as a lever, a read in band read as a defect, or a poisoned read
    /// offered a lever, reds a row here.
    #[test]
    fn an_incidence_refusal_ends_by_the_door_and_in_band_by_its_lever() {
        use geom::{CurveKind, SurfaceKind};
        let off = |margin| {
            PcurveCertifyError::Incidence(crate::IncidenceRefusal::off_chart(
                SurfaceKind::Torus,
                CurveKind::Line,
                "WHY",
                margin,
            ))
        };
        let m = geom_core::MarginDiag::value(4e-9);
        let poisoned = geom_core::MarginDiag::INVALID;
        let undecided = |margin| {
            PcurveCertifyError::Incidence(crate::IncidenceRefusal::undecided(
                2,
                Indeterminate {
                    margin,
                    band: Band::new(1e-9, 1e-8).unwrap(),
                    predicate: ChartIncidence::Torus.erased(),
                    terminal_sliver: false,
                },
            ))
        };
        let file = geom_core::FileCoincidence::new(1e-6);
        // `definite`: ends in the door's defect ending.
        for (err, definite) in [
            (off(None), true),
            (off(Some(OffMargin::Past(m))), true),
            (off(Some(OffMargin::InBand(m))), false),
            (undecided(geom_core::MarginDiag::value(5e-9)), false),
            (off(Some(OffMargin::InBand(poisoned))), true),
            (undecided(poisoned), true),
        ] {
            let read = IncidenceRead::of(&err).expect("an incidence refusal");
            for (door, culprit) in [
                (
                    ReadAt::from(Reading::Build),
                    geom_core::KERNEL_DEFECT_ENDING,
                ),
                (
                    ReadAt::from(Reading::AtRest),
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
                ),
                (ReadAt::from(file), geom_core::DAMAGED_FILE_ENDING),
            ] {
                let ending = read.ending(door);
                assert_eq!(err.ending(door), ending, "{err:?}");
                assert!(err.render(door).ends_with(&ending), "{err:?} at {door:?}");
                assert!(!ending.contains("ε_in"), "{err:?} at {door:?}: {ending}");
                if definite {
                    assert_eq!(ending, culprit, "{err:?} at {door:?}");
                } else {
                    assert!(
                        ending.starts_with("Recourse:") && !ending.contains("defect"),
                        "{err:?} at {door:?}: {ending}"
                    );
                }
            }
        }
    }

    /// **No public refusal of the incidence check panics for want of its
    /// read** (review A's executed case on E1d): a pub-constructible
    /// `ResidualExceeded` of [`PcurveCheck::ChartIncidence`], here and as
    /// the edge certificate's [`crate::CertCheck::ChartIncidence`], is a
    /// definite miss ending by the door; and the check alone ends each
    /// refused arm through the one map ([`IncidenceRead::arm_ending`]).
    #[test]
    fn no_incidence_refusal_panics_for_want_of_its_read() {
        use crate::recourse::Classified;
        use geom_core::{KERNEL_DEFECT_ENDING, KERNEL_OR_FILE_DEFECT_ENDING, MarginDiag};
        let pcurve = PcurveCertifyError::Incidence(crate::IncidenceRefusal::exceeded(3, None));
        assert_eq!(pcurve.ending(Reading::Build), KERNEL_DEFECT_ENDING);
        assert!(
            pcurve
                .render(Reading::AtRest)
                .ends_with(KERNEL_OR_FILE_DEFECT_ENDING)
        );
        let edge = crate::CertifyError::Incidence(crate::IncidenceRefusal::exceeded(
            3,
            Some(MarginDiag::value(4e-6)),
        ));
        assert_eq!(
            edge.ending(Reading::Build).as_deref(),
            Some(KERNEL_DEFECT_ENDING)
        );
        assert_eq!(
            edge.ending(Reading::AtRest).as_deref(),
            Some(KERNEL_OR_FILE_DEFECT_ENDING)
        );
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cause = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate: ChartIncidence::Cone.erased(),
            terminal_sliver: false,
        };
        let m = MarginDiag::value(4e-10);
        for (arm, want) in [
            (
                RefusedArm::SignCertain(None),
                IncidenceRead::Off(None).ending(Reading::Build),
            ),
            (
                RefusedArm::Zero(Classified {
                    margin: m,
                    band,
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                }),
                IncidenceRead::AtPose(m).ending(Reading::Build),
            ),
            (
                RefusedArm::Undecided(&cause),
                IncidenceRead::Undecided(cause).ending(Reading::Build),
            ),
            (
                RefusedArm::Straddle,
                crate::recourse::INCIDENCE_UNSHOWN.recourse(RefusedArm::Straddle, Reading::Build),
            ),
        ] {
            assert_eq!(
                PcurveCheck::ChartIncidence.recourse(arm, Reading::Build),
                want,
                "{arm:?}"
            );
            assert_eq!(
                crate::CertCheck::ChartIncidence.recourse(arm, Reading::Build),
                want,
                "{arm:?}"
            );
        }
    }

    /// A rim's image over more than one period is still its carrier's
    /// image: its windings are structure, one per carrier period, so the
    /// row certifies, and the edge that long is the carrier's own
    /// winding gate's to refuse ([`crate::certify::CertifyError::WindingExceeded`]).
    #[test]
    fn azimuth_beyond_one_period_is_its_carriers_image() {
        let r = 0.5;
        let cyl = cylinder(r);
        let carrier = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        );
        let p = chart_pcurve(&carrier, &cyl, band()).unwrap();
        let out = PcurveCache::certify(p, 0.0, TAU + 0.5, &carrier, &cyl, band());
        assert!(out.is_ok(), "{out:?}");
    }

    /// The cone's azimuth lever DOMINATES the local one everywhere the
    /// row lives. `azimuth_lever` at a single `v` is the parallel
    /// radius there (`|r + v·sin alpha|`); the arm the checks take is that
    /// lever at the `|v|` supremum of the pcurve's box, so it is an
    /// upper bound at every `v` in it — the direction that cannot
    /// under-state a winding or a headroom. Both signs of `v` (both
    /// nappes) are swept.
    #[test]
    fn the_cone_azimuth_lever_dominates_the_local_lever_over_the_box() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture(0.5_f64),
        ));
        let boxed = ChartWindow {
            u_min: 0.0,
            u_max: FRAC_PI_2,
            v_min: -3.0,
            v_max: 1.5,
        };
        let (arm, v_arm) = chart_sup_arms_at(&cone, &boxed);
        let (arm, v_arm) = (arm.get(), v_arm.get());
        assert!(
            (v_arm - 1.0).abs() < 1e-15,
            "the cone's v IS a slant length"
        );
        for i in 0..=64 {
            let t = f64::from(i) / 64.0;
            let v = boxed.v_min + (boxed.v_max - boxed.v_min) * t;
            let local = azimuth_lever(&cone, v.abs());
            assert!(
                local <= arm + 1e-15,
                "the arm {arm:e} must dominate the local lever {local:e} at v = {v:e}"
            );
        }
        // And it is the lever AT the supremum, not something larger:
        // an arm bigger than the geometry demands would refuse honest
        // work. |v| tops out at 3 (the box's lower edge).
        assert!((arm - azimuth_lever(&cone, 3.0)).abs() < 1e-15);
    }

    /// A carrier whose meter collapses refuses AT THE METER — no
    /// forward verdict is fabricated from a rate that cannot convert a
    /// span to metres, and the refusal of a poison rate is `Invalid`,
    /// distinct from the backwards-span verdict the metered check below
    /// it names.
    #[test]
    fn a_collapsed_carrier_meter_refuses_rather_than_metering_a_span() {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let point = Point3::new(1.0, 2.0, 3.0);
        let net = NurbsCurve3::new(knots, vec![point, point], vec![1.0, 1.0]).unwrap();
        let carrier = Curve3::Nurbs(Arc::new(net));
        assert!(
            param_rate(&carrier).get().is_nan(),
            "a net that never moves states no speed bound at all"
        );
        let cause = param_rate_gate(&carrier, band())
            .expect_err("a poison meter cannot license a metered span");
        assert!(cause.margin.is_invalid());
        assert_eq!(cause.predicate, PcurveInterval::Meter.erased());
        // A HEALTHY net of the same shape licenses its span, so the
        // refusal above is the meter's, not the lane's.
        let ok_knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ok = NurbsCurve3::new(
            ok_knots,
            vec![point, Point3::new(1.0, 2.0, 4.0)],
            vec![1.0, 1.0],
        )
        .unwrap();
        let rate = param_rate_gate(&Curve3::Nurbs(Arc::new(ok)), band())
            .unwrap()
            .get();
        assert!((rate - 1.0).abs() < 1e-15, "the unit-chord net meters at 1");
    }

    /// A schedule check's escalation renders its payload and then its
    /// check's own labelled ending, read at a build: the azimuth headroom
    /// ends as the edge winding gate does.
    #[test]
    fn a_schedule_escalation_renders_its_checks_own_ending() {
        let escalated = PcurveCertifyError::Escalated {
            check: PcurveCheck::AzimuthPeriod,
            sample: 3,
            cause: Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: ProjectedRead::AzimuthPeriod.erased(),
                terminal_sliver: false,
            },
        };
        assert_eq!(
            escalated.render(crate::recourse::Reading::Build),
            "pcurve certification: AzimuthPeriod at sample 3 escalated: margin 5e-9 lies inside \
             the ambiguity band (1e-9, 1e-8). Recourse: move the geometry so this arc stays \
             clearly short of a full turn, or, if this arc is intended, tighten the tolerance \
             below 5e-10 m"
        );
    }

    /// A hull-limb escalation, the one escalation the fitted lane
    /// raises, ends by its limb's own decision at the pcurve door as at
    /// the SSI door, at rest, poisoned margin or not.
    #[test]
    fn a_hull_escalation_ends_the_same_at_the_ssi_and_pcurve_doors() {
        let cause = Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: crate::SectionLimbRead::HullSupChart.erased(),
            terminal_sliver: false,
        };
        for margin in [cause.margin, geom_core::MarginDiag::INVALID] {
            let ssi = crate::ssi::SsiError::CertificateEscalated {
                limb: SsiLimb::HullSupChart,
                cause: Indeterminate { margin, ..cause },
            };
            let want = ssi.ending(Reading::AtRest);
            let pcurve = ssi_refusal(ssi);
            assert!(
                matches!(
                    pcurve,
                    PcurveCertifyError::FittedEscalated {
                        decision: SsiDecision::Limb(SsiLimb::HullSupChart),
                        ..
                    }
                ),
                "{pcurve:?}"
            );
            assert_eq!(
                pcurve.ending(Reading::AtRest),
                want,
                "the pcurve door ends as the SSI door: {pcurve_at}",
                pcurve_at = pcurve.render(crate::recourse::Reading::Build)
            );
        }
    }

    /// **A flattened SSI refusal keeps the SSI door's ending**: the
    /// composite's unsupported class and the carrier span it cannot
    /// enclose end at the pcurve door, at every door, as at the SSI door.
    #[test]
    fn a_flattened_ssi_refusal_ends_as_at_the_ssi_door() {
        use geom_core::FileCoincidence;
        for ssi in [
            crate::ssi::SsiError::UnsupportedCertificate { what: "probe" },
            crate::ssi::SsiError::CarrierEnclosure(crate::CarrierEnclosureRefusal {
                kind: geom::CurveKind::Nurbs,
                span: (0.0, 1.0),
            }),
        ] {
            let doors = [
                ReadAt::from(Reading::Build),
                Reading::AtRest.into(),
                FileCoincidence::new(1e-6).into(),
            ];
            let want: Vec<String> = doors.iter().map(|at| ssi.ending(*at)).collect();
            let pcurve = ssi_refusal(ssi);
            for (at, want) in doors.into_iter().zip(want) {
                assert_eq!(pcurve.ending(at), want, "{pcurve:?} at {at:?}");
                assert!(pcurve.render(at).ends_with(&want), "{pcurve:?} at {at:?}");
            }
        }
    }

    /// **The arms no door reaches end by their decision**: a band the
    /// run's tolerance cannot form (no producer raises it), a limb this
    /// door never decides (the hull limb runs only the chart limbs), and
    /// a chart row that will not re-wrap (a validated chart's rows do).
    #[test]
    fn the_arms_no_door_reaches_end_by_their_decision() {
        use crate::recourse::{BAND_TOLERANCE_RECOURSE, defect_ending};
        let band = PcurveCertifyError::Band(BandError::InvalidValue {
            field: geom_core::predicate::BandField::Escalate,
            value: f64::INFINITY,
        });
        let on_locus = PcurveCertifyError::FittedLimb {
            limb: SsiLimb::OnLocus,
            margin: geom_core::MarginDiag::value(1e-7),
        };
        let row = PcurveCertifyError::ChartRow {
            source: Built::new(SplineError::DomainInvalid { lo: 1.0, hi: 0.0 }),
        };
        for at in [Reading::Build, Reading::AtRest] {
            assert_eq!(band.ending(at), BAND_TOLERANCE_RECOURSE, "{at:?}");
            assert_eq!(
                on_locus.ending(at),
                crate::ssi::SsiError::CertificateLimb {
                    limb: SsiLimb::OnLocus,
                    margin: geom_core::MarginDiag::value(1e-7),
                }
                .ending(at),
                "{at:?}"
            );
            assert_eq!(row.ending(at), defect_ending(at), "{at:?}");
        }
    }

    // ---- The seam class's LINE-carrier limb (#388). ----

    /// The limb's wall: a rational quadratic quarter arc in `u`
    /// (weights 1, 1, √2/2 by column pair), ruled straight one unit up
    /// in `v` — so the `u = 0` column is a straight degree-1
    /// unit-weight ruling from `(1,0,0)` to `(1,0,1)`, the shape a
    /// promoted degree-1 STEP slit/seam carrier claims (dm1's class).
    /// `weights` overrides the six weights row-major in `u`.
    fn ruled_wall_with(weights: [f64; 6]) -> Surface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 1.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(1.0, 1.0, 1.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 1.0),
        ];
        Surface::Nurbs(Arc::new(
            geom::NurbsSurface::new(ku, kv, control, weights.to_vec()).unwrap(),
        ))
    }

    fn ruled_wall() -> Surface<f64> {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        ruled_wall_with([1.0, 1.0, w, w, 1.0, 1.0])
    }

    /// A `Curve3::Line` from `origin` along `dir` (already unit here).
    fn ruling_line(origin: Point3<f64>, dir: Vec3<f64>) -> Curve3<f64> {
        Curve3::Line(geom::Line {
            origin,
            dir: geom::stated_direction(dir),
        })
    }

    /// The positive row: a promoted LINE carrier on the wall's `u = 0`
    /// column certifies through the seam class, and the envelope is the
    /// Greville hull's — essentially zero for the exact ruling.
    #[test]
    fn a_line_ruling_on_its_column_certifies_through_the_seam_class() {
        let cache = PcurveCache::certify(
            Pcurve::IsoLine {
                line: crate::ChartLine::column(0.0),
                at0: 0.0,
                rate: 1.0,
            },
            0.0,
            1.0,
            &ruling_line(Point3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
            &ruled_wall(),
            band(),
        )
        .expect("the exact ruling certifies");
        let cert = cache.certificate();
        assert!(
            cert.max_residual < 1e-14,
            "sampled: {:e}",
            cert.max_residual
        );
        assert!(cert.envelope < 1e-14, "envelope: {:e}", cert.envelope);
    }

    /// The REVERSED row (`#389`'s shape): the same column traversed
    /// against the chart's increasing `v` — negative image slope —
    /// certifies identically; direction is data, not an assumption.
    #[test]
    fn the_reversed_column_certifies_too() {
        let cache = PcurveCache::certify(
            Pcurve::IsoLine {
                line: crate::ChartLine::column(0.0),
                at0: 1.0,
                rate: -1.0,
            },
            0.0,
            1.0,
            &ruling_line(Point3::new(1.0, 0.0, 1.0), Vec3::new(0.0, 0.0, -1.0)),
            &ruled_wall(),
            band(),
        )
        .expect("the reversed ruling certifies");
        assert!(cache.certificate().envelope < 1e-14);
    }

    /// The SIDE mutant is red: the same line, with an image claiming
    /// the chart's OTHER column (`u = 1`), refuses — that column is a
    /// different ruling a quarter turn away, and the residual schedule
    /// meters the gap in metres.
    #[test]
    fn the_wrong_column_side_refuses() {
        let got = PcurveCache::certify(
            Pcurve::IsoLine {
                line: crate::ChartLine::column(1.0),
                at0: 0.0,
                rate: 1.0,
            },
            0.0,
            1.0,
            &ruling_line(Point3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
            &ruled_wall(),
            band(),
        );
        assert!(got.is_err(), "the other column is not this line: {got:?}");
    }

    /// The hull is load-bearing, pinned from both sides: a line
    /// displaced off the column INSIDE the band certifies with an
    /// envelope at least the displacement (deleting or weakening the
    /// Greville hull would report ~0 here), and a displacement beyond
    /// the band refuses. Both displacements SCALE with the ambient
    /// band — "in-band" is a band-relative fact, and a fixed metre
    /// value flips the row's meaning across the ε matrix (3e-10 is
    /// in-band at 1e-9 and three decades OUT at 1e-12).
    #[test]
    fn the_hull_meters_an_off_column_line_from_both_sides() {
        let displaced =
            |d: f64| ruling_line(Point3::new(1.0 + d, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let image = || Pcurve::IsoLine {
            line: crate::ChartLine::column(0.0),
            at0: 0.0,
            rate: 1.0,
        };
        let d = 0.3 * Tol::witness().get().eps;
        let cache = PcurveCache::certify(image(), 0.0, 1.0, &displaced(d), &ruled_wall(), band())
            .expect("an in-band displacement certifies");
        let envelope = cache.certificate().envelope;
        assert!(
            envelope >= d * 0.99,
            "the hull must see the displacement: {envelope:e}"
        );
        assert!(
            PcurveCache::certify(
                image(),
                0.0,
                1.0,
                &displaced(1.0e3 * Tol::witness().get().eps),
                &ruled_wall(),
                band(),
            )
            .is_err(),
            "a displacement three decades past the band must refuse"
        );
    }

    /// The rational gate asks constancy, typed: a column whose two
    /// weights are one constant `2` is the polynomial ruling and
    /// certifies with
    /// the unit column's envelope, to the bit; a column whose weights
    /// differ by one ulp is outside the Greville hull's linear-precision
    /// hypothesis and refuses naming that. The ulp keeps the column's
    /// locus and parameterization the exact ruling to the schedule, so
    /// the weight gate is the deciding check, not a residual.
    #[test]
    fn a_constant_weight_column_certifies_and_a_rational_one_refuses_typed() {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let certify = |weights: [f64; 6]| {
            PcurveCache::certify(
                Pcurve::IsoLine {
                    line: crate::ChartLine::column(0.0),
                    at0: 0.0,
                    rate: 1.0,
                },
                0.0,
                1.0,
                &ruling_line(Point3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)),
                &ruled_wall_with(weights),
                band(),
            )
        };
        let unit = certify([1.0, 1.0, w, w, 1.0, 1.0]).expect("the unit column certifies");
        let twos = certify([2.0, 2.0, w, w, 1.0, 1.0]).expect("a constant column certifies");
        assert_eq!(
            twos.certificate().envelope.to_bits(),
            unit.certificate().envelope.to_bits(),
            "the constant column's envelope is the unit column's"
        );
        match certify([1.0, 1.0f64.next_up(), w, w, 1.0, 1.0]) {
            Err(PcurveCertifyError::IsoUnsupported { what }) => {
                assert!(what.contains("RATIONAL chart column"), "{what}");
            }
            other => panic!("a rational column must refuse typed: {other:?}"),
        }
    }

    /// The domain gate holds: an image whose moving channel leaves the
    /// column's knot domain refuses by name — the hull bound holds on
    /// the domain only, even though the straight ruling EXTRAPOLATES
    /// exactly (the pointwise schedule alone would pass this). At the
    /// door the carrier past the patch's end is read off the bounded
    /// patch first, so the gate is read behind the door.
    #[test]
    fn an_image_leaving_the_column_domain_refuses() {
        let carrier = ruling_line(Point3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let image = || Pcurve::iso_column(0.0, (0.0, 1.0), (0.0, 1.0));
        let at_door = PcurveCache::certify(image(), 0.0, 1.5, &carrier, &ruled_wall(), band());
        assert!(
            matches!(
                at_door.as_ref().err().and_then(IncidenceRead::of),
                Some(IncidenceRead::Off(_))
            ),
            "a ruling past the patch's end is off the patch: {at_door:?}"
        );
        let got = run_iso_checks(&image(), 0.0, 1.5, &carrier, &ruled_wall(), band());
        match got {
            Err(PcurveCertifyError::IsoUnsupported { what }) => {
                assert!(
                    what.contains("leaves the chart's parameter domain"),
                    "{what}"
                );
            }
            other => panic!("the domain gate must refuse by name: {other:?}"),
        }
    }

    /// **The NURBS weights-in-`T` pin, through the carrier**
    /// (`work/intent/nurbs-weights-and-knots-are-the-scalar.md`): a
    /// rational arc built in `T` over a variable sweep `θ`
    /// (`geom::test_support::held_arc`), held by a `NurbsCurve2` at
    /// `Sym`, gives the arc-rim class' margin `w − cos(h/2)` over the
    /// same `θ` as a symbolic Zero — a theorem, not a reading. The same
    /// carrier with its weights held as `f64` constants (the stored
    /// weight before this item) decides the margin numerically: Zero
    /// at the witness, but no theorem.
    #[test]
    fn the_arc_rim_weight_margin_over_a_held_arc_is_a_symbolic_zero() {
        use core::num::NonZeroUsize;
        use geom::test_support::held_arc::HeldArc;
        use geom_core::Point3;
        use geom_core::sym::with_session;
        use geom_core::{ParamSymbol, Sym, SymBudget};
        type S = Sym<f64>;
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let spans = 3;
        let (theorems, _) = with_session(budget, || {
            let theta = S::param(ParamSymbol::new(0x7e7a), 2.1);
            let arc =
                HeldArc::new(S::from_f64(1.5), theta, NonZeroUsize::new(spans).unwrap()).unwrap();
            // The column a chart holds for the arc, in its plane.
            let control: Vec<Point3<S>> = arc
                .control
                .iter()
                .map(|p| Point3::new(p.x, p.y, S::zero()))
                .collect();
            let held =
                NurbsCurve3::new(arc.knots.clone(), control.clone(), arc.weights.clone()).unwrap();
            let frozen = NurbsCurve3::new(
                arc.knots.clone(),
                control,
                held.point_weights()
                    .unwrap()
                    .iter()
                    .map(|w| S::from_f64(*w))
                    .collect(),
            )
            .unwrap();
            let theorem = |c: &NurbsCurve3<S>| {
                let margin = arc_rim_weight(c, theta, spans).margin;
                let d = geom_core::k_stats::decide_reported(
                    IsoImageRead::Boundary,
                    Margin::metered(margin, InfSpeed::new(S::from_f64(1.5))),
                    band(),
                )
                .unwrap();
                (d.sign, d.margin.marked_proven())
            };
            (theorem(&held), theorem(&frozen))
        });
        assert_eq!(theorems.0, (Sign::Zero, true), "held");
        assert_eq!(theorems.1.0, Sign::Zero, "frozen: Zero at the witness");
        assert!(!theorems.1.1, "frozen: no proof over a frozen weight");
    }
}

/// **A cone has no surface-level azimuth sup, and the door says so.**
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod cone_azimuth_sup {
    use super::{NoChartSup, SupSpeed, chart_stretch_sup, chart_stretch_sup_v};
    use geom::Surface;
    use geom_core::{Point3, Vec3};

    /// A cone whose azimuth stretch beats any unit arm well inside the
    /// geometry a model would carry: `α = π/6`, so `|S_u| = v/2`, and
    /// at `v = 4` m down the ruling that is `2` m per radian.
    fn cone() -> (Surface<f64>, f64) {
        let half_angle = core::f64::consts::FRAC_PI_6;
        (
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom::ConeSlope::fixture_half_angle(half_angle),
            )),
            half_angle,
        )
    }

    /// The refusal, and the witness that makes it the only honest
    /// answer: two chart points `Δu = 0.5` apart at `v = 4` are
    /// `0.989…` m apart in the model, which a rate of `1` meters as
    /// `0.5` m — an UNDER-statement, the direction a
    /// [`SupSpeed`](geom_core::SupSpeed) exists to forbid, and the
    /// direction that admits an escape the model can see.
    ///
    /// Before this door refused, it answered `SupSpeed(1)` for exactly
    /// this surface: `chart_stretch_sup(cone)` = `(1, 1)`, against a
    /// true `|S_u|` of `2` at that `v`. That is the number this row
    /// exists to make unreachable.
    #[test]
    fn the_door_refuses_a_cone_rather_than_minting_a_false_sup() {
        let (cone, alpha) = cone();
        assert!(
            matches!(
                chart_stretch_sup(&cone),
                Err(NoChartSup::ConeAzimuthGrowsWithV)
            ),
            "the door must refuse rather than answer a number"
        );
        let (v, du) = (4.0_f64, 0.5_f64);
        let chord = cone.eval(0.0, v).distance(cone.eval(du, v));
        assert!(
            chord > SupSpeed::new(1.0).to_meters(du),
            "the unit arm meters {du} rad at v={v} as {} m, against a true \
             chord of {chord} m and a true |S_u| of {}",
            SupSpeed::new(1.0).to_meters(du),
            v * alpha.sin()
        );
    }

    /// The `v` channel is the half that IS true, and it stays minted:
    /// a cone's `v` is a slant length, so `|S_v| = 1` exactly and a
    /// `Δv` step moves the point `Δv` metres.
    #[test]
    fn a_cones_second_channel_is_exactly_unit_and_stays_minted() {
        let (cone, _) = cone();
        let rate = chart_stretch_sup_v(&cone);
        assert_eq!(rate.get(), 1.0);
        let (v, dv) = (4.0_f64, 0.25_f64);
        let chord = cone.eval(0.0, v).distance(cone.eval(0.0, v + dv));
        assert!(
            (chord - rate.to_meters(dv)).abs() <= 4.0 * f64::EPSILON * dv,
            "a slant step of {dv} moves {chord} m, metred as {} m",
            rate.to_meters(dv)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod fitted_lane_tests {
    use std::sync::Arc;

    use geom::{Curve3, NurbsCurve2, NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point2, Point3, Vec3};

    use super::{FittedChart, PcurveCertifyError, fitted_lane};

    /// The bilinear wall `z = 0` over `[0, 1]²`, its chart the identity.
    fn flat_wall() -> Surface<f64> {
        let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ctl = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
        ];
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(k.clone(), k, ctl, vec![1.0; 4]).unwrap(),
        ))
    }

    /// `P(t) = (t, 0.5)` over `[0, 1]`.
    fn image() -> NurbsCurve2<f64> {
        NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point2::new(0.0, 0.5), Point2::new(1.0, 0.5)],
            vec![1.0, 1.0],
        )
        .unwrap()
    }

    fn line(lift: f64) -> Curve3<f64> {
        Curve3::line(
            Point3::new(0.0, 0.5, lift),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        )
    }

    /// **A line carrier enters as its exact net, against the chart
    /// alone.** On its image the bound is the composite's rounding; a
    /// carrier lifted off the chart refuses at the hull, and an image
    /// whose domain stops short of the edge refuses before it.
    #[test]
    fn a_line_carrier_is_bounded_against_its_chart_alone() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (wall, image) = (flat_wall(), image());
        let sup = fitted_lane(
            &line(0.0),
            &image,
            FittedChart::Spline(&wall, super::NetClosure::of_surface(&wall, band)),
            (0.0, 1.0),
            band,
        )
        .unwrap_or_else(|e| {
            panic!(
                "the line on its image certifies: {e_at}",
                e_at = e.render(crate::recourse::Reading::Build)
            )
        });
        assert!(sup <= 1e-12, "the bound is the composite's rounding: {sup}");
        assert!(
            matches!(
                fitted_lane(
                    &line(1e-3),
                    &image,
                    FittedChart::Spline(&wall, super::NetClosure::of_surface(&wall, band)),
                    (0.0, 1.0),
                    band
                ),
                Err(PcurveCertifyError::FittedLimb { .. })
            ),
            "a millimetre off the chart refuses at the hull"
        );
        match fitted_lane(
            &line(0.0),
            &image,
            FittedChart::Spline(&wall, super::NetClosure::of_surface(&wall, band)),
            (0.0, 1.5),
            band,
        ) {
            Err(PcurveCertifyError::FittedCertificate { what, .. }) => {
                assert!(what.contains("stops short"), "{what}");
            }
            other => panic!("an image short of the edge refuses: {other:?}"),
        }
    }
}

/// **An escape is decided on its positive part, and an infinite arm
/// refuses a contained gap.**
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod escape_tests {
    use super::escape;
    use geom_core::k_stats::decide;
    use geom_core::predicate::{Band, Margin, Sign, SupSpeed};

    fn band() -> Band {
        Band::new(1e-6, 1e-5).unwrap()
    }

    /// A clearance anywhere inside, the 1e-6 row's band included,
    /// decides as contained; an escape keeps its band.
    #[test]
    fn only_the_positive_part_of_a_gap_is_decided() {
        for gap in [-3.0645639348403364e-6, -1.0, 0.0] {
            let m = Margin::metered_sup(escape(gap), SupSpeed::new(1.0));
            assert_eq!(
                decide(geom_core::test_support::StandIn::Reading, m, band()),
                Ok(Sign::Zero),
                "gap {gap}"
            );
        }
        let m = Margin::metered_sup(escape(3e-6), SupSpeed::new(1.0));
        assert!(
            decide(geom_core::test_support::StandIn::Reading, m, band()).is_err(),
            "an in-band escape escalates"
        );
        let m = Margin::metered_sup(escape(1.0), SupSpeed::new(1.0));
        assert_eq!(
            decide(geom_core::test_support::StandIn::Reading, m, band()),
            Ok(Sign::Positive)
        );
        assert!(escape(f64::NAN).is_nan(), "poison propagates");
    }

    /// A sup arm can read `+inf` (an overflowing quotient, or a zero
    /// least weight after a refinement rounded one away). Through that
    /// arm a contained gap meters as `0·∞ = NaN` and
    /// refuses (fail-loud); an escape meters as `+inf` and is definite.
    #[test]
    fn a_contained_gap_through_an_infinite_arm_refuses() {
        let arm = SupSpeed::new(f64::INFINITY).into();
        for gap in [-1.0, 0.0] {
            let m = Margin::metered_sup_between(escape(gap), arm);
            let read = decide(geom_core::test_support::StandIn::Reading, m, band());
            assert!(read.unwrap_err().erased().margin.is_invalid(), "gap {gap}");
        }
        let m = Margin::metered_sup_between(escape(1.0), arm);
        assert_eq!(
            decide(geom_core::test_support::StandIn::Reading, m, band()),
            Ok(Sign::Positive)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod stretch_ends_rows {
    //! **A chart's sup stretch as the bound it is** ([`SupSpeedEnds`],
    //! [`metered_slack`]), at each scalar a certificate runs at.
    use super::{hull_verdict, metered_slack};
    use geom_core::sym::with_session;
    use geom_core::{
        Band, Decide, Dual, Held, Interval, Margin, Real, SupSpeed, SupSpeedEnds, Sym, SymBudget,
    };

    fn band() -> Band {
        Band::new(1e-6, 1e-5).unwrap()
    }

    /// A row whose hull is zero and whose one slack is `span`, at `rate`.
    fn passes<T: Decide>(span: T, rate: f64) -> bool {
        let envelope = Held::read(T::zero()) + metered_slack(span, SupSpeed::new(rate).into());
        hull_verdict(envelope, (T::zero(), T::zero()), band()).is_ok()
    }

    fn a_rate_that_is_no_number<T: Decide>(name: &str) {
        assert!(passes(T::zero(), 2.0), "{name}: a slack of zero is paid");
        let paid = T::from_f64(1e-3);
        assert!(!passes(paid, 2.0), "{name}: a slack past the band is not");
        for rate in [f64::NAN, f64::INFINITY] {
            assert!(
                !passes(T::zero(), rate),
                "{name}: {rate} beside a slack of 0"
            );
            let gap = Margin::metered_sup_between(T::zero(), SupSpeed::new(rate).into());
            let read =
                geom_core::k_stats::decide(geom_core::test_support::StandIn::Reading, gap, band());
            assert!(read.is_err(), "{name}: a gap of 0 at {rate}");
        }
        assert!(
            SupSpeedEnds::of(SupSpeed::new(T::from_f64(f64::NAN)))
                .greatest()
                .get()
                .is_nan(),
            "{name}: a poisoned stretch is no bound"
        );
    }

    /// A stretch that is poisoned or infinite refuses at every scalar, also
    /// beside a slack that is zero by identity. Red where the slack's zero
    /// is taken for the product's.
    #[test]
    fn a_stretch_that_is_no_finite_number_refuses_beside_a_slack_of_zero() {
        a_rate_that_is_no_number::<f64>("f64");
        a_rate_that_is_no_number::<Interval>("Interval");
        a_rate_that_is_no_number::<Dual<f64>>("Dual");
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        with_session(budget, || a_rate_that_is_no_number::<Sym<f64>>("Sym<f64>"));
        with_session(budget, || {
            a_rate_that_is_no_number::<Sym<Interval>>("Sym<Interval>");
        });
    }

    /// A slack is metered at the rate's upper end, and rounded out:
    /// `0.1·0.1` lies strictly between two `f64`s, and the slack's upper end
    /// is the one above.
    #[test]
    fn a_slack_is_metered_at_the_upper_end_and_outward() {
        let wide = SupSpeedEnds::of(SupSpeed::new(Interval::from_bounds(0.05, 0.1)));
        let slack = metered_slack(Interval::from_f64(0.1), wide);
        let ends = slack.ends().unwrap();
        // `0.1_f64²` is `0.1 * 0.1` less a rounding, or more: the ends hold
        // the exact product, which `mul_add` reads the sign of.
        assert!(0.1_f64.mul_add(0.1, -ends.hi()) <= 0.0);
        assert!(0.1_f64.mul_add(0.1, -ends.lo()) >= 0.0);
        assert!(ends.lo() < ends.hi());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod iso_family {
    //! **[`chart_iso_family`]'s cylinder arm**: a ruling is `U`, a rim
    //! `V`, an oblique section no family; a line tilted off the wall is
    //! refused by its incidence read, and one whose tilt off the axis is
    //! in the band refuses undecided — the mint takes the general lane
    //! there, which lies on no family.
    use super::{IsoFamily, IsoFamilyRefusal, chart_iso_family};
    use geom::{Curve3, Surface};
    use geom_core::{Band, Point3, Vec3};

    #[test]
    fn a_cylinder_line_tilted_in_the_band_names_no_family() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let band = Band::new(1e-9, 1e-6).expect("a band");
        let line = |tilt: f64| {
            Curve3::line(
                Point3::new(1.0, 0.0, 0.0),
                geom_core::UnitVec3::along(Vec3::new(0.0, tilt, 1.0)),
            )
        };
        let rim = Curve3::circle(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        assert_eq!(
            chart_iso_family(&line(0.0), (0.0, 1.0), &cylinder, band).map(|r| r.map(|r| r.family)),
            Ok(Some(IsoFamily::U))
        );
        assert_eq!(
            chart_iso_family(&rim, (0.0, core::f64::consts::TAU), &cylinder, band)
                .map(|r| r.map(|r| r.family)),
            Ok(Some(IsoFamily::V))
        );
        // An oblique section lies on the cylinder and is no iso line.
        let theta = 0.3_f64;
        let section = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, theta.sin(), theta.cos()),
                Vec3::unit_x(),
            ),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(1.0 / theta.cos()),
        ));
        assert_eq!(
            chart_iso_family(&section, (0.0, core::f64::consts::TAU), &cylinder, band)
                .map(|r| r.map(|r| r.family)),
            Ok(None)
        );
        // A line tilted 1e-2 leaves the cylinder past the band over its
        // span: the incidence test reads it off before any family.
        assert!(matches!(
            chart_iso_family(&line(1e-2), (0.0, 1.0), &cylinder, band).map(|r| r.map(|r| r.family)),
            Err(IsoFamilyRefusal::Image(super::PcurveCertifyError::Incidence(r)))
                if matches!(r.read(), crate::IncidenceRead::Off(_))
        ));
        assert!(matches!(
            chart_iso_family(&line(1e-7), (0.0, 1.0), &cylinder, band).map(|r| r.map(|r| r.family)),
            Err(IsoFamilyRefusal::Undecided(_))
        ));
    }

    /// **A circle tilted off a cylinder's cross-section is read on the
    /// axial gate**, as the cone's, sphere's and torus's circles are: a
    /// tilt in the band refuses (whether it is a cross-section is the
    /// question), one past it is an oblique section on no family, and
    /// only a cross-section reads `V`, on the gate's Zero. The circle
    /// stays within the band of the wall over its span at every tilt
    /// here (its radial miss is second order), so only the gate parts
    /// them; its height swings by the tilt over the span.
    #[test]
    fn a_circle_tilted_off_a_cross_section_reads_no_family_on_no_zero() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let band = Band::new(1e-9, 1e-6).expect("a band");
        let circle = |tilt: f64| {
            Curve3::circle(
                Point3::new(0.0, 0.0, 0.5),
                Vec3::new(0.0, -tilt.sin(), tilt.cos()),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )
        };
        let rim = chart_iso_family(&circle(0.0), (0.0, 1.0), &cylinder, band);
        assert!(
            matches!(
                rim,
                Ok(Some(super::IsoReading {
                    family: IsoFamily::V,
                    zero: Some(_)
                }))
            ),
            "a cross-section reads V on the axial gate's Zero, got {rim:?}"
        );
        for tilt in [1e-7, 1e-6, 1e-5, 3e-5] {
            let read = chart_iso_family(&circle(tilt), (0.0, 1.0), &cylinder, band);
            assert!(
                !matches!(read, Ok(Some(_))),
                "a circle tilted {tilt:e} off the cross-section reads no family, got {read:?}"
            );
        }
        assert!(
            matches!(
                chart_iso_family(&circle(1e-7), (0.0, 1.0), &cylinder, band),
                Err(IsoFamilyRefusal::Undecided(cause))
                    if cause.decided::<super::ChartClass>()
                        == Some(super::ChartClass::CylinderAxial)
            ),
            "a tilt in the band is the question"
        );
        assert_eq!(
            chart_iso_family(&circle(3e-5), (0.0, 1.0), &cylinder, band),
            Ok(None),
            "a tilt past the band is an oblique section"
        );
    }

    /// The undecided family's sentence is its question and payload: the
    /// door holding it writes the ending.
    #[test]
    fn an_undecided_family_says_its_payload_and_no_ending() {
        let refusal = IsoFamilyRefusal::Undecided(geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(5e-8),
            band: Band::new(1e-9, 1e-6).expect("a band"),
            predicate: crate::pcurve_cache::ChartClass::RadialMoving.erased(),
            terminal_sliver: false,
        });
        assert_eq!(
            refusal.render(crate::recourse::Reading::Build),
            "whether the edge runs along a ruling of its chart or around it is undecided: margin \
             5e-8 lies inside the ambiguity band (1e-9, 1e-6)"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod iso_arc_poison {
    use super::*;
    use geom_core::Dual64;

    /// A poison parameter locates no span, so the iso arc's chart
    /// parameter is poison in every channel it carries — at `Dual` the
    /// derivative channel too, where a bare `from_f64(NaN)` would be a
    /// dual constant whose derivative reads as a zero.
    #[test]
    fn a_poison_parameter_is_poison_in_every_dual_channel() {
        let breaks = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let g = iso_arc_g(
            Dual64::variable(f64::NAN),
            Dual64::constant(0.0),
            Dual64::constant(1.0),
            &breaks,
            &[],
        );
        assert!(g.value.is_nan() && g.deriv.is_nan(), "{g:?}");
    }
}

/// Check 4's re-derivation of a closed form's class (`derive_harmonic`,
/// the body the mint and check 4 share), where the class reading is in
/// the band.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod off_chart_class_rows {
    use super::{PcurveCertifyError, chart_pcurve};
    use geom::{Curve3, Surface};
    use geom_core::scalar_map::Included as _;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The right circular cone of half-angle `alpha` about `+z`, apex at
    /// the origin.
    fn cone(alpha: f64) -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(alpha),
        ))
    }

    /// **A carrier off the chart never reaches a class reading's "not yet"**
    /// (D3; the PCERT E1 review's P1): a lane choice picks between images of
    /// a carrier ON the chart, so a carrier the chart's incidence test shows
    /// off it refuses as off the chart (`IncidenceRead::Off`), or escalates the
    /// incidence check where that test is in band, and never ends
    /// `PcurveCheck::ChartClass`. Three carriers whose class reading sits in
    /// the band, each well off its chart, read at `f64` and at `Interval`:
    ///
    /// - a line 1 m off a cone, with its origin at a mid-band height (the
    ///   nappe reading in band), and the same line with its origin moved
    ///   1 m along it, which must end the same way wherever the parameter
    ///   starts;
    /// - a unit circle on a plane tilted mid-band off the axis of a unit
    ///   cylinder, centred 2 m out (the orientation reading in band);
    /// - a spiric met with a torus whose axis is mid-band off perpendicular
    ///   to its own, which the incidence test reads off before its axis is
    ///   read.
    #[test]
    fn a_carrier_off_its_chart_never_ends_as_a_class_reading() {
        fn ends<T: geom_core::Decide>(carrier: &Curve3<T>, surface: &Surface<T>) -> String {
            match chart_pcurve(carrier, surface, band()) {
                Err(PcurveCertifyError::Incidence(r)) => match r.read() {
                    crate::IncidenceRead::Undecided(_) => "incidence".into(),
                    crate::IncidenceRead::Off(_) | crate::IncidenceRead::AtPose(_) => "off".into(),
                },
                other => format!("{other:?}"),
            }
        }
        let mid = 0.5 * (band().zero() + band().escalate());
        let dir = Vec3::new(0.0, 1.0, 0.3).normalize();
        let line = |origin: Point3<f64>| {
            Curve3::Line(geom::Line {
                origin,
                dir: geom::stated_direction(dir),
            })
        };
        let at_mid = Point3::new(1.0, 0.0, mid);
        let (u, v) = (Vec3::unit_y(), Vec3::new(mid, 0.0, 1.0).normalize());
        let tilted_circle = Curve3::circle(
            Point3::new(2.0, 0.0, 0.0),
            u.cross(v).normalize(),
            geom_core::Size::fixture(1.0),
            u,
        );
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let (major, minor, offset) = (2.0, 0.75, 0.5);
        let spiric = Curve3::Spiric {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
            offset,
        };
        let crossed_torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                (Vec3::unit_x() + Vec3::unit_y() * (mid / major)).normalize(),
                Vec3::unit_z(),
            ),
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        };
        let cases: [(&str, Curve3<f64>, Surface<f64>); 4] = [
            (
                "a line off the cone, origin mid-band",
                line(at_mid),
                cone(0.5),
            ),
            (
                "the same line, origin moved along it",
                line(at_mid + dir * 1.0),
                cone(0.5),
            ),
            ("a circle off the cylinder", tilted_circle, cylinder),
            ("a spiric on a crossed torus", spiric, crossed_torus),
        ];
        let mut wrong = Vec::new();
        for (what, carrier, surface) in cases {
            let at_f64 = ends(&carrier, &surface);
            let at_iv = ends(
                &carrier.included::<geom_core::Interval>(),
                &surface.fixture_at(geom_core::lift::Embed),
            );
            for (lane, got) in [("f64", at_f64), ("Interval", at_iv)] {
                if got != "off" && got != "incidence" {
                    wrong.push(format!("{what} at {lane}: {got}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod check_4_class_rows {
    use super::{PcurveCertifyError, PcurveCheck, Placement, derive_harmonic};
    use geom::{Curve3, Surface};
    use geom_core::{Band, Decide, Interval, Point3, Real, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **Check 4's re-derivation of an in-band class is undecided** (D3,
    /// the PCERT E1 ruling): a closed form minted at Zero whose class
    /// reading has moved into the band re-derives to neither the closed
    /// form (a pass would decide the class on an in-band margin) nor a
    /// contradiction of it (only a definite one is a defect), but to the
    /// class check's typed escalation, at `f64` and at `Interval`. The
    /// carrier is a sphere parallel tilted on the sphere so its axial
    /// reading sits mid-band.
    #[test]
    fn check_4s_re_derivation_of_an_in_band_class_is_undecided() {
        fn read<T: Decide>(at: impl Fn(f64) -> T) -> Result<(), PcurveCertifyError> {
            let (h, rho) = (0.6, 0.8);
            let mid = 0.5 * (band().zero() + band().escalate());
            let theta = (mid / rho).asin();
            let (s, c) = theta.sin_cos();
            let n = Vec3::new(0.0, -s, c);
            let tilted = Curve3::circle(
                Point3::origin() + n * h,
                n,
                geom_core::Size::fixture(rho),
                Vec3::unit_x(),
            )
            .fixture_at(geom_core::lift::Stated(&at));
            let sphere = Surface::Sphere {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            }
            .fixture_at(geom_core::lift::Stated(&at));
            derive_harmonic(&tilted, &sphere, Placement::own(&tilted, &sphere), band()).map(|_| ())
        }
        for (lane, got) in [
            ("f64", read(|x: f64| x)),
            ("Interval", read(<Interval as Real>::from_f64)),
        ] {
            assert!(
                matches!(
                    got,
                    Err(PcurveCertifyError::Escalated {
                        check: PcurveCheck::ChartClass,
                        ..
                    })
                ),
                "{lane}: {got:?}"
            );
        }
    }

    /// **A lane choice with no general lane yet ends lever-only "not
    /// yet"** (D3, `PcurveCheck::ChartClass` and `GeneralLane`): its
    /// undecided reading and its definite refusal (`NoGeneralLane`, for an
    /// unwritten pair and an uncovered pose) all end in the
    /// not-yet ending at every reading, never in a defect ending and
    /// never in a tolerance offer. An identity check on a stored image's
    /// copies (`ImageIdentity`) keeps the defect ending.
    #[test]
    fn a_lane_choice_with_no_lane_ends_not_yet_never_a_defect() {
        use crate::recourse::Reading;
        let cause = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: crate::pcurve_cache::ChartClass::TorusAxial.erased(),
            terminal_sliver: false,
        };
        let undecided = PcurveCertifyError::Escalated {
            check: PcurveCheck::ChartClass,
            sample: 0,
            cause,
        };
        let unwritten = PcurveCertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Torus,
            carrier: geom::CurveKind::Circle,
            gap: super::LaneGap::Unwritten,
        };
        let lane_undecided = PcurveCertifyError::Escalated {
            check: PcurveCheck::GeneralLane,
            sample: 0,
            cause,
        };
        let uncovered = PcurveCertifyError::NoGeneralLane {
            chart: geom::SurfaceKind::Sphere,
            carrier: geom::CurveKind::Circle,
            gap: super::LaneGap::Pose {
                piece: 0,
                channel: super::projected::SectorChannel::Azimuth,
            },
        };
        for reading in [Reading::Build, Reading::AtRest] {
            for e in [&undecided, &unwritten, &lane_undecided, &uncovered] {
                let ending = e.ending(reading);
                assert!(
                    ending.starts_with(geom_core::NOT_YET_ENDING),
                    "{reading:?}: {e:?} ends {ending}"
                );
                for not in ["defect", "tolerance", "Recourse:"] {
                    assert!(!ending.contains(not), "{reading:?}: {ending}");
                }
            }
        }
        let identity = PcurveCertifyError::Escalated {
            check: PcurveCheck::ImageIdentity,
            sample: 0,
            cause,
        };
        let ending = identity.ending(Reading::AtRest);
        assert!(
            !ending.starts_with(geom_core::NOT_YET_ENDING),
            "an identity check ends as a defect: {ending}"
        );
    }
}

/// Limb 2's round memo (`limb2_memo`): a hit is the miss's bits, and a
/// changed input misses.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod limb2_memo_rows {
    use super::projected::Locus;
    use super::{Parts, PcurveCertifyError, limb2_memo, limb2_offset_sup, span_memo};
    use geom::{Curve3, Surface};
    use geom_core::{Band, Bounds, Point3, Real, Vec3};

    /// The wall a micron inside the rim: limb 2's first reading does
    /// not clear it, so its rounds, which the memo serves, decide.
    const WALL: f64 = 1.25 - 1e-6;

    fn rim(radius: f64) -> (Curve3<f64>, Surface<f64>) {
        rim_at(radius, |x| x)
    }

    /// [`rim`] minted at the scalar `lift` reads its numbers at: no read
    /// carries a frame into `Sym`, so a row there mints its own.
    fn rim_at<T: Real>(radius: f64, lift: impl Fn(f64) -> T) -> (Curve3<T>, Surface<T>) {
        let p = |x: f64, y: f64, z: f64| Point3::new(lift(x), lift(y), lift(z));
        let v = |x: f64, y: f64, z: f64| Vec3::new(lift(x), lift(y), lift(z));
        let rim = Curve3::circle(
            p(0.3, -0.2, 0.7),
            v(0.0, 0.0, 1.0),
            geom_core::Size::fixture(lift(radius)),
            v(1.0, 0.0, 0.0),
        );
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(p(0.3, -0.2, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(WALL, geom_core::Tol::witness())
                .lifted(&geom_core::lift::Stated(&lift)),
        };
        (rim, wall)
    }

    /// `[lo, hi]` with a domain violation behind it, so it does not
    /// certify.
    fn uncertified(lo: f64, hi: f64) -> geom_core::Interval {
        use geom_core::spline::SpanLocate as _;
        let x = geom_core::Interval::from_bounds(-1.0, 2.0 * hi * hi);
        let x = x.sqrt().clip_to(lo, hi);
        assert!(
            !x.is_certified()
                && (
                    geom_core::test_support::RawEnds::lo(x),
                    geom_core::test_support::RawEnds::hi(x)
                ) == (lo, hi)
        );
        x
    }

    /// **The span memo serves a repeated read with the fresh parts, and
    /// every input its key holds misses when it changes alone.** Limb 2's
    /// round read again after its own memo is emptied takes its parts
    /// from the span memo alone, the same bits; a twin net read twice
    /// hits; a net whose certified controls carry another decoration
    /// (`Com` against the crossed `Def`) is the same input once crossed,
    /// and reads the same bits. Asked of the memo directly, each input
    /// changed alone misses: the form, the metre conversion (a cone's on
    /// each of its loci among them), the knots,
    /// the weights, the degree (with the knot list it implies), the parts
    /// per span, the cuts, a control a ulp away, and a control with the
    /// same ends that does not certify. Red under a key that leaves out
    /// an input the parts read, or a memo that returns a neighbour's
    /// parts.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn the_span_memo_serves_a_repeated_read_and_a_changed_input_misses() {
        use super::twin_span_hulls;
        use crate::pcurve_cache::projected::Meters;
        use geom::NurbsCurve3;
        use geom_core::CertifiedEnclosure as _;
        use geom_core::Interval;
        use geom_core::canonical_form::CanonicalSurface;
        use geom_core::spline::KnotVector;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (c, s) = rim(1.25);
        let round = || {
            format!(
                "{:?}",
                limb2_offset_sup(
                    &c,
                    (0.2, 2.9),
                    &s,
                    crate::pcurve_cache::Limb2Locus::Face,
                    band
                )
            )
        };
        limb2_memo::clear();
        let cold = round();
        limb2_memo::clear();
        let (h0, m0) = span_memo::counts();
        let warm = round();
        let (h1, m1) = span_memo::counts();
        assert!(
            h1 > h0 && m1 == m0,
            "a repeated round's parts hit: {:?}",
            (h1 - h0, m1 - m0)
        );
        assert_eq!(warm, cold, "a hit is the miss's bits");
        // A net of four controls, degree 2 unless `cubic`, one control's
        // x lifted by `lift`.
        let net = |interior: f64, w1: f64, cubic: bool, x: f64, lift: &dyn Fn(f64) -> Interval| {
            let knots = if cubic {
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
            } else {
                KnotVector::clamped(vec![0.0, 0.0, 0.0, interior, 1.0, 1.0, 1.0], 2)
            }
            .unwrap();
            let control = vec![
                Point3::new(1.2, 0.0, 0.1),
                Point3::new(x, 1.3, 0.2),
                Point3::new(-0.1, 1.2, 0.3),
                Point3::new(-1.1, 0.2, 0.4),
            ];
            NurbsCurve3::new(knots, control, vec![1.0, w1, 1.0, 1.0])
                .unwrap()
                .fixture_at(|v| {
                    if v == x {
                        lift(v)
                    } else {
                        Interval::from_f64(v)
                    }
                })
        };
        let base = |lift: &dyn Fn(f64) -> Interval| net(0.5, 1.0, false, 1.3, lift);
        let (_, wall) = rim(1.25);
        let parts = |n: &NurbsCurve3<Interval>| {
            format!(
                "{:?}",
                twin_span_hulls(
                    n,
                    &wall,
                    super::projected::Locus::Carrier,
                    Parts::Each(4),
                    &[0.5]
                )
            )
        };
        let first = parts(&base(&Interval::from_f64));
        let (h2, m2) = span_memo::counts();
        assert_eq!(
            parts(&base(&Interval::from_f64)),
            first,
            "a hit is the miss's bits"
        );
        let (h3, m3) = span_memo::counts();
        assert_eq!((h3 - h2, m3 - m2), (1, 0), "the same input hits");
        let def = |v: f64| Interval::from_certified(Interval::from_f64(v));
        assert_eq!(
            parts(&base(&def)),
            first,
            "a certified control's decoration is crossed away, and reads the same bits"
        );
        // Each input changed alone, asked of the memo directly.
        let cross = |n: NurbsCurve3<Interval>| n.fixture_at(Interval::from_certified);
        let radius = def(1.25);
        let form = CanonicalSurface::Cylinder { radius };
        let meters = Meters::Cylinder { radius };
        let base_net = cross(base(&Interval::from_f64));
        let ask = |n: &NurbsCurve3<Interval>,
                   form: &CanonicalSurface,
                   meters: Meters<Interval>,
                   parts: Parts,
                   cuts: &[f64]| {
            let input = span_memo::Input {
                twin_net: n,
                form,
                meters,
                parts,
                cuts,
            };
            let knots = n.knot_values().runs().flat_map(|(k, m)| {
                core::iter::repeat_n(
                    k.certified_bracket().map_or(f64::NAN, geom_core::Ends::lo),
                    m,
                )
            });
            let knots = KnotVector::clamped(knots.collect(), n.knot_values().degree()).unwrap();
            let weights = n.certified_weights();
            let structure = (&knots, &weights[..]);
            let computed = core::cell::Cell::new(false);
            let _ = span_memo::read(&input, structure, || {
                computed.set(true);
                Ok(Vec::new())
            });
            computed.get()
        };
        assert!(
            ask(&base_net, &form, meters, Parts::Each(4), &[0.5]),
            "the base misses first"
        );
        assert!(
            !ask(&base_net, &form, meters, Parts::Each(4), &[0.5]),
            "and then hits"
        );
        let wider = def(1.25f64.next_up());
        for (what, missed) in [
            (
                "form",
                ask(
                    &base_net,
                    &CanonicalSurface::Cylinder { radius: wider },
                    meters,
                    Parts::Each(4),
                    &[0.5],
                ),
            ),
            (
                "conversion",
                ask(
                    &base_net,
                    &form,
                    Meters::Cylinder { radius: wider },
                    Parts::Each(4),
                    &[0.5],
                ),
            ),
            (
                "knots",
                ask(
                    &cross(net(0.6, 1.0, false, 1.3, &Interval::from_f64)),
                    &form,
                    meters,
                    Parts::Each(4),
                    &[0.5],
                ),
            ),
            (
                "weights",
                ask(
                    &cross(net(0.5, 2.0, false, 1.3, &Interval::from_f64)),
                    &form,
                    meters,
                    Parts::Each(4),
                    &[0.5],
                ),
            ),
            (
                "degree",
                ask(
                    &cross(net(0.5, 1.0, true, 1.3, &Interval::from_f64)),
                    &form,
                    meters,
                    Parts::Each(4),
                    &[0.5],
                ),
            ),
            (
                "parts per span",
                ask(&base_net, &form, meters, Parts::Each(3), &[0.5]),
            ),
            (
                "parts by turn",
                ask(&base_net, &form, meters, Parts::ByTurn, &[0.5]),
            ),
            (
                "cuts",
                ask(&base_net, &form, meters, Parts::Each(4), &[0.6]),
            ),
            (
                "control",
                ask(
                    &cross(net(0.5, 1.0, false, 1.3f64.next_up(), &Interval::from_f64)),
                    &form,
                    meters,
                    Parts::Each(4),
                    &[0.5],
                ),
            ),
            (
                "certification",
                ask(
                    &cross(net(0.5, 1.0, false, 1.3, &|x| uncertified(x, x))),
                    &form,
                    meters,
                    Parts::Each(4),
                    &[0.5],
                ),
            ),
        ] {
            assert!(missed, "a changed {what} misses");
        }
        let (sin, cos) = (def(0.6), def(0.8));
        for locus in [
            Locus::Carrier,
            Locus::Nappe(crate::offset::Nappe::Opening),
            Locus::Nappe(crate::offset::Nappe::Mirror),
        ] {
            for radius in [def(0.0), def(0.5)] {
                let cone = Meters::Cone {
                    radius,
                    sin,
                    cos,
                    locus,
                };
                let missed = ask(&base_net, &form, cone, Parts::Each(4), &[0.5]);
                assert!(missed, "a cone's conversion on {locus:?} misses");
            }
        }
    }

    /// **Two readings whose operands have the same ends and other
    /// expressions share no round.** Over a box a leaning wall's axis
    /// turns with an angle, once a parameter's expression and once an
    /// opaque value of the same bracket. Every number stored of the two
    /// walls has the same ends, and the twin limb 2 forms of each in the
    /// scalar differs: its reference is a coordinate axis less its part
    /// along the wall's, which the angle enters more than once.
    /// Read after the first, the second is its own fresh reading. Red
    /// under a key of the operands' ends alone, which serves the second
    /// the first's hull, of a twin that is not its own.
    #[test]
    fn operands_with_equal_ends_and_other_expressions_share_no_round() {
        use geom_core::sym::{ParamSymbol, with_session};
        use geom_core::{Interval, Sym, SymBudget};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let ((fresh, first, after), _) = with_session(budget, || {
            let (lo, hi) = (0.5, 0.625);
            let over = Interval::from_bounds(lo, hi);
            let angle = Sym::param_over(ParamSymbol::new(0xc0), over, lo, hi);
            let blind = Sym::opaque(over);
            let n = |v: f64| <Sym<Interval> as Real>::from_f64(v);
            // The frame at one member, each number that turns with the
            // angle then read over the box.
            let (at, lean) = (0.55_f64, 0.3_f64);
            let member = geom::Frame::new(
                Point3::origin(),
                Vec3::new(at.sin() * lean.cos(), lean.sin(), at.cos() * lean.cos()),
                Vec3::new(at.cos(), 0.0, -at.sin()),
            )
            .fixture_at(Interval::from_f64);
            let key = |x: Interval| x.ends().map(|e| (e.lo().to_bits(), e.hi().to_bits()));
            let wall = |angle: Sym<Interval>| Surface::Cylinder {
                frame: member.fixture_at(|v| {
                    let (w, u, q) = (member.axis(), member.u_ref(), member.v_ref());
                    let (sin, cos) = (angle.sin(), angle.cos());
                    [
                        (w.x, sin * n(lean.cos())),
                        (w.z, cos * n(lean.cos())),
                        (u.x, cos),
                        (u.z, n(0.0) - sin),
                        (q.x, sin * n(-lean.sin())),
                        (q.z, cos * n(-lean.sin())),
                    ]
                    .into_iter()
                    .find(|&(number, _)| key(number) == key(v))
                    .map_or_else(
                        || n(geom_core::SpanLocate::middle(v).unwrap()),
                        |(_, turned)| turned,
                    )
                }),
                radius: geom::Radius::fixture(WALL, geom_core::Tol::witness())
                    .lifted(&geom_core::lift::Stated(&n)),
            };
            let (told, untold) = (wall(angle), wall(blind));
            let ends = |s: &Surface<Sym<Interval>>| {
                geom_core::scalar_map::numbers(s)
                    .iter()
                    .map(|x| x.ends().map(geom_core::Ends::pair))
                    .collect::<Vec<_>>()
            };
            assert_eq!(ends(&told), ends(&untold), "one key by the operands' ends");
            let (rim, _) = rim_at(1.25, n);
            // The numbers the reading states; its offset's node is
            // minted per reading.
            let reading = |s: &Surface<Sym<Interval>>| {
                let locus = crate::pcurve_cache::Limb2Locus::Face;
                limb2_offset_sup(&rim, (n(0.2), n(2.9)), s, locus, band)
                    .map(|r| format!("{} {:?} {:?}", r.upper(), r.size, r.uncleared))
                    .expect("a rim and a wall are read")
            };
            limb2_memo::clear();
            let fresh = reading(&untold);
            limb2_memo::clear();
            let first = reading(&told);
            (fresh, first, reading(&untold))
        });
        assert_ne!(fresh, first, "the two are read apart");
        assert_eq!(after, fresh, "the second reading is its own");
    }

    /// **A memo hit is the fresh compute, bit for bit, and every input
    /// the key holds misses when it changes.** The same rim against the
    /// same wall read cold (every round a miss), warm (every round a hit)
    /// and cold again after the memo is emptied render identically, `f64`
    /// bits included. Each key input then changed alone, after a warm
    /// read of the base, must miss: the carrier (a ulp wider), the
    /// surface (a ulp wider), the window, the band, the cuts (asked of
    /// the memo directly), and the decoration (an `Interval` radius with
    /// the base's ends that does not certify). And the one sharing the
    /// key allows: `Sym<Interval>` reads `Interval`'s rounds as hits, and
    /// its reading's `f64` fields are `Interval`'s. Red under a key that
    /// leaves out an input the round reads, or a memo that returns a
    /// neighbour's round.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn a_hit_is_the_fresh_compute_and_a_changed_input_misses() {
        use geom_core::{Interval, Sym};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = |radius: f64, wall: f64, window: (f64, f64), band: Band| {
            let (c, mut s) = rim(radius);
            if let Surface::Cylinder { ref mut radius, .. } = s {
                *radius = geom::Radius::fixture(wall, geom_core::Tol::witness());
            }
            format!(
                "{:?}",
                limb2_offset_sup(&c, window, &s, crate::pcurve_cache::Limb2Locus::Face, band)
            )
        };
        let base = || read(1.25, WALL, (0.2, 2.9), band);
        limb2_memo::clear();
        let (h0, m0) = limb2_memo::counts();
        let cold = base();
        let (h1, m1) = limb2_memo::counts();
        assert!(
            m1 > m0 && h1 == h0,
            "a cold read misses: {:?}",
            (h1 - h0, m1 - m0)
        );
        let warm = base();
        let (h2, m2) = limb2_memo::counts();
        assert!(
            h2 > h1 && m2 == m1,
            "a warm read hits: {:?}",
            (h2 - h1, m2 - m1)
        );
        assert_eq!(warm, cold, "a hit is the miss's bits");
        limb2_memo::clear();
        assert_eq!(base(), cold, "a recompute is the same bits");
        let misses = |what: &str, f: &dyn Fn()| {
            let _ = base();
            let (_, before) = limb2_memo::counts();
            f();
            let (_, after) = limb2_memo::counts();
            assert!(after > before, "a changed {what} misses");
        };
        misses("carrier", &|| {
            let _ = read(1.25f64.next_up(), WALL, (0.2, 2.9), band);
        });
        misses("surface", &|| {
            let _ = read(1.25, WALL.next_up(), (0.2, 2.9), band);
        });
        misses("window", &|| {
            let _ = read(1.25, WALL, (0.2, 2.8), band);
        });
        misses("band", &|| {
            let _ = read(1.25, WALL, (0.2, 2.9), Band::new(1e-10, 1e-9).unwrap());
        });
        let (c, s) = rim(1.25);
        let key = limb2_memo::Key::of(
            &limb2_memo::operands(&c, &s, Locus::Carrier),
            (0.2, 2.9),
            band,
        );
        let round = || -> super::limb2_memo::Round {
            Err(PcurveCertifyError::UnsupportedChart { chart: s.kind() })
        };
        let _ = limb2_memo::read(&key, Parts::Each(1), &[0.5], round);
        let (_, before) = limb2_memo::counts();
        let _ = limb2_memo::read(&key, Parts::Each(1), &[0.5], round);
        let _ = limb2_memo::read(&key, Parts::Each(1), &[0.6], round);
        let (_, after) = limb2_memo::counts();
        assert_eq!(after, before + 1, "the same cuts hit and changed cuts miss");
        // The decoration: the same ends, certified and not.
        let lift = Interval::from_f64;
        let iv = |radius: Interval| {
            let (c, s) = rim(1.25);
            let c = match c.fixture_at(geom_core::lift::Stated(lift)) {
                Curve3::Circle(k) => Curve3::Circle(geom::Circle::new(
                    k.frame(),
                    geom_core::Size::fixture(radius),
                )),
                _ => unreachable!(),
            };
            format!(
                "{:?}",
                limb2_offset_sup(
                    &c,
                    (lift(0.2), lift(2.9)),
                    &s.fixture_at(geom_core::lift::Stated(&lift)),
                    crate::pcurve_cache::Limb2Locus::Face,
                    band
                )
            )
        };
        let certified = lift(1.25);
        let _ = iv(certified);
        let (_, before) = limb2_memo::counts();
        let _ = iv(uncertified(1.25, 1.25));
        let (_, after) = limb2_memo::counts();
        assert!(after > before, "a changed decoration misses");
        // `Sym<Interval>` shares `Interval`'s rounds, and reads the same.
        let at_iv = iv(certified);
        let (hits, misses_before) = limb2_memo::counts();
        let sym = geom_core::sym::with_session(
            geom_core::SymBudget {
                max_terms: 64,
                max_degree: 8,
            },
            || {
                let lift = |x: f64| <Sym<Interval> as Real>::from_f64(x);
                let (c, s) = rim_at(1.25, lift);
                let read = limb2_offset_sup(
                    &c,
                    (lift(0.2), lift(2.9)),
                    &s,
                    crate::pcurve_cache::Limb2Locus::Face,
                    band,
                )
                .unwrap();
                (
                    read.upper().to_bits(),
                    read.size.width.to_bits(),
                    read.size.extent.to_bits(),
                )
            },
        )
        .0;
        let (hits_after, misses_after) = limb2_memo::counts();
        assert!(
            hits_after > hits && misses_after == misses_before,
            "Sym reads Interval's rounds"
        );
        let r = limb2_offset_sup(
            &rim(1.25).0.fixture_at(geom_core::lift::Stated(lift)),
            (lift(0.2), lift(2.9)),
            &rim(1.25).1.fixture_at(geom_core::lift::Stated(&lift)),
            crate::pcurve_cache::Limb2Locus::Face,
            band,
        )
        .unwrap();
        assert_eq!(
            sym,
            (
                r.upper().to_bits(),
                r.size.width.to_bits(),
                r.size.extent.to_bits()
            ),
            "{at_iv}"
        );
    }

    /// **A face's reading and a carrier's do not share a round**: on a
    /// cone the two loci read different conversions, so the second read
    /// of one spline against the cone, at the other locus, misses the
    /// memo, and a repeat of the first hits it.
    ///
    /// Red against: a round key that omits the locus.
    #[test]
    fn a_faces_and_a_carriers_reading_of_a_cone_are_two_rounds() {
        use super::Limb2Locus;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5_f64),
        ));
        let on = |z: f64| Point3::new(z * 0.5_f64.tan() + 1e-3, 0.0, z);
        let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ruling = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, vec![on(0.5), on(1.5)], vec![1.0; 2]).unwrap(),
        ));
        limb2_memo::clear();
        let read = |locus| limb2_offset_sup(&ruling, (0.0, 1.0), &cone, locus, band);
        let _ = read(Limb2Locus::Face);
        let (_, face) = limb2_memo::counts();
        let _ = read(Limb2Locus::Face);
        let (_, again) = limb2_memo::counts();
        assert_eq!(again, face, "a repeated face reading hits");
        let _ = read(Limb2Locus::Carrier);
        let (_, carrier) = limb2_memo::counts();
        assert!(
            carrier > again,
            "the carrier's reading misses: {face} {carrier}"
        );
    }

    /// What `read` answers by the rounds alone.
    fn by_rounds<R: core::fmt::Debug>(read: impl FnOnce() -> R) -> String {
        format!("{:?}", super::limb2_quick::without(read))
    }

    /// Whether two readings differ, asserting that `read` after `other` is
    /// `read` from an empty memo.
    fn differ_and_do_not_share(
        what: &str,
        read: impl Fn() -> String,
        other: impl Fn() -> String,
    ) -> bool {
        limb2_memo::clear();
        let fresh = read();
        limb2_memo::clear();
        let differ = other() != fresh;
        assert_eq!(read(), fresh, "{what}: a hit is the miss's bits");
        differ
    }

    /// **A carrier's frame is keyed with its stored third axis.** A frame
    /// turned by a rotation and the frame stated by the turned one's
    /// origin, axis and seam can store third axes a rounding apart, and
    /// the rounds read the stored one: a circle on the second, read after
    /// one on the first, reads what it reads alone. Red under a key that
    /// holds a frame's origin, axis and seam only.
    #[test]
    fn two_circles_apart_in_their_third_axis_share_no_round() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (_, wall) = rim(1.25);
        let base = geom::Frame::new(Point3::new(0.3, -0.2, 0.7), Vec3::unit_z(), Vec3::unit_x());
        let on = |f| Curve3::Circle(geom::Circle::new(f, geom_core::Size::fixture(1.25)));
        let read = |f| {
            by_rounds(|| limb2_offset_sup(&on(f), (0.2, 2.9), &wall, super::Limb2Locus::Face, band))
        };
        // Most turns' third axes agree, so the row takes the first that
        // moves the reading.
        let apart = (0..400).any(|i| {
            let a = f64::from(i);
            let axis = Vec3::new((a * 0.7).sin(), (a * 1.3).cos(), (a * 0.37).sin() + 0.2);
            let axis =
                geom_core::UnitVec3::new(axis, geom_core::test_support::StandIn::Reading, band)
                    .unwrap();
            let turned =
                base.moved(&geom_core::RigidMotion::rotation(axis, 0.1 + a * 0.0137).unwrap());
            let stated = geom::Frame::new(turned.origin(), turned.axis(), turned.u_ref());
            let states = |f: geom::Frame<f64>| {
                [f.axis(), f.u_ref()].map(|v| [v.x, v.y, v.z].map(f64::to_bits))
            };
            states(turned) == states(stated)
                && differ_and_do_not_share("third axis", || read(stated), || read(turned))
        });
        assert!(apart, "two frames that state the same and read apart");
    }

    /// **An uncertified scalar is keyed with its ends**: two write two keys,
    /// and a window's end and a spline's weight, each read after another
    /// that does not certify either, read what they read alone. Red under a
    /// key that writes every uncertified scalar as one word.
    #[test]
    fn two_uncertified_scalars_share_no_round() {
        use geom_core::scalar_map::Included;
        let lift = geom_core::Interval::from_f64;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (c, s) = rim_at(1.25, lift);
        let read = |c: &Curve3<_>, window| {
            by_rounds(|| limb2_offset_sup(c, window, &s, super::Limb2Locus::Face, band))
        };
        let window = |hi: f64| read(&c, (lift(0.2), uncertified(hi, hi)));
        differ_and_do_not_share("window", || window(2.9), || window(0.5));
        let written = |x: f64| {
            let mut words = crate::memo::Words::new();
            words.scalars(&[uncertified(x, x)]);
            words
        };
        assert_ne!(written(2.9), written(0.5), "two scalars, two keys");
        let spline = |weight: f64| {
            let control = [1.5, 4.0, 1.5, 1.5, 1.5];
            let control = control.map(|x| Point3::new(lift(x), lift(0.0), lift(0.5)));
            let mut weights = vec![lift(1.0); 5];
            // The mint refuses an uncertified weight, so a walk puts it in.
            let stand_in = 3.0;
            weights[1] = lift(stand_in);
            let on = geom_core::spline::Knots::from(knots(DOUBLE_KNOT)).included();
            let net = geom::NurbsCurve3::new(on, control.to_vec(), weights).unwrap();
            let net = net.fixture_at(|x: geom_core::Interval| {
                if geom_core::test_support::RawEnds::lo(x) == stand_in {
                    uncertified(weight, weight)
                } else {
                    x
                }
            });
            assert!(
                !net.held_weights()[1].is_certified(),
                "the weight is uncertified"
            );
            let c = Curve3::Nurbs(std::sync::Arc::new(net));
            read(&c, (lift(0.0), lift(1.0)))
        };
        differ_and_do_not_share("weight", || spline(2.0), || spline(1.0));
    }

    /// The words of the round over `window` against `locus` in `parts`
    /// cut at `cuts`: limb 2's whole memo key.
    fn words<T: geom_core::CertifiedBounds>(
        (c, s): (&Curve3<T>, &Surface<T>),
        window: (T, T),
        locus: Locus,
        band: Band,
        (parts, cuts): (Parts, &[f64]),
    ) -> crate::memo::Words {
        limb2_memo::Key::of(&limb2_memo::operands(c, s, locus), window, band).round(parts, cuts)
    }

    /// A map that moves the `at`th number it is handed up one ulp and
    /// keeps the others, and how many it was handed.
    fn nudge(at: usize, seen: &core::cell::Cell<usize>) -> impl Fn(f64) -> f64 + '_ {
        seen.set(0);
        move |x| {
            let i = seen.replace(seen.get() + 1);
            if i == at { x.next_up() } else { x }
        }
    }

    /// `named` and, beside it, itself with each number its walk visits
    /// moved up one ulp in turn.
    fn nudged<X>(
        (name, x): (&str, X),
        walk: impl Fn(&X, &dyn Fn(f64) -> f64) -> X,
    ) -> Vec<(String, X)> {
        let seen = core::cell::Cell::new(0);
        let mut out = Vec::new();
        for at in 0.. {
            let y = walk(&x, &nudge(at, &seen));
            if at >= seen.get() {
                break;
            }
            out.push((format!("{name}, its number {at}"), y));
        }
        assert!(!out.is_empty(), "{name}: no number moved");
        out.push((name.to_owned(), x));
        out
    }

    /// Knots and their degree: two vectors of five controls on one set of
    /// breakpoints, two of one degree that double one of the same two
    /// breaks, and one with no break.
    const DOUBLE_KNOT: (&[f64], usize) = (&[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2);
    const SIMPLE_KNOT: (&[f64], usize) = (&[0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3);
    const FIRST_DOUBLED: (&[f64], usize) = (&[0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 1.0, 1.0, 1.0], 2);
    const SECOND_DOUBLED: (&[f64], usize) = (&[0.0, 0.0, 0.0, 0.25, 0.5, 0.5, 1.0, 1.0, 1.0], 2);

    const LINE: (&[f64], usize) = (&[0.0, 0.0, 1.0, 1.0], 1);

    fn knots((knots, degree): (&[f64], usize)) -> geom_core::spline::KnotVector {
        geom_core::spline::KnotVector::clamped(knots.to_vec(), degree).unwrap()
    }

    /// Carriers that differ from one another in one thing each, with
    /// each number a carrier holds a ulp off.
    fn carriers() -> Vec<(String, Curve3<f64>)> {
        use geom_core::Size;
        use std::sync::Arc;
        let (o, z, x) = (Point3::new(0.3, -0.2, 0.7), Vec3::unit_z(), Vec3::unit_x());
        let size = Size::fixture;
        let net = |on| {
            let on = knots(on);
            let weights = vec![1.0; on.control_count()];
            let control = (0u8..).map(|i| Point3::new(f64::from(i), 1.25, 0.5));
            let control = control.take(weights.len()).collect();
            Curve3::Nurbs(Arc::new(
                geom::NurbsCurve3::new(on, control, weights).unwrap(),
            ))
        };
        let closed = |n: u32| {
            let points: Vec<_> = (0..n)
                .map(|i| {
                    let a = core::f64::consts::TAU * f64::from(i) / f64::from(n);
                    Point3::new(a.cos(), 0.5 * a.sin(), 0.1)
                })
                .collect();
            geom::PeriodicNurbs3::interpolate(&points).unwrap()
        };
        let ellipse = |u, v| Curve3::ellipse(o, z, size(u), size(v), x).unwrap();
        [
            ("circle", Curve3::circle(o, z, size(1.25), x)),
            ("ellipse", ellipse(1.25, 0.5)),
            ("ellipse, its semi-axes swapped", ellipse(0.5, 1.25)),
            (
                "ellipse held at its anchor",
                Curve3::ellipse_anchored(o, z, x, (size(1.25), size(0.5))).unwrap(),
            ),
            (
                "spiric",
                Curve3::Spiric {
                    frame: geom::Frame::new(o, z, x),
                    ring: geom::RingTorus::fixture(1.25, 0.5, geom_core::Tol::witness()),
                    offset: 0.1,
                },
            ),
            (
                "line",
                Curve3::Line(geom::Line {
                    origin: o,
                    dir: geom_core::UnitVec3::exact_x(),
                }),
            ),
            ("quadratic net", net(DOUBLE_KNOT)),
            ("cubic net of the quadratic's numbers", net(SIMPLE_KNOT)),
            ("net doubled at its first break", net(FIRST_DOUBLED)),
            ("net doubled at its second", net(SECOND_DOUBLED)),
            ("closed", Curve3::Periodic(Arc::new(closed(6)))),
            (
                "closed, run back",
                Curve3::Periodic(Arc::new(closed(6).reversed())),
            ),
            (
                "closed, opened",
                Curve3::Nurbs(Arc::new(closed(6).whole_loop().clone())),
            ),
            (
                "closed on more knots",
                Curve3::Periodic(Arc::new(closed(7))),
            ),
        ]
        .into_iter()
        .flat_map(|named| nudged(named, |c, f| c.fixture_at(geom_core::lift::Stated(f))))
        .collect()
    }

    /// [`carriers`]' surfaces.
    fn surfaces() -> Vec<(String, Surface<f64>)> {
        use geom::{ApproxWindow, BlendForm, NormalSide};
        use geom_core::Tol;
        use std::sync::Arc;
        let frame = geom::Frame::new(Point3::new(0.3, -0.2, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let net = |u, v| {
            let (u, v) = (knots(u), knots(v));
            let (rows, columns) = (u.control_count(), v.control_count());
            let at = |i: usize| f64::from(u32::try_from(i).unwrap());
            let control = (0..rows * columns).map(|i| Point3::new(at(i), 0.5, 1.0));
            let weights = vec![1.0; rows * columns];
            Arc::new(geom::NurbsSurface::new(u, v, control.collect(), weights).unwrap())
        };
        // The fit and the base hold one set of numbers on either of the
        // two structures.
        let approx = |base, fit, (u, v)| {
            Surface::Approx(Arc::new(geom::ApproxSurface::new(geom::SurfaceSpec {
                description: geom::SurfaceDescription::Offset {
                    base: net(base, LINE),
                    d: 0.25,
                },
                fit: (*net(fit, LINE)).clone(),
                window: ApproxWindow { u, v },
            })))
        };
        let (long, short) = ((0.0, 1.0), (0.0, 0.5));
        let radius = geom::Radius::fixture(0.5, Tol::witness());
        let spindle = |major| Surface::Spindle {
            frame,
            sheet: geom::SpindleSheet::fixture(major, 1.25, Tol::witness()),
        };
        let (round, ball) = (
            Surface::Cylinder { frame, radius },
            Surface::Sphere { frame, radius },
        );
        let blend = |form, side, surface: Surface<f64>| {
            let floor = Surface::Plane { frame };
            let supports = [(floor, NormalSide::Along), (surface, side)]
                .map(|(surface, side)| geom::BlendSupport { surface, side });
            Surface::Approx(Arc::new(geom::ApproxSurface::new(geom::SurfaceSpec {
                description: geom::SurfaceDescription::Blend(Arc::new(geom::BlendDescription {
                    form,
                    supports,
                    length: 0.25,
                    witness: Point3::new(1.0, 0.0, 0.25),
                })),
                fit: (*net(LINE, LINE)).clone(),
                window: ApproxWindow {
                    u: (0.0, 1.0),
                    v: (0.0, 1.0),
                },
            })))
        };
        [
            ("plane", Surface::Plane { frame }),
            ("cylinder", Surface::Cylinder { frame, radius }),
            (
                "cone of the cylinder's numbers",
                Surface::Cone(geom::Cone::at_apex(
                    frame,
                    geom::ConeSlope::fixture_half_angle(0.5),
                )),
            ),
            ("sphere", Surface::Sphere { frame, radius }),
            (
                "torus",
                Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(1.25, 0.5, Tol::witness()),
                },
            ),
            ("spindle", spindle(0.5)),
            ("spindle's other sheet", spindle(-0.5)),
            ("net", Surface::Nurbs(net(DOUBLE_KNOT, SIMPLE_KNOT))),
            (
                "net, swapped",
                Surface::Nurbs(net(SIMPLE_KNOT, DOUBLE_KNOT)),
            ),
            (
                "net, its v changed",
                Surface::Nurbs(net(DOUBLE_KNOT, DOUBLE_KNOT)),
            ),
            (
                "net, its u changed",
                Surface::Nurbs(net(SIMPLE_KNOT, SIMPLE_KNOT)),
            ),
            ("wide net", Surface::Nurbs(net(LINE, SIMPLE_KNOT))),
            ("tall net", Surface::Nurbs(net(SIMPLE_KNOT, LINE))),
            (
                "approximation",
                approx(DOUBLE_KNOT, SIMPLE_KNOT, (long, short)),
            ),
            (
                "approximation, its base changed",
                approx(SIMPLE_KNOT, SIMPLE_KNOT, (long, short)),
            ),
            (
                "approximation, its fit changed",
                approx(DOUBLE_KNOT, DOUBLE_KNOT, (long, short)),
            ),
            (
                "approximation, its window swapped",
                approx(DOUBLE_KNOT, SIMPLE_KNOT, (short, long)),
            ),
            (
                "blend",
                blend(BlendForm::Ball, NormalSide::Along, round.clone()),
            ),
            (
                "blend, the chamfer",
                blend(BlendForm::Chamfer, NormalSide::Along, round.clone()),
            ),
            (
                "blend, the other side",
                blend(BlendForm::Ball, NormalSide::Against, round),
            ),
            (
                "blend, on a sphere of the cylinder's numbers",
                blend(BlendForm::Ball, NormalSide::Along, ball),
            ),
        ]
        .into_iter()
        .flat_map(|named| nudged(named, |s, f| s.fixture_at(geom_core::lift::Stated(f))))
        .collect()
    }

    /// A key per input, no two inputs the same: see
    /// [`inputs_that_differ_in_one_thing_have_keys_of_their_own`].
    fn family() -> Vec<(String, crate::memo::Words)> {
        use geom_core::Interval;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let window = (0.2, 2.9);
        let at = (Parts::Each(1), &[0.5, 0.6][..]);
        let (c, s) = rim(1.25);
        let whole = Locus::Carrier;
        let mut family = Vec::new();
        let mut keyed = |name: String, key| family.push((name, key));
        for (name, c) in carriers() {
            keyed(name, words((&c, &s), window, whole, band, at));
        }
        for (name, s) in surfaces() {
            keyed(name, words((&c, &s), window, whole, band, at));
        }
        for z in [0.0, -0.0] {
            let c = Curve3::circle(
                Point3::new(0.3, -0.2, z),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.25),
                Vec3::unit_x(),
            );
            let key = words((&c, &s), window, whole, band, at);
            keyed(format!("circle at {z:?}"), key);
        }
        let base = (&c, &s);
        for window in [(0.2f64.next_up(), 2.9), (0.2, 2.9f64.next_up()), (2.9, 0.2)] {
            let key = words(base, window, whole, band, at);
            keyed(format!("window {window:?}"), key);
        }
        for nappe in [crate::offset::Nappe::Opening, crate::offset::Nappe::Mirror] {
            let key = words(base, window, Locus::Nappe(nappe), band, at);
            keyed(format!("locus {nappe:?}"), key);
        }
        for (zero, escalate) in [(1e-9f64.next_up(), 1e-8), (1e-9, 1e-8f64.next_up())] {
            let band = Band::new(zero, escalate).unwrap();
            let key = words(base, window, whole, band, at);
            keyed(format!("band {band:?}"), key);
        }
        for parts in [Parts::Each(2), Parts::ByTurn] {
            let key = words(base, window, whole, band, (parts, at.1));
            keyed(format!("{parts:?}"), key);
        }
        for cuts in [
            &[][..],
            &[0.5],
            &[0.6],
            &[0.5, 0.6f64.next_up()],
            &[0.5, 0.6, 0.6],
        ] {
            let key = words(base, window, whole, band, (at.0, cuts));
            keyed(format!("cuts {cuts:?}"), key);
        }
        // The rim at `Interval`: the witness kind alone, then each end of
        // a bracket alone, and a bracket that does not certify.
        let lift = Interval::from_f64;
        let (_, s) = rim_at(1.25, lift);
        let up = 1.25f64.next_up();
        for (name, radius) in [
            ("a point", lift(1.25)),
            ("its upper end", Interval::from_bounds(1.25, up)),
            (
                "its lower end",
                Interval::from_bounds(1.25f64.next_down(), 1.25),
            ),
            ("uncertified", uncertified(1.25, up)),
            ("uncertified at a point", uncertified(1.25, 1.25)),
        ] {
            let c = Curve3::circle(
                Point3::new(lift(0.3), lift(-0.2), lift(0.7)),
                Vec3::unit_z(),
                geom_core::Size::fixture(radius),
                Vec3::unit_x(),
            );
            let window = (lift(window.0), lift(window.1));
            let key = words((&c, &s), window, whole, band, at);
            keyed(format!("Interval radius, {name}"), key);
        }
        family
    }

    /// **Two inputs that differ have two keys, and one input has one.**
    /// A family of inputs, each differing from the base or from a
    /// neighbour in one thing: every number each kind of carrier and
    /// surface holds, a ulp off; a surface kind on another's numbers; a
    /// zero's sign; an ellipse's point its centre or its anchor; a
    /// sheet's side; one net's numbers on two knot structures, in either
    /// direction, with another break doubled, and with its two sizes
    /// swapped; a loop closed, run back and opened; an approximation's
    /// fit, base, offset and window; the window, the locus, the band, the
    /// parts, the cuts; the witness kind, each end of a bracket, and its
    /// certification. No two keys agree; and the family built again, from
    /// inputs that share no allocation with the first, has the same keys.
    ///
    /// Red under a key that leaves out any one of them. A carrier's kind
    /// is not pinned: no two kinds hold as many numbers.
    #[test]
    fn inputs_that_differ_in_one_thing_have_keys_of_their_own() {
        let mut named = std::collections::HashMap::new();
        let (first, again) = (family(), family());
        assert_eq!(first, again, "equal inputs' keys agree");
        for (name, key) in first {
            let other = named.insert(key, name.clone());
            assert_eq!(other, None, "one key for `{name}` and another input");
        }
    }
}

/// Limb 2's first reading (`limb2_quick`): a span hit is the miss's
/// bits, every input its key holds misses when it changes, the window
/// is not one of them, a span past the window's ends is read within
/// them where the carrier has no net past them, and a reading that does
/// not clear leaves the rounds' verdict as it was.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod limb2_quick_rows {
    use super::{limb2_memo, limb2_offset_sup, limb2_quick, projected};
    use geom::{Curve3, Surface};
    use geom_core::{Band, Point3, Real, Vec3};

    fn rim(radius: f64, wall: f64) -> (Curve3<f64>, Surface<f64>) {
        rim_at(radius, wall, |x| x)
    }

    /// [`rim`] minted at the scalar `lift` reads its numbers at: no read
    /// carries a frame into `Sym`, so a row there mints its own.
    fn rim_at<T: Real>(radius: f64, wall: f64, lift: impl Fn(f64) -> T) -> (Curve3<T>, Surface<T>) {
        let p = |x: f64, y: f64, z: f64| Point3::new(lift(x), lift(y), lift(z));
        let v = |x: f64, y: f64, z: f64| Vec3::new(lift(x), lift(y), lift(z));
        (
            Curve3::circle(
                p(0.3, -0.2, 0.7),
                v(0.0, 0.0, 1.0),
                geom_core::Size::fixture(lift(radius)),
                v(1.0, 0.0, 0.0),
            ),
            Surface::Cylinder {
                frame: geom::Frame::new(p(0.3, -0.2, 0.0), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0)),
                radius: geom::Radius::fixture(wall, geom_core::Tol::witness())
                    .lifted(&geom_core::lift::Stated(&lift)),
            },
        )
    }

    /// The reading's bits, `f64` fields included.
    fn bits(read: &Result<projected::OffsetRead, super::PcurveCertifyError>) -> String {
        match read {
            Ok(r) => format!(
                "{:?} {:x} {:x} {:x}",
                r.offset,
                r.upper().to_bits(),
                r.size.width.to_bits(),
                r.size.extent.to_bits()
            ),
            Err(e) => format!("{e:?}"),
        }
    }

    /// **A span hit is the fresh compute, and only the window is shared.**
    /// A rim against its wall read cold, warm and cold again after the
    /// memo is emptied reads the same bits, and passes without a round.
    /// A second window over the same rim reads every span as a hit (the
    /// spans are dyadic, so a window is not in their key), while a
    /// carrier or a surface a ulp off, or a radius with the same ends
    /// that does not certify, misses. `Sym<Interval>` reads
    /// `Interval`'s spans and the same `f64` fields. Red under a key
    /// that leaves out an input a span reads, or one that holds the
    /// window.
    #[test]
    fn a_span_hit_is_the_fresh_compute_and_a_window_shares_its_spans() {
        use geom_core::spline::SpanLocate as _;
        use geom_core::{Interval, Sym};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = |radius: f64, wall: f64, window: (f64, f64)| {
            let (c, s) = rim(radius, wall);
            bits(&limb2_offset_sup(
                &c,
                window,
                &s,
                crate::pcurve_cache::Limb2Locus::Face,
                band,
            ))
        };
        limb2_quick::clear();
        let rounds_before = limb2_memo::counts();
        let (h0, m0) = limb2_quick::counts();
        let cold = read(1.25, 1.25, (0.2, 2.9));
        let (h1, m1) = limb2_quick::counts();
        assert!(m1 > m0 && h1 == h0, "a cold read computes its spans");
        assert!(cold.starts_with("Bound("), "the rim clears: {cold}");
        assert_eq!(
            limb2_memo::counts(),
            rounds_before,
            "a reading that clears asks no round"
        );
        let warm = read(1.25, 1.25, (0.2, 2.9));
        let (h2, m2) = limb2_quick::counts();
        assert!(h2 > h1 && m2 == m1, "a warm read hits");
        assert_eq!(warm, cold, "a hit is the miss's bits");
        limb2_quick::clear();
        assert_eq!(
            read(1.25, 1.25, (0.2, 2.9)),
            cold,
            "a recompute is the same bits"
        );
        let (_, before) = limb2_quick::counts();
        let _ = read(1.25, 1.25, (0.3, 2.7));
        assert_eq!(
            limb2_quick::counts().1,
            before,
            "another window over the same rim reads the same spans"
        );
        let misses = |what: &str, f: &dyn Fn()| {
            let (_, before) = limb2_quick::counts();
            f();
            assert!(limb2_quick::counts().1 > before, "a changed {what} misses");
        };
        misses("carrier", &|| {
            let _ = read(1.25f64.next_up(), 1.25, (0.2, 2.9));
        });
        misses("surface", &|| {
            let _ = read(1.25, 1.25f64.next_up(), (0.2, 2.9));
        });
        let lift = Interval::from_f64;
        let iv = |radius: Interval| {
            let (c, s) = rim(1.25, 1.25);
            let Curve3::Circle(k) = c.fixture_at(geom_core::lift::Stated(lift)) else {
                unreachable!()
            };
            let c = Curve3::Circle(geom::Circle::new(
                k.frame(),
                geom_core::Size::fixture(radius),
            ));
            bits(&limb2_offset_sup(
                &c,
                (lift(0.2), lift(2.9)),
                &s.fixture_at(geom_core::lift::Stated(&lift)),
                crate::pcurve_cache::Limb2Locus::Face,
                band,
            ))
        };
        let uncertified = Interval::from_bounds(-1.0, 1.5625)
            .sqrt()
            .clip_to(1.25, 1.25);
        assert!(!uncertified.is_certified());
        let at_iv = iv(lift(1.25));
        misses("decoration", &|| {
            let _ = iv(uncertified);
        });
        let (_, before) = limb2_quick::counts();
        let sym = geom_core::sym::with_session(
            geom_core::SymBudget {
                max_terms: 64,
                max_degree: 8,
            },
            || {
                let lift = |x: f64| <Sym<Interval> as Real>::from_f64(x);
                let (c, s) = rim_at(1.25, 1.25, lift);
                let r = limb2_offset_sup(
                    &c,
                    (lift(0.2), lift(2.9)),
                    &s,
                    crate::pcurve_cache::Limb2Locus::Face,
                    band,
                )
                .unwrap();
                (
                    r.upper().to_bits(),
                    r.size.width.to_bits(),
                    r.size.extent.to_bits(),
                )
            },
        )
        .0;
        assert_eq!(
            limb2_quick::counts().1,
            before,
            "Sym reads Interval's spans"
        );
        let r = limb2_offset_sup(
            &rim(1.25, 1.25).0.fixture_at(geom_core::lift::Stated(lift)),
            (lift(0.2), lift(2.9)),
            &rim(1.25, 1.25).1.fixture_at(geom_core::lift::Stated(&lift)),
            crate::pcurve_cache::Limb2Locus::Face,
            band,
        )
        .unwrap();
        assert_eq!(
            sym,
            (
                r.upper().to_bits(),
                r.size.width.to_bits(),
                r.size.extent.to_bits()
            ),
            "{at_iv}"
        );
    }

    /// **A span past the window's ends is read within them where the
    /// carrier has none past them.** A spiric section of a torus whose
    /// oval ends at `cos t = −0.4` (`t ≈ ±1.98`), over `[0.1, 1.9]`: the
    /// quarter-turn span `[π/2, π]` reaches past the oval's end, where
    /// the square root's argument is negative and the span has no net,
    /// so it is read again as `[π/2, 1.9]`. The first reading clears
    /// against both operands, and no round is asked. Red under a first
    /// reading that gives up on a span past the window, or one that
    /// passes on a net it could not certify.
    #[test]
    fn a_span_past_the_window_is_read_within_it_where_the_carrier_ends() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (axis, u_ref) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let center = Point3::new(0.4, -0.3, 0.2);
        let carrier_frame = geom::Frame::new(center, axis, u_ref);
        let spiric = Curve3::Spiric {
            frame: carrier_frame,
            ring: geom::RingTorus::fixture(1.0, 0.5, geom_core::Tol::witness()),
            offset: 0.8,
        };
        let torus = Surface::Torus {
            frame: carrier_frame,
            ring: geom::RingTorus::fixture(1.0, 0.5, geom_core::Tol::witness()),
        };
        let plane = Surface::Plane {
            frame: geom::Frame::new(center + u_ref * 0.8, u_ref, axis.cross(u_ref)),
        };
        assert!(
            crate::carrier_net::carrier_net(&spiric, (0.0, 3.0), &[]).is_err(),
            "the spiric has no net past its oval's end"
        );
        limb2_quick::clear();
        let rounds = limb2_memo::counts();
        for operand in [&torus, &plane] {
            let read = limb2_offset_sup(
                &spiric,
                (0.1, 1.9),
                operand,
                crate::pcurve_cache::Limb2Locus::Face,
                band,
            )
            .unwrap();
            assert!(
                matches!(read.offset, projected::Offset::Bound(..)) && read.upper() <= band.zero(),
                "{:?}: the spiric clears: {:?}",
                operand.kind(),
                read.offset
            );
        }
        assert_eq!(limb2_memo::counts(), rounds, "the first reading decided it");
    }

    /// **A first reading that does not clear leaves the rounds'
    /// verdict, bit for bit.** A rim a micron off its wall, at a
    /// nanometre band: limb 2's reading asks the rounds, is a measured
    /// miss, and is the reading limb 2 gives with the first reading not
    /// taken, `f64` fields included (the rounds' memo emptied between,
    /// so each computes). Red under a first reading that passes or
    /// refuses on its own, or leaves any trace in the reading.
    #[test]
    fn a_reading_that_does_not_clear_is_the_rounds() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (c, s) = rim(1.25 + 1e-6, 1.25);
        limb2_memo::clear();
        let (_, misses) = limb2_memo::counts();
        let read = limb2_offset_sup(
            &c,
            (0.2, 2.9),
            &s,
            crate::pcurve_cache::Limb2Locus::Face,
            band,
        );
        assert!(limb2_memo::counts().1 > misses, "the rounds are asked");
        assert!(
            matches!(
                read,
                Ok(projected::OffsetRead {
                    offset: projected::Offset::Miss { .. },
                    ..
                })
            ),
            "a micron off is a measured miss: {}",
            bits(&read)
        );
        limb2_memo::clear();
        let alone = limb2_quick::without(|| {
            limb2_offset_sup(
                &c,
                (0.2, 2.9),
                &s,
                crate::pcurve_cache::Limb2Locus::Face,
                band,
            )
        });
        assert_eq!(bits(&read), bits(&alone), "the rounds' reading");
    }

    /// **A covering has no gap.** Parts over `[lo, hi]` cover it when,
    /// sorted, the first starts at or before `lo`, each next starts at
    /// the bits the one before ends at, and the last ends at or past
    /// `hi`: any order of a partition passes, reaching past either end
    /// passes, and a gap, an overlap, a part short of either end, or no
    /// part at all does not. Red under a covering that reads a gap as
    /// the part before it.
    #[test]
    fn a_covering_has_no_gap() {
        let parts = |r: &[(f64, f64)]| r.iter().map(|&x| limb2_quick::part_over(x)).collect();
        let covers = |r: &[(f64, f64)], d| limb2_quick::covering(parts(r), d).is_some();
        let d = (0.1, 0.9);
        assert!(covers(&[(0.5, 1.0), (0.0, 0.25), (0.25, 0.5)], d));
        assert!(covers(&[(0.1, 0.9)], d));
        assert!(covers(&[(-2.0, 0.5), (0.5, 3.0)], d));
        assert!(!covers(&[(0.0, 0.25), (0.5, 1.0)], d), "a gap");
        assert!(
            !covers(&[(0.0, 0.25), (0.25f64.next_up(), 1.0)], d),
            "a gap of a ulp"
        );
        assert!(!covers(&[(0.0, 0.6), (0.5, 1.0)], d), "an overlap");
        assert!(!covers(&[(0.2, 1.0)], d), "short of the lower end");
        assert!(!covers(&[(0.0, 0.8)], d), "short of the upper end");
        assert!(!covers(&[], d), "no part");
    }

    /// **Every pass bounds the true deviation.** A unit circle about `ẑ`
    /// against the plane `y = 1` it touches at `t = π/2`, where its
    /// deviation is `1 − cos s = 2·sin²(s/2)` at `s = t − π/2`. Over
    /// windows `[π/2 + s₀, π/2 + s₁]`, symmetric and lopsided either way,
    /// some under the band's `1e-9` throughout and some reaching past it
    /// at one end only, every `Bound` limb 2 reads is at least the
    /// window's true greatest deviation, and the symmetric windows under
    /// the band pass in the first reading. Red under a first reading that
    /// passes without reading a piece of the window: keeping one half of
    /// each halving, say, passes the lopsided windows on the half that
    /// clears.
    #[test]
    fn every_pass_bounds_the_true_deviation() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let deviation = |s: f64| 2.0 * (s / 2.0).sin().powi(2);
        let quarter = core::f64::consts::FRAC_PI_2;
        let ends = [1e-5, 2e-5, 3e-5, 6e-5, 1e-4];
        let (mut passes, mut first) = (0, 0);
        for &lo in &ends {
            for &hi in &ends {
                let window = (quarter - lo, quarter + hi);
                let truth = deviation(lo).max(deviation(hi));
                let (_, misses) = limb2_memo::counts();
                let read = limb2_offset_sup(
                    &circle,
                    window,
                    &plane,
                    crate::pcurve_cache::Limb2Locus::Face,
                    band,
                )
                .unwrap();
                if let projected::Offset::Bound(b, _) = read.offset {
                    passes += 1;
                    if limb2_memo::counts().1 == misses {
                        first += 1;
                    }
                    assert!(
                        b >= truth * (1.0 - 1e-9),
                        "[π/2 − {lo}, π/2 + {hi}]: a pass at {} under the true {truth}",
                        b
                    );
                }
                if lo == hi && truth < 0.5e-9 {
                    assert!(
                        matches!(read.offset, projected::Offset::Bound(..)),
                        "[π/2 ± {lo}]: under the band, a pass"
                    );
                }
            }
        }
        assert!(
            first > 0,
            "the first reading passes some window ({passes} passes)"
        );
    }

    /// **No piece of the window goes unread** (dual review of PR 5885,
    /// R1). A circle of radius 0.2 about `ẑ` against the plane
    /// `y = 0.5e-9`, at the band `(1e-9, 1e-8)`, over the window
    /// `[−5e-9, 1e-10]`: the carrier's deviation reaches `1.5e-9` at the
    /// window's lower end, so no bound below the band holds there. The
    /// clipped piece `[−5e-9, 0]` stays whole down to the deepest level,
    /// where it cannot be halved: the first reading ends there rather
    /// than passing on `[0, 1e-10]` alone. At `f64` and at `Interval`
    /// limb 2's reading is the rounds' alone, bit for bit, and a
    /// measured miss. Red under a first reading that drops a span it
    /// cannot halve, or passes on parts with a gap between them.
    #[test]
    fn a_window_piece_no_span_reads_ends_the_first_reading() {
        use geom_core::Interval;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(0.2),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.5e-9, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let window = (-5e-9, 1e-10);
        let miss = |what: &str, read: &str| {
            assert!(read.starts_with("Miss"), "{what}: a measured miss: {read}");
        };
        limb2_memo::clear();
        let read = bits(&limb2_offset_sup(
            &circle,
            window,
            &plane,
            crate::pcurve_cache::Limb2Locus::Face,
            band,
        ));
        limb2_memo::clear();
        let alone = bits(&limb2_quick::without(|| {
            limb2_offset_sup(
                &circle,
                window,
                &plane,
                crate::pcurve_cache::Limb2Locus::Face,
                band,
            )
        }));
        assert_eq!(read, alone, "f64: the rounds' reading");
        miss("f64", &read);
        let lift = Interval::from_f64;
        let (c, p) = (
            circle.fixture_at(geom_core::lift::Stated(lift)),
            plane.fixture_at(geom_core::lift::Stated(&lift)),
        );
        let w = (lift(window.0), lift(window.1));
        limb2_memo::clear();
        let read = bits(&limb2_offset_sup(
            &c,
            w,
            &p,
            crate::pcurve_cache::Limb2Locus::Face,
            band,
        ));
        limb2_memo::clear();
        let alone = bits(&limb2_quick::without(|| {
            limb2_offset_sup(&c, w, &p, crate::pcurve_cache::Limb2Locus::Face, band)
        }));
        assert_eq!(read, alone, "Interval: the rounds' reading");
        miss("Interval", &read);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod cylinder_rim_rows {
    use super::{Axial, cylinder_rim_axial};
    use geom_core::interval::Interval;
    use geom_core::predicate::Band;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Decide, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness tolerance has a band")
    }

    fn iv(lo: f64, hi: f64) -> Interval {
        Interval::from_bounds(lo, hi)
    }

    fn bits(x: Interval) -> (f64, f64) {
        (x.lo(), x.hi())
    }

    /// The gate's reading, and the Zero it noted.
    type Read<T> = (
        Result<(T, T, Axial), geom_core::Indeterminate>,
        Option<geom_core::MarginDiag>,
    );

    /// [`cylinder_rim_axial`], its Zero noted or not.
    fn read<T: Decide>(a: T, b: T) -> Read<T> {
        let mut zero = None;
        let read = cylinder_rim_axial(a, b, band(), &mut zero);
        (read, zero)
    }

    /// **A rim's axial terms are zero exactly where their sup is decided
    /// `Zero`, at every scalar** ([`cylinder_rim_axial`]), and that Zero
    /// is noted. Red if the decision is lax (an amplitude past the band
    /// zeroed), if the rim is not decided at `Interval` (an enclosure of
    /// zero kept), if it is not decided at `f64` (a rounding off zero
    /// kept: the section circle of a fillet strip on an outline turned
    /// off the axes, `−6.9e−18`), or if a reading in band is folded into
    /// either answer.
    #[test]
    fn a_rims_axial_terms_are_zeroed_where_their_sup_is_decided_zero_at_every_scalar() {
        let rounding = iv(-1e-17, 1e-17);
        let zero = iv(0.0, 0.0);
        let (Ok((a, b, axial)), noted) = read(rounding, zero) else {
            panic!("a rim's rounding at Interval is decided");
        };
        assert_eq!(
            axial,
            Axial::Dropped,
            "a rim's rounding at Interval is dropped"
        );
        assert!(noted.is_some(), "a rim's Zero at Interval is noted");
        assert_eq!(
            (bits(a), bits(b)),
            ((0.0, 0.0), (0.0, 0.0)),
            "a rim's rounding at Interval"
        );
        let off = iv(1e-17, 2e-17);
        let (Ok((a, b, _)), _) = read(rounding, off) else {
            panic!("an enclosure off zero, within the band, is decided");
        };
        assert_eq!(
            (bits(a), bits(b)),
            ((0.0, 0.0), (0.0, 0.0)),
            "an enclosure off zero, within the band"
        );
        let wide = iv(1e-3, 2e-3);
        let (Ok((a, _, axial)), noted) = read(wide, zero) else {
            panic!("an amplitude past the band is decided");
        };
        assert_eq!(
            axial,
            Axial::Tilted,
            "an amplitude past the band is not dropped"
        );
        assert!(noted.is_none(), "a tilt notes no Zero");
        assert_eq!(bits(a), bits(wide), "an amplitude past the band is kept");
        let straddle = iv(-1e-3, 1e-3);
        assert!(
            read(straddle, zero).0.is_err(),
            "an enclosure straddling the band is the question, not a tilt"
        );
        assert_eq!(
            read(-6.938893903907228e-18_f64, 0.0).0.ok(),
            Some((0.0, 0.0, Axial::Dropped)),
            "a rim's rounding at f64"
        );
        assert_eq!(
            read(0.0_f64, 1e-17).0.ok(),
            Some((0.0, 0.0, Axial::Dropped)),
            "a rim's rounding at f64, in the sin term"
        );
        let (exact, noted) = read(0.0_f64, 0.0);
        assert_eq!(
            exact.ok(),
            Some((0.0, 0.0, Axial::Section)),
            "an exact rim is a section, nothing dropped"
        );
        assert!(noted.is_some(), "an exact rim's Zero is noted");
        assert_eq!(
            read(1e-3_f64, 0.0).0.ok(),
            Some((1e-3, 0.0, Axial::Tilted)),
            "at f64 an amplitude past the band is kept"
        );
        let eps = Tol::witness().eps();
        assert_eq!(
            read(0.49 * eps, 0.0_f64).0.ok(),
            Some((0.0, 0.0, Axial::Dropped)),
            "a drift under half of ε is dropped"
        );
        assert!(
            read(0.51 * eps, 0.0_f64).0.is_err(),
            "one past it would leave the image's own rounding less than half"
        );
        assert!(
            read(3.0 * eps, 0.0_f64).0.is_err(),
            "at f64 an amplitude in band is the question"
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod general_arm_rows {
    use super::{PcurveCheck, envelope_verdict};
    use geom_core::{Band, Held, Tol};

    /// **A builder that mints a general arm from a check in a variable
    /// refuses the incidence check** (`general`): `envelope_verdict`,
    /// handed `ChartIncidence` and a definite envelope, panics rather
    /// than mint `ResidualExceeded { check: ChartIncidence, .. }`, which
    /// `IncidenceRead::of` would not read as an incidence refusal.
    #[test]
    #[should_panic(expected = "an incidence refusal minted as a general arm")]
    fn a_general_arm_minted_with_the_incidence_check_panics() {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let unmeasured = ((0.0, 0.0), || 0.0);
        let one = Held::<f64>::bound(1.0);
        let _ = envelope_verdict(one, unmeasured, band, || PcurveCheck::ChartIncidence);
    }
}

/// A row's certificate is read by its support and only by it.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod row_support_rows {
    use std::sync::Arc;

    use geom::{Curve3, NurbsCurve2, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point2, Point3, Vec3};

    use super::{Pcurve, PcurveCache, RowSupport};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The ruled wall of the seam-class rows (`tests::ruled_wall`): its
    /// `u = 0` column is the unit ruling `(1,0,0)`–`(1,0,1)`.
    fn wall() -> Surface<f64> {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 1.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(1.0, 1.0, 1.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 1.0),
        ];
        Surface::Nurbs(Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0, 1.0, w, w, 1.0, 1.0]).unwrap(),
        ))
    }

    /// The wall's ruling at `u = 0`, its origin `y` off it.
    fn line(y: f64) -> Curve3<f64> {
        Curve3::Line(geom::Line {
            origin: Point3::new(1.0, y, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        })
    }

    /// **A row reads its own support and misses each input changed
    /// alone**: an iso row of a ruled wall's `u = 0` column reads where
    /// carrier, surface and band are its own, and through a door held or
    /// not (its check 4 reads no fitted door); the carrier a ulp off,
    /// another allocation of the wall (a spline surface is compared by
    /// allocation) and another band each miss; `restated` on its own
    /// support returns its own certificate.
    /// A fitted image's support misses where the door is held one way
    /// and asked the other. Red under a support compare that leaves out
    /// an input the checks read.
    #[test]
    fn a_row_reads_its_own_support_and_misses_each_changed_input() {
        let ulp = f64::from_bits(1);
        let iso = Pcurve::IsoLine {
            line: crate::ChartLine::column(0.0),
            at0: 0.0,
            rate: 1.0,
        };
        let surface = wall();
        let cache = PcurveCache::certify(iso, 0.0, 1.0, &line(0.0), &surface, band())
            .expect("the ruling on its column certifies");
        let held = |c: &Curve3<f64>, s: &Surface<f64>, b: Band, fitted: bool| {
            cache.held_for(&cache.certified, c, s, b, fitted).is_some()
        };
        assert!(held(&line(0.0), &surface, band(), false), "its own support");
        assert!(
            held(&line(0.0), &surface, band(), true),
            "a door the row does not read"
        );
        assert!(!held(&line(ulp), &surface, band(), false), "the carrier");
        assert!(
            !held(&line(0.0), &wall(), band(), false),
            "another allocation of the wall"
        );
        let other = Band::new(1e-9, 2e-8).unwrap();
        assert!(!held(&line(0.0), &surface, other, false), "the band");
        let again = cache
            .restated(&line(0.0), &surface, band(), None::<geom_core::NoLane>)
            .expect("its own support reads");
        assert!(
            again.certificate().same_as(cache.certificate()),
            "a read is the certificate"
        );

        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let net = NurbsCurve2::new(
            kv,
            vec![Point2::new(0.0, 0.0), Point2::new(0.0, 1.0)],
            vec![1.0, 1.0],
        )
        .unwrap();
        // The fit through the fitted lane's door: the wall's `u = 0`
        // column as a net, admitted on the ruling.
        let fitted = PcurveCache::admit_fit(
            net,
            0.0,
            1.0,
            &line(0.0),
            &surface,
            band(),
            crate::FittedLane::<f64>::certified(),
        )
        .expect("the column's net is admitted on the ruling")
        .pcurve()
        .clone();
        assert!(matches!(fitted, Pcurve::Fitted(_)), "a fit: {fitted:?}");
        let support = RowSupport::of(
            &fitted,
            &line(0.0),
            &surface,
            band(),
            true,
            geom_core::k_stats::Replayable::default(),
        )
        .unwrap();
        assert!(
            support.holds(&fitted, &line(0.0), &surface, band(), true),
            "the fitted image with the door"
        );
        assert!(
            !support.holds(&fitted, &line(0.0), &surface, band(), false),
            "the fitted image without it"
        );
    }

    /// **A projected net needs the fitted door on a curved chart and not
    /// on a plane**: a spline in the plane `z = 0` images on the plane as
    /// a projected net, which the lane-free closed-form door (the site
    /// mint's) certifies; the quarter circle as a rational spline on the
    /// unit cylinder images as a projected net that only the fitted door
    /// reads. Red under a predicate that sends a plane's net to the fitted
    /// door (the site then clears a row it can mint) or a curved chart's
    /// to the closed-form door.
    #[test]
    fn a_projected_net_needs_the_fitted_door_on_a_curved_chart_alone() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let flat = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(
                kv,
                vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0)],
                vec![1.0, 1.0],
            )
            .unwrap(),
        ));
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let image = super::chart_pcurve_over(&flat, 0.0, 1.0, &plane, band()).expect("the image");
        assert!(
            matches!(image, Pcurve::Projected(_)),
            "a plane's net image: {image:?}"
        );
        assert!(
            !image.needs_fitted_door(),
            "a plane's net needs no fitted door"
        );
        PcurveCache::certify(image, 0.0, 1.0, &flat, &plane, band())
            .expect("the lane-free door certifies a plane's net");

        let h = core::f64::consts::FRAC_1_SQRT_2;
        let quarter = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![
                    Point3::new(1.0, 0.0, 0.0),
                    Point3::new(1.0, 1.0, 0.0),
                    Point3::new(0.0, 1.0, 0.0),
                ],
                vec![1.0, h, 1.0],
            )
            .unwrap(),
        ));
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let image =
            super::chart_pcurve_over(&quarter, 0.0, 1.0, &cylinder, band()).expect("the image");
        assert!(
            matches!(image, Pcurve::Projected(_)),
            "a cylinder's net image: {image:?}"
        );
        assert!(
            image.needs_fitted_door(),
            "a curved chart's net needs the fitted door"
        );
    }

    /// **An interval is the same only with its decoration**: one
    /// enclosure, `Def` against the `Trv` a domain clamp leaves, is not
    /// one value. Red under a comparison of the bounds alone.
    #[test]
    fn an_interval_of_another_decoration_is_not_the_same_value() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real};
        let clamped = Interval::from_bounds(-1.0, 4.0).sqrt();
        let plain = Interval::from_bounds(0.0, 2.0);
        assert!(plain.same_value(plain), "itself");
        assert!(
            (clamped.lo(), clamped.hi()) == (plain.lo(), plain.hi()) && !plain.same_value(clamped),
            "one enclosure, two decorations: {clamped:?} against {plain:?}"
        );
    }
}

#[cfg(test)]
mod weights_apart_rows;
