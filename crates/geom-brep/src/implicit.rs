//! Closed-form implicit residuals, gradients, and curvature lever arms
//! for the analytic surfaces — the evaluation substrate of D4 ¶2
//! certification and the dihedral predicate.
//!
//! Every analytic surface kind has a closed-form implicit function whose
//! zero set is the surface. This module exposes it in **dimensionally
//! honest, linearized** form (the M2 PR 1 review's contract): each
//! residual is a length in meters, agreeing with the true signed
//! distance to first order near the surface, so it classifies directly
//! against the run's linear ε — no squared-distance bands, no hidden
//! unit mismatches. The `(q² − r²)/2r` shape is used wherever the
//! natural form is a squared distance: it equals `(|q| − r)·(|q| + r)/2r
//! ≈ |q| − r` near the surface and is smooth through the center (no
//! `abs` kink for the Dual lane to trip on).
//!
//! **Gradients, not chart normals.** [`implicit_gradient`] is the
//! implicit function's spatial gradient — unit-magnitude on the surface,
//! defined off the chart entirely. This is the PR 1 reviewer's contract
//! honored structurally: nothing here ever calls `Surface::normal`, so
//! the cone-apex poison (a chart evaluation) is unreachable from the
//! certification layer. The gradient is still honestly poison exactly
//! where the *surface* is singular (the cone apex has no tangent plane;
//! the gradient's `w/ρ` normalization poisons on the axis) — that is the
//! correct answer, not a limitation.
//!
//! # Formulas (fixed evaluation orders, D9)
//!
//! With `q` the point relative to the surface's anchor, `h = q·axis` the
//! axial component, `w = q − axis·h` the radial component (computed as a
//! vector difference — never as `√(|q|² − h²)`, whose cancellation could
//! go negative and poison), and `ρ = |w|`:
//!
//! | kind | residual (meters) | gradient |
//! |---|---|---|
//! | plane | `(p − origin)·normal` | `normal` |
//! | sphere | `(\|p − c\|² − r²)/2r` | `(p − c)/r` |
//! | cylinder | `(ρ² − r²)/2r` | `w/r` |
//! | cone | `ρ·cos α − \|h\|·sin α` | `(w/ρ)·cos α − axis·copysign(sin α, h)` |
//! | torus, spindle (`R` signed) | `((ρ − R)² + h² − r²)/2r` | `((ρ − R)·(w/ρ) + axis·h)/r` |
//!
//! The cone's `|h|` makes the residual vanish on **both** nappes (the
//! complete locus, per `geom`'s surface conventions); its residual is
//! the exact perpendicular distance to the generator line in the
//! meridian half-plane through the point. A `Nurbs` surface has no
//! implicit form and yields poison throughout (the poison fails
//! certification loudly, D4 ¶2).
//!
//! # Curvature lever arms
//!
//! [`crate::curvature_lever_arm`] is the local "feature scale" an angular
//! comparison at a point turns on (D4 ¶1: an angle means displacement
//! only through a lever arm): the smallest local radius of curvature of
//! the surface at the point. A plane has none — it contributes `+∞`,
//! which is the identity of the `min` lattice the dihedral predicate
//! folds arms with. The cone's arm is the radial distance ρ (→ 0 at the
//! apex: near the apex every feature is tiny and angular classification
//! honestly escalates).
//!
//! # Circle-carrier enclosures, and the one that is SAMPLED
//!
//! The residual of a whole circle or of one arc of it against a
//! surface is enclosed here, for the boolean lane's clearance rungs.
//! Two constructions live behind three doors, and the difference
//! matters to a reader:
//!
//! - **Closed-form**, for the plane, the sphere and the cylinder: the
//!   composed residual is a trigonometric polynomial of degree ≤ 2, so
//!   `conic_residual_harmonics`' `(c₀, A₁, A₂)` bounds both its range
//!   (exactly, for the first-harmonic kinds) and its second
//!   derivative. Nothing is sampled.
//! - **Sampled and CHARGED**, for the torus: the composed residual
//!   carries a `√` of a trigonometric polynomial and has no harmonic
//!   form at all, so [`circle_arc_residual_range`] walks
//!   [`ARC_RESIDUAL_SAMPLES`] sub-arcs and widens the sample hull by
//!   the chord-dip charge `f2·h²/8`. It is a certified enclosure, not
//!   an estimate — but it is a WIDER one, and it is what
//!   [`circle_residual_extremes`] falls back to for that kind.
//!
//! Both are outer bounds, so slack only ever sends a pair to the
//! typed frontier and never clears one that meets; the cost of the
//! second is `K + 1` residual evaluations per call.

use geom::{Conic, Surface};
use geom_core::rounding_charge;
use geom_core::{Mat3, Point3, Real, Rounded, Vec3};

use crate::enters::OutwardNormal;
use crate::harmonic::harmonic_sup_scalar;

/// The scalar's poison value (NaN at `f64`, NaI at the interval scalar).
pub(crate) fn poison<T: Real>() -> T {
    T::from_f64(f64::NAN)
}

/// The all-poison vector.
fn poison_vec<T: Real>() -> Vec3<T> {
    let nan = poison::<T>();
    Vec3::new(nan, nan, nan)
}

/// The axial/radial decomposition `(h, w)` of `p` relative to an anchor
/// point and unit axis: `q = p − anchor`, `h = q·axis`,
/// `w = q − axis·h`. Shared by every axisymmetric form below (fixed
/// order, D9). The forms' running twins ([`conic_cone_residual`] and
/// its siblings) repeat this order term for term to stay bit-identical
/// to it, so it is not [`geom::Line::param_and_offset`], whose division
/// by `|axis|²` the twins do not carry.
/// `ssi::enclose`'s `axial_split` repeats the order over a box, in
/// certification arithmetic, not bit-identical to it.
pub(crate) fn axial_radial<T: Real>(
    p: Point3<T>,
    anchor: Point3<T>,
    axis: Vec3<T>,
) -> (T, Vec3<T>) {
    let q = p - anchor;
    let h = q.dot(axis);
    (h, q - axis * h)
}

/// **A point's elevation off a cone, in metres** — the cone's residual
/// ([`cone_offset`]) at a point. `ρ·cos α − s·sin α`, with `ρ` the point's distance
/// from the axis and `s` its axial height above the apex taken toward
/// the nappe asked about:
///
/// - `None` — the whole DOUBLE cone, the [`Surface::Cone`] carrier as
///   its implicit form states it: `s = |h|`, the nearer nappe. This is
///   [`implicit_residual`]'s cone arm.
/// - `Some(nappe)` — one nappe: `s = h` on [`crate::Nappe::Opening`]
///   (`v > 0`), `−h` on [`crate::Nappe::Mirror`].
///
/// **What it measures.** In the point's meridian half-plane the asked
/// nappe is a ray from the apex, and the expression is the point's
/// signed perpendicular offset from that ray's LINE (positive on the
/// axis-far side). Where `s ≥ 0` the foot of that perpendicular lies on
/// the ray itself, so the value is the exact signed distance to the
/// nappe; with `None` that is every point. Where `s < 0` — a point
/// behind the apex, asked about one nappe — it is a strictly positive
/// LOWER bound on the distance `√(ρ² + s²)` (Cauchy–Schwarz), which is
/// all a carrier verdict needs: definitely off stays definitely off.
pub fn cone_elevation<T: Real>(
    axis: geom::Line<T>,
    half_angle: T,
    nappe: Option<crate::Nappe>,
    p: Point3<T>,
) -> T {
    let geom::Line {
        origin: apex,
        dir: axis,
    } = axis;
    let (s_a, c_a) = half_angle.sin_cos();
    let (h, w) = axial_radial(p, apex, axis.get());
    let s = match nappe {
        None => h.abs(),
        Some(crate::Nappe::Opening) => h,
        Some(crate::Nappe::Mirror) => T::zero() - h,
    };
    cone_offset(w.norm(), s, s_a, c_a)
}

/// The cone residual itself, from a point's distance `rho` from the axis
/// and its height `s` toward the nappe asked about, at `(sin α, cos α)`:
/// `rho·cos α − s·sin α` ([`cone_elevation`]'s arithmetic, for a caller
/// that holds `rho` and `s` already — a coaxial circle's radius and
/// height, or a unit direction's two components).
pub fn cone_offset<T: Real>(rho: T, s: T, sin_a: T, cos_a: T) -> T {
    rho * cos_a - s * sin_a
}

/// **A cone's half-angle's sine and cosine at the scalar it is crossed
/// into**: the stored angle crossed by `cross` first, and the pair taken
/// at the crossed scalar. At an enclosure scalar they then enclose the
/// stored angle's, where crossing the lane's own `sin_cos` would read
/// its rounded values (libm's, at `f64`) as exact points. The one
/// spelling for every reader that carries a cone into certification
/// arithmetic.
pub fn cone_sin_cos<U, S: Real>(half_angle: U, cross: impl FnOnce(U) -> S) -> (S, S) {
    cross(half_angle).sin_cos()
}

/// The linearized implicit residual of `p` against `s`, in meters (the
/// module-doc table). Zero on the surface; agrees with the signed
/// distance to first order near it. Total: poison in, poison out; a
/// carrier with no implicit form (not [`crate::edge_nurbs::is_analytic`])
/// yields poison.
pub fn implicit_residual<T: Real>(s: &Surface<T>, p: Point3<T>) -> T {
    let two = T::from_f64(2.0);
    match *s {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            geom::plane_offset(origin, normal, p)
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            let d2 = (p - center).norm_squared();
            (d2 - radius.get().powi(2)) / (two * radius.get())
        }
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let (_, w) = axial_radial(p, origin, axis);
            (w.norm_squared() - radius.get().powi(2)) / (two * radius.get())
        }
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let apex = frame.origin();
            cone_elevation(
                geom::Line {
                    origin: apex,
                    dir: frame.axis_unit(),
                },
                half_angle.get(),
                None,
                p,
            )
        }
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = s.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let (h, w) = axial_radial(p, center, axis);
            let rho = w.norm();
            let d = rho - major_radius;
            // d and h straddle zero at legitimate on-locus points (the
            // tube's top/bottom circle, the equatorial plane): tight
            // squares via powi(2), not d·d/h·h — bit-identical at f64
            // and the dual value channel, honest [0, hi] enclosures at
            // the interval scalar (the norm_squared rationale, M2 PR 3
            // fix pass). minor_radius is positive conventional data —
            // its square is tight either way; powi(2) keeps the
            // square-discipline tripwire's scope clean.
            (d.powi(2) + h.powi(2) - minor_radius.powi(2)) / (two * minor_radius)
        }
        // STAYS poison after M5 PR 3 gave the variant a payload: a NURBS
        // carrier has no implicit form — foot-point machinery (C2.1,
        // M5 PR 4) owns that story, not this module. `Approx` joins it:
        // the fit is a spline, and an offset description has no
        // implicit form to inherit either.
        Surface::Nurbs(_) | Surface::Approx(_) => poison(),
    }
}

/// The spatial gradient of [`implicit_residual`] at `p` (the module-doc
/// table): unit-magnitude on the surface, so it is the surface's normal
/// direction there — computed entirely from the implicit form, never
/// from the chart (`Surface::normal` is deliberately unreachable from
/// this layer). Honest poison where the surface itself is singular
/// (cone apex / cone axis, torus axis) and for [`Surface::Nurbs`].
pub fn implicit_gradient<T: Real>(s: &Surface<T>, p: Point3<T>) -> Vec3<T> {
    match *s {
        Surface::Plane { frame, .. } => frame.axis(),
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            (p - center) / radius.get()
        }
        Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis());
            let (_, w) = axial_radial(p, origin, axis);
            w / radius.get()
        }
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            let (s_a, c_a) = half_angle.sin_cos();
            let (h, w) = axial_radial(p, apex, axis);
            // w/ρ poisons on the axis (0/0) — including the apex, where
            // no tangent plane exists (honest, per the module docs).
            let w_hat = w.normalize();
            w_hat * c_a - axis * s_a.copysign(h)
        }
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = s.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let (h, w) = axial_radial(p, center, axis);
            let (w_hat, rho) = w.direction_and_length();
            (w_hat * (rho - major_radius) + axis * h) / minor_radius
        }
        // STAYS poison after M5 PR 3 gave the variant a payload: a NURBS
        // carrier has no implicit form — foot-point machinery (C2.1,
        // M5 PR 4) owns that story, not this module.
        // As `Nurbs`, and for the same reason one level in: an
        // approximating surface's stand-in IS a spline, so it has no
        // implicit form either — and its description has none to lend.
        Surface::Nurbs(_) | Surface::Approx(_) => poison_vec(),
    }
}

/// A face's OUTWARD normal at the foot of `p` on a curved carrier: the
/// implicit gradient at `p`, normalized, folded through the face's
/// `sense` bit — the one home of that fold for a reader handed a
/// carrier and the bit rather than a face.
///
/// The level sets of each implicit form here are the carrier's
/// parallel offsets, so the gradient's direction at `p` is the
/// carrier's normal at the point of it nearest `p`, on the carrier or
/// off it, wherever that point is one point; this door reads no
/// residual, and a caller that needs `p` ON `s` certifies it. Where the
/// foot is not one point the answer is no normal of it: poison on a
/// cylinder's axis, a sphere's centre, a cone's axis and a torus's axis
/// or core circle, and on the plane through a cone's apex square to its
/// axis, where the two nappes are equally near, one nappe's normal by
/// the sign of zero. A caller reading a foot guards those loci itself.
///
/// INVARIANT, enforced by the caller and not here: `sense` is a
/// `Face::sense` the caller resolved, never a decided sign. A door that
/// certifies the point onto the chart first folds the RAW gradient it
/// has just certified unit-magnitude; this one normalizes, so the two
/// readings can differ in the last ulps on the same input and neither
/// substitutes for the other.
pub fn implicit_outward_normal<T: Real>(
    s: &Surface<T>,
    sense: bool,
    p: Point3<T>,
) -> OutwardNormal<T> {
    OutwardNormal::from_chart(implicit_gradient(s, p).normalize(), sense)
}

/// **The smallest radius of curvature of `s`**, for a reader that
/// charges a sagitta against the tightest bend — a lower bound on every
/// normal curvature radius, `f64::MAX` for a plane, poison for
/// [`Surface::Nurbs`].
///
/// Per kind: sphere/cylinder — the radius; cone — the radial distance
/// ρ of `p` (a conservative bound on the osculating radius ρ/cos α);
/// torus — `min(r, R − r)`, the smallest principal radius anywhere on
/// the ring. The tube radius `r` is one principal radius everywhere;
/// the other is `r·ρ/|ρ − R|`, which is at least `ρ` and reaches `R − r`
/// on the inner equator, so a fat ring (`R < 2r`) curves hardest ALONG
/// its inner equator. The bound is global rather than local to `p`, the
/// conservative direction: a sagitta is charged over an arm that leaves
/// `p`. A spindle or horn torus (`R ≤ r`) has a curvature singularity on
/// the axis and gets ZERO, so every charge read from it refuses.
pub fn min_radius_of_curvature<T: Real>(s: &Surface<T>, p: Point3<T>) -> T {
    let toward = |side| min_radius_of_curvature_toward(s, p, side);
    toward(SurfaceSide::Inner).min(toward(SurfaceSide::Outer))
}

/// **The radius within which `surface` is one graph over its tangent
/// plane at `p`, out to `spread`**: its least radius of curvature
/// ([`min_radius_of_curvature`], global for a plane, cylinder,
/// sphere or torus, whose other sheets lie at least twice that away). A
/// cone's is its parallel's radius at `p` less `spread`, the least within
/// the reach, and no more than `p`'s distance from its other nappe, at
/// least `|p − apex|·sin 2α`.
#[must_use]
pub fn one_sheet_radius<T: Real>(surface: &Surface<T>, p: Point3<T>, spread: T) -> T {
    let radius = min_radius_of_curvature(surface, p);
    match *surface {
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let nappe = (p - frame.origin()).norm() * (T::from_f64(2.0) * half_angle.get()).sin();
            (radius - spread).min(nappe)
        }
        _ => radius,
    }
}

/// **A side of a surface, named against its chart normal** (the
/// implicit gradient).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceSide {
    /// The side the chart normal points AWAY from: inside a sphere,
    /// cylinder or cone, inside a torus's tube.
    Inner,
    /// The side the chart normal points into.
    Outer,
}

/// **The smallest radius of curvature among the bends of `s` that turn
/// TOWARD one side of it** — [`min_radius_of_curvature`] with each
/// principal curvature signed, `f64::MAX` where nothing bends toward that
/// side, poison for [`Surface::Nurbs`].
///
/// A normal curvature turns toward [`SurfaceSide::Inner`] exactly where
/// [`implicit_hessian_form`] is positive.
///
/// Per kind, inner | outer: plane — none | none; sphere/cylinder — the
/// radius | none; cone — the radial distance ρ of `p` | none, the
/// generator being straight; torus — the tube radius `r` | `R − r`.
///
/// The cone's `ρ` bounds its osculating radius `ρ/cos α` from below at
/// `p` itself, not at points nearer the apex, where `ρ` is smaller. On
/// the torus the tube bend `1/r` turns inward everywhere, and the
/// circumferential bend `(ρ − R)/(ρ·r)` turns inward where `ρ > R`, more
/// gently than the tube, and outward where `ρ < R`, hardest on the inner
/// equator at `1/(R − r)`; the outer bound is global over the ring for
/// the reason [`min_radius_of_curvature`]'s is, and is ZERO on a spindle
/// or horn torus (`R ≤ r`), whose axis points bend outward without
/// bound.
pub fn min_radius_of_curvature_toward<T: Real>(
    s: &Surface<T>,
    p: Point3<T>,
    side: SurfaceSide,
) -> T {
    match (s, side) {
        (Surface::Plane { .. }, _)
        | (
            Surface::Sphere { .. } | Surface::Cylinder { .. } | Surface::Cone { .. },
            SurfaceSide::Outer,
        ) => T::from_f64(f64::MAX),
        (Surface::Torus { ring, .. }, SurfaceSide::Outer) => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            (major_radius - minor_radius).max(T::zero())
        }
        // A sheet bends without bound toward one side at its apexes:
        // the lemon's circumferential bend `(ρ − R)/(ρ·r)` turns inward,
        // the apple's outward where `ρ < R`. Zero on both sides is the
        // bound that holds on either sheet.
        (Surface::Spindle { .. }, _) => T::zero(),
        // The rest bend toward their inside at their principal radius:
        // a sphere's or a cylinder's radius, a torus's tube, a cone's
        // parallel at `p`; a spline is poison.
        (
            Surface::Sphere { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Torus { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_),
            SurfaceSide::Inner,
        ) => crate::curvature_arm::principal_radius(s, p),
        (Surface::Nurbs(_) | Surface::Approx(_), SurfaceSide::Outer) => poison(),
    }
}

/// The quadratic form `dᵀ (∇²F) d` of [`implicit_residual`]'s Hessian
/// at `p`, along direction `d` (NOT normalized — the form is
/// homogeneous of degree 2 in `d`). With `d` a unit surface tangent,
/// `dᵀ∇²F d / |∇F|` is the surface's **normal curvature** along `d`
/// (signed against the outward implicit gradient) — the second-order
/// jet datum C7's tangency schedule and the second-order sector
/// trilean consume (M5 PR 9).
///
/// Derived per kind from the module-doc forms (fixed order, D9);
/// squares of possibly-zero components go through `powi(2)` (the
/// interval-square rule). Honest poison at surface singularities
/// (cone axis, torus axis) and for [`Surface::Nurbs`].
pub fn implicit_hessian_form<T: Real>(s: &Surface<T>, p: Point3<T>, d: Vec3<T>) -> T {
    match *s {
        // F = (p − o)·n̂: linear, Hessian 0.
        Surface::Plane { .. } => T::zero(),
        // F = (|q|² − r²)/2r: ∇²F = I/r.
        Surface::Sphere { radius, .. } => d.norm_squared() / radius.get(),
        // F = (|w|² − r²)/2r, w = q − a(q·a): ∇²F = (I − aaᵀ)/r.
        Surface::Cylinder { frame, radius, .. } => {
            let axis = frame.axis();
            let d_ax = d.dot(axis);
            (d.norm_squared() - d_ax.powi(2)) / radius.get()
        }
        // F = |w|·cos α − |h|·sin α: away from h = 0 the |h| term is
        // linear; ∇²(|w|) = (I − aaᵀ − ŵŵᵀ)/ρ. Poison on the axis
        // (ρ = 0), as the gradient already is.
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let (apex, axis) = (frame.origin(), frame.axis());
            let (_, c_a) = half_angle.sin_cos();
            let (_, w) = axial_radial(p, apex, axis);
            let (w_hat, rho) = w.direction_and_length();
            let d_ax = d.dot(axis);
            let d_w = d.dot(w_hat);
            (d.norm_squared() - d_ax.powi(2) - d_w.powi(2)) * c_a / rho
        }
        // F = ((ρ − R)² + h² − r²)/2r: ∇²F = ((I − aaᵀ − ŵŵᵀ)·(ρ − R)/ρ
        // + ŵŵᵀ + aaᵀ)/r. Poison on the axis (ρ = 0).
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = s.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let (_, w) = axial_radial(p, center, axis);
            let (w_hat, rho) = w.direction_and_length();
            let d_ax = d.dot(axis);
            let d_w = d.dot(w_hat);
            let d_perp2 = d.norm_squared() - d_ax.powi(2) - d_w.powi(2);
            (d_perp2 * (rho - major_radius) / rho + d_w.powi(2) + d_ax.powi(2)) / minor_radius
        }
        // As `implicit_residual`: no implicit form, so no Hessian of
        // one — for the spline fit or the description behind it.
        Surface::Nurbs(_) | Surface::Approx(_) => poison(),
    }
}

/// How fast `s` leaves the line through `p` along the unit tangent
/// `d`, toward the unit `across` (perpendicular to `d`): the second
/// derivative `−dᵀ(∇²F)d / (∇F·across)` of the surface's graph over
/// the plane normal to `across`, at unit speed along `d`. Equally, the
/// acceleration along `across` of the curve the plane spanned by `d`
/// and `across` cuts from `s` (differentiate `F(c(t)) = 0` twice). A
/// graph only where `∇F·across` is bounded away from zero; poison in,
/// poison out.
pub fn implicit_graph_acceleration<T: Real>(
    s: &Surface<T>,
    p: Point3<T>,
    d: Vec3<T>,
    across: Vec3<T>,
) -> T {
    graph_acceleration(
        implicit_hessian_form(s, p, d),
        implicit_gradient(s, p),
        across,
    )
}

/// [`implicit_graph_acceleration`] from the surface's jet at the point:
/// `form` the Hessian form `dᵀ(∇²F)d` along the unit tangent `d`, and
/// `gradient` `∇F`. `−form / (∇F·across)`.
pub fn graph_acceleration<T: Real>(form: T, gradient: Vec3<T>, across: Vec3<T>) -> T {
    T::zero() - form / gradient.dot(across)
}

/// The Hessian `∇²F` of `s`'s implicit form at `p`, assembled from six
/// [`implicit_hessian_form`] evaluations by polarization (no basis
/// choice beyond the axes). Poison in, poison out.
pub fn implicit_hessian<T: Real>(s: &Surface<T>, p: Point3<T>) -> Mat3<T> {
    let ex = Vec3::new(T::one(), T::zero(), T::zero());
    let ey = Vec3::new(T::zero(), T::one(), T::zero());
    let ez = Vec3::new(T::zero(), T::zero(), T::one());
    let hxx = implicit_hessian_form(s, p, ex);
    let hyy = implicit_hessian_form(s, p, ey);
    let hzz = implicit_hessian_form(s, p, ez);
    let two = T::from_f64(2.0);
    let hxy = (implicit_hessian_form(s, p, ex + ey) - hxx - hyy) / two;
    let hyz = (implicit_hessian_form(s, p, ey + ez) - hyy - hzz) / two;
    let hxz = (implicit_hessian_form(s, p, ex + ez) - hxx - hzz) / two;
    Mat3::from_cols(
        Vec3::new(hxx, hxy, hxz),
        Vec3::new(hxy, hyy, hyz),
        Vec3::new(hxz, hyz, hzz),
    )
}

/// How fast the section `reference ∩ other` leaves the line through
/// `p` along its unit tangent `d`, toward the unit `across` in
/// `reference`'s tangent plane (perpendicular to `d`): the `across`
/// component of the section's acceleration at unit speed along `d`.
/// Differentiating `F(c(t)) = G(c(t)) = 0` twice puts the acceleration's
/// component along `∇F/|∇F|` at `−dᵀ(∇²F)d/|∇F|`, so its `across`
/// component is `(dᵀ(∇²F)d·(∇G·∇F)/|∇F|² − dᵀ(∇²G)d)/(∇G·across)`.
/// Against a plane (`∇²F = 0`) it is [`implicit_graph_acceleration`]
/// of `other`. Poison where either surface is singular at `p` or has
/// no implicit form; unbounded where the two meet tangentially there.
pub fn implicit_section_acceleration<T: Real>(
    reference: &Surface<T>,
    other: &Surface<T>,
    p: Point3<T>,
    d: Vec3<T>,
    across: Vec3<T>,
) -> T {
    let (f, g) = (implicit_gradient(reference, p), implicit_gradient(other, p));
    (implicit_hessian_form(reference, p, d) * g.dot(f) / f.norm_squared()
        - implicit_hessian_form(other, p, d))
        / g.dot(across)
}

/// The trace of [`implicit_hessian_form`]'s Hessian restricted to the
/// tangent plane at `p`, `tr H − n̂ᵀHn̂` with `n̂` the unit gradient: over
/// `|∇F|`, the sum of the principal curvatures, signed against the
/// gradient. Branch-free (no basis choice). Poison in, poison out.
pub(crate) fn implicit_restricted_trace<T: Real>(
    s: &Surface<T>,
    p: Point3<T>,
    n_hat: Vec3<T>,
) -> T {
    let form = |d| implicit_hessian_form(s, p, d);
    form(Vec3::new(T::one(), T::zero(), T::zero()))
        + form(Vec3::new(T::zero(), T::one(), T::zero()))
        + form(Vec3::new(T::zero(), T::zero(), T::one()))
        - form(n_hat)
}

/// The **largest normal-curvature magnitude** of `s` at `p` over its
/// tangent plane (1/meters) — the direction-free second-order datum
/// the C12.2 tangent-contact descent classifies against (M5 PR 9):
/// zero iff the surface osculates its tangent plane (locally
/// plane-like — the under-determined case), definitely positive iff
/// it bends off it in SOME direction.
///
/// Branch-free (no basis choice — D9/equivariance): the Hessian is
/// [`implicit_hessian`]; the tangent-plane restriction's eigen extremum comes
/// from the two invariants `tr_r = tr H − n̂ᵀHn̂` and
/// `det_r = n̂ᵀ adj(H) n̂` (the adjugate identity), giving
/// `|λ|max = |tr_r/2| + √((tr_r/2)² − det_r)`, divided by `|∇F|`.
/// Poison in, poison out (singular points, `Nurbs`).
pub fn implicit_max_normal_curvature<T: Real>(s: &Surface<T>, p: Point3<T>) -> T {
    let g = implicit_gradient(s, p);
    let n_hat = g.normalize();
    let [
        Vec3 {
            x: hxx,
            y: hxy,
            z: hxz,
        },
        Vec3 { y: hyy, z: hyz, .. },
        Vec3 { z: hzz, .. },
    ] = implicit_hessian(s, p).cols();
    let two = T::from_f64(2.0);
    let tr_r = implicit_restricted_trace(s, p, n_hat);
    // Restricted determinant: n̂ᵀ adj(H) n̂ (cofactors, fixed order).
    let adj_xx = hyy * hzz - hyz.powi(2);
    let adj_yy = hxx * hzz - hxz.powi(2);
    let adj_zz = hxx * hyy - hxy.powi(2);
    let adj_xy = hxz * hyz - hxy * hzz;
    let adj_yz = hxy * hxz - hyz * hxx;
    let adj_xz = hxy * hyz - hyy * hxz;
    let det_r = adj_xx * n_hat.x.powi(2)
        + adj_yy * n_hat.y.powi(2)
        + adj_zz * n_hat.z.powi(2)
        + two
            * (adj_xy * n_hat.x * n_hat.y
                + adj_yz * n_hat.y * n_hat.z
                + adj_xz * n_hat.x * n_hat.z);
    let half_tr = tr_r / two;
    // (tr/2)² − det ≥ 0 in ℝ (a real symmetric restriction); the
    // clamp guards rounding, powi keeps the interval square tight.
    let disc = (half_tr.powi(2) - det_r).max(T::zero());
    (half_tr.abs() + disc.sqrt()) / g.norm()
}

/// The subdivision count [`circle_arc_residual_range`] uses, and with
/// it the **resolution law** of every circle-versus-surface clearance
/// the boolean lane decides: over an arc of angular span `Δθ` whose
/// composed residual has second-derivative bound `f2`, the enclosure
/// is the sample hull widened by the chord-dip charge
/// `f2·(Δθ/K)²/8`, so an arc whose true clearance exceeds that charge
/// plus the run's definite threshold clears. The converse does not
/// hold and is not claimed: the sample hull is itself an inner bound
/// on the true range, so an arc can fail to clear for want of a
/// sample rather than for want of room. "The run's definite
/// threshold" is `Band::escalate` — `K_band·ε`, not `ε`, since a
/// margin inside the ambiguity band escalates rather than deciding.
///
/// The charge falls as `K⁻²`. The cost is `K + 1` residual
/// evaluations per call and TWO calls per examined circle ×
/// curved-face pair — the reduction reads the whole carrier and the
/// edge's own arc — so **514 evaluations** at this constant.
///
/// `K = 256` is the ratified value (`docs/CURVED-TORUS-SPEC.md`
/// §PR-2, ruling 3). It is set by the tightest measured consumer: the
/// lily stem's 22° outer-equator seam against the arch's torus
/// carrier clears by 8.6 mm with an arc-scoped `f2` of ~1.4e3 m/rad²,
/// a charge of 0.39 mm — and still resolves against the much looser
/// full-carrier `f2` of 8.36e3, whose charge is 2.3 mm. An adaptive
/// count is not offered until a consumer needs a finer arc than this
/// law admits.
pub const ARC_RESIDUAL_SAMPLES: usize = 256;

/// The factor a CEILING read from the carrier's frame is padded by, so
/// that the `f64` value bounds the true one: the cone's reach `R`
/// ([`conic_cone_harmonics`]) and the torus's reach and surface ceilings
/// ([`ConicTorusHarmonics`]). Each is built from the frame by sums,
/// products, squares and square roots at most a dozen correctly rounded
/// operations deep, every one off by at most the unit roundoff `u`
/// relative to what it forms — or, for the one difference, the torus's
/// `(aa − bb)/2`, to the sum beside it that dominates it. To first order
/// the ceiling is off by well under `32u`, and `64u` doubles that for
/// the second-order terms. A ROUNDING estimate, as
/// [`geom_core::SHORT_CHAIN_ULPS`] is. The torus's floor ([`ring_floor`],
/// four operations from the radii, each off by `u` relative) is divided
/// by it.
// bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
const CEILING_PAD: f64 = 1.0 + 64.0 * geom_core::UNIT_ROUNDOFF;

/// `|F″|` over the whole carrier for a harmonic residual: the true
/// polynomial's `A₁ + 4A₂`, read from the rounded amplitudes with the
/// rounding's own `2²·noise` charged (Bernstein's inequality).
fn harmonic_curvature_bound<T: Real>(h: &ResidualHarmonics<T>) -> T {
    let four = T::from_f64(4.0);
    h.a1 + four * h.a2 + four * h.noise
}

/// The rounding of one SAMPLED residual, [`implicit_residual`] at a
/// point of the conic, bounded over the whole carrier (metres); `None`
/// for the kinds the arc enclosure does not read.
///
/// The point `C₀ + a·û cos θ + b·v̂ sin θ` is rounded at the scale of
/// its own coordinates, `|C₀| + speed_hi`; every later step at the
/// scale of its result. With `D = |C₀ − o| + speed_hi` bounding the
/// point's offset from the surface's anchor `o`, the plane's residual
/// `(p − o)·n` is linear in the point's error; the quadrics' `|⊥(p −
/// o)|² − r²` takes it times `2D`, plus their own squares, over `2r`;
/// the torus's `(ρ − R)² + h² − r²` the same with its offsets bounded
/// by `D + R`. What is charged is the scale the rounding is relative
/// to, never `(|C₀| + D)²`: a point a kilometre out against a
/// micrometre ball rounds its coordinates at a kilometre's ulp, but
/// squares only the micrometre offset.
///
/// **The point is summed from the conic's stored terms**, its centre and
/// semi-axes, so it rounds at their scale, not the point's: a section
/// ellipse centred megametres out sums an in-box point from megametre
/// terms. That is a carrier's stored terms amplifying, which the run's
/// admission rule (`geom_core::tolerance::admissible`) does not cover,
/// and is charged here until
/// `work/oneround/a-conics-point-is-evaluated-from-its-far-centre-not-its-vertex.md`
/// evaluates the point from its vertex. The share over in-box
/// coordinates is not separated out of it.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn sample_rounding<T: Real>(s: &Surface<T>, conic: &dyn Conic<T>) -> Option<T> {
    let two = T::from_f64(2.0);
    let a = conic.speed_hi();
    let at = (conic.frame().origin() - Point3::origin()).norm() + a;
    let offset = |o: Point3<T>| (conic.frame().origin() - o).norm() + a;
    Some(match *s {
        Surface::Plane { frame, .. } => {
            let origin = frame.origin();
            // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
            rounding_charge(at + offset(origin))
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            let d = offset(center);
            // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
            rounding_charge(two * d * at + d.powi(2) + radius.get().powi(2)) / (two * radius.get())
        }
        Surface::Cylinder { frame, radius, .. } => {
            let origin = frame.origin();
            let d = offset(origin);
            // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
            rounding_charge(two * d * at + d.powi(2) + radius.get().powi(2)) / (two * radius.get())
        }
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let center = frame.origin();
            let d = offset(center) + major_radius;
            let four = T::from_f64(4.0);
            // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
            rounding_charge(four * d * (at + d) + two * d.powi(2) + minor_radius.powi(2))
                / (two * minor_radius)
        }
        Surface::Cone { .. } | Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
            return None;
        }
    })
}

/// **The chord-dip charge, spelled once**: how far a C² function of
/// second-derivative bound `f2` can leave the chord of a sub-interval
/// of width `step` — `f2·step²/8`.
pub(crate) fn chord_dip_charge<T: Real>(f2: T, step: T) -> T {
    f2 * step.powi(2) * T::from_f64(0.125)
}

/// The parameter of sample `k` of the arc schedule, **spelled once**.
///
/// `K + 1` parameters across `[t₀, t₁]` in the LERP form, so that
/// `sample(0)` is exactly `t₀` and `sample(K)` is exactly `t₁`. That
/// exactness is load-bearing, not tidiness: the chord-dip argument
/// charges each of the `K` sub-intervals against BOTH of its ends, so
/// a schedule that stops one parameter short leaves the last
/// sub-interval uncharged and the enclosure unsound — a defect no
/// fixture row can see, since it hides wherever the residual's
/// extreme sits in the final cell. Pinned by
/// `the_sample_schedule_reaches_both_ends_of_the_arc`.
fn arc_sample<T: Real>(t0: T, t1: T, k: usize) -> T {
    let f = T::integer(k) / T::from_f64(ARC_RESIDUAL_SAMPLES as f64);
    t0 * (T::one() - f) + t1 * f
}

/// One walk of the schedule, carrying everything BOTH arc readers
/// need: the residual's sample hull, and — for the torus, whose
/// curvature bound is arc-scoped — the radial and axial ranges over
/// the same samples.
///
/// One walk rather than two. The bound and the enclosure are read off
/// the same parameters by construction, so they cannot disagree about
/// which arc they describe, and a torus pair pays `K + 1` residual
/// evaluations instead of `2(K + 1)`.
struct ArcScan<T> {
    /// `(min, max)` of [`implicit_residual`] over the samples.
    residual: (T, T),
    /// `(min, max)` of `|w|` about the torus axis; `(0, 0)` for every
    /// other kind, which reads neither field.
    rho: (T, T),
    /// `max |q·n|` about the torus axis.
    h_abs_hi: T,
}

fn scan_arc<T: Real>(s: &Surface<T>, conic: &dyn Conic<T>, t0: T, t1: T) -> ArcScan<T> {
    let hub = match *s {
        Surface::Torus { frame, .. } => {
            let (tc, tn) = (frame.origin(), frame.axis());
            Some((tc, tn))
        }
        _ => None,
    };
    let at = |k: usize| {
        let p = conic.point_at(arc_sample(t0, t1, k));
        let (rho, h_abs) = hub.map_or((T::zero(), T::zero()), |(tc, tn)| {
            let (h, w) = axial_radial(p, tc, tn);
            (w.norm(), h.abs())
        });
        (implicit_residual(s, p), rho, h_abs)
    };
    let (r0, rho0, h0) = at(0);
    let mut scan = ArcScan {
        residual: (r0, r0),
        rho: (rho0, rho0),
        h_abs_hi: h0,
    };
    for k in 1..=ARC_RESIDUAL_SAMPLES {
        let (r, rho, h_abs) = at(k);
        scan.residual = (scan.residual.0.min(r), scan.residual.1.max(r));
        scan.rho = (scan.rho.0.min(rho), scan.rho.1.max(rho));
        scan.h_abs_hi = scan.h_abs_hi.max(h_abs);
    }
    scan
}

/// A conservative enclosure of [`implicit_residual`] over an **arc**
/// `θ ∈ [t₀, t₁]` of a [`Conic`] carrier, by certified subdivision.
///
/// The residual is sampled at [`ARC_RESIDUAL_SAMPLES`] + 1 parameters
/// spanning the arc and the sample hull is widened by the chord-dip
/// charge of one sub-arc: a C² function leaves the chord of a
/// sub-interval of width `h` by at most `max|F″|·h²/8`, and `f2`
/// encloses `|F″|` over this arc. The consumer's two-endpoint chord
/// dip is its `K = 1` instance. The frame precondition is [`Conic`]'s.
///
/// Returns `(lo, hi)` in METERS (the residual's own linearized units),
/// or `None` for the kinds with no curvature bound at all (cone,
/// NURBS, `Approx`) — the caller keeps its frontier door there.
///
/// Total arithmetic: poison in, poison out. An arc whose `f2` is
/// infinite — a conic that may reach a torus's axis, where the
/// residual has a kink and no finite `|F″|` exists — returns the
/// infinite enclosure by the arithmetic, with no branch to get wrong.
#[must_use]
pub fn conic_arc_residual_range<T: Real>(
    s: &Surface<T>,
    conic: &dyn Conic<T>,
    t0: T,
    t1: T,
) -> Option<(T, T)> {
    let scan = scan_arc(s, conic, t0, t1);
    let f2 = match conic_residual_harmonics(s, conic) {
        Some(h) => harmonic_curvature_bound(&h),
        None => torus_curvature_bound(s, conic, t0, t1, &scan)?,
    };
    let step = (t1 - t0) / T::from_f64(ARC_RESIDUAL_SAMPLES as f64);
    let charge = chord_dip_charge(f2, step) + sample_rounding(s, conic)?;
    Some((scan.residual.0 - charge, scan.residual.1 + charge))
}

/// [`conic_arc_residual_range`] on a circle.
#[must_use]
pub fn circle_arc_residual_range<T: Real>(
    s: &Surface<T>,
    circle: &geom::Circle<T>,
    t0: T,
    t1: T,
) -> Option<(T, T)> {
    conic_arc_residual_range(s, circle, t0, t1)
}

/// A conservative enclosure of [`implicit_residual`] over an ENTIRE
/// [`Conic`] carrier — the M6 door-A rider's algebra, shared with
/// `tangent.rs`'s circle arm: against a **plane**, a **sphere** or a
/// **cylinder** the residual is a trigonometric polynomial of degree at
/// most two in `θ` ([`ConicHarmonics`]; a circle's against a sphere is a
/// first harmonic), and `[c₀ − A₁ − A₂, c₀ + A₁ + A₂]` encloses its
/// range — exactly on a first harmonic, conservatively otherwise (slack
/// only ever widens the returned range, which sends more pairs to the
/// typed frontier, never fewer).
///
/// A **torus** has no harmonic form — the composed residual carries a
/// `√` of a trigonometric polynomial — so the whole turn is enclosed
/// by [`conic_arc_residual_range`] over `[0, τ]` instead. That
/// enclosure is a sampled one and is looser than a closed form would
/// be, in the direction that refuses rather than clears. The two
/// answers are therefore not the same KIND of answer behind one name,
/// and a caller that needs to know which it got must ask the surface
/// (Q7's class; the doc says it here rather than splitting the door).
///
/// Returns `(lo, hi)` in METERS (the residual's own linearized
/// units), or `None` for kinds with neither form (cone, NURBS,
/// `Approx`) — the caller keeps its frontier door there. Total
/// arithmetic: poison in, poison out.
#[must_use]
pub fn conic_residual_extremes<T: Real>(s: &Surface<T>, conic: &dyn Conic<T>) -> Option<(T, T)> {
    if let Some(h) = conic_residual_harmonics(s, conic) {
        // The computed form's extremes, each within the form's rounding.
        let swing = h.a1 + h.a2;
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let extreme = |value: T| Rounded {
            value,
            error: h.noise,
        };
        return Some((
            extreme(h.c0 - swing).lower_end(),
            extreme(h.c0 + swing).upper_end(),
        ));
    }
    conic_arc_residual_range(s, conic, T::zero(), geom::conic_period::<T>().length())
}

/// [`conic_residual_extremes`] on a circle.
#[must_use]
pub fn circle_residual_extremes<T: Real>(
    s: &Surface<T>,
    circle: &geom::Circle<T>,
) -> Option<(T, T)> {
    if let Surface::Sphere {
        frame: carrier_frame,
        radius: r,
        ..
    } = *s
    {
        let sc = carrier_frame.origin();
        // The factored extremes, each charged its own running bound and
        // the frame's defect (`CircleSphereHarmonic`).
        let h = circle_sphere_harmonic(circle, sc, r.get());
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        return Some((
            h.lo.with_charge(h.frame_error).lower_end(),
            h.hi.with_charge(h.frame_error).upper_end(),
        ));
    }
    conic_residual_extremes(s, circle)
}

/// A bound on `|d²F/dθ²|` for [`implicit_residual`] composed with the
/// circle `C(θ) = center + radius·(û·cosθ + v̂·sinθ)` over the WHOLE
/// turn — the curvature term an ARC-SCOPED clearance needs.
/// [`conic_arc_residual_range`] uses the arc-scoped form of the same
/// bound.
///
/// Against a plane/sphere/cylinder the composed residual is
/// `c₀ + A₁cos(θ−φ₁) + A₂cos(2θ−φ₂)` (the second harmonic present
/// only against a cylinder), so differentiating twice multiplies the
/// harmonics by `1` and `4`: `|F″| ≤ A₁ + 4A₂`. Against a torus the
/// bound is the certified one of `docs/CURVED-TORUS-SPEC.md` §PR-2
/// (see `torus_curvature_bound`). With it, a smooth function's dip
/// below its ENDPOINT CHORD is at most `|F″|max·Δθ²/8` — the same
/// total-arithmetic bound the line row uses along a segment, and the
/// reason an arc can clear where the whole circle it rides cannot.
///
/// The frame precondition is [`Conic`]'s.
///
/// `None` for the kinds with no bound at all (cone, NURBS, `Approx`).
/// Total arithmetic: poison in, poison out.
#[must_use]
pub fn circle_residual_curvature_bound<T: Real>(
    s: &Surface<T>,
    circle: &geom::Circle<T>,
) -> Option<T> {
    arc_curvature_bound(s, circle, T::zero(), circle.period().length())
}

/// [`circle_residual_curvature_bound`]'s arc-scoped form, on any
/// [`Conic`]: an enclosure of `|F″|` over `θ ∈ [t₀, t₁]` only.
///
/// The harmonic kinds ignore the arc — their bound is a property of
/// the carrier, and restricting it would need the harmonic phases —
/// so only the torus walks the schedule here.
fn arc_curvature_bound<T: Real>(s: &Surface<T>, conic: &dyn Conic<T>, t0: T, t1: T) -> Option<T> {
    if let Some(h) = conic_residual_harmonics(s, conic) {
        return Some(harmonic_curvature_bound(&h));
    }
    let scan = scan_arc(s, conic, t0, t1);
    torus_curvature_bound(s, conic, t0, t1, &scan)
}

/// The **torus** arm of the curvature bound, over the arc the scan
/// walked. `None` for every other kind.
///
/// This is where the arc earns its keep. With `q = C(θ) − c`,
/// `h = q·n`, `w = q − h·n`, `ρ = |w|` and `d² = (ρ − R)² + h²`, the
/// residual is `(d² − r²)/2r`, so
/// `(d²)″ = 2[(ρ′)² + (ρ−R)ρ″] + 2[(h′)² + h·h″]` and
///
/// ```text
/// |(d²)″| ≤ 2a² + 2·D_max·(a + 2a²/ρ_min) + 2a_h² + 2·H_max·a_h
/// ```
///
/// with `a` the conic's [`Conic::speed_hi`]. Every term is certified:
/// `|w′|, |w″| ≤ a` because a perpendicular projection is a contraction
/// of `C′` and `C″`, both of length at most `a` ([`Conic`]); `ρ′ =
/// w·w′/ρ` gives `|ρ′| ≤ a` and `ρ″ = (|w′|² + w·w″)/ρ − (w·w′)²/ρ³`
/// gives `|ρ″| ≤ a + 2a²/ρ_min`; `h` is an EXACT first harmonic of
/// amplitude `a_h = |(semi_u·û·n, semi_v·v̂·n)|`, so `|h′|, |h″| ≤ a_h` on any arc
/// at all. On a circle `a` is its radius `ρ_c`.
///
/// `D_max` is TWO-SIDED (`max` over both ends of the `ρ` range, not
/// the far end alone) because `|ρ − R|` is largest at whichever end
/// stands further from the spine, and on a circle that crosses the
/// spine radius that is the INNER end. `H_max` is the range of `|h|`,
/// not of `h`: the product `h·h″` is bounded by `|h|·|h″|`, and a
/// signed range whose maximum is negative would bound it by a
/// negative number.
///
/// `ρ_min`, `ρ_max` and `H_max` come from the scan's samples widened
/// by the Lipschitz charge `a·h/2`, since every parameter of the arc
/// is within half a step of a sample and both `ρ` and `h` are
/// `a`-Lipschitz. Scoping them to the arc is what makes the bound
/// usable: on the lily's stem seam the full-carrier `D_max` is 7.86 m
/// against the arc's 0.95 m, an eight-fold difference in the dominant
/// term.
///
/// `ρ_min = 0` — an arc that may reach the axis — divides by zero and
/// yields an infinite (interval lane: poisoned) bound. That is the
/// honest answer: the residual has a kink on the axis. No branch
/// tests for it.
fn torus_curvature_bound<T: Real>(
    s: &Surface<T>,
    conic: &dyn Conic<T>,
    t0: T,
    t1: T,
    scan: &ArcScan<T>,
) -> Option<T> {
    let Surface::Torus { frame, ring, .. } = *s else {
        return None;
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    let tn = frame.axis();
    let two = T::from_f64(2.0);
    // `a` bounds `|C′|` and `|C″|` over the whole carrier ([`Conic`]).
    let a = conic.speed_hi();
    let (a_u, a_v) = conic.along(tn);
    let a_h = (a_u.powi(2) + a_v.powi(2)).sqrt();
    let step = (t1 - t0) / T::from_f64(ARC_RESIDUAL_SAMPLES as f64);
    let lipschitz = a * step.abs() / two;
    // A radius is never negative, so the clamp is the honest floor
    // rather than a guard — and clamping to zero is what hands the
    // through-axis case its infinity.
    let rho_min = (scan.rho.0 - lipschitz).max(T::zero());
    let rho_max = scan.rho.1 + lipschitz;
    let h_max = scan.h_abs_hi + lipschitz;
    let d_max = (rho_min - major_radius)
        .abs()
        .max((rho_max - major_radius).abs());
    let rho_second = a + two * a.powi(2) / rho_min;
    let d2_second =
        two * a.powi(2) + two * d_max * rho_second + two * a_h.powi(2) + two * h_max * a_h;
    Some(d2_second / (two * minor_radius))
}

/// The residual of a [`Conic`] carrier against a sphere or a cylinder
/// wall as a trigonometric polynomial of degree two in its parameter
/// `θ`, in metres of residual:
/// `c₀ + c₁ cos θ + s₁ sin θ + c₂ cos 2θ + s₂ sin 2θ`.
///
/// Both surfaces are the quadric `(|⊥(p − o)|² − r²)/2r`, with `⊥` the
/// identity for a sphere and `x ↦ x − â(â·x)` for a wall about `â`.
/// With `d = C₀ − o`, `e = ⊥d` and `C(θ) − C₀ = a·û cos θ + b·v̂ sin θ`,
/// `⊥(C(θ) − o) = e + a·⊥û cos θ + b·⊥v̂ sin θ` is a first harmonic, so
/// its squared length is EXACTLY this polynomial, `[c₀ − A₁ − A₂,
/// c₀ + A₁ + A₂]` bounds its range, and the coefficients are the roots'
/// own input — the one home of this algebra, read by the whole-turn
/// range here and by the boolean's conic root doors. On a circle against
/// a sphere `c₂` is `(a² − b²)/4r = 0` and `s₂ = ab·(û·v̂)/2r` is
/// rounding: the residual is the first harmonic
/// [`CircleSphereHarmonic`] reads off it.
#[derive(Debug, Clone, Copy)]
pub struct ConicHarmonics<T> {
    /// The constant term.
    pub c0: T,
    /// The first harmonic's cosine coefficient, `2a e·⊥û / 2r`.
    pub c1: T,
    /// The first harmonic's sine coefficient, `2b e·⊥v̂ / 2r`.
    pub s1: T,
    /// The second harmonic's cosine coefficient.
    pub c2: T,
    /// The second harmonic's sine coefficient.
    pub s2: T,
    /// A bound on every magnitude the coefficients are built from (m²,
    /// before the division by [`Self::per`]), the rounding of the
    /// projection included: `(|C₀ − o| + max(|a|, |b|))² + r²` on a sphere
    /// or a wall, and on a cone `cos²α·ρ·(ρ + λ_ρ) + sin²α·h·(h + λ_h)`,
    /// `ρ = |⊥(C₀ − o)| + ρ̃` and `h = |(C₀ − o)·â| + h̃` (`ρ̃`, `h̃` the
    /// sups of the carrier's radial and axial harmonics), each part of
    /// its form at its own factor, and `λ_ρ`, `λ_h` the levers its
    /// projections' rounding enters at (the magnitudes `d·â`, `u·â`,
    /// `v·â`, `⊥d` and `n × u` are formed at, read per component) — the
    /// scale their rounding is charged against.
    ///
    /// **Every charge here reads the semi-axes through
    /// [`Conic::speed_hi`]**, which is `max(|a|, |b|)`: a stored
    /// semi-axis is a `geom_core::Size`, and the reader holds the bound
    /// over an enclosure that reaches below zero, which a size may. This is
    /// the invariant's one statement for this module's charges: these
    /// terms, the cone's reach in [`conic_cone_harmonics`] and
    /// [`conic_axis_distance_floor`]'s terms each read it.
    pub terms: T,
    /// The length the m² form is divided by to give the polynomial:
    /// `2r` on a sphere or a wall, the carrier's reach from the apex on
    /// a cone ([`conic_cone_harmonics`]).
    pub per: T,
    /// A floor on `|F| / |res|` along the carrier, `res` the surface's
    /// [`implicit_residual`]: `1` on a sphere or a wall, where the
    /// polynomial IS the residual. Its ceiling is `1` on every kind, so
    /// `|F| ≤ |res|` everywhere and a definite sign of `F` is the
    /// residual's.
    pub floor: T,
}

/// The quadric arm of [`ConicHarmonics`]: `perp` is the surface's `⊥`.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn quadric_harmonics<T: Real>(
    conic: &dyn Conic<T>,
    origin: Point3<T>,
    r: T,
    perp: impl Fn(Vec3<T>) -> Vec3<T>,
) -> ConicHarmonics<T> {
    let two = T::from_f64(2.0);
    let half = T::from_f64(0.5);
    let (a, b) = conic.semi_axes();
    let d = conic.frame().origin() - origin;
    let e = perp(d);
    let (up, vp) = (perp(conic.u_ref()), perp(conic.v_ref()));
    let (aa, bb) = (a.powi(2) * up.norm_squared(), b.powi(2) * vp.norm_squared());
    let per = two * r;
    #[cfg(test)]
    let c2_bb = if crate::pcurve_cache::mutants::ellipse_term_dropped() {
        a.powi(2) * vp.norm_squared()
    } else {
        bb
    };
    #[cfg(not(test))]
    let c2_bb = bb;
    ConicHarmonics {
        c0: (e.norm_squared() + (aa + bb) * half - r.powi(2)) / per,
        c1: two * a * e.dot(up) / per,
        s1: two * b * e.dot(vp) / per,
        c2: (aa - c2_bb) * half / per,
        s2: a * b * up.dot(vp) / per,
        terms: (d.norm() + conic.speed_hi()).powi(2) + r.powi(2),
        per,
        floor: T::one(),
    }
}

/// [`ConicHarmonics`] of `conic` against the wall
/// `(origin, w_axis, w_radius)`. Frame precondition [`Conic`]'s, and
/// `w_axis` unit, unchecked. Total arithmetic.
#[must_use]
pub fn conic_cylinder_harmonics<T: Real>(
    conic: &dyn Conic<T>,
    wall: geom::Line<T>,
    w_radius: T,
) -> ConicHarmonics<T> {
    let geom::Line {
        origin,
        dir: w_axis,
    } = wall;
    // Named binding so the interval-square tripwire's grep does not
    // false-positive on `a * a.dot(x)` (vector × projection
    // coefficient, not a scalar square) — the blend.rs precedent.
    quadric_harmonics(conic, origin, w_radius, |x: Vec3<T>| {
        let along = w_axis.get().dot(x);
        x - w_axis.get() * along
    })
}

/// [`ConicHarmonics`] of `conic` against the sphere
/// `(s_center, s_radius)`. Frame precondition [`Conic`]'s, unchecked.
/// Total arithmetic.
#[must_use]
pub fn conic_sphere_harmonics<T: Real>(
    conic: &dyn Conic<T>,
    s_center: Point3<T>,
    s_radius: T,
) -> ConicHarmonics<T> {
    quadric_harmonics(conic, s_center, s_radius, |x| x)
}

/// [`ConicHarmonics`] of `conic` against the cone `(apex, c_axis,
/// half_angle)`: its quadric form `Q = cos²α·|⊥q|² − sin²α·(q·â)²`,
/// `q = C(θ) − apex`, over the carrier's reach from the apex
/// `R ≥ max |q|`. Frame precondition [`Conic`]'s, and `c_axis` unit,
/// unchecked. Total arithmetic.
///
/// `⊥q` and `q·â` are first harmonics along the carrier, so `Q` is of
/// degree two, exactly as a wall's form is. Its zero set is the DOUBLE
/// cone, the carrier [`implicit_residual`] states. It is not that
/// residual: on the near nappe `Q = res·g` with
/// `g = ρ cos α + |h| sin α` (`ρ = |⊥q|`, `h = q·â`), and
/// `min(sin α, cos α)·|q| ≤ g ≤ |q|`, so `|F| = |Q|/R` is at most
/// `|res|` everywhere and at least `min(sin α, cos α)·|q|/R` of it.
/// [`ConicHarmonics::floor`] reads that ratio at the carrier's least
/// distance from the apex, bounded below by the range of `|q|²`'s own
/// harmonics less their rounding. It vanishes where the carrier may
/// reach the apex, where the cone's gradient does.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn conic_cone_harmonics<T: Real>(
    conic: &dyn Conic<T>,
    cone: geom::Line<T>,
    half_angle: T,
) -> ConicHarmonics<T> {
    let geom::Line {
        origin: apex,
        dir: c_axis,
    } = cone;
    let two = T::from_f64(2.0);
    let half = T::from_f64(0.5);
    let (sin_a, cos_a) = half_angle.sin_cos();
    let (cc, ss) = (cos_a.powi(2), sin_a.powi(2));
    let (a, b) = conic.semi_axes();
    let (u, v) = (conic.u_ref(), conic.v_ref());
    let d = conic.frame().origin() - apex;
    let perp = |x: Vec3<T>| {
        let along = c_axis.get().dot(x);
        x - c_axis.get() * along
    };
    let (e, up, vp) = (perp(d), perp(u), perp(v));
    // `|⊥q|²`, the wall's form before its `r²` and its division.
    let (aa, bb) = (a.powi(2) * up.norm_squared(), b.powi(2) * vp.norm_squared());
    // `h² = (h₀ + h_u cos θ + h_v sin θ)²`.
    let (h0, hu, hv) = (
        d.dot(c_axis.get()),
        a * u.dot(c_axis.get()),
        b * v.dot(c_axis.get()),
    );
    #[cfg(test)]
    let (c2_bb, c2_hv) = if crate::pcurve_cache::mutants::ellipse_term_dropped() {
        (a.powi(2) * vp.norm_squared(), a * v.dot(c_axis.get()))
    } else {
        (bb, hv)
    };
    #[cfg(not(test))]
    let (c2_bb, c2_hv) = (bb, hv);
    let wall = [
        e.norm_squared() + (aa + bb) * half,
        two * a * e.dot(up),
        two * b * e.dot(vp),
        (aa - c2_bb) * half,
        a * b * up.dot(vp),
    ];
    let height = [
        h0.powi(2) + (hu.powi(2) + hv.powi(2)) * half,
        two * h0 * hu,
        two * h0 * hv,
        (hu.powi(2) - c2_hv.powi(2)) * half,
        hu * hv,
    ];
    // `speed_hi` bounds both semi-axes: the invariant `ConicHarmonics::terms`
    // states.
    let reach_m = d.norm() + conic.speed_hi();
    let pad = T::from_f64(CEILING_PAD);
    let per = reach_m * pad;
    // The form's coefficients are `cos²α` times the wall's, built from
    // magnitudes up to the carrier's reach from the axis, less `sin²α`
    // times the height's, up to its reach along it (each part's centre
    // plus its harmonic's sup): each weighted by its own factor, so a
    // wide cone's tiny `cos²α` charges its large radial terms only that
    // much, and a circle across the axis charges no radial reach to its
    // height.
    // The charge's own read of the second semi-axis (a mutant reads it
    // as the first's, `|a| = |b|`).
    let (b_c, hv_c) = (b, hv);
    #[cfg(test)]
    let (b_c, hv_c) = if crate::pcurve_cache::mutants::charge_circular() {
        (a, a * v.dot(c_axis.get()))
    } else {
        (b_c, hv_c)
    };
    let radial_reach = e.norm() + crate::harmonic::harmonic_sup(up * a, vp * b_c);
    let axial_reach = h0.abs() + harmonic_sup_scalar(hu, hv_c);
    // Each part also carries the rounding of the projections it is read
    // from, which is not relative to the part: `d·â`, `u·â` and `v·â`
    // round at the scale of their products' magnitudes however small
    // the dot comes out, and `⊥d` at `|d|`'s, `v = n × u` at its own
    // products'. Each error enters a coefficient times the part's other
    // factor, so it is charged as the part's reach times its lever —
    // the magnitudes the error is formed at, read per component so an
    // axis-aligned pose (whose dots are exact) is charged nothing: a
    // needle cone's section far from its apex has a radial reach a
    // sliver of `|d|`, and a wide cone's section a height a sliver of
    // its radius.
    let abs_dot =
        |x: Vec3<T>, y: Vec3<T>| (x.x * y.x).abs() + (x.y * y.y).abs() + (x.z * y.z).abs();
    let (n, uu_ref) = (conic.axis(), conic.u_ref());
    let v_abs = Vec3::new(
        (n.y * uu_ref.z).abs() + (n.z * uu_ref.y).abs(),
        (n.z * uu_ref.x).abs() + (n.x * uu_ref.z).abs(),
        (n.x * uu_ref.y).abs() + (n.y * uu_ref.x).abs(),
    );
    let (d_dot, u_dot, v_dot) = (
        abs_dot(d, c_axis.get()),
        abs_dot(u, c_axis.get()),
        abs_dot(v_abs, c_axis.get()),
    );
    let (a_m, b_m) = (a.abs(), b_c.abs());
    let radial_lever = d.norm()
        + T::from_f64(5.0) * d_dot
        + T::from_f64(4.0) * a_m * u_dot
        + b_m * (two * v_abs.norm() + T::from_f64(6.0) * v_dot);
    let axial_lever = two * d_dot + T::from_f64(3.0) * a_m * u_dot + T::from_f64(5.0) * b_m * v_dot;
    let terms = cc * radial_reach * (radial_reach + radial_lever)
        + ss * axial_reach * (axial_reach + axial_lever);
    #[cfg(test)]
    let terms = if crate::pcurve_cache::mutants::cone_terms_unprojected() {
        cc * radial_reach.powi(2) + ss * axial_reach.powi(2)
    } else {
        terms
    };
    let form = |k: usize| (cc * wall[k] - ss * height[k]) / per;
    // `|q|²`'s least value, from its own harmonics, less their rounding.
    let (uu, vv) = (a.powi(2) * u.norm_squared(), b.powi(2) * v.norm_squared());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let near_sq = d.norm_squared() + (uu + vv) * half
        - harmonic_sup_scalar(two * a * d.dot(u), two * b * d.dot(v))
        - harmonic_sup_scalar((uu - vv) * half, a * b * u.dot(v))
        - rounding_charge(reach_m.powi(2));
    let near = near_sq.max(T::zero()).sqrt();
    ConicHarmonics {
        c0: form(0),
        c1: form(1),
        s1: form(2),
        c2: form(3),
        s2: form(4),
        terms,
        per,
        floor: sin_a.min(cos_a) * near / per,
    }
}

/// **A bound on a conic's chart form `|f|` over its whole turn**, in the
/// form's own units, which the projected row converts to metres
/// (`pcurve_cache::projected::Meters`): on a sphere or a wall
/// `|⊥(p − o)|² − r²` (m²), on a cone `cos²α·|⊥q|² − sin²α·(q·â)²` (m²),
/// on a torus `F` (m⁴, [`ConicTorusHarmonics`]). It is the family's own
/// harmonics ([`conic_sphere_harmonics`], [`conic_cylinder_harmonics`],
/// [`conic_cone_harmonics`], [`conic_torus_harmonics`]), each pair read
/// at its exact sup ([`FormSup::harmonics`]), plus the rounding their
/// coefficients carry ([`FormSup::rounding`]: [`rounding_charge`] of
/// their terms, charged twice on the quadrics, whose polynomial is
/// stored divided by [`ConicHarmonics::per`] and is multiplied back
/// here). The charge is what makes the bound hold at `f64`: the torus's
/// degree-four form cancels to `R⁴·ε` of its terms, which is `R²·ε/r`
/// in metres. `None` off those four kinds.
#[must_use]
pub(crate) fn conic_form_sup<T: Real>(
    surface: &Surface<T>,
    conic: &dyn Conic<T>,
) -> Option<FormSup<T>> {
    let quadric = |h: ConicHarmonics<T>| FormSup {
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        harmonics: (h.c0.abs() + harmonic_sup_scalar(h.c1, h.s1) + harmonic_sup_scalar(h.c2, h.s2))
            * h.per,
        rounding: T::from_f64(2.0) * rounding_charge(h.terms),
    };
    Some(match *surface {
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            quadric(conic_sphere_harmonics(conic, center, radius.get()))
        }
        Surface::Cylinder { frame, radius, .. } => {
            let origin = frame.origin();
            quadric(conic_cylinder_harmonics(
                conic,
                geom::Line {
                    origin,
                    dir: frame.axis_unit(),
                },
                radius.get(),
            ))
        }
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let apex = frame.origin();
            quadric(conic_cone_harmonics(
                conic,
                geom::Line {
                    origin: apex,
                    dir: frame.axis_unit(),
                },
                half_angle.get(),
            ))
        }
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let center = frame.origin();
            let h = conic_torus_harmonics(
                conic,
                geom::Line {
                    origin: center,
                    dir: frame.axis_unit(),
                },
                major_radius,
                minor_radius,
            );
            FormSup {
                harmonics: (1..5).fold(h.cos[0].abs(), |sum, k| {
                    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                    sum + harmonic_sup_scalar(h.cos[k], h.sin[k])
                }),
                rounding: rounding_charge(h.terms),
            }
        }
        Surface::Plane { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => {
            return None;
        }
    })
}

/// [`conic_form_sup`]'s answer: `|f| ≤ harmonics + rounding` over the
/// whole turn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FormSup<T> {
    /// The computed polynomial's bound, its harmonics at their sups.
    pub(crate) harmonics: T,
    /// The computed coefficients' distance from the exact ones, charged.
    pub(crate) rounding: T,
}

impl<T: Real> FormSup<T> {
    /// `harmonics + rounding`.
    pub(crate) fn bound(self) -> T {
        self.harmonics + self.rounding
    }
}

/// **A floor on a conic's distance from the axis `(origin, axis)`** over
/// its whole turn: `|⊥(C(θ) − o)|²` is a trigonometric polynomial of
/// degree two, at least its constant less its two harmonics' sups and
/// the rounding their coefficients carry, floored at `0` before the
/// root. `axis` unit, unchecked.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub(crate) fn conic_axis_distance_floor<T: Real>(conic: &dyn Conic<T>, axis: geom::Line<T>) -> T {
    let geom::Line { origin, dir: axis } = axis;
    let (two, half) = (T::from_f64(2.0), T::from_f64(0.5));
    let (a, b) = conic.semi_axes();
    let perp = |x: Vec3<T>| {
        let along = axis.get().dot(x);
        x - axis.get() * along
    };
    let d = conic.frame().origin() - origin;
    let (e, up, vp) = (perp(d), perp(conic.u_ref()), perp(conic.v_ref()));
    let (aa, bb) = (a.powi(2) * up.norm_squared(), b.powi(2) * vp.norm_squared());
    // `speed_hi` bounds both semi-axes: the invariant `ConicHarmonics::terms`
    // states.
    let terms = (d.norm() + conic.speed_hi()).powi(2);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let near_sq = e.norm_squared() + (aa + bb) * half
        - harmonic_sup_scalar(two * a * e.dot(up), two * b * e.dot(vp))
        - harmonic_sup_scalar((aa - bb) * half, a * b * up.dot(vp))
        - rounding_charge(terms);
    near_sq.max(T::zero()).sqrt()
}

/// The conic's running point at `theta` ([`Conic::running_point`]) less
/// `origin`, taken as exact.
fn running_offset<T: Real>(conic: &dyn Conic<T>, theta: T, origin: Point3<T>) -> [Rounded<T>; 3] {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let o = geom_core::running::exact_vec(Vec3::new(origin.x, origin.y, origin.z));
    let p = conic.running_point(theta);
    core::array::from_fn(|i| p[i] - o[i])
}

/// The cone's [`implicit_residual`] at the [`Conic`] point of parameter
/// `theta`, `ρ cos α − |h| sin α` ([`cone_elevation`] with no nappe),
/// carried with a first-order running bound on its rounding
/// ([`Rounded`]): the point's own evaluation (the kind's own [`Conic::point_at`] order, through [`Conic::running_point`]), the axial split, the distance
/// from the axis and the elevation, `sin α` and `cos α` charged an ulp
/// each. `theta`, the frames and the half-angle are taken as exact.
#[must_use]
pub fn conic_cone_residual<T: Real>(
    conic: &dyn Conic<T>,
    cone: geom::Line<T>,
    half_angle: T,
    theta: T,
) -> Rounded<T> {
    let geom::Line {
        origin: apex,
        dir: c_axis,
    } = cone;
    use geom_core::running::{dot, exact_vec};
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let ulp = T::from_f64(2.0 * geom_core::UNIT_ROUNDOFF);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let transcendental = |x: T| Rounded {
        value: x,
        error: ulp * x.abs(),
    };
    let (sin_a, cos_a) = half_angle.sin_cos();
    let (sin_a, cos_a) = (transcendental(sin_a), transcendental(cos_a));
    let q = running_offset(conic, theta, apex);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let axis = exact_vec(c_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let h = dot(q, axis);
    let w: [Rounded<T>; 3] = core::array::from_fn(|i| q[i] - axis[i] * h);
    let rho = (w[0].square() + w[1].square() + w[2].square()).sqrt();
    rho * cos_a - h.abs() * sin_a
}

/// The torus's implicit `F = (|q|² + R² − r²)² − 4R²(|q|² − (q·â)²)`,
/// `q = C(θ) − c`, along a [`Conic`] carrier, as a trigonometric
/// polynomial of degree FOUR in its parameter `θ`:
/// `Σₖ cos[k]·cos kθ + sin[k]·sin kθ`, `k = 0..=4` (`sin[0]` is zero).
///
/// With `C(θ) − C₀ = a·û cos θ + b·v̂ sin θ` and `w = C₀ − c`, `S = |q|²`
/// is of degree two — its second harmonic `((a²|û|² − b²|v̂|²)/2,
/// ab·û·v̂)` vanishes only on a circle — and `h = q·â` of degree one, so
/// `F = (S + R² − r²)² − 4R²S + 4R²h²` is of degree four: an octic in
/// the tangent half-angle, at most eight crossings per turn. On a
/// circle the third and fourth harmonics vanish and `F` is the degree-2
/// polynomial of the circle × torus door. The products are formed
/// EXACTLY in the harmonic basis (`cos kθ cos mθ = (cos(k+m)θ +
/// cos(k−m)θ)/2` and its two siblings), so the polynomial describes the
/// carrier [`Conic::point_at`] evaluates, frame defects included.
///
/// `F = 2r·res·Q` with `res` the torus's [`implicit_residual`] and
/// `Q = (ρ + R)² + h² − r²` (`ρ` the distance from the axis), so
/// `|F|` per metre of residual is at least [`ring_floor`] everywhere on a
/// ring, at most [`Self::f_per_metre_hi`] along the carrier, and at
/// most [`Self::f_per_metre_surface`] within `r` of the surface.
#[derive(Debug, Clone, Copy)]
pub struct ConicTorusHarmonics<T> {
    /// The cosine coefficients, `cos[k]` of `cos kθ` (`F`'s units, m⁴).
    pub cos: [T; 5],
    /// The sine coefficients, `sin[k]` of `sin kθ`; `sin[0]` is zero.
    pub sin: [T; 5],
    /// A bound on every magnitude the coefficients are built from (m⁴),
    /// the scale their rounding is charged against
    /// ([`rounding_charge`]): `|p|·(|S| + R² + r²) + 4R²(|S| + |h|²)`
    /// read at the coefficients' magnitudes, `p = S + R² − r²`.
    ///
    /// `p ⊗ p` rounds at `u·|p|²`, and its inputs' rounding `δp` enters
    /// it once, as `2|p|·δp`. `δp` is relative to `|S| + R² + r²`, not to
    /// `|p|`: `R²` and `r²` round relative to themselves, and their
    /// difference, on a fat torus (`r` near `R`), is far smaller. Both
    /// are within `|p|·(|S| + R² + r²)`, since `|p| ≤ |S| + R² + r²`. On a
    /// thin torus that is `(|S| + R² + r²)²`; on a fat one it is linear
    /// in the radii's rounding rather than square in it.
    ///
    /// The bound is first order: it drops `δp ⊗ δp`, which stays below
    /// `u·|p|·δp`'s scale only while `|p| ≳ δp`. Since `|p| ≥ R² − r²` on a
    /// ring, that is the premise `R² − r² ≳ u(R² + r²)`. A ring the band
    /// certifies ([`geom::RingTorus`], which every reader of the charge
    /// against a floor holds, [`ring_floor`]) meets it: such a ring has
    /// `R − r > ε`, so `R² − r² > ε(R + r)`. And `ε` is at least
    /// `geom_core::tolerance::COORDINATE_FLOOR`, one unit roundoff of the
    /// 1 km session box, so `ε(R + r)` stands within a factor of two of
    /// `u(R + r)²` or above it for any torus the box holds.
    pub terms: T,
    /// A ceiling on `|F| / |res|` along the whole carrier:
    /// `2r(|C₀ − c| + ‖C − C₀‖ + R)²` (`(ρ + R)² + h² ≤ (|q| + R)²`), the
    /// carrier's reach `‖C − C₀‖` read off the frame AS STORED — the root
    /// of the larger eigenvalue of the Gram matrix of `a·û` and `b·v̂` —
    /// so a frame that is not orthonormal is charged its defect, padded by
    /// a few ulps for the bound's own rounding.
    pub f_per_metre_hi: T,
    /// A ceiling on `|F| / |res|` within `r` of the surface, whatever the
    /// carrier: `2r((2R + 2r)² + 3r²)` (there `ρ ≤ R + 2r` and
    /// `|h| ≤ 2r`). It is the frame-free bound a point the band reads ON
    /// the surface is charged at.
    pub f_per_metre_surface: T,
}

/// The product of two trigonometric polynomials given by their cosine
/// and sine coefficients, truncated to degree four (the callers'
/// factors have degrees summing to at most four).
fn trig_product<T: Real>(a: ([T; 5], [T; 5]), b: ([T; 5], [T; 5])) -> ([T; 5], [T; 5]) {
    let half = T::from_f64(0.5);
    let (mut cos, mut sin) = ([T::zero(); 5], [T::zero(); 5]);
    for k in 0..5 {
        for m in 0..5 - k {
            let (ck, sk, cm, sm) = (a.0[k], a.1[k], b.0[m], b.1[m]);
            // cos k cos m, sin k sin m, cos k sin m, sin k cos m, each
            // split over k + m and |k − m|.
            let (cc, ss) = (ck * cm * half, sk * sm * half);
            let (cs, sc) = (ck * sm * half, sk * cm * half);
            let (sum, diff) = (k + m, k.abs_diff(m));
            cos[sum] = cos[sum] + cc - ss;
            cos[diff] = cos[diff] + cc + ss;
            sin[sum] = sin[sum] + cs + sc;
            // sin(m − k) for cos k sin m, sin(k − m) for sin k cos m.
            match m.cmp(&k) {
                core::cmp::Ordering::Greater => sin[diff] = sin[diff] + cs - sc,
                core::cmp::Ordering::Less => sin[diff] = sin[diff] + sc - cs,
                core::cmp::Ordering::Equal => {}
            }
        }
    }
    (cos, sin)
}

/// [`ConicTorusHarmonics`] of `conic` against the torus
/// `(t_center, t_axis, major_radius, minor_radius)`. `t_axis` unit,
/// unchecked; the conic's frame need not be orthonormal (module docs of
/// the struct). Total arithmetic, on any torus: the floor on `|F|` per
/// metre, which holds only on a ring, is [`ring_floor`]'s, read off the
/// convention's witness.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn conic_torus_harmonics<T: Real>(
    conic: &dyn Conic<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
) -> ConicTorusHarmonics<T> {
    let geom::Line {
        origin: t_center,
        dir: t_axis,
    } = torus;
    let (two, half) = (T::from_f64(2.0), T::from_f64(0.5));
    let (a, b) = conic.semi_axes();
    let (u, v) = (conic.u_ref(), conic.v_ref());
    let w = conic.frame().origin() - t_center;
    let (aa, bb) = (a.powi(2) * u.norm_squared(), b.powi(2) * v.norm_squared());
    let rr = major_radius.powi(2);
    let k = rr - minor_radius.powi(2);
    let zero = T::zero();
    #[cfg(test)]
    let c2_bb = if crate::pcurve_cache::mutants::ellipse_term_dropped() {
        a.powi(2) * v.norm_squared()
    } else {
        bb
    };
    #[cfg(not(test))]
    let c2_bb = bb;
    let s = (
        [
            w.norm_squared() + (aa + bb) * half,
            two * a * w.dot(u),
            (aa - c2_bb) * half,
            zero,
            zero,
        ],
        [zero, two * b * w.dot(v), a * b * u.dot(v), zero, zero],
    );
    let h = (
        [
            w.dot(t_axis.get()),
            a * u.dot(t_axis.get()),
            zero,
            zero,
            zero,
        ],
        [zero, b * v.dot(t_axis.get()), zero, zero, zero],
    );
    let mut p = s;
    p.0[0] = p.0[0] + k;
    let (pp_c, pp_s) = trig_product(p, p);
    let (hh_c, hh_s) = trig_product(h, h);
    let four_rr = T::from_f64(4.0) * rr;
    let (mut cos, mut sin) = ([zero; 5], [zero; 5]);
    for j in 0..5 {
        cos[j] = pp_c[j] - four_rr * (s.0[j] - hh_c[j]);
        sin[j] = pp_s[j] - four_rr * (s.1[j] - hh_s[j]);
    }
    let abs_sum = |c: [T; 5], s: [T; 5]| {
        c.iter()
            .chain(s.iter())
            .fold(T::zero(), |acc, &x| acc + x.abs())
    };
    let (s_abs, h_abs) = (abs_sum(s.0, s.1), abs_sum(h.0, h.1));
    // `p`'s own magnitude, and the scale its inputs round at: `R² − r²`
    // rounds relative to `R² + r²`, and enters `p ⊗ p` once.
    let (p_abs, p_inputs) = (abs_sum(p.0, p.1), s_abs + rr + minor_radius.powi(2));
    // `max_θ |a·û cos θ + b·v̂ sin θ|²`: the Gram matrix's larger
    // eigenvalue, `(A + B)/2 + |((A − B)/2, C)|`.
    let off = a * b * u.dot(v);
    let gram = (aa + bb) * half + (((aa - bb) * half).powi(2) + off.powi(2)).sqrt();
    let pad = T::from_f64(CEILING_PAD);
    let reach = (w.norm() + gram.sqrt() + major_radius) * pad;
    let tube = two * (major_radius + minor_radius);
    ConicTorusHarmonics {
        cos,
        sin,
        terms: p_abs * p_inputs + four_rr * (s_abs + h_abs.powi(2)),
        f_per_metre_hi: two * minor_radius * reach.powi(2),
        f_per_metre_surface: two
            * minor_radius
            * (tube.powi(2) + T::from_f64(3.0) * minor_radius.powi(2))
            * pad,
    }
}

/// **The floor on `|F| / |res|` along any carrier, on a ring**:
/// `2r(R² − r²)`, `Q`'s least value on a ring torus
/// ([`ConicTorusHarmonics`]), formed as `2r(R − r)(R + r)` and padded
/// down ([`CEILING_PAD`]). Each of its four operations is off by `u`
/// relative to what it forms. `R − r` is exact once `r ≥ R/2`
/// (Sterbenz), and below that it is off by `u` of itself, as any rounded
/// difference of two positive lengths is. So the product's rounding is
/// relative to `R² − r²` itself, and the padded value stands at or below
/// the exact floor and above zero, however near `r` is to `R`. `R² − r²`
/// formed as a difference rounds relative to `R² + r²`, and there it can
/// stand above the true floor.
///
/// It takes the convention's witness ([`geom::RingTorus`]): off a ring
/// `Q` has no positive floor, and the witness is decided against a band
/// whose ε is at least `geom_core::tolerance::COORDINATE_FLOOR` (about
/// 1.1e-13 m), so the product is at least `4ε³`, a normal number whose
/// rounding is relative.
#[must_use]
pub fn ring_floor<T: Real>(ring: geom::RingTorus<T>) -> T {
    floor_formula(ring.major_radius(), ring.minor_radius())
}

/// [`ring_floor`]'s formula on radii no witness holds: the floor rows'
/// reading of radii the band does not certify. Test builds only, so in
/// production the floor is read through the witness alone.
#[cfg(test)]
pub(crate) fn ring_floor_of<T: Real>(major_radius: T, minor_radius: T) -> T {
    floor_formula(major_radius, minor_radius)
}

/// The floor's one formula ([`ring_floor`]).
fn floor_formula<T: Real>(major_radius: T, minor_radius: T) -> T {
    T::from_f64(2.0)
        * minor_radius
        * ((major_radius - minor_radius) * (major_radius + minor_radius))
        / T::from_f64(CEILING_PAD)
}

/// The torus's [`implicit_residual`] at the [`Conic`] point of parameter
/// `theta`, `(d² + h² − r²)/2r` with `d = ρ − R`, carried with a
/// first-order running bound on its rounding ([`Rounded`]): the point's
/// own evaluation (the kind's own [`Conic::point_at`] order, through [`Conic::running_point`]: `sin` and `cos` charged an
/// ulp each), the axial split, the distance from the axis and the
/// residual. `theta`, the frames and the radii are taken as exact. The
/// value is bit-identical to [`implicit_residual`] at [`Conic::point_at`]:
/// every operation is that chain's, in its order.
#[must_use]
pub fn conic_torus_residual<T: Real>(
    conic: &dyn Conic<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
    theta: T,
) -> Rounded<T> {
    let (rho, h) = conic_torus_split(conic, torus, theta);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let d = rho - Rounded::exact(major_radius);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let r = Rounded::exact(minor_radius);
    (d.square() + h.square() - r.square()).div_exact(T::from_f64(2.0) * minor_radius)
}

/// The torus's implicit `F` ([`ConicTorusHarmonics`]) at the [`Conic`]
/// point of parameter `theta`, in its factored form
/// `((ρ − R)² + h² − r²)·((ρ + R)² + h² − r²)` — `2r·res` times `Q` —
/// carried with a first-order running bound on its rounding
/// ([`Rounded`]), from the same point, axial split and distance from the
/// axis as [`conic_torus_residual`]. `theta`, the frames and the radii
/// are taken as exact.
#[must_use]
pub fn conic_torus_implicit<T: Real>(
    conic: &dyn Conic<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
    theta: T,
) -> Rounded<T> {
    let (rho, h) = conic_torus_split(conic, torus, theta);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (big, r) = (Rounded::exact(major_radius), Rounded::exact(minor_radius));
    let (hh, rr) = (h.square(), r.square());
    ((rho - big).square() + hh - rr) * ((rho + big).square() + hh - rr)
}

/// The torus's implicit `F` ([`ConicTorusHarmonics`]) and its first
/// three derivatives in `θ` at the [`Conic`] point of parameter `theta`,
/// each carried with a first-order running bound on its rounding
/// ([`Rounded`]), read from the point rather than from the harmonics.
///
/// With `q = C(θ) − c = (C₀ − c) + E`, `E = a·û cos θ + b·v̂ sin θ`, the
/// carrier's derivatives are `q′ = E′`, `q″ = −E`, `q‴ = −E′` on any
/// frame, so `S = |q|²` and `h = q·â` have
/// `S′ = 2q·E′`, `S″ = 2(E′·E′ − q·E)`, `S‴ = −2(3E′·E + q·E′)` and
/// `h⁽ʲ⁾ = q⁽ʲ⁾·â`, and `F = P² − 4R²(S − h²)`, `P = S + R² − r²`, has
///
/// - `F′ = 2PS′ − 4R²(S′ − 2hh′)`,
/// - `F″ = 2(S′² + PS″) − 4R²(S″ − 2(h′² + hh″))`,
/// - `F‴ = 2(3S′S″ + PS‴) − 4R²(S‴ − 2(3h′h″ + hh‴))`.
///
/// Every term is read at the point, so it is no larger than `F`'s own
/// scale there (`|q|` near the tube is at most `R + 2r`, and `E`, `E′`
/// enter at the carrier's speed, one power per derivative): the bound is
/// `u` of those magnitudes plus the point's own rounding carried through.
/// `q` is formed as `(C₀ − c) + E`, not in [`Conic::point_at`]'s order, so
/// that rounding is `u` of `|C₀ − c|` and `|E|`, not of the frame's
/// `|C₀|`. The harmonics' evaluation sums terms as
/// large as `F`'s amplitude round the whole carrier, `~ρ⁴` for a circle
/// of radius `ρ` far larger than the torus, which cancel to the small
/// values `F` takes near the tube. `theta`, the frames and the radii are
/// taken as exact; `v̂ = n̂ × û` is charged as formed.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn conic_torus_jet<T: Real>(
    conic: &dyn Conic<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
    theta: T,
) -> [Rounded<T>; 4] {
    let geom::Line {
        origin: t_center,
        dir: t_axis,
    } = torus;
    use geom_core::running::{cross, dot, exact_vec};
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let ulp = T::from_f64(2.0 * geom_core::UNIT_ROUNDOFF);
    let (sin, cos) = theta.sin_cos();
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let transcendental = |x: T| Rounded {
        value: x,
        error: ulp * x.abs(),
    };
    let (sin, cos) = (transcendental(sin), transcendental(cos));
    let (a, b) = {
        let (a, b) = conic.semi_axes();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        (Rounded::exact(a), Rounded::exact(b))
    };
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (n, u) = (exact_vec(conic.axis()), exact_vec(conic.u_ref()));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let v = cross(n, u);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let c = exact_vec(Vec3::new(
        conic.frame().origin().x,
        conic.frame().origin().y,
        conic.frame().origin().z,
    ));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let tc = exact_vec(Vec3::new(t_center.x, t_center.y, t_center.z));
    let (ac, bs, as_, bc) = (a * cos, b * sin, a * sin, b * cos);
    let e: [Rounded<T>; 3] = core::array::from_fn(|i| u[i] * ac + v[i] * bs);
    let q: [Rounded<T>; 3] = core::array::from_fn(|i| (c[i] - tc[i]) + e[i]);
    let e1: [Rounded<T>; 3] = core::array::from_fn(|i| v[i] * bc - u[i] * as_);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let axis = exact_vec(t_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (two, three) = (
        Rounded::exact(T::from_f64(2.0)),
        Rounded::exact(T::from_f64(3.0)),
    );
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let zero = Rounded::exact(T::zero());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let s0 = dot(q, q);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let s1 = two * dot(q, e1);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let s2 = two * (dot(e1, e1) - dot(q, e));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let s3 = zero - two * (three * dot(e1, e) + dot(q, e1));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let h0 = dot(q, axis);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let h1 = dot(e1, axis);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let h2 = zero - dot(e, axis);
    let h3 = zero - h1;
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let big = Rounded::exact(major_radius);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let four_rr = Rounded::exact(T::from_f64(4.0)) * big.square();
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let p = s0 + (big.square() - Rounded::exact(minor_radius).square());
    [
        p.square() - four_rr * (s0 - h0.square()),
        two * p * s1 - four_rr * (s1 - two * h0 * h1),
        two * (s1.square() + p * s2) - four_rr * (s2 - two * (h1.square() + h0 * h2)),
        two * (three * s1 * s2 + p * s3) - four_rr * (s3 - two * (three * h1 * h2 + h0 * h3)),
    ]
}

/// The [`Conic`] point of parameter `theta` against the torus's frame:
/// its distance `ρ` from the axis and its height `h` along it, with the
/// running bounds of [`conic_torus_residual`]'s chain.
fn conic_torus_split<T: Real>(
    conic: &dyn Conic<T>,
    torus: geom::Line<T>,
    theta: T,
) -> (Rounded<T>, Rounded<T>) {
    let geom::Line {
        origin: t_center,
        dir: t_axis,
    } = torus;
    use geom_core::running::{dot, exact_vec};
    let q = running_offset(conic, theta, t_center);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let axis = exact_vec(t_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let h = dot(q, axis);
    let w: [Rounded<T>; 3] = core::array::from_fn(|i| q[i] - axis[i] * h);
    let rho = (w[0].square() + w[1].square() + w[2].square()).sqrt();
    (rho, h)
}

/// A sphere's or a cylinder wall's [`implicit_residual`] at the [`Conic`]
/// point of parameter `theta`, `(|⊥q|² − r²)/2r` (`⊥` the identity on a
/// sphere, the projection off the axis on a wall), carried with a
/// first-order running bound on its rounding ([`Rounded`]): the point's
/// own evaluation (the kind's own [`Conic::point_at`] order, through [`Conic::running_point`]: `sin` and `cos` charged an
/// ulp each), the axial split, the square and the residual. `theta`, the
/// frames and the radius are taken as exact. The value is bit-identical
/// to [`implicit_residual`] at [`Conic::point_at`]: every operation is that
/// chain's, in its order. The surface is given by its anchor (a sphere's
/// centre, a wall's origin), its axis (`None` on a sphere) and its
/// radius.
#[must_use]
pub fn conic_quadric_residual<T: Real>(
    conic: &dyn Conic<T>,
    (anchor, axis, radius): (Point3<T>, Option<geom_core::UnitVec3<T>>, T),
    theta: T,
) -> Rounded<T> {
    use geom_core::running::{dot, exact_vec};
    let q = running_offset(conic, theta, anchor);
    let w = match axis {
        None => q,
        Some(axis) => {
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            let axis = exact_vec(axis.get());
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            let h = dot(q, axis);
            core::array::from_fn(|i| q[i] - axis[i] * h)
        }
    };
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let r = Rounded::exact(radius);
    (w[0].square() + w[1].square() + w[2].square() - r.square())
        .div_exact(T::from_f64(2.0) * radius)
}

/// The sphere's linearized residual along a circle carrier, which is a
/// pure first harmonic: `c₀ + A₁cos(θ − φ)` with `φ = atan2(e_v, e_u)`.
///
/// `|C(θ) − c|² = |e|² + ρ² + 2ρ(e·û cos θ + e·v̂ sin θ)` with
/// `e = C₀ − c`, and `û ⊥ v̂` unit makes the `θ`-dependence exactly one
/// harmonic, so `[lo, hi] = [c₀ − A₁, c₀ + A₁]` is the residual's EXACT
/// range — the one home of this algebra, read by the whole-turn range
/// here and by the boolean's circle × sphere root door.
///
/// The extremes are evaluated FACTORED, `(D∓ − r)(D∓ + r)/2r` with
/// `D∓ = |(|e_uv| ∓ ρ, e·n̂)|` the distances from the sphere's centre to
/// the circle's nearest and farthest points: near a tangency `c₀` and
/// `A₁` agree to many digits and their difference keeps none of them,
/// where this form cancels only in `D − r`, a length. `c₀` and `A₁` are
/// read off the extremes.
#[derive(Debug, Clone, Copy)]
pub struct CircleSphereHarmonic<T> {
    /// `e·û`, the phase's cosine component (metres).
    pub e_u: T,
    /// `e·v̂`, the phase's sine component (metres).
    pub e_v: T,
    /// The lower extreme `c₀ − A₁` (metres of residual), with a
    /// first-order running bound on its rounding against the factored
    /// form evaluated exactly on the stored inputs.
    pub lo: Rounded<T>,
    /// The upper extreme `c₀ + A₁`, with the same bound.
    pub hi: Rounded<T>,
    /// The same bound on the vector `(e_u, e_v)`, as the sum of its two
    /// components' (metres): the phase `φ` is off by at most this over
    /// `|(e_u, e_v)|`, to first order.
    pub phase_error: T,
    /// A bound on how far the circle the stored frame EVALUATES —
    /// `C₀ + ρ(û cos θ + (n̂ × û) sin θ)` with `û`, `n̂` as stored — sits
    /// from the factored form, in metres of residual at every `θ`. The
    /// form assumes the frame orthonormal; with `G = [û, n̂ × û, n̂]` the
    /// two differ by `(|e|² − |Gᵀe|² + ρ²(|w|² − 1))/2r`, at most
    /// `(|e|² + ρ²)·‖GᵀG − I‖/2r`, `‖GᵀG − I‖` bounded by the frame's
    /// distances from its rotation ([`geom::Frame::rounding`]): measured at
    /// a point scalar, so an exactly orthonormal frame is charged nothing,
    /// and zero at an enclosure scalar.
    pub frame_error: T,
}

impl<T: Real> CircleSphereHarmonic<T> {
    /// The constant term `c₀ = (lo + hi)/2`.
    pub fn c0(&self) -> T {
        geom::mid_param(self.lo.value, self.hi.value)
    }

    /// The amplitude `A₁ = (hi − lo)/2 ≥ 0`.
    pub fn a1(&self) -> T {
        (self.hi.value - self.lo.value) / T::from_f64(2.0)
    }
}

/// [`CircleSphereHarmonic`] for `circle` against the sphere
/// `(s_center, s_radius)`. The circle's frame holds a rotation to its
/// rounding at a point scalar, measured and charged to
/// [`CircleSphereHarmonic::frame_error`]; at an enclosure scalar it
/// encloses one, and the charge is zero ([`geom::Frame::rounding`]).
/// Total arithmetic.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn circle_sphere_harmonic<T: Real>(
    circle: &geom::Circle<T>,
    s_center: Point3<T>,
    s_radius: T,
) -> CircleSphereHarmonic<T> {
    let conic_k = *circle;
    let frame = conic_k.frame();
    let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    let radius = conic_k.radius();
    use geom_core::running::{cross, dot, exact_vec};
    let two = T::from_f64(2.0);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let [cx, cy, cz] = exact_vec(Vec3::new(center.x, center.y, center.z));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let [sx, sy, sz] = exact_vec(Vec3::new(s_center.x, s_center.y, s_center.z));
    let e = [cx - sx, cy - sy, cz - sz];
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (n, u) = (exact_vec(axis), exact_vec(u_ref));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (e_u, e_v, e_n) = (dot(e, u), dot(e, cross(n, u)), dot(e, n));
    let offset = e_u.hypot(e_v);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (rho, r) = (Rounded::exact(radius), Rounded::exact(s_radius));
    let extreme = |d: Rounded<T>| ((d - r) * (d + r)).div_exact(two * s_radius);
    let lo = extreme((offset - rho).hypot(e_n));
    let hi = extreme((offset + rho).hypot(e_n));
    // `GᵀG − I` is block diagonal, `[[a, c], [c, b]]` on `(û, n̂)` and
    // `a + b + ab − c²` on `n̂ × û`, so `‖GᵀG − I‖₂` is the larger of
    // `max(|a|, |b|) + |c|` and that middle entry's magnitude. Each is
    // bounded by the frame's distances from its rotation
    // ([`geom::Frame::rounding`]: `d_n` the axis's, `d_u` the seam's):
    // `|b| = |√A − 1|(√A + 1) ≤ d_n(2 + d_n)`, `|a| ≤ d_u(2 + d_u)` since
    // `|‖u‖ − 1| ≤ ‖u − û‖`, and `|c| ≤ d_n + d_u + d_n·d_u`, `n̂ ⊥ û`. Zero
    // at an enclosure scalar, whose frame encloses its rotation; the few
    // operations here, on non-negative terms, are charged as a short
    // chain.
    let (d_n, d_u) = frame.rounding();
    let (a, b) = (d_u * (two + d_u), d_n * (two + d_n));
    let c = d_n + d_u + d_n * d_u;
    let middle = a + b + a * b + c.powi(2);
    let defect = (a.max(b) + c).max(middle);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let defect = defect + geom_core::rounding_charge(defect);
    let e_sq = e.map(|x| x.value.powi(2));
    CircleSphereHarmonic {
        e_u: e_u.value,
        e_v: e_v.value,
        lo,
        hi,
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        phase_error: geom_core::running::summed_bound([e_u, e_v]),
        frame_error: (e_sq[0] + e_sq[1] + e_sq[2] + radius.powi(2)) * defect / (two * s_radius),
    }
}

/// The composed residual's harmonic decomposition in RESIDUAL units:
/// `(c₀, A₁, A₂)` of `c₀ + A₁cos(θ−φ₁) + A₂cos(2θ−φ₂)`. The whole-turn
/// range and the curvature bound are both views of this one algebra
/// where it exists, so they cannot drift apart.
///
/// It exists for the plane, the sphere and the cylinder and for no
/// other kind. The **torus** answers `None` here and is served by
/// `arc_curvature_bound`'s own arm instead: the composed residual
/// carries `√` of a trigonometric polynomial (the distance to the
/// spine circle), which is not a trigonometric polynomial and has no
/// harmonic triple to report. Answering one would be a lie, not a
/// widening.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn conic_residual_harmonics<T: Real>(
    s: &Surface<T>,
    conic: &dyn Conic<T>,
) -> Option<ResidualHarmonics<T>> {
    let amp = |a: T, b: T| (a.powi(2) + b.powi(2)).sqrt();
    let (h, r) = match *s {
        Surface::Plane {
            frame: carrier_frame,
            ..
        } => {
            let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
            let d = conic.frame().origin() - origin;
            return Some(ResidualHarmonics {
                c0: d.dot(normal),
                a1: {
                    let (a_u, a_v) = conic.along(normal);
                    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
                    amp(a_u, a_v)
                },
                a2: T::zero(),
                // Linear in the offset: its terms are metres already.
                noise: rounding_charge(d.norm() + conic.speed_hi()),
            });
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            (conic_sphere_harmonics(conic, center, radius.get()), radius)
        }
        Surface::Cylinder { frame, radius, .. } => {
            let origin = frame.origin();
            (
                conic_cylinder_harmonics(
                    conic,
                    geom::Line {
                        origin,
                        dir: frame.axis_unit(),
                    },
                    radius.get(),
                ),
                radius,
            )
        }
        // `Approx` joins the no-closed-form group: the fit is a spline
        // and the description's offset locus has no harmonic residual.
        Surface::Cone { .. }
        | Surface::Torus { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => {
            return None;
        }
    };
    Some(ResidualHarmonics {
        c0: h.c0,
        a1: amp(h.c1, h.s1),
        a2: amp(h.c2, h.s2),
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        noise: rounding_charge(h.terms) / (T::from_f64(2.0) * r.get()),
    })
}

/// A conic's residual against a plane, sphere or cylinder as its
/// constant and harmonic amplitudes, with the rounding they carry.
struct ResidualHarmonics<T> {
    c0: T,
    /// `|(c₁, s₁)|`.
    a1: T,
    /// `|(c₂, s₂)|`.
    a2: T,
    /// A bound on how far the rounded residual polynomial is from the
    /// true one, everywhere on the carrier (metres): [`rounding_charge`]
    /// of the terms the coefficients are built from. The error is a
    /// trigonometric polynomial of degree two, so its `k`-th derivative
    /// is bounded by `2ᵏ·noise` (Bernstein's inequality).
    noise: T,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::FRAC_PI_6;

    use proptest::prelude::*;

    use super::*;
    use crate::curvature_arm::curvature_lever_arm;

    /// An exact dyadic `m·2^k`, for the oracle rows: every `f64` is
    /// one, and sums and products of them are exact.
    #[derive(Clone)]
    struct Dyadic {
        m: num_bigint::BigInt,
        k: i64,
    }

    impl Dyadic {
        fn of(x: f64) -> Self {
            let bits = x.to_bits();
            let exp = i64::try_from((bits >> 52) & 0x7ff).unwrap();
            let frac = i64::try_from(bits & ((1 << 52) - 1)).unwrap();
            let (m, k) = if exp == 0 {
                (frac, -1074)
            } else {
                (frac | (1 << 52), exp - 1075)
            };
            let m = num_bigint::BigInt::from(if x < 0.0 { -m } else { m });
            Self { m, k }
        }

        fn int(n: i64) -> Self {
            Self { m: n.into(), k: 0 }
        }

        fn at(&self, k: i64) -> num_bigint::BigInt {
            &self.m << usize::try_from(self.k - k).unwrap()
        }

        fn add(&self, o: &Self) -> Self {
            let k = self.k.min(o.k);
            Self {
                m: self.at(k) + o.at(k),
                k,
            }
        }

        fn sub(&self, o: &Self) -> Self {
            self.add(&Self {
                m: -o.m.clone(),
                k: o.k,
            })
        }

        fn mul(&self, o: &Self) -> Self {
            Self {
                m: &self.m * &o.m,
                k: self.k + o.k,
            }
        }

        fn le(&self, o: &Self) -> bool {
            let k = self.k.min(o.k);
            self.at(k) <= o.at(k)
        }

        /// `⌊√x⌋` and `⌈√x⌉` at `2⁻²⁰⁰` resolution, `x ≥ 0`.
        fn sqrt_bracket(&self) -> (Self, Self) {
            let k = (self.k - 400) & !1;
            let s = self.at(k).sqrt();
            let lo = Self {
                m: s.clone(),
                k: k / 2,
            };
            (lo, Self { m: s + 1, k: k / 2 })
        }
    }

    fn dyadic_vec(v: [f64; 3]) -> [Dyadic; 3] {
        v.map(Dyadic::of)
    }

    fn dyadic_dot(a: &[Dyadic; 3], b: &[Dyadic; 3]) -> Dyadic {
        a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
    }

    fn dyadic_cross(a: &[Dyadic; 3], b: &[Dyadic; 3]) -> [Dyadic; 3] {
        [
            a[1].mul(&b[2]).sub(&a[2].mul(&b[1])),
            a[2].mul(&b[0]).sub(&a[0].mul(&b[2])),
            a[0].mul(&b[1]).sub(&a[1].mul(&b[0])),
        ]
    }

    /// **The running bounds hold against the exact factored form.** On
    /// the STORED inputs, in exact dyadic arithmetic, the factored
    /// extremes are `(P + ρ² + e_n² − r² ∓ 2ρ√P)/2r` with
    /// `P = e_u² + e_v²`, every term exact but `√P`, which is bracketed
    /// to `2⁻²⁰⁰`. Each `f64` extreme must lie within its bound of that,
    /// and each phase component within the phase bound. The poses mix
    /// tilted (normalized, hence inexact) frames, off-plane centres,
    /// crossings, misses and a near tangency, so the chains really
    /// round: a bound charged at a thousandth of `u` misses on them.
    /// Each bound is also held under sixteen unit roundoffs of the
    /// chain's length scale `L = |e| + ρ + r` on each factor of
    /// `(D − r)(D + r)/2r`, so an inflated bound fails too.
    #[test]
    fn the_running_bounds_hold_against_the_exact_factored_form() {
        let u = geom_core::UNIT_ROUNDOFF;
        let tilted = Vec3::new(1.0, 2.0, 2.0).normalize();
        let tilted_u = tilted.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
        let skew = Vec3::new(-0.3, 0.7, 0.2).normalize();
        let skew_u = skew.cross(Vec3::new(0.1, 0.2, 0.9)).normalize();
        let flat = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let delta = 2f64.powi(-20);
        let poses = [
            // (centre, frame, ρ, sphere centre, r)
            ([0.0, 0.0, 0.0], flat, 1.0, [1.75 - delta, 0.0, 0.0], 0.75),
            (
                [0.3, -0.2, 0.1],
                (tilted, tilted_u),
                1.3,
                [1.1, 0.4, -0.7],
                0.9,
            ),
            (
                [5.0, 5.0, 5.0],
                (tilted, tilted_u),
                0.2,
                [5.1, 4.9, 5.05],
                0.15,
            ),
            (
                [0.0, 0.0, 0.0],
                (tilted, tilted_u),
                100.0,
                [60.0, -70.0, 10.0],
                3.0,
            ),
            ([1.0, 2.0, 3.0], flat, 2.0, [1.0, 2.0, 3.5], 2.0),
            ([0.7, 0.1, -0.4], (skew, skew_u), 0.9, [1.3, -0.2, 0.3], 0.6),
            ([-2.0, 3.0, 1.0], (skew, skew_u), 3.3, [0.4, 1.1, -0.9], 1.7),
        ];
        for (k, (c, (n, ur), rho, sc, r)) in poses.into_iter().enumerate() {
            let h = circle_sphere_harmonic(
                &geom::Circle::new(
                    geom::Frame::new(Point3::from_array(c), n, ur),
                    geom_core::Size::fixture(rho),
                ),
                Point3::from_array(sc),
                r,
            );
            let e: [Dyadic; 3] = core::array::from_fn(|i| Dyadic::of(c[i]).sub(&Dyadic::of(sc[i])));
            let (dn, du) = (dyadic_vec([n.x, n.y, n.z]), dyadic_vec([ur.x, ur.y, ur.z]));
            let (eu, ev, en) = (
                dyadic_dot(&e, &du),
                dyadic_dot(&e, &dyadic_cross(&dn, &du)),
                dyadic_dot(&e, &dn),
            );
            let p = eu.mul(&eu).add(&ev.mul(&ev));
            let (dr, drho) = (Dyadic::of(r), Dyadic::of(rho));
            let q = p.add(&drho.mul(&drho)).add(&en.mul(&en)).sub(&dr.mul(&dr));
            let (sq_lo, sq_hi) = p.sqrt_bracket();
            let two_rho = Dyadic::int(2).mul(&drho);
            let two_r = Dyadic::int(2).mul(&dr);
            // `v ± err` brackets `num/2r` iff `(v − err)·2r ≤ num_lo` and
            // `num_hi ≤ (v + err)·2r`.
            let brackets = |v: f64, err: f64, num_lo: Dyadic, num_hi: Dyadic| {
                Dyadic::of(v - err).mul(&two_r).le(&num_lo)
                    && num_hi.le(&Dyadic::of(v + err).mul(&two_r))
            };
            assert!(
                brackets(
                    h.lo.value,
                    h.lo.error,
                    q.sub(&two_rho.mul(&sq_hi)),
                    q.sub(&two_rho.mul(&sq_lo))
                ),
                "pose {k}: lo {} ± {} misses the exact factored form",
                h.lo.value,
                h.lo.error
            );
            assert!(
                brackets(
                    h.hi.value,
                    h.hi.error,
                    q.add(&two_rho.mul(&sq_lo)),
                    q.add(&two_rho.mul(&sq_hi))
                ),
                "pose {k}: hi {} ± {} misses the exact factored form",
                h.hi.value,
                h.hi.error
            );
            for (v, exact) in [(h.e_u, &eu), (h.e_v, &ev)] {
                let (lo, hi) = (Dyadic::of(v - h.phase_error), Dyadic::of(v + h.phase_error));
                assert!(
                    lo.le(exact) && exact.le(&hi),
                    "pose {k}: phase component {v} ± {} misses the exact projection",
                    h.phase_error
                );
            }
            let l = (Point3::from_array(c) - Point3::from_array(sc)).norm() + rho + r;
            for (name, v, err) in [
                ("lo", h.lo.value, h.lo.error),
                ("hi", h.hi.value, h.hi.error),
            ] {
                let d = (v * 2.0 * r + r * r).sqrt();
                let ceiling =
                    16.0 * u * l * (d + r + (d - r).abs()) / (2.0 * r) + 4.0 * u * v.abs();
                assert!(
                    err <= ceiling,
                    "pose {k}: {name}'s bound {err} exceeds its ceiling {ceiling}"
                );
            }
        }
    }

    /// **A conic's residual extremes are its computed form's, each within
    /// the form's rounding.** A circle of radius 2 about `(3, 1, 7)` against
    /// the plane `z = 0`, tilted so its height swings: the extremes read
    /// are `c₀ ∓ A₁`, each moved outward by the form's noise, which is not
    /// zero; and they hold the sampled residual.
    #[test]
    fn a_conics_extremes_are_its_forms_within_its_rounding() {
        let circle = geom::Circle::new(
            geom::Frame::new(
                Point3::new(3.0, 1.0, 7.0),
                Vec3::new(0.6, 0.0, 0.8),
                Vec3::new(0.8, 0.0, -0.6),
            ),
            geom_core::Size::fixture(2.0),
        );
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let h = conic_residual_harmonics(&plane, &circle).unwrap();
        assert!(h.noise > 0.0, "the form carries its rounding");
        let (lo, hi) = conic_residual_extremes(&plane, &circle).unwrap();
        let swing = h.a1 + h.a2;
        assert_eq!(
            lo,
            (h.c0 - swing) - h.noise,
            "the lower extreme, within its rounding"
        );
        assert_eq!(
            hi,
            (h.c0 + swing) + h.noise,
            "the upper extreme, within its rounding"
        );
        for i in 0..256 {
            let t = core::f64::consts::TAU * f64::from(i) / 256.0;
            let f = implicit_residual(&plane, geom::Conic::point_at(&circle, t));
            assert!(
                lo <= f && f <= hi,
                "the residual {f} at {t} past [{lo}, {hi}]"
            );
        }
    }

    /// **The phase's bound is its two components' bounds summed.** On a
    /// tilted frame both `e_u` and `e_v` round, by different amounts: the
    /// phase vector's error is held by the sum of the two, which the
    /// larger alone falls short of.
    #[test]
    fn the_phase_bound_sums_its_two_components() {
        use geom_core::running::{cross, dot, exact_vec};
        let frame = geom::Frame::new(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(0.3, -0.7, 1.1),
            Vec3::new(1.0, 0.4, 0.0),
        );
        let circle = geom::Circle::new(frame, geom_core::Size::fixture(1.3));
        let sc = Point3::new(1.1, 0.4, -0.7);
        let h = circle_sphere_harmonic(&circle, sc, 0.9);
        let f = circle.frame();
        let c = exact_vec(f.origin() - Point3::origin());
        let o = exact_vec(sc - Point3::origin());
        let e = [c[0] - o[0], c[1] - o[1], c[2] - o[2]];
        let (n, u) = (exact_vec(f.axis()), exact_vec(f.u_ref()));
        let (e_u, e_v) = (dot(e, u), dot(e, cross(n, u)));
        assert!(
            e_u.error > 0.0 && e_v.error > 0.0,
            "both components round: {e_u:?}, {e_v:?}"
        );
        assert_eq!(
            h.phase_error,
            e_u.error + e_v.error,
            "the phase's bound is the two components' summed"
        );
    }

    /// **A circle's residual extremes against a sphere are its extremes'
    /// enclosure, the frame's charge included.** A frame on an axis
    /// leaning `2⁻²⁸` off `z`, its unit vectors' rounding defect charged
    /// (`frame_error` nonzero): the range read is the lower extreme's lower end and the upper
    /// extreme's upper end, each widened by the frame's charge, and it
    /// holds the residual of the circle the frame evaluates at every
    /// sampled angle.
    #[test]
    fn a_circles_extremes_on_a_sphere_are_their_enclosure() {
        let circle = geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(2f64.powi(-28), 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(1.3),
        );
        let (sc, r) = (Point3::new(1.1, 0.4, -0.7), 0.9);
        let h = circle_sphere_harmonic(&circle, sc, r);
        assert!(
            h.frame_error > 0.0,
            "the defect is charged: {}",
            h.frame_error
        );
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(sc, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let (lo, hi) = circle_residual_extremes(&sphere, &circle).unwrap();
        let charge = |x: Rounded<f64>| x.error + h.frame_error;
        assert_eq!(
            lo,
            h.lo.value - charge(h.lo),
            "the lower extreme's lower end"
        );
        assert_eq!(
            hi,
            h.hi.value + charge(h.hi),
            "the upper extreme's upper end"
        );
        for i in 0..256 {
            let t = core::f64::consts::TAU * f64::from(i) / 256.0;
            let f = implicit_residual(&sphere, geom::Conic::point_at(&circle, t));
            assert!(
                lo <= f && f <= hi,
                "the residual {f} at {t} past [{lo}, {hi}]"
            );
        }
    }

    /// **The torus's smallest radius of curvature bounds every bend, on
    /// a fat ring too.** It is read as a radius a sagitta is charged
    /// against, so it must not exceed `1/|κ|` for any normal curvature
    /// `κ` the surface has. On a fat ring (`R = 0.8`, `r = 0.5` — the
    /// dumbbell waist) the inner equator bends at `1/(R − r) = 1/0.3`
    /// along the parallel, harder than the tube's `1/r = 1/0.5` across
    /// it. The normal curvature is read off the residual's own Hessian
    /// (`dᵀ∇²F d / |∇F|`, `|∇F| = 1` on the surface), so the row does
    /// not restate the lever's formula.
    #[test]
    fn the_torus_min_radius_of_curvature_bounds_every_normal_curvature() {
        for (big_r, r) in [(0.8, 0.5), (2.0, 0.5), (1.2, 0.3)] {
            let s = Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
            };
            // Around the tube at 24 minor angles, both principal
            // directions: along the parallel (z) and across the tube.
            for k in 0..24 {
                let v = f64::from(k) * core::f64::consts::TAU / 24.0;
                let (sv, cv) = v.sin_cos();
                let p = Point3::new(big_r + r * cv, r * sv, 0.0);
                let across = Vec3::new(-sv, cv, 0.0);
                let along = Vec3::new(0.0, 0.0, 1.0);
                let lever = min_radius_of_curvature(&s, p);
                for d in [along, across] {
                    let kappa = implicit_hessian_form(&s, p, d).abs();
                    assert!(
                        lever * kappa <= 1.0 + 1e-12,
                        "R = {big_r}, r = {r}, v = {v}: lever {lever} exceeds the radius \
                         of curvature 1/{kappa} along {d:?}"
                    );
                }
            }
        }
    }

    /// **The chart length scale stays the tube radius, and the two
    /// quantities stay apart.** `curvature_lever_arm` is what turns
    /// `|∇F| − 1` into metres (`face_normal`'s on-chart certificate), so
    /// on a torus it must be exactly `r`: a point `δ` off the tube reads
    /// `|∇F| − 1 = δ/r`, and levering by anything smaller would accept
    /// points further off. `min_radius_of_curvature` is the sagitta
    /// reader's quantity; on a horn or spindle sheet it is ZERO, so
    /// every charge read from it refuses.
    #[test]
    fn the_torus_chart_scale_and_its_curvature_bound_are_different_quantities() {
        let torus = |big_r: f64, r: f64| Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
        };
        let fat = torus(0.8, 0.5);
        for (v, delta) in [(0.4_f64, 1e-3), (2.9, -2e-3), (3.1, 5e-4)] {
            let (sv, cv) = v.sin_cos();
            let p = Point3::new(0.8 + (0.5 + delta) * cv, (0.5 + delta) * sv, 0.0);
            let lever = curvature_lever_arm(&fat, p).length();
            assert_eq!(lever, 0.5, "the chart scale is the tube radius");
            let reading = implicit_gradient(&fat, p).norm() - 1.0;
            assert!(
                (reading * lever - delta).abs() < 1e-12,
                "|∇F| − 1 levered by the chart scale is the elevation: {reading} · {lever} vs {delta}"
            );
        }
        assert!((min_radius_of_curvature(&fat, Point3::new(0.3, 0.0, 0.0)) - 0.3).abs() < 1e-15);
        let sheet = |big_r: f64, r: f64| Surface::Spindle {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            sheet: geom::SpindleSheet::fixture(big_r, r, geom_core::Tol::witness()),
        };
        for (big_r, r) in [(0.5, 0.5), (0.3, 0.5)] {
            assert_eq!(
                min_radius_of_curvature(&sheet(big_r, r), Point3::new(big_r + r, 0.0, 0.0)),
                0.0,
                "R = {big_r}, r = {r}: a horn or spindle torus has no curvature bound"
            );
        }
    }

    /// The exactly orthonormal tilted frame from PR 1's fixtures
    /// (integer Pythagorean triple over 3).
    fn t_axis() -> Vec3<f64> {
        Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0)
    }

    fn t_uref() -> Vec3<f64> {
        Vec3::new(1.0 / 3.0, -2.0 / 3.0, 2.0 / 3.0)
    }

    fn t_center() -> Point3<f64> {
        Point3::new(-0.5, 4.0, 1.25)
    }

    fn all_curved() -> Vec<Surface<f64>> {
        vec![
            Surface::Cylinder {
                frame: geom::Frame::new(t_center(), t_axis(), t_uref()),
                radius: geom::Radius::fixture(2.5, geom_core::Tol::witness()),
            },
            Surface::Cone {
                frame: geom::Frame::new(t_center(), t_axis(), t_uref()),
                half_angle: geom::HalfAngle::fixture(FRAC_PI_6),
            },
            Surface::Sphere {
                frame: geom::Frame::new(t_center(), t_axis(), t_uref()),
                radius: geom::Radius::fixture(2.5, geom_core::Tol::witness()),
            },
            Surface::Torus {
                frame: geom::Frame::new(t_center(), t_axis(), t_uref()),
                ring: geom::RingTorus::fixture(3.0, 1.25, geom_core::Tol::witness()),
            },
        ]
    }

    proptest! {
        /// On-surface points have residual ~0 and unit-magnitude
        /// gradient, for every kind, at chart-generated samples (away
        /// from chart singularities).
        #[test]
        fn residual_zero_and_gradient_unit_on_surface(
            u in -3.0..3.0f64,
            v in 0.25..1.5f64,
        ) {
            for s in all_curved() {
                let p = s.eval(u, v);
                let r = implicit_residual(&s, p);
                prop_assert!(r.abs() <= 1e-12, "{s:?}: residual {r}");
                let g = implicit_gradient(&s, p);
                prop_assert!((g.norm() - 1.0).abs() <= 1e-12, "{s:?}: |grad| {}", g.norm());
            }
            let plane = Surface::Plane { frame: geom::Frame::new(t_center(), t_axis(), t_uref()) };
            let p = plane.eval(u, v);
            prop_assert!(implicit_residual(&plane, p).abs() <= 1e-12);
        }

        /// The residual agrees with the true signed distance to first
        /// order: stepping δ along the gradient from an on-surface point
        /// changes the residual by ≈ δ.
        #[test]
        fn residual_is_first_order_distance(
            u in -3.0..3.0f64,
            v in 0.5..1.5f64,
            delta in -1e-4..1e-4f64,
        ) {
            for s in all_curved() {
                let p0 = s.eval(u, v);
                let g = implicit_gradient(&s, p0);
                let p = p0 + g * delta;
                let r = implicit_residual(&s, p);
                prop_assert!(
                    (r - delta).abs() <= 1e-7 * (1.0 + delta.abs()),
                    "{s:?}: residual {r} vs step {delta}"
                );
            }
        }

        /// The implicit gradient matches the chart normal (up to sign
        /// conventions they are the same direction) at regular points.
        #[test]
        fn gradient_matches_chart_normal(u in -3.0..3.0f64, v in 0.5..1.5f64) {
            for s in all_curved() {
                let p = s.eval(u, v);
                let g = implicit_gradient(&s, p);
                let n = s.normal(u, v);
                // Both unit; chart orientation for these variants is the
                // outward one, matching the gradient of "inside < 0".
                prop_assert!(g.cross(n).norm() <= 1e-10, "{s:?}");
                prop_assert!(g.dot(n) > 0.0, "{s:?}: sign flip");
            }
        }
    }

    #[test]
    fn cone_residual_covers_both_nappes_and_apex() {
        let cone = Surface::Cone {
            frame: geom::Frame::new(t_center(), t_axis(), t_uref()),
            half_angle: geom::HalfAngle::fixture(FRAC_PI_6),
        };
        // Mirror nappe (v < 0) is on the locus too.
        let p = cone.eval(1.0, -0.75);
        assert!(implicit_residual(&cone, p).abs() <= 1e-13);
        // The apex is on the locus (residual 0, no poison)...
        assert_eq!(implicit_residual(&cone, t_center()), 0.0);
        // ...but has no tangent plane: the gradient is honest poison.
        let g = implicit_gradient(&cone, t_center());
        assert!(g.x.is_nan() && g.y.is_nan() && g.z.is_nan());
        // And the curvature arm collapses to zero at the apex.
        assert_eq!(curvature_lever_arm(&cone, t_center()).length(), 0.0);
    }

    #[test]
    fn plane_arm_is_max_finite_and_nurbs_poisons() {
        let plane: Surface<f64> = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        // The practical min identity — finite so the interval lane's
        // enclosure stays well-formed (module docs).
        assert_eq!(
            curvature_lever_arm(&plane, Point3::origin()).length(),
            f64::MAX
        );
        let n: Surface<f64> = geom::test_support::unit_patch();
        assert!(implicit_residual(&n, Point3::origin()).is_nan());
        assert!(implicit_gradient(&n, Point3::origin()).x.is_nan());
        assert!(curvature_lever_arm(&n, Point3::origin()).length().is_nan());
    }

    #[test]
    fn off_surface_residuals_report_metric_distance() {
        // A unit-ish sphere: a point 0.1 outside reports ≈ +0.1 (the
        // linearized form is (d² − r²)/2r = (d − r)(d + r)/2r).
        let s = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        let p = Point3::new(2.1, 0.0, 0.0);
        let r = implicit_residual(&s, p);
        assert!((r - 0.1025).abs() < 1e-12); // (2.1² − 4)/4 exactly
        // Inside is negative.
        assert!(implicit_residual(&s, Point3::new(1.9, 0.0, 0.0)) < 0.0);
    }

    /// The M6 rider's algebra: the returned range ENCLOSES every
    /// sampled residual over the circle (all three closed-form
    /// kinds), and the sphere arm — an exact first harmonic — is
    /// TIGHT: dense sampling attains both ends to rounding.
    #[test]
    fn circle_residual_extremes_enclose_and_the_sphere_arm_is_tight() {
        let center = Point3::new(0.4, -0.2, 0.7);
        let axis = Vec3::new(1.0, 2.0, 2.0).normalize();
        let u_ref = axis.cross(Vec3::unit_z()).normalize();
        let radius = 0.8;
        let eval = |t: f64| {
            let v = axis.cross(u_ref);
            center + (u_ref * t.cos() + v * t.sin()) * radius
        };
        let kinds: Vec<Surface<f64>> = vec![
            Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.1, 0.0, 0.0),
                    Vec3::new(0.2, -1.0, 0.4).normalize(),
                    Vec3::unit_x(),
                ),
            },
            Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(1.5, 0.3, -0.2),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(0.9, geom_core::Tol::witness()),
            },
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(-0.5, 1.0, 0.2),
                    Vec3::new(0.3, 0.1, 1.0).normalize(),
                    Vec3::unit_x(),
                ),
                radius: geom::Radius::fixture(0.6, geom_core::Tol::witness()),
            },
        ];
        for s in &kinds {
            let (lo, hi) = circle_residual_extremes(
                s,
                &geom::Circle::new(
                    geom::Frame::new(center, axis, u_ref),
                    geom_core::Size::fixture(radius),
                ),
            )
            .expect("closed form");
            let mut seen_lo = f64::INFINITY;
            let mut seen_hi = f64::NEG_INFINITY;
            for i in 0..4096 {
                let t = core::f64::consts::TAU * f64::from(i) / 4096.0;
                let r = implicit_residual(s, eval(t));
                assert!(
                    lo - 1e-12 <= r && r <= hi + 1e-12,
                    "sample {r} escapes [{lo}, {hi}] on {s:?}"
                );
                seen_lo = seen_lo.min(r);
                seen_hi = seen_hi.max(r);
            }
            if matches!(s, Surface::Sphere { .. } | Surface::Plane { .. }) {
                // First-harmonic arms are EXACT: sampling attains the
                // bounds to discretization error.
                assert!((seen_lo - lo).abs() < 1e-5 && (seen_hi - hi).abs() < 1e-5);
            }
        }
        // **The torus answers now, and it answers by SUBDIVISION.**
        // There is still no harmonic form — the pin is that the arc
        // door stands in for one over the whole turn, and that what
        // it returns encloses.
        let torus = Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let (lo, hi) = circle_residual_extremes(
            &torus,
            &geom::Circle::new(
                geom::Frame::new(center, axis, u_ref),
                geom_core::Size::fixture(radius),
            ),
        )
        .expect("the torus arm");
        let mut seen_lo = f64::INFINITY;
        let mut seen_hi = f64::NEG_INFINITY;
        for i in 0..4096 {
            let r = implicit_residual(&torus, eval(core::f64::consts::TAU * f64::from(i) / 4096.0));
            assert!(
                lo <= r && r <= hi,
                "torus sample {r} escapes [{lo}, {hi}] — the subdivision is unsound"
            );
            seen_lo = seen_lo.min(r);
            seen_hi = seen_hi.max(r);
        }
        // And it is not the whole world: the charge is small against
        // the range it widens.
        assert!(
            seen_lo - lo < 0.1 * (seen_hi - seen_lo) && hi - seen_hi < 0.1 * (seen_hi - seen_lo),
            "the charge dominates the range it widens: [{lo}, {hi}] around [{seen_lo}, {seen_hi}]"
        );
        // The cone keeps the frontier door: no harmonic form and no
        // curvature bound either.
        let cone = Surface::Cone {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
        };
        assert!(
            circle_residual_extremes(
                &cone,
                &geom::Circle::new(
                    geom::Frame::new(center, axis, u_ref),
                    geom_core::Size::fixture(radius)
                )
            )
            .is_none()
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod arc_clearance_tests {
    use core::f64::consts::{PI, TAU};

    use test_utils::fuzz;

    use super::*;

    /// One (surface, circle) pair the rows below sample.
    struct Case {
        name: &'static str,
        surface: Surface<f64>,
        center: Point3<f64>,
        axis: Vec3<f64>,
        radius: f64,
        u_ref: Vec3<f64>,
    }

    fn case(
        name: &'static str,
        surface: Surface<f64>,
        center: Point3<f64>,
        axis: Vec3<f64>,
        radius: f64,
        u_ref: Vec3<f64>,
    ) -> Case {
        Case {
            name,
            surface,
            center,
            axis,
            radius,
            u_ref,
        }
    }

    /// A spread of (surface, circle) pairs whose composed residual
    /// exercises BOTH harmonics: the cylinder rows tilt the circle
    /// against the wall axis, which is the only way `A₂` is nonzero,
    /// and the plane/sphere rows pin the first-harmonic-only arms.
    fn cases() -> Vec<Case> {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        // A circle whose axis is tilted 45° from the wall's: the
        // composed squared distance then has a genuine second harmonic.
        let tilt = Vec3::new(0.0, 1.0, 1.0).normalize();
        let tilt_u = Vec3::new(1.0, 0.0, 0.0);
        let steep = Vec3::new(0.0, 3.0, 1.0).normalize();
        vec![
            case(
                "cylinder, tilted circle (A2 large)",
                Surface::Cylinder {
                    frame: geom::Frame::new(Point3::new(-1.0, 0.0, 0.0), z, x),
                    radius: geom::Radius::fixture(1.6, geom_core::Tol::witness()),
                },
                Point3::new(0.0, 0.0, 0.0),
                tilt,
                1.0,
                tilt_u,
            ),
            case(
                "cylinder, steeply tilted circle",
                Surface::Cylinder {
                    frame: geom::Frame::new(Point3::new(0.4, -0.3, 0.0), z, x),
                    radius: geom::Radius::fixture(0.9, geom_core::Tol::witness()),
                },
                Point3::new(0.2, 0.1, 0.0),
                steep,
                1.3,
                tilt_u,
            ),
            case(
                "cylinder, coaxial circle (A2 = 0)",
                Surface::Cylinder {
                    frame: geom::Frame::new(Point3::new(-1.0, 0.0, 0.0), z, x),
                    radius: geom::Radius::fixture(1.6, geom_core::Tol::witness()),
                },
                Point3::new(0.0, 0.0, 0.0),
                z,
                1.0,
                x,
            ),
            case(
                "sphere",
                Surface::Sphere {
                    frame: geom::Frame::new(Point3::new(-1.0, 0.0, 0.0), z, x),
                    radius: geom::Radius::fixture(1.2, geom_core::Tol::witness()),
                },
                Point3::new(0.0, 0.0, 0.0),
                z,
                1.0,
                x,
            ),
            case(
                "plane",
                Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.1),
                        Vec3::new(0.3, 0.0, 1.0).normalize(),
                        x,
                    ),
                },
                Point3::new(0.0, 0.0, 0.0),
                z,
                1.0,
                x,
            ),
            // The torus arm's three shapes. It has no harmonic
            // triple, so its bound comes from the certified
            // `|(d²)″|` of `docs/CURVED-TORUS-SPEC.md` §PR-2 — and
            // the three terms that bound differ in which of these
            // reaches them: the coplanar case has `a_h = 0` and
            // exercises the radial channel alone, the tilted case
            // turns on the axial channel (`a_h ≠ 0`, the
            // n-projection terms), and the near-axis case drives
            // `2ρ_c²/ρ_min` — the term the through-axis row below
            // takes to infinity.
            case(
                "torus, coplanar offset circle",
                Surface::Torus {
                    frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z, x),
                    ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
                },
                Point3::new(1.7, 0.0, 0.0),
                z,
                0.8,
                x,
            ),
            case(
                "torus, tilted circle (a_h large)",
                Surface::Torus {
                    frame: geom::Frame::new(Point3::new(0.1, -0.2, 0.0), z, x),
                    ring: geom::RingTorus::fixture(1.2, 0.3, geom_core::Tol::witness()),
                },
                Point3::new(0.3, 0.4, 0.2),
                tilt,
                1.1,
                tilt_u,
            ),
            case(
                "torus, near-axis circle",
                Surface::Torus {
                    frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z, x),
                    ring: geom::RingTorus::fixture(0.9, 0.2, geom_core::Tol::witness()),
                },
                Point3::new(0.66, 0.0, 0.35),
                steep,
                0.6,
                tilt_u,
            ),
        ]
    }

    fn residual_at(
        s: &Surface<f64>,
        c: Point3<f64>,
        axis: Vec3<f64>,
        r: f64,
        u: Vec3<f64>,
        theta: f64,
    ) -> f64 {
        let v = axis.cross(u);
        implicit_residual(s, c + u * (r * theta.cos()) + v * (r * theta.sin()))
    }

    /// **The curvature bound must ENCLOSE.** `|F″| ≤ A₁ + 4A₂` is what
    /// licenses the arc's chord-dip clearance, and it is the one
    /// constant in that computation whose only effect is to WIDEN
    /// acceptance — too small and the boolean's circle row clears an
    /// arc that meets the face.
    ///
    /// Sampled second differences are the oracle. **Planted-corruption
    /// check**: replacing the `4.0` in
    /// [`circle_residual_curvature_bound`] with `2.0` reds this row on
    /// both tilted-cylinder cases (their `A₂` is the dominant term);
    /// the coaxial, sphere and plane cases have `A₂ = 0` and cannot
    /// see that constant at all, which is why the tilted rows are here.
    /// The torus arm's terms are covered the same way and by the same
    /// argument — each of §PR-2's four terms dominates in one of the
    /// three torus cases, so dropping the `D_max·ρ″` product reds the
    /// near-axis case and flipping the sign of either n-projection
    /// term reds the tilted one.
    #[test]
    fn the_curvature_bound_encloses_the_sampled_second_derivative() {
        const N: usize = 4096;
        for Case {
            name,
            surface: s,
            center: c,
            axis,
            radius: r,
            u_ref: u,
        } in cases()
        {
            let bound = circle_residual_curvature_bound(
                &s,
                &geom::Circle::new(geom::Frame::new(c, axis, u), geom_core::Size::fixture(r)),
            )
            .expect("closed form");
            let h = TAU / N as f64;
            let mut worst: f64 = 0.0;
            for k in 0..N {
                let t = k as f64 * h;
                let f2 = (residual_at(&s, c, axis, r, u, t + h)
                    - 2.0 * residual_at(&s, c, axis, r, u, t)
                    + residual_at(&s, c, axis, r, u, t - h))
                    / (h * h);
                worst = worst.max(f2.abs());
            }
            assert!(
                bound >= worst - 1e-6,
                "{name}: |F''| bound {bound} under-encloses the sampled {worst}"
            );
        }
    }

    /// **The enclosure's lower end must LOWER-bound the arc.** This is
    /// the boolean circle row's accepting computation, read through
    /// the door the row actually calls: an arc clears when
    /// [`circle_arc_residual_range`]'s `lo` is positive, so `lo` must
    /// never exceed the arc's true minimum. Every span from a sliver
    /// to a full turn, on every case.
    ///
    /// It used to spell the deleted two-endpoint chord dip by hand —
    /// arithmetic no shipped code computes any more, so a row over it
    /// was testing a formula rather than a door.
    ///
    /// The same `4.0 → 2.0` corruption reds this row, and it is the
    /// row that names the CONSEQUENCE: the bound would claim clearance
    /// the arc does not have.
    #[test]
    fn the_enclosure_never_exceeds_the_arcs_true_minimum() {
        const N: usize = 512;
        for Case {
            name,
            surface: s,
            center: c,
            axis,
            radius: r,
            u_ref: u,
        } in cases()
        {
            for span_steps in 1..=16 {
                let span = TAU * f64::from(span_steps) / 16.0;
                for start_steps in 0..8 {
                    let t0 = TAU * f64::from(start_steps) / 8.0;
                    let t1 = t0 + span;
                    let (claimed, top) = circle_arc_residual_range(
                        &s,
                        &geom::Circle::new(
                            geom::Frame::new(c, axis, u),
                            geom_core::Size::fixture(r),
                        ),
                        t0,
                        t1,
                    )
                    .expect("every case here has a curvature bound");
                    let mut truth = f64::INFINITY;
                    let mut peak = f64::NEG_INFINITY;
                    for k in 0..=N {
                        let t = t0 + span * k as f64 / N as f64;
                        truth = truth.min(residual_at(&s, c, axis, r, u, t));
                        peak = peak.max(residual_at(&s, c, axis, r, u, t));
                    }
                    assert!(
                        claimed <= truth + 1e-9 && top >= peak - 1e-9,
                        "{name}: span {span} from {t0}: the enclosure [{claimed}, {top}] \
                         does not hold the arc's [{truth}, {peak}]"
                    );
                }
            }
        }
    }

    /// **The accepting direction EXISTS, and these are its numbers.**
    /// A row that only checked soundness would stay green if the arc
    /// bound were deleted, so this pins a configuration where the arc
    /// decides and the carrier cannot: a unit circle about the origin
    /// against a wall of radius 1.6 about `(−1, 0)`. The carrier dives
    /// 0.8 m inside that wall near `θ = π`, so the whole-circle
    /// enclosure straddles and refuses; the 60° arc from `θ = 0` stands
    /// clear, and the chord-dip bound proves it.
    #[test]
    fn a_short_arc_clears_a_carrier_that_straddles() {
        let s = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(-1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.6, geom_core::Tol::witness()),
        };
        let (c, axis, r, u) = (
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            1.0,
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (lo, hi) = circle_residual_extremes(
            &s,
            &geom::Circle::new(geom::Frame::new(c, axis, u), geom_core::Size::fixture(r)),
        )
        .expect("closed form");
        let carrier_margin = lo.max(-hi);
        assert!(
            carrier_margin < 0.0,
            "the carrier must straddle for this row to mean anything: {carrier_margin}"
        );
        let (t0, t1) = (0.0, PI / 3.0);
        // Through the door, not through the deleted two-endpoint fold:
        // this is the arithmetic `reduce.rs` runs.
        let (arc_lo, arc_hi) = circle_arc_residual_range(
            &s,
            &geom::Circle::new(geom::Frame::new(c, axis, u), geom_core::Size::fixture(r)),
            t0,
            t1,
        )
        .expect("closed form");
        let arc_margin = arc_lo.max(-arc_hi);
        assert!(
            arc_margin > 1e-3,
            "the arc must clear DEFINITELY, well outside any band: {arc_margin}"
        );
        // And the arc really is clear — the bound is not clearing a
        // meeting.
        for k in 0..=512 {
            let t = t0 + (t1 - t0) * f64::from(k) / 512.0;
            assert!(residual_at(&s, c, axis, r, u, t) > 0.0);
        }
    }

    /// **A circle that may reach the torus's axis has NO finite
    /// curvature bound, and the arithmetic says so.** `ρ_min = 0`
    /// puts a zero in the denominator of `2ρ_c²/ρ_min`; the residual
    /// really does have a kink on the axis (the chart's `|w|` is not
    /// differentiable there), so an infinite enclosure is the honest
    /// answer and not a limitation. No branch tests for it — this row
    /// exists because a branch is exactly what a later reader would
    /// be tempted to add.
    ///
    /// The consumer's reading of the infinity is the point: the
    /// margin `lo.max(-hi)` is `−∞`, which is a definite NEGATIVE and
    /// takes the typed frontier door, never a clearance.
    #[test]
    fn a_through_axis_circle_encloses_infinitely_rather_than_branching() {
        let s = Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
        };
        // A circle in the ring plane whose centre stands exactly its
        // own radius from the axis: it MEETS the axis, at `t = π`.
        let center = Point3::new(0.5, 0.0, 0.0);
        let (lo, hi) = circle_arc_residual_range(
            &s,
            &geom::Circle::new(
                geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(0.5),
            ),
            0.0,
            TAU,
        )
        .expect("the torus arm answers, infinitely");
        assert!(
            lo == f64::NEG_INFINITY && hi == f64::INFINITY,
            "the through-axis enclosure must be the whole line: [{lo}, {hi}]"
        );
        assert!(
            lo.max(-hi) == f64::NEG_INFINITY,
            "and the consumer's margin must be a definite negative"
        );
        let bound = circle_residual_curvature_bound(
            &s,
            &geom::Circle::new(
                geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(0.5),
            ),
        )
        .expect("the torus arm answers");
        assert!(bound.is_infinite(), "the bound itself is infinite: {bound}");
    }

    /// The same circle at the **interval** scalar: the division by an
    /// enclosure that contains zero poisons rather than overflowing,
    /// and a poisoned margin is what the boolean lane escalates on.
    #[test]
    fn a_through_axis_circle_poisons_the_interval_lane() {
        use geom_core::Interval;
        let i = Interval::from_f64;
        let s = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(i(0.0), i(0.0), i(0.0)),
                Vec3::new(i(0.0), i(0.0), i(1.0)),
                Vec3::new(i(1.0), i(0.0), i(0.0)),
            ),
            ring: geom::RingTorus::fixture(i(1.0), i(0.25), geom_core::Tol::witness()),
        };
        let center = Point3::new(i(0.5), i(0.0), i(0.0));
        let (lo, hi) = circle_arc_residual_range(
            &s,
            &geom::Circle::new(
                geom::Frame::new(
                    center,
                    Vec3::new(i(0.0), i(0.0), i(1.0)),
                    Vec3::new(i(1.0), i(0.0), i(0.0)),
                ),
                geom_core::Size::fixture(i(0.5)),
            ),
            i(0.0),
            Interval::tau(),
        )
        .expect("the torus arm answers");
        // The claim is POISON, specifically. A finite
        // `[−charge, +charge]` also satisfies "never certifies a
        // clearance", so a weaker assertion here could not tell the
        // arithmetic's honest refusal from a branch that clamped
        // `ρ_min` off zero and returned a finite bound.
        let margin = lo.max(-hi);
        assert!(
            lo.is_poison() && hi.is_poison() && margin.is_poison(),
            "the interval lane must POISON on the axis, not enclose: [{lo:?}, {hi:?}]"
        );
        let bound = circle_residual_curvature_bound(
            &s,
            &geom::Circle::new(
                geom::Frame::new(
                    center,
                    Vec3::new(i(0.0), i(0.0), i(1.0)),
                    Vec3::new(i(1.0), i(0.0), i(0.0)),
                ),
                geom_core::Size::fixture(i(0.5)),
            ),
        )
        .expect("the torus arm answers");
        assert!(
            bound.is_poison(),
            "and so must the bound behind it: {bound:?}"
        );
    }

    /// **The schedule reaches BOTH ends of the arc, exactly.** The
    /// chord-dip argument charges each of the `K` sub-intervals
    /// against both of its ends; a schedule that stops one parameter
    /// short leaves the last sub-interval uncharged, and the
    /// enclosure is then unsound wherever the residual's extreme sits
    /// in that cell — which no fixture row can be relied on to catch.
    ///
    /// Both ends are pinned to EXACT equality, which the lerp form
    /// gives and `t₀ + step·k` does not.
    #[test]
    fn the_sample_schedule_reaches_both_ends_of_the_arc() {
        for (t0, t1) in [
            (0.0, TAU),
            (0.0, 0.383_972_435_438_75),
            (-0.5, 0.5),
            (2.9, 3.4),
            (1.0, 1.000_001),
            (TAU, 0.0),
        ] {
            assert!(
                arc_sample(t0, t1, 0) == t0,
                "sample 0 must be exactly t0: {} vs {t0}",
                arc_sample(t0, t1, 0)
            );
            assert!(
                arc_sample(t0, t1, ARC_RESIDUAL_SAMPLES) == t1,
                "sample K must be exactly t1: {} vs {t1}",
                arc_sample(t0, t1, ARC_RESIDUAL_SAMPLES)
            );
            // And the interior is monotone and inside, so the `K`
            // sub-intervals really tile the arc.
            let mut prev = t0;
            for k in 1..=ARC_RESIDUAL_SAMPLES {
                let t = arc_sample(t0, t1, k);
                assert!(
                    (t - prev) * (t1 - t0) >= 0.0,
                    "the schedule must advance toward t1: {prev} -> {t}"
                );
                prev = t;
            }
        }
    }

    /// **The ARC-SCOPED bound, against a dense analytic oracle, on
    /// random configurations.** Adopted from the v6 dual on
    /// `f0f46ebb5` — TARM-R1's probe P1 and TARM-R2's probe C1, which
    /// converged on the same gap: every shipped bound row called the
    /// `[0, τ]` form, so the arc-scoped `f2` — this unit's novelty —
    /// had no direct soundness row at all, and three planted defects
    /// (a signed `h` range, a one-sided `D_max`, a schedule one
    /// parameter short) passed the whole suite.
    ///
    /// The oracle is the closed second derivative of the composed
    /// residual, `(d²)″/2r` with
    /// `(d²)″ = 2[(ρ′)² + (ρ−R)ρ″] + 2[(h′)² + h·h″]` evaluated from
    /// `C′` and `C″` directly — not the bound's own algebra, so a term
    /// dropped or sign-flipped in the bound cannot hide in it.
    #[test]
    fn the_arc_scoped_bound_never_falls_below_a_dense_second_derivative() {
        /// The composed residual's exact `F″` at one parameter.
        fn g2(c: &TorusArcCase, t: f64) -> f64 {
            let Surface::Torus { frame, ring, .. } = c.surface else {
                unreachable!("torus fixture")
            };
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (tc, tn) = (frame.origin(), frame.axis());
            let v = c.axis.cross(c.u_ref);
            let (st, ct) = t.sin_cos();
            let p = c.center + c.u_ref * (c.radius * ct) + v * (c.radius * st);
            let c1 = c.u_ref * (-c.radius * st) + v * (c.radius * ct);
            let c2 = c.u_ref * (-c.radius * ct) + v * (-c.radius * st);
            let q = p - tc;
            let (h, h1, h2) = (q.dot(tn), c1.dot(tn), c2.dot(tn));
            let (w, w1, w2) = (q - tn * h, c1 - tn * h1, c2 - tn * h2);
            let rho = w.norm();
            let rho1 = w.dot(w1) / rho;
            let rho2 = (w1.dot(w1) + w.dot(w2)) / rho - w.dot(w1).powi(2) / rho.powi(3);
            let d2pp = 2.0 * (rho1 * rho1 + (rho - major_radius) * rho2) + 2.0 * (h1 * h1 + h * h2);
            d2pp / (2.0 * minor_radius)
        }

        let mut rng = fuzz::start("implicit::arc_scoped_bound_vs_dense_second_derivative");
        let cases = fuzz::scaled(200);
        let dense = fuzz::scaled(600);
        let (mut min_ratio, mut infinite, mut checked) = (f64::INFINITY, 0u32, 0u32);
        for i in 0..cases {
            let c = random_torus_arc(&mut rng, i);
            let f2 = arc_curvature_bound(
                &c.surface,
                &geom::Circle::new(
                    geom::Frame::new(c.center, c.axis, c.u_ref),
                    geom_core::Size::fixture(c.radius),
                ),
                c.t0,
                c.t1,
            )
            .expect("the torus arm answers");
            if !f2.is_finite() {
                infinite += 1;
                continue;
            }
            let mut worst = 0.0f64;
            for k in 0..=dense {
                let t = c.t0 + (c.t1 - c.t0) * k as f64 / dense as f64;
                worst = worst.max(g2(&c, t).abs());
            }
            assert!(
                f2 >= worst * (1.0 - 1e-9),
                "case {i}: the arc-scoped bound {f2} falls below the dense \
                 |F''| {worst} — {}",
                fuzz::replay()
            );
            checked += 1;
            if worst > 0.0 {
                min_ratio = min_ratio.min(f2 / worst);
            }
        }
        println!(
            "arc-scoped bound: {checked} finite configurations, {infinite} \
             through-axis (infinite by arithmetic); tightest ratio {min_ratio:.4}"
        );
        // The bound must also be USABLE, not merely sound: a bound
        // orders of magnitude over the truth everywhere would pass the
        // assertion above and resolve nothing.
        assert!(
            min_ratio < 1e4,
            "the bound is sound but useless at its tightest: {min_ratio}"
        );
    }

    /// One random torus, circle and arc — the configuration family the
    /// two dense-oracle rows share.
    struct TorusArcCase {
        surface: Surface<f64>,
        center: Point3<f64>,
        axis: Vec3<f64>,
        radius: f64,
        u_ref: Vec3<f64>,
        t0: f64,
        t1: f64,
    }

    fn random_dir(rng: &mut fuzz::Rng) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            if v.norm() > 0.2 && v.norm() < 1.0 {
                return v.normalize();
            }
        }
    }

    fn random_perp(rng: &mut fuzz::Rng, a: Vec3<f64>) -> Vec3<f64> {
        loop {
            let d = random_dir(rng);
            let p = d - a * a.dot(d);
            if p.norm() > 0.2 {
                return p.normalize();
            }
        }
    }

    /// Spans are log-uniform over three decades and centres are drawn
    /// near the torus a quarter of the time, so the family reaches
    /// slivers, whole turns and near-axis circles rather than only
    /// comfortable ones (TARM-R1's `rand_cfg`).
    fn random_torus_arc(rng: &mut fuzz::Rng, i: usize) -> TorusArcCase {
        let big_r = rng.range(0.5, 3.0);
        let tn = random_dir(rng);
        let tc = Point3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        let minor = big_r * rng.range(0.05, 0.6);
        let t_u = random_perp(rng, tn);
        let surface = Surface::Torus {
            frame: geom::Frame::new(tc, tn, t_u),
            ring: geom::RingTorus::fixture(big_r, minor, geom_core::Tol::witness()),
        };
        let t0 = rng.range(0.0, TAU);
        let span = 10f64.powf(rng.range(-3.0, TAU.log10()));
        // One case in eight is a RING-PLANE circle that reaches from
        // near the axis out past the spine, so the radial range
        // straddles `R` with its far-from-spine end at the INNER side.
        // That is the only family where a one-sided `D_max` (the far
        // end alone) under-bounds, and it is a defect no comfortable
        // configuration can see.
        if i % 8 == 1 {
            let e = big_r * rng.range(0.5, 0.7);
            return TorusArcCase {
                surface,
                center: tc + t_u * e,
                axis: tn,
                radius: big_r * rng.range(0.4, 0.5),
                u_ref: t_u,
                t0,
                t1: t0 + span,
            };
        }
        let spread = if i.is_multiple_of(4) { 0.5 } else { 4.0 };
        let axis = random_dir(rng);
        TorusArcCase {
            surface,
            center: tc
                + Vec3::new(
                    rng.range(-spread, spread),
                    rng.range(-spread, spread),
                    rng.range(-spread, spread),
                ),
            axis,
            radius: rng.range(0.05, 4.0),
            u_ref: random_perp(rng, axis),
            t0,
            t1: t0 + span,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod conic_tests {
    //! The ellipse readings of the conic algebra, each against the
    //! residual evaluated pointwise at the carrier's own points — never
    //! against the harmonics' algebra itself.

    use core::f64::consts::TAU;

    use super::*;

    /// **The running residuals are the plain ones, bit for bit.** The
    /// torus's ([`conic_torus_residual`]), the cone's
    /// ([`conic_cone_residual`]) and the sphere's and wall's
    /// ([`conic_quadric_residual`]) values equal [`implicit_residual`] at
    /// [`Conic::point_at`] exactly, on every ellipse here, a skewed frame
    /// and two circles, round the turn — so the walk that bisects on the
    /// one and the meter that bounds the other read the same number — and
    /// each bound is never negative. A circle's point is its own chain,
    /// `c + (u·cos θ + v·sin θ)·r`, not the ellipse's with equal
    /// semi-axes; a mirror spelling one kind's chain for both goes red on
    /// the other.
    #[test]
    fn the_running_residuals_are_the_plain_chain() {
        let first = ellipses()[2];
        let mut conics: Vec<Box<dyn Conic<f64>>> = ellipses()
            .into_iter()
            .map(|e| Box::new(e) as Box<dyn Conic<f64>>)
            .collect();
        conics.push(Box::new(geom::Ellipse::new(
            geom::Frame::new(
                first.frame().origin(),
                first.axis(),
                Vec3::new(1.0, 0.3, 0.1),
            ),
            geom_core::Size::fixture(first.semi_u()),
            geom_core::Size::fixture(first.semi_v()),
        )));
        for (c, n, r) in [
            ([0.2, 0.1, -0.1], [0.0, 0.6, 0.8], 0.7),
            ([1.0, -2.0, 0.5], [2.0, 2.0, 1.0], 1.3),
        ] {
            let n = Vec3::new(n[0], n[1], n[2]).normalize();
            let u = n.cross(Vec3::new(0.3, -0.4, 0.5)).normalize();
            conics.push(Box::new(geom::Circle::new(
                geom::Frame::new(Point3::new(c[0], c[1], c[2]), n, u),
                geom_core::Size::fixture(r),
            )));
        }
        // An ellipse held on its arc reads its own chain, from its anchor.
        let (n, toward) = (Vec3::new(0.3, -0.5, 0.8), Vec3::new(1.0, 0.4, -0.2));
        conics.push(Box::new(geom::Ellipse::anchored(
            Point3::new(0.4, -0.3, 0.2),
            n,
            toward,
            geom_core::Size::fixture(1.6),
            geom_core::Size::fixture(0.7),
        )));
        // And one of equal semi-axes, the round case of that chain.
        conics.push(Box::new(geom::Ellipse::anchored(
            Point3::new(-0.6, 0.2, 0.5),
            n,
            toward,
            geom_core::Size::fixture(1.1),
            geom_core::Size::fixture(1.1),
        )));
        // The axis the surfaces' frames hold, so the running and plain
        // forms read one vector.
        let c = Point3::new(0.3, -0.1, 0.4);
        let frame = geom::Frame::new(c, Vec3::new(0.2, 1.0, -0.3), Vec3::new(1.0, 0.0, 0.0));
        let ax = frame.axis();
        let (big, small) = (1.1, 0.35);
        let (apex, half) = (Point3::new(-0.2, 0.5, -1.0), 0.6);
        let surfaces = [
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
            },
            Surface::Cone {
                frame: frame.with_origin(apex),
                half_angle: geom::HalfAngle::fixture(half),
            },
            Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(0.9, geom_core::Tol::witness()),
            },
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
            },
        ];
        for (k, conic) in conics.iter().map(AsRef::as_ref).enumerate() {
            for s in &surfaces {
                for j in 0..97 {
                    let t = TAU * f64::from(j) / 97.0 - 1.3;
                    let r = match *s {
                        Surface::Torus { .. } => conic_torus_residual(
                            conic,
                            geom::Line {
                                origin: c,
                                dir: geom::stated_direction(ax),
                            },
                            big,
                            small,
                            t,
                        ),
                        Surface::Cone { .. } => conic_cone_residual(
                            conic,
                            geom::Line {
                                origin: apex,
                                dir: geom::stated_direction(ax),
                            },
                            half,
                            t,
                        ),
                        Surface::Sphere { radius, .. } => {
                            conic_quadric_residual(conic, (c, None, radius.get()), t)
                        }
                        Surface::Cylinder { radius, .. } => conic_quadric_residual(
                            conic,
                            (c, Some(geom::stated_direction(ax)), radius.get()),
                            t,
                        ),
                        _ => unreachable!(),
                    };
                    let plain = implicit_residual(s, conic.point_at(t));
                    assert_eq!(
                        r.value.to_bits(),
                        plain.to_bits(),
                        "conic {k} against {s:?} at {t}: running {} against plain {plain}",
                        r.value
                    );
                    assert!(r.error >= 0.0, "conic {k} at {t}: bound {}", r.error);
                }
            }
        }
    }

    /// **An anchored conic's running point bounds its own sum.** Its
    /// value is [`Conic::point_at`]'s bit for bit, and its bound holds
    /// the point's miss off the same sum taken exactly on the stored
    /// anchor, frame and sizes and on the two sines as computed
    /// (`v_ref = axis × u_ref` exactly), with the sines' own ulp, read to
    /// first order, on top: two far-centred ellipses (one of equal
    /// semi-axes) about their anchors and round the turn, and a small pair.
    /// The bound stays within 16 `u` of the terms it sums, the anchor's
    /// coordinate and the two offsets, so a far semi-axis enters it only
    /// through the offset it multiplies. Red with the sines uncharged.
    #[test]
    fn an_anchored_points_running_bound_holds_against_its_exact_sum() {
        use crate::exact_q::Q;
        let u = geom_core::UNIT_ROUNDOFF;
        let (n, toward) = (Vec3::new(0.3, -0.5, 0.8), Vec3::new(1.0, 0.4, -0.2));
        let at = Point3::new(3.7, -1.2, 0.6);
        // An anchor on two signed zeros, whose `v_ref` runs along `−y`: at
        // `t = 0` its `y` sums three negative zeros, so a running value that
        // read a zero's sign otherwise would show.
        let signed_zero = Point3::new(-0.0, -0.0, 0.6);
        let conics: [Box<dyn Conic<f64>>; 5] = [
            Box::new(geom::Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(1e6),
                geom_core::Size::fixture(1e4),
            )),
            Box::new(geom::Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(1500.0),
                geom_core::Size::fixture(1500.0),
            )),
            Box::new(geom::Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(0.4),
                geom_core::Size::fixture(0.9),
            )),
            Box::new(geom::Ellipse::anchored(
                at,
                n,
                toward,
                geom_core::Size::fixture(0.7),
                geom_core::Size::fixture(0.7),
            )),
            Box::new(geom::Ellipse::anchored(
                signed_zero,
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(1.0, 0.0, 0.0),
                geom_core::Size::fixture(0.5),
                geom_core::Size::fixture(0.8),
            )),
        ];
        assert!(
            conics[4].point_at(0.0).y.to_bits() == (-0.0f64).to_bits(),
            "the signed-zero fixture's point at 0 has a negative zero"
        );
        let q3 = |v: Vec3<f64>| [Q::of(v.x), Q::of(v.y), Q::of(v.z)];
        let anchors = [at, at, at, at, signed_zero];
        for (k, conic) in conics.iter().enumerate() {
            let (a, b) = conic.semi_axes();
            let f = conic.frame();
            let (ax, ur) = (q3(f.axis()), q3(f.u_ref()));
            let vr = [
                ax[1].mul(&ur[2]).sub(&ax[2].mul(&ur[1])),
                ax[2].mul(&ur[0]).sub(&ax[0].mul(&ur[2])),
                ax[0].mul(&ur[1]).sub(&ax[1].mul(&ur[0])),
            ];
            let zero = anchors[k];
            let zero_q = q3(zero - Point3::origin());
            for t in [
                0.0, 1e-9, -3e-7, 1e-4, -2.5e-3, 0.04, -0.7, 1.3, 2.0, -3.1, 3.1,
            ] {
                let got = conic.running_point(t);
                let p = conic.point_at(t);
                let (sh, s) = ((t * 0.5).sin(), t.sin());
                let ku = Q::of(-2.0).mul(&Q::of(sh)).mul(&Q::of(sh));
                let kv = Q::of(s);
                for (i, plain) in [p.x, p.y, p.z].into_iter().enumerate() {
                    assert_eq!(
                        got[i].value.to_bits(),
                        plain.to_bits(),
                        "{conic:?} at {t}, coordinate {i}: the running value is the point's"
                    );
                    let offset = ur[i]
                        .mul(&Q::of(a))
                        .mul(&ku)
                        .add(&vr[i].mul(&Q::of(b)).mul(&kv));
                    let exact = zero_q[i].add(&offset);
                    // The sines' ulp, to first order: `d(−2·sh²) = 4|sh|·δ`.
                    let (uf, vf) = (f.u_ref(), f.v_ref());
                    let (ui, vi) = ([uf.x, uf.y, uf.z][i], [vf.x, vf.y, vf.z][i]);
                    let sines = 2.0 * u * (ui.abs() * a * 4.0 * sh * sh + vi.abs() * b * s.abs());
                    let room = got[i].error - sines;
                    assert!(
                        room >= 0.0 && Q::of(plain).sub(&exact).within(-room, room),
                        "{conic:?} at {t}, coordinate {i}: the bound {:e} (sines {sines:e}) \
                         does not hold the sum's miss",
                        got[i].error
                    );
                    // At the anchor's own scale: a far semi-axis enters
                    // only through the offset it multiplies.
                    let terms = [zero.x, zero.y, zero.z][i].abs() + a * 2.0 * sh * sh + b * s.abs();
                    assert!(
                        got[i].error <= 16.0 * u * terms,
                        "{conic:?} at {t}, coordinate {i}: the bound {:e} is past 16 u of its \
                         terms {terms:e}",
                        got[i].error
                    );
                }
            }
        }
    }

    /// **The torus implicit along a conic is the degree-4 polynomial the
    /// harmonics spell.** Against tori in several poses, for every
    /// ellipse here, a circle, and a frame that is not orthonormal, the
    /// polynomial read from [`conic_torus_harmonics`] agrees with
    /// `F = (|q|² + R² − r²)² − 4R²(|q|² − (q·â)²)` evaluated at the
    /// carrier's own points to within the rounding charged against its
    /// term bound; on the circle its third and fourth harmonics are
    /// rounding too. And `F = 2r·res·Q` places `|F| / |res|` between the
    /// two floors it reports, away from the surface's own zero set.
    #[test]
    fn the_torus_harmonics_are_the_implicit_along_the_carrier() {
        let tori = [
            (
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                0.55,
                0.2,
            ),
            (
                Point3::new(0.3, -0.1, 0.4),
                Vec3::new(0.2, 1.0, -0.3).normalize(),
                1.1,
                0.35,
            ),
        ];
        let mut conics: Vec<Box<dyn Conic<f64>>> = ellipses()
            .into_iter()
            .map(|e| Box::new(e) as Box<dyn Conic<f64>>)
            .collect();
        conics.push(Box::new(geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.2, 0.1, -0.1),
                Vec3::new(0.0, 0.6, 0.8),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(0.7),
        )));
        let first = ellipses()[0];
        conics.push(Box::new(geom::Ellipse::new(
            geom::Frame::new(
                first.frame().origin(),
                first.axis(),
                Vec3::new(1.0, 0.003, 0.0),
            ),
            geom_core::Size::fixture(first.semi_u()),
            geom_core::Size::fixture(first.semi_v()),
        )));
        for (k, conic) in conics.iter().map(AsRef::as_ref).enumerate() {
            for &(c, ax, big, small) in &tori {
                let h = conic_torus_harmonics(
                    conic,
                    geom::Line {
                        origin: c,
                        dir: geom::stated_direction(ax),
                    },
                    big,
                    small,
                );
                let noise = rounding_charge(h.terms);
                for j in 0..64 {
                    let t = TAU * f64::from(j) / 64.0;
                    let q = conic.point_at(t) - c;
                    let (s, hh) = (q.norm_squared(), q.dot(ax));
                    let direct =
                        (s + big * big - small * small).powi(2) - 4.0 * big * big * (s - hh * hh);
                    let poly = (0..5).fold(0.0, |acc, m| {
                        let (sm, cm) = (f64::from(m) * t).sin_cos();
                        acc + h.cos[m as usize] * cm + h.sin[m as usize] * sm
                    });
                    assert!(
                        (poly - direct).abs() <= noise,
                        "conic {k}: at {t} the polynomial reads {poly}, the implicit {direct}"
                    );
                    let res = implicit_residual(
                        &Surface::Torus {
                            frame: geom::Frame::new(c, ax, Vec3::new(1.0, 0.0, 0.0)),
                            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
                        },
                        conic.point_at(t),
                    );
                    if res.abs() > 1e-6 {
                        let ratio = direct.abs() / res.abs();
                        assert!(
                            ratio >= ring_floor_of(big, small) * (1.0 - 1e-9)
                                && ratio <= h.f_per_metre_hi * (1.0 + 1e-9),
                            "conic {k}: |F|/|res| = {ratio} outside [{}, {}]",
                            ring_floor_of(big, small),
                            h.f_per_metre_hi
                        );
                    }
                }
                if k == conics.len() - 2 {
                    for m in 3..5 {
                        assert!(
                            h.cos[m].abs() <= noise && h.sin[m].abs() <= noise,
                            "the circle's harmonic {m}: {} {}",
                            h.cos[m],
                            h.sin[m]
                        );
                    }
                }
            }
        }
    }

    /// **The jet is the harmonics' derivatives, read at the point.** For
    /// every conic and torus of
    /// [`the_torus_harmonics_are_the_implicit_along_the_carrier`], the
    /// skewed frame included, [`conic_torus_jet`]'s `F⁽ʲ⁾` agrees with the
    /// `j`-th derivative of the degree-4 polynomial the harmonics spell to
    /// within its own bound plus the harmonics' `4ʲ·noise` (Bernstein).
    /// And on a circle of radius 1000 grazing the tube, where the
    /// harmonics' noise is some `10⁻³` m⁴, the jet's bounds stay within
    /// `10⁻⁹` of its scale there.
    #[test]
    fn the_jet_is_the_harmonics_derivatives_at_the_point() {
        let tori = [
            (
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                0.55,
                0.2,
            ),
            (
                Point3::new(0.3, -0.1, 0.4),
                Vec3::new(0.2, 1.0, -0.3).normalize(),
                1.1,
                0.35,
            ),
        ];
        let mut conics: Vec<Box<dyn Conic<f64>>> = ellipses()
            .into_iter()
            .map(|e| Box::new(e) as Box<dyn Conic<f64>>)
            .collect();
        conics.push(Box::new(geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.2, 0.1, -0.1),
                Vec3::new(0.0, 0.6, 0.8),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(0.7),
        )));
        let first = ellipses()[0];
        conics.push(Box::new(geom::Ellipse::new(
            geom::Frame::new(
                first.frame().origin(),
                first.axis(),
                Vec3::new(1.0, 0.003, 0.0),
            ),
            geom_core::Size::fixture(first.semi_u()),
            geom_core::Size::fixture(first.semi_v()),
        )));
        for (k, conic) in conics.iter().map(AsRef::as_ref).enumerate() {
            for &(c, ax, big, small) in &tori {
                let h = conic_torus_harmonics(
                    conic,
                    geom::Line {
                        origin: c,
                        dir: geom::stated_direction(ax),
                    },
                    big,
                    small,
                );
                let noise = rounding_charge(h.terms);
                for i in 0..64 {
                    let t = TAU * f64::from(i) / 64.0;
                    let jet = conic_torus_jet(
                        conic,
                        geom::Line {
                            origin: c,
                            dir: geom::stated_direction(ax),
                        },
                        big,
                        small,
                        t,
                    );
                    for (j, got) in jet.iter().enumerate() {
                        let want = (1..5).fold(if j == 0 { h.cos[0] } else { 0.0 }, |acc, m| {
                            let mf = f64::from(m);
                            let (sm, cm) = (mf * t).sin_cos();
                            let (a, b) = (h.cos[m as usize], h.sin[m as usize]);
                            // The `j`-th derivative turns harmonic `m` by `jπ/2`.
                            let turned = match j {
                                0 => a * cm + b * sm,
                                1 => b * cm - a * sm,
                                2 => -(a * cm + b * sm),
                                _ => a * sm - b * cm,
                            };
                            acc + mf.powi(j as i32) * turned
                        });
                        let room = got.error + 4f64.powi(j as i32) * noise;
                        assert!(
                            (got.value - want).abs() <= room,
                            "conic {k}, F^({j}) at {t}: the jet reads {} ± {}, the harmonics {want}",
                            got.value,
                            got.error
                        );
                    }
                }
            }
        }
        let rho = 1000.0;
        let (big, small) = (1.0, 0.25);
        let graze = geom::Circle::new(
            geom::Frame::new(
                Point3::new(big + small + rho, 0.0, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(-1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(rho),
        );
        let (c, ax) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let noise = rounding_charge(
            conic_torus_harmonics(
                &graze,
                geom::Line {
                    origin: c,
                    dir: geom::stated_direction(ax),
                },
                big,
                small,
            )
            .terms,
        );
        assert!(noise > 1e-4, "the harmonics' noise at ρ = {rho}: {noise}");
        for t in [0.0, 1e-4, -2e-3] {
            let jet = conic_torus_jet(
                &graze,
                geom::Line {
                    origin: c,
                    dir: geom::stated_direction(ax),
                },
                big,
                small,
                t,
            );
            for (j, got) in jet.iter().enumerate() {
                let scale = (big + small).powi(4) * rho.powi(j as i32);
                assert!(
                    got.error <= 1e-9 * scale,
                    "ρ = {rho}, F^({j}) at {t}: bound {} against the scale {scale}",
                    got.error
                );
            }
        }
    }

    /// Unit, orthogonal frames at several tilts and eccentricities, in
    /// every stored order and sign.
    fn ellipses() -> Vec<geom::Ellipse<f64>> {
        let frame = |n: [f64; 3], u: [f64; 3]| {
            let n = Vec3::from_array(n).normalize();
            let u = Vec3::from_array(u);
            let u = (u - n * u.dot(n)).normalize();
            (n, u)
        };
        [
            (
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                [0.1, -0.2, 0.3],
                0.6,
                0.25,
            ),
            (
                [0.3, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 0.5],
                0.5234,
                0.5,
            ),
            ([1.0, 2.0, 0.5], [0.0, 1.0, 1.0], [0.4, 0.1, -0.2], 0.9, 0.3),
            ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.2, 0.0, 0.1], 0.4, 0.39),
            // A stored order the bounds must not trust: `semi_v > semi_u`.
            ([1.0, 2.0, 0.5], [0.0, 1.0, 1.0], [0.4, 0.1, -0.2], 0.3, 0.9),
        ]
        .into_iter()
        .map(|(n, u, c, semi_u, semi_v)| {
            let (axis, u_ref) = frame(n, u);
            geom::Ellipse::new(
                geom::Frame::new(Point3::from_array(c), axis, u_ref),
                geom_core::Size::fixture(semi_u),
                geom_core::Size::fixture(semi_v),
            )
        })
        .collect()
    }

    /// One surface of every kind with an enclosure.
    fn surfaces() -> Vec<Surface<f64>> {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        vec![
            Surface::Sphere {
                frame: geom::Frame::new(Point3::new(0.2, 0.1, 0.3), z, x),
                radius: geom::Radius::fixture(0.45, geom_core::Tol::witness()),
            },
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.3, 0.0),
                    Vec3::new(0.2, 0.0, 1.0).normalize(),
                    Vec3::new(1.0, 0.0, -0.2).normalize(),
                ),
                radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
            },
            Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.1, 0.0, 0.2),
                    Vec3::new(0.0, 0.3, 1.0).normalize(),
                    x,
                ),
                ring: geom::RingTorus::fixture(0.8, 0.25, geom_core::Tol::witness()),
            },
        ]
    }

    /// The sphere and cylinder residuals along an ellipse ARE the
    /// degree-2 trigonometric polynomial: at every sampled parameter the
    /// harmonics agree with the residual of the point to rounding.
    #[test]
    fn the_harmonics_are_the_residual_along_an_ellipse() {
        for (i, conic) in ellipses().iter().enumerate() {
            for s in &surfaces()[..2] {
                let h = match *s {
                    Surface::Sphere { frame, radius, .. } => {
                        let center = frame.origin();
                        conic_sphere_harmonics(conic, center, radius.get())
                    }
                    Surface::Cylinder { frame, radius, .. } => {
                        let (origin, axis) = (frame.origin(), frame.axis());
                        conic_cylinder_harmonics(
                            conic,
                            geom::Line {
                                origin,
                                dir: geom::stated_direction(axis),
                            },
                            radius.get(),
                        )
                    }
                    _ => unreachable!(),
                };
                for k in 0..360 {
                    let t = TAU * f64::from(k) / 360.0;
                    let poly = h.c0
                        + h.c1 * t.cos()
                        + h.s1 * t.sin()
                        + h.c2 * (2.0 * t).cos()
                        + h.s2 * (2.0 * t).sin();
                    let direct = implicit_residual(s, conic.point_at(t));
                    assert!(
                        (poly - direct).abs() < 1e-14,
                        "ellipse {i} against {s:?} at θ = {t}: {poly} vs {direct}"
                    );
                }
            }
        }
    }

    /// **The arc enclosure holds for every stored frame** — a counterexample
    /// search over random ellipses in either stored order (eccentricity
    /// up to 20), against random tori, spheres and walls, on arcs
    /// log-uniform over three decades: every one of a dense run of
    /// pointwise residuals lies inside the arc's range. Reading the stored
    /// `semi_u` as the speed bound (an ellipse stored with
    /// `semi_v > semi_u`) fails it.
    #[test]
    fn the_arc_enclosure_holds_for_any_stored_frame() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("implicit::conic_arc_enclosure_any_frame");
        let unit = |rng: &mut fuzz::Rng| loop {
            let v = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            if v.norm() > 0.2 && v.norm() < 1.0 {
                return v.normalize();
            }
        };
        let dense = fuzz::scaled(400);
        for i in 0..fuzz::scaled(300) {
            let axis = unit(&mut rng);
            let u = unit(&mut rng);
            let u_ref = (u - axis * u.dot(axis)).normalize();
            let big = rng.range(0.1, 2.0);
            let small = big / rng.range(1.0, 20.0);
            let (semi_u, semi_v) = if rng.below(2) == 0 {
                (big, small)
            } else {
                (small, big)
            };
            let conic = geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                    ),
                    axis,
                    u_ref,
                ),
                geom_core::Size::fixture(semi_u),
                geom_core::Size::fixture(semi_v),
            );
            let x = Vec3::new(1.0, 0.0, 0.0);
            let n = unit(&mut rng);
            let spine = rng.range(0.5, 2.0);
            let s = match i % 3 {
                0 => Surface::Torus {
                    frame: geom::Frame::new(
                        Point3::new(rng.range(-0.5, 0.5), 0.0, 0.0),
                        n,
                        (x - n * x.dot(n)).normalize(),
                    ),
                    ring: geom::RingTorus::fixture(
                        spine,
                        spine * rng.range(0.05, 0.6),
                        geom_core::Tol::witness(),
                    ),
                },
                1 => Surface::Sphere {
                    frame: geom::Frame::new(
                        Point3::new(0.0, rng.range(-0.5, 0.5), 0.0),
                        n,
                        (x - n * x.dot(n)).normalize(),
                    ),
                    radius: geom::Radius::fixture(spine, geom_core::Tol::witness()),
                },
                _ => Surface::Cylinder {
                    frame: geom::Frame::new(
                        Point3::new(0.0, 0.0, rng.range(-0.5, 0.5)),
                        n,
                        (x - n * x.dot(n)).normalize(),
                    ),
                    radius: geom::Radius::fixture(spine, geom_core::Tol::witness()),
                },
            };
            let t0 = rng.range(0.0, TAU);
            let t1 = t0 + 10f64.powf(rng.range(-3.0, TAU.log10()));
            let (lo, hi) = conic_arc_residual_range(&s, &conic, t0, t1).expect("an enclosure");
            for k in 0..=dense {
                let t = t0 + (t1 - t0) * k as f64 / dense as f64;
                let r = implicit_residual(&s, conic.point_at(t));
                assert!(
                    lo <= r && r <= hi,
                    "case {i}, {conic:?} against {s:?} on [{t0}, {t1}] at {t}: {r} outside \
                     [{lo}, {hi}] — {}",
                    fuzz::replay()
                );
            }
        }
    }

    /// **The enclosures enclose, on an ellipse**: over arcs of several
    /// spans, the arc range and the whole-carrier extremes hold every
    /// one of a dense run of pointwise residuals — the torus arm's
    /// curvature bound read at the semi-major axis included.
    #[test]
    fn the_arc_enclosures_hold_a_dense_ellipse_sampling() {
        for (i, conic) in ellipses().iter().enumerate() {
            for s in &surfaces() {
                let (lo, hi) = conic_residual_extremes(s, conic).expect("an enclosure");
                for (t0, span) in [(0.0, TAU), (0.4, 1.3), (-2.0, 0.2), (2.5, 3.0)] {
                    let t1 = t0 + span;
                    let (alo, ahi) =
                        conic_arc_residual_range(s, conic, t0, t1).expect("an enclosure");
                    for k in 0..=20_000 {
                        let t = t0 + span * f64::from(k) / 20_000.0;
                        let r = implicit_residual(s, conic.point_at(t));
                        assert!(
                            alo <= r && r <= ahi,
                            "ellipse {i} against {s:?} on [{t0}, {t1}] at {t}: {r} outside \
                             the arc's [{alo}, {ahi}]"
                        );
                        assert!(
                            lo <= r && r <= hi,
                            "ellipse {i} against {s:?} at {t}: {r} outside the carrier's \
                             [{lo}, {hi}]"
                        );
                    }
                }
            }
        }
    }
}
