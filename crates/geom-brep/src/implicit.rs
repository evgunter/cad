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
//! | spheroid (radii `a`, `c`) | `max(F, ρ − a, \|h\| − c)`, `F = G/\|g\|` | `g/\|g\| − G·(M g)/\|g\|³`, `F`'s |
//! | elliptic cylinder (semi-axes `a`, `b`) | `max(F, \|x\| − a, \|y\| − b)`, `F = G/\|g\|` | `F`'s, as the spheroid's |
//!
//! A stretched quadric's natural form is a pure number:
//! `G = (ρ²/a² + h²/c² − 1)/2` on a spheroid, and
//! `G = (x²/a² + y²/b² − 1)/2` on an elliptic cylinder, `x` and `y` the
//! components along its frame. Its gradient `g` is no unit vector on the
//! surface, so `F` is `G` over `|g|`, in meters and first-order-exact like
//! the others; `M` is `G`'s Hessian, diagonal in the frame. Its level sets
//! are **not** its parallel offsets, as every other kind's are, so off the
//! surface the gradient names no foot
//! ([`implicit_outward_normal`]).
//!
//! `F` alone reads a point far off a very flat or very thin one as on it: past the rim of a disc by `x`, and off its plane by an `h` longer
//! than the rim's radius of curvature `c²/a`, it is `h/2 + x·c²/(a·h)`,
//! about `h/2` however great `x` is. So the
//! residual is the greatest of `F` and the point's excess over the
//! cylinder and the slab that hold the surface. Each of the three is at
//! most the signed distance, so the greatest is too, and near the surface
//! it is `F` to first order.
//!
//! **What a spheroid's residual says of its distance `δ`**, at every pair
//! of radii:
//!
//! - outside, `δ/3 ≤ residual ≤ δ`. `F ≤ δ` is `G`'s convexity:
//!   `0 = G(foot) ≥ G(p) + g·(foot − p) ≥ G(p) − |g|·δ`. For the lower
//!   bound write `x`, `y` for `ρ`, `|h|` with their radii `A`, `B`, the
//!   greater of `x/A²` and `y/B²` being `x/A²`, so `|g| ≤ √2·x/A²`. Where
//!   `y ≤ B`, the surface at `y` stands at `x₀ < x`, and
//!   `F ≥ (x² − x₀²)/(2√2·x) ≥ (x − x₀)/(2√2) ≥ δ/(2√2)`. Where `y > B`,
//!   `F ≥ x/(2√2)`, and the pole `(0, B)` is `√(x² + (y − B)²)` away, at
//!   most `3·max(F, y − B)`.
//! - inside, `|residual| ≥ δ`: the ball of radius `δ` about `p` lies
//!   inside, so `0 ≥ G(p + δ·g/|g|) ≥ G(p) + |g|·δ`, and the cylinder and
//!   the slab hold that ball too. It passes `δ` by a factor `1 + κδ` to
//!   first order, `κ = max(a, c)/min(a, c)²` the greatest curvature, and
//!   by more where `κδ` is not small.
//! - at the centre `g` is zero and `F` is `−∞` at a point scalar, so the
//!   residual there is `−min(a, c)`, the distance; over an enclosure that
//!   holds the centre it is poison.
//!
//! - over a box, `F` is unbounded wherever the box lets `|g|` reach zero.
//!   `w` is read off the box with its height still in it, so on a needle
//!   that is so well up the axis from the centre too; the enclosure is
//!   sound there and certifies nothing.
//! - at a dual scalar the tangent is that of the term that is greatest,
//!   the first of two that tie to rounding, so near a tie it may be a
//!   term's that the value does not follow. On the axis inside a prolate
//!   spheroid the greatest is `ρ − a`, which has no tangent there, as a
//!   cone's `ρ` has none on its axis.
//!
//! **An elliptic cylinder's** says the same of its distance: the argument
//! is the meridian's, read in the section with `x`, `y`, `a` and `b`, the
//! axis the centre.
//!
//! So a point that the band reads as on such a surface is within three times
//! the band of it, and a point that it reads as off is on the side it
//! says. A reader that takes the size as a clearance is safe outside, and
//! has no distance inside.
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
use geom_core::canonical_form::{self, FormTerm, Unweighted};
use geom_core::{Band, Decide, Margin, Mat3, Point3, Real, Rounded, Vec3};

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
    cone: &geom::Cone<T>,
    nappe: Option<crate::Nappe>,
    p: Point3<T>,
) -> T {
    // `s·k` is the cone's signed radius at the point's height, which no
    // apex is formed for.
    let radius_at = |h| cone.radius_at(h);
    elevation(cone.axis_line(), radius_at, cone.slope(), nappe, p)
}

/// **A cone's apex not shown within the rounding reach of the place it is read
/// beside** ([`apex_within_reach`]): a limit of the kernel at this tolerance,
/// which each reader refuses as an error of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ApexPastReach {
    /// The reach, metres.
    pub(crate) reach: f64,
}

/// **Whether a reading beside `place` may use a cone's apex**: it stands within
/// the run's rounding reach of it ([`geom_core::tolerance::rounding_reach`]),
/// inside which a length read across the two rounds within the run's headroom.
/// The apex of a wall nearly parallel to its axis stands far off however small
/// the piece, so a cone's stored extent does not ask it
/// ([`crate::session_box::stored_past_reach`]), and each reading that uses it
/// asks here. The reach is the diagonal of the box that a stored extent is asked
/// against, whose half-extent is one coordinate's: this is a length between two
/// points.
///
/// The question is off the record where the apex is shown within the reach, and
/// on it where a refusal rests on it.
///
/// # Errors
///
/// [`ApexPastReach`] where the apex is not shown within the reach, past it and
/// undecided alike.
pub(crate) fn apex_within_reach<T: Decide>(
    cone: &geom::Cone<T>,
    place: Point3<T>,
    band: Band,
) -> Result<(), ApexPastReach> {
    let reach = band.rounding_reach();
    let within = geom_core::k_stats::one_sided(
        crate::SessionBoxRead::ApexReach,
        Margin::of(reach.at::<T>() - (cone.apex() - place).norm()),
        band,
        "a proof: an apex shown within the reach at a box is within it at every member, and \
         nothing but a refusal is read where it is not shown",
    );
    if within.prunes(geom_core::SizedPass::Positive).is_some() {
        return Ok(());
    }
    let _ = within.rests();
    Err(ApexPastReach { reach: reach.get() })
}

/// The elevation over the cone of `slope` about `axis` whose signed radius
/// at the height `h` from the line's origin is `radius_at(h)`.
fn elevation<T: Real>(
    axis: geom::Line<T>,
    radius_at: impl Fn(T) -> T,
    slope: geom::ConeSlope<T>,
    nappe: Option<crate::Nappe>,
    p: Point3<T>,
) -> T {
    let (h, w) = axial_radial(p, axis.origin, axis.dir.get());
    let rho = radius_at(h);
    let toward = match nappe {
        None => rho.abs(),
        Some(nappe) => nappe.turn(rho),
    };
    (w.norm() - toward) * slope.cos()
}

/// [`cone_elevation`] for a reader that holds a cone as the line of its
/// axis **from its apex** and its slope.
pub fn elevation_from_apex<T: Real>(
    axis: geom::Line<T>,
    slope: geom::ConeSlope<T>,
    nappe: Option<crate::Nappe>,
    p: Point3<T>,
) -> T {
    elevation(axis, |h| h * slope.get(), slope, nappe, p)
}

/// [`cone_elevation`] off the nearer nappe for a reader that holds a cone as
/// the line of its axis **from a point where its signed radius is `rho`**, and
/// its slope.
pub(crate) fn elevation_from_circle<T: Real>(
    axis: geom::Line<T>,
    rho: T,
    slope: geom::ConeSlope<T>,
    p: Point3<T>,
) -> T {
    elevation(axis, |h| rho + h * slope.get(), slope, None, p)
}

/// **The gradient of [`cone_elevation`] at a point, unit off the axis**:
/// `ŵ cos α − â s′ sin α`, with `ŵ` the point's direction off the axis and
/// `s′` the sign `s` takes the height at:
///
/// - `None` — the nearer nappe's, by the sign of the cone's signed radius
///   at the point's height; the opening one's where that reads zero.
///   This is [`implicit_gradient`]'s cone arm. A point within the band of
///   the apex plane may stand on either side of it, and the two nappes'
///   gradients there are `2α` apart.
/// - `Some(nappe)` — that nappe's, wherever the point stands: the normal
///   of a face known to lie on it.
///
/// Poison on the axis (`0/0`), including the apex, where no tangent plane
/// exists.
pub fn cone_gradient<T: Real>(
    cone: &geom::Cone<T>,
    nappe: Option<crate::Nappe>,
    p: Point3<T>,
) -> Vec3<T> {
    let (s_a, c_a) = cone.slope().sin_cos();
    let (h, w) = axial_radial(p, cone.held_point(), cone.axis());
    let rise = match nappe {
        // copysign-mint: asked — the nearer nappe's gradient, the sign of the cone's signed radius at the axial offset h
        None => s_a.copysign(cone.radius_at(h)),
        Some(nappe) => nappe.turn(s_a),
    };
    w.normalize() * c_a - cone.axis() * rise
}

/// The cone residual itself, from a point's distance `rho` from the axis
/// and its height `s` toward the nappe asked about: `(rho − s·k)·cos α`
/// for the slope `k`, [`cone_elevation`]'s arithmetic, for a caller that
/// holds `rho` and `s` already (a coaxial circle's radius and height, or a
/// unit direction's two components). The difference is taken before the
/// cosine, so beside the cone the cosine's rounding is of the residual and
/// not of `rho`.
pub fn cone_offset<T: Real>(rho: T, s: T, slope: geom::ConeSlope<T>) -> T {
    (rho - s * slope.get()) * slope.cos()
}

/// **A cone's `(sin α, cos α)` at the scalar its slope is crossed
/// into**: the stored slope crossed by `cross` first, and the pair taken
/// at the crossed scalar ([`Real::slope_sin_cos`]). At an enclosure
/// scalar they then enclose the stored slope's, where crossing the
/// lane's own pair would read its rounded values as exact points. The
/// one spelling for every reader that carries a cone into certification
/// arithmetic.
pub fn cone_sin_cos<U: Real, S: Real>(
    slope: geom::ConeSlope<U>,
    cross: impl FnOnce(U) -> S,
) -> (S, S) {
    cross(slope.get()).slope_sin_cos()
}

/// A stretched quadric's dimensionless form at a point (the module docs).
struct StretchedForm<T: Real> {
    /// `G`.
    g: T,
    /// `∇G`.
    grad: Vec3<T>,
    /// The frame `M` is diagonal in, and its entries there.
    metric: [(Vec3<T>, T); 3],
}

impl<T: Real> StretchedForm<T> {
    /// A spheroid's: `G = (ρ²/a² + h²/c² − 1)/2`, `∇G = w/a² + axis·h/c²`.
    fn spheroid(frame: geom::Frame<T>, radii: geom::SpheroidRadii<T>, p: Point3<T>) -> Self {
        let axis = frame.axis();
        let (h, w) = axial_radial(p, frame.origin(), axis);
        let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
        // Each length over its own radius before it is squared, so the
        // form keeps its range at any scale.
        let (off, up) = (w / a, h / c);
        Self {
            g: (off.norm_squared() + up.powi(2) - T::one()) / T::from_f64(2.0),
            grad: off / a + axis * (up / c),
            metric: [
                (frame.u_ref(), T::one() / a.powi(2)),
                (frame.v_ref(), T::one() / a.powi(2)),
                (axis, T::one() / c.powi(2)),
            ],
        }
    }

    /// An elliptic cylinder's: `G = (x²/a² + y²/b² − 1)/2`.
    fn elliptic(frame: geom::Frame<T>, section: geom::SectionAxes<T>, p: Point3<T>) -> Self {
        let (a, b) = (section.semi_u(), section.semi_v());
        let (along_u, along_v) = (frame.u_ref(), frame.v_ref());
        let (x, y) = section.unit_of(&frame, p - frame.origin());
        Self {
            g: (x.powi(2) + y.powi(2) - T::one()) / T::from_f64(2.0),
            grad: along_u * (x / a) + along_v * (y / b),
            metric: [
                (along_u, T::one() / a.powi(2)),
                (along_v, T::one() / b.powi(2)),
                (frame.axis(), T::zero()),
            ],
        }
    }

    /// `M v`, `M` the Hessian of `G`.
    fn under_metric(&self, v: Vec3<T>) -> Vec3<T> {
        self.metric
            .iter()
            .fold(Vec3::zero(), |sum, &(e, m)| sum + e * (v.dot(e) * m))
    }

    /// `vᵀMv`.
    fn bent(&self, v: Vec3<T>) -> T {
        (self.metric.iter()).fold(T::zero(), |sum, &(e, m)| sum + v.dot(e).powi(2) * m)
    }

    /// How far the quadric climbs to here from `root`, `v` away, at the
    /// slope it has there and in its residual's metres:
    /// `(G − vᵀMv/2)/|∇G(root)|`, for `G(root)` zero.
    fn climb_from(&self, root: &Self, v: Vec3<T>) -> T {
        (self.g - self.bent(v) / T::from_f64(2.0)) / root.grad.norm()
    }

    /// `G/|g|`.
    fn residual(&self) -> T {
        self.g / self.grad.norm()
    }

    /// `∇(G/|g|) = g/|g| − G·(M g)/|g|³`.
    fn gradient(&self) -> Vec3<T> {
        let (n, len) = self.grad.direction_and_length();
        n - self.under_metric(n) * (self.g / len.powi(2))
    }

    /// `dᵀ∇²(G/|g|)d`, with `n = g/|g|`:
    /// `(dMd − 2(n·d)(nMd))/|g| + G·(3(nMd)² − |Md|²)/|g|³`.
    fn hessian_form(&self, d: Vec3<T>) -> T {
        let (n, len) = self.grad.direction_and_length();
        let bent = self.bent(d);
        let turned = self.under_metric(d);
        let along = n.dot(turned);
        (bent - T::from_f64(2.0) * n.dot(d) * along) / len
            + self.g * (T::from_f64(3.0) * along.powi(2) - turned.norm_squared()) / len.powi(3)
    }
}

/// **A floor on `p`'s distance from an elliptic cylinder's wall**, the
/// distance itself to first order beside the wall.
///
/// The nearest wall point `p + δ` has `G(p) + g·δ + δᵀMδ/2 = 0`, and `M`
/// is at most `1/m²`, `m` the shorter semi-axis; so `|G| ≤ |g|·|δ| +
/// |δ|²/(2m²)`, and `|δ|` is at least that quadratic's root,
/// `2|G|/(|g| + √(|g|² + 2|G|/m²))`. On the axis, where `g` is zero, it
/// is `m`, the distance itself.
pub(crate) fn elliptic_distance_floor<T: Real>(
    frame: geom::Frame<T>,
    section: geom::SectionAxes<T>,
    p: Point3<T>,
) -> T {
    let form = StretchedForm::elliptic(frame, section, p);
    elliptic_reach(
        T::from_f64(2.0) * form.g.abs(),
        form.grad.norm_squared(),
        section.least(),
    )
}

/// [`elliptic_distance_floor`]'s bound off `2|G|`, `|g|²` and the shorter
/// semi-axis: it rises with the first and falls with the second, so a lower
/// bound on the one and an upper bound on the other bound it from below.
pub(crate) fn elliptic_reach<T: Real>(twice: T, slope2: T, least: T) -> T {
    twice / (slope2.sqrt() + (slope2 + twice / least.powi(2)).sqrt())
}

/// **How far `p` stands off an elliptic cylinder's wall at least**
/// ([`elliptic_distance_floor`]), negative inside it.
pub fn elliptic_stand_off<T: Real>(
    frame: geom::Frame<T>,
    section: geom::SectionAxes<T>,
    p: Point3<T>,
) -> T {
    let floor = elliptic_distance_floor(frame, section, p);
    let form = StretchedForm::elliptic(frame, section, p).g;
    form.select_le_zero(T::zero() - floor, floor)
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
        Surface::Cone(cone) => cone_elevation(&cone, None, p),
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
        Surface::Spheroid { frame, radii } => {
            let form = StretchedForm::spheroid(frame, radii, p);
            let (h, w) = axial_radial(p, frame.origin(), frame.axis());
            form.residual()
                .max(w.norm() - radii.equatorial_radius())
                .max(h.abs() - radii.polar_radius())
        }
        Surface::EllipticCylinder { frame, section } => {
            let form = StretchedForm::elliptic(frame, section, p);
            let w = p - frame.origin();
            let (x, y) = (w.dot(frame.u_ref()), w.dot(frame.v_ref()));
            let flat = (x.abs() - section.semi_u()).max(y.abs() - section.semi_v());
            let steep = form.grad.norm();
            if (T::one() / steep).is_bounded() {
                form.residual().max(flat)
            } else {
                // The gradient is zero on the axis, where `flat` is the
                // greater. Inside the wall both are negative, and the
                // greater is `G` over the greater of `|∇G|` and `G/flat`,
                // which no enclosure about the axis holds zero in.
                form.g / steep.max(form.g / flat)
            }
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
/// (cone apex / cone axis, torus axis) and for [`Surface::Nurbs`]. A
/// spheroid's is `F`'s (module docs), the residual's on the surface.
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
        Surface::Cone(cone) => cone_gradient(&cone, None, p),
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = s.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let (h, w) = axial_radial(p, center, axis);
            let (w_hat, rho) = w.direction_and_length();
            (w_hat * (rho - major_radius) + axis * h) / minor_radius
        }
        Surface::Spheroid { frame, radii } => StretchedForm::spheroid(frame, radii, p).gradient(),
        Surface::EllipticCylinder { frame, section } => {
            StretchedForm::elliptic(frame, section, p).gradient()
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

/// **What the residual's linear part at `root` leaves out on the way to
/// `p`**: `f(p) − f(root) − ∇f(root)·(p − root)`, in meters, for `f` the
/// [`implicit_residual`] and `∇f` its [`implicit_gradient`]. For a `root`
/// on the surface, `f(p)` less this is how far the residual climbs from
/// `root` to `p` at the slope it has at `root`.
///
/// It is formed from what bends, and never as that difference, so it is
/// as small as the bend: `|v|²/2r` on a sphere and on a cylinder (there
/// `v` off the axis), `v = p − root`. A cone and a torus bend by the
/// point's distance from the axis, `ρ − w·ŵ₀` for `ŵ₀` the radial
/// direction at `root`; a cone also by its other nappe, where `p` is
/// past the apex plane. No slope is read, so an error in `root` enters as a
/// length and is not multiplied by the way from it. `ŵ₀` alone turns with
/// it, by the error over `root`'s distance from the axis, and that is
/// multiplied by how far `p` lies across `ŵ₀`.
///
/// A stretched quadric's residual (a spheroid's, an elliptic cylinder's) is
/// a greatest of three, and what it leaves out holds its curve and no more:
/// it is the residual less the way its own quadratic climbs
/// (`StretchedForm::climb_from`), which is formed at `p` and from the bend
/// and reads no slope either.
///
/// Poison where the gradient is (`root` on the axis of a cone, a torus or an
/// elliptic cylinder, or at a spheroid's centre), and on a spline, which has
/// no such form.
pub fn implicit_bend<T: Real>(s: &Surface<T>, root: Point3<T>, p: Point3<T>) -> T {
    let two = T::from_f64(2.0);
    match *s {
        Surface::Plane { .. } => T::zero(),
        Surface::Sphere { radius, .. } => (p - root).norm_squared() / (two * radius.get()),
        Surface::Cylinder { frame, radius, .. } => {
            let (_, v) = axial_radial(p, root, frame.axis());
            v.norm_squared() / (two * radius.get())
        }
        Surface::Cone(cone) => {
            let (origin, axis) = (cone.held_point(), cone.axis());
            let ((h0, w0), (h, w)) = (
                axial_radial(root, origin, axis),
                axial_radial(p, origin, axis),
            );
            let radius = cone.radius_at(h);
            // copysign-mint: asked — the root's nappe, as [`cone_gradient`] reads it there
            let nappe = T::one().copysign(cone.radius_at(h0));
            (w.norm() - w.dot(w0.normalize()) - (radius.abs() - radius * nappe))
                * cone.slope().cos()
        }
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major_radius, minor_radius) = s.revolved_radii();
            let (center, axis) = (frame.origin(), frame.axis());
            let ((h0, w0), (h, w)) = (
                axial_radial(root, center, axis),
                axial_radial(p, center, axis),
            );
            let (w_hat, rho0) = w0.direction_and_length();
            let rho = w.norm();
            (two * (rho0 - major_radius) * (rho - w.dot(w_hat))
                + (rho - rho0).powi(2)
                + (h - h0).powi(2))
                / (two * minor_radius)
        }
        Surface::EllipticCylinder { frame, section } => {
            let form = |x| StretchedForm::elliptic(frame, section, x);
            implicit_residual(s, p) - form(p).climb_from(&form(root), p - root)
        }
        Surface::Spheroid { frame, radii } => {
            let form = |x| StretchedForm::spheroid(frame, radii, x);
            implicit_residual(s, p) - form(p).climb_from(&form(root), p - root)
        }
        Surface::Nurbs(_) | Surface::Approx(_) => poison(),
    }
}

/// A face's OUTWARD normal at the foot of `p` on a curved carrier: the
/// implicit gradient at `p`, normalized, folded through the face's
/// `sense` bit — the one home of that fold for a reader handed a
/// carrier and the bit rather than a face.
///
/// The level sets of each implicit form here but a stretched quadric's
/// (a spheroid, an elliptic cylinder) are the
/// carrier's parallel offsets, so the gradient's direction at `p` is the
/// carrier's normal at the point of it nearest `p`, on the carrier or
/// off it, wherever that point is one point; this door reads no
/// residual, and a caller that needs `p` ON `s` certifies it. Where the
/// foot is not one point the answer is no normal of it: poison on a
/// cylinder's axis, a sphere's centre, a cone's axis and a torus's axis
/// or core circle, and on the plane through a cone's apex square to its
/// axis, where the two nappes are equally near, one nappe's normal by
/// the sign of zero. A caller reading a foot guards those loci itself.
///
/// **A stretched quadric answers on the carrier alone**: there the gradient is its
/// normal, and off it the normal of no foot, which this door does not
/// tell apart. A caller whose `p` stands off the carrier refuses the
/// two kinds before it asks.
///
/// INVARIANT, enforced by the caller and not here: `sense` is a
/// `Face::sense` the caller resolved, never a decided sign. A door that
/// certifies the point onto the chart first folds the RAW gradient it
/// has just certified unit-magnitude; this one normalizes, so the two
/// readings can differ in the last ulps on the same input and neither
/// substitutes for the other.
pub fn implicit_outward_normal<T: Real>(
    s: &Surface<T>,
    sense: crate::FaceSense,
    p: Point3<T>,
) -> OutwardNormal<T> {
    OutwardNormal::from_chart(implicit_gradient(s, p).normalize(), sense)
}

/// **The smallest radius of curvature of `s`**, for a reader that
/// charges a sagitta against the tightest bend — a lower bound on every
/// normal curvature radius, `f64::MAX` for a plane, poison for
/// [`Surface::Nurbs`].
///
/// Per kind: sphere/cylinder — the radius; elliptic cylinder — its
/// section's radius at the sharpest ([`geom::SectionAxes::sharpest`]),
/// global; cone — the radial distance
/// ρ of `p` (a conservative bound on the osculating radius ρ/cos α);
/// torus — `min(r, R − r)`, the smallest principal radius anywhere on
/// the ring. The tube radius `r` is one principal radius everywhere;
/// the other is `r·ρ/|ρ − R|`, which is at least `ρ` and reaches `R − r`
/// on the inner equator, so a fat ring (`R < 2r`) curves hardest ALONG
/// its inner equator. The bound is global rather than local to `p`, the
/// conservative direction: a sagitta is charged over an arm that leaves
/// `p`. A spindle or horn torus (`R ≤ r`) has a curvature singularity on
/// the axis and gets ZERO, so every charge read from it refuses. A
/// spheroid's is `min(a, c)²/max(a, c)`, global too.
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
        Surface::Cone(cone) => {
            let (sin, cos) = cone.slope().sin_cos();
            let nappe = (p - cone.apex()).norm() * (T::from_f64(2.0) * sin * cos);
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
/// radius | none; elliptic cylinder — the section's sharpest radius |
/// none; cone — the radial distance ρ of `p` | none, the
/// generator being straight; torus — the tube radius `r` | `R − r`;
/// spheroid — `min(a, c)²/max(a, c)`, its least principal radius
/// anywhere | none.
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
            Surface::Sphere { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_),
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
        // Convex, so neither principal curvature turns outward.
        (Surface::Spheroid { .. }, SurfaceSide::Outer) => T::from_f64(f64::MAX),
        // The hardest bend on it, at the equator of an oblate one and at
        // the poles of a prolate one.
        (Surface::Spheroid { radii, .. }, SurfaceSide::Inner) => radii.least_curvature_radius(),
        (Surface::EllipticCylinder { section, .. }, SurfaceSide::Inner) => section.sharpest(),
        // The rest bend toward their inside at their principal radius:
        // a sphere's or a cylinder's radius, a torus's tube, a cone's
        // parallel at `p`; a spline is poison.
        (
            Surface::Sphere { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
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
/// (cone axis, torus axis) and for [`Surface::Nurbs`]. A spheroid's
/// and an elliptic cylinder's are the Hessian of `G/|∇G|`, which the
/// residual is near the surface, where alone a normal curvature is read.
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
        Surface::EllipticCylinder { frame, section } => {
            StretchedForm::elliptic(frame, section, p).hessian_form(d)
        }
        // F = |w|·cos α − |h|·sin α: away from h = 0 the |h| term is
        // linear; ∇²(|w|) = (I − aaᵀ − ŵŵᵀ)/ρ. Poison on the axis
        // (ρ = 0), as the gradient already is.
        Surface::Cone(cone) => {
            let axis = cone.axis();
            let (_, c_a) = cone.slope().sin_cos();
            let (_, w) = axial_radial(p, cone.held_point(), axis);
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
        Surface::Spheroid { frame, radii } => {
            StretchedForm::spheroid(frame, radii, p).hessian_form(d)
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
    /// `2a²/m` on a spheroid of equatorial radius `a` and lesser radius `m`,
    /// the carrier's reach from the apex on a cone.
    pub per: T,
    /// A floor on `|F| / |res|` along the carrier, `res` the surface's
    /// [`implicit_residual`], a spheroid's the distance from it: `1` on a
    /// sphere or a wall, where `F` IS the residual, and
    /// [`conic_spheroid_form`] and [`conic_cone_form`] state theirs. Its
    /// ceiling is `1` on every kind, so `|F| ≤ |res|` (on a spheroid to first
    /// order in the distance over the radius, as a sphere's residual is of
    /// its distance) and a definite sign of `F` is the residual's.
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
    ConicForm {
        f: round_form(&conic.position().squared_distance(origin, axis), r, per),
        per,
        floor: T::one(),
    }
}

/// `(square − r²)/per`, `square` a point's squared distance from what the
/// surface is round about, along a conic.
fn round_form<T: Real>(square: &geom::ConicPoly<T>, r: T, per: T) -> geom::ConicPoly<T> {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let r2 = Rounded::exact(r).square();
    canonical_form::round(r2, square, &Unweighted).divided(per)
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

/// [`ConicForm`] of `conic` against the spheroid of `radii` about
/// `(centre, axis)`: `(|⊥q|² + (a/c)²·(q·â)² − a²)·m/2a²`, `q = C(θ) −
/// centre` and `m` the lesser radius. It is the residual of the sphere of
/// radius `m` at the point's image there ([`geom::ToSphere`]), and not the
/// spheroid's [`implicit_residual`].
///
/// The map draws points together, by `m` over the greater radius at most.
/// So how far an image stands off the sphere is at most how far its point
/// stands off the spheroid, and at least that times
/// [`ConicForm::floor`], the ratio.
#[must_use]
pub fn conic_spheroid_form<T: Real>(
    conic: &dyn Conic<T>,
    (centre, axis): (Point3<T>, geom_core::UnitVec3<T>),
    radii: geom::SpheroidRadii<T>,
) -> ConicForm<T> {
    let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
    let per = T::from_f64(2.0) * a * (a / radii.least());
    let position = conic.position();
    let across = position.squared_distance(centre, Some(axis));
    let along = position.height(centre, axis.get()).square();
    let square = FormTerm::plus(&across, &along.divided((c / a).powi(2)));
    ConicForm {
        f: round_form(&square, a, per),
        per,
        floor: radii.least() / a.max(c),
    }
}

/// [`ConicForm`] of `conic` against the cone `(apex, c_axis,
/// slope)`: its quadric form `Q = cos²α·|⊥q|² − sin²α·(q·â)²`,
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
///
/// The bounds hold for the apex that it is given. *Not yet* for the cone held
/// at a circle whose apex that is: at `f64` a derived apex carries a rounding
/// that nothing here charges
/// (`work/oneround/a-cone-sections-form-derives-its-apex-at-f64-as-if-it-were-exact.md`).
#[must_use]
pub fn conic_cone_form<T: Real>(
    conic: &dyn Conic<T>,
    cone: geom::Line<T>,
    slope: geom::ConeSlope<T>,
) -> ConicForm<T> {
    let geom::Line {
        origin: apex,
        dir: c_axis,
    } = cone;
    let (sin_a, cos_a) = slope.running_sin_cos();
    let position = conic.position();
    let wall = position.squared_distance(apex, Some(c_axis));
    let height = position.height(apex, c_axis.get());
    let axial2 = FormTerm::scaled(&height.square(), sin_a.square());
    let q = canonical_form::cone(cos_a.square(), &wall, &axial2);
    let (near_sq, far_sq) = position.squared_distance(apex, None).range_over_turn();
    let per = far_sq.max(T::zero()).sqrt();
    let near = near_sq.max(T::zero()).sqrt();
    ConicForm {
        f: q.divided(per),
        per,
        floor: sin_a.value.min(cos_a.value) * near / per,
    }
}

/// **A bound on a conic's chart form `|f|` over its whole turn**, in the
/// form's own units, which the projected row converts to metres
/// (`pcurve_cache::projected::Meters`): on a sphere or a wall
/// `|⊥(p − o)|² − r²` (m²), on a spheroid the sphere's of radius `a` with
/// heights scaled by `a/c` (m², [`conic_spheroid_form`]), on an elliptic
/// cylinder its round image's ([`crate::RoundWall::of`]), on a cone
/// `cos²α·|⊥q|² − sin²α·(q·â)²` (m²),
/// on a torus `F` (m⁴, [`ConicTorusForm`]). Each is the form's range over
/// the turn ([`geom::ConicPoly::range_over_turn`]), which holds every
/// coefficient's rounding and the evaluation's: on a quadric times
/// [`ConicForm::per`] ([`conic_sphere_form`], [`conic_cylinder_form`],
/// [`conic_cone_form`]), on a torus as it stands ([`conic_torus_form`]).
/// The charge is what makes the bound hold at `f64`: the torus's
/// degree-four form cancels to `R⁴·ε` of its terms, which is `R²·ε/r`
/// in metres. `None` off those kinds.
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
        Surface::Spheroid { frame, radii } => quadric(conic_spheroid_form(
            conic,
            (frame.origin(), frame.axis_unit()),
            radii,
        )),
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
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let apex = cone.apex();
            quadric(conic_cone_form(
                conic,
                geom::Line {
                    origin: apex,
                    dir: cone.axis_unit(),
                },
                slope,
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
        Surface::EllipticCylinder { frame, section } => {
            let (lo, hi) = crate::elliptic_wall::conic_form(conic, &frame, section);
            lo.abs().max(hi.abs()) * section.greatest().powi(2)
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
/// from the axis and the elevation, formed as `(ρ − k|h|)·cos α` off the
/// slope `k`. `theta`, the frames and the slope are taken as exact.
#[must_use]
pub fn conic_cone_residual<T: Real>(
    conic: &dyn Conic<T>,
    cone: geom::Line<T>,
    slope: geom::ConeSlope<T>,
    theta: T,
) -> Rounded<T> {
    let geom::Line {
        origin: apex,
        dir: c_axis,
    } = cone;
    use geom_core::running::{dot, exact_vec};
    let q = running_offset(conic, theta, apex);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let axis = exact_vec(c_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let h = dot(q, axis);
    let w: [Rounded<T>; 3] = core::array::from_fn(|i| q[i] - axis[i] * h);
    let rho = (w[0].square() + w[1].square() + w[2].square()).sqrt();
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    (rho - h.abs() * Rounded::exact(slope.get())) * slope.running_sin_cos().1
}

/// **The torus's implicit along a conic, as the polynomial along it**
/// ([`geom::ConicPoly`]): `F = (S + R² − r²)² − 4R²(S − h²)` with
/// `S = |C(θ) − c|²` of degree two ([`geom::Position::squared_distance`])
/// and `h = (C(θ) − c)·â` of degree one ([`geom::Position::height`]), so
/// `F` is of degree four, formed by the polynomial's products about the
/// point the conic stores: every coefficient carries its own rounding,
/// and a value read at a parameter carries the bound that holds there.
/// It is read for its range over the turn ([`conic_form_sup`]).
#[derive(Debug, Clone, Copy)]
pub struct ConicTorusForm<T: Real> {
    /// `F` along the conic (m⁴), of degree four.
    pub f: geom::ConicPoly<T>,
}

/// [`ConicTorusForm`] of `conic` against the torus
/// `(t_center, t_axis, major_radius, minor_radius)`, `t_axis` unit,
/// unchecked. Total arithmetic, on any torus.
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
    let position = conic.position();
    let s = position.squared_distance(t_center, None);
    let h = position.height(t_center, t_axis.get());
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let (big, small) = (Rounded::exact(major_radius), Rounded::exact(minor_radius));
    let rr = big.square();
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let radii = (rr - small.square(), rr * Rounded::exact(T::from_f64(4.0)));
    let radial = s.difference(&h.square());
    ConicTorusForm {
        f: canonical_form::torus_by_centre(radii, &s, &radial, &Unweighted),
    }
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
/// `(s_center, s_radius)`, the circle read through the rotation its
/// frame holds. Total arithmetic.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a decision on the circle's stored centre, owed a reading through the position (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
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
    CircleSphereHarmonic {
        e_u: e_u.value,
        e_v: e_v.value,
        lo,
        hi,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::FRAC_PI_6;

    use proptest::prelude::*;

    use super::*;
    use crate::curvature_arm::curvature_lever_arm;

    use geom_core::exact::Dyadic;

    use geom_core::test_support::exact as d;

    /// `⌊√x⌋` and `⌈√x⌉` at `2⁻²⁰⁰` resolution, `x ≥ 0`.
    fn sqrt_bracket(x: &Dyadic) -> (Dyadic, Dyadic) {
        let (m, e) = x.parts();
        let k = (e - 400) & !1;
        let s = (m << usize::try_from(e - k).unwrap()).sqrt();
        (
            Dyadic::from_parts(s.clone(), k / 2),
            Dyadic::from_parts(s + 1, k / 2),
        )
    }

    fn dyadic_vec(v: [f64; 3]) -> [Dyadic; 3] {
        v.map(d)
    }

    /// **The bend is what the residual's linear part leaves out**, on
    /// every kind that has one, from a root on the carrier to points a
    /// thousandth of it to three times it away, across the axis and past
    /// the apex among them. *Breaks if* a kind's closed form is not its
    /// residual's.
    #[test]
    fn the_bend_is_the_residuals_remainder() {
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(
            Point3::new(0.3, -0.2, 0.5),
            Vec3::new(1.0, 2.0, 2.0) / 3.0,
            Vec3::new(2.0, 1.0, -2.0) / 3.0,
        );
        let r = |x| geom::Radius::fixture(x, tol);
        let kinds: [Surface<f64>; 8] = [
            Surface::Plane { frame },
            Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::new(r(2.0), r(1.2)),
            },
            Surface::Sphere {
                frame,
                radius: r(2.0),
            },
            Surface::Cylinder {
                frame,
                radius: r(2.0),
            },
            Surface::Cone(geom::Cone::at_apex(frame, geom::ConeSlope::fixture(0.5))),
            Surface::Cone(geom::Cone::at_circle(
                frame,
                r(1.5),
                geom::ConeSlope::fixture(0.5),
            )),
            Surface::Spheroid {
                frame,
                radii: geom::SpheroidRadii::fixture(2.0, 1.2, tol),
            },
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(3.0, 1.0, tol),
            },
        ];
        let mut rng = test_utils::fuzz::Rng::from_seed(0x5eed);
        for surface in &kinds {
            let (mut read, mut most) = (0, 0.0_f64);
            for _ in 0..2_000 {
                let mut unit = || rng.range(-1.0, 1.0);
                let start = frame.origin() + Vec3::new(unit(), unit(), unit()) * 4.0;
                let way = Vec3::new(unit(), unit(), unit()).normalize();
                // Down the residual's own gradient to the carrier.
                let mut root = start;
                for _ in 0..60 {
                    root = root
                        - implicit_gradient(surface, root).normalize()
                            * implicit_residual(surface, root);
                }
                let on = implicit_residual(surface, root).abs();
                if on.is_nan() || on > 1e-13 {
                    continue;
                }
                for reach in [1e-3, 0.1, 1.0, 3.0, 9.0] {
                    let p = root + way * reach;
                    let linear = implicit_gradient(surface, root).dot(p - root);
                    let owed = implicit_residual(surface, p) - linear;
                    let bend = implicit_bend(surface, root, p);
                    assert!(
                        (bend - owed).abs() < 1e-12 * (1.0 + reach * reach),
                        "{surface:?} from {root:?} to {p:?}: {bend:e}, owed {owed:e}"
                    );
                    most = most.max(bend.abs());
                    read += 1;
                }
            }
            assert!(read > 5_000, "{surface:?}: {read} read");
            assert_eq!(most > 1.0, !matches!(surface, Surface::Plane { .. }));
        }
    }

    /// **The bend is poison where the gradient is**: from a cone's apex
    /// and from a point of a torus's axis.
    #[test]
    fn the_bend_is_poison_from_a_singular_point() {
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let cone: Surface<f64> =
            Surface::Cone(geom::Cone::at_apex(frame, geom::ConeSlope::fixture(0.5)));
        let torus = Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(3.0, 1.0, tol),
        };
        for s in [cone, torus] {
            let p = Point3::new(1.0, 0.0, 0.5);
            assert!(implicit_bend(&s, Point3::origin(), p).is_nan(), "{s:?}");
        }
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
            let e: [Dyadic; 3] = core::array::from_fn(|i| d(c[i]).minus(&d(sc[i])));
            let (dn, du) = (dyadic_vec([n.x, n.y, n.z]), dyadic_vec([ur.x, ur.y, ur.z]));
            let (eu, ev, en) = (
                geom_core::exact::dot(&e, &du),
                geom_core::exact::dot(&e, &geom_core::exact::cross(&dn, &du)),
                geom_core::exact::dot(&e, &dn),
            );
            let p = eu.times(&eu).plus(&ev.times(&ev));
            let (dr, drho) = (d(r), d(rho));
            let q = p
                .plus(&drho.times(&drho))
                .plus(&en.times(&en))
                .minus(&dr.times(&dr));
            let (sq_lo, sq_hi) = sqrt_bracket(&p);
            let two_rho = Dyadic::int(2).times(&drho);
            let two_r = Dyadic::int(2).times(&dr);
            // `v ± err` brackets `num/2r` iff `(v − err)·2r ≤ num_lo` and
            // `num_hi ≤ (v + err)·2r`.
            let brackets = |v: f64, err: f64, num_lo: Dyadic, num_hi: Dyadic| {
                d(v - err).times(&two_r).le(&num_lo) && num_hi.le(&d(v + err).times(&two_r))
            };
            assert!(
                brackets(
                    h.lo.value,
                    h.lo.error,
                    q.minus(&two_rho.times(&sq_hi)),
                    q.minus(&two_rho.times(&sq_lo))
                ),
                "pose {k}: lo {} ± {} misses the exact factored form",
                h.lo.value,
                h.lo.error
            );
            assert!(
                brackets(
                    h.hi.value,
                    h.hi.error,
                    q.plus(&two_rho.times(&sq_lo)),
                    q.plus(&two_rho.times(&sq_hi))
                ),
                "pose {k}: hi {} ± {} misses the exact factored form",
                h.hi.value,
                h.hi.error
            );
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

    /// A spheroid of radii `(a, c)`, on the tilted frame.
    fn spheroid<T: Real>(a: f64, c: f64) -> Surface<T> {
        let vec = |v: Vec3<f64>| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
        let o = t_center();
        Surface::Spheroid {
            frame: geom::Frame::new(
                Point3::new(T::from_f64(o.x), T::from_f64(o.y), T::from_f64(o.z)),
                vec(t_axis()),
                vec(t_uref()),
            ),
            radii: geom::SpheroidRadii::fixture_at(a, c, geom_core::Tol::witness()),
        }
    }

    /// An elliptic cylinder of semi-axes `(a, b)`, on the tilted frame.
    fn elliptic<T: Real>(a: f64, b: f64) -> Surface<T> {
        let Surface::Spheroid { frame, .. } = spheroid::<T>(1.0, 2.0) else {
            unreachable!("a spheroid")
        };
        Surface::EllipticCylinder {
            frame,
            section: geom::SectionAxes::fixture_at(a, b, geom_core::Tol::witness()),
        }
    }

    fn all_curved() -> Vec<Surface<f64>> {
        vec![
            elliptic(2.5, 1.25),
            elliptic(1.25, 1.25 + 1e-7),
            Surface::Cylinder {
                frame: geom::Frame::new(t_center(), t_axis(), t_uref()),
                radius: geom::Radius::fixture(2.5, geom_core::Tol::witness()),
            },
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(t_center(), t_axis(), t_uref()),
                geom::ConeSlope::fixture_half_angle(FRAC_PI_6),
            )),
            Surface::Sphere {
                frame: geom::Frame::new(t_center(), t_axis(), t_uref()),
                radius: geom::Radius::fixture(2.5, geom_core::Tol::witness()),
            },
            spheroid(2.5, 1.25),
            spheroid(1.25, 3.0),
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

    /// Sampled chart points of a spheroid, its equator and both
    /// hemispheres, short of the poles.
    const SPHEROID_AT: [(f64, f64); 6] = [
        (0.0, 0.0),
        (0.7, 0.4),
        (-2.3, 1.2),
        (3.0, -0.9),
        (1.9, -1.45),
        (-1.1, 1.5),
    ];

    /// `(a, c)`: oblate, prolate, each far from round, and round.
    const SPHEROID_RADII: [(f64, f64); 7] = [
        (2.5, 1.25),
        (1.25, 3.0),
        (4.0, 0.5),
        (0.5, 4.0),
        (10.0, 1.0),
        (1.0, 10.0),
        (1.5, 1.5),
    ];

    /// `x`'s bracket is within `tol` of `want`, at any scalar.
    #[track_caller]
    // sole-bounds: payload — a test compares the bracket's f64 ends with a stated number and stops.
    fn near<T: geom_core::Bounds>(x: T, want: f64, tol: f64, what: &str) {
        let ends = x
            .ends()
            .unwrap_or_else(|| panic!("{}: {what} does not certify", T::NAME));
        assert!(
            want - tol <= ends.lo() && ends.hi() <= want + tol,
            "{}: {what} is [{}, {}], not {want}",
            T::NAME,
            ends.lo(),
            ends.hi()
        );
    }

    /// The chart's point lies on the residual's zero set, the gradient
    /// there is the chart's normal, and the chart's partials are tangent
    /// to it.
    // sole-bounds: payload — a test compares the bracket's f64 ends with a stated number and stops.
    fn stretched_forms_agree<T: geom_core::Bounds>() {
        for s in SPHEROID_RADII
            .into_iter()
            .flat_map(|(a, c)| [spheroid::<T>(a, c), elliptic::<T>(a, c)])
        {
            for (u, v) in SPHEROID_AT {
                let (tu, tv) = (T::from_f64(u), T::from_f64(v));
                let p = s.eval(tu, tv);
                let g = implicit_gradient(&s, p);
                let n = s.normal(tu, tv);
                near(
                    implicit_residual(&s, p),
                    0.0,
                    1e-12,
                    "the residual on the chart",
                );
                for (got, want) in [(g.x, n.x), (g.y, n.y), (g.z, n.z)] {
                    near(got - want, 0.0, 1e-12, "the gradient less the normal");
                }
                near(n.norm(), 1.0, 1e-12, "the normal's length");
                near(n.dot(s.deriv_u(tu, tv)), 0.0, 1e-12, "the normal along `u`");
                near(n.dot(s.deriv_v(tu, tv)), 0.0, 1e-12, "the normal along `v`");
            }
        }
    }

    /// **A stretched quadric's chart, residual and normal are one
    /// surface's**, at every lane scalar.
    #[test]
    fn a_stretched_quadrics_chart_residual_and_normal_agree_at_every_scalar() {
        use geom_core::{Dual, Interval, Sym};
        stretched_forms_agree::<f64>();
        stretched_forms_agree::<Interval>();
        stretched_forms_agree::<Dual<f64>>();
        stretched_forms_agree::<Dual<Interval>>();
        stretched_forms_agree::<Sym<f64>>();
        stretched_forms_agree::<Sym<Interval>>();
    }

    /// **A stretched quadric's gradient is its residual's on the surface**,
    /// and `F`'s well off it (the module docs), and moves with the chart's
    /// normal along the surface: each read as a dual's derivative.
    #[test]
    fn a_stretched_quadrics_gradient_differentiates_its_residual() {
        use geom_core::Dual;
        let pairs = SPHEROID_RADII.into_iter().flat_map(|(a, c)| {
            [
                (spheroid::<f64>(a, c), spheroid::<Dual<f64>>(a, c)),
                (elliptic::<f64>(a, c), elliptic::<Dual<f64>>(a, c)),
            ]
        });
        for (s, sd) in pairs {
            for (u, v) in SPHEROID_AT {
                for off in [0.0, 0.2, -0.2] {
                    let p = s.eval(u, v) + s.normal(u, v) * off;
                    let g = implicit_gradient(&s, p);
                    for (axis, want) in [g.x, g.y, g.z].into_iter().enumerate() {
                        let at = |k: usize, x: f64| {
                            if k == axis {
                                Dual::variable(x)
                            } else {
                                Dual::constant(x)
                            }
                        };
                        let q = Point3::new(at(0, p.x), at(1, p.y), at(2, p.z));
                        let form = match sd {
                            Surface::Spheroid { frame, radii } => {
                                StretchedForm::spheroid(frame, radii, q)
                            }
                            Surface::EllipticCylinder { frame, section } => {
                                StretchedForm::elliptic(frame, section, q)
                            }
                            _ => unreachable!("the row builds a stretched quadric"),
                        };
                        near(form.residual().deriv, want, 1e-11, "`F`'s derivative");
                        if off == 0.0 {
                            let r = implicit_residual(&sd, q);
                            near(r.deriv, want, 1e-11, "the residual's derivative");
                        }
                    }
                    let r = implicit_residual(&s, p);
                    assert_eq!(r > 1e-12, off > 0.0, "{s:?} off {off}: {r}");
                    assert_eq!(r < -1e-12, off < 0.0, "{s:?} off {off}: {r}");
                }
                for (du, dv) in [
                    (Dual::variable(u), Dual::constant(v)),
                    (Dual::constant(u), Dual::variable(v)),
                ] {
                    let p = sd.eval(du, dv);
                    let (g, n) = (implicit_gradient(&sd, p), sd.normal(du, dv));
                    near(
                        implicit_residual(&sd, p).deriv,
                        0.0,
                        1e-11,
                        "along the chart",
                    );
                    for (got, want) in [(g.x, n.x), (g.y, n.y), (g.z, n.z)] {
                        near(got.deriv, want.deriv, 1e-10, "the normal's turn");
                    }
                }
            }
        }
    }

    /// Spheroids ten times as long one way as the other.
    const STRETCHED: [(f64, f64); 2] = [(1.0, 0.1), (0.1, 1.0)];

    /// Spheroids a hundred times as long one way as the other.
    const FAR_STRETCHED: [(f64, f64); 2] = [(1.0, 0.01), (0.01, 1.0)];

    /// Spheroids from round to a hundred to one, long and flat.
    fn round_to_far() -> impl Iterator<Item = (f64, f64)> {
        let all = SPHEROID_RADII.into_iter().chain(STRETCHED);
        all.chain(FAR_STRETCHED)
    }

    /// Latitudes at the equator, at both poles and between.
    fn latitudes() -> [f64; 7] {
        let pole = core::f64::consts::FRAC_PI_2;
        [0.0, 0.3, 1.0, 1.4, pole, -1.2, -pole]
    }

    /// **A stretched quadric's residual is its distance near the surface,
    /// and one-sided off it** (the module docs' bounds), at points a known
    /// distance along the normal of a 10:1 spheroid or elliptic wall. The surface is
    /// convex, so the point's foot is where the normal leaves it, at any
    /// distance outside and within the least radius of curvature inside.
    ///
    /// Mutants: `F` left as `G`, or scaled as the pulled-back sphere's
    /// (`G·a` or `G·c`), each off by up to ten times.
    #[test]
    fn a_stretched_quadrics_residual_is_its_distance_near_it_and_one_sided_off_it() {
        // A wall's section is the spheroid's meridian, its anomaly the
        // latitude.
        let kinds = STRETCHED.into_iter().flat_map(|(a, c)| {
            [
                (spheroid::<f64>(a, c), false, (a, c)),
                (elliptic::<f64>(a, c), true, (a, c)),
            ]
        });
        for (s, wall, (a, c)) in kinds {
            let greatest = a.max(c) / a.min(c).powi(2);
            for v in latitudes() {
                let at = if wall { (v, 0.7) } else { (0.7, v) };
                let (p, n) = (s.eval(at.0, at.1), s.normal(at.0, at.1));
                for d in [1e-6, 1e-4, 1e-3] {
                    for signed in [d, -d] {
                        let r = implicit_residual(&s, p + n * signed);
                        let off = (r / signed - 1.0).abs();
                        assert!(
                            off <= greatest * d + 1e-9,
                            "({a}, {c}) at {v}, {signed} off: {r}"
                        );
                    }
                }
                for d in [1e-3, 0.05, 0.4, 3.0, 50.0] {
                    let r = implicit_residual(&s, p + n * d);
                    assert!(
                        d / 3.0 <= r * (1.0 + 1e-12) && r <= d * (1.0 + 1e-12),
                        "({a}, {c}) at {v}, {d} outside: {r}"
                    );
                }
                for d in [1e-3, 0.9 / greatest] {
                    let r = implicit_residual(&s, p - n * d);
                    assert!(
                        -r >= d * (1.0 - 1e-12),
                        "({a}, {c}) at {v}, {d} inside: {r}"
                    );
                }
            }
        }
    }

    /// **A spheroid, or an elliptic wall, thinner than the band is wide reads
    /// a point off it as off**: past the rim of a disc and above its plane by more than the
    /// rim's radius of curvature, where `F` alone is half the height
    /// whatever the point's distance; and the same past the tip of a
    /// needle. The bounds are the module docs', which hold at every
    /// pair of radii.
    ///
    /// Mutant: the residual `F` alone, which reads a point 0.87 mm past
    /// the rim and 2 nm up as about 1 nm off.
    #[test]
    fn a_very_thin_quadrics_residual_is_no_less_than_a_third_of_its_distance() {
        let eps = geom_core::Tol::witness().eps();
        for (a, c) in [(1.0, 1e5 * eps), (1.0, 1e3 * eps), (0.5, 20.0 * eps)] {
            for past in [1e-7, 1e-5, 8.7e-4, 0.3] {
                for up in [0.1 * c, 2e-9, 1e-6, 1e-3] {
                    // Off the disc's rim, and off the needle's tip by the
                    // same place turned into its axis.
                    for (s, w, h) in [
                        (spheroid::<f64>(a, c), a + past, up),
                        (spheroid::<f64>(c, a), up, a + past),
                        (elliptic::<f64>(a, c), a + past, up),
                        (elliptic::<f64>(c, a), up, a + past),
                    ] {
                        let f = s.frame().unwrap();
                        let along = match s {
                            Surface::EllipticCylinder { .. } => f.v_ref(),
                            _ => f.axis(),
                        };
                        let p = f.origin() + f.u_ref() * w + along * h;
                        let r = implicit_residual(&s, p);
                        // The surface lies in the box of its radii, and
                        // holds the disc's rim or the needle's tip.
                        let least = past.max(up - c);
                        let most = past.hypot(up);
                        assert!(
                            least / 3.0 <= r && r <= most * (1.0 + 1e-9) + 1e-15,
                            "({a}, {c}): {past} past and {up} up reads {r}"
                        );
                    }
                }
            }
        }
    }

    /// **A spheroid's centre is its lesser radius inside it** at a point
    /// scalar, where `F`'s gradient is zero, and poison over an enclosure
    /// that holds it, whose sign no reading gives.
    #[test]
    fn a_spheroids_centre_is_inside_it_and_an_enclosure_of_it_is_unread() {
        for (a, c) in STRETCHED {
            for s in [spheroid::<f64>(a, c), elliptic::<f64>(a, c)] {
                let r = implicit_residual(&s, t_center());
                assert!((r + a.min(c)).abs() < 1e-15, "({a}, {c}): {r}");
            }
            let near = |x: f64| geom_core::Interval::from_bounds(x - 1e-3, x + 1e-3);
            let o = t_center();
            let held = Point3::new(near(o.x), near(o.y), near(o.z));
            let r = implicit_residual(&spheroid::<geom_core::Interval>(a, c), held);
            assert!(!r.is_certified(), "({a}, {c}): {r:?}");
        }
    }

    /// **The band reads a 10:1 spheroid's residual as it reads the
    /// distance**: on where a point stands half the zero edge off, off
    /// where it stands twice the escalate edge off, on the side it does.
    #[test]
    fn the_band_reads_a_stretched_spheroids_residual_as_a_distance() {
        use geom_core::{Band, Margin, Sign, Tol};
        let band = Band::linear(Tol::witness()).unwrap();
        for (a, c) in STRETCHED {
            let s = spheroid::<f64>(a, c);
            for v in latitudes() {
                let (p, n) = (s.eval(-1.1, v), s.normal(-1.1, v));
                for (off, want) in [
                    (0.5 * band.zero(), Sign::Zero),
                    (-0.5 * band.zero(), Sign::Zero),
                    (2.0 * band.escalate(), Sign::Positive),
                    (-2.0 * band.escalate(), Sign::Negative),
                ] {
                    let read = geom_core::k_stats::decide(
                        geom_core::test_support::StandIn::Reading,
                        Margin::of(implicit_residual(&s, p + n * off)),
                        band,
                    );
                    assert_eq!(read.ok(), Some(want), "({a}, {c}) at {v}, {off}");
                }
            }
        }
    }

    /// **A spheroid at or near equal radii reads as the sphere it is or
    /// is near**: its chart, normal, inverse, residual, gradient and
    /// chart bounds stand within the radii's difference of the sphere's,
    /// at equal radii and at a difference of 5ε of either sign.
    #[test]
    fn a_round_spheroid_reads_as_its_sphere() {
        use geom_core::{Band, Tol};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let near = 5.0 * tol.eps();
        let r = 1.3;
        for (a, c) in [(r, r), (r + near, r), (r, r + near)] {
            let slack = 8.0 * (a - c).abs() + 1e-13;
            let s = Surface::Spheroid {
                frame: spheroid::<f64>(a, c).frame().unwrap(),
                radii: geom::SpheroidRadii::given(a, c, band).expect("both positive"),
            };
            let ball = Surface::Sphere {
                frame: s.frame().unwrap(),
                radius: geom::Radius::fixture(r, tol),
            };
            for v in latitudes() {
                let u = 0.7;
                let (p, n) = (s.eval(u, v), s.normal(u, v));
                assert!(p.distance(ball.eval(u, v)) <= slack, "the chart at {v}");
                assert!((n - ball.normal(u, v)).norm() <= slack, "the normal at {v}");
                let of = |x: &Surface<f64>| x.chart_point(p, band).unwrap();
                let (mine, its) = (of(&s), of(&ball));
                assert_eq!(mine.singular, its.singular, "at {v}");
                assert!((mine.uv.y - its.uv.y).abs() <= slack, "the latitude at {v}");
                for off in [0.0, 1e-3, -1e-3] {
                    let q = p + n * off;
                    // The sphere's residual is over `2r` and the
                    // spheroid's over `2ρ`, `ρ` the point's own distance.
                    // Its excess over the cylinder and the slab about
                    // the ball is the sphere's own at an equator and a
                    // pole.
                    let from = q - s.frame().unwrap().origin();
                    let up = from.dot(s.frame().unwrap().axis());
                    let out = (from.norm_squared() - up * up).sqrt();
                    let want = (implicit_residual(&ball, q) * r / from.norm())
                        .max(out - r)
                        .max(up.abs() - r);
                    let got = implicit_residual(&s, q);
                    assert!(
                        (got - want).abs() <= slack,
                        "{off} off at {v}: {got}, {want}"
                    );
                }
                assert!(
                    (implicit_gradient(&s, p) - implicit_gradient(&ball, p)).norm() <= slack,
                    "the gradient at {v}"
                );
                for (lo, hi) in [(-0.4, v.max(-0.4)), (v.min(0.2), 0.2)] {
                    let lever = |x| crate::azimuth_lever_inf(x, lo, hi).get();
                    assert!((lever(&s) - lever(&ball)).abs() <= slack);
                }
            }
            let sup = |x| {
                let Ok((u, v)) = crate::chart_stretch_sup(x) else {
                    panic!("both kinds have a bound")
                };
                (u.get(), v.get())
            };
            let ((su, sv), (bu, bv)) = (sup(&s), sup(&ball));
            assert!((su - bu).abs() <= slack && (sv - bv).abs() <= slack);
        }
    }

    /// The distance from the point `(ρ, z)` of a meridian plane to the
    /// ellipse of semi-axes `a` and `c`: the least over a sampled meridian,
    /// then over a finer one about it.
    fn meridian_distance((a, c): (f64, f64), rho: f64, z: f64) -> f64 {
        let at = |t: f64| (rho - a * t.cos()).hypot(z - c * t.sin());
        let (mut middle, mut half) = (0.0, core::f64::consts::PI);
        for _ in 0..9 {
            let step = half / 50.0;
            middle = (-50..=50)
                .map(|k| middle + step * f64::from(k))
                .min_by(|s, t| at(*s).total_cmp(&at(*t)))
                .unwrap();
            half = step * 2.0;
        }
        at(middle)
    }

    /// [`geom::cover::off_spheroid`] at a point.
    fn spheroid_distance_below(
        frame: geom::Frame<f64>,
        radii: geom::SpheroidRadii<f64>,
        p: Point3<f64>,
    ) -> f64 {
        let (h, w) = axial_radial(p, frame.origin(), frame.axis());
        geom::cover::off_spheroid(radii, w.norm_squared(), h)
    }

    /// **A spheroid's distance bound is under its distance everywhere, and
    /// meets it to first order from both sides**, on radii to a hundred to one
    /// either way, from the centre out to five times the greater radius and at
    /// depths under every latitude.
    ///
    /// Mutants: the ball about the centre at the greater radius, or the
    /// rolling ball at the lesser or the equatorial radius, each past the
    /// distance (the lesser at a hundred to one alone); the rolling ball left
    /// out, which reads a tenth of it inside.
    #[test]
    fn a_spheroids_distance_bound_is_under_its_distance() {
        for (a, c) in round_to_far() {
            let s = spheroid::<f64>(a, c);
            let Surface::Spheroid { frame, radii } = s else {
                unreachable!("the row builds a spheroid")
            };
            let under = |rho: f64, z: f64, reach: f64| {
                let p = frame.origin() + frame.u_ref() * rho + frame.axis() * z;
                let got = spheroid_distance_below(frame, radii, p);
                let truth = meridian_distance((a, c), rho, z);
                assert!(
                    got <= truth + 1e-9 * reach,
                    "({a}, {c}) at ({rho}, {z}): {got} past {truth}"
                );
            };
            for i in 0..=12 {
                for j in -6..=6 {
                    for reach in [a.min(c), a.max(c), 5.0 * a.max(c)] {
                        let (rho, z) = (reach * f64::from(i) / 12.0, reach * f64::from(j) / 6.0);
                        under(rho, z, reach);
                    }
                }
            }
            for v in latitudes() {
                for share in [0.999, 0.99, 0.95, 0.8, 0.5] {
                    under(share * a * v.cos(), share * c * v.sin(), a.max(c));
                }
                // At depths the size of the least radius of curvature.
                for share in [0.05, 0.2, 0.5, 1.0, 2.0, 5.0] {
                    let bend = a.min(c).powi(2) / a.max(c);
                    let p = Vec3::new(v.cos() / a, 0.0, v.sin() / c).normalize() * (share * bend);
                    under(a * v.cos() - p.x, c * v.sin() - p.z, bend);
                }
                for d in [1e-6f64, 1e-5, -1e-6, -1e-5] {
                    let p = s.eval(0.7, v) + s.normal(0.7, v) * d;
                    let got = spheroid_distance_below(frame, radii, p);
                    let (least, most) = (a.min(c), a.max(c));
                    let bend = 2.0 * most.powi(3) / least.powi(4);
                    assert!(
                        (got / d.abs() - 1.0).abs() <= 2.0 * bend * d.abs() + 1e-9,
                        "{v}, {d}: {got}"
                    );
                }
            }
        }
    }

    /// **A spheroid's Hessian is its chart's bend along each tangent**: the
    /// graph's acceleration is the second fundamental form's, inward, along a
    /// parallel, along a meridian, and aslant.
    ///
    /// Mutants: the metric left out of the first term, or its two radii
    /// exchanged.
    #[test]
    fn a_spheroids_graph_bends_as_its_chart() {
        for (a, c) in round_to_far() {
            let s = spheroid::<f64>(a, c);
            for v in [0.0, 0.3, 1.0, -1.2] {
                let (p, n) = (s.eval(0.7, v), s.normal(0.7, v));
                let (across, along) = (s.deriv_u(0.7, v), s.deriv_v(0.7, v));
                // `1/(r·ρ₁)` across, by Meusnier, and `ac/|S_v|³` along.
                let bend_v = a * c / along.norm().powi(3);
                let bend_u = c / (a * along.norm());
                for turn in [0.0, 0.5, core::f64::consts::FRAC_PI_2] {
                    let (sin, cos) = f64::sin_cos(turn);
                    let d = across.normalize() * cos + along.normalize() * sin;
                    let want = bend_u * cos.powi(2) + bend_v * sin.powi(2);
                    let got = implicit_graph_acceleration(&s, p, d, n * -1.0);
                    assert!(
                        (got - want).abs() < 1e-9 * want.max(bend_u),
                        "({a}, {c}) at {v} by {turn}: {got} for {want}"
                    );
                }
            }
        }
    }

    /// **A spheroid's distance from above is no less than its distance
    /// anywhere, and within a thirtieth of it at depths to half its least
    /// radius of curvature**, at ratios to a hundred; at the centre it is the
    /// lesser radius.
    ///
    /// Mutants: the ray from the point itself in place of the step, which
    /// reads fifty times the distance at a hundred to one; the bound from
    /// below, which reads a hundredth of it.
    #[test]
    fn a_spheroids_distance_from_above_is_over_its_distance() {
        for (a, c) in round_to_far() {
            let s = spheroid::<f64>(a, c);
            let Surface::Spheroid { frame, radii } = s else {
                unreachable!("the row builds a spheroid")
            };
            let (least, most) = (a.min(c), a.max(c));
            let at = |rho: f64, z: f64| {
                let p = frame.origin() + frame.u_ref() * rho + frame.axis() * z;
                geom::cover::to_spheroid(frame, radii, p)
            };
            assert!((at(0.0, 0.0) - least).abs() <= 1e-14 * most, "({a}, {c})");
            for i in 0..=8 {
                for j in -4..=4 {
                    for reach in [least, most, 5.0 * most] {
                        let (rho, z) = (reach * f64::from(i) / 8.0, reach * f64::from(j) / 4.0);
                        let (got, truth) = (at(rho, z), meridian_distance((a, c), rho, z));
                        assert!(
                            got >= truth - 1e-9 * reach,
                            "({a}, {c}) at ({rho}, {z}): {got} under {truth}"
                        );
                    }
                }
            }
            let bend = least * least / most;
            for v in latitudes() {
                for share in [-0.5, -0.1, -1e-3, 1e-3, 0.1, 0.5] {
                    let d = share * bend;
                    let got = geom::cover::to_spheroid(
                        frame,
                        radii,
                        s.eval(0.7, v) + s.normal(0.7, v) * d,
                    );
                    let slack = 1e-14 * most;
                    assert!(
                        got >= d.abs() - slack && got <= d.abs() * (31.0 / 30.0 + 0.003) + slack,
                        "({a}, {c}) at {v}, {d} off: {got}"
                    );
                }
            }
        }
    }

    /// **A spheroid's bends are its chart's**: the second form along a
    /// meridian and along a parallel over the gradient's length is the
    /// curvature a circle through three points of each has in the normal's
    /// direction, the greatest of the two its greatest, and the least radius
    /// the readers hold is under each and met at one latitude.
    #[test]
    fn a_spheroids_bends_are_its_charts() {
        for (a, c) in SPHEROID_RADII.into_iter().chain(STRETCHED) {
            let s = spheroid::<f64>(a, c);
            let mut least = f64::INFINITY;
            for v in [
                0.0,
                0.3,
                1.0,
                1.4,
                core::f64::consts::FRAC_PI_2 - 1e-4,
                -1.2,
            ] {
                let (p, n) = (s.eval(0.7, v), s.normal(0.7, v));
                let h = 1e-4;
                // `x'' · n / |x'|²`, turned inward, off central differences.
                let along = |step: Vec3<f64>, back: Vec3<f64>| {
                    let speed = (step - back) / (2.0 * h);
                    -((step + back) / (h * h)).dot(n) / speed.norm_squared()
                };
                let meridian = along(s.eval(0.7, v + h) - p, s.eval(0.7, v - h) - p);
                let parallel = along(s.eval(0.7 + h, v) - p, s.eval(0.7 - h, v) - p);
                let size = implicit_gradient(&s, p).norm();
                let read = |d: Vec3<f64>| {
                    let t = d.normalize();
                    implicit_hessian_form(&s, p, t) / size
                };
                // Beside a pole a parallel is too short for its differences
                // to read its bend, which is the meridian's there.
                let parallel = if v > 1.5 { meridian } else { parallel };
                for (way, truth, got) in [
                    ("meridian", meridian, read(s.deriv_v(0.7, v))),
                    ("parallel", parallel, read(s.deriv_u(0.7, v))),
                ] {
                    assert!(
                        (got / truth - 1.0).abs() < 1e-4,
                        "({a}, {c}) at {v}, {way}: {got}, not {truth}"
                    );
                    least = least.min(1.0 / got);
                }
                let most = implicit_max_normal_curvature(&s, p);
                assert!((most / meridian.max(parallel) - 1.0).abs() < 1e-4);
                // Near a pole the two bends are one, where the greatest is
                // read to the root of its rounding.
                assert!(min_radius_of_curvature(&s, p) <= (1.0 + 1e-6) / most);
                let arm = curvature_lever_arm(&s, p).length();
                assert!(
                    (arm * most - 1.0).abs() < 1e-6,
                    "({a}, {c}) at {v}: {arm} beside {}",
                    1.0 / most
                );
            }
            let p = s.eval(0.7, 0.4);
            let held = min_radius_of_curvature(&s, p);
            assert!(
                (held / least - 1.0).abs() < 1e-5,
                "({a}, {c}): {held}, {least}"
            );
            assert_eq!(
                min_radius_of_curvature_toward(&s, p, SurfaceSide::Outer),
                f64::MAX
            );
            assert!(crate::uniform_curvature_arm(&s).length().is_nan());
        }
    }

    /// **The distance floor is under the distance everywhere and at it
    /// beside the wall**, inside and out, against the nearest of a dense
    /// walk of the section.
    ///
    /// Mutant: `G/|g|` for the floor, which passes the distance inside.
    #[test]
    fn an_elliptic_cylinders_distance_floor_is_a_floor_and_tight() {
        for (a, b) in SPHEROID_RADII {
            let s = elliptic::<f64>(a, b);
            let Surface::EllipticCylinder { frame, section } = s else {
                unreachable!("an elliptic cylinder")
            };
            let floor = |p| elliptic_distance_floor(frame, section, p);
            assert!((floor(t_center()) - a.min(b)).abs() < 1e-12, "on the axis");
            for i in 0..12 {
                let u = f64::from(i) * core::f64::consts::TAU / 12.0;
                let (p, n) = (s.eval(u, 0.0), s.normal(u, 0.0));
                for d in [-1e-6, 1e-6] {
                    let got = floor(p + n * d);
                    assert!(
                        got <= 1e-6 * (1.0 + 1e-9) && got > 1e-6 * (1.0 - 1e-4),
                        "{got:e}"
                    );
                }
                for d in [-0.4, -0.1, 0.1, 2.0] {
                    let q = p + n * d;
                    let nearest = (0..4000)
                        .map(|k| {
                            let w = f64::from(k) * core::f64::consts::TAU / 4000.0;
                            s.eval(w, 0.0).distance(q)
                        })
                        .fold(f64::INFINITY, f64::min);
                    assert!(floor(q) <= nearest + 1e-9, "{} past {nearest}", floor(q));
                }
            }
        }
    }

    /// **An elliptic cylinder's curvature is its section's**: along the
    /// section `ab/(a² sin² u + b² cos² u)^{3/2}` and none along a ruling,
    /// never more than its sharpest; the Hessian form is the gradient's
    /// derivative off the wall too.
    ///
    /// Mutants: either semi-axis as the bend's radius; the smaller
    /// semi-axis as the least radius of curvature, which is past it by
    /// the ratio of the two.
    #[test]
    fn an_elliptic_cylinders_curvature_is_its_sections() {
        use geom_core::Dual;
        for (a, b) in SPHEROID_RADII {
            let (s, sd) = (elliptic::<f64>(a, b), elliptic::<Dual<f64>>(a, b));
            let least = min_radius_of_curvature(&s, t_center());
            assert!((least - a.min(b).powi(2) / a.max(b)).abs() < 1e-14);
            assert_eq!(
                min_radius_of_curvature_toward(&s, t_center(), SurfaceSide::Outer),
                f64::MAX
            );
            let mut sharpest = 0.0_f64;
            for i in 0..16 {
                let u = f64::from(i) * core::f64::consts::TAU / 16.0;
                let p = s.eval(u, 0.4);
                let rate = (a * u.sin()).hypot(b * u.cos());
                let bend = a * b / rate.powi(3);
                sharpest = sharpest.max(bend);
                let round = s.deriv_u(u, 0.4).normalize();
                assert!((implicit_hessian_form(&s, p, round) / bend - 1.0).abs() < 1e-12);
                assert!(implicit_hessian_form(&s, p, t_axis()).abs() < 1e-14);
                assert!((implicit_max_normal_curvature(&s, p) / bend - 1.0).abs() < 1e-7);
                let q = p + s.normal(u, 0.4) * 0.1;
                let d = Vec3::new(0.3, -0.5, 0.7);
                let along = |x: f64, dx: f64| Dual {
                    value: x,
                    deriv: dx,
                };
                let moved = Point3::new(along(q.x, d.x), along(q.y, d.y), along(q.z, d.z));
                let turn = implicit_gradient(&sd, moved);
                let want = turn.x.deriv * d.x + turn.y.deriv * d.y + turn.z.deriv * d.z;
                let got = implicit_hessian_form(&s, q, d);
                assert!(
                    (got - want).abs() < 1e-11 * (1.0 + want.abs()),
                    "{got} against {want}"
                );
            }
            assert!(
                (sharpest * least - 1.0).abs() < 1e-12,
                "reached at a vertex"
            );
        }
    }

    #[test]
    fn cone_residual_covers_both_nappes_and_apex() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(t_center(), t_axis(), t_uref()),
            geom::ConeSlope::fixture_half_angle(FRAC_PI_6),
        ));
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

    /// **A needle's and a nearly flat cone's residual encloses to its
    /// terms' own rounding at `Interval`.** A point stands `1e-3` of its
    /// distance off a cone of slope `1e-9` and one of `1e9`, each stored
    /// as a point, and the enclosure is a few ulps of the residual's
    /// terms wide, `ρ·cos α` on the flat cone being a billionth of `ρ`.
    ///
    /// Mutant: `cos α` taken as the cosine of the slope's arctangent is
    /// `1e-16` wide whatever its size, `1e-7` of itself on the flat cone.
    #[test]
    fn a_needles_and_a_flat_cones_residual_enclose_to_their_own_rounding() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        for (slope, height) in [(1e-9, 1e3), (1e9, 1e-6)] {
            let rho = slope * height * (1.0 + 1e-3);
            let cone = Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture(slope),
            ))
            .fixture_at(geom_core::lift::Embed);
            let at = Point3::new(rho, 0.0, height).map(Interval::from_f64);
            let got = implicit_residual(&cone, at);
            // Over the point's own terms, `ρ·cos α` and `|h|·sin α`.
            let size = rho / slope.hypot(1.0);
            let width = got.hi() - got.lo();
            assert!(
                width <= 16.0 * f64::EPSILON * size,
                "slope {slope:e}: {got:?} is {width:e} wide over {size:e}"
            );
            let want = (rho - slope * height) / slope.hypot(1.0);
            assert!(
                (0.5 * (got.lo() + got.hi()) - want).abs() <= 16.0 * f64::EPSILON * size,
                "slope {slope:e}: {got:?} against {want:e}"
            );
        }
    }

    /// **The running residuals are the plain ones, bit for bit.** The
    /// the cone's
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
        let ax = frame.axis_unit();
        let apex = Point3::new(-0.2, 0.5, -1.0);
        let slope = geom::ConeSlope::fixture_half_angle(0.6);
        let surfaces = [
            Surface::Cone(geom::Cone::at_apex(frame.with_origin(apex), slope)),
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
                        Surface::Cone(_) => conic_cone_residual(
                            conic,
                            geom::Line {
                                origin: apex,
                                dir: ax,
                            },
                            slope,
                            t,
                        ),
                        Surface::Sphere { radius, .. } => {
                            conic_quadric_residual(conic, (c, None, radius.get()), t)
                        }
                        Surface::Cylinder { radius, .. } => {
                            conic_quadric_residual(conic, (c, Some(ax), radius.get()), t)
                        }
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
    /// reading's rounding at the form's terms.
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
                let direct_rounding = geom_core::rounding_charge(h.f.terms());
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
                }
            }
        }
    }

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
