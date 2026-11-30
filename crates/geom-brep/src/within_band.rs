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
//!    ([`crate::curve_face::pose`]'s `closed_form_lies`): the coaxial
//!    constant and the meridian deviation of a circle against a torus, the
//!    first-harmonic constant of a conic against a quadric, and a conic's
//!    offset from a plane it is parallel to. Each is the one function the
//!    pose also reads for its other classes; here it answers *within*
//!    alone.
//! 2. **A measured miss at fixed points** ([`measured_miss`]): one
//!    carrier point whose distance from the surface is decided past the
//!    band's escalation `Kε` disproves "every point is within the band".
//!    It answers *off* alone.
//! 3. **The enclosure**: limb 2's rounds
//!    ([`crate::pcurve_cache::limb2_offset_sup`]) decided as the edge
//!    certificate decides them ([`crate::edge_nurbs::limb2`]).
//!
//! The answer carries no scalar. A scalar reaches the reader through its
//! value channel, by [`ScalarLanes::within_band`].

use geom::{Curve3, Surface};
use geom_core::k_stats::decide_reported;
use geom_core::{
    Band, Bounds, CertifiedEnclosure, Decide, Indeterminate, Margin, MarginDiag, Real,
};

use crate::AnalyticRung3Refusal;
use crate::curve_pair::Span;
use crate::pcurve_cache::Limb2Locus;

#[cfg(test)]
mod rows;

/// **The reader's answer** ([`read`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BandReading {
    /// Every point of the carrier over the span is within the band of
    /// the surface.
    Within,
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
    if crate::curve_face::pose::closed_form_lies(&Span::new(carrier, params), surface, band) {
        return Ok(BandReading::Within);
    }
    if let Some(margin) = measured_miss(carrier, params, surface, band) {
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
        Ok(()) => Ok(BandReading::Within),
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
        Ok(BandReading::Within) => Ok(()),
        Ok(BandReading::Off { margin }) => Err(AnalyticRung3Refusal::Limb { operand, margin }),
        Err(BandRefusal::Gap(cause)) => Err(AnalyticRung3Refusal::Escalated {
            operand: Some(operand),
            limb: crate::Rung3Limb::HullValue,
            cause,
        }),
        Err(BandRefusal::Limit(limit)) => Err(limit),
    }
}

/// The parameters stage 2 reads, as fractions of the span, the middle
/// first.
const MISS_POINTS: [f64; 5] = [0.5, 0.0, 1.0, 0.25, 0.75];

/// **Stage 2: a measured miss** — the first of [`MISS_POINTS`] whose
/// point's distance from `surface` is decided past the band, with the
/// classifier's margin, or `None`. Each point's distance is read from
/// below ([`distance_floor`]) in the scalar's arithmetic, so a decided
/// miss is a miss of the carrier, whatever the scalar rounds.
fn measured_miss<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Option<MarginDiag> {
    let twin = crate::pcurve_cache::limb2_twin(surface);
    MISS_POINTS.into_iter().find_map(|k| {
        let t = t0 + (t1 - t0) * T::from_f64(k);
        let floor = distance_floor(&twin, carrier.eval(t))?;
        match decide_reported("within_band_miss", Margin::of(floor), band) {
            Ok(decided) if decided.sign != geom_core::Sign::Zero => Some(decided.margin),
            Ok(_) | Err(_) => None,
        }
    })
}

/// **A point's distance from an analytic surface, from below**, in
/// metres: `|g(p)|` for a signed `g` that is zero on the surface and
/// 1-Lipschitz in space, over its Lipschitz constant — a plane's offset,
/// a sphere's `|p − c| − R`, a wall's `ρ − R`, the double cone's
/// elevation ([`crate::cone_elevation`]) over `√(sin²α + cos²α)`, a
/// torus's `√((ρ − R)² + h²) − r` — read in the surface's orthonormal
/// twin ([`crate::pcurve_cache::limb2_twin`]). `None` for a surface with
/// no such form.
fn distance_floor<T: Decide>(twin: &Surface<T>, p: geom_core::Point3<T>) -> Option<T> {
    let radial = |frame: geom::Frame<T>| {
        let (h, w) = crate::implicit::axial_radial(p, frame.origin(), frame.axis());
        (h, w.norm())
    };
    let g = match *twin {
        Surface::Plane { frame, .. } => (p - frame.origin()).dot(frame.axis()),
        Surface::Sphere { frame, radius, .. } => (p - frame.origin()).norm() - radius,
        Surface::Cylinder { frame, radius, .. } => radial(frame).1 - radius,
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let (sin, cos) = half_angle.sin_cos();
            let (h, rho) = radial(frame);
            crate::implicit::cone_offset(rho, h.abs(), sin, cos)
                / (sin.powi(2) + cos.powi(2)).sqrt()
        }
        Surface::Torus {
            frame,
            major_radius,
            minor_radius,
            ..
        }
        | Surface::Spindle {
            frame,
            major_radius,
            minor_radius,
            ..
        } => {
            let (h, rho) = radial(frame);
            ((rho - major_radius).powi(2) + h.powi(2)).sqrt() - minor_radius
        }
        Surface::Nurbs(_) | Surface::Approx(_) => return None,
    };
    Some(g.abs())
}

/// **What a scalar reads through the certified lanes**: the sealed
/// per-scalar trait of geom-brep. Its implementors are the kernel's
/// scalars; a lane a scalar holds is read off the scalar, and code
/// generic over a deciding scalar reaches a certified reading through
/// its methods, typed at the scalar's value channel ([`Real::Value`]),
/// with no scalar in what comes back.
///
/// At `f64`, `Interval`, the probe and `Sym` over them a method is the
/// certified reading; at `Dual<T>` it forwards to `T`'s, on the dual's
/// value part, so a dual's answer is its base build's, bit for bit
/// (`geom-core` README, DL5.3: a selection reached through the value
/// view).
///
/// Sealed by the lane traits' seal ([`crate::NurbsLaneOf`]'s): the
/// kernel's scalars are its only implementors.
pub trait ScalarLanes: Decide + crate::lane_seal::Sealed {
    /// **The within-band reader** ([`read`]) on this scalar's value
    /// channel: whether `carrier` over `params` stays within `band` of
    /// `surface`, read against the surface's whole carrier (a cone's
    /// double cone), as a pose reads it.
    ///
    /// # Errors
    ///
    /// [`BandRefusal`].
    fn within_band(
        carrier: &Curve3<Self::Value>,
        params: (Self::Value, Self::Value),
        surface: &Surface<Self::Value>,
        band: Band,
    ) -> Result<BandReading, BandRefusal>;
}

/// The scalars whose method is the reader.
macro_rules! the_reader {
    ($($scalar:ty),*) => {$(
        impl ScalarLanes for $scalar {
            fn within_band(
                carrier: &Curve3<Self>,
                params: (Self, Self),
                surface: &Surface<Self>,
                band: Band,
            ) -> Result<BandReading, BandRefusal> {
                read(carrier, params, surface, Limb2Locus::Carrier, band)
            }
        }
    )*};
}

the_reader!(f64, geom_core::Interval);
#[cfg(feature = "probe")]
the_reader!(geom_core::Probe);

impl<T: Real> ScalarLanes for geom_core::Sym<T>
where
    geom_core::Sym<T>: Decide<Value = geom_core::Sym<T>> + Bounds + CertifiedEnclosure,
{
    fn within_band(
        carrier: &Curve3<Self>,
        params: (Self, Self),
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<BandReading, BandRefusal> {
        read(carrier, params, surface, Limb2Locus::Carrier, band)
    }
}

/// A dual's method is its base scalar's, on its value part.
macro_rules! the_base {
    ($($base:ty),*) => {$(
        impl ScalarLanes for geom_core::Dual<$base> {
            fn within_band(
                carrier: &Curve3<$base>,
                params: ($base, $base),
                surface: &Surface<$base>,
                band: Band,
            ) -> Result<BandReading, BandRefusal> {
                <$base as ScalarLanes>::within_band(carrier, params, surface, band)
            }
        }
    )*};
}

the_base!(f64, geom_core::Interval);
