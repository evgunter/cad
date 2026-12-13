//! Carrier-side conic **pcurve constructors** (M5 PR 5, spec §5 — the
//! C4 slice): the 2-D chart images of conic 3-D carriers, closed-form
//! where the chart map keeps the conic exact, fitted through the PR 4
//! machinery where it is transcendental.
//!
//! **Scope honesty**: PR 6 owns per-half-edge cache storage, the
//! meters-through-the-map certification apparatus, and domain-validity
//! semantics (trim containment, the one-branch periodic unwrap). This
//! module provides only the constructors PR 6 will store — pure
//! functions from carrier + chart to a [`NurbsCurve2`] pcurve.
//!
//! # The two chart classes
//!
//! - **Plane charts** ([`ellipse_pcurve_on_plane`]): the chart map is
//!   affine, so a conic maps to a conic — represented EXACTLY as the
//!   rational-quadratic NURBS arc chain (Book §7.3: per-segment middle
//!   weight `w = cos(δ/2)`, shape factor `w₀w₂/w₁² = 1/w² > 1`, the
//!   elliptic class). Affine maps commute with the rational-quadratic
//!   construction (same weights, mapped control points), so the chain
//!   is built directly in chart coordinates from the unit-circle arcs
//!   through the ellipse's frame — locus-exact in ℝ. The NURBS
//!   parameter is the conic's rational one, NOT the eccentric anomaly
//!   θ (exactly C1's grounds for keeping `Ellipse` as the 3-D carrier;
//!   a pcurve is a chart-image cache, where the locus is what
//!   certification consumes). Per-segment symmetry pins the θ
//!   correspondence at parameter 0, ½, 1 of each segment.
//! - **Cylinder charts** ([`ellipse_pcurve_on_cylinder`]): the tilted
//!   section's chart graph is `(u, v(u))` with
//!   `v(u) = v₀ + A·cos u + B·sin u` — transcendental in the chart, so
//!   the pcurve is FITTED (`NurbsCurve2::approximate`, the PR 4 Type-2
//!   loop) over a fixed uniform sample schedule (C6: structure is an
//!   f64-lane artifact, deterministic per D9 — same inputs, same
//!   knots/bits). The azimuth samples are unwrapped continuously from
//!   the arc's start (u values may leave `[0, τ)`; the one-branch
//!   unwrap pin is PR 6's).

use geom::Surface;
use geom::{Curve3, FitError, FitOutcome, NurbsCurve2};
use geom_core::predicate::Band;
use geom_core::spline::KnotVector;
use geom_core::{KERNEL_DEFECT_ENDING, KERNEL_LIMIT_RECOURSE, Point2};

/// Typed refusal of a pcurve constructor.
#[derive(Debug)]
pub enum PcurveError {
    /// The carrier/chart pair is not the lane's (caller bug, loud).
    WrongLane {
        /// What the lane expected.
        expected: &'static str,
    },
    /// The arc span is empty or not finite — no pcurve to build.
    DegenerateSpan,
    /// The arc span exceeds one full period: the rational-quadratic
    /// chain would self-overlap (review n2 — the carrier-side
    /// constructors enforce the same |span| ≤ τ bound certification's
    /// winding gate pins on edges).
    SpanExceedsPeriod,
    /// The rational-quadratic chain's structure refused (unreachable
    /// for valid spans; typed rather than assumed).
    Structure(geom_core::spline::Built<geom_core::spline::SplineError>),
    /// The degree or tolerance asked of the fit is none it takes: degree
    /// 0, a degree its [`PCURVE_FIT_SAMPLES`] samples cannot fit (it
    /// needs `degree + 1` of them), or a tolerance that is not finite
    /// and positive.
    InvalidRequest {
        /// The degree asked for.
        degree: usize,
        /// The tolerance asked for.
        tolerance: f64,
    },
    /// The fit of the samples this door took refused.
    Fit(geom_core::spline::Built<FitError>),
}

impl core::fmt::Display for PcurveError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::WrongLane { expected } => {
                write!(f, "pcurve: wrong lane — this constructor maps {expected}")
            }
            Self::DegenerateSpan => write!(f, "pcurve: degenerate parameter span"),
            Self::SpanExceedsPeriod => write!(
                f,
                "pcurve: the arc span exceeds one full period (a self-overlapping \
                 chain) — split the edge first; certified edges never carry one \
                 (the winding gate)"
            ),
            // The chain is built from a span checked finite, positive and
            // within one period, so its structure refusing is the kernel's.
            Self::Structure(e) => write!(f, "pcurve: {e}. {KERNEL_DEFECT_ENDING}"),
            Self::InvalidRequest { degree, tolerance } => write!(
                f,
                "pcurve: a fit of degree {degree} to tolerance {tolerance} m is none the \
                 fitting loop takes. Recourse: ask for a degree from 1 to {} and a finite \
                 tolerance strictly above zero",
                PCURVE_FIT_SAMPLES - 1
            ),
            // The samples are the door's own: an approximation the kernel
            // chose, or a knot edit no valid sample set reaches.
            Self::Fit(e) => match e.refusal() {
                FitError::KnotAlgebra(_) => write!(f, "pcurve: {e}. {KERNEL_DEFECT_ENDING}"),
                _ => write!(f, "pcurve: {e}. {KERNEL_LIMIT_RECOURSE}"),
            },
        }
    }
}

impl std::error::Error for PcurveError {}

/// The fixed sample count of the cylinder-chart fitting schedule (D9:
/// a named constant, never data-dependent): dense enough that the
/// chord interpolant of the graph is well below any practical fit
/// tolerance over a full period.
pub const PCURVE_FIT_SAMPLES: u32 = 129;

/// The exact rational-quadratic pcurve of an **ellipse arc in a plane
/// chart** (the section plane itself, or any plane containing the
/// ellipse): the arc `θ ∈ [t0, t1]` of the carrier, as a chain of
/// ≤ 90° rational-quadratic segments in chart coordinates
/// (module docs; locus-exact in ℝ).
///
/// # Errors
///
/// [`PcurveError`] — wrong kinds, a degenerate span, or (unreachable
/// for valid spans) a structure refusal.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn ellipse_pcurve_on_plane(
    carrier: &Curve3<f64>,
    plane: &Surface<f64>,
    t0: f64,
    t1: f64,
) -> Result<NurbsCurve2<f64>, PcurveError> {
    let &Curve3::Ellipse(conic_k) = carrier else {
        return Err(PcurveError::WrongLane {
            expected: "an Ellipse carrier into a Plane chart",
        });
    };
    let (center, axis, u_ref) = (
        conic_k.frame().origin(),
        conic_k.axis(),
        conic_k.plane_basis().0,
    );
    let (semi_u, semi_v) = (conic_k.semi_u(), conic_k.semi_v());
    let &Surface::Plane {
        frame: carrier_frame,
    } = plane
    else {
        return Err(PcurveError::WrongLane {
            expected: "an Ellipse carrier into a Plane chart",
        });
    };
    let (q, n, pu) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    let span = t1 - t0;
    if !(span.is_finite() && span > 0.0) {
        return Err(PcurveError::DegenerateSpan);
    }
    if span > core::f64::consts::TAU {
        return Err(PcurveError::SpanExceedsPeriod);
    }
    // Chart frame: S(u, v) = q + pu·u + pv·v with pv = n × pu.
    let pv = n.cross(pu);
    // The ellipse's chart-affine data: E(θ) = c₂ + A₂·cos θ + B₂·sin θ.
    let e_v = axis.cross(u_ref);
    let w0 = center - q;
    let c2 = Point2::new(w0.dot(pu), w0.dot(pv));
    let a2 = Point2::new(u_ref.dot(pu) * semi_u, u_ref.dot(pv) * semi_u);
    let b2 = Point2::new(e_v.dot(pu) * semi_v, e_v.dot(pv) * semi_v);
    // Formed in the principal anomaly and restated in the parameter.
    let (ax, bx) = geom::Conic::harmonic_in_parameter(&conic_k, 1, (a2.x, b2.x));
    let (ay, by) = geom::Conic::harmonic_in_parameter(&conic_k, 1, (a2.y, b2.y));
    let (a2, b2) = (Point2::new(ax, ay), Point2::new(bx, by));
    // D9: all trig through the geom_core::Real routes (libm) — std
    // f64 trig differs cross-platform in the last ulp, and PR 6 will
    // STORE these caches (M2 fix, adversarial review).
    let at = |theta: f64| -> Point2<f64> {
        let (s, c) = geom_core::Real::sin_cos(theta);
        Point2::new(c2.x + a2.x * c + b2.x * s, c2.y + a2.y * c + b2.y * s)
    };
    // Tangent-intersection "shoulder" of the segment [α, α + δ]: the
    // unit-circle shoulder (cos(α+δ/2), sin(α+δ/2))/cos(δ/2) through
    // the same affine map — control points map, weights transfer.
    let shoulder = |alpha: f64, delta: f64| -> Point2<f64> {
        let m = alpha + delta * 0.5;
        let (s, c) = geom_core::Real::sin_cos(m);
        let k = 1.0 / geom_core::Real::cos(delta * 0.5);
        Point2::new(
            c2.x + (a2.x * c + b2.x * s) * k,
            c2.y + (a2.y * c + b2.y * s) * k,
        )
    };
    // ≤ 90° segments (Book §7.3's arbitrary-sweep chain).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let segments = {
        let raw = (span / core::f64::consts::FRAC_PI_2).ceil();
        if raw < 1.0 { 1 } else { raw as usize }
    };
    #[allow(clippy::cast_precision_loss)]
    let delta = span / segments as f64;
    let w_mid = geom_core::Real::cos(delta * 0.5);
    let mut control = Vec::with_capacity(2 * segments + 1);
    let mut weights = Vec::with_capacity(2 * segments + 1);
    let mut knots = Vec::with_capacity(2 * segments + 4);
    knots.extend_from_slice(&[0.0, 0.0, 0.0]);
    control.push(at(t0));
    weights.push(1.0);
    for i in 0..segments {
        #[allow(clippy::cast_precision_loss)]
        let alpha = t0 + delta * i as f64;
        control.push(shoulder(alpha, delta));
        weights.push(w_mid);
        control.push(at(alpha + delta));
        weights.push(1.0);
        #[allow(clippy::cast_precision_loss)]
        let s_end = (i + 1) as f64 / segments as f64;
        if i + 1 < segments {
            knots.extend_from_slice(&[s_end, s_end]);
        }
    }
    knots.extend_from_slice(&[1.0, 1.0, 1.0]);
    let kv = KnotVector::clamped(knots, 2)
        .map_err(|e| PcurveError::Structure(geom_core::spline::Built::new(e)))?;
    NurbsCurve2::new(kv, control, weights)
        .map_err(|e| PcurveError::Structure(geom_core::spline::Built::new(e)))
}

/// The fitted pcurve of a **tilted-section ellipse on its cylinder
/// chart** (module docs): the graph `(u, v(u))` sampled on the fixed
/// [`PCURVE_FIT_SAMPLES`] schedule over the arc's azimuth interval
/// (unwrapped from the start azimuth) and fitted through the PR 4
/// Type-2 loop at `degree` / `tolerance` (chart units — radians on u,
/// meters on v; the meters-through-the-map certification is PR 6's).
///
/// The ellipse must be a section of THIS cylinder (the eccentric
/// anomaly θ then EQUALS the cylinder azimuth up to the seam offset —
/// the plane×cylinder construction's frame fact); the constructor
/// consumes that correspondence and the certification lane downstream
/// re-verifies it in meters.
///
/// # Errors
///
/// [`PcurveError`] — wrong kinds, degenerate spans, or the typed
/// fitting refusals nested whole.
pub fn ellipse_pcurve_on_cylinder(
    carrier: &Curve3<f64>,
    cylinder: &Surface<f64>,
    t0: f64,
    t1: f64,
    degree: usize,
    tolerance: f64,
) -> Result<FitOutcome<NurbsCurve2<f64>>, PcurveError> {
    let Curve3::Ellipse(..) = carrier else {
        return Err(PcurveError::WrongLane {
            expected: "an Ellipse carrier onto its Cylinder chart",
        });
    };
    let Surface::Cylinder { .. } = cylinder else {
        return Err(PcurveError::WrongLane {
            expected: "an Ellipse carrier onto its Cylinder chart",
        });
    };
    let span = t1 - t0;
    if !(span.is_finite() && span > 0.0) {
        return Err(PcurveError::DegenerateSpan);
    }
    if span > core::f64::consts::TAU {
        return Err(PcurveError::SpanExceedsPeriod);
    }
    // The schedule's fixed sample count bounds the degree it can fit.
    if degree == 0
        || degree >= PCURVE_FIT_SAMPLES as usize
        || !(tolerance.is_finite() && tolerance > 0.0)
    {
        return Err(PcurveError::InvalidRequest { degree, tolerance });
    }
    // The chart coordinates of a carrier point (`Surface::chart_point`
    // at the least band: its decisions here only pick which name of the
    // azimuth a sample reads). The first sample's azimuth is named in
    // the angle window (C4); each later one is unwrapped onto the branch
    // of the sample before it, the graph being monotone in θ with steps
    // under π on the schedule.
    let mut points = Vec::with_capacity(PCURVE_FIT_SAMPLES as usize);
    let mut prev_u = 0.0f64;
    for i in 0..PCURVE_FIT_SAMPLES {
        let theta = crate::certify::schedule_param(t0, t1, i, PCURVE_FIT_SAMPLES);
        let Point2 { x: mut u, y: v } = cylinder
            .chart_point(carrier.eval(theta), Band::least())
            .map_err(|_| PcurveError::WrongLane {
                expected: "an Ellipse carrier onto its Cylinder chart",
            })?
            .uv;
        if i > 0 {
            u = geom_core::period::Period::<f64>::angle().near(u, prev_u);
        }
        prev_u = u;
        points.push(Point2::new(u, v));
    }
    NurbsCurve2::approximate(&points, degree, tolerance)
        .map_err(|e| PcurveError::Fit(geom_core::spline::Built::new(e)))
}
