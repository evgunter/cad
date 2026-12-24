//! **The within-band reader** (C5's curve × face paragraph and C2's
//! limbs 1 and 2, `crates/geom-brep/README.md`): whether a carrier, over
//! a span, stays within the band of an analytic surface.
//!
//! One reader answers it for every caller: the pose's `Lies`
//! ([`crate::curve_face::pose()`]), the edge certificate
//! ([`crate::analytic_edge_limbs`]) and the tangent witness. It reads,
//! in order, and each stage proves only the side it answers:
//!
//! 1. **The closed-form shapes the kind pair can show**
//!    ([`closed_form_lies`]): the coaxial
//!    constant and the meridian deviation of a circle against a torus, the
//!    first-harmonic constant of a conic against a quadric, and a conic's
//!    offset from a plane it is parallel to. Each is the one function the
//!    pose also reads for its other classes; here it answers *within*
//!    alone. So does this module's own reading of a line against a plane
//!    at its two ends ([`line_ends_lie`]).
//! 2. **A measured miss at fixed points** ([`MissMeter`]): one
//!    carrier point whose distance from the surface is decided past the
//!    band's escalation `Kε` disproves "every point is within the band".
//!    It answers *off* alone.
//! 3. **The enclosure**: limb 2's rounds
//!    ([`crate::pcurve_cache::limb2_offset_sup`]) decided as the edge
//!    certificate decides them ([`crate::edge_nurbs::limb2`]).
//!
//! The reader returns no scalar: *within* carries only the margin the
//! deciding stage read, for the row a caller mints of it. A scalar
//! reaches the reader through its value channel, by
//! [`ScalarLanes::within_band`]. The same per-scalar trait carries a
//! spline chart's certified arm ([`ScalarLanes::chart_arm`]), which
//! does come back as a number of the value scalar.

use geom::{Curve3, Surface};
use geom_core::k_stats::decide_reported;
use geom_core::{
    Band, Bounds, CertifiedEnclosure, Decide, Indeterminate, Interval, Margin, MarginDiag, Real,
    SpanLocate as _,
};

use crate::AnalyticRung3Refusal;
use crate::curve_face::pose;
use crate::curve_pair::Span;
use crate::pcurve_cache::Limb2Locus;

geom_core::decisions! {
    /// Whether an edge's span lies on a surface within the band.
    pub enum WithinBandRead {
        /// The span lies on the surface: the verdict the stages
        /// answer.
        Within,
        /// A conic's plane is parallel to the plane.
        PlaneParallel,
        /// A conic's plane does not stand off the plane.
        PlaneOffset,
        /// A circle's plane is square to the torus's axis.
        TorusTilt,
        /// A circle's centre is on the torus's axis.
        TorusOffset,
        /// A coaxial circle's one distance from the torus is zero.
        TorusConstant,
        /// A circle is one of the torus's tube circles.
        Meridian,
        /// The residual has no second harmonic.
        SecondHarmonic,
        /// The residual's rounding is within the band.
        Noise,
        /// The residual has no first harmonic.
        Coaxial,
        /// The residual's constant is zero.
        Constant,
        /// A conic on a cone has no residual.
        ConeOnSurface,
        /// A measured point stands off the surface.
        Miss,
        /// A line's end lies on the plane.
        LineEnd,
    }
}

#[cfg(test)]
mod line_ends_rows;
#[cfg(test)]
mod rows;

/// **The reader's answer** ([`read`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BandReading {
    /// Every point of the carrier over the span is within the band of
    /// the surface.
    Within {
        /// The margin of the stage that decided it: the worst of a closed
        /// form's Zeros, or the enclosure's decided bound.
        margin: MarginDiag,
    },
    /// A point of the carrier over the span lies past the band's
    /// escalation, decided on its distance from the surface.
    Off {
        /// What the classifier saw of that distance, in metres, for error
        /// reporting only.
        margin: MarginDiag,
    },
}

/// **Why the reader gave no answer** ([`read`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BandRefusal {
    /// A distance measured in the band's gap: the input is ambiguous at
    /// this tolerance.
    Gap(Indeterminate),
    /// The kernel's limit: no stage decides the claim here. The
    /// enclosure's own refusal, as the edge certificate reads it
    /// ([`AnalyticRung3Refusal::KernelLimit`] and
    /// [`AnalyticRung3Refusal::Stalled`], a carrier or a composite with no
    /// certified bound).
    Limit(AnalyticRung3Refusal),
}

/// **The within-band reader** (module docs): whether `carrier` over
/// `params` stays within `band` of the analytic `surface`, a cone read
/// against `locus`.
///
/// # Errors
///
/// [`BandRefusal::Gap`]: the enclosure's measured distance in the
/// band's gap. [`BandRefusal::Limit`]: anything else no stage decides,
/// a spline operand included.
// bounds: within-band — PR 7898 (2026-11-30), the within-band reader at limb 2's bound, bounded on
// certifying scalars with both bracket doors; necessity in geom-core real.rs
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the stages' recording is spliced whole where they refuse; an answer is recorded once (k_stats::answered)"
)]
pub(crate) fn read<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    surface: &Surface<T>,
    locus: Limb2Locus,
    band: Band,
) -> Result<BandReading, BandRefusal> {
    if !crate::edge_nurbs::is_analytic(surface) {
        return Err(BandRefusal::Limit(AnalyticRung3Refusal::Unsupported {
            what: "the within-band reader reads an analytic surface",
        }));
    }
    // Two channels see the stages differently. The `k_stats` verdict
    // log holds the answer only: one `WithinBandRead::Within` verdict, Zero within,
    // Positive off, so it is the same at every scalar that answers alike
    // (the invariant a replay over a box is checked by, verdict for
    // verdict); a refusal splices every stage reading back, escalations
    // included, since those are its cause. The symbolic scalar's own
    // decision tables (`Sym`'s session counts) are not this log: they
    // count every decision each stage took, answering or not.
    let (answer, recorded) =
        geom_core::k_stats::detached(|| stages(carrier, params, surface, locus, band));
    match answer {
        Ok(reading) => geom_core::k_stats::answered(
            WithinBandRead::Within,
            match reading {
                BandReading::Within { .. } => geom_core::Sign::Zero,
                BandReading::Off { .. } => geom_core::Sign::Positive,
            },
        ),
        Err(_) => geom_core::k_stats::splice(recorded),
    }
    answer
}

/// The reader's stages in order ([`read`]), each answering only the
/// side it proves.
// bounds: within-band — PR 7898 (2026-11-30), the within-band reader: read's body run detached so
// only its answer is logged; read's own bound split off it
fn stages<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    surface: &Surface<T>,
    locus: Limb2Locus,
    band: Band,
) -> Result<BandReading, BandRefusal> {
    // Stage (a) takes no `locus`: the locus picks a cone's nappe, and the
    // closed forms bound a carrier's distance from the double cone.
    let lies = closed_form_lies(&Span::new(carrier, params), surface, band)
        .or_else(|| line_ends_lie(carrier, params, surface, band));
    if let Some(margin) = lies {
        return Ok(BandReading::Within { margin });
    }
    // Stage (b) reads the span's middle, ends and quarters.
    let (t0, t1) = params;
    let shares = [
        T::from_f64(0.5),
        T::from_f64(0.0),
        T::from_f64(1.0),
        T::from_f64(0.25),
        T::from_f64(0.75),
    ]
    .map(|k| t0 + (t1 - t0) * k);
    let miss =
        MissMeter::of(surface).and_then(|m| m.first_miss(shares.map(|t| carrier.eval(t)), band));
    if let Some(margin) = miss {
        return Ok(BandReading::Off { margin });
    }
    let enclosure = crate::edge_nurbs::limb2(
        carrier,
        params,
        surface,
        crate::pcurve_cache::limb2_offset_sup(carrier, params, surface, locus, band),
        crate::edge_nurbs::line_plane_ends(carrier, params, surface),
        band,
    );
    match enclosure {
        Ok(margin) => Ok(BandReading::Within { margin }),
        Err(AnalyticRung3Refusal::Limb { margin, .. }) => Ok(BandReading::Off { margin }),
        Err(AnalyticRung3Refusal::Escalated {
            operand: Some(_),
            limb: crate::Rung3Limb::HullValue,
            cause,
        }) => Err(BandRefusal::Gap(cause)),
        Err(limit) => Err(BandRefusal::Limit(limit)),
    }
}

/// **The reader's answer in the edge certificate's vocabulary**
/// against `operand`: *within* passes, *off* is limb 2's measured miss,
/// the gap its escalation on the measured value.
///
/// # Errors
///
/// As the reading says.
pub(crate) fn as_limb(
    operand: geom::SurfaceKind,
    read: Result<BandReading, BandRefusal>,
) -> Result<(), AnalyticRung3Refusal> {
    match read {
        Ok(BandReading::Within { .. }) => Ok(()),
        Ok(BandReading::Off { margin }) => Err(AnalyticRung3Refusal::Limb { operand, margin }),
        Err(BandRefusal::Gap(cause)) => Err(AnalyticRung3Refusal::Escalated {
            operand: Some(operand),
            limb: crate::Rung3Limb::HullValue,
            cause,
        }),
        Err(BandRefusal::Limit(limit)) => Err(limit),
    }
}

/// **Stage 1's closed-form shapes** (its other reading is
/// [`line_ends_lie`]):
/// whether one of the closed-form shapes the kind pair can show reads
/// the span on the surface — a circle coaxial with a ring torus at a
/// constant residual, or one of its meridians ([`pose::circle_torus_shape_as`]);
/// a conic's first harmonic against a quadric at a constant residual
/// ([`pose::harmonic_constant_as`]); a conic's offset from a plane it is parallel
/// to ([`pose::plane_conic_offset_as`]). Each is the function the pose reads for
/// its other classes, and answers the worst of the Zeros the claim rests
/// on: the constant's two ends, with the coaxial or parallel reading
/// (and a cone's reach) where there is one, or the meridian deviation.
/// `None` hands on, whatever the shape read: this stage proves only that
/// the span lies within the band.
fn closed_form_lies<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Option<MarginDiag> {
    let carrier = span.carrier();
    let conic = carrier.conic()?;
    match surface {
        geom::Surface::Plane { frame, .. } => match pose::plane_conic_offset_as(
            WithinBandRead::PlaneParallel,
            WithinBandRead::PlaneOffset,
            &conic,
            (frame.origin(), frame.axis()),
            band,
        ) {
            Ok(Some(pose::Constant::Lies(margin))) => Some(margin),
            _ => None,
        },
        // A torus holds its ring (`geom::RingTorus`), so its shapes read
        // against the ring with no convention to decide first.
        geom::Surface::Torus { .. } => {
            let &geom::Curve3::Circle(circle) = carrier else {
                return None;
            };
            match pose::circle_torus_shape_as(
                (
                    WithinBandRead::TorusTilt,
                    WithinBandRead::TorusOffset,
                    WithinBandRead::TorusConstant,
                    WithinBandRead::Meridian,
                ),
                &circle,
                surface,
                band,
            ) {
                Ok(
                    pose::CircleTorus::Coaxial(pose::Constant::Lies(margin))
                    | pose::CircleTorus::Meridian(margin),
                ) => Some(margin),
                _ => None,
            }
        }
        // A conic against a quadric reads its first harmonic, through the
        // harmonic ladder where the conic's lane carries one. Limb 2
        // cannot stand in for it on a cylinder: at ε = 1e-12 it refuses
        // circular edges there at the kernel limit that this constant
        // reads Lies (`topo`'s `boxes` rows, `sweep`'s
        // `SessionBoxRead::Reach`, red without this arm).
        geom::Surface::Sphere { .. }
        | geom::Surface::Cylinder { .. }
        | geom::Surface::Cone { .. } => {
            let (first, cone) = match pose::quadric_harmonics(span, &conic, surface)? {
                pose::QuadricHarmonics::First(first) => (first, None),
                pose::QuadricHarmonics::Lane { h, cone } => {
                    match pose::lane_first_as(WithinBandRead::SecondHarmonic, &h, band) {
                        Ok(Some(first)) => (first, cone),
                        Ok(None) | Err(_) => return None,
                    }
                }
            };
            match pose::harmonic_constant_as(
                (
                    WithinBandRead::Noise,
                    WithinBandRead::Coaxial,
                    WithinBandRead::Constant,
                    WithinBandRead::ConeOnSurface,
                ),
                &first,
                cone,
                band,
            ) {
                Ok(Some(pose::Constant::Lies(margin))) => Some(margin),
                _ => None,
            }
        }
        _ => None,
    }
}

/// **Stage 1's reading of a line against a plane, at its two ends.** The
/// line's height over the plane is affine in the parameter, so over the
/// span the height is largest at an end, and the whole span lies within the
/// band where both ends do. The answer is the further end's margin; `None`
/// where an end is off or undecided, and for any other pair.
///
/// Over a box an end's height is one number, whose identity the symbolic
/// scalar can show. The height at a free parameter, which the enclosure
/// asks for, is linear in it: zero throughout only where the line's start
/// and its slope both give zero, and so do the ends. But it holds both in
/// one identity over one denominator, whose coefficients pass the tier's
/// bound sooner.
///
/// Each end is read in certification arithmetic. An enclosure scalar's own
/// is that. A point scalar's is not: at kilometre scale its product rounds
/// past a band of `1e-12`, so its ends are the ones
/// [`crate::edge_nurbs::line_plane_end`] certifies.
// bounds: within-band — PR 7898 (2026-11-30), the within-band reader: a stage of stages's own
// bound split off it, which a point scalar's certified ends read
fn line_ends_lie<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Option<MarginDiag> {
    let (Curve3::Line(line), Surface::Plane { frame }) = (carrier, surface) else {
        return None;
    };
    let height = geom::plane_offset(frame.origin(), frame.axis(), line.origin);
    let slope = frame.axis().dot(line.dir.get());
    let lies = |t: T| {
        let end = WithinBandRead::LineEnd;
        let decided = match T::WITNESS {
            geom_core::Witness::Exact => decide_reported(end, Margin::of(height + slope * t), band),
            geom_core::Witness::Inexact => {
                let (measure, lever) = crate::edge_nurbs::line_plane_end(line, frame, t);
                decide_reported(end, Margin::over_lever(measure, lever), band)
            }
        };
        match decided {
            Ok(end) if end.sign == geom_core::Sign::Zero => Some(end.margin),
            _ => None,
        }
    };
    Some(lies(t0)?.worst(lies(t1)?))
}

/// **The measured miss's meter** against one analytic surface (C2's
/// limb 1): a point's distance from the surface, read from below as the
/// enclosure reads it — the point lifted to the enclosure it certifies,
/// the surface's canonical form in its chart frame (framed by origin and
/// axis alone, [`crate::pcurve_cache::limb2_twin`]), in certification
/// arithmetic, over its metres conversion there
/// ([`crate::pcurve_cache::projected::distance_floor`]). A floor is a
/// certified lower bound on the distance whatever the scalar rounds, so
/// one decided past the band ([`MissMeter::decide`]) is a miss of the
/// carrier, and one in the band proves nothing. The reader's stage 2 and
/// the search's limb 1 read and decide it here alike.
pub(crate) struct MissMeter<T> {
    chart: crate::curve_face::composite::Chart<Interval>,
    scalar: core::marker::PhantomData<fn(T)>,
}

// bounds: within-band — PR 7898 (2026-11-30), the within-band reader at limb 2's bound, bounded on
// certifying scalars with both bracket doors; necessity in geom-core real.rs
impl<T: Bounds + CertifiedEnclosure> MissMeter<T> {
    /// The meter of `surface`, or `None` where it has no composite chart
    /// (a spline operand, a spindle sheet) or its frame does not read.
    pub(crate) fn of(surface: &Surface<T>) -> Option<Self> {
        if !crate::edge_nurbs::is_analytic(surface) {
            return None;
        }
        let twin = crate::pcurve_cache::limb2_twin(surface);
        let chart = crate::curve_face::composite::chart(&twin, Interval::from_certified, |x| {
            x.is_certified()
        })
        .ok()?;
        Some(Self {
            chart,
            scalar: core::marker::PhantomData,
        })
    }

    /// The floor on `p`'s distance from the surface, in metres, or
    /// `None` where the form's rows do not read there.
    pub(crate) fn floor(&self, p: geom_core::Point3<T>) -> Option<f64> {
        let chart = &self.chart;
        let at = geom_core::Point3::new(
            Interval::from_certified(p.x),
            Interval::from_certified(p.y),
            Interval::from_certified(p.z),
        ) - chart.origin;
        let q = geom_core::Vec3::new(
            at.dot(chart.axes[0]),
            at.dot(chart.axes[1]),
            at.dot(chart.axes[2]),
        );
        let mid = |x: Interval| x.middle().unwrap_or(f64::NAN);
        let pose = chart
            .form
            .pose([&[mid(q.x)], &[mid(q.y)], &[mid(q.z)]], &[1.0], mid);
        let rows = chart
            .form
            .piece_rows([&[q.x], &[q.y], &[q.z]], &[Interval::one()], pose)?;
        let value = *rows.num.first()? / *rows.den.first()?;
        Some(crate::pcurve_cache::projected::distance_floor(
            chart.meters,
            value,
            q,
        ))
    }

    /// A floor decided against `band` under `predicate`: at the
    /// enclosure scalar, whatever `T` is, so every scalar that measures
    /// one floor records one verdict.
    pub(crate) fn decide<N: geom_core::decision::Names>(
        predicate: N,
        floor: f64,
        band: Band,
    ) -> Result<geom_core::Decided, N::Escalation> {
        decide_reported(
            predicate,
            Margin::of(Interval::from_bounds(floor, floor)),
            band,
        )
    }

    /// **Stage 2: a measured miss** — the first of `points` whose floor is
    /// decided past the band, with the classifier's margin, or `None`.
    fn first_miss(
        &self,
        points: impl IntoIterator<Item = geom_core::Point3<T>>,
        band: Band,
    ) -> Option<MarginDiag> {
        points.into_iter().find_map(|p| {
            match Self::decide(WithinBandRead::Miss, self.floor(p)?, band) {
                Ok(decided) if decided.sign != geom_core::Sign::Zero => Some(decided.margin),
                Ok(_) | Err(_) => None,
            }
        })
    }
}

/// **What a scalar reads through the certified lanes**: the sealed
/// per-scalar trait of geom-brep. Its implementors are the kernel's
/// scalars; a lane a scalar holds is read off the scalar, and code
/// generic over a deciding scalar reaches a certified reading through
/// its methods, typed at the scalar's value channel ([`Real::Value`]).
/// What comes back is a reading, except [`ScalarLanes::chart_arm`]'s
/// arm, a bound held at the value scalar: its entry there is owed
/// (`work/scalar/lever-arms-read-as-f64-bounds-still-enter-lever-t.md`).
///
/// At `f64`, `Interval`, the probe and `Sym` over them a method is the
/// certified reading; at `Dual<T>` it forwards to `T`'s, on the dual's
/// value part, so a dual's answer is its base build's, bit for bit
/// (`geom-core` README, DL5.3: a selection reached through the value
/// view).
///
/// Sealed by the lane traits' seal ([`crate::NurbsLaneOf`]'s): the
/// kernel's scalars are its only implementors.
pub trait ScalarLanes:
    Decide<Value: geom::StoresFoot> + geom::StoresFoot + crate::lane_seal::Sealed
{
    /// **Whether this scalar's signs are rounded readings**: `true` where
    /// a value is one float computed in rounded arithmetic and read as a
    /// real number (DESIGN `[simple.conditioned]`): `f64`, the probe,
    /// and `Sym` and a dual over them, on their value channel. `false`
    /// where a sign is proved over an enclosure, which holds its own
    /// rounding: `Interval`, and `Sym` and a dual over it. A pose that
    /// governs a rounded sign (the ring composite's, `curve_face::composite`)
    /// reads this; an enclosure's proved sign needs none.
    const ROUNDED: bool;

    /// **The within-band reader** on this scalar's value channel, as
    /// `reader` takes it: whether `carrier` over `params` stays within
    /// `band` of `surface` ([`Reader`]).
    ///
    /// # Errors
    ///
    /// [`BandRefusal`].
    fn within_band(
        reader: Reader,
        carrier: &Curve3<Self::Value>,
        params: (Self::Value, Self::Value),
        surface: &Surface<Self::Value>,
        band: Band,
    ) -> Result<BandReading, BandRefusal>;

    /// **A spline chart's certified arm at `p` over `reach`, on this
    /// scalar's value channel** ([`crate::NurbsLane::chart_arm`]): a
    /// bound to decide against (`geom-core` README, DL5.2's bound row),
    /// held at the value scalar, which carries no tangent.
    ///
    /// # Errors
    ///
    /// [`crate::ChartArmRefusal`], the lane's own.
    fn chart_arm(
        chart: &geom::NurbsSurface<Self::Value>,
        p: geom_core::Point3<Self::Value>,
        reach: Self::Value,
    ) -> Result<Self::Value, crate::ChartArmRefusal>;

    /// **Whether a blend grows from an edge to the size asked for**, on
    /// this scalar's value channel ([`crate::growth::grow`]). Its answer is
    /// in certification arithmetic at every scalar.
    ///
    /// # Errors
    ///
    /// [`crate::growth::GrowthRefusal`].
    fn grow(
        supports: [&Surface<Self::Value>; 2],
        sides: [crate::SurfaceSide; 2],
        edge: crate::growth::Stretch<Self::Value>,
        extent: f64,
        ask: (crate::growth::Grown, Self::Value),
        band: Band,
    ) -> Result<crate::growth::Growth, crate::growth::GrowthRefusal>;

    /// Whether a growth's region is of `edge` between `supports`
    /// ([`crate::growth::Region::went_over`]), read as [`Self::grow`] read
    /// what it was asked.
    fn went_over(
        region: &crate::growth::Region,
        supports: [&Surface<Self::Value>; 2],
        sides: [crate::SurfaceSide; 2],
        edge: crate::growth::Stretch<Self::Value>,
    ) -> bool;
}

/// **Which reading of the within-band reader** ([`read`]) a
/// [`ScalarLanes::within_band`] call takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reader {
    /// Against the surface's whole carrier (a cone's double cone), as a
    /// pose reads it.
    Pose,
    /// As the edge certificate reads one operand ([`edge_operand`]).
    EdgeOperand,
}

/// **The edge certificate's reading of a carrier against one operand**
/// ([`read`] at [`Limb2Locus::Face`]: a cone read on the nappe its chart
/// describes): the reading [`crate::analytic_edge_limbs`],
/// [`crate::analytic_rung3`] and the tangent witness's limb 2 take of
/// each analytic operand, and the one-record class reading takes of a
/// cell against its kept record ([`Reader::EdgeOperand`]). One
/// spelling, so the class cannot read what the certificate does not.
///
/// # Errors
///
/// [`BandRefusal`].
// bounds: within-band — PR 8924 (2026-12-11), under PR 7898 (2026-11-30), the within-band reader:
// the edge certificate's entry to the same reader at the face locus, whose two bounds are the
// reader's own
pub fn edge_operand<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    operand: &Surface<T>,
    band: Band,
) -> Result<BandReading, BandRefusal> {
    read(carrier, params, operand, Reader::EdgeOperand.locus(), band)
}

/// **What *within* bounds, as a distance**: how far, in metres and from
/// above, a point of the carrier may lie from `surface` where a reading of
/// the two ([`read`], and limb 2 of the edge certificate, which is that
/// reading) decided every residual within `zero`.
///
/// The enclosure stage decides distances. The closed forms decide the
/// surface's residual ([`crate::implicit`]'s table), which is less than
/// the distance on the inner side of a surface of revolution's circle:
/// - **plane, cone**: the residual is the distance;
/// - **sphere, cylinder**: `|q² − r²|/2r = |q − r|·(q + r)/2r`, `q` the
///   distance from the centre or the axis: under `|q − r|` where `q < r`,
///   over it outside;
/// - **torus**: the same in the distance from the core circle, at the tube
///   radius. (A meridian's deviation is a distance.)
/// - **spindle**: no closed form reads it, so the enclosure alone.
///
/// The answer does not say which stage gave it, so the wider is returned:
/// the metres a residual within `zero` allows
/// ([`crate::pcurve_cache::projected::Meters::of_residual`]),
/// `zero·r/(r − zero)` on a circle. A radius above the band (`K·zero`)
/// keeps it under `zero·K/(K − 1)`.
///
/// `None` for a surface the reader does not take, or a bound that does not
/// certify.
#[must_use]
pub fn distance_within(surface: &Surface<Interval>, zero: f64) -> Option<f64> {
    use crate::pcurve_cache::projected::{Locus, Meters};
    Meters::of(surface, Locus::Carrier, |x| x)?
        .of_residual(Interval::from_bounds(zero, zero))
        .certified_bracket()
        .map(geom_core::Ends::hi)
        .filter(|hi| hi.is_finite())
}

impl Reader {
    /// The locus [`read`] takes for this reading.
    fn locus(self) -> Limb2Locus {
        match self {
            Self::Pose => Limb2Locus::Carrier,
            Self::EdgeOperand => Limb2Locus::Face,
        }
    }
}

/// The scalars whose method is the reader.
macro_rules! the_reader {
    ($($scalar:ty, $rounded:expr => $embed:expr),*) => {$(
        impl ScalarLanes for $scalar {
            const ROUNDED: bool = $rounded;

            fn within_band(
                reader: Reader,
                carrier: &Curve3<Self>,
                params: (Self, Self),
                surface: &Surface<Self>,
                band: Band,
            ) -> Result<BandReading, BandRefusal> {
                read(carrier, params, surface, reader.locus(), band)
            }

            fn chart_arm(
                chart: &geom::NurbsSurface<Self>,
                p: geom_core::Point3<Self>,
                reach: Self,
            ) -> Result<Self, crate::ChartArmRefusal> {
                crate::NurbsLane::<Self>::certified().chart_arm(chart, p, reach).map($embed)
            }

            fn grow(
                supports: [&Surface<Self>; 2],
                sides: [crate::SurfaceSide; 2],
                edge: crate::growth::Stretch<Self>,
                extent: f64,
                ask: (crate::growth::Grown, Self),
                band: Band,
            ) -> Result<crate::growth::Growth, crate::growth::GrowthRefusal> {
                crate::growth::grow(supports, sides, edge, extent, ask, band)
            }

            fn went_over(
                region: &crate::growth::Region,
                supports: [&Surface<Self>; 2],
                sides: [crate::SurfaceSide; 2],
                edge: crate::growth::Stretch<Self>,
            ) -> bool {
                region.went_over(supports, sides, edge)
            }
        }
    )*};
}

the_reader!(f64, true => |arm| arm);
the_reader!(geom_core::Interval, false =>
    // from_computed: owed(lever-arms-read-as-f64-bounds-still-enter-lever-t) — chart_arm:
    //   the arm, an f64 bound, entered as the scalar the sector charges compute in
    <geom_core::Interval as Real>::from_computed);
#[cfg(feature = "probe")]
the_reader!(geom_core::Probe, true =>
    // from_computed: owed(lever-arms-read-as-f64-bounds-still-enter-lever-t) — chart_arm:
    //   the arm, an f64 bound, entered as the scalar the sector charges compute in
    <geom_core::Probe as Real>::from_computed);

// bounds: within-band — PR 7898 (2026-11-30), the within-band reader at limb 2's bound, bounded on
// certifying scalars with both bracket doors; necessity in geom-core real.rs
impl<T: ScalarLanes> ScalarLanes for geom_core::Sym<T>
where
    geom_core::Sym<T>:
        Decide<Value = geom_core::Sym<T>> + Bounds + CertifiedEnclosure + geom_core::Certifies,
{
    const ROUNDED: bool = T::ROUNDED;

    fn within_band(
        reader: Reader,
        carrier: &Curve3<Self>,
        params: (Self, Self),
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<BandReading, BandRefusal> {
        read(carrier, params, surface, reader.locus(), band)
    }

    fn chart_arm(
        chart: &geom::NurbsSurface<Self>,
        p: geom_core::Point3<Self>,
        reach: Self,
    ) -> Result<Self, crate::ChartArmRefusal> {
        crate::NurbsLane::<Self>::certified()
            .chart_arm(chart, p, reach)
            // from_computed: owed(lever-arms-read-as-f64-bounds-still-enter-lever-t) — chart_arm:
            //   the arm, an f64 bound, entered as Sym's opaque unknown for the sector charges
            .map(<Self as Real>::from_computed)
    }

    fn grow(
        supports: [&Surface<Self>; 2],
        sides: [crate::SurfaceSide; 2],
        edge: crate::growth::Stretch<Self>,
        extent: f64,
        ask: (crate::growth::Grown, Self),
        band: Band,
    ) -> Result<crate::growth::Growth, crate::growth::GrowthRefusal> {
        crate::growth::grow(supports, sides, edge, extent, ask, band)
    }

    fn went_over(
        region: &crate::growth::Region,
        supports: [&Surface<Self>; 2],
        sides: [crate::SurfaceSide; 2],
        edge: crate::growth::Stretch<Self>,
    ) -> bool {
        region.went_over(supports, sides, edge)
    }
}

/// A dual's method is its base scalar's, on its value part.
macro_rules! the_base {
    ($($base:ty),*) => {$(
        impl<D: geom_core::Tangent<$base>> ScalarLanes for geom_core::Dual<$base, D>
        where
            Self: Decide<Value = $base>,
        {
            const ROUNDED: bool = <$base as ScalarLanes>::ROUNDED;

            fn within_band(
                reader: Reader,
                carrier: &Curve3<$base>,
                params: ($base, $base),
                surface: &Surface<$base>,
                band: Band,
            ) -> Result<BandReading, BandRefusal> {
                <$base as ScalarLanes>::within_band(reader, carrier, params, surface, band)
            }

            fn chart_arm(
                chart: &geom::NurbsSurface<$base>,
                p: geom_core::Point3<$base>,
                reach: $base,
            ) -> Result<$base, crate::ChartArmRefusal> {
                <$base as ScalarLanes>::chart_arm(chart, p, reach)
            }

            fn grow(
                supports: [&Surface<$base>; 2],
                sides: [crate::SurfaceSide; 2],
                edge: crate::growth::Stretch<$base>,
                extent: f64,
                ask: (crate::growth::Grown, $base),
                band: Band,
            ) -> Result<crate::growth::Growth, crate::growth::GrowthRefusal> {
                <$base as ScalarLanes>::grow(supports, sides, edge, extent, ask, band)
            }

            fn went_over(
                region: &crate::growth::Region,
                supports: [&Surface<$base>; 2],
                sides: [crate::SurfaceSide; 2],
                edge: crate::growth::Stretch<$base>,
            ) -> bool {
                <$base as ScalarLanes>::went_over(region, supports, sides, edge)
            }
        }
    )*};
}

the_base!(f64, geom_core::Interval);
