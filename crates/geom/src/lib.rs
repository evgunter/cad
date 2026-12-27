//! Analytic and NURBS geometry: the [`Curve3`] and [`Surface`] closed
//! enums, their evaluators, the validated NURBS payloads behind their
//! universal-fallback variants, and the fitting, projection,
//! composition and box machinery those payloads carry.
//!
//! The two halves live in [`curves`] and [`surfaces`]; each module's
//! docs carry the conventions specific to its own entity kinds. What
//! they share is stated once and only once: the parameterization
//! conventions below; the §6.1 point-projection policy, whose four
//! constants are re-exported here; the azimuthal frame convention;
//! and the control-net helpers the three NURBS payloads are built
//! from. The last three live in interior modules — they carry the
//! argument, not API, and the names a consumer needs are at this
//! root.
//!
//! One door is deliberately absent, and is named here so its absence
//! reads as a decision rather than an omission: **iso-curve
//! extraction** from a NURBS payload belongs to the EdgeDescription
//! layer, under a placement rule stated and argued in `geom-brep`'s
//! `nurbs_iso` module docs.
//!
//! **The decisions several crates read or mint under** live in the
//! module [`rows`]: the readers of the spiric regime up to `geom_brep`
//! ([`SpiricReader`]) and what any reader states ([`SpiricRegimeSites`]),
//! every producer of a radius
//! ([`RadiusMint`]), and the ring's own ([`RingConvention`]).
//!
//! # Conventions (normative, stated once)
//!
//! These are the parameterization conventions every consumer — edges,
//! pcurves, tessellation — derives from. They are conventions in D2's
//! sense: data like `u_ref` *carries* a convention (where θ = 0 lives)
//! and is therefore never recomputable from the locus alone.
//!
//! - **Units (D6):** lengths in meters, angles in radians.
//! - **Entities are complete loci.** A [`Curve3`] is the *whole*
//!   infinite line or full circle — never a segment or arc; a
//!   [`Surface`] is the whole infinite plane, the full cylinder, both
//!   cone nappes. Bounds are the *topology's*: an edge bounds a
//!   carrier curve by a parameter interval its construction states from
//!   what defines it, certified against its **vertices** (the
//!   [`curves`] module docs), and a face bounds a carrier surface by its
//!   loops.
//! - **Evaluators do not range-reduce.** `sin_cos` is total on ℝ and
//!   evaluation is the same fixed formula at every parameter — no
//!   comparison, no seam special-case. As loci the azimuthal kinds are
//!   2π-periodic exactly, in the reals. Consumers that need a
//!   canonical representative reduce explicitly with
//!   [`geom_core::Real::reduce_periodic`] (θ mod 2π, seam blur
//!   documented there).
//! - **The bit-identity policy for periodicity, stated honestly:**
//!   floating-point evaluation promises **no** bit-level periodicity.
//!   2π is not representable, so `θ + k·fl(τ)` is a *different real
//!   parameter* than `θ + 2πk`; evaluations at the two f64 parameters
//!   agree to rounding (ulps scaled by `k` and by `r`), never bitwise —
//!   and range reduction itself rounds, so reduced evaluation is also
//!   value-close, not bit-identical. What IS promised: evaluation is a
//!   pure function (same input bits → same output bits, D9), and at the
//!   interval scalar the enclosure of an evaluation contains the true
//!   image of every parameter in the input enclosure — the containment
//!   form of periodicity (evaluate over `θ + k·Real::tau()` at interval
//!   type and the true periodic image is enclosed).
//! - **A carrier's frame is a rigid motion; a line's direction is a unit
//!   vector.** The `axis`/`u_ref` frame of every analytic kind but the
//!   line (a plane's `normal`/`u_ref` among them) is a [`Frame`], which
//!   holds a [`geom_core::RigidMotion`]: unit and square as a property of
//!   the type. A construction mints its frame, or states one and squares
//!   it with no decision ([`Frame::new`]), where a degenerate statement
//!   is poison. A line's `dir` is a [`geom_core::UnitVec3`], so its
//!   parameter is arc length: a construction hands it a frame's axis, a
//!   chord ([`Line::chord`], the segment its span `(0, length)`), an
//!   isometry's image of a direction or a swing in one frame's plane, and
//!   a file hands it any three numbers that name one
//!   ([`geom_core::UnitVec3::stated`], whose `None` the import refuses
//!   typed).
//!   **A cylinder's and a sphere's radius is decided where the
//!   surface is minted**: the field is a [`Radius`], a size decided
//!   positive on the run's band (an import's on the file's band, the
//!   wider of `ε_in` and the run's ε), so no reader of the surface decides
//!   its sign again (DESIGN `[sizes]`). A torus's radii are likewise a
//!   [`RingTorus`], decided a ring on that band, and a spindle sheet's
//!   datums a [`SpindleSheet`], decided a sheet's on it, and a
//!   spheroid's radii [`SpheroidRadii`]. An elliptic cylinder's
//!   semi-axes are two [`Radius`]es ([`SectionAxes`]), not decided apart.
//!   **A cone's slope is exact**: the field is a [`ConeSlope`],
//!   positive and finite by its one mint, with no band.
//!   **At rest, `topo`'s tier-3 check 1 reads what no type holds**: a
//!   stored point that is not a finite number, and a direction that is
//!   the zero vector. Every scalar datum of an analytic surface or a
//!   conic is held inside its convention by its type (a radius, a ring,
//!   a sheet, a spheroid's radii, a section's semi-axes, a cone's slope, a conic's [`Size`](geom_core::Size)s, a
//!   spiric's torus's ring), so check 1 reads none. It reads no frame: the
//!   `axis`/`u_ref` frame of a cylinder of either kind, cone, sphere, spheroid, torus, circle,
//!   ellipse or spiric is a [`Frame`], a `RigidMotion`, unit and square
//!   by its type (fork 274 decision 1), so no gate reads it back from
//!   its entries. At an enclosure scalar those entries enclose a
//!   rotation; at `f64` they are read as the rotation they hold. Nor does it
//!   certify a line's `dir`, unit by its type, or a plane's unit
//!   `normal` — each spans the same locus at any length. A spline's stored datum is its
//!   control net, and the same check refuses a net — a face's or an
//!   edge carrier's — carrying a control point that is not a finite
//!   number (NaN or `±∞`); its weights and knots are refused
//!   non-finite on their value channel at construction.
//!
//! # Totality and poison (geom-core's policy, inherited)
//!
//! Every evaluator is **total**: no panic, no `Result`. Out-of-domain
//! cases produce the scalar's poison value (NaN at `f64`, NaI/empty at
//! the interval scalar) which flows through values and is caught at the
//! predicate/certification layer (D4 ¶2).
//!
//! **A NURBS net describes something.** A curve or surface value is
//! always a description: "this face has no surface yet" is a fact about
//! a body mid-construction and lives on the body's surface slot in
//! `topo`, never in a net. So poison in a net is only ever corruption,
//! and the one question asked of a net is whether every control point
//! is a finite number at the scalar's own finiteness
//! ([`NurbsSurface::is_finite`], [`NurbsCurve3::is_finite`]: NaN and
//! `±∞` at `f64`, an enclosure reaching `±∞` or empty at `Interval`).
//! A net that is not finite fails loudly at every consumer that
//! evaluates it, and the at-rest validator refuses it by name. The box
//! constructors screen on the same question: a net with one
//! non-finite coordinate bounds its locus on no axis, so it yields the
//! poison box, which overlaps everything.
//!
//! # Evaluation-code discipline
//!
//! All evaluation *arithmetic* here is comparison-free ring/trig code:
//! `sin_cos` is the trig primitive, no fused operations, fixed
//! documented association orders (D9). The enum evaluators are bounded
//! by [`geom_core::spline::SpanLocate`] (as the **sole bound** — a
//! sealed `Real` subtrait, the same style rule as `Bounds`): NURBS
//! evaluation needs per-instantiation knot-span *selection*, a
//! structure decision the seam localizes per scalar (its module docs
//! carry each instantiation's semantics and the `Dual` kink
//! convention). The bound adds no comparison surface to generic code.
//! Everything instantiates at `f64`, `Probe`, `Dual<f64>`, `Interval`,
//! and `Dual<Interval>` — the derivative-vs-dual consistency and
//! enclosure-containment test axes rely on exactly that.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
mod azimuth;
pub mod carrier_speed;
mod chart_point;
pub mod cover;
pub mod curves;
mod datum;
mod ellipse_arc;
mod frame;
mod memo;
mod net;
mod periodic;
pub mod places;
pub mod pole_form;
mod projection_policy;
pub mod rows;
mod scalar_lift;
pub mod surfaces;
// Test fixtures; see the module's docs. `doc(hidden)` because the
// rustdoc gate runs `--all-features`.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "test fixtures state their frames and circles raw (clippy.toml, the frame mints)"
)]
pub mod test_support;

pub use azimuth::{
    ANGLE_WINDOW_START, Azimuth, AzimuthCut, LATITUDE_WINDOW_START, Quarter, Window,
    radial_of_legs, separation,
};
pub use chart_point::{
    ChannelRead, ChartAngle, ChartArm, ChartChannels, ChartInverse, ChartPoint, ChartPointRead,
    NoClosedInverse,
};
pub use cover::stored::{Stored, StoredExtent, StoredPoint};
pub use curves::nearest_on::{NearestFound, NearestOn, RatedCurve, RatesOver};
pub use curves::one_foot::{self, FootRead, StoresFoot};
pub use curves::second_derivative::{SecondDerivativeUnbounded, nonrational_second_derivative_sup};
#[cfg(any(test, feature = "test-support"))]
pub use curves::stated_direction;
pub use curves::{
    CarrierEscalation, CarrierRead, CarrierRefusal, Centre, Circle, Clearance, Collocation,
    ComposeError, ComposeSeam, Conic, ConicPoly, ConicRead, Curve3, CurveData, CurveDatum,
    CurveKind, CurveWindow2, CurveWindow3, Ellipse, EllipseFrame, EllipseInvalid,
    FIT_REMOVAL_BUDGET, FitError, FitOutcome, Foot, FootParam, Line, LinePair, MajorFrame, Nearest,
    NurbsCurve2, NurbsCurve3, OnCarrier, PERIODIC_DEGREE, PERIODIC_MIN_KNOTS, ParamSide,
    PeriodicError, PeriodicNurbs3, PeriodicViewError, PieceRead, PieceStep, PieceWalkRefusal,
    Position, Projection2, Projection3, ProjectionRun2, ProjectionRun3, Ray, RefitSkip, SeamSide,
    Sought, SpeedsBySpan, SpiricFrame, SpiricInvalid, SpiricRegime, SpiricWindow, arc_past,
    compose_chain, conic_period, crest_roots, ellipse_level_clearance, jet_product,
    level_clearance, spiric_curvature_sup, spiric_f_range, spiric_period,
    spiric_period_rate_bounds, spiric_radial, spiric_rate_bounds, spiric_regime, spiric_window,
    spiric_window_rate_bounds, transcendental,
};
pub use datum::{AnalyticData, DatumValue};
pub use ellipse_arc::{EllipseArc, SpeedIntegrals};
pub use frame::{Frame, plane_offset};
pub use geom_core::{bracket_mid, mid_param};
pub use periodic::periodic_window_may_hold;
pub use rows::{RadiusMint, RingConvention, SpiricReader, SpiricRegimeSites, SpiricSite};
// The §6.1 policy module is interior — its body is the argument for
// these values, not API — but the values themselves are the
// public names both halves' callers have always used.
pub use projection_policy::{Along, PROJECT_MAX_ITERS, PROJECT_SEEDS_PER_SPAN, ProjectionStop};
#[doc(hidden)]
pub use projection_policy::{MUTANT_SITES as PROJECT_MUTANT_SITES, mutant as projection_mutant};
pub use surfaces::{
    AnalyticPairs, AnglePeriods, ApproxSurface, ApproxWindow, ConeSlope, ConeSlopeRefusal,
    CylinderForm, DescribedKind, HalfAngleRefusal, INVERT_FLOOR, INVERT_SAME_FOOT, NotARadius,
    NotARing, NotARingTorus, NotASheet, NotASpheroid, NurbsSurface, OffsetCertificate,
    OffsetClassification, Radius, RadiusNotPositive, RadiusRefusal, RingTorus, RunSide, Screw,
    ScrewCertificate, SectionAxes, SheetApex, SheetSide, SpanBeside, SpheroidEnd, SpheroidMiss,
    SpheroidRadii, SpindleEnd, SpindleMiss, SpindleSheet, SpineMiss, SpineRegular, Surface,
    SurfaceData, SurfaceDatum, SurfaceDescription, SurfaceInversion, SurfaceInversionRefusal,
    SurfaceJet, SurfaceJet3, SurfaceKind, SurfacePairing, SurfaceProjection, SurfaceProjectionRun,
    SurfaceSpec, SurfaceWindow, SweptByScrew, ToSphere, meridian_side, sheet_apex, sheet_distance,
};

/// Review mutants (h7): whether mutant `n` is on (`H7_MUT`).
pub fn h7(n: u32) -> bool {
    static ON: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("H7_MUT").ok().and_then(|x| x.parse().ok())) == Some(n)
}
