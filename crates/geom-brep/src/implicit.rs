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

use geom::{Conic, Surface};
use geom_core::rounding_charge;
use geom_core::{Mat3, Point3, Real, Rounded, Vec3};

use crate::enters::OutwardNormal;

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

/// The factor a CEILING read from the carrier is padded by, so that the
/// `f64` value bounds the true one: the cone's reach `R`
/// ([`conic_cone_form`]) and the torus's reach and surface ceilings
/// ([`ConicTorusForm`]). Each is built by sums, products, squares and
/// square roots at most a dozen correctly rounded operations deep, every
/// one off by at most the unit roundoff `u` relative to what it forms.
/// To first order the ceiling is off by well under `32u`, and `64u`
/// doubles that for the second-order terms. A ROUNDING estimate, as
/// [`geom_core::SHORT_CHAIN_ULPS`] is. The torus's floor ([`ring_floor`],
/// four operations from the radii, each off by `u` relative) is divided
/// by it.
// bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
const CEILING_PAD: f64 = 1.0 + 64.0 * geom_core::UNIT_ROUNDOFF;
/// **The chord-dip charge, spelled once**: how far a C² function of
/// second-derivative bound `f2` can leave the chord of a sub-interval
/// of width `step` — `f2·step²/8`.
pub(crate) fn chord_dip_charge<T: Real>(f2: T, step: T) -> T {
    f2 * step.powi(2) * T::from_f64(0.125)
}

/// **A conic's residual against a sphere, a cylinder wall or a cone, as
/// the polynomial along it** ([`geom::ConicPoly`]), in metres of
/// residual-form: `F = Q/per`, `Q` the surface's quadric form along the
/// carrier, read from the point the conic stores.
///
/// On a sphere or a wall `Q = |⊥(C(θ) − o)|² − r²`, `⊥` the identity or
/// the part across the wall's axis, and `per = 2r`: `F` IS the
/// [`implicit_residual`]'s quadric, of degree two
/// ([`geom::Position::squared_distance`]). On a cone
/// `Q = cos²α·|⊥q|² − sin²α·(q·â)²`, `q = C(θ) − apex`, over the
/// carrier's reach from the apex `R ≥ max |q|` ([`conic_cone_form`]).
/// Every coefficient carries its own rounding, so a value read at a
/// parameter carries the bound that holds there
/// ([`geom::ConicPoly::jet_at`]); the one home of this algebra, read by
/// `curve_face`'s conic root doors.
#[derive(Debug, Clone, Copy)]
pub struct ConicForm<T: Real> {
    /// `F` along the conic.
    pub f: geom::ConicPoly<T>,
    /// The length the m² form is divided by: `2r` on a sphere or a wall,
    /// the carrier's reach from the apex on a cone.
    pub per: T,
    /// A floor on `|F| / |res|` along the carrier, `res` the surface's
    /// [`implicit_residual`]: `1` on a sphere or a wall, where `F` IS the
    /// residual. Its ceiling is `1` on every kind, so `|F| ≤ |res|`
    /// everywhere and a definite sign of `F` is the residual's.
    pub floor: T,
}

/// The quadric arm of [`ConicForm`]: `axis` the wall's, `None` on a
/// sphere.
fn quadric_form<T: Real>(
    conic: &dyn Conic<T>,
    origin: Point3<T>,
    r: T,
    axis: Option<geom_core::UnitVec3<T>>,
) -> ConicForm<T> {
    let per = T::from_f64(2.0) * r;
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let f = conic
        .position()
        .squared_distance(origin, axis)
        .plus(-Rounded::exact(r).square())
        .divided(per);
    ConicForm {
        f,
        per,
        floor: T::one(),
    }
}

/// [`ConicForm`] of `conic` against the wall `(origin, w_axis,
/// w_radius)`. Total arithmetic.
#[must_use]
pub fn conic_cylinder_form<T: Real>(
    conic: &dyn Conic<T>,
    wall: geom::Line<T>,
    w_radius: T,
) -> ConicForm<T> {
    quadric_form(conic, wall.origin, w_radius, Some(wall.dir))
}

/// [`ConicForm`] of `conic` against the sphere `(s_center, s_radius)`.
/// Total arithmetic.
#[must_use]
pub fn conic_sphere_form<T: Real>(
    conic: &dyn Conic<T>,
    s_center: Point3<T>,
    s_radius: T,
) -> ConicForm<T> {
    quadric_form(conic, s_center, s_radius, None)
}

/// [`ConicForm`] of `conic` against the cone `(apex, c_axis,
/// half_angle)`: its quadric form `Q = cos²α·|⊥q|² − sin²α·(q·â)²`,
/// `q = C(θ) − apex`, over the carrier's reach from the apex
/// `R ≥ max |q|`. `c_axis` unit, unchecked. Total arithmetic.
///
/// `⊥q` and `q·â` are of degree one along the carrier, so `Q` is of
/// degree two. Its zero set is the DOUBLE cone, the carrier
/// [`implicit_residual`] states. It is not that residual: on the near
/// nappe `Q = res·g` with `g = ρ cos α + |h| sin α` (`ρ = |⊥q|`,
/// `h = q·â`), and `min(sin α, cos α)·|q| ≤ g ≤ |q|`, so `|F| = |Q|/R` is
/// at most `|res|` everywhere and at least `min(sin α, cos α)·|q|/R` of
/// it. [`ConicForm::floor`] reads that ratio at the carrier's least
/// distance from the apex, the least of `|q|²` over the turn
/// ([`geom::ConicPoly::range_over_turn`]). It vanishes where the carrier
/// may reach the apex, where the cone's gradient does. `R` is the
/// greatest of `|q|²` over the turn, read the same way.
#[must_use]
pub fn conic_cone_form<T: Real>(
    conic: &dyn Conic<T>,
    cone: geom::Line<T>,
    half_angle: T,
) -> ConicForm<T> {
    let geom::Line {
        origin: apex,
        dir: c_axis,
    } = cone;
    let (sin_a, cos_a) = half_angle.sin_cos();
    let (cc, ss) = (
        geom::transcendental(cos_a).square(),
        geom::transcendental(sin_a).square(),
    );
    let position = conic.position();
    let wall = position.squared_distance(apex, Some(c_axis));
    let height = position.height(apex, c_axis.get());
    let q = wall.times(cc).difference(&height.square().times(ss));
    let (near_sq, far_sq) = position.squared_distance(apex, None).range_over_turn();
    let per = far_sq.max(T::zero()).sqrt() * T::from_f64(CEILING_PAD);
    let near = near_sq.max(T::zero()).sqrt();
    ConicForm {
        f: q.divided(per),
        per,
        floor: sin_a.min(cos_a) * near / per,
    }
}

/// **A bound on a conic's chart form `|f|` over its whole turn**, in the
/// form's own units, which the projected row converts to metres
/// (`pcurve_cache::projected::Meters`): on a sphere or a wall
/// `|⊥(p − o)|² − r²` (m²), on a cone `cos²α·|⊥q|² − sin²α·(q·â)²` (m²),
/// on a torus `F` (m⁴, [`ConicTorusForm`]). Each is the form's range over
/// the turn ([`geom::ConicPoly::range_over_turn`]), which holds every
/// coefficient's rounding and the evaluation's: on a quadric times
/// [`ConicForm::per`] ([`conic_sphere_form`], [`conic_cylinder_form`],
/// [`conic_cone_form`]), on a torus as it stands ([`conic_torus_form`]).
/// The charge is what makes the bound hold at `f64`: the torus's
/// degree-four form cancels to `R⁴·ε` of its terms, which is `R²·ε/r`
/// in metres. `None` off those four kinds.
#[must_use]
pub(crate) fn conic_form_sup<T: Real>(surface: &Surface<T>, conic: &dyn Conic<T>) -> Option<T> {
    let sup = |f: &geom::ConicPoly<T>| {
        let (lo, hi) = f.range_over_turn();
        lo.abs().max(hi.abs())
    };
    let quadric = |h: ConicForm<T>| sup(&h.f) * h.per;
    Some(match *surface {
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            quadric(conic_sphere_form(conic, center, radius.get()))
        }
        Surface::Cylinder { frame, radius, .. } => {
            let origin = frame.origin();
            quadric(conic_cylinder_form(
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
            quadric(conic_cone_form(
                conic,
                geom::Line {
                    origin: apex,
                    dir: frame.axis_unit(),
                },
                half_angle.get(),
            ))
        }
        Surface::Torus { frame, ring, .. } => {
            let center = frame.origin();
            let h = conic_torus_form(
                conic,
                geom::Line {
                    origin: center,
                    dir: frame.axis_unit(),
                },
                ring.major_radius(),
                ring.minor_radius(),
            );
            sup(&h.f)
        }
        Surface::Plane { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => {
            return None;
        }
    })
}

/// **A floor on a conic's distance from the axis `(origin, axis)`** over
/// its whole turn: the least of `|⊥(C(θ) − o)|²` over the turn, a
/// polynomial along the conic read from the point it stores
/// ([`geom::ConicPoly::range_over_turn`]), floored at `0` before the root.
#[must_use]
pub(crate) fn conic_axis_distance_floor<T: Real>(conic: &dyn Conic<T>, axis: geom::Line<T>) -> T {
    let (near_sq, _) = conic
        .position()
        .squared_distance(axis.origin, Some(axis.dir))
        .range_over_turn();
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
    let (sin_a, cos_a) = half_angle.sin_cos();
    let (sin_a, cos_a) = (geom::transcendental(sin_a), geom::transcendental(cos_a));
    let q = running_offset(conic, theta, apex);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let axis = exact_vec(c_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let h = dot(q, axis);
    let w: [Rounded<T>; 3] = core::array::from_fn(|i| q[i] - axis[i] * h);
    let rho = (w[0].square() + w[1].square() + w[2].square()).sqrt();
    rho * cos_a - h.abs() * sin_a
}

/// **The torus's implicit along a conic, as the polynomial along it**
/// ([`geom::ConicPoly`]): `F = (S + R² − r²)² − 4R²(S − h²)` with
/// `S = |C(θ) − c|²` of degree two ([`geom::Position::squared_distance`])
/// and `h = (C(θ) − c)·â` of degree one ([`geom::Position::height`]), so
/// `F` is of degree four, formed by the polynomial's products about the
/// point the conic stores: every coefficient carries its own rounding,
/// and a value read at a parameter carries the bound that holds there.
/// On a circle `S`'s second harmonic vanishes and `F` is of degree two
/// in the harmonics ([`Self::degree_two`]).
///
/// `F = 2r·res·Q` with `res` the torus's [`implicit_residual`] and
/// `Q = (ρ + R)² + h² − r²` (`ρ` the distance from the axis), so
/// `|F|` per metre of residual is at least [`ring_floor`] everywhere on a
/// ring, at most [`Self::f_per_metre_hi`] along the carrier, and at
/// most [`Self::f_per_metre_surface`] within `r` of the surface.
#[derive(Debug, Clone, Copy)]
pub struct ConicTorusForm<T: Real> {
    /// `F` along the conic (m⁴), of degree four.
    pub f: geom::ConicPoly<T>,
    /// A ceiling on `|F| / |res|` along the whole carrier:
    /// `2r(√S⁺ + R)²` (`(ρ + R)² + h² ≤ (|q| + R)²`), `S⁺` the top of
    /// `S`'s range over the turn ([`geom::ConicPoly::range_over_turn`]),
    /// padded for the bound's own rounding.
    pub f_per_metre_hi: T,
    /// A ceiling on `|F| / |res|` within `r` of the surface, whatever the
    /// carrier: `2r((2R + 2r)² + 3r²)` (there `ρ ≤ R + 2r` and
    /// `|h| ≤ 2r`). It is the frame-free bound a point the band reads ON
    /// the surface is charged at.
    pub f_per_metre_surface: T,
    s: geom::ConicPoly<T>,
    h: geom::ConicPoly<T>,
    k: Rounded<T>,
    four_rr: Rounded<T>,
}

/// **What the torus's implicit is formed in**: the polynomial along the
/// conic ([`ConicTorusForm`]) and a jet at a point
/// ([`conic_torus_jet`]). Their sums and products are the algebra's own;
/// the formula over them is one ([`torus_implicit`]).
trait TorusTerms<T: Real>: Sized {
    fn plus(&self, k: Rounded<T>) -> Self;
    fn square(&self) -> Self;
    fn difference(&self, o: &Self) -> Self;
    fn times(&self, k: Rounded<T>) -> Self;
}

impl<T: Real> TorusTerms<T> for geom::ConicPoly<T> {
    fn plus(&self, k: Rounded<T>) -> Self {
        geom::ConicPoly::plus(*self, k)
    }
    fn square(&self) -> Self {
        geom::ConicPoly::square(self)
    }
    fn difference(&self, o: &Self) -> Self {
        geom::ConicPoly::difference(self, o)
    }
    fn times(&self, k: Rounded<T>) -> Self {
        geom::ConicPoly::times(*self, k)
    }
}

/// A function's value and first three derivatives at a point, each with
/// its bound.
#[derive(Clone, Copy)]
struct Jet<T: Real>([Rounded<T>; 4]);

impl<T: Real> TorusTerms<T> for Jet<T> {
    fn plus(&self, k: Rounded<T>) -> Self {
        let mut out = self.0;
        out[0] = out[0] + k;
        Self(out)
    }
    fn square(&self) -> Self {
        Self(geom::jet_product(self.0, self.0))
    }
    fn difference(&self, o: &Self) -> Self {
        Self(core::array::from_fn(|i| self.0[i] - o.0[i]))
    }
    fn times(&self, k: Rounded<T>) -> Self {
        Self(self.0.map(|x| x * k))
    }
}

/// **The torus's implicit `F = (S + k)² − 4R²(S − h²)`**, `k = R² − r²`,
/// from `S = |q|²` and `h = q·â` in whichever algebra they are given
/// ([`TorusTerms`]). The one spelling of the expanded `F`; the factored
/// value [`conic_torus_implicit`] reads near the tube is another form on
/// purpose (its own docs).
fn torus_implicit<T: Real, X: TorusTerms<T>>(
    s: &X,
    h: &X,
    k: Rounded<T>,
    four_rr: Rounded<T>,
) -> X {
    s.plus(k)
        .square()
        .difference(&s.difference(&h.square()).times(four_rr))
}

impl<T: Real> ConicTorusForm<T> {
    /// `F` from `S` and `h` ([`ConicTorusForm`]).
    fn of(&self, s: &geom::ConicPoly<T>) -> geom::ConicPoly<T> {
        torus_implicit(s, &self.h, self.k, self.four_rr)
    }

    /// **`F`'s part of degree two in the harmonics, and a bound on the
    /// rest**: `F` formed from `S`'s first degree `S₁`
    /// ([`geom::ConicPoly::split_second`]), with a bound over the turn on
    /// the exact `|F − F₂|`. With `δ = S − S₁`, `|δ| ≤ e` over the turn,
    /// `F − F₂ = δ·(2P₁ + δ − 4R²)`, `P₁ = S₁ + R² − r²`, so the rest is
    /// at most `e·(2·sup|P₁| + e + 4R²)`. On a circle `e` is the frame's
    /// rounding; on an ellipse it is `S`'s second harmonic.
    #[must_use]
    pub fn degree_two(&self) -> TorusDegreeTwo<T> {
        let (first, _, e) = self.s.split_second();
        let p1 = first.plus(self.k);
        let two = T::from_f64(2.0);
        let rest = e * (two * p1.sup() + e + self.four_rr.magnitude());
        TorusDegreeTwo {
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            f: self.of(&first),
            rest: rest + rounding_charge(rest),
        }
    }
}

/// **The torus's `F` read at degree two** ([`ConicTorusForm::degree_two`]):
/// the part `F₂` of degree two in the harmonics, which the half-angle
/// ladder reads, and a bound on the exact rest `|F − F₂|` over the turn.
#[derive(Debug, Clone, Copy)]
pub struct TorusDegreeTwo<T: Real> {
    /// `F₂` along the conic (m⁴).
    pub f: geom::ConicPoly<T>,
    /// The bound on `|F − F₂|` over the turn.
    pub rest: T,
}

impl<T: Real> TorusDegreeTwo<T> {
    /// **A bound on the computed `F₂`'s distance from the exact `F`** at
    /// any angle: `F₂`'s own noise ([`geom::ConicPoly::noise`]) and the
    /// rest. The ladder's noise meter reads it.
    #[must_use]
    pub fn noise(&self) -> T {
        self.f.noise() + self.rest
    }

    /// **A bound on the exact `|F⁗|` at every angle**: `F₂`'s
    /// ([`geom::ConicPoly::fourth_bound`]) and the rest's at `4⁴`
    /// (Bernstein's inequality at degree four, the rest's degree).
    #[must_use]
    pub fn fourth(&self) -> T {
        self.f.fourth_bound() + T::from_f64(256.0) * self.rest
    }
}

/// [`ConicTorusForm`] of `conic` against the torus
/// `(t_center, t_axis, major_radius, minor_radius)`, `t_axis` unit,
/// unchecked. Total arithmetic, on any torus: the floor on `|F|` per
/// metre, which holds only on a ring, is [`ring_floor`]'s, read off the
/// convention's witness.
#[must_use]
pub fn conic_torus_form<T: Real>(
    conic: &dyn Conic<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
) -> ConicTorusForm<T> {
    let geom::Line {
        origin: t_center,
        dir: t_axis,
    } = torus;
    let two = T::from_f64(2.0);
    let position = conic.position();
    let s = position.squared_distance(t_center, None);
    let h = position.height(t_center, t_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (big, small) = (Rounded::exact(major_radius), Rounded::exact(minor_radius));
    let rr = big.square();
    let form = ConicTorusForm {
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        f: s,
        f_per_metre_hi: T::zero(),
        f_per_metre_surface: T::zero(),
        s,
        h,
        k: rr - small.square(),
        four_rr: rr * Rounded::exact(T::from_f64(4.0)),
    };
    let pad = T::from_f64(CEILING_PAD);
    let reach = (s.range_over_turn().1.max(T::zero()).sqrt() + major_radius) * pad;
    let tube = two * (major_radius + minor_radius);
    ConicTorusForm {
        f: form.of(&s),
        f_per_metre_hi: two * minor_radius * reach.powi(2),
        f_per_metre_surface: two
            * minor_radius
            * (tube.powi(2) + T::from_f64(3.0) * minor_radius.powi(2))
            * pad,
        ..form
    }
}
/// **The floor on `|F| / |res|` along any carrier, on a ring**:
/// `2r(R² − r²)`, `Q`'s least value on a ring torus
/// ([`ConicTorusForm`]), formed as `2r(R − r)(R + r)` and padded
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

/// The torus's implicit `F` ([`ConicTorusForm`]) at the [`Conic`]
/// point of parameter `theta`, in its factored form
/// `((ρ − R)² + h² − r²)·((ρ + R)² + h² − r²)` — `2r·res` times `Q` —
/// whose first factor rounds relative to the residual near the tube,
/// where the expanded `F` ([`torus_implicit`]) cancels terms of `Q`'s
/// size —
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

/// The torus's implicit `F` ([`ConicTorusForm`]) and its first
/// three derivatives in `θ` at the [`Conic`] point of parameter `theta`,
/// each carried with a first-order running bound on its rounding
/// ([`Rounded`]), read at the point rather than from `F`'s coefficients.
///
/// `q = C(θ) − c` is read coordinate by coordinate, each a polynomial of
/// degree one along the conic ([`geom::Position::height`] along a world
/// axis: the stored point's offset from `c` plus the placement's
/// `U·κ + V·σ`), and `h = q·â` likewise, each with its jet and the bound
/// that holds at the point ([`geom::ConicPoly::jet_at`]). Then `S = |q|²`
/// and `F = (S + R² − r²)² − 4R²(S − h²)` ([`torus_implicit`]) are
/// formed in jets, each product by Leibniz ([`geom::jet_product`]).
///
/// Every term is read at the point, so it is no larger than `F`'s own
/// scale there (`|q|` near the tube is at most `R + 2r`, and `q`'s
/// derivatives enter at the carrier's speed, one power per derivative):
/// `F`'s coefficients sum terms as large as `F`'s amplitude round the
/// whole carrier, `~ρ⁴` for a circle of radius `ρ` far larger than the
/// torus, which cancel to the small values `F` takes near the tube.
/// `theta`, the stored numbers and the radii are taken as exact.
#[must_use]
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
    let position = conic.position();
    let jet = |n: Vec3<T>| Jet(position.height(t_center, n).jet_at(theta));
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let zero = Jet([Rounded::exact(T::zero()); 4]);
    let s = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
        .map(jet)
        .iter()
        .fold(zero, |acc, q| {
            Jet(core::array::from_fn(|i| acc.0[i] + q.square().0[i]))
        });
    let h = jet(t_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let big = Rounded::exact(major_radius);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let k = big.square() - Rounded::exact(minor_radius).square();
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let four_rr = Rounded::exact(T::from_f64(4.0)) * big.square();
    torus_implicit(&s, &h, k, four_rr).0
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
/// range — the one home of this algebra, read by `curve_face`'s
/// circle × sphere door.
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
    reason = "a decision on the circle's stored centre, owed a reading through the position (work/conic/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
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
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        e_u: e_u.value,
        e_v: e_v.value,
        lo,
        hi,
        phase_error: geom_core::running::summed_bound([e_u, e_v]),
        frame_error: (e_sq[0] + e_sq[1] + e_sq[2] + radius.powi(2)) * defect / (two * s_radius),
    }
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
    /// [`Conic::point_at`] exactly, on every ellipse here, one whose seam
    /// is re-chosen off its own (`Frame::new` squares it) and two circles, round the turn — so the walk that bisects on the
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

    /// **The torus implicit along a conic is the degree-4 polynomial
    /// formed by the polynomial's products.** Against tori in several
    /// poses, for every ellipse here, a circle, and an ellipse whose seam
    /// is re-chosen off its own (`Frame::new` squares it),
    /// [`conic_torus_form`]'s value agrees with
    /// `F = (|q|² + R² − r²)² − 4R²(|q|² − (q·â)²)` evaluated at the
    /// carrier's own points to within the value's own bound and the direct
    /// reading's rounding at the form's terms; on the circle its part past
    /// degree two is rounding too ([`ConicTorusForm::degree_two`]). And
    /// `F = 2r·res·Q` places `|F| / |res|` between the two floors it
    /// reports, away from the surface's own zero set.
    #[test]
    fn the_torus_form_is_the_implicit_along_the_carrier() {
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
                let h = conic_torus_form(
                    conic,
                    geom::Line {
                        origin: c,
                        dir: geom::stated_direction(ax),
                    },
                    big,
                    small,
                );
                let direct_rounding = rounding_charge(h.f.terms());
                for j in 0..64 {
                    let t = TAU * f64::from(j) / 64.0;
                    let q = conic.point_at(t) - c;
                    let (s, hh) = (q.norm_squared(), q.dot(ax));
                    let direct =
                        (s + big * big - small * small).powi(2) - 4.0 * big * big * (s - hh * hh);
                    let got = h.f.value_at(t);
                    let poly = got.value;
                    assert!(
                        (poly - direct).abs() <= got.error + direct_rounding,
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
                    let rest = h.degree_two().rest;
                    assert!(
                        rest <= direct_rounding,
                        "the circle's part past degree two: {rest:e} over {direct_rounding:e}"
                    );
                }
            }
        }
    }

    /// **The jet is the form's derivatives, read at the point.** For
    /// every conic and torus of
    /// [`the_torus_form_is_the_implicit_along_the_carrier`], the re-seamed
    /// ellipse included, [`conic_torus_jet`]'s `F⁽ʲ⁾` agrees with the form's
    /// own ([`geom::ConicPoly::jet_at`]) to within the two bounds. And on
    /// a circle of radius 1000 grazing the tube, where the form's noise is
    /// some `10⁻³` m⁴, the jet's bounds stay within `10⁻⁹` of its scale
    /// there.
    #[test]
    fn the_jet_is_the_forms_derivatives_at_the_point() {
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
                let h = conic_torus_form(
                    conic,
                    geom::Line {
                        origin: c,
                        dir: geom::stated_direction(ax),
                    },
                    big,
                    small,
                );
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
                    let form = h.f.jet_at(t);
                    for (j, (got, want)) in jet.iter().zip(form).enumerate() {
                        assert!(
                            (got.value - want.value).abs() <= got.error + want.error,
                            "conic {k}, F^({j}) at {t}: the jet reads {} ± {}, the form {} ± {}",
                            got.value,
                            got.error,
                            want.value,
                            want.error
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
        let noise = conic_torus_form(
            &graze,
            geom::Line {
                origin: c,
                dir: geom::stated_direction(ax),
            },
            big,
            small,
        )
        .f
        .noise();
        assert!(noise > 1e-4, "the form's noise at ρ = {rho}: {noise}");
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

    /// The exact `F` and `F′` of the torus `(c, ŵ, R, r)` along the conic
    /// its stored numbers state, `S + U·κ(t) + V·σ(t)` with `U = a·û`,
    /// `V = b·v̂` read off the stored frame and `(κ, σ)` the placement's
    /// offsets from `phase`, at the scalar `t` read as exact
    /// ([`crate::exact_dyadic`]).
    fn exact_torus_jet(
        conic: &dyn Conic<f64>,
        stored: Point3<f64>,
        phase: (f64, f64),
        (c, w, big, small): (Point3<f64>, Vec3<f64>, f64, f64),
        t: f64,
    ) -> [crate::exact_dyadic::Dy; 2] {
        use crate::exact_dyadic::{Dy, sin_cos};
        let d3 = |v: Vec3<f64>| [Dy::of(v.x), Dy::of(v.y), Dy::of(v.z)];
        let dot =
            |x: &[Dy; 3], y: &[Dy; 3]| x[0].mul(&y[0]).add(&x[1].mul(&y[1])).add(&x[2].mul(&y[2]));
        let (a, b) = conic.semi_axes();
        let frame = conic.frame();
        let (u, v) = (d3(frame.u_ref() * 1.0), d3(frame.v_ref() * 1.0));
        let (sn, cs) = sin_cos(t);
        let (k, g) = (cs.sub(&Dy::of(phase.0)), sn.sub(&Dy::of(phase.1)));
        let (da, db) = (Dy::of(a), Dy::of(b));
        let base = d3(stored - c);
        let q: [Dy; 3] = core::array::from_fn(|i| {
            base[i]
                .add(&u[i].mul(&da).mul(&k))
                .add(&v[i].mul(&db).mul(&g))
        });
        let dq: [Dy; 3] =
            core::array::from_fn(|i| v[i].mul(&db).mul(&cs).sub(&u[i].mul(&da).mul(&sn)));
        let ax = d3(w);
        let (s0, h0) = (dot(&q, &q), dot(&q, &ax));
        let (s1, h1) = (dot(&q, &dq).mul(&Dy::of(2.0)), dot(&dq, &ax));
        let rr = Dy::of(big).mul(&Dy::of(big));
        let p = s0.add(&rr).sub(&Dy::of(small).mul(&Dy::of(small)));
        let four_rr = Dy::of(4.0).mul(&rr);
        [
            p.mul(&p).sub(&four_rr.mul(&s0.sub(&h0.mul(&h0)))),
            Dy::of(2.0)
                .mul(&p)
                .mul(&s1)
                .sub(&four_rr.mul(&s1.sub(&Dy::of(2.0).mul(&h0).mul(&h1)))),
        ]
    }

    /// `|x − y|` of two exact dyadics, as an `f64` rounded up.
    fn gap(x: &crate::exact_dyadic::Dy, y: &crate::exact_dyadic::Dy) -> f64 {
        x.sub(y).to_f64().abs() * (1.0 + 1e-12)
    }

    /// **The torus's degree-two part holds `F` within its rest, and the
    /// bounds read off it hold too**, on ellipses whose `S` has a second
    /// harmonic (so the rest is no rounding): at 64 parameters, centre-
    /// and arc-held, `F₂`'s value is within [`TorusDegreeTwo::noise`] of
    /// the exact `F`, and less its own bound within
    /// [`TorusDegreeTwo::rest`]; the deviation is past `F₂`'s own bound
    /// and past the rest's second-harmonic factor `e` alone, so a rest of
    /// zero or one without `2·sup|P₁| + 4R²` is red here. And
    /// [`TorusDegreeTwo::fourth`] is at least the greatest `|F⁗|` read off
    /// the jet's `F‴` by central differences, which `F₂`'s own bound
    /// is not: a fourth without the rest's `4⁴` is red. On a circle,
    /// where the rest is rounding, the bound is within twice the greatest
    /// `|F⁗|` read (measured 1.006 of it): a fourth halved is red.
    #[test]
    fn the_torus_degree_two_part_holds_f_within_its_rest() {
        let torus = (
            Point3::new(0.2, -0.1, 0.05),
            Vec3::new(0.1, 0.2, 1.0).normalize(),
            1.0,
            0.2,
        );
        let line = geom::Line {
            origin: torus.0,
            dir: geom::stated_direction(torus.1),
        };
        let (n, u) = (
            Vec3::new(0.3, -0.2, 1.0).normalize(),
            Vec3::new(1.0, 0.0, -0.3).normalize(),
        );
        let at = Point3::new(0.4, 0.3, 0.1);
        let size = geom_core::Size::fixture;
        let centre_held = geom::Ellipse::new(geom::Frame::new(at, n, u), size(3.0), size(1.5));
        let arc_held = geom::Ellipse::anchored(at, n, u, size(3.0), size(1.5));
        for (what, e, phase) in [
            ("centre", centre_held, (0.0, 0.0)),
            ("arc", arc_held, (1.0, 0.0)),
        ] {
            let form = conic_torus_form(&e, line, torus.2, torus.3);
            let two = form.degree_two();
            let e2 = form.s.split_second().2;
            let (mut worst, mut past_own, mut fourth_seen) = (0.0_f64, 0.0_f64, 0.0_f64);
            for i in 0..64 {
                let t = TAU * f64::from(i) / 64.0;
                let [exact, _] = exact_torus_jet(&e, at, phase, torus, t);
                let got = two.f.value_at(t);
                let off = gap(&crate::exact_dyadic::Dy::of(got.value), &exact);
                assert!(
                    off <= two.noise(),
                    "{what} at {t}: F₂ off by {off:e}, its noise {:e}",
                    two.noise()
                );
                assert!(
                    off - got.error <= two.rest,
                    "{what} at {t}: F₂ off by {off:e} less its bound {:e}, the rest {:e}",
                    got.error,
                    two.rest
                );
                worst = worst.max(off);
                past_own = past_own.max(off - got.error);
                let step = 1e-4;
                let jet = |x| conic_torus_jet(&e, line, torus.2, torus.3, x);
                fourth_seen = fourth_seen
                    .max(((jet(t + step)[3].value - jet(t - step)[3].value) / (2.0 * step)).abs());
            }
            assert!(
                past_own > e2 && past_own > two.f.noise(),
                "{what}: the rest's pose reads {past_own:e}, under e {e2:e} or F₂'s noise {:e}",
                two.f.noise()
            );
            assert!(
                two.fourth() >= fourth_seen * (1.0 + 1e-3) && fourth_seen > two.f.fourth_bound(),
                "{what}: |F⁗| read {fourth_seen:e}, the bound {:e}, F₂'s alone {:e}",
                two.fourth(),
                two.f.fourth_bound()
            );
        }
        // On a circle the rest is rounding, and the bound is `F₂`'s
        // harmonics' `Σ k⁴Aₖ`: within twice the greatest `|F⁗|` read.
        let circle = geom::Circle::new(geom::Frame::new(at, n, u), size(1.5));
        let two = conic_torus_form(&circle, line, torus.2, torus.3).degree_two();
        let seen = (0..256)
            .map(|i| {
                let t = TAU * f64::from(i) / 256.0;
                let jet = |x| conic_torus_jet(&circle, line, torus.2, torus.3, x);
                ((jet(t + 1e-4)[3].value - jet(t - 1e-4)[3].value) / 2e-4).abs()
            })
            .fold(0.0, f64::max);
        println!(
            "CIRCLE fourth {:e} seen {seen:e} ratio {}",
            two.fourth(),
            two.fourth() / seen
        );
        assert!(
            two.fourth() >= seen * (1.0 + 1e-3) && two.fourth() <= 2.0 * seen,
            "the circle: |F⁗| read {seen:e}, the bound {:e}",
            two.fourth()
        );
    }

    /// **The torus jet holds the exact `F` and `F′` within its bounds
    /// where `S`'s rounding is what it carries**: circles of radius `1e3`
    /// held at their centres, grazing a torus of `R = 1`, `r = 0.25` on
    /// its tube at a tilt, so each coordinate of `q` cancels `1e3`-sized
    /// terms, rounded, to the tube's size. At parameters about the graze
    /// the exact `F` and `F′` of the stored numbers
    /// ([`exact_torus_jet`]) are within the jet's bounds, and the most a
    /// reading spends is past what the bounds carry without `S`'s own
    /// share: a jet whose `S` or `S′` is charged nothing is red.
    #[test]
    fn the_torus_jet_holds_the_exact_value_and_slope_where_s_rounds() {
        let (big, small, rho) = (1.0, 0.25, 1e3);
        let axis = Vec3::new(0.1, -0.2, 1.0).normalize();
        let torus = (Point3::new(0.3, -0.7, 0.2), axis, big, small);
        let line = geom::Line {
            origin: torus.0,
            dir: geom::stated_direction(torus.1),
        };
        let radial = Vec3::new(0.8, 0.5, 0.0);
        let radial = (radial - axis * radial.dot(axis)).normalize();
        let mut spent = [0.0_f64; 2];
        for (phi, tilt) in [(0.3_f64, 0.1), (-0.7, 0.4), (1.1, -0.2)] {
            let normal = (radial * phi.cos() + axis * phi.sin()).normalize();
            let on = torus.0 + radial * big + normal * small;
            let tangent = axis.cross(radial).normalize();
            let carrier =
                crate::curve_face::conic_oracle::graze(on, normal, tangent, (rho, 0.0, tilt));
            let geom::Curve3::Circle(circle) = carrier else {
                unreachable!("a circle")
            };
            let centre = circle.frame().origin();
            for j in -8_i32..=8 {
                let t = f64::from(j) * 1e-4;
                let jet = conic_torus_jet(&circle, line, big, small, t);
                let exact = exact_torus_jet(&circle, centre, (0.0, 0.0), torus, t);
                for (k, (got, want)) in jet.iter().zip(&exact).enumerate() {
                    let off = gap(&crate::exact_dyadic::Dy::of(got.value), want);
                    assert!(
                        off <= got.error,
                        "F^({k}) at {t}: off by {off:e}, its bound {:e}",
                        got.error
                    );
                    spent[k] = spent[k].max(off / got.error);
                }
            }
        }
        assert!(
            spent.iter().all(|&x| x > 1e-3),
            "the readings spend {spent:?} of their bounds: the pose does not exercise S's rounding"
        );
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
    /// polynomial along it: at every sampled parameter its value agrees
    /// with the residual of the point to rounding.
    #[test]
    fn the_form_is_the_residual_along_an_ellipse() {
        for (i, conic) in ellipses().iter().enumerate() {
            for s in &surfaces()[..2] {
                let h = match *s {
                    Surface::Sphere { frame, radius, .. } => {
                        let center = frame.origin();
                        conic_sphere_form(conic, center, radius.get())
                    }
                    Surface::Cylinder { frame, radius, .. } => {
                        let (origin, axis) = (frame.origin(), frame.axis());
                        conic_cylinder_form(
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
                    let poly = h.f.value_at(t).value;
                    let direct = implicit_residual(s, conic.point_at(t));
                    assert!(
                        (poly - direct).abs() < 1e-14,
                        "ellipse {i} against {s:?} at θ = {t}: {poly} vs {direct}"
                    );
                }
            }
        }
    }
}
