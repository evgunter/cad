//! **The tangency jet** (C7, M5 PR 9): the raw second-order data the
//! `TangentIntersection` certification schedule and the second-order
//! sector trilean consume.
//!
//! A tangential contact locus is exactly the place first-order data
//! ties: the two surfaces share a tangent plane along it, so every
//! first-order classifier (dihedral, transversality, sector ranking)
//! honestly returns "exactly on". The discriminating datum one order
//! up is the **relative transverse normal curvature**
//! `κ_rel = κ₁ − κ₂` along the shared-tangent-plane direction
//! transverse to the locus: it is the implicit-function-theorem
//! denominator of the jet system (D2's ratified observation — the
//! system includes the first-order equations, so reconstruction is
//! well-conditioned along a genuine tangency precisely when κ_rel is
//! bounded away from zero), and its collapse is the honest signature
//! of an under-determined locus (a G2 conventional join, an
//! osculating pair — F6 in-band, exempt-by-predicate at zero).
//!
//! Everything here is **raw total arithmetic** (poison in, poison
//! out); classification happens at the callers, through the crate's
//! single `decide` funnel, under the `tangent_*` predicate family —
//! the K funnel's second genuinely ill-conditioned crop (after
//! `solver_branch_margin`; K-REPORT's scope honesty predicted this
//! corpus, and the PR 14 K-snapshot will read it).

use geom::Curve3;
use geom::Surface;
use geom_core::{Decided, Lever, Margin, Point3, Real, Sign, UnitVec3, Vec3};

use crate::Levered;

geom_core::decisions! {
    /// What bounds a tangent certificate's drift.
    pub enum TangentRead {
        /// The two surfaces are coaxial, so the drift is zero.
        DriftCoaxial,
    }
}

/// The per-sample jet data of a candidate tangency between `s1` and
/// `s2` at `p`, along locus tangent `tangent`.
#[derive(Clone, Copy, Debug)]
pub struct TangentJet<T: Real> {
    /// `sin θ` of the angle between the two faces' normals (implicit
    /// gradients, or a spline face's `S_u × S_v`) — the first-order
    /// (normal-parallelism) defect. ~0 on a genuine tangency.
    pub sin_theta: T,
    /// The relative transverse curvature `κ₁ − κ₂` (1/meters), each
    /// `κᵢ = σᵢ·d̂ᵀ(∇²Fᵢ)d̂ / |∇Fᵢ|` along `d̂ = n̂ × τ̂` (`n̂` the
    /// first surface's unit normal), `σᵢ = ±1` the sign of `∇Fᵢ · n̂`;
    /// a spline face reads `−II(d̂,d̂)/I(d̂,d̂)` of its chart in that
    /// place, the same normal curvature.
    /// At a tangency `d̂` lies in both tangent planes and each `κᵢ` is
    /// that surface's normal curvature along it, signed against the
    /// shared normal: its magnitude bounded away from zero is the
    /// curvature difference, its collapse means the surfaces
    /// under-determine the locus. Off a tangency `d̂` is not tangent
    /// to the second surface and `κ₂` is a Hessian form that depends
    /// on the implicit's normalisation, not a curvature; it stays
    /// finite on every non-singular pair, so `1/|κ_rel|` is a
    /// radius-scale lever and `sin θ / |κ_rel|` stays at or above
    /// `sin θ` times a length of the surfaces' own scale.
    ///
    /// **Off a tangency `κ_rel` says nothing about osculation**, so a
    /// caller must not read a small or undecided `κ_rel` as one before
    /// the first-order defect has been ruled out. `d̂` is built from
    /// `s1`'s normal, so the reading depends on the argument order (a
    /// plane crossing a cylinder at a right angle along a circle reads
    /// `|κ_rel| = 1/r` with the plane first and `0` with the cylinder
    /// first, `d̂` then being the ruling); and where the normals are
    /// perpendicular `∇F₂ · n̂` straddles zero at `Interval`, so `σ₂`
    /// hulls to `[−1, 1]` and `κ_rel`'s enclosure straddles zero.
    pub kappa_rel: T,
}

/// **What a tangency is asked of its jet**, each question's margin
/// spelled here and decided by its readers under their own names: the
/// edge certifier and the wedge walk of this crate, and `topo`'s contact
/// table (`topo::boolean::contact_verify`).
impl<T: Real> TangentJet<T> {
    /// **Whether the two surfaces part at second order at the sample**:
    /// `|κ_rel|`, as a sagitta. Positive is jet-determinate, the locus
    /// determined there ([`crate::tangent_second_order`]).
    #[must_use]
    pub fn separation(&self) -> Levered<T> {
        Levered::second(self.kappa_rel.abs())
    }

    /// **Whether they part so over the span the sample stands for**, its
    /// `|κ_rel|` drifting by at most `drift` between samples
    /// ([`TangentSpanBounds::kappa_drift`]): [`Self::separation`] less the
    /// drift, the certificate's tube at one sample.
    #[must_use]
    pub fn separation_past(&self, drift: T) -> Levered<T> {
        less_drift(self.kappa_rel.abs(), drift)
    }

    /// **`κ_rel` with its sign**, against the first surface's implicit
    /// gradient and in no face's material frame, as a sagitta: what a
    /// reader of a change of sign along the locus asks.
    #[must_use]
    pub fn bend(&self) -> Levered<T> {
        Levered::second(self.kappa_rel)
    }

    /// **The cusp/slit discriminant**: [`Self::bend`] signed into the
    /// PLUS face's OUTWARD frame, the plus face the jet's first surface
    /// with sense `sense_plus`.
    ///
    /// `kappa_rel` is `κ₊ − κ₋`, both measured against the plus surface's
    /// implicit gradient `n̂`. Two sign steps carry it into the material
    /// frame, both exact negations, so the magnitude, and with it
    /// [`Self::separation`]'s verdict, is untouched:
    ///
    /// 1. **The implicit convention.** Expanding `F = 0` in the frame
    ///    `(d̂, n̂)` gives `|∇F|·t + ½u²·d̂ᵀ∇²F d̂ = 0`, so a surface's
    ///    HEIGHT coefficient over its tangent plane along `+n̂` is `−κ`: a
    ///    positive jet curvature is a surface bending away from `n̂`.
    /// 2. **The material side.** The plus face's outward normal is `n̂`
    ///    where the face's `Face::sense` bit is set and `−n̂` where it is
    ///    not, so measuring the heights along it flips them again on a
    ///    reversed face. `sense_plus` is that BIT, not a sign to multiply
    ///    by ([`crate::enters::OutwardNormal::from_chart`]'s doc says why):
    ///    `-x` flips every value exactly, a signed zero and a `NaN`
    ///    included, where a `[-1, -1]` product pads at `Interval`.
    ///
    /// The result is `h₊ − h₋`, the two surfaces' height coefficients over
    /// their shared tangent plane along the plus face's outward normal.
    /// Where the two outward normals oppose, positive is a crescent both
    /// materials hold between the sheets ([`crate::WedgeEnd::Cusp`]), and
    /// negative a void one ([`crate::WedgeEnd::Slit`]).
    #[must_use]
    pub fn material_bend(&self, sense_plus: crate::FaceSense) -> Levered<T> {
        Levered::second(crate::dihedral::material_kappa_rel(
            self.kappa_rel,
            sense_plus,
        ))
    }

    /// **Whether the normals are parallel within the tangency's angle**
    /// (D4 ¶1, C7): `sin θ` at the arm it is consumed over. Where the
    /// surfaces decide apart at the sample that arm is `1/|κ_rel|`, how
    /// far off the locus the normals part by `θ`. Everywhere else no such
    /// arm exists, and the defect is metered at `folded`, the faces'
    /// folded arm ([`crate::folded_lever`]).
    ///
    /// `1/|κ_rel|` is a length at the sample, so the sample's own
    /// [`Self::separation`] picks it. Whether that outlasts the drift
    /// ([`Self::separation_past`]) is about the span between samples, and
    /// is no reason to lever the sample's angle elsewhere.
    #[must_use]
    pub fn parallelism(&self, sampled: SampledSeparation, folded: Lever<T>) -> Margin<T> {
        match sampled {
            SampledSeparation::Decided(Sign::Positive) => {
                Margin::levered_inv(self.sin_theta, self.kappa_rel.abs())
            }
            SampledSeparation::Decided(Sign::Zero | Sign::Negative)
            | SampledSeparation::Undecided
            | SampledSeparation::NotRead => folded_parallelism(self.sin_theta, folded),
        }
    }
}

/// **What [`TangentJet::separation`] read at the sample**, which picks
/// [`TangentJet::parallelism`]'s lever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampledSeparation {
    /// Decided, with this sign.
    Decided(Sign),
    /// In band, or poisoned.
    Undecided,
    /// Not read, for want of a length to lever it at: two faces that meet
    /// only on the locus (the contact table's `LocusOnly`), or whose run
    /// beside it is itself in band.
    NotRead,
}

impl SampledSeparation {
    /// The reading `read` of [`TangentJet::separation`].
    #[must_use]
    pub fn of<E>(read: &Result<Decided, E>) -> Self {
        match read {
            Ok(decided) => Self::Decided(decided.sign),
            Err(_) => Self::Undecided,
        }
    }
}

/// **A second-order separation of `kappa` that drifts by at most
/// `drift`**, as a sagitta: at one sample
/// ([`TangentJet::separation_past`]), or at the least of several
/// (`crate::dihedral::tube_separation`).
pub(crate) fn less_drift<T: Real>(kappa: T, drift: T) -> Levered<T> {
    Levered::second(kappa - drift)
}

/// **The parallelism defect at the folded lever arm**: `sin θ` metered
/// over [`crate::folded_lever_arm`], where no lever `1/|κ_rel|` exists
/// ([`TangentJet::parallelism`]) or no jet is read (a refused orientation
/// of the shared normal, `crate::certify`).
pub(crate) fn folded_parallelism<T: Real>(sin_theta: T, arm: Lever<T>) -> Margin<T> {
    Margin::levered(sin_theta, arm)
}

/// `sin θ` between two implicit gradients, `|g₁ × g₂| / (|g₁||g₂|)`:
/// the jet's first-order defect, spelled once for every reader of it.
pub(crate) fn normal_sine<T: Real>(g1: Vec3<T>, g2: Vec3<T>) -> T {
    g1.cross(g2).norm() / (g1.norm() * g2.norm())
}

/// The jet of (`s1`, `s2`) at `p` along `tangent` (raw; docs above).
/// Fixed evaluation order (D9). Poison propagates from singular
/// gradients (cone apex/axis, torus axis) and `Nurbs` kinds, which are
/// read at their chart parameters instead ([`jet_of`]).
pub fn tangent_jet<T: Real>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    tangent: Vec3<T>,
) -> TangentJet<T> {
    jet_of(
        crate::dihedral::FaceJet::Implicit(s1),
        crate::dihedral::FaceJet::Implicit(s2),
        p,
        tangent,
    )
}

/// [`tangent_jet`] of two faces each read by its kind
/// ([`crate::dihedral::FaceJet`]): an analytic face through its implicit
/// form at `p`, a spline face through its chart's jet at the point's
/// parameters, so `κ_rel` is one quantity whichever kinds meet.
pub(crate) fn jet_of<T: Real>(
    f1: crate::dihedral::FaceJet<'_, T>,
    f2: crate::dihedral::FaceJet<'_, T>,
    p: Point3<T>,
    tangent: Vec3<T>,
) -> TangentJet<T> {
    let g1 = f1.normal(p);
    let g2 = f2.normal(p);
    let ((n_hat, n1), (_, n2)) = (g1.direction_and_length(), g2.direction_and_length());
    let sin_theta = normal_sine(g1, g2);
    // The shared normal (f1's side) and the transverse in-tangent-plane
    // direction d̂ = n̂ × τ̂.
    let d = n_hat.cross(tangent.normalize());
    let d_hat = d.normalize();
    // κᵢ = σᵢ·(the face's bend along d̂ against its own normal) (docs on
    // `kappa_rel`), both spelled alike so a surface against itself reads
    // κ_rel = 0 exactly; σ₁ = +1 because n̂ is f1's own normal.
    let k1 = f1.bend(p, d_hat, n1);
    // copysign-mint: asked — the jet: the orientation sign of the second surface's normal curvature
    let k2 = f2.bend(p, d_hat, n2) * g2.dot(n_hat).unit_sign();
    TangentJet {
        sin_theta,
        kappa_rel: k1 - k2,
    }
}

/// **`κ_rel` of a curve and a surface it touches at `carrier(t)`**: the
/// second derivative per arc length of the curve's height over the
/// surface, `(C′ᵀ(∇²F)C′ + ∇F·C″)/(|∇F||C′|²)`, signed by the surface's
/// implicit gradient. At a touch the curve leaves the surface by half of
/// it times the distance squared. Off a touch it is no curvature. Poison
/// where the surface has no implicit form.
pub fn curve_touch_kappa<T: geom_core::spline::SpanLocate>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    t: T,
) -> T {
    let (p, d1, d2) = (carrier.eval(t), carrier.deriv(t), carrier.deriv2(t));
    let gradient = crate::implicit_gradient(surface, p);
    (crate::implicit_hessian_form(surface, p, d1) + gradient.dot(d2))
        / (gradient.norm() * d1.norm_squared())
}

/// The jet schedule's span-wide bound between samples: how far `|κ_rel|`
/// drifts between adjacent samples, which the tube reads. The witness's
/// and the touch's readings between samples are C2's limb 2
/// ([`crate::analytic_edge_limbs`]'s per-operand limb), not a bound
/// stated here. `None` from [`tangent_span_bounds`] when the (carrier
/// kind, surface kinds) triple is outside the certified lane (the two
/// arms are enumerated on [`tangent_certificate_lane`]). A `None` is a
/// typed refusal at the caller, never a fallback.
#[derive(Clone, Copy, Debug)]
pub struct TangentSpanBounds<T: Real> {
    /// Certified bound on how far `|κ_rel|` can drift between
    /// adjacent samples: `Δstep · sup|dκ/dt|`, from the Gauss map's
    /// `1/arm` Lipschitz bound folded with the constant Hessians.
    pub kappa_drift: T,
    /// A torus or cone operand the circle carrier is off the axis of,
    /// and by how much (`dev`, [`circle_span_bounds`]): there the drift
    /// term has no soundness argument, its `∇³F` term uncharged
    /// (`work/tang/the-off-coaxial-torus-and-cone-drift-bound-has-no-soundness-argument.md`),
    /// so a certificate resting on [`Self::kappa_drift`] reads it
    /// through [`Self::argued_drift`]. One entry per operand, in the
    /// pair's order.
    pub off_axis: [Option<(geom::SurfaceKind, T)>; 2],
}

impl<T: geom_core::Decide> TangentSpanBounds<T> {
    /// [`Self::kappa_drift`] where it has a soundness argument: every
    /// torus or cone operand coaxial with the carrier, its `dev` decided
    /// zero at `band` (`TangentRead::DriftCoaxial`). Otherwise the operand
    /// whose drift is unargued, its defect decided past the band or in
    /// it: neither is a reading of the input, only of where the drift
    /// bound has an argument.
    ///
    /// # Errors
    ///
    /// The off-axis operand's kind.
    pub fn argued_drift(&self, band: geom_core::Band) -> Result<T, geom::SurfaceKind> {
        for (kind, dev) in self.off_axis.into_iter().flatten() {
            match crate::dihedral::decide_reported(
                TangentRead::DriftCoaxial,
                geom_core::Margin::of(dev),
                band,
            ) {
                Ok(geom_core::Decided {
                    sign: geom_core::Sign::Zero,
                    ..
                }) => {}
                _ => return Err(kind),
            }
        }
        Ok(self.kappa_drift)
    }
}

/// **THE certified-lane predicate** (C12.1, one place): is this
/// (carrier kind, surface-kind pair) triple inside the jet
/// certificate's span-bound lane? It has FOUR consumers, and naming
/// all four is what makes the together-by-construction claim checkable:
/// [`tangent_span_bounds`] (which refuses outside it),
/// [`crate::must_carry_over_edge`] (the constructors' gate on what a
/// smooth join stores: outside the lane an all-`Positive` edge answers
/// `UnderDetermined`), the tier-3 must-carry enforcement in
/// `topo::validate` (`TangentNotIntrinsic` is demanded only inside it),
/// and the declared-contact verifier in
/// `topo::boolean::contact_verify` (which gates on it before taking any
/// per-sample verdict). The four read this one predicate, so the set
/// each gates on is one set. It is a set of (carrier kind, surface
/// kinds) triples, and a triple inside it is not thereby certifiable: a
/// torus's meridian against its band is in the lane, and its witness
/// certificate refuses (below). What reads per station cannot see that
/// either: the stations are interior, and the meridian's `κ_rel`
/// vanishes at an end. The lane gates only that intrinsic answer: the rule and
/// tier 3 both read the second order on every definitely-smooth pair,
/// lane or not, and refuse an in-band reading either way. Widening this
/// predicate widens all four at once, which is the property that makes
/// a new surface row (the cone row below) cost nothing downstream.
///
/// Two arms, both closed-form:
/// - **`Line` carriers on `Plane`/`Cylinder`/`EllipticCylinder`/`Sphere`
///   pairs** — the class the C5 table's tangent arms mint: on a cylinder
///   of either kind, a ruling.
/// - **`Circle` carriers on `Plane`/`Cylinder`/`Sphere`/`Torus`/`Cone`
///   pairs** — the class the fillet trimlines mint: the corner ball's
///   contact circles with its edge cylinders, and every rim blend's
///   contact circles with its two supports, which are the elementary
///   surfaces of revolution in full. `Torus` and `Cone` enter the lane
///   HERE and only here: neither a torus nor a cone tangency along a
///   *line* is a configuration this kernel constructs, and the line
///   arm's bounds are left byte-for-byte unchanged so PR 9's
///   certificates do not move.
///
/// **Why a circle admits `Torus` when a line does not**: the
/// configurations this kernel MINTS on a circle carrier — a fillet
/// corner ball against its edge cylinders, a rim blend's torus
/// against its flat face and its pip sphere, a revolve's latitude
/// join — are all **coaxial**: the circle's axis is a common axis of
/// revolution of both surfaces and its centre lies on that axis. The
/// drift bound below is written so that the coaxial configuration
/// makes it exactly zero **by equivariance** (`κ_rel` is an isometry
/// invariant, and a coaxial circle's motion is a symmetry flow of both
/// surfaces).
///
/// **The claim's scope.** Circle tangency between two distinct
/// elementary surfaces of revolution does not force the coaxial
/// configuration (`tests/review_pr12_meridian_probe.rs`): a sphere
/// centred on a torus's spine circle is tangent to the torus along a
/// whole MERIDIAN (minor) circle, whose axis is perpendicular to the
/// torus's. The class is real, it is jet-determinate, and it is INSIDE
/// this lane. Its witness reads C2's limb 2 like any carrier's, and
/// clears; its drift off the torus's axis has no soundness argument
/// ([`TangentSpanBounds::argued_drift`]), so its certificate refuses
/// there, typed, instead of certifying something it has not bounded:
/// **in-lane but uncertifiable**. A blend's section is of this class:
/// where a rounded outline's line link meets an arc link, the cylinder
/// band and the torus band meet G1 along the rolling ball's section,
/// the torus's meridian, and `κ_rel` vanishes where the section meets
/// the cap, so no witness certificate can pass there. The section is a
/// row of both bands' charts, known in advance; the shared row
/// (`crate::row_contact`) is the structural selector that states it,
/// and asks no jet margin of it.
pub fn tangent_certificate_lane<T: Real>(
    carrier: &Curve3<T>,
    s1: &Surface<T>,
    s2: &Surface<T>,
) -> bool {
    let straight = |s: &Surface<T>| {
        matches!(
            s,
            Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Sphere { .. }
        )
    };
    // A spindle sheet is left out: no door mints a tangent edge on one,
    // its pair sections being `intersect::route`'s no-lane row. So is an
    // elliptic cylinder, which turns about no axis.
    let round = |s: &Surface<T>| {
        matches!(
            s,
            Surface::Plane { .. }
                | Surface::Cylinder { .. }
                | Surface::Sphere { .. }
                | Surface::Torus { .. }
                | Surface::Cone { .. }
        )
    };
    match carrier {
        Curve3::Line(_) => straight(s1) && straight(s2),
        Curve3::Circle(..) => round(s1) && round(s2),
        _ => false,
    }
}

/// The span bounds for `carrier` over `[t0, t1]` at the 9-sample
/// schedule (docs on [`TangentSpanBounds`]).
pub fn tangent_span_bounds<T: Real>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
) -> Option<TangentSpanBounds<T>> {
    let step = (t1 - t0) / T::integer(crate::certify::CERT_SAMPLES - 1);
    tangent_step_bounds(s1, s2, carrier, step)
}

/// [`tangent_span_bounds`] for samples `step` apart in `carrier`'s
/// parameter: no bound reads the span's ends, only how far apart the
/// samples it stands between are (a closed rim's walk reads its phases
/// at a step of its own).
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub(crate) fn tangent_step_bounds<T: Real>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    carrier: &Curve3<T>,
    step: T,
) -> Option<TangentSpanBounds<T>> {
    if !tangent_certificate_lane(carrier, s1, s2) {
        return None;
    }
    if let Curve3::Circle(circle) = carrier {
        let f = circle.frame();
        return circle_span_bounds(
            s1,
            s2,
            f.origin(),
            f.axis_unit(),
            circle.radius(),
            f.u_ref(),
            step,
        );
    }
    let dir = carrier.as_line()?.dir;
    // Per surface, `sup |dκ/dt|`.
    //
    // The drift factor 8·|dir|/r² per curved surface: κ = d̂ᵀHd̂/|∇F|
    // with H CONSTANT in the lane (|H| ≤ 1/r); the transverse
    // direction turns no faster than the Gauss map, |dd̂/dt| ≤
    // |dir|/arm, and |∇F| = ρ/r stays within a factor 2 of 1 for any
    // point the residual schedule can accept (ε ≪ r), so arm ≥ r/2.
    // Product+quotient rule: 2·(1/r)·(2|dir|/r) for the numerator's
    // turn plus (1/(r/2))·(4|dir|/r) for the denominator's drift —
    // ≤ 8|dir|/r² total, taken per surface and summed by the caller.
    let drift_of = |s: &Surface<T>| -> Option<T> {
        let eight = T::from_f64(8.0);
        match *s {
            Surface::Plane { .. } => Some(T::zero()),
            Surface::Sphere { radius, .. } => Some(eight * dir.get().norm() / radius.get().powi(2)),
            Surface::Cylinder { frame, radius, .. } => {
                let axis = frame.axis();
                let d_ax = dir.get().dot(axis);
                let d_perp2 = dir.get().norm_squared() - d_ax.powi(2);
                // Only the axis-TRANSVERSE component turns the Gauss
                // map or moves ρ: a ruling (the C5 tangent-arm mint)
                // has exactly zero drift, and the bound says so.
                Some(eight * d_perp2.max(T::zero()).sqrt() / radius.get().powi(2))
            }
            // The circular accounting at the section's sharpest radius
            // `ρ = m²/far`, and the section's own bend changing along it:
            // `κ = ab/g³`, `g² = a²sin²u + b²cos²u`, so
            // `|dκ/ds| = 3ab|a² − b²||sin u cos u|/g⁶`. With `w` the
            // least `√|a² − b²|/m` times the sine from the sharp end,
            // that is at most `(3/ρ²)·w/(1 + w²)³ ≤ 0.78/ρ²`, taken twice
            // for a point beside the wall. A ruling has none.
            Surface::EllipticCylinder { frame, section } => {
                let axis = frame.axis();
                let d_ax = dir.get().dot(axis);
                let across = (dir.get().norm_squared() - d_ax.powi(2))
                    .max(T::zero())
                    .sqrt();
                let bending = T::from_f64(2.0);
                Some(across * (eight + bending) / section.sharpest().powi(2))
            }
            // No closed second-fundamental-form bound for a spline
            // stand-in, so no tangent span bound — `Approx` declines
            // with the rest, and the caller keeps its own door.
            Surface::Cone { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    };
    Some(TangentSpanBounds {
        kappa_drift: step * (drift_of(s1)? + drift_of(s2)?),
        off_axis: [None, None],
    })
}

/// The component of `x` orthogonal to `a`.
fn perp<T: Real>(x: Vec3<T>, a: UnitVec3<T>) -> Vec3<T> {
    let a = a.get();
    x - a * x.dot(a)
}

/// `√(p² + q²)` — the amplitude of the harmonic `p·cos t + q·sin t`.
fn amp<T: Real>(p: T, q: T) -> T {
    (p.powi(2) + q.powi(2)).sqrt()
}

/// The **circle arm** of [`tangent_span_bounds`] (docs on
/// [`tangent_certificate_lane`]), for the carrier
/// `C(t) = c₀ + (û·cos t + v̂·sin t)·R_c`, `v̂ = axis × û`.
///
/// **`kappa_drift`**: `κ_rel` is an isometry invariant, so it is
/// CONSTANT along any carrier motion that is a symmetry flow of both
/// surfaces (the equivariance principle, applied rather than
/// assumed). Per surface we measure `dev`, the sup over the span of
/// how far the carrier's velocity departs from that surface's
/// Killing field — rotation about its axis (through its axis point)
/// for sphere/cylinder/torus/cone, plus free translation along the axis
/// for a cylinder, everything for a plane — and reuse the line arm's
/// `8·(motion)/r²` accounting with `dev` in place of the motion.
/// Coaxial ⇒ `dev = 0` ⇒ zero drift, EXACTLY. Off the axis of a torus
/// or a cone the accounting has no argument (its Hessian is not
/// constant), so that operand's `dev` rides the bounds as
/// [`TangentSpanBounds::off_axis`].
fn circle_span_bounds<T: Real>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    center: Point3<T>,
    axis: UnitVec3<T>,
    radius: T,
    u_ref: Vec3<T>,
    step: T,
) -> Option<TangentSpanBounds<T>> {
    let u = u_ref;
    let v = axis.get().cross(u_ref);
    let rc = radius;
    let two = T::from_f64(2.0);
    let eight = T::from_f64(8.0);
    // The Killing-field deviation for rotation about `a` through `o`,
    // optionally quotienting the free translation along `a`.
    //
    // **Both angular directions**: rotation about an axis is a
    // one-parameter group, so `−a·(p − o)` is as much a Killing field of
    // the surface as `+a·(p − o)` is — a carrier circle traversed
    // CLOCKWISE about a cylinder's stored axis is the same coaxial
    // configuration as one traversed counterclockwise, and only the sign
    // of the stored `axis` field differs. Both are valid bounds, so the
    // smaller is taken, and the coaxial configuration yields EXACTLY
    // zero either way round.
    let dev_rot = |a: UnitVec3<T>, o: Point3<T>, slide: bool| -> T {
        let fix = |x: Vec3<T>| if slide { perp(x, a) } else { x };
        let a = a.get();
        let dev = |s: T| -> T {
            let d0 = fix(a.cross(center - o) * s);
            let d1 = fix(v - a.cross(u) * s);
            let d2 = fix(u + a.cross(v) * s);
            d0.norm() + rc * (d1.norm() + d2.norm())
        };
        dev(T::one()).min(dev(-T::one())).min(rc)
    };
    // Per surface: the drift, and the `dev` of an operand whose drift
    // has no argument off its axis.
    let bounds_of = |s: &Surface<T>| -> Option<(T, Option<T>)> {
        match *s {
            // A plane's Hessian is zero: it contributes no curvature
            // drift at all.
            Surface::Plane { .. } => Some((T::zero(), None)),
            Surface::Sphere {
                frame: carrier_frame,
                radius: r,
                ..
            } => {
                // A sphere is invariant under EVERY rotation about its
                // centre, so the honest Killing field is the one about
                // the CIRCLE's axis through the sphere centre: the
                // frame terms cancel identically (`v̂ = a × û`), and
                // `dev` collapses to the distance from the sphere
                // centre to the circle's axis line — exactly the
                // coaxiality defect.
                let drift = eight * dev_rot(axis, carrier_frame.origin(), false) / r.get().powi(2);
                Some((drift, None))
            }
            Surface::Cylinder {
                frame, radius: r, ..
            } => {
                let drift =
                    eight * dev_rot(frame.axis_unit(), frame.origin(), true) / r.get().powi(2);
                Some((drift, None))
            }
            Surface::Torus { frame, ring, .. } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                // The torus Hessian is not bounded by 1/r_minor alone:
                // the major-direction term adds `|d|/|w| ≤ r/(R − r)`,
                // so the effective radius is `r·(R − r)/R`.
                let r_eff = minor_radius * (major_radius - minor_radius) / major_radius;
                let dev = dev_rot(frame.axis_unit(), frame.origin(), false);
                Some((eight * dev / r_eff.powi(2), Some(dev)))
            }
            // A cone is invariant under rotation about its axis through
            // its APEX and under nothing else — no free translation, so
            // the slide quotient is off. Its curvature lever arm is the
            // carrier's least distance from the axis,
            // `√(g₀ − A₁ − A₂)` for `g = |w|²`'s harmonic amplitudes,
            // `R_c` on a coaxial carrier.
            Surface::Cone { frame, .. } => {
                let (apex, a) = (frame.origin(), frame.axis_unit());
                let e = perp(center - apex, a);
                let up = perp(u, a);
                let vp = perp(v, a);
                let g1 = two * rc * amp(e.dot(up), e.dot(vp));
                let g2 =
                    rc.powi(2) * amp((up.norm_squared() - vp.norm_squared()) / two, up.dot(vp));
                let g0 =
                    e.norm_squared() + rc.powi(2) * (up.norm_squared() + vp.norm_squared()) / two;
                let g_lo = (g0 - g1 - g2).max(T::zero()).sqrt();
                let dev = dev_rot(a, apex, false);
                Some((eight * dev / g_lo.powi(2), Some(dev)))
            }
            // No closed form for the spline stand-in or the description
            // behind it.
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    };
    let (da, off_a) = bounds_of(s1)?;
    let (db, off_b) = bounds_of(s2)?;
    Some(TangentSpanBounds {
        kappa_drift: step * (da + db),
        off_axis: [off_a.map(|d| (s1.kind(), d)), off_b.map(|d| (s2.kind(), d))],
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod elliptic_rows {
    use super::tangent_step_bounds;
    use geom::{Curve3, Frame, SectionAxes, Surface};
    use geom_core::{Point3, Tol, Vec3};

    /// **An elliptic wall's drift holds the section's changing bend beside
    /// the circular accounting**: `8/ρ²` at the sharpest radius `ρ` and
    /// twice the greatest rate the section's curvature changes at, read
    /// densely round it. A ruling drifts none.
    ///
    /// Mutant: the changing bend dropped.
    #[test]
    fn the_drift_bound_holds_the_sections_changing_bend() {
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let flat = Surface::Plane {
            frame: Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
        };
        for (a, b) in [(1.0, 10.0), (10.0, 1.0), (2.0, 1.25)] {
            let wall = Surface::EllipticCylinder {
                frame,
                section: SectionAxes::fixture(a, b, Tol::witness()),
            };
            let of = |dir| {
                let line = Curve3::line(Point3::origin(), dir);
                tangent_step_bounds(&flat, &wall, &line, 1.0)
                    .expect("a line on a plane and a wall")
                    .kappa_drift
            };
            assert_eq!(of(geom_core::UnitVec3::exact_z()), 0.0);
            let speed = |u: f64| (a * u.sin()).hypot(b * u.cos());
            let bend = |u: f64| a * b / speed(u).powi(3);
            let step = 1e-6;
            let rate = (0..20_000)
                .map(|i| f64::from(i) * core::f64::consts::TAU / 20_000.0)
                .map(|u| ((bend(u + step) - bend(u)) / (step * speed(u))).abs())
                .fold(0.0, f64::max);
            let sharpest = a.min(b).powi(2) / a.max(b);
            let want = 8.0 / sharpest.powi(2) + 2.0 * rate;
            let got = of(geom_core::UnitVec3::exact_x());
            assert!(got >= want, "({a}, {b}): {got} under {want}");
        }
    }
}
