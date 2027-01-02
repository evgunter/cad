//! **The within-band reader** (C5's curve × face paragraph and C2's
//! limbs 1 and 2, `crates/geom-brep/README.md`): whether a carrier, over
//! a span, stays within the band of an analytic surface.
//!
//! One reader answers it for every caller: the pose's `Lies`
//! ([`crate::curve_face::pose()`]), the edge certificate
//! ([`crate::analytic_edge_limbs`]) and the tangent witness. It reads
//! stages in order, and each proves only the side it answers:
//!
//! 1. **The closed-form shapes the kind pair can show**
//!    ([`closed_form_lies`]): the coaxial
//!    constant and the meridian deviation of a circle against a torus, the
//!    first-harmonic constant of a conic against a quadric, and a conic's
//!    offset from a plane it is parallel to. Each is the one function the
//!    pose also reads for its other classes; here it answers *within*
//!    alone.
//! 2. **A measured miss at fixed points** ([`MissMeter`]): one
//!    carrier point whose distance from the surface is decided past the
//!    band's escalation `Kε` disproves "every point is within the band".
//!    It answers *off* alone.
//!    An elliptic cylinder has its own two stages
//!    ([`crate::elliptic_wall`]), and no third.
//! 3. **The enclosure**: limb 2's rounds
//!    ([`crate::pcurve_cache::limb2_offset_sup`]) decided as the edge
//!    certificate decides them ([`crate::edge_nurbs::limb2`]).
//!
//! **A line against a plane takes none of the stages** ([`line_on_plane`]):
//! its two ends are asked, and every answer and refusal is read there.
//!
//! The reader returns no scalar: *within* carries only the margin the
//! deciding stage read, for the row a caller mints of it. A scalar
//! reaches the reader through its value channel, by
//! [`ValueLanes::within_band`]. The same per-scalar trait carries a
//! spline chart's certified arm ([`ValueLanes::chart_arm`]), which
//! does come back as a number of the value scalar.

use geom::{Curve3, Surface};
use geom_core::decision::Escalation;
use geom_core::k_stats::{Apart, decide_apart, decide_reported};
use geom_core::{
    Band, Bounds, CertifiedEnclosure, Decide, Ends, Indeterminate, Interval, Margin, MarginDiag,
    Point3, Real, Sign, SpanLocate, Vec3,
};

use crate::curve_face::carrier_distance::Leaves;
use crate::curve_face::pose;
use crate::curve_pair::Span;
use crate::pcurve_cache::Limb2Locus;
use crate::wall_touch::{NearBall, WallTouch};
use crate::{AnalyticRung3Refusal, OffBy};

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
        /// A line's or a conic's whole range of distances from an
        /// elliptic cylinder.
        EllipticRange,
        /// A line's end lies on the plane, by its height over it.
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
        /// The carrier's distance from the surface over the whole span, as
        /// the deciding stage read it: the enclosure's certified bound, and a
        /// pass where a closed form, a line's two ends or an elliptic wall's
        /// reading answered.
        off: OffBy,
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
    let reading = match (carrier, surface) {
        (Curve3::Line(line), Surface::Plane { frame }) => line_on_plane(line, params, frame, band),
        _ => {
            let answer =
                geom_core::k_stats::sealed(|| stages(carrier, params, surface, locus, band));
            if answer.look().is_err() {
                answer.splice()
            } else {
                answer.dropped_under("F85")
            }
        }
    }?;
    geom_core::k_stats::answered(
        WithinBandRead::Within,
        match reading {
            BandReading::Within { .. } => geom_core::Sign::Zero,
            BandReading::Off { .. } => geom_core::Sign::Positive,
        },
    );
    Ok(reading)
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
    if let Some(margin) = closed_form_lies(&Span::new(carrier, params), surface, band) {
        return Ok(BandReading::Within {
            margin,
            off: OffBy::Pass,
        });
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
    if let Some((frame, section)) = crate::elliptic_wall::elliptic_section(surface) {
        use crate::elliptic_wall::{WallReading, wall_reading};
        let points = shares.map(|t| carrier.eval(t));
        match wall_reading(carrier, params, points, (&frame, section), band) {
            Ok(Some(WallReading::Within(margin))) => {
                return Ok(BandReading::Within {
                    margin,
                    off: OffBy::Pass,
                });
            }
            Ok(Some(WallReading::Off(margin))) => return Ok(BandReading::Off { margin }),
            Err(cause) => return Err(BandRefusal::Gap(cause)),
            Ok(None) => {}
        }
    }
    let miss =
        MissMeter::of(surface).and_then(|m| m.first_miss(shares.map(|t| carrier.eval(t)), band));
    if let Some(margin) = miss {
        return Ok(BandReading::Off { margin });
    }
    let offset = crate::pcurve_cache::limb2_offset_sup(carrier, params, surface, locus, band);
    let upper = offset.as_ref().ok().map(|read| read.upper());
    let enclosure = crate::edge_nurbs::limb2(carrier, params, surface, offset, band);
    match enclosure {
        Ok(margin) => Ok(BandReading::Within {
            margin,
            off: upper.map_or(OffBy::Pass, OffBy::at_most),
        }),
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
/// the gap its escalation on the measured value. A pass hands on
/// the distance as the stage that decided it read it
/// ([`BandReading::Within`]).
///
/// # Errors
///
/// As the reading says.
pub(crate) fn as_limb(
    operand: geom::SurfaceKind,
    read: Result<BandReading, BandRefusal>,
) -> Result<OffBy, AnalyticRung3Refusal> {
    match read {
        Ok(BandReading::Within { off, .. }) => Ok(off),
        Ok(BandReading::Off { margin }) => Err(AnalyticRung3Refusal::Limb { operand, margin }),
        Err(BandRefusal::Gap(cause)) => Err(AnalyticRung3Refusal::Escalated {
            operand: Some(operand),
            limb: crate::Rung3Limb::HullValue,
            cause,
        }),
        Err(BandRefusal::Limit(limit)) => Err(limit),
    }
}

/// **Stage 1: the closed-form shapes**:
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
        | geom::Surface::Spheroid { .. }
        | geom::Surface::Cylinder { .. }
        | geom::Surface::Cone(_) => {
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

/// **A line against a plane, asked at its two ends and nowhere else.** At
/// each member the line's height over the plane is affine in the parameter,
/// so it is largest at an end. The ends' readings answer for the line as
/// [`rests_on`] says.
///
/// Over a box the further end may be one end at one member and the other at
/// another. A line turning about a point off the plane is off it at every
/// member, and neither end is: that is refused, and a smaller box answers.
///
/// A refusal comes with the recording of the one end that it rests on, and
/// an answer with none ([`read`]).
// bounds: within-band — PR 7898 (2026-11-30), the within-band reader: read's own bound split off
// it, which a point scalar's data are lifted by
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: each end is read detached, and the recording of the end the answer does not rest on is dropped"
)]
fn line_on_plane<T: Decide + Bounds + CertifiedEnclosure>(
    line: &geom::Line<T>,
    (t0, t1): (T, T),
    frame: &geom::Frame<T>,
    band: Band,
) -> Result<BandReading, BandRefusal> {
    let [start, stop] = [t0, t1].map(|t| {
        geom_core::k_stats::sealed(|| match T::WITNESS {
            geom_core::Witness::Exact => {
                let at = [line.origin - frame.origin(), line.dir.get(), frame.axis()];
                End::read(line_height(at, t), band)
            }
            geom_core::Witness::Inexact => {
                let lift = Interval::from_certified;
                let vec = |v: Vec3<T>| Vec3::new(lift(v.x), lift(v.y), lift(v.z));
                let from = |p: Point3<T>| vec(p - Point3::origin());
                let start = from(line.origin) - from(frame.origin());
                let at = [start, vec(line.dir.get()), vec(frame.axis())];
                End::read(line_height(at, lift(t)), band)
            }
        })
    });
    let refuse = |mut cause: Indeterminate| {
        let signed = cause.margin;
        cause.margin = signed.distance();
        if !signed.is_bounded() {
            BandRefusal::Limit(AnalyticRung3Refusal::CarrierEnclosure(
                crate::CarrierEnclosureRefusal {
                    kind: geom::CurveKind::Line,
                    span: crate::carrier_net::outer_ends((t0, t1)),
                },
            ))
        } else if signed.holds_zero() {
            let extent = Interval::from_certified(t1 - t0).ends();
            BandRefusal::Limit(crate::edge_nurbs::end_undecided::<T>(
                geom::SurfaceKind::Plane,
                cause,
                signed,
                extent.map_or(f64::NAN, Ends::mag),
            ))
        } else {
            BandRefusal::Gap(cause)
        }
    };
    let (cause, by, other) = match rests_on([*start.look(), *stop.look()]) {
        RestsOn::Answer(reading) => {
            let _ends = (start.dropped_under("F85"), stop.dropped_under("F85"));
            return Ok(reading);
        }
        RestsOn::Start(cause) => (cause, start, stop),
        RestsOn::Stop(cause) => (cause, stop, start),
    };
    let _ends = (by.splice(), other.dropped_under("F85"));
    Err(refuse(cause))
}

/// **What one end of a line reads against a plane** ([`line_on_plane`]).
#[derive(Clone, Copy, Debug)]
enum End {
    /// Within the band.
    Within(MarginDiag),
    /// Past the band, by this distance.
    Off(MarginDiag),
}

impl End {
    /// The end at the signed `height` over the plane. The height is what is
    /// decided, so that one the algebra proves zero reads within: its
    /// magnitude is a root, which the algebra does not always see through.
    ///
    /// # Errors
    ///
    /// The classifier's own, its margin the signed height.
    fn read<T: Decide>(height: T, band: Band) -> Result<Self, Indeterminate> {
        let decided = decide_reported(WithinBandRead::LineEnd, Margin::of(height), band)
            .map_err(Escalation::erased)?;
        Ok(match decided.sign {
            Sign::Zero => Self::Within(decided.margin),
            Sign::Positive | Sign::Negative => Self::Off(decided.margin.distance()),
        })
    }
}

/// **What a line's answer rests on** ([`rests_on`]).
enum RestsOn {
    /// The ends decide the line.
    Answer(BandReading),
    /// The end at the span's start, undecided, speaks for the line.
    Start(Indeterminate),
    /// The end at the span's stop does.
    Stop(Indeterminate),
}

/// **What the two ends of a line say of it**, in the span's order.
///
/// *Within* takes both ends, and *off* takes one. So an end that no smaller
/// box decides, its distance wholly in the band's gap, speaks for the line
/// only where the other end is short of the band's escalation over the whole
/// box: past it on some smaller box, the other end alone puts the line off,
/// and so that end speaks, and the box divides.
///
/// Of two ends that a smaller box may decide, one measured off zero speaks
/// before one whose enclosure holds it, which says nothing of the line.
fn rests_on(ends: [Result<End, Indeterminate>; 2]) -> RestsOn {
    let may_be_past = |end: &Indeterminate| {
        let edge = end.edge_reach();
        edge.below || edge.above
    };
    match ends {
        [Ok(End::Within(a)), Ok(End::Within(b))] => RestsOn::Answer(BandReading::Within {
            margin: a.worst(b),
            off: OffBy::Pass,
        }),
        [Ok(End::Off(a)), Ok(End::Off(b))] => RestsOn::Answer(BandReading::Off {
            margin: a.larger(b),
        }),
        [Ok(End::Off(margin)), _] | [_, Ok(End::Off(margin))] => {
            RestsOn::Answer(BandReading::Off { margin })
        }
        [Err(start), Ok(End::Within(_))] => RestsOn::Start(start),
        [Ok(End::Within(_)), Err(stop)] => RestsOn::Stop(stop),
        [Err(start), Err(stop)] => {
            let the_stop = match (start.terminal_sliver, stop.terminal_sliver) {
                (true, true) => false,
                (true, false) => may_be_past(&stop),
                (false, true) => !may_be_past(&start),
                (false, false) => start.margin.holds_zero() && !stop.margin.holds_zero(),
            };
            if the_stop {
                RestsOn::Stop(stop)
            } else {
                RestsOn::Start(start)
            }
        }
    }
}

/// **The height over a plane of a line's point at `t`**, from the line's
/// `start` read off the plane's origin, its direction and the plane's
/// normal, which is unit to rounding: a length, read two ways and met.
///
/// The first meets `t` once, so it is the tighter where the span's end
/// moves; the second meets the normal once, so it is the tighter where the
/// plane does. The first's expression is the one kept, since over a box it
/// is the one that comes to the zero form.
///
/// Both subtract the two near points before anything else, so neither
/// rounds at the size of the coordinates (`[simple.conditioned]`).
pub(crate) fn line_height<T: SpanLocate>([start, along, normal]: [Vec3<T>; 3], t: T) -> T {
    let split = start.dot(normal) + along.dot(normal) * t;
    T::meet_readings(split, || (start + along * t).dot(normal))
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
///
/// An elliptic cylinder's floor is its own form's
/// ([`crate::elliptic_wall::Wall::point_floor`]), read off the wall as it is
/// stored: it has no composite chart.
pub(crate) struct MissMeter<T> {
    form: MissForm,
    scalar: core::marker::PhantomData<fn(T)>,
}

/// What a [`MissMeter`] reads.
enum MissForm {
    /// The surface's canonical form in its chart frame.
    Canonical(crate::curve_face::composite::Chart<Interval>),
    /// An elliptic cylinder's wall.
    Elliptic(crate::elliptic_wall::Wall<Interval>),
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
        let form = if let Surface::EllipticCylinder { frame, section } = surface {
            MissForm::Elliptic(crate::elliptic_wall::Wall::of(
                frame,
                [section.semi_u(), section.semi_v()],
                Interval::from_certified,
            ))
        } else {
            let twin = crate::pcurve_cache::limb2_twin(surface);
            MissForm::Canonical(
                crate::curve_face::composite::chart(&twin, Interval::from_certified, |x| {
                    x.is_certified()
                })
                .ok()?,
            )
        };
        Some(Self {
            form,
            scalar: core::marker::PhantomData,
        })
    }

    /// The floor on `p`'s distance from the surface, in metres, or
    /// `None` where the form's rows do not read there.
    pub(crate) fn floor(&self, p: geom_core::Point3<T>) -> Option<f64> {
        let p = geom_core::Point3::new(
            Interval::from_certified(p.x),
            Interval::from_certified(p.y),
            Interval::from_certified(p.z),
        );
        let chart = match &self.form {
            MissForm::Canonical(chart) => chart,
            MissForm::Elliptic(wall) => {
                return wall.point_floor(p).ends().map(|e| e.lo().max(0.0));
            }
        };
        let at = p - chart.origin;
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

    /// Whether a floor shows a miss against `band`, decided under
    /// `predicate` at the enclosure scalar, whatever `T` is, so every scalar
    /// that measures one floor records one verdict.
    pub(crate) fn decide<N: geom_core::decision::Names>(
        predicate: N,
        floor: f64,
        band: Band,
    ) -> Result<Apart, N::Escalation> {
        decide_apart(
            predicate,
            geom_core::DistanceFloor::of(Interval::from_bounds(floor, floor)),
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
                Ok(Apart::Shown(margin)) => Some(margin),
                Ok(Apart::NotShown(_)) | Err(_) => None,
            }
        })
    }
}

/// **What a scalar reads through the certified lanes**: the sealed
/// per-scalar trait of geom-brep. Its implementors are the kernel's
/// scalars; a lane a scalar holds is read off the scalar, and code
/// generic over a deciding scalar reaches a certified reading through
/// its methods, typed at the scalar's value channel ([`Real::Value`]).
/// What comes back is a reading, except [`ValueLanes::chart_arm`]'s
/// arm, an `f64` bound.
///
/// At `f64`, `Interval`, the probe and `Sym` over them a method is the
/// certified reading; at `Dual<T>` it forwards to `T`'s, on the dual's
/// value part, so a dual's answer is its base build's, bit for bit
/// (`geom-core` README, DL5.3: a selection reached through the value
/// view).
///
/// Sealed by the lane traits' seal ([`crate::NurbsLaneOf`]'s): the
/// kernel's scalars are its only implementors.
///
/// **It hands out no bracket.** Code over it alone reads neither its
/// scalar's bracket nor the value channel's, which
/// [`Bounds::on_value`] gives to code that holds `Bounds` already:
///
/// ```compile_fail,E0277
/// fn reads<T: geom_brep::ValueLanes>(x: T::Value) -> bool {
///     geom_core::Bounds::ends(x).is_some()
/// }
/// ```
///
/// ```compile_fail,E0277
/// fn reads<T: geom_brep::ValueLanes, H: geom_core::BracketHalf<T::Value>>(half: H) -> H::Out {
///     <T as geom_core::Bounds>::on_value(half)
/// }
/// ```
pub trait ValueLanes:
    Decide<Value: geom::StoresFoot> + geom::StoresFoot + crate::lane_seal::Sealed
{
    /// **Whether this scalar's signs are rounded readings**: `true` where
    /// a value is one float computed in rounded arithmetic and read as a
    /// real number (DESIGN `[simple.conditioned]`): `f64`, the probe,
    /// and `Sym` and a dual over them, on their value channel. `false`
    /// where a sign is proved over an enclosure, which holds its own
    /// rounding: `Interval`, and `Sym` and a dual over it. A question
    /// whose answer a decision turns on is asked at both alike (the ring
    /// composite's pose, `curve_face::composite`).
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
    /// scalar's value channel** ([`crate::NurbsLane::chart_arm`]): an
    /// `f64` bound (`geom-core` README, DL5.2's bound row). Where the chart
    /// is a screw's wall, `screw` is its net's reading, and the arm is the
    /// whole wall's (`crate::offset_meters`' `screw_arm`).
    ///
    /// # Errors
    ///
    /// [`crate::ChartArmRefusal`], the lane's own.
    fn chart_arm(
        chart: &geom::NurbsSurface<Self::Value>,
        screw: Option<&geom::surfaces::screw_fit::ScrewNet>,
        p: geom_core::Point3<Self::Value>,
        reach: Self::Value,
    ) -> Result<f64, crate::ChartArmRefusal>;

    /// **Which side of a spline chart a span leaves an end to**, on this
    /// scalar's value channel ([`crate::curve_face::chart_departure`], which
    /// says what each parameter is).
    fn chart_departure<N: geom_core::Names>(
        name: N,
        carrier: &Curve3<Self::Value>,
        span: ((Self::Value, Self::Value), crate::curve_pair::SpanEnd),
        surface: &Surface<Self::Value>,
        outward: Vec3<Self::Value>,
        band: Band,
    ) -> Option<Leaves>;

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

    /// **The one point a spline wall stands on a plane at, on this
    /// scalar's value channel** ([`crate::wall_touch::wall_touch`]), the
    /// wall and the plane read on their brackets, which hold every pose
    /// the scalar stands for.
    fn wall_touch(
        wall: (&geom::NurbsSurface<Self::Value>, bool),
        origin: geom_core::Point3<Self::Value>,
        outward: geom_core::Vec3<Self::Value>,
        band: Band,
    ) -> Option<WallTouch>;

    /// **Where a spline wall comes near a plane, on this scalar's value
    /// channel** ([`crate::wall_touch::wall_near`]), read as
    /// [`Self::wall_touch`] is.
    fn wall_near(
        wall: &geom::NurbsSurface<Self::Value>,
        origin: geom_core::Point3<Self::Value>,
        outward: geom_core::Vec3<Self::Value>,
        band: Band,
    ) -> Option<NearBall>;

    /// **The reader of a spline chart's curvature arm on this scalar's
    /// value channel** ([`crate::NurbsLane::chart_arm`]), so an edge's
    /// class is read there as a build at that scalar reads it.
    fn arm_reader() -> crate::ArmReader<Self::Value>;
}

/// [`ValueLanes::chart_arm`]'s reading: a screw's wall by its net,
/// and any other chart by `read`.
// sole-bounds: payload — the reach's two ends, a run of offsets that the arm is bounded over whole
fn arm_of<T: geom_core::Bounds>(
    screw: Option<&geom::surfaces::screw_fit::ScrewNet>,
    reach: T,
    read: impl FnOnce() -> Result<f64, crate::ChartArmRefusal>,
) -> Result<f64, crate::ChartArmRefusal> {
    match screw {
        Some(net) => crate::offset_meters::screw_arm(net, reach.ends()),
        None => read(),
    }
}

/// **A scalar whose value channel reads through the lanes too**: what code
/// generic over a deciding scalar asks of it. Its methods are
/// [`ValueLanes`]', and [`Real::Value`] has them as well, so a reading that
/// gathers at `T` can decide on the values by the same code
/// (`geom-core` README, DL5.3: a selection is taken on the value alone).
///
/// Every scalar with the lanes has it: a scalar that carries no tangent is
/// its own value, and a dual's value is its base scalar.
///
/// It hands out no bracket, of the scalar or of its value, as
/// [`ValueLanes`] hands out none:
///
/// ```compile_fail,E0277
/// fn reads<T: geom_brep::ScalarLanes>(x: T::Value) -> bool {
///     geom_core::Bounds::ends(x).is_some()
/// }
/// ```
///
/// ```compile_fail,E0277
/// fn reads<T: geom_brep::ScalarLanes>(x: T) -> bool {
///     geom_core::Bounds::ends(x).is_some()
/// }
/// ```
pub trait ScalarLanes:
    ValueLanes
    + Decide<Value: ValueLanes + crate::curve_face::StoresCrossing>
    + crate::curve_face::StoresCrossing
{
}

impl<T> ScalarLanes for T where
    T: ValueLanes
        + Decide<Value: ValueLanes + crate::curve_face::StoresCrossing>
        + crate::curve_face::StoresCrossing
{
}

/// **Which reading of the within-band reader** ([`read`]) a
/// [`ValueLanes::within_band`] call takes.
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
/// - **spheroid**: a sphere's of the lesser radius, of the image there, over
///   the least that the map draws a length by
///   ([`crate::implicit`]'s `conic_spheroid_form`);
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
    // Its stage decides distances.
    if surface.kind() == geom::SurfaceKind::EllipticCylinder {
        return Some(zero);
    }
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

/// [`crate::wall_touch::wall_touch`] on the brackets of a certifying
/// scalar's numbers.
fn wall_touch_on_brackets<T: CertifiedEnclosure>(
    (wall, same_sense): (&geom::NurbsSurface<T>, bool),
    origin: geom_core::Point3<T>,
    outward: geom_core::Vec3<T>,
    band: Band,
) -> Option<WallTouch> {
    use geom_core::scalar_map::Reads;
    crate::wall_touch::wall_touch(
        (&wall.read_brackets_whole()?, same_sense),
        origin.read_brackets_whole()?,
        outward.read_brackets_whole()?,
        band,
    )
}

/// [`crate::wall_touch::wall_near`], as [`wall_touch_on_brackets`].
fn wall_near_on_brackets<T: CertifiedEnclosure>(
    wall: &geom::NurbsSurface<T>,
    origin: geom_core::Point3<T>,
    outward: geom_core::Vec3<T>,
    band: Band,
) -> Option<NearBall> {
    use geom_core::scalar_map::Reads;
    crate::wall_touch::wall_near(
        &wall.read_brackets_whole()?,
        origin.read_brackets_whole()?,
        outward.read_brackets_whole()?,
        band,
    )
}

/// The scalars whose method is the reader.
macro_rules! the_reader {
    ($($scalar:ty, $rounded:expr),*) => {$(
        impl ValueLanes for $scalar {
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
                screw: Option<&geom::surfaces::screw_fit::ScrewNet>,
                p: geom_core::Point3<Self>,
                reach: Self,
            ) -> Result<f64, crate::ChartArmRefusal> {
                arm_of(screw, reach, || {
                    crate::NurbsLane::<Self>::certified().chart_arm(chart, p, reach)
                })
            }

            fn chart_departure<N: geom_core::Names>(
                name: N,
                carrier: &Curve3<Self>,
                span: ((Self, Self), crate::curve_pair::SpanEnd),
                surface: &Surface<Self>,
                outward: Vec3<Self>,
                band: Band,
            ) -> Option<Leaves> {
                crate::curve_face::chart_departure::departure(
                    name, carrier, span, surface, outward, band,
                )
            }

            fn arm_reader() -> crate::ArmReader<Self::Value> {
                crate::NurbsLaneOf::arm_reader(crate::NurbsLane::<Self>::certified())
            }

            fn wall_near(
                wall: &geom::NurbsSurface<Self>,
                origin: geom_core::Point3<Self>,
                outward: geom_core::Vec3<Self>,
                band: Band,
            ) -> Option<NearBall> {
                wall_near_on_brackets(wall, origin, outward, band)
            }

            fn wall_touch(
                (wall, same_sense): (&geom::NurbsSurface<Self>, bool),
                origin: geom_core::Point3<Self>,
                outward: geom_core::Vec3<Self>,
                band: Band,
            ) -> Option<WallTouch> {
                wall_touch_on_brackets((wall, same_sense), origin, outward, band)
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

the_reader!(f64, true);
the_reader!(geom_core::Interval, false);
#[cfg(feature = "probe")]
the_reader!(geom_core::Probe, true);

// bounds: within-band — PR 7898 (2026-11-30), the within-band reader at limb 2's bound, bounded on
// certifying scalars with both bracket doors; necessity in geom-core real.rs
impl<T: ValueLanes> ValueLanes for geom_core::Sym<T>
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
        screw: Option<&geom::surfaces::screw_fit::ScrewNet>,
        p: geom_core::Point3<Self>,
        reach: Self,
    ) -> Result<f64, crate::ChartArmRefusal> {
        arm_of(screw, reach, || {
            crate::NurbsLane::<Self>::certified().chart_arm(chart, p, reach)
        })
    }

    fn chart_departure<N: geom_core::Names>(
        name: N,
        carrier: &Curve3<Self>,
        span: ((Self, Self), crate::curve_pair::SpanEnd),
        surface: &Surface<Self>,
        outward: Vec3<Self>,
        band: Band,
    ) -> Option<Leaves> {
        crate::curve_face::chart_departure::departure(name, carrier, span, surface, outward, band)
    }

    fn arm_reader() -> crate::ArmReader<Self::Value> {
        crate::NurbsLaneOf::arm_reader(crate::NurbsLane::<Self>::certified())
    }

    fn wall_near(
        wall: &geom::NurbsSurface<Self>,
        origin: geom_core::Point3<Self>,
        outward: geom_core::Vec3<Self>,
        band: Band,
    ) -> Option<NearBall> {
        wall_near_on_brackets(wall, origin, outward, band)
    }

    fn wall_touch(
        (wall, same_sense): (&geom::NurbsSurface<Self>, bool),
        origin: geom_core::Point3<Self>,
        outward: geom_core::Vec3<Self>,
        band: Band,
    ) -> Option<WallTouch> {
        wall_touch_on_brackets((wall, same_sense), origin, outward, band)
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
        impl<D: geom_core::Tangent<$base>> ValueLanes for geom_core::Dual<$base, D>
        where
            Self: Decide<Value = $base>,
        {
            const ROUNDED: bool = <$base as ValueLanes>::ROUNDED;

            fn within_band(
                reader: Reader,
                carrier: &Curve3<$base>,
                params: ($base, $base),
                surface: &Surface<$base>,
                band: Band,
            ) -> Result<BandReading, BandRefusal> {
                <$base as ValueLanes>::within_band(reader, carrier, params, surface, band)
            }

            fn chart_arm(
                chart: &geom::NurbsSurface<$base>,
                screw: Option<&geom::surfaces::screw_fit::ScrewNet>,
                p: geom_core::Point3<$base>,
                reach: $base,
            ) -> Result<f64, crate::ChartArmRefusal> {
                <$base as ValueLanes>::chart_arm(chart, screw, p, reach)
            }

            fn chart_departure<N: geom_core::Names>(
                name: N,
                carrier: &Curve3<$base>,
                span: (($base, $base), crate::curve_pair::SpanEnd),
                surface: &Surface<$base>,
                outward: Vec3<$base>,
                band: Band,
            ) -> Option<Leaves> {
                <$base as ValueLanes>::chart_departure(name, carrier, span, surface, outward, band)
            }

            fn arm_reader() -> crate::ArmReader<Self::Value> {
                <$base as ValueLanes>::arm_reader()
            }

            fn wall_near(
                wall: &geom::NurbsSurface<$base>,
                origin: geom_core::Point3<$base>,
                outward: geom_core::Vec3<$base>,
                band: Band,
            ) -> Option<NearBall> {
                <$base as ValueLanes>::wall_near(wall, origin, outward, band)
            }

            fn wall_touch(
                (wall, same_sense): (&geom::NurbsSurface<$base>, bool),
                origin: geom_core::Point3<$base>,
                outward: geom_core::Vec3<$base>,
                band: Band,
            ) -> Option<WallTouch> {
                <$base as ValueLanes>::wall_touch((wall, same_sense), origin, outward, band)
            }

            fn grow(
                supports: [&Surface<$base>; 2],
                sides: [crate::SurfaceSide; 2],
                edge: crate::growth::Stretch<$base>,
                extent: f64,
                ask: (crate::growth::Grown, $base),
                band: Band,
            ) -> Result<crate::growth::Growth, crate::growth::GrowthRefusal> {
                <$base as ValueLanes>::grow(supports, sides, edge, extent, ask, band)
            }

            fn went_over(
                region: &crate::growth::Region,
                supports: [&Surface<$base>; 2],
                sides: [crate::SurfaceSide; 2],
                edge: crate::growth::Stretch<$base>,
            ) -> bool {
                <$base as ValueLanes>::went_over(region, supports, sides, edge)
            }
        }
    )*};
}

the_base!(f64, geom_core::Interval);
