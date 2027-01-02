//! Certified enclosures for the SSI certificate and the exhaustiveness
//! subdivision — **certification arithmetic only** (M5 PR 7, C2.2/C2.3, C3).
//!
//! Everything the SSI *proof* obligations need is transcendental-free
//! (C9's whole argument), so it is computed here in
//! [`Interval`]: outward-rounded, always compiled, no feature gate,
//! no LGPL. Nothing in this module evaluates at a `Real` scalar and
//! nothing in it decides — it produces enclosures which the named
//! trileans upstairs classify. A cone is no exception: it stores its
//! slope, and its sine and cosine are read from that by a square root
//! (`implicit::cone_sin_cos`).
//!
//! # What lives here
//!
//! - [`Box3`] — an axis-aligned enclosure box in ℝ³, the exhaustiveness
//!   cell and the uniqueness tube's link.
//! - [`implicit_enclosure`] — `f(B)` for an analytic surface over a
//!   box: **exclusion** when the enclosure excludes 0.
//! - [`implicit_sign_enclosure`] — an enclosure of a function with
//!   `f`'s sign over a box, which exclusion reads: `f(B)` itself, or on
//!   a cone box off its gate the double cone's quadric.
//! - [`implicit_gradient_enclosure`] — `∇f(B)`, the input to the
//!   transversality/graph enclosure.
//! - [`graph_quantity`] — limb 3's graph quantity over a box, which
//!   carries the graph half of the uniqueness-tube argument: if its
//!   enclosure excludes zero then the solution set inside the box is a
//!   **graph over the `e` axis**: at most one solution on each slice
//!   `e·x = const`, no branch, no loop. It is `(∇f₁ × ∇f₂)·e` with the
//!   two gradients at independent points of the box ([`graph_margin`]),
//!   and at one point where both forms are quadratic. A second arc
//!   beside the first along `e` is a graph too; that it is absent is
//!   `super::one_arc`'s proof. Straddling zero at every rung
//!   escalates: a genuine sliver (F6), or a box the cover's halving
//!   stopped short of.
//! - [`NurbsBoxes`] — the same three readings for a NURBS chart,
//!   assembled from control-net hulls: the rational surface's point box
//!   is the *Cartesian* control hull over a span cell (positive weights
//!   ⇒ convex combination), and the derivative box comes from the
//!   quotient bound `S_u = N_u/W²` (`geom_core::spline::derivative`),
//!   over each cell cut to the rectangle's part of it, all in
//!   certification arithmetic.
//!
//! # Soundness posture
//!
//! Every function is **conservative or refused**: a widened enclosure
//! costs a refusal, never a wrong answer, and any structural surprise
//! (unsupported kind, malformed net, zero-touching divisor) yields
//! [`Interval::refused`], which fails every downstream test. An
//! enclosure is narrowed only by meeting it with another enclosure of
//! the same quantity (the torus's and the cone's mean-value and direct
//! forms of one `g`). A branch on a value refuses (the torus's `A` not
//! shown positive, a cone box off its gate) or picks between spellings
//! of one function on a decided sign: the cone's `|h|` as `σh` where
//! `h`'s enclosure excludes zero, and the quadric for the elevation
//! where only the sign is read.
//!
//! # The M6-2 seam: generic scalars in, enclosures out
//!
//! [`Box3`] is a **certification object** — its fields are the
//! [`Interval`] enclosures every lane scalar crosses into, whatever
//! scalar the caller evaluates at, so there is no "`Box3<T>`" to
//! want. What M6-2 lifted is the **seam**: every
//! constructor and entry point here now takes the caller's own scalar
//! and crosses into certification arithmetic through its bracket
//! ([`geom_core::Bounds`]), instead of demanding `f64` operands and
//! walling the whole certificate off the interval lane (M5-LOG PR 9c
//! deviation 2). One entry point also takes plain `f64`:
//! `chart_transverse_margin` receives the pcurve's tangent as a
//! `(tx, ty, tn)` triple its caller selected on its own scalar — a
//! direction, which is structure in C6's `f64` lane, not an enclosure.
//!
//! The bound is the sole bound [`geom_core::CertifiedBounds`] — the pair
//! of bracket doors, named, so certification code that reads both writes
//! one bound rather than a compound one. Nothing here DECIDES; the
//! discipline's compound-`Bounds` rule is about a parameter that decides
//! *and* brackets, and this file has no decide half. An operand enters
//! as `[lo, hi]` and every
//! subsequent operation is certification arithmetic, so a widened operand widens
//! the enclosure — which can only cost a refusal. At `f64` the bracket
//! is the value, so this lane's numbers are what they were, up to the
//! ring's outward rounding of the pad itself.

use core::cell::{OnceCell, RefCell};
use std::borrow::Cow;
use std::rc::Rc;

use geom::{NurbsSurface, Surface, SurfaceWindow};
use geom_core::Bounds;
use geom_core::canonical_form::{ConeShape, Unweighted, cone, cone_axial, torus_by_centre};
use geom_core::interval::certification::Certification;
use geom_core::interval::{
    certified_hi, certified_lo, cross, div_down, dot, max_bound, min_bound, norm_sq, norm_sup,
};
use geom_core::spline::algebra::certainly_positive;
use geom_core::spline::{
    AxisCut, CellAxis, CellBlock, CellFirstQuotients, CellPointNet, CellSecondNet, IntervalPieces,
    KnotVector, Knots, ParamRange, QuotientPiece, RingRefinement, Span, TensorNet,
    basis::basis_funs_in, cell_first_quotients, cell_point_net, cell_second_net,
};
use geom_core::{CertifiedBounds, CertifiedEnclosure, Ends, Interval, Point3, SupSpeed, Vec3};

use super::node::AboutMiddle;
use super::residual::OverBox;
use super::{ChartAxis, ChartSpeedRefusal, SsiError, TubeDegeneracy};

/// An axis-aligned enclosure box in ℝ³.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Box3 {
    /// The x extent.
    pub x: Interval,
    /// The y extent.
    pub y: Interval,
    /// The z extent.
    pub z: Interval,
}

impl Box3 {
    /// Whether every axis of the box is certified.
    pub(crate) fn is_certified(self) -> bool {
        self.x.is_certified() && self.y.is_certified() && self.z.is_certified()
    }

    /// **The box's centre, and how far every point of it may stand from
    /// that centre**, in metres: the centre put on the world's grid about
    /// `grid` ([`super::pose::Anchor::snapped`], the write-back rule; the
    /// world's own anchor moves nothing), and its distances to the box's
    /// ends along each axis summed, each rounded up, which bounds the
    /// half-diagonal. A spline witness's point and pad (`pair_section`'s
    /// plane × spline bracket, the pair lane's branch witness). `None`
    /// where a side is not certified (a refused enclosure can carry point
    /// ends, which would read a near-zero reach), the centre lies outside
    /// the anchor's reach, or the reach is not finite.
    pub(crate) fn centre_and_reach_on(
        self,
        grid: super::pose::Anchor,
    ) -> Option<(Point3<f64>, f64)> {
        let (x, y, z) = (self.x.ends()?, self.y.ends()?, self.z.ends()?);
        let centre = |x: Ends| geom::mid_param(x.lo(), x.hi());
        let q = grid.snapped(Point3::new(centre(x), centre(y), centre(z)))?;
        let half = |x: Ends, c: f64| (x.hi() - c).max(c - x.lo()).next_up();
        let reach = (half(x, q.x) + half(y, q.y) + half(z, q.z)).next_up();
        reach.is_finite().then_some((q, reach))
    }

    /// The box `[cx−r, cx+r] × …` around `c` — the caller's scalar
    /// crosses into certification arithmetic here (module docs' seam).
    pub(crate) fn around<T: CertifiedBounds>(c: Point3<T>, r: T) -> Self {
        let g = pad_interval(r);
        Self {
            x: Interval::from_certified(c.x) + g,
            y: Interval::from_certified(c.y) + g,
            z: Interval::from_certified(c.z) + g,
        }
    }

    /// The box a point's coordinates are certified in.
    pub(crate) fn point_of<T: CertifiedBounds>(p: Point3<T>) -> Self {
        Self {
            x: Interval::from_certified(p.x),
            y: Interval::from_certified(p.y),
            z: Interval::from_certified(p.z),
        }
    }

    /// The box spanned by two corners (componentwise hull).
    pub(crate) fn between<T: CertifiedBounds>(a: Point3<T>, b: Point3<T>) -> Self {
        Self {
            x: Interval::hull(Interval::from_certified(a.x), Interval::from_certified(b.x)),
            y: Interval::hull(Interval::from_certified(a.y), Interval::from_certified(b.y)),
            z: Interval::hull(Interval::from_certified(a.z), Interval::from_certified(b.z)),
        }
    }

    /// Componentwise hull.
    pub(crate) fn hull(self, o: Self) -> Self {
        Self {
            x: Interval::hull(self.x, o.x),
            y: Interval::hull(self.y, o.y),
            z: Interval::hull(self.z, o.z),
        }
    }

    /// The componentwise meet of two enclosures of the same set:
    /// [`Certification::meet`] per axis, so a refused side, or two sides
    /// sharing no point, refuses that axis rather than keeping either.
    pub(crate) fn meet_enclosure(self, o: Self) -> Self {
        Self {
            x: self.x.meet(o.x),
            y: self.y.meet(o.y),
            z: self.z.meet(o.z),
        }
    }

    /// The componentwise meet of two enclosures of the same set where
    /// both sides are certified, the certified side where only one is,
    /// and a refusal where neither is ([`Certification::meet_sound`]).
    pub(crate) fn meet_sound(self, o: Self) -> Self {
        Self {
            x: Certification::meet_sound(self.x, o.x),
            y: Certification::meet_sound(self.y, o.y),
            z: Certification::meet_sound(self.z, o.z),
        }
    }

    /// The componentwise intersection where it has interior on every
    /// axis, `None` where it has none or a side is refused.
    pub(crate) fn intersection(self, o: Self) -> Option<Self> {
        let side = |a: Interval, b: Interval| {
            let (a, b) = (a.ends()?, b.ends()?);
            let (lo, hi) = (a.lo().max(b.lo()), a.hi().min(b.hi()));
            (lo < hi).then(|| Interval::from_bounds(lo, hi))
        };
        Some(Self {
            x: side(self.x, o.x)?,
            y: side(self.y, o.y)?,
            z: side(self.z, o.z)?,
        })
    }

    /// Grow every side by `r` (the certified tube radius).
    pub(crate) fn pad<T: CertifiedBounds>(self, r: T) -> Self {
        let g = pad_interval(r);
        Self {
            x: self.x + g,
            y: self.y + g,
            z: self.z + g,
        }
    }

    /// Whether the two boxes definitely do **not** meet — the
    /// exclusion test for the ℝ⁴ image-separation lane. A refusal is
    /// never disjoint (a refusal excludes nothing).
    pub(crate) fn definitely_disjoint(self, o: Self) -> bool {
        let sep = |a: Interval, b: Interval| {
            a.ends()
                .zip(b.ends())
                .is_some_and(|(a, b)| a.hi() < b.lo() || b.hi() < a.lo())
        };
        sep(self.x, o.x) || sep(self.y, o.y) || sep(self.z, o.z)
    }

    /// Whether `self` and `o` may share a point: not where a side of the one
    /// ends before the other's begins. A refusal may share one with anything.
    pub(crate) fn touches(self, o: Self) -> bool {
        let apart = |a: Interval, b: Interval| {
            a.ends()
                .zip(b.ends())
                .is_some_and(|(a, b)| a.hi() < b.lo() || b.hi() < a.lo())
        };
        !(apart(self.x, o.x) || apart(self.y, o.y) || apart(self.z, o.z))
    }

    /// Whether `self` is contained in `o` — the "accounted" test.
    /// A refusal contains nothing and is contained in nothing.
    pub(crate) fn contained_in(self, o: Self) -> bool {
        let inside = |a: Interval, b: Interval| {
            a.ends()
                .zip(b.ends())
                .is_some_and(|(a, b)| b.lo() <= a.lo() && a.hi() <= b.hi())
        };
        inside(self.x, o.x) && inside(self.y, o.y) && inside(self.z, o.z)
    }

    /// The largest side length (the cell's size, for the floor test);
    /// `NaN` when any side is refused, so a refused axis fails the floor
    /// test rather than dropping out of it.
    pub(crate) fn width(self) -> f64 {
        [self.y.width(), self.z.width()]
            .into_iter()
            .fold(self.x.width(), max_bound)
    }

    /// The center as an f64 point (a marcher seed, never a claim).
    ///
    /// A refused axis has no center, and this says so with `NaN`
    /// rather than with the midpoint of a bracket that stands for
    /// nothing: the refusal is asked by name because interval arithmetic keeps
    /// its refusal in the decoration and a refused axis carries
    /// ordinary endpoints.
    pub(crate) fn center(self) -> Point3<f64> {
        let mid = |i: Interval| {
            i.ends()
                .map_or(f64::NAN, |i| geom::mid_param(i.lo(), i.hi()))
        };
        Point3::new(mid(self.x), mid(self.y), mid(self.z))
    }

    /// Split along the widest axis (fixed tie-break: x, then y, then z
    /// — D9), returning the two halves in ascending order.
    pub(crate) fn split(self) -> (Self, Self) {
        let (wx, wy, wz) = (self.x.width(), self.y.width(), self.z.width());
        // A half of a refused axis is refused. `from_bounds` mints
        // a fresh `Com` out of whatever endpoints it is handed, so
        // re-minting a refused axis through it would launder the
        // refusal away — which is what the certified door exists to
        // prevent.
        let half = |i: Interval| {
            let Some(i) = i.ends() else {
                return (Interval::refused(), Interval::refused());
            };
            let m = geom::mid_param(i.lo(), i.hi());
            (
                Interval::from_bounds(i.lo(), m),
                Interval::from_bounds(m, i.hi()),
            )
        };
        if wx >= wy && wx >= wz {
            let (a, b) = half(self.x);
            (Self { x: a, ..self }, Self { x: b, ..self })
        } else if wy >= wz {
            let (a, b) = half(self.y);
            (Self { y: a, ..self }, Self { y: b, ..self })
        } else {
            let (a, b) = half(self.z);
            (Self { z: a, ..self }, Self { z: b, ..self })
        }
    }
}

/// A symmetric pad of magnitude `r` — `[−r⁺, r⁺]` taken at the
/// bracket's UPPER end, because a pad is a widening and the sound
/// direction for a widening is the largest value the operand could
/// stand for.
///
/// An operand that cannot certify is refused at the door and yields
/// a refusal here; a bracket whose upper end is negative is admitted by the
/// door and yields a refusal at [`Interval::from_bounds`] (`−hi ≤ hi`
/// fails). Either way the pad fails every downstream test rather than
/// shrinking a box, and the two refusals stay distinct because only one
/// of them is about the operand's right to certify anything. Stated
/// precisely because the weaker claim is the true one: a bracket that
/// merely STRADDLES zero has `hi ≥ 0` and pads by its upper end, which
/// is sound — it is only an entirely-negative radius that is refused.
fn pad_interval<T: CertifiedEnclosure>(r: T) -> Interval {
    match r.certified_bracket() {
        Some(r) => Interval::from_bounds(-r.hi(), r.hi()),
        None => Interval::refused(),
    }
}

pub(super) fn constv<T: CertifiedBounds>(v: Vec3<T>) -> [Interval; 3] {
    [
        Interval::from_certified(v.x),
        Interval::from_certified(v.y),
        Interval::from_certified(v.z),
    ]
}

pub(super) fn subp<T: CertifiedBounds>(b: Box3, p: Point3<T>) -> [Interval; 3] {
    [
        b.x - Interval::from_certified(p.x),
        b.y - Interval::from_certified(p.y),
        b.z - Interval::from_certified(p.z),
    ]
}

/// The enclosure over `b` of each kind's implicit residual in metres.
///
/// On the plane, sphere and cylinder that is the linearized residual
/// itself ([`crate::implicit::implicit_residual`]), a ring expression.
/// The cylinder's is read through its radial vector `w = q − â(q·â)`,
/// whose two terms share `q`, so its box enclosure is also met with the
/// mean-value form ([`Radial`]). On the torus it is the root-free
/// `g = F/(4rA)` ([`Quartic`]): the quartic `F = A² − 4R²ρ²` over `4r`
/// times `A = |q|² + R² − r²`, which shares the meters residual's zero
/// set and sign and agrees with it to first order at the surface. Its box
/// enclosure is the mean-value form
/// ([`mean_value_met`]): the direct form treats `A²` and `4R²ρ²` as
/// independent and is about `2R/r` wider. Refused where `A`'s enclosure
/// is not positive (a spindle or horn torus near its axis). On the cone
/// it is the double cone's elevation `g = ρ cos α − |a|`, `a` the axial
/// part ([`Elevation`]), limb 1's own residual, enclosed the torus's way and
/// refused off [`Elevation`]'s gate (a box reaching the axis or the
/// apex's plane). [`Surface::Nurbs`] has no implicit form at all.
///
/// On an elliptic cylinder it is the quadratic form `(m/2)(x²/a² + y²/b² − 1)`,
/// `m` the lesser semi-axis ([`Oval`]), enclosed as the cylinder's is. Its
/// slope on the wall runs from `m/M` to one, `M` the greater, so it reads a
/// point's distance from the wall short by up to that factor, and a margin
/// levered on its gradient short likewise: **a floor in metres, and never a
/// ceiling**. A reader that decides a point *on* the wall takes
/// [`implicit_reach`] instead.
pub(crate) fn implicit_enclosure<T: CertifiedBounds>(surface: &Surface<T>, b: Box3) -> Interval {
    let two = Interval::point(2.0);
    match *surface {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            dot(&subp(b, origin), &constv(normal))
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            // `sqr`, never `r * r`: the radius enclosure is one
            // operand, and squaring it as two independent ones widens
            // it (the interval-square rule). One crossing, bound once,
            // for the same reason.
            let r = Interval::from_certified(radius.get());
            (norm_sq(&subp(b, center)) - r.sqr()) / (two * r)
        }
        Surface::Cylinder { frame, radius, .. } => {
            let at = |b: Box3| Radial::over(b, frame.origin(), frame.axis(), radius.get());
            mean_value_met(b, &at(b), |mid| Some(at(mid)))
        }
        Surface::EllipticCylinder { frame, section } => {
            let at = |b: Box3| Oval::over(b, frame, section);
            mean_value_met(b, &at(b), |mid| Some(at(mid)))
        }
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis());
            let at = |b: Box3| Quartic::over(b, center, axis, major_radius, minor_radius);
            mean_value_met(b, &at(b), |mid| Some(at(mid)))
        }
        Surface::Cone(cone) => ConeReading::over(b, &HeldCone::of(&cone))
            .elevation()
            .unwrap_or_else(Interval::refused),
        // `Approx` with the no-enclosure group: the implicit forms this
        // module encloses do not exist for a spline stand-in. A
        // spheroid's form has no enclosure yet.
        Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => Interval::refused(),
    }
}

/// **A bound from above, in metres, on how far `b` reaches from
/// `surface`** beside it: [`implicit_enclosure`]'s magnitude, and an
/// elliptic cylinder's times the ratio of its semi-axes, by which that form
/// reads a distance short at the most. `None` where the enclosure refuses.
pub(crate) fn implicit_reach<T: CertifiedBounds>(surface: &Surface<T>, b: Box3) -> Option<f64> {
    let value = implicit_enclosure(surface, b);
    let value = match *surface {
        Surface::EllipticCylinder { section, .. } => {
            value * Interval::from_certified(section.greatest())
                / Interval::from_certified(section.least())
        }
        _ => value,
    };
    value.ends().map(Ends::mag)
}

/// An enclosure over `b` of a function with the sign of `surface`'s
/// implicit form at every point: [`implicit_enclosure`]'s own, and on a
/// cone box off [`Elevation`]'s gate the quadric
/// `Q = cos²α·ρ² − a²`, whose sign is the double cone's exactly
/// (`Q = g·(ρ cos α + |a|)`, the second factor positive off the
/// apex, where both vanish). A reader of the sign alone, an exclusion,
/// reads this one: refused on a box straddling the apex's plane, the
/// elevation would hold a cell far from the cone unexcluded at every
/// depth.
pub(crate) fn implicit_sign_enclosure<T: CertifiedBounds>(
    surface: &Surface<T>,
    b: Box3,
) -> Interval {
    match *surface {
        Surface::Cone(cone) => match ConeReading::over(b, &HeldCone::of(&cone)) {
            ConeReading::Gated(g) => g,
            ConeReading::Off(parts) => parts.quadric(),
        },
        _ => implicit_enclosure(surface, b),
    }
}

/// `h = q·â` and the radial vector `w = q − âh` of an enclosed `q`
/// about an enclosed axis: the box twin of
/// [`crate::implicit::axial_radial`], in the same order, though in
/// certification arithmetic rather than bit-identical to it.
///
/// `|w|²` is read from the radial vector itself, never as
/// `|q|² − (q·â)²`: that identity is exact in ℝ and catastrophic in
/// interval arithmetic, since the two terms share `q` and subtracting
/// them as independent operands adds twice the axial square to the
/// width. On a box straddling `z ≈ 1` that is a width of ~0.8 m² where
/// the true width is zero, which, divided by `2r` for a thin cylinder,
/// makes the enclosure so wide it can never exclude anything, and the
/// exhaustiveness subdivision then refines the entire box to the
/// floor. Forming `w` first keeps that cancellation out of `|w|²`.
/// Each component of `w` still subtracts two terms that share `q`, so it
/// reads wider than its range: along an axis-aligned surface's axis it
/// reads twice the box's width where the true range is zero.
fn axial_split(q: &[Interval; 3], a: &[Interval; 3]) -> (Interval, [Interval; 3]) {
    let h = dot(q, a);
    (h, [q[0] - a[0] * h, q[1] - a[1] * h, q[2] - a[2] * h])
}

/// A form's value and gradient over a box, as [`mean_value_met`] reads
/// them.
trait MeanValue {
    fn residual(&self) -> Interval;
    fn gradient(&self) -> [Interval; 3];
}

/// `f(b)` by the mean-value form about `b`'s centre, met with the
/// direct form: `f(c) + ∇f(b)·(b − c)`, with `over` the form over `b`
/// and `at` the form over the centre's point box. Sound where `f` is
/// C¹ over `b`, which each form's own refusals secure: a form's gradient
/// refuses wherever its residual does, so the mean-value form never
/// stands alone where the direct form refused for want of C¹. Where one
/// of the two refuses, the other stands alone
/// ([`Certification::meet_sound`]).
fn mean_value_met<F: MeanValue>(b: Box3, over: &F, at: impl FnOnce(Box3) -> Option<F>) -> Interval {
    debug_assert!(
        over.residual().is_certified() || !over.gradient().iter().all(|g| g.is_certified()),
        "a form's gradient certifies over {b:?} where its residual refuses"
    );
    let about = Centred::of(b);
    let mean = at(about.mid).map_or_else(Interval::refused, |centre| {
        centre.residual() + dot(&over.gradient(), &about.d)
    });
    Certification::meet_sound(over.residual(), mean)
}

/// The cylinder's form `(|w|² − r²)/2r` over a box, `w = q − â(q·â)` the
/// radial vector of `q = p − origin` ([`axial_split`]), and its gradient
/// `J·q` ([`Hessian::axial`]).
struct Radial {
    w: [Interval; 3],
    q: [Interval; 3],
    hessian: Hessian,
    r: Interval,
}

impl Radial {
    fn over<T: CertifiedBounds>(b: Box3, origin: Point3<T>, axis: Vec3<T>, radius: T) -> Self {
        let q = subp(b, origin);
        let (_, w) = axial_split(&q, &constv(axis));
        Self {
            w,
            q,
            hessian: Hessian::axial(axis, radius),
            r: Interval::from_certified(radius),
        }
    }
}

impl MeanValue for Radial {
    fn residual(&self) -> Interval {
        let two = Interval::point(2.0);
        (norm_sq(&self.w) - self.r.sqr()) / (two * self.r)
    }

    fn gradient(&self) -> [Interval; 3] {
        self.hessian.apply(&self.q)
    }
}

/// The elliptic cylinder's form `(m/2)(x²/a² + y²/b² − 1)` over a box,
/// `x` and `y` the offset `q = p − origin` read along the frame's `u_ref`
/// and `v_ref` and `m` the lesser semi-axis, and its gradient `J·q`
/// ([`Hessian::oval`]). The form is stated in the two stored directions
/// themselves, so it is exact whatever their rounding.
struct Oval {
    q: [Interval; 3],
    hessian: Hessian,
    m: Interval,
}

impl Oval {
    fn over<T: CertifiedBounds>(
        b: Box3,
        frame: geom::Frame<T>,
        section: geom::SectionAxes<T>,
    ) -> Self {
        Self {
            q: subp(b, frame.origin()),
            hessian: Hessian::oval(frame, section),
            m: Interval::from_certified(section.least()),
        }
    }
}

impl MeanValue for Oval {
    fn residual(&self) -> Interval {
        (self.hessian.form(&self.q) - self.m) / Interval::point(2.0)
    }

    fn gradient(&self) -> [Interval; 3] {
        self.hessian.apply(&self.q)
    }
}

/// **A box about its centre**: the centre's point box, and the box's
/// offsets from it, which a centred form multiplies its slopes by.
struct Centred {
    mid: Box3,
    d: [Interval; 3],
}

impl Centred {
    fn of(b: Box3) -> Self {
        let c = b.center();
        let mid = Box3::between(c, c);
        Self {
            mid,
            d: [b.x - mid.x, b.y - mid.y, b.z - mid.z],
        }
    }
}

/// The enclosure over `b` of the gradient of [`implicit_enclosure`]'s
/// own function, which Krawczyk's test (`super::one_arc`) reads as its
/// Jacobian: [`crate::implicit::implicit_gradient`] on the plane, sphere
/// and cylinder, `∇g` on the torus ([`Quartic::gradient`]) and the cone
/// ([`Elevation::gradient`]), unit on the surface in every case but an
/// elliptic cylinder's ([`Oval`]), at most unit there. Same
/// kind coverage, and the same refusals, as [`implicit_enclosure`].
pub(crate) fn implicit_gradient_enclosure<T: CertifiedBounds>(
    surface: &Surface<T>,
    b: Box3,
) -> [Interval; 3] {
    let refused = [Interval::refused(); 3];
    match *surface {
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            constv(normal)
        }
        // A quadratic form about its centre or axis point: `∇f = J·q`,
        // its Hessian against the offset ([`Hessian`]).
        Surface::Sphere { frame, radius, .. } => {
            Hessian::scaled(radius.get()).apply(&subp(b, frame.origin()))
        }
        Surface::Cylinder { frame, radius, .. } => {
            Radial::over(b, frame.origin(), frame.axis(), radius.get()).gradient()
        }
        Surface::EllipticCylinder { frame, section } => Oval::over(b, frame, section).gradient(),
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis());
            Quartic::over(b, center, axis, major_radius, minor_radius).gradient()
        }
        Surface::Cone(cone) => {
            let parts = ConeParts::over(b, &HeldCone::of(&cone));
            Elevation::gate(parts).map_or(refused, |e| e.gradient())
        }
        Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => refused,
    }
}

/// **A box that holds a cone's apex**, where `s` is a cone: what its node
/// end reads (`super::certify`'s `cube_ends`), and the march aims at the
/// middle of (`super::march_cone_ruled`). A cone held at its apex has the
/// stored point's own box. One held at a circle has its apex wherever
/// the stored numbers put it ([`HeldCone::apex`]), so a claim about the
/// apex has to hold over all of the box.
pub(crate) fn cone_apex<T: CertifiedBounds>(s: &Surface<T>) -> Option<Box3> {
    match s {
        Surface::Cone(cone) => Some(HeldCone::of(cone).apex()),
        _ => None,
    }
}

/// **The cone's apex is the only point of `cube` where the cone and
/// `partner` meet tangentially** (C2's node end at a cone's apex): `true`
/// where it is proved, `false` wherever it is not.
///
/// The double cone is `Q = cos²α·|w|² − a² = 0` ([`ConeParts`]) along the
/// unit axis `û` ([`HeldCone`]). For `q` the offset from the apex,
/// `held − û·r·cot α`, the radial vector is `w = q − û(û·q)` and the axial
/// part `a = (û·q)·sin α`, both because `û` is a unit, so `Q = qᵀMq` with
/// `M = cos²α·I − ûûᵀ`, and `∇Q = 2Mq` vanishes at the apex alone where
/// `M` is invertible: its eigenvalues are `cos²α` across `û` and `−sin²α`
/// along it. At a point `q ≠ 0` of both surfaces where they are tangent,
/// `Mq = λg` with `g` the partner's gradient there and `λ ≠ 0`, so
/// `q = λM⁻¹g`, and `Q = λ²·gᵀM⁻¹g = 0`. By Sherman–Morrison
/// `−cos²α·sin²α·gᵀM⁻¹g = (û·g)² − sin²α·|g|²`, so where
/// `t = (û·g)² − sin²α·|g|²` is negative over the partner's gradient
/// enclosure on the cube, with `cos²α` and `sin²α` positive, no point of
/// the cube but the apex is a tangency, and none is a singular point of
/// either surface (`g = 0` makes `t` zero). At the apex itself `t < 0`
/// is the cone's form indefinite on the partner's tangent plane: the
/// apex is a node, not a touch.
///
/// Nothing here reads where the apex is, so the claim is one for a cone
/// held at its apex and at any circle; that the apex lies in the cube is
/// the caller's to hold, over [`cone_apex`]'s whole box. `t` is read
/// over every unit vector in the axis's enclosure, and the cone's own is
/// one of them.
pub(crate) fn apex_alone<T: CertifiedBounds>(
    cone: &Surface<T>,
    partner: &Surface<T>,
    cube: Box3,
) -> bool {
    let Surface::Cone(cone) = *cone else {
        return false;
    };
    let HeldCone { axis, shape, .. } = HeldCone::of(&cone);
    let (s2, c2) = (shape.sin.sqr(), shape.cos.sqr());
    let g = implicit_gradient_enclosure(partner, cube);
    let t = dot(&axis, &g).sqr() - s2 * norm_sq(&g);
    certified_lo(c2) > 0.0 && certified_lo(s2) > 0.0 && certified_hi(t) < 0.0
}

/// **A cone as the certified readers take it**: the point it is held at,
/// its axis, and its radius there with its half-angle's sine and cosine.
///
/// The axis is an enclosure of what the stored one means, the unit vector
/// along its three numbers (`crates/geom-core/README.md`, "A stored
/// direction"), and not those numbers as they stand, which are it to a
/// rounding: the quadric along a vector that is not a unit has no point
/// where its value and its gradient both vanish once it is held at a
/// circle. Every enclosure of a cone and the proof below read it here, so
/// they speak of one cone. Along a unit it has one, the apex, wherever it
/// is held ([`apex_alone`]).
#[derive(Clone, Copy)]
pub(super) struct HeldCone {
    /// The held point.
    pub(super) at: [Interval; 3],
    /// The unit axis.
    pub(super) axis: [Interval; 3],
    /// The radius at the held point, and the half-angle's sine and cosine.
    pub(super) shape: ConeShape<Interval>,
    /// `r·cot α`, the apex's depth below the held point.
    depth: Interval,
}

impl HeldCone {
    pub(super) fn of<T: CertifiedBounds>(cone: &geom::Cone<T>) -> Self {
        let held = cone.held_point();
        let (sin, cos) = cone_sin_cos(cone.slope());
        let radius = Interval::from_certified(cone.radius());
        let axis = constv(cone.axis());
        let length = norm_sq(&axis).sqrt();
        Self {
            at: [held.x, held.y, held.z].map(Interval::from_certified),
            axis: axis.map(|a| a / length),
            shape: ConeShape { radius, sin, cos },
            depth: radius / Interval::from_certified(cone.slope().get()),
        }
    }

    /// The box of the apex, `held − û·r·cot α`.
    fn apex(&self) -> Box3 {
        let [x, y, z] = core::array::from_fn(|i| self.at[i] - self.axis[i] * self.depth);
        Box3 { x, y, z }
    }
}

/// A cone's `(sin α, cos α)` in certification arithmetic: the stored
/// slope crossed first, then the pair read on the interval lane
/// ([`crate::implicit::cone_sin_cos`]), so each brackets the stored
/// cone's value. The pair read at the lane first and crossed after would
/// bracket its own rounding, up to an ulp off the cone's. No verdict of a
/// row turns on that ulp, so the order is held by its spelling, not by a
/// test.
pub(super) fn cone_sin_cos<T: CertifiedBounds>(slope: geom::ConeSlope<T>) -> (Interval, Interval) {
    crate::implicit::cone_sin_cos(slope, Interval::from_certified)
}

/// A cone's parts over a box: of `q = p − held`, the axial part
/// `a = (q·û)·sin α + r·cos α` ([`cone_axial`]) and the radial vector
/// `w = q − û(q·û)` ([`axial_split`]), with the axis and the angle's
/// `(sin α, cos α)`. The axial part vanishes on the apex's plane alone
/// and has the sign of the nappe, and no reader here asks where the apex
/// is to form it.
#[derive(Clone, Copy)]
struct ConeParts {
    axial: Interval,
    w: [Interval; 3],
    axis: [Interval; 3],
    sin: Interval,
    cos: Interval,
}

impl ConeParts {
    fn over(
        b: Box3,
        &HeldCone {
            at, axis, shape, ..
        }: &HeldCone,
    ) -> Self {
        let (h, w) = axial_split(&[b.x - at[0], b.y - at[1], b.z - at[2]], &axis);
        Self {
            axial: cone_axial(shape, h),
            w,
            axis,
            sin: shape.sin,
            cos: shape.cos,
        }
    }

    /// `Q = cos²α·|w|² − a²`, the double cone's quadric, which
    /// certifies over every box of a cone whose data certify: it divides
    /// by nothing.
    fn quadric(&self) -> Interval {
        let OverBox(quadric) = cone(
            self.cos.sqr(),
            &OverBox(norm_sq(&self.w)),
            &OverBox(self.axial.sqr()),
        );
        quadric
    }
}

/// What a cone box reads: its elevation's enclosure where the box is on
/// [`Elevation`]'s gate, else the parts the quadric reads.
enum ConeReading {
    Gated(Interval),
    Off(ConeParts),
}

impl ConeReading {
    /// `cone` over `b`.
    fn over(b: Box3, cone: &HeldCone) -> Self {
        let parts = ConeParts::over(b, cone);
        match Elevation::gate(parts) {
            Some(over) => Self::Gated(mean_value_met(b, &over, |mid| {
                Elevation::gate(ConeParts::over(mid, cone))
            })),
            None => Self::Off(parts),
        }
    }

    fn elevation(self) -> Option<Interval> {
        match self {
            Self::Gated(g) => Some(g),
            Self::Off(_) => None,
        }
    }
}

/// The double cone's elevation over a box on its gate.
///
/// **The gate.** It exists only where the axial part's enclosure and
/// `|w|`'s exclude zero. Over such a box `g = ρ cos α − σa` with the one
/// sign `σ` of the axial part `a`, a smooth function whose zero set is the
/// double cone's part in the box: only the nappe `σ` names meets it.
/// Without the gate on `a` a box near the apex holds points of both nappes
/// without reaching the axis, and a proof of one solution of one
/// nappe's system would stand where the other nappe passes through the
/// box. The gate on `|w|` names the axis, where `ρ` has no derivative.
/// The division by `ρ` would refuse both enclosures there anyway; what
/// the gate adds is the routing: a box it refuses is read by the
/// quadric for its sign ([`implicit_sign_enclosure`]), where a box past
/// it would read the refused elevation and never be excluded. The apex
/// itself, where `∇g` vanishes, is C5's node.
struct Elevation {
    parts: ConeParts,
    rho: Interval,
    /// `σ`, the sign of the axial part.
    sigma: f64,
}

impl Elevation {
    fn gate(parts: ConeParts) -> Option<Self> {
        let axial = parts.axial.ends()?;
        let sigma = if axial.lo() > 0.0 {
            1.0
        } else if axial.hi() < 0.0 {
            -1.0
        } else {
            return None;
        };
        let rho_sq = norm_sq(&parts.w);
        if !rho_sq.ends().is_some_and(|x| x.lo() > 0.0) {
            return None;
        }
        Some(Self {
            parts,
            rho: rho_sq.sqrt(),
            sigma,
        })
    }
}

impl MeanValue for Elevation {
    /// `g = ρ cos α − σa`.
    fn residual(&self) -> Interval {
        let p = &self.parts;
        self.rho * p.cos - Interval::point(self.sigma) * p.axial
    }

    /// `∇g = cos α·w/ρ − σ sin α·û`, grouped by the radial vector and the
    /// axis as one scalar enclosure times one vector each. `∇ρ = w/ρ`
    /// because the axis is a unit ([`HeldCone`]).
    fn gradient(&self) -> [Interval; 3] {
        let p = &self.parts;
        let k = p.cos / self.rho;
        let along = Interval::point(-self.sigma) * p.sin;
        [0, 1, 2].map(|i| k * p.w[i] + p.axis[i] * along)
    }
}

/// The torus's quartic over a box, with the parts its gradient reads:
/// `q = p − c`, `h = q·â`, the radial vector `w = q − âh`
/// ([`axial_split`]), `A = |q|² + R² − r²` and
/// `F = A² − 4R²|w|²`.
///
/// `ρ² = |q − âh|²` reads the stored `f64` axis as unit, as limb 1's
/// `implicit_residual` does, and is formed from the radial vector. It is
/// not `|q|² − h²`: over a box that subtracts two enclosures of one `q`
/// and adds twice the axial square to the width.
struct Quartic {
    h: Interval,
    w: [Interval; 3],
    axis: [Interval; 3],
    a: Interval,
    f: Interval,
    big_sq: Interval,
    small: Interval,
}

impl Quartic {
    fn over<T: CertifiedBounds>(
        b: Box3,
        center: Point3<T>,
        axis: Vec3<T>,
        major: T,
        minor: T,
    ) -> Self {
        let q = subp(b, center);
        let axis = constv(axis);
        let (h, w) = axial_split(&q, &axis);
        let big_sq = Interval::from_certified(major).sqr();
        let small = Interval::from_certified(minor);
        let (apart, norm2) = (big_sq - small.sqr(), norm_sq(&q));
        let a = norm2 + apart;
        let OverBox(f) = torus_by_centre(
            (apart, Interval::point(4.0) * big_sq),
            &OverBox(norm2),
            &OverBox(norm_sq(&w)),
            &Unweighted,
        );
        Self {
            h,
            w,
            axis,
            a,
            f,
            big_sq,
            small,
        }
    }

    /// `A`, refused unless its enclosure is positive: `g` and `∇g`
    /// divide by it.
    fn a_positive(&self) -> Interval {
        if certified_lo(self.a) > 0.0 {
            self.a
        } else {
            Interval::refused()
        }
    }
}

impl MeanValue for Quartic {
    /// `g = F/(4rA)`.
    fn residual(&self) -> Interval {
        self.f / (Interval::point(4.0) * self.small * self.a_positive())
    }

    /// `∇g = (k·q − l·½∇|w|²)/r` with `k = 1 − F/(2A²)` and `l = 2R²/A`
    /// (`k·q` and `−l·w` alone are `∇F/(4rA)`), grouped by the radial
    /// vector and the axis: `((k − l)·w + â·h·(k + l·(1 − |â|²)))/r`,
    /// exact for an `f64` axis that is not exactly unit. Each term is
    /// one scalar enclosure times one vector: `k·q − l·w` read
    /// componentwise sums two `O(1)` widths into an `O(r)` difference,
    /// which over a box wide along the carrier straddles where the
    /// gradient does not.
    fn gradient(&self) -> [Interval; 3] {
        let a = self.a_positive();
        let one = Interval::point(1.0);
        let k = one - self.f / (Interval::point(2.0) * a.sqr());
        let l = Interval::point(2.0) * self.big_sq / a;
        let radial = k - l;
        let along = self.h * (k + l * (one - norm_sq(&self.axis)));
        [0, 1, 2].map(|i| (radial * self.w[i] + self.axis[i] * along) / self.small)
    }
}

/// Whether [`implicit_enclosure`] and [`implicit_gradient_enclosure`]
/// have an arm for `kind`. Off it both refuse every box, so a tube over
/// such an operand reads a refused margin in every box at every rung:
/// no verdict on the pair, whatever the carrier. On it a kind may still
/// refuse some boxes: a torus's where `A` is not shown positive, a
/// cone's off its gate (the axis and the apex's plane).
pub(crate) const fn has_implicit_enclosure(kind: geom::SurfaceKind) -> bool {
    use geom::SurfaceKind as K;
    matches!(
        kind,
        K::Plane | K::Sphere | K::Cylinder | K::EllipticCylinder | K::Torus | K::Cone
    )
}

/// `(∇f₁ × ∇f₂)·e` over `b` — **the uniqueness-tube quantity** (module
/// docs). An enclosure excluding zero proves the solution set inside
/// `b` is a graph over the `e` axis: at most one solution on each
/// slice. One arc in `b` is `super::one_arc`'s proof, not this one.
pub(crate) fn graph_margin<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    b: Box3,
    e: Vec3<T>,
) -> Interval {
    let g1 = implicit_gradient_enclosure(s1, b);
    let g2 = implicit_gradient_enclosure(s2, b);
    dot(&cross(&g1, &g2), &constv(e))
}

/// **Limb 3's graph quantity over `b`, read as the pair's forms allow**
/// (C2). Zero-free, it proves the solution set in `b` a graph over the
/// `e` axis: no critical point, and at most one solution on each slice.
///
/// Two solutions `x ≠ y` on one slice give `∇f₁(ξ₁)·(x − y) = 0` and
/// `∇f₂(ξ₂)·(x − y) = 0` at mean-value points `ξ₁`, `ξ₂` of the chord,
/// which differ in general: the quantity that must be zero-free is
/// `(∇f₁(ξ₁) × ∇f₂(ξ₂))·e` with the two gradients read at independent
/// points of the box ([`graph_margin`]).
///
/// Where both forms are quadratic ([`Hessian::of`]: a plane, a sphere,
/// a cylinder, round or elliptic) the identity `f(x) − f(y) = ∇f((x + y)/2)·(x − y)` is
/// exact, so both mean-value points are the chord's midpoint, which
/// lies in the convex box, and the quantity is `(∇f₁(x) × ∇f₂(x))·e` at
/// one point `x` ([`OnePoint::margin`]).
///
/// Which reading a pair takes is its forms' alone: a torus's form is
/// quartic and a cone's is its elevation, so a pair with either reads
/// two points whatever the box.
pub(crate) fn graph_quantity<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    b: Box3,
    e: Vec3<T>,
) -> Interval {
    match OnePoint::of(s1, s2, b) {
        Some(one_point) => one_point.margin(e),
        None => graph_margin(s1, s2, b, e),
    }
}

/// A quadratic form's Hessian `J`, constant and symmetric, by the form.
/// It is the one source of the sphere's and either cylinder's gradients:
/// [`implicit_gradient_enclosure`] reads `J·q` off it, and the one-point
/// reading its `J`.
enum Hessian {
    /// The plane's: zero.
    Zero,
    /// The sphere's: `I/r`.
    Scaled { r: Interval },
    /// The cylinder's: `(I − k·ââᵀ)/r`, `k = 2 − |â|²`, the exact
    /// Hessian of [`implicit_enclosure`]'s own form `(|w|² − r²)/2r`,
    /// `w = q − â h`, `h = q·â`. An `f64` unit axis is not exactly unit,
    /// and Krawczyk's uniqueness reads `J·q` as that form's Jacobian, so
    /// `|â|²` is kept; it is one thin constant, so the enclosure is as
    /// tight as the unit form's.
    Axial {
        a: [Interval; 3],
        k: Interval,
        r: Interval,
    },
    /// The elliptic cylinder's: `m(ûûᵀ/a² + v̂v̂ᵀ/b²)`, the exact Hessian
    /// of [`Oval`]'s form: each direction with its `m/a²`.
    Oval([([Interval; 3], Interval); 2]),
}

impl Hessian {
    fn scaled<T: CertifiedBounds>(radius: T) -> Self {
        Self::Scaled {
            r: Interval::from_certified(radius),
        }
    }

    fn axial<T: CertifiedBounds>(axis: Vec3<T>, radius: T) -> Self {
        let a = constv(axis);
        Self::Axial {
            a,
            k: Interval::from_bounds(2.0, 2.0) - norm_sq(&a),
            r: Interval::from_certified(radius),
        }
    }

    fn oval<T: CertifiedBounds>(frame: geom::Frame<T>, section: geom::SectionAxes<T>) -> Self {
        let m = Interval::from_certified(section.least());
        let along = |e: Vec3<T>, semi: T| (constv(e), m / Interval::from_certified(semi).sqr());
        Self::Oval([
            along(frame.u_ref(), section.semi_u()),
            along(frame.v_ref(), section.semi_v()),
        ])
    }

    /// `v·J·v`, each square read of one operand.
    fn form(&self, v: &[Interval; 3]) -> Interval {
        match self {
            Self::Oval(sides) => {
                let [x, y] = sides.each_ref().map(|(e, k)| dot(v, e).sqr() * *k);
                x + y
            }
            Self::Zero | Self::Scaled { .. } | Self::Axial { .. } => dot(v, &self.apply(v)),
        }
    }

    /// The Hessian of `surface`'s form where that form is a polynomial
    /// of degree at most two (the plane's is linear), whatever the box;
    /// `None` for every other kind.
    fn of<T: CertifiedBounds>(surface: &Surface<T>) -> Option<Self> {
        match *surface {
            Surface::Plane { .. } => Some(Self::Zero),
            Surface::Sphere { radius, .. } => Some(Self::scaled(radius.get())),
            Surface::Cylinder { frame, radius, .. } => {
                Some(Self::axial(frame.axis(), radius.get()))
            }
            Surface::EllipticCylinder { frame, section } => Some(Self::oval(frame, section)),
            Surface::Torus { .. }
            | Surface::Cone(_)
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// `J·v`.
    fn apply(&self, v: &[Interval; 3]) -> [Interval; 3] {
        match self {
            Self::Zero => [Interval::point(0.0); 3],
            Self::Scaled { r } => [v[0] / *r, v[1] / *r, v[2] / *r],
            Self::Axial { a, k, r } => {
                let h = dot(v, a) * *k;
                [
                    (v[0] - a[0] * h) / *r,
                    (v[1] - a[1] * h) / *r,
                    (v[2] - a[2] * h) / *r,
                ]
            }
            Self::Oval([(u, ku), (w, kw)]) => {
                let (x, y) = (dot(v, u) * *ku, dot(v, w) * *kw);
                [0, 1, 2].map(|i| u[i] * x + w[i] * y)
            }
        }
    }
}

/// **Two quadratic forms' gradients over one box, each as the affine
/// map it is**: `∇fᵢ(c + d) = gᵢ + Jᵢ·d`, `c` the box's centre and
/// `gᵢ = ∇fᵢ(c)`. Both are held about the one box, so the reading
/// cannot be asked over another.
struct OnePoint {
    about: Centred,
    /// `∇f₁(c)` and `∇f₂(c)`, each enclosed at the centre's point box.
    g: [[Interval; 3]; 2],
    j: [Hessian; 2],
}

impl OnePoint {
    /// `Some` where both forms are quadratic.
    fn of<T: CertifiedBounds>(s1: &Surface<T>, s2: &Surface<T>, b: Box3) -> Option<Self> {
        let j = [Hessian::of(s1)?, Hessian::of(s2)?];
        let about = Centred::of(b);
        let g = [
            implicit_gradient_enclosure(s1, about.mid),
            implicit_gradient_enclosure(s2, about.mid),
        ];
        Some(Self { about, g, j })
    }

    /// `(∇f₁(x) × ∇f₂(x))·e` over the box, both gradients at the one
    /// point `x = c + d`:
    ///
    /// `(g₁ × g₂)·e + L·d + (J₁d × J₂d)·e`, `L = J₁(g₂ × e) + J₂(e × g₁)`.
    ///
    /// The first-order term is one vector against `d`, so what the two
    /// gradients share of `d` cancels in `L` before the box's width is
    /// read; the last term is second order in the box.
    fn margin<T: CertifiedBounds>(&self, e: Vec3<T>) -> Interval {
        let e = constv(e);
        let ([g1, g2], [j1, j2], d) = (&self.g, &self.j, &self.about.d);
        let first = {
            let l1 = j1.apply(&cross(g2, &e));
            let l2 = j2.apply(&cross(&e, g1));
            [l1[0] + l2[0], l1[1] + l2[1], l1[2] + l2[2]]
        };
        let second = cross(&j1.apply(d), &j2.apply(d));
        dot(&cross(g1, g2), &e) + dot(&first, d) + dot(&second, &e)
    }
}

/// **The partner a chart tube reads `φ` of**, along the wall `S`: the
/// partner's canonical form `f∘S`
/// ([`ImplicitForm`](super::residual::ImplicitForm)), the plane's `f = z`
/// in its frame among them. Limb 3's chart probe and its one-arc walk
/// read the partner through this alone, one home for every partner of a
/// chart.
#[derive(Clone, Copy)]
pub(crate) struct ChartPhi<'a>(pub(crate) &'a super::residual::ImplicitForm);

impl<'a> From<&'a super::residual::ImplicitForm> for ChartPhi<'a> {
    fn from(form: &'a super::residual::ImplicitForm) -> Self {
        Self(form)
    }
}

/// **A partner and a wall in one frame** ([`ChartPhi::seat`]).
pub(crate) struct Seated<'b, 'a, T: CertifiedBounds> {
    pub(crate) form: Cow<'b, super::residual::ImplicitForm>,
    pub(crate) boxes: NurbsBoxes<'a, T>,
}

/// Every reading below against a curved partner is taken with the wall
/// written in the pair's frame ([`Seat`]), so a rigid map of the pair
/// moves it by its rounding width, however the partner's frame is stored.
impl ChartPhi<'_> {
    /// The partner and the wall in the frame `φ` is read in over the
    /// window `w`: against a curved partner the pair's there ([`Seat`]),
    /// where the partner is its canonical form; a plane's readings, one at
    /// a point ([`ImplicitForm::seated_over`](super::residual::ImplicitForm::seated_over)),
    /// and those of no region take the world's.
    pub(crate) fn seat<'b, 'a, T: CertifiedBounds>(
        &'b self,
        boxes: &'b NurbsBoxes<'a, T>,
        w: Option<UvWindow>,
    ) -> Seated<'b, 'a, T> {
        self.seated(boxes, w.and_then(|w| Some((self.0.seated_over(w)?, w))))
    }

    /// The partner and the wall in the frame found about `place`, for a
    /// reading over a box that `place` is a part of: seated even where
    /// `place` is a point, since the reading is not at one.
    fn seat_about<'b, 'a, T: CertifiedBounds>(
        &'b self,
        boxes: &'b NurbsBoxes<'a, T>,
        place: Option<UvWindow>,
    ) -> Seated<'b, 'a, T> {
        self.seated(boxes, self.0.turns_with().zip(place))
    }

    /// The partner and the wall in the seat of `at`, or in the world's
    /// frame where there is none.
    fn seated<'b, 'a, T: CertifiedBounds>(
        &'b self,
        boxes: &'b NurbsBoxes<'a, T>,
        at: Option<(super::residual::Turns, UvWindow)>,
    ) -> Seated<'b, 'a, T> {
        match at {
            Some((turns, w)) => {
                let (seat, boxes) = boxes.seated_at(turns, w);
                Seated {
                    form: Cow::Owned(self.0.in_seat(&seat)),
                    boxes,
                }
            }
            None => Seated {
                form: Cow::Borrowed(self.0),
                boxes: boxes.clone(),
            },
        }
    }

    /// `φ` over the window `w` of the wall, on its certified box there;
    /// refused where `w` names no region.
    pub(crate) fn over<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
    ) -> Interval {
        self.over_unless(boxes, w, |_| false)
    }

    /// [`ChartPhi::over`] for a reader that decides on it: read on the
    /// wall's first-order box where `decides` takes that reading
    /// ([`NurbsBoxes::rect_box_unless`]).
    pub(crate) fn over_unless<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
        decides: impl Fn(Interval) -> bool,
    ) -> Interval {
        let seated = self.seat(boxes, w);
        let (form, boxes) = (&*seated.form, &seated.boxes);
        let value = |b: Box3| form.value(form.framed(b));
        let b = w.map_or_else(refused_box, |w| {
            boxes.rect_box_unless(w, |b| decides(value(b)))
        });
        let read = value(b);
        if super::exhaust::excludes_zero(read) {
            return read;
        }
        w.and_then(|w| ChartPhi::from(form).at_point(boxes, w))
            .map_or(read, |fine| read.meet(fine))
    }

    /// `φ` where `w` is a single chart point and the wall's numbers there
    /// are points, read past an `f64`'s resolution
    /// ([`ImplicitForm::value_at`](super::residual::ImplicitForm::value_at));
    /// `None` elsewhere. It costs as much as the box again, so
    /// [`ChartPhi::over_unless`] asks it where the box's reading holds
    /// zero.
    pub(crate) fn at_point<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: UvWindow,
    ) -> Option<Interval> {
        self.0.value_at(&boxes.bounded_point(w)?)
    }

    /// Whether `φ` is certified clear of zero over the window `w`:
    /// `None` where neither of its readings certifies. It is read on the
    /// wall's box there ([`ChartPhi::over_unless`]) and, where that holds
    /// zero, about the window's middle to second order
    /// ([`ChartPhi::about_middle`]), whose width follows the two
    /// surfaces' relative curvature where the box's follows the wall's
    /// own.
    pub(crate) fn clear_of_zero<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
    ) -> Option<bool> {
        let clear = super::exhaust::excludes_zero;
        let first = self.over_unless(boxes, w, clear);
        if clear(first) {
            return Some(true);
        }
        let about = w.and_then(|w| self.about_middle(boxes, w));
        let read = about.map_or(first, |a| first.meet_sound(a.taylor()));
        read.is_certified().then(|| clear(read))
    }

    /// `φ` over the window `w` of the wall in metres, a floor on its
    /// distance from the partner, signed
    /// ([`ImplicitForm::floor_metres`](super::residual::ImplicitForm::floor_metres));
    /// refused where `w` names no region.
    pub(crate) fn metres<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
    ) -> Interval {
        self.floor_over(boxes, w, None)
    }

    /// [`ChartPhi::metres`] of `f`, an enclosure of `φ` over `w` its
    /// reader holds already (a side's composite with the form).
    pub(crate) fn metres_of<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
        f: Interval,
    ) -> Interval {
        self.floor_over(boxes, w, Some(f))
    }

    /// `f`, or without one `φ` on the wall's box over `w`, as a floor in
    /// metres over that box.
    fn floor_over<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
        f: Option<Interval>,
    ) -> Interval {
        let seated = self.seat(boxes, w);
        let form = &*seated.form;
        let q = form.framed(w.map_or_else(refused_box, |w| seated.boxes.rect_box(w)));
        form.floor_metres(f.unwrap_or_else(|| form.value(q)), q)
    }

    /// `form`'s `∇f` over the window `w` of the wall, in the frame both
    /// are written in: the form's gradient over the wall's box there (the
    /// plane's unit normal).
    fn gradient<T: CertifiedBounds>(
        form: &super::residual::ImplicitForm,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
    ) -> [Interval; 3] {
        let g = form.constant_gradient().unwrap_or_else(|| {
            form.gradient(form.framed(w.map_or_else(refused_box, |w| boxes.rect_box(w))))
        });
        [g.x, g.y, g.z]
    }

    /// An upper bound on `‖∇f‖` over the window `w` of the wall, which a
    /// slope of `φ` is divided by to read as a sine (a unit, to its
    /// rounding, on a plane); `NaN` where it does not certify.
    pub(crate) fn gradient_sup<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: UvWindow,
    ) -> f64 {
        let seated = self.seat(boxes, Some(w));
        let form = &*seated.form;
        form.gradient_sup(form.framed(seated.boxes.rect_box(w)))
    }

    /// `φ`'s partial along `u` (`along_u`) or `v` over the window `w`:
    /// `∇f·S_d`, on the wall's derivative box there, met with its
    /// second-order reading ([`ChartPhi::met`]).
    pub(crate) fn partial<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: Option<UvWindow>,
        along_u: bool,
    ) -> Interval {
        super::boundary::count_reading();
        w.map_or_else(Interval::refused, |w| {
            let seated = self.seat(boxes, Some(w));
            let (form, own) = (&*seated.form, &seated.boxes);
            let first =
                super::boundary::plane_partial(Self::gradient(form, own, Some(w)), own, w, along_u);
            self.met(boxes, w, along_u, first)
        })
    }

    /// What [`ClosedWindow::partial`] reads over the window `w` for both
    /// directions, read once: `∇f` over it and an upper bound on its
    /// length ([`ChartPhi::gradient`], [`ChartPhi::gradient_sup`], off one
    /// box), and `φ` about its middle ([`ChartPhi::about_middle`]).
    pub(crate) fn closed<'b, 'a, T: CertifiedBounds>(
        &'b self,
        boxes: &'b NurbsBoxes<'a, T>,
        w: UvWindow,
    ) -> ClosedWindow<'b, 'a, T> {
        let seated = self.seat(boxes, Some(w));
        let form = &*seated.form;
        let q = form.framed(seated.boxes.rect_box(w));
        let g = form.constant_gradient().unwrap_or_else(|| form.gradient(q));
        ClosedWindow {
            w,
            gradient: [g.x, g.y, g.z],
            length: form.gradient_sup(q),
            about: self.about_middle(boxes, w),
            seated,
        }
    }

    /// `φ` read about the middle of the window `w` cut to the wall's knot
    /// rectangle ([`AboutMiddle`]), where it pays and is sound: `None`
    /// against a plane, whose `∇f` is constant, so its first-order reading
    /// loses nothing to the surfaces' curvatures cancelling, and where a
    /// crease lies inside the cut window or under an axis of it that has
    /// no width ([`NurbsBoxes::on_a_crease`]): across a crease `∇φ` jumps,
    /// and on one it has a value from each side.
    pub(crate) fn about_middle<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: UvWindow,
    ) -> Option<AboutMiddle> {
        let w = boxes.clamped(w);
        let smooth = boxes.first_order_continuous_in(w) && !boxes.on_a_crease(w);
        (self.0.constant_gradient().is_none() && smooth).then(|| {
            let x = [
                Interval::from_bounds(w.u.start(), w.u.end()),
                Interval::from_bounds(w.v.start(), w.v.end()),
            ];
            AboutMiddle::of(boxes, self.0, x, 1)
        })
    }

    /// `first`, a reading of `φ`'s partial along `u` (`along_u`) or `v`
    /// over `w`, met with its readings about the window's middle
    /// ([`ChartPhi::about_middle`], [`met_about`]).
    pub(crate) fn met<T: CertifiedBounds>(
        self,
        boxes: &NurbsBoxes<'_, T>,
        w: UvWindow,
        along_u: bool,
        first: Interval,
    ) -> Interval {
        met_about(first, self.about_middle(boxes, w).as_ref(), axis(along_u))
    }
}

/// The chart direction of `u` (`along_u`) or `v`.
fn axis(along_u: bool) -> [Interval; 2] {
    let (one, zero) = (Interval::point(1.0), Interval::point(0.0));
    if along_u { [one, zero] } else { [zero, one] }
}

/// `first`, a reading of `φ`'s slope along the chart direction `e` over a
/// window, met with the two its reading about the window's middle gives:
/// the slope its jet reads over the window, and the mean-value form
/// ([`AboutMiddle::mean_value_along`]).
fn met_about(first: Interval, about: Option<&AboutMiddle>, e: [Interval; 2]) -> Interval {
    about.map_or(first, |a| {
        let g = a.over.gradient;
        meet_readings([first, g[0] * e[0] + g[1] * e[1], a.mean_value_along(e)])
    })
}

/// **Readings of one value, met**: each that certifies encloses it, so
/// their common part does. Refused where none certifies, and where two
/// that do are disjoint: those are two proofs that disagree, and no third
/// reading settles which is wrong.
fn meet_readings(readings: [Interval; 3]) -> Interval {
    let met = readings
        .into_iter()
        .filter(|r| r.is_certified())
        .reduce(Certification::meet);
    debug_assert!(
        met.is_none_or(|m| m.is_certified()),
        "certified enclosures of one value are disjoint: {readings:?}"
    );
    met.unwrap_or_else(Interval::refused)
}

/// **One window as [`ClosedWindow::partial`] reads it** in both
/// directions ([`ChartPhi::closed`]).
pub(crate) struct ClosedWindow<'b, 'a, T: CertifiedBounds> {
    w: UvWindow,
    /// The partner and the wall in the frame `gradient` is in.
    seated: Seated<'b, 'a, T>,
    gradient: [Interval; 3],
    /// An upper bound on `‖∇f‖` over the window; `NaN` where it does not
    /// certify.
    pub(crate) length: f64,
    about: Option<AboutMiddle>,
}

impl<T: CertifiedBounds> ClosedWindow<'_, '_, T> {
    /// [`ChartPhi::partial`] over the CLOSED window
    /// ([`NurbsBoxes::deriv_box_closed`]: a window ending on a crease is
    /// read through its own span's derivative up to it).
    pub(crate) fn partial(&self, along_u: bool) -> Interval {
        let d = self.seated.boxes.deriv_box_closed(self.w, along_u);
        let first = dot(&self.gradient, &[d.x, d.y, d.z]);
        met_about(first, self.about.as_ref(), axis(along_u))
    }
}

/// The chart probe's readings of the wall along a chart direction `e`
/// over a region ([`CellNet::transverse_readings`]).
#[derive(Clone, Copy, Debug)]
struct TransverseReadings {
    /// An enclosure of `n·(S_u·e_x + S_v·e_y)`.
    along: Interval,
    /// An upper bound on `‖S_u·e_x + S_v·e_y‖`, rounded up; `NaN` when
    /// refused.
    sup: f64,
    /// A lower bound on it, rounded down; `NaN` when refused.
    inf: f64,
}

impl TransverseReadings {
    /// The readings of a region nothing could be read over.
    fn refused() -> Self {
        Self {
            along: Interval::refused(),
            sup: f64::NAN,
            inf: f64::NAN,
        }
    }
}

/// **What [`chart_transverse_margin`] read over one chart window.**
#[derive(Clone, Copy, Debug)]
pub(super) enum ChartMargin {
    /// The stretch or `‖∇f‖` has no finite upper bound over the window:
    /// nothing normalises, so the window reads no margin at all.
    Unbounded,
    /// `∇φ`'s enclosure is refused ([`tube_margin`]): it measured
    /// nothing.
    Refused,
    /// The window's transversality enclosure, normalised.
    Read(Clearance),
}

#[cfg(test)]
impl ChartMargin {
    /// The window's clearance: `None` where nothing normalised it,
    /// `Some(None)` where its enclosure is refused.
    fn clearance(self) -> Option<Option<Clearance>> {
        match self {
            Self::Unbounded => None,
            Self::Refused => Some(None),
            Self::Read(c) => Some(Some(c)),
        }
    }
}

#[cfg(test)]
std::thread_local! {
    /// How many windows' margins this thread has read
    /// ([`chart_transverse_margin`]).
    pub(crate) static CHART_MARGINS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
    /// How many arcs traced from a seed this thread has asked their
    /// certificate, proved or refused (`Banked::traced`).
    pub(crate) static ARCS_CERTIFIED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// The chart probe's transversality margin over one chart window
/// `rect`: `∇φ = (∇f·S_u, ∇f·S_v)` read along the chart direction
/// transverse to the pcurve's tangent, divided by the chart's stretch
/// along that direction and by `‖∇f‖` over the window ([`ChartPhi`]).
/// `tangent` is `(t.x, t.y, ‖t‖)`, the tangent's bracket tops and a
/// positive finite norm, which select the direction (structure, not a
/// bound). Both readings come from the derivative numerators' vector
/// terms ([`CellNet::transverse_readings`], `∇f` over the window's box),
/// in the pair's frame where the partner is curved ([`ChartPhi::seat`]),
/// so a rigid map that carries the partner with the wall moves the
/// margin by its rounding width.
///
/// That slope's width follows each surface's own curvature over the
/// window, where the slope itself follows the two surfaces' relative
/// curvature. So against a curved partner a slope that holds zero is met
/// with the slope read about the window's middle through `φ`'s Hessian
/// ([`met_about`]).
///
/// The enclosure is divided by the denominator's whole enclosure, its
/// certified lower bound to its upper one, so each end of the quotient
/// bounds the sine-like quantity on its own side: a clearance's near end
/// over the upper bound, and every far end over the lower bound. Where
/// the lower bound is not positive, the far ends are unbounded: such a
/// window can clear, but can never read as a sliver.
///
/// # Errors
///
/// [`TubeDegeneracy::WallConstantAcrossLocus`] when the stretch is
/// zero: the chart is constant along e⊥ over this window, and a narrower
/// window (a smaller rung) lies inside it, so it cannot cure that.
pub(super) fn chart_transverse_margin<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    phi: ChartPhi<'_>,
    rect: UvWindow,
    tangent: (f64, f64, f64),
) -> Result<ChartMargin, SsiError> {
    #[cfg(test)]
    CHART_MARGINS.with(|n| n.set(n.get() + 1));
    let (tx, ty, tn) = tangent;
    // e⊥ = (−t.y, t.x)/‖t‖; the transverse derivative of φ.
    let ex = Interval::point(-ty / tn);
    let ey = Interval::point(tx / tn);
    // ∇φ·e⊥ is units of `f` per CHART unit, so it is not yet a
    // margin: multiplying it by a lever arm in metres would give
    // metres² per chart unit (D4 ¶1 forbids exactly that). Dividing by
    // the chart's own stretch along e⊥ — ‖S_u·ex + S_v·ey‖, metres per
    // chart unit — and by `‖∇f‖` (a unit, to its rounding, on the plane) cancels the
    // units and leaves the dimensionless sine-like quantity the ℝ³
    // lane's `(∇f₁×∇f₂)·e` already is.
    let seated = phi.seat(boxes, Some(rect));
    let (form, own) = (&*seated.form, &seated.boxes);
    let (n, gradient) = (
        ChartPhi::gradient(form, own, Some(rect)),
        phi.gradient_sup(boxes, rect),
    );
    if !(gradient.is_finite() && gradient > 0.0) {
        return Ok(ChartMargin::Unbounded);
    }
    let TransverseReadings {
        along,
        sup: stretch,
        inf: stretch_inf,
    } = own.transverse_readings(rect, n, ex, ey);
    // An admitted `+∞` stretch divides the margin to an exact `0`,
    // which the caller's fold then records as the certificate's worst
    // transversality — a number manufactured from an overflow, not a
    // measurement. A `NaN` stretch is refused the same way, and a
    // finite one is never negative, so `<= 0` is zero.
    if !stretch.is_finite() {
        return Ok(ChartMargin::Unbounded);
    }
    if stretch <= 0.0 {
        return Err(SsiError::TubeDegenerate(
            TubeDegeneracy::WallConstantAcrossLocus,
        ));
    }
    // The denominator's enclosure: `stretch · ‖∇f‖` between the product
    // of the lower bounds, rounded down, and that of the upper ones,
    // rounded up. A `NaN` lower bound fails `> 0` and is no bound.
    let per = certified_hi(Interval::point(stretch) * Interval::point(gradient));
    let least = certified_lo(Interval::point(stretch_inf) * Interval::point(norm_inf(&n)));
    let den = (least > 0.0).then(|| Interval::from_bounds(least.min(per), per));
    let along = along_at_corners(boxes, phi, (rect, [ex, ey]), along);
    // The reading about the middle costs several times the first, so a
    // slope the first holds off zero answers alone.
    let slope = if super::exhaust::excludes_zero(along) {
        along
    } else {
        met_about(along, phi.about_middle(boxes, rect).as_ref(), [ex, ey])
    };
    Ok(match tube_margin(slope) {
        None => ChartMargin::Refused,
        Some(Clearance::Clear(i)) => ChartMargin::Read(Clearance::Clear(match den {
            Some(den) => i / den,
            None => Interval::from_bounds(div_down(certified_lo(i), per), f64::INFINITY),
        })),
        Some(Clearance::Straddles(i)) => ChartMargin::Read(Clearance::Straddles(match den {
            Some(den) => i / den,
            None => Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY),
        })),
    })
}

/// The share of a slope's far end its near one must reach for the slope
/// to be read in one frame alone ([`along_at_corners`]): a steer on what is
/// worth reading again, and no bound of a margin, which the band decides.
const LOOSE_SLOPE: f64 = 0.125;

/// `along`, `φ`'s slope over the window `w` along the chart direction `e`
/// as its middle's frame reads it, met with the readings in the frames at
/// the window's corners while the bound is loose: while it holds zero, or
/// its end nearer zero is under [`LOOSE_SLOPE`] of the farther.
///
/// Where the slope falls to nothing toward one end of a window the wall
/// turns over, the frame there bounds it best on that side: the pair's
/// parts across the partner's normal are both zero at the frame's own
/// place and grow away from it with one sign, so their product is one
/// signed over the window, where about the middle it takes both.
fn along_at_corners<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    phi: ChartPhi<'_>,
    (w, e): (UvWindow, [Interval; 2]),
    along: Interval,
) -> Interval {
    if phi.0.turns_with().is_none() {
        return along;
    }
    let (u, v) = ([w.u.start(), w.u.end()], [w.v.start(), w.v.end()]);
    let corners = [(u[0], v[0]), (u[1], v[0]), (u[0], v[1]), (u[1], v[1])];
    let tight = |x: Interval| {
        super::exhaust::excludes_zero(x)
            && x.ends().is_some_and(|x| x.mig() >= LOOSE_SLOPE * x.mag())
    };
    let mut met = along;
    for (u, v) in corners {
        if tight(met) {
            break;
        }
        let seated = phi.seat_about(boxes, UvWindow::new(u, u, v, v));
        let n = ChartPhi::gradient(&seated.form, &seated.boxes, Some(w));
        let read = seated.boxes.transverse_readings(w, n, e[0], e[1]).along;
        met = met.meet_sound(read);
    }
    met
}

/// A certified lower bound on `‖v‖` over the box `v`, `NaN` when it is
/// refused: the root of `Σ vₖ²`'s lower end, where a component that
/// holds zero contributes nothing.
fn norm_inf(v: &[Interval; 3]) -> f64 {
    certified_lo(norm_sq(v).sqrt())
}

/// **What a uniqueness tube's transversality enclosure proves of its
/// distance from zero**, one box's or, folded by [`Clearance::least`],
/// a chain's.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Clearance {
    /// The enclosure is zero-free, held as an enclosure of its magnitude:
    /// its certified distance from zero ([`zero_free_lower_bound`]) to
    /// its farthest reach. The near end decides whether it clears; the
    /// far end, whether an enclosure that does not clear lies wholly
    /// inside the zero band.
    Clear(Interval),
    /// The enclosure holds zero, so it proves no distance from zero. It
    /// is kept whole: a straddle is no measured margin of `0`, and the
    /// verdict decides it as the enclosure it is.
    Straddles(Interval),
}

impl Clearance {
    /// The positive clearance, where the enclosure proved one: the near
    /// end of a zero-free enclosure.
    pub(crate) fn clear(self) -> Option<f64> {
        match self {
            Self::Clear(i) => i.ends().map(Ends::lo).filter(|&lo| lo > 0.0),
            Self::Straddles(_) => None,
        }
    }

    /// The chain's reading of two of its boxes': a straddle over a
    /// clearance, of two straddles the one nearer zero at its far end
    /// (the narrower claim of a sliver), and of two clearances an
    /// enclosure of the lesser transversality, from the lesser near end
    /// to the lesser far end.
    pub(crate) fn least(self, other: Self) -> Self {
        let reach = |i: Interval| i.ends().map_or(f64::NAN, Ends::mag);
        match (self, other) {
            // Both are certified enclosures of magnitudes, so the two
            // lesser ends are ordered and bound the lesser of the two.
            (Self::Clear(a), Self::Clear(b)) => Self::Clear(Interval::from_bounds(
                min_bound(certified_lo(a), certified_lo(b)),
                min_bound(certified_hi(a), certified_hi(b)),
            )),
            (Self::Straddles(a), Self::Straddles(b)) => {
                Self::Straddles(if reach(b) < reach(a) { b } else { a })
            }
            (s @ Self::Straddles(_), Self::Clear(_)) | (Self::Clear(_), s @ Self::Straddles(_)) => {
                s
            }
        }
    }
}

/// A uniqueness tube's reading of one transversality enclosure: its
/// [`Clearance`], or `None` where the enclosure is refused. A refused
/// enclosure measured nothing, so its rung is not probed.
pub(crate) fn tube_margin(i: Interval) -> Option<Clearance> {
    i.ends().map(|e| {
        if e.lo() > 0.0 {
            Clearance::Clear(i)
        } else if e.hi() < 0.0 {
            Clearance::Clear(-i)
        } else {
            Clearance::Straddles(i)
        }
    })
}

/// The certified distance of an enclosure from zero: `0` when it
/// straddles or is refused, the vacuous lower bound. That `0` is no
/// measured margin: a band verdict reads it as a decided `Zero`, so a
/// reading that decides must tell a refusal and a straddle from a zero,
/// as [`tube_margin`] does.
/// (The mignitude. `offset_meters::mig` is the same arithmetic read
/// as a coefficient-hull assembly term rather than a decision; noted
/// at both sites.)
pub(crate) fn zero_free_lower_bound(i: Interval) -> f64 {
    i.ends().map_or(0.0, Ends::mig)
}

/// A NURBS wall's certified chart speeds over its whole domain, one per
/// axis: each a [`SupSpeed`] (metres per parameter unit) that is
/// positive and finite, which is what [`NurbsBoxes::chart_speeds`]
/// refuses short of.
#[derive(Clone, Copy, Debug)]
pub struct ChartSpeeds {
    pub(crate) u: SupSpeed<f64>,
    pub(crate) v: SupSpeed<f64>,
}

impl ChartSpeeds {
    /// The larger of the two: a sup over both axes, which is what the
    /// sweep's single chart floor divides by.
    pub(crate) fn max(self) -> SupSpeed<f64> {
        self.u.max(self.v)
    }

    /// A length in metres crossed into chart units per axis,
    /// `(r / s_u, r / s_v)`: the tube pad.
    pub(crate) fn pad(self, meters: f64) -> (f64, f64) {
        (self.u.to_param(meters), self.v.to_param(meters))
    }
}

/// A parameter window `u × v` on a chart: two [`ParamRange`]s, so it has
/// no NaN or inverted side. Every [`NurbsBoxes`] reading takes one. It
/// is minted before anything clamps it to the domain, because a clamp
/// turns an inverted window past a domain end into an ordered point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UvWindow {
    pub(crate) u: ParamRange,
    pub(crate) v: ParamRange,
}

impl UvWindow {
    /// `[u0, u1] × [v0, v1]`, or `None` when either pair has a NaN end
    /// or is inverted: such a pair names no region.
    pub(crate) fn new(u0: f64, u1: f64, v0: f64, v1: f64) -> Option<Self> {
        Some(Self {
            u: ParamRange::new(u0, u1)?,
            v: ParamRange::new(v0, v1)?,
        })
    }

    /// The window two chart points span, in either order, or `None`
    /// when a coordinate is NaN ([`ParamRange::spanning`]).
    pub(crate) fn spanning(a: (f64, f64), b: (f64, f64)) -> Option<Self> {
        Some(Self {
            u: ParamRange::spanning(a.0, b.0)?,
            v: ParamRange::spanning(a.1, b.1)?,
        })
    }
}

/// **The wall's box over a window, read in two steps**
/// ([`NurbsBoxes::rect_read`]): the first-order box, and that box met
/// with the wall's points over the window ([`NurbsBoxes::point_over`]),
/// together [`NurbsBoxes::rect_box`]. The points cost a few times the
/// first-order box, so a reader that decides on the first reads them
/// only where that does not decide.
///
/// Read off the control points ([`NurbsBoxes::framed_read`]) it is one box
/// in both steps.
pub(crate) struct RectRead<'r, 'a, T: CertifiedBounds> {
    boxes: &'r NurbsBoxes<'a, T>,
    w: UvWindow,
    first: Box3,
    /// Whether the second step has anything to add.
    again: bool,
}

impl<T: CertifiedBounds> RectRead<'_, '_, T> {
    /// The first-order box ([`NurbsBoxes::first_order_box`]).
    pub(crate) fn first(&self) -> Box3 {
        self.first
    }

    /// The first-order box met with the wall's points over the window
    /// where those are certified ([`NurbsBoxes::rect_box`]). A point
    /// window's first-order box is its point's enclosure, which a net
    /// restricted to the point only repeats.
    pub(crate) fn met(&self) -> Box3 {
        let w = self.w;
        if !self.again || w.u.start() == w.u.end() && w.v.start() == w.v.end() {
            return self.first;
        }
        let points = self.boxes.points_box(w);
        // Both readings are of the same cut nets, so a window the
        // first-order box certifies has certified points too.
        debug_assert!(
            !(self.first.is_certified() && !points.is_certified()),
            "the first-order box certifies over {w:?} where the points refuse"
        );
        self.first.meet_sound(points)
    }
}

/// Control-net enclosures for a NURBS chart over a parameter rectangle
/// — the ℝ⁴ lane's substrate (module docs).
///
/// Every reading is a hull of control coefficients over the span cells
/// the rectangle touches, so it is a **convexity fact**, never an
/// evaluation: no sampling, no rounding-mode games, and refinement
/// shrinks it. The point box uses the Cartesian net directly (positive
/// weights make `S` a convex combination of the local control points,
/// which is exactly the rational hull property); the derivative box
/// is the hull of the quotient bound's coefficient ratios over each
/// cell's net cut to the rectangle ([`CellNet::cut`]), so it shrinks with the
/// rectangle below a span cell too.
///
/// The cells are the surface's own, or a [`CellGrid`]'s: the same
/// surface's net refined in certification arithmetic, whose finer cells
/// read tighter hulls. Evaluation ([`NurbsBoxes::rect_box`]'s midpoint)
/// and the boundary rows always read the surface itself.
#[derive(Clone, Debug)]
pub(crate) struct NurbsBoxes<'a, T: CertifiedBounds> {
    surface: &'a NurbsSurface<T>,
    grid: Option<&'a CellGrid>,
    /// The frame every net and point is written in: the world's, or one
    /// against a partner ([`Self::seated_at`], [`Self::in_seat`]).
    seat: Option<Seat>,
    /// What is read once of the cells, written in that frame.
    held: Rc<Held>,
    /// The frames asked, and what is held of the cells in each.
    seated: Rc<InFrames>,
    /// The control points the readings so far have read
    /// ([`Self::read_so_far`]), one count for the wall in every frame.
    read: Rc<std::cell::Cell<usize>>,
}

/// The frames [`NurbsBoxes::seated_at`] has found, by what the partner
/// turns with (each enclosure's ends, `None` where it does not certify) and
/// then by station, each with what is held of the wall in it.
type InFrames = RefCell<Vec<([Option<(f64, f64)>; 6], Stations)>>;

/// One partner's frames, by station.
type Stations = std::collections::BTreeMap<(u32, u32), (Seat, Rc<Held>)>;

/// **[`NurbsBoxes`]' readings in one frame, each made on its first use.**
#[derive(Debug)]
struct Held {
    /// Each span cell's whole net, row-major by `(su, sv)` over the cell
    /// knots' span indices, built on its first read: a function of the
    /// cell alone, which every rectangle touching the cell reads whole.
    nets: CellNets<CellNet>,
    /// Each span cell's point net ([`NurbsBoxes::jet`]), likewise.
    points: CellNets<CellPointAt>,
    /// Each span cell's second-order nets ([`NurbsBoxes::jet`]), likewise.
    seconds: CellNets<CellSecondNet<Interval>>,
    /// The surface's knot values lifted to certification arithmetic,
    /// for [`NurbsBoxes::first_order_box`]'s midpoint, on the first read.
    knots: OnceCell<(Knots<Interval>, Knots<Interval>)>,
    /// The same knot values as `f64`s where every one is a point, for
    /// the midpoint's double-word reading ([`super::compensated`]).
    point_knots: OnceCell<Option<(Vec<f64>, Vec<f64>)>>,
}

impl Held {
    /// Nothing read yet of the cells over these knots.
    fn over(knots: (&KnotVector, &KnotVector)) -> Self {
        Self {
            nets: CellNets::over(knots),
            points: CellNets::over(knots),
            seconds: CellNets::over(knots),
            knots: OnceCell::new(),
            point_knots: OnceCell::new(),
        }
    }
}

/// **The frame a wall is written in over a window against a partner,
/// before it is boxed.**
///
/// Against another spline wall it is one of the two walls' own, its normal
/// and its tangent at a station of its chart ([`NurbsBoxes::own_seat`]).
///
/// Against any other partner ([`NurbsBoxes::seated_at`]) it is the
/// partner's own at the window's [`station`], its axis where it has one
/// (a plane's normal) and the direction from its centre or axis to the
/// wall's point there, with the wall's tangent across a sphere's. Each is a function of the
/// two surfaces' geometry and of the wall's chart, which a rigid map
/// leaves alone, so a map of the pair, however either surface's frame is
/// stored, moves a wall's boxes in it by rounding alone.
///
/// One frame for the whole wall would not do: a wall that turns about its
/// partner stands along it at one place alone, and a box widens by the
/// tilt between the two.
///
/// It is written about a point of the wall and not the partner's centre,
/// which can stand many times the wall's size off it: written about the
/// wall, a control point rounds at the wall's scale, and so does every
/// derivative read off the net.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seat {
    /// The wall's point: its first control point.
    pivot: [Interval; 3],
    /// Three orthonormal axes, enclosed; the third a curved partner's,
    /// where it has one, or a wall's own normal.
    axes: [[Interval; 3]; 3],
}

/// How many steps of the wall's knot rectangle a window's middle is
/// rounded to, on each axis, for the frame it is read in ([`station`]).
/// Windows of one step share their frame and the nets written in it. That
/// is sound of any frame: a box holds the wall over the window whichever
/// orthonormal frame it is taken in, and the frame decides its width
/// alone. What sharing costs is the wall's turn over half a step.
// work-bound: unspendable — no loop: a grid's step, and how wide a box is turns on it
const STATIONS: u32 = 16;

/// [`STATIONS`], for the frames two walls are held apart in
/// ([`NurbsBoxes::own_seat`]). Both walls are written in the frame of each
/// station of each, so it takes fewer.
// work-bound: unspendable — no loop: a grid's step, and how wide a box is turns on it
const OWN_STATIONS: u32 = 4;

/// The most cells of a window whose nets are written in a frame that is one
/// of many ([`NurbsBoxes::framed_read`]); a window over more is read off its
/// control points where they lie about it ([`FRAMED_REACH`]). Either box
/// holds the wall, so what turns on this is how much of its budget a search
/// spends.
// work-bound: unspendable — no loop: which of two readings a window gets, and how wide its box is turns on it
const FRAMED_CELLS: usize = 4;

/// How far along each axis a window's control points may reach, in its
/// lengths, for the window to be read off them ([`NurbsBoxes::framed_read`]).
/// A window at a knot that others stand at, or a hair from, touches cells
/// much smaller than those its control points are of, however small it is.
/// Their box would not narrow with it, and a search would cut on to its
/// floor. Either box holds the wall, as for [`FRAMED_CELLS`].
const FRAMED_REACH: f64 = 4.0;

/// How many of the spans `within` of `k` are cells: those not empty.
fn cells_of(k: &KnotVector, within: core::ops::RangeInclusive<usize>) -> usize {
    within.filter(|&i| k.span_is_nonempty(i)).count()
}

/// The step nearest the middle of `r`, of the range `(from, to)` cut in
/// `steps`, and its parameter; the ends are steps, where a wall's nodes and
/// rims stand.
fn station(r: ParamRange, (from, to): (f64, f64), steps: u32) -> (u32, f64) {
    let width = to - from;
    let at = geom_core::bracket_mid((r.start(), r.end()));
    let share = ((at - from) / width).clamp(0.0, 1.0);
    let step = (0..steps)
        .find(|&k| share * f64::from(steps) < f64::from(k) + 0.5)
        .unwrap_or(steps);
    (step, at_step(step, (from, to), steps))
}

/// The parameter of step `step` of `steps` over the range `(from, to)`.
fn at_step(step: u32, (from, to): (f64, f64), steps: u32) -> f64 {
    (from + (to - from) * (f64::from(step) / f64::from(steps))).clamp(from, to)
}

/// The share of the longest direction in hand below which one gives a
/// [`Seat`] no axis: past the rounding of a wall 1e9 times its size off
/// the origin.
const SEAT_SHARE: f64 = 1.0 / 1_048_576.0;

/// The first of `parts` longer than `least`, as a unit vector to rounding.
fn first_long(parts: impl IntoIterator<Item = [f64; 3]>, least: f64) -> Option<[f64; 3]> {
    parts
        .into_iter()
        .find(|&d| length(d) > least)
        .map(|d| d.map(|x| x / length(d)))
}

/// `‖d‖`, to rounding.
fn length([x, y, z]: [f64; 3]) -> f64 {
    (x.powi(2) + y.powi(2) + z.powi(2)).sqrt()
}

/// The part of `d` across the unit vector `n`.
fn across(d: [f64; 3], n: [f64; 3]) -> [f64; 3] {
    let along = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
    core::array::from_fn(|k| d[k] - along * n[k])
}

/// The world axis most across the unit vector `n`.
fn world_across(n: [f64; 3]) -> [f64; 3] {
    let n = n.map(f64::abs);
    let k = (0..3).fold(0, |k, j| if n[j] < n[k] { j } else { k });
    core::array::from_fn(|j| if j == k { 1.0 } else { 0.0 })
}

/// `d` as a unit vector.
fn unit(d: [Interval; 3]) -> [Interval; 3] {
    let length = dot(&d, &d).sqrt();
    d.map(|x| x / length)
}

impl Seat {
    /// **The frame against a partner that `turns`**, about `pivot`, at a
    /// point of the wall `reach` from the partner's centre, where the
    /// wall's chart runs along `run`, each as long as the wall is over it.
    /// With no axis, the direction from the centre serves for one. The
    /// next axis is the first of `reach` and `run` with a part across it
    /// ([`SEAT_SHARE`]), squared against it in interval arithmetic, so the
    /// three enclose one orthonormal frame.
    ///
    /// Where none has such a part, the wall over the window is a line's
    /// width about the axis, or stands at the centre; the world's axes
    /// serve.
    fn at(
        pivot: [f64; 3],
        turns: super::residual::Turns,
        reach: [f64; 3],
        run: [[f64; 3]; 2],
    ) -> Self {
        // Where along its axis a cylinder's origin is stored is a choice.
        let reach = turns.axis.map_or(reach, |a| {
            across(reach, a.map(geom_core::interval::middle_of))
        });
        let legs = [reach, run[0], run[1]];
        let longest = legs.map(length).into_iter().fold(0.0, f64::max);
        let least = SEAT_SHARE * longest;
        let axis = turns.axis.unwrap_or_else(|| {
            unit(
                first_long(legs, least)
                    .unwrap_or([0.0, 0.0, 1.0])
                    .map(Interval::point),
            )
        });
        Self::on(pivot, axis, legs, least)
    }

    /// **The frame about `pivot` on the unit vector `axis`** and the first
    /// of `legs` with a part longer than `least` across it.
    fn on(pivot: [f64; 3], axis: [Interval; 3], legs: [[f64; 3]; 3], least: f64) -> Self {
        let near = axis.map(geom_core::interval::middle_of);
        let first = first_long(legs.map(|l| across(l, near)), least)
            .unwrap_or_else(|| world_across(near))
            .map(Interval::point);
        let along = dot(&first, &axis);
        let first = unit(core::array::from_fn(|k| first[k] - along * axis[k]));
        let [a, b] = [axis, first].map(|[x, y, z]| Vec3::new(x, y, z));
        let second = a.cross(b);
        Self {
            pivot: pivot.map(Interval::point),
            axes: [first, [second.x, second.y, second.z], axis],
        }
    }

    /// **The frame about `pivot` on the directions `a` and `b`**, `a`
    /// nonzero.
    pub(crate) fn along(pivot: Point3<f64>, a: Vec3<f64>, b: Vec3<f64>) -> Self {
        let [a, b] = [a, b].map(|d| [d.x, d.y, d.z]);
        let least = SEAT_SHARE * length(b);
        let axis = unit(a.map(Interval::point));
        Self::on([pivot.x, pivot.y, pivot.z], axis, [b; 3], least)
    }

    /// The world vector `d` in the frame.
    pub(crate) fn turn(&self, d: &[Interval; 3]) -> [Interval; 3] {
        self.axes.each_ref().map(|e| dot(d, e))
    }

    /// The world point `p` in the frame.
    pub(crate) fn point(&self, p: [Interval; 3]) -> [Interval; 3] {
        self.turn(&core::array::from_fn(|k| p[k] - self.pivot[k]))
    }

    /// The homogeneous world point `(w·p, w)` in the frame.
    fn homogeneous(&self, [x, y, z, w]: [Interval; 4]) -> [Interval; 4] {
        let [o0, o1, o2] = self.pivot;
        let [x, y, z] = self.turn(&[x - w * o0, y - w * o1, z - w * o2]);
        [x, y, z, w]
    }
}

/// [`NurbsBoxes`]'s whole-cell readings, `v`-span count wide.
#[derive(Debug)]
struct CellNets<X> {
    nv: usize,
    cells: Vec<OnceCell<Option<X>>>,
}

impl<X> CellNets<X> {
    fn over((ku, kv): (&KnotVector, &KnotVector)) -> Self {
        let (nu, nv) = (ku.knots().len(), kv.knots().len());
        Self {
            nv,
            cells: (0..nu * nv).map(|_| OnceCell::new()).collect(),
        }
    }

    /// Cell `(su, sv)`'s net, built by `build` on the first read.
    fn get(&self, (su, sv): (usize, usize), build: impl FnOnce() -> Option<X>) -> Option<&X> {
        if sv >= self.nv {
            return None;
        }
        self.cells
            .get(su * self.nv + sv)?
            .get_or_init(build)
            .as_ref()
    }

    /// How many cells' nets have been built.
    #[cfg(test)]
    fn built(&self) -> usize {
        self.cells.iter().filter(|c| c.get().is_some()).count()
    }
}

impl<'a, T: CertifiedBounds> NurbsBoxes<'a, T> {
    /// Wrap a surface, reading its own cells.
    pub(crate) fn new(surface: &'a NurbsSurface<T>) -> Self {
        Self::reading(surface, None)
    }

    /// Wrap a surface, reading the cells of `grid`, a refinement of this
    /// surface's net ([`CellGrid::refined`]).
    pub(crate) fn on_grid(surface: &'a NurbsSurface<T>, grid: &'a CellGrid) -> Self {
        Self::reading(surface, Some(grid))
    }

    fn reading(surface: &'a NurbsSurface<T>, grid: Option<&'a CellGrid>) -> Self {
        let knots = grid.map_or_else(
            || (surface.knots_u_f64_interim(), surface.knots_v_f64_interim()),
            |g| (&g.ku, &g.kv),
        );
        Self {
            surface,
            grid,
            seat: None,
            held: Rc::new(Held::over(knots)),
            seated: Rc::default(),
            read: Rc::default(),
        }
    }

    /// **The frame the wall is read in over the window `w` against a
    /// partner that `turns`** ([`Seat`]), **and the wall boxed in it**,
    /// each found once for each station: every control point is written in
    /// the frame and only then boxed, so a box is a function of the wall
    /// against that frame. A world box turned into the frame is wider by
    /// as much as the pair sits askew to the world's axes.
    pub(crate) fn seated_at(&self, turns: super::residual::Turns, w: UvWindow) -> (Seat, Self) {
        let domain = self.domain();
        let [(ku, u), (kv, v)] =
            [(w.u, domain.u), (w.v, domain.v)].map(|(r, over)| station(r, over, STATIONS));
        // A centre or an axis that does not certify is one key, whatever its
        // ends: the partner written in the frame refuses with it.
        let ends = |x: Interval| x.ends().map(Ends::pair);
        // No bound of a unit vector: the ends of an axis there is not.
        let axis = turns.axis.map_or([Some((2.0, 2.0)); 3], |a| a.map(ends));
        let [c0, c1, c2] = turns.centre.map(ends);
        let ends = [c0, c1, c2, axis[0], axis[1], axis[2]];
        let mut all = self.seated.borrow_mut();
        let k = all.iter().position(|(e, _)| *e == ends).unwrap_or_else(|| {
            all.push((ends, Stations::new()));
            all.len() - 1
        });
        let (seat, held) = all[k].1.entry((ku, kv)).or_insert_with(|| {
            let seat = self.frame_at(turns, (u, v));
            (seat, Rc::new(Held::over(self.cell_knots())))
        });
        let seated = Self {
            surface: self.surface,
            grid: self.grid,
            seat: Some(*seat),
            held: Rc::clone(held),
            seated: Rc::clone(&self.seated),
            read: Rc::clone(&self.read),
        };
        (*seat, seated)
    }

    /// `surface`, on its own cells, boxed in the frame `seat`
    /// ([`Self::in_seat`]).
    pub(crate) fn written_in(surface: &'a NurbsSurface<T>, seat: Seat) -> Self {
        Self::new(surface).in_seat(seat)
    }

    /// The wall boxed in the frame `seat`, about its pivot, on the cells
    /// that it is read on here.
    pub(crate) fn in_seat(&self, seat: Seat) -> Self {
        Self {
            seat: Some(seat),
            held: Rc::new(Held::over(self.cell_knots())),
            ..self.clone()
        }
    }

    /// How many cells the wall is read on: its nonempty spans.
    pub(crate) fn span_cells(&self) -> usize {
        let spans = |k: &KnotVector| cells_of(k, k.first_span()..=k.last_span());
        let (ku, kv) = self.cell_knots();
        spans(ku) * spans(kv)
    }

    /// The step of [`OWN_STATIONS`] that the window `w` is read at, on each
    /// axis.
    pub(crate) fn own_station(&self, w: UvWindow) -> (u32, u32) {
        let domain = self.domain();
        let step = |r, over| station(r, over, OWN_STATIONS).0;
        (step(w.u, domain.u), step(w.v, domain.v))
    }

    /// **The wall's own frame at a station**: its normal there and its
    /// tangent along `u`. Both are functions of the wall's shape and its
    /// chart, so a rigid map turns the frame with the wall, to rounding.
    ///
    /// Where the chart has no normal, at a pole or a cusp, the frame is that
    /// of the nearest station which has one. Any frame is sound; this one
    /// only has to turn with the wall. A chart with none at any station is
    /// taken for a line's width: the frame is along its longer run, and the
    /// two directions across that are the world's, since the wall has none.
    pub(crate) fn own_seat(&self, station: (u32, u32)) -> Seat {
        let domain = self.domain();
        let off = |(u, v): (u32, u32)| u.abs_diff(station.0).pow(2) + v.abs_diff(station.1).pow(2);
        let mut ways: Vec<(u32, u32)> = (0..=OWN_STATIONS)
            .flat_map(|u| (0..=OWN_STATIONS).map(move |v| (u, v)))
            .collect();
        ways.sort_by_key(|&at| off(at));
        let at = |(u, v): (u32, u32)| {
            let at = |k, over| at_step(k, over, OWN_STATIONS);
            self.runs_at((at(u, domain.u), at(v, domain.v)))
        };
        let framed = ways.into_iter().map(at).find_map(|[su, sv]| {
            let [a, b] = [su, sv].map(|[x, y, z]| Vec3::new(x, y, z));
            let n = a.cross(b);
            let longest = length(su).max(length(sv));
            (n.norm() > SEAT_SHARE * longest.powi(2))
                .then(|| ([n.x, n.y, n.z], [su, su, sv], SEAT_SHARE * length(su)))
        });
        let (axis, legs, least) = framed.unwrap_or_else(|| {
            let [su, sv] = at(station);
            let longest = length(su).max(length(sv));
            let axis = first_long([su, sv], 0.5 * longest).unwrap_or([0.0, 0.0, 1.0]);
            (axis, [su, su, sv], SEAT_SHARE * longest)
        });
        Seat::on(self.pivot(), unit(axis.map(Interval::point)), legs, least)
    }

    /// The point a wall is written about: its first control point.
    fn pivot(&self) -> [f64; 3] {
        let first = self.surface.control().first();
        first.map_or([0.0; 3], |p| [p.x, p.y, p.z].map(certified_lo))
    }

    /// The wall's two partials at a chart point, to rounding, each as long
    /// as the wall is over its parameter; zero where the net refuses.
    fn runs_at(&self, at: (f64, f64)) -> [[f64; 3]; 2] {
        self.first_jet_at(at)
            .map_or([[0.0; 3]; 2], |j| self.runs(&j))
    }

    /// The wall's first-order jet at a chart point, in the world's frame.
    fn first_jet_at(&self, (u, v): (f64, f64)) -> Option<geom::SurfaceJet<Interval>> {
        let w = UvWindow::new(u, u, v, v)?;
        Self::reading(self.surface, self.grid).jet(w, JetOrder::First)
    }

    /// The partials of `jet` over the whole chart ([`Self::runs_at`]).
    fn runs(&self, jet: &geom::SurfaceJet<Interval>) -> [[f64; 3]; 2] {
        let domain = self.domain();
        [(jet.du, domain.u), (jet.dv, domain.v)].map(|(d, (from, to))| {
            [d.x, d.y, d.z].map(|x| geom_core::interval::middle_of(x) * (to - from))
        })
    }

    /// The [`Seat`] at the chart point `(u, v)`.
    fn frame_at(&self, turns: super::residual::Turns, at: (f64, f64)) -> Seat {
        let mid = geom_core::interval::middle_of::<Interval>;
        let [x, y, z] = turns.centre;
        let (reach, runs) = self
            .first_jet_at(at)
            .map_or(([0.0; 3], [[0.0; 3]; 2]), |j| {
                (
                    [j.point.x - x, j.point.y - y, j.point.z - z].map(mid),
                    self.runs(&j),
                )
            });
        Seat::at(self.pivot(), turns, reach, runs)
    }

    /// The `u` and `v` vectors the cells are spans of.
    fn cell_knots(&self) -> (&'a KnotVector, &'a KnotVector) {
        match self.grid {
            Some(g) => (&g.ku, &g.kv),
            None => (
                self.surface.knots_u_f64_interim(),
                self.surface.knots_v_f64_interim(),
            ),
        }
    }

    /// The control block of the cell at spans `(su, sv)`, with its two
    /// spans; `None` for an empty span (it covers no parameters) or a
    /// read that leaves the net.
    fn cell(&self, su: usize, sv: usize) -> Option<(&CellNet, (Span<'a>, Span<'a>))> {
        let (ku, kv) = self.cell_knots();
        let spans = (ku.span(su)?, kv.span(sv)?);
        let net = self.held.nets.get((su, sv), || {
            #[cfg(test)]
            tests::WHOLE_NETS.with(|n| n.set(n.get() + 1));
            Some(CellNet::of_block(&self.block(su, sv)?))
        })?;
        Some((net, spans))
    }

    /// The control block of the cell at spans `(su, sv)`: the grid's
    /// entries, or the surface's own window's.
    fn block(&self, su: usize, sv: usize) -> Option<Block<'a>> {
        match self.grid {
            Some(g) => Block::of_spans(
                (g.ku.span(su)?, g.kv.span(sv)?),
                g.kv.control_count(),
                |k| {
                    let (p, w, h) = g.entry(k)?;
                    Some(match &self.seat {
                        Some(s) => (s.point(p), w, Some(s.homogeneous(h))),
                        None => (p, w, Some(h)),
                    })
                },
            ),
            None => Block::of_cell(self.surface.window(su, sv)?, self.seat.as_ref()),
        }
    }

    /// **The work the readings so far have done**, in control points: each
    /// reading of a span cell counts that cell's net, whatever it reads of
    /// it and in whichever frame ([`Self::seated_at`]), so a count bounds
    /// the arithmetic where a count of cells swept does not.
    pub(crate) fn read_so_far(&self) -> usize {
        self.read.get()
    }

    /// Counts one reading of a span cell ([`Self::read_so_far`]).
    fn count_read(&self) {
        let (ku, kv) = self.cell_knots();
        self.read
            .set(self.read.get() + (ku.degree() + 1) * (kv.degree() + 1));
    }

    /// The surface boxed.
    pub(crate) fn surface(&self) -> &'a NurbsSurface<T> {
        self.surface
    }

    /// The wall's `{u, v}` chart speeds over its whole domain, each
    /// [`NurbsBoxes::speed_sup`]: a function of the geometry, which a
    /// rigid map moves by its rounding width.
    ///
    /// # Errors
    ///
    /// [`ChartSpeedRefusal::Zero`] when an axis's speed is zero (the wall
    /// is constant along it) and [`ChartSpeedRefusal::NotFinite`] when it
    /// has no finite bound, `u` before `v`.
    pub(crate) fn chart_speeds(&self) -> Result<ChartSpeeds, SsiError> {
        let domain = UvWindow {
            u: self.surface.knots_u_f64_interim().domain_range(),
            v: self.surface.knots_v_f64_interim().domain_range(),
        };
        let speed = |axis: ChartAxis| {
            let m = self.speed_sup(domain, axis == ChartAxis::U);
            if !m.is_finite() {
                Err(SsiError::ChartSpeed(ChartSpeedRefusal::NotFinite { axis }))
            } else if m <= 0.0 {
                Err(SsiError::ChartSpeed(ChartSpeedRefusal::Zero { axis }))
            } else {
                Ok(SupSpeed::new(m))
            }
        };
        Ok(ChartSpeeds {
            u: speed(ChartAxis::U)?,
            v: speed(ChartAxis::V)?,
        })
    }

    /// The (span_u, span_v) cell range touched by the window, with the
    /// window as clamped.
    ///
    /// The rectangle is **clamped to the knot domains** first. Callers
    /// pad windows by a tube radius, which routinely pushes them past
    /// the clamped ends; a parameter outside the domain has no span,
    /// and letting that refuse the enclosure would make every branch
    /// that reaches a surface edge fail its own uniqueness tube. The
    /// clamp is sound because the objects being enclosed — a pcurve, a
    /// foot point — cannot leave the domain either.
    fn cells(&self, w: UvWindow) -> CellRange {
        let (ku, kv) = self.cell_knots();
        let clamped = self.clamped(w);
        let (cu, cv) = (clamped.u, clamped.v);
        // `span_range` answers in validated spans, but a cell RANGE is
        // what this returns: the interior of the rectangle is neither
        // end, so the two ends' proofs do not cover it. The callers
        // re-derive each cell's window with `NurbsSurface::window`,
        // which is also what skips the empty spans in between — hence
        // indices here, and the pair read back out.
        let (u_lo, u_hi) = ku.span_range(cu);
        let (v_lo, v_hi) = kv.span_range(cv);
        CellRange {
            u: (u_lo.index(), u_hi.index()),
            v: (v_lo.index(), v_hi.index()),
            clamped,
        }
    }

    /// [`NurbsBoxes::cells`], from the span ending at the window's lower
    /// end along an axis of no width that lies on an interior knot, which
    /// touches that span as it does the one starting there.
    fn cells_touched(&self, w: UvWindow) -> CellRange {
        let range = self.cells(w);
        let (ku, kv) = self.cell_knots();
        let widened = |k: &KnotVector, r: ParamRange, (lo, hi): (usize, usize)| {
            if r.start() < r.end() {
                return (lo, hi);
            }
            let below = k.knots().partition_point(|&t| t < r.start());
            (below.checked_sub(1).map_or(lo, |s| s.min(lo)), hi)
        };
        CellRange {
            u: widened(ku, range.clamped.u, range.u),
            v: widened(kv, range.clamped.v, range.v),
            clamped: range.clamped,
        }
    }

    /// The wall's knot rectangle.
    pub(crate) fn domain(&self) -> super::exhaust::UvRect {
        super::exhaust::UvRect {
            u: self.surface.knots_u_f64_interim().domain(),
            v: self.surface.knots_v_f64_interim().domain(),
        }
    }

    /// The window clamped to the knot domains.
    fn clamped(&self, w: UvWindow) -> UvWindow {
        UvWindow {
            u: w.u
                .clamp_to(self.surface.knots_u_f64_interim().domain_range()),
            v: w.v
                .clamp_to(self.surface.knots_v_f64_interim().domain_range()),
        }
    }

    /// A certified box for `∂S/∂u` (or `∂S/∂v`) over the rectangle: per
    /// span cell, the hull of the quotient `S_d = N_d/W²`'s coefficient
    /// ratios ([`CellNet::derivative_box`]). Each cell is also cut to the
    /// part of the rectangle inside it ([`CellNet::cut`]) and the two
    /// boxes met, so the box shrinks with the rectangle below a span
    /// cell and is never wider than the whole cell's. Refused when a
    /// weight-power coefficient touches zero (interval arithmetic
    /// refuses the divisor) or the net is malformed. The boundary pass reads a
    /// directional partial off
    /// it; the chart readings take norms from the same cut
    /// ([`NurbsBoxes::speed_sup`]).
    pub(crate) fn deriv_box(&self, w: UvWindow, along_u: bool) -> Box3 {
        self.deriv_hull(w, along_u, true)
    }

    /// [`NurbsBoxes::deriv_box`] read off every touched cell's whole net,
    /// without the cut: the exhaustiveness sweep's derivative box, whose
    /// slack the sweep's seeding is pinned against.
    pub(crate) fn cell_deriv_box(&self, w: UvWindow, along_u: bool) -> Box3 {
        self.deriv_hull(w, along_u, false)
    }

    /// [`NurbsBoxes::deriv_box`] over the CLOSED rectangle, each part read
    /// through the cells it has width in: a cell the rectangle meets only
    /// along an edge, in an axis where the rectangle has width, is not
    /// read, so a rectangle ending on a knot is read through its own
    /// span's polynomial up to and including that knot. `∂S` is that
    /// polynomial's derivative there (the one-sided derivative from
    /// inside the rectangle), which is what a continuity argument over
    /// the closed rectangle needs; the neighbouring span's derivative at
    /// a kink is not a value `∂S` takes on it. An axis of zero width
    /// keeps every cell it touches, both beside a knot it lies on, so a
    /// piece of a crease line reads the derivative from each side.
    pub(crate) fn deriv_box_closed(&self, w: UvWindow, along_u: bool) -> Box3 {
        let range = self.cells_touched(w);
        let clamped = range.clamped;
        let (ku, kv) = self.cell_knots();
        let meets = |k: &KnotVector, span: Span<'_>, r: ParamRange| {
            let (lo, hi) = (r.start(), r.end());
            let t = k.knots();
            let ends = t.get(span.index()).zip(t.get(span.index() + 1));
            lo == hi || ends.is_some_and(|(&ta, &tb)| lo.max(ta) < hi.min(tb))
        };
        self.fold_cells_where(
            range,
            Some((along_u, !along_u)),
            |(su, sv)| meets(ku, su, clamped.u) && meets(kv, sv, clamped.v),
            |net| net.derivative_box(along_u),
            Box3::meet_enclosure,
            Box3::hull,
        )
        .unwrap_or_else(refused_box)
    }

    /// Whether the surface's first partials are continuous inside the
    /// window: no crease ([`Knots::crease_values`], an interior knot of
    /// multiplicity at least the degree; a spline, rational or not, is
    /// `C^(p−m)` across a knot of multiplicity `m`) may lie strictly
    /// inside it, on either axis.
    pub(crate) fn first_order_continuous_in(&self, w: UvWindow) -> bool {
        let smooth = |k: &Knots<T>, r: ParamRange| {
            k.crease_values().iter().all(|c| {
                c.certified_bracket()
                    .is_some_and(|c| c.hi() <= r.start() || c.lo() >= r.end())
            })
        };
        smooth(self.surface.knot_values_u(), w.u) && smooth(self.surface.knot_values_v(), w.v)
    }

    /// Whether a crease lies under an axis of the window that has no
    /// width, so that the window lies on the crease line (a crease whose
    /// value does not certify counts as under it).
    pub(crate) fn on_a_crease(&self, w: UvWindow) -> bool {
        let on = |k: &Knots<T>, r: ParamRange| {
            r.start() == r.end()
                && k.crease_values().iter().any(|c| {
                    c.certified_bracket()
                        .is_none_or(|c| c.lo() <= r.start() && r.start() <= c.hi())
                })
        };
        on(self.surface.knot_values_u(), w.u) || on(self.surface.knot_values_v(), w.v)
    }

    /// The derivative box over the rectangle, each touched cell's net cut
    /// to it or read whole.
    fn deriv_hull(&self, w: UvWindow, along_u: bool, cut: bool) -> Box3 {
        // Both boxes enclose `S_d` over the window's part of the cell,
        // so their meet does, and it is never wider than the whole
        // cell's: a zero the whole cell reads exactly stays exact.
        self.fold_cells(
            w,
            cut.then_some((along_u, !along_u)),
            |net| net.derivative_box(along_u),
            Box3::meet_enclosure,
            Box3::hull,
        )
        .unwrap_or_else(refused_box)
    }

    /// **The wall's jet over the closed rectangle, to `order`**: its
    /// point, and from [`JetOrder::First`] its first partials and from
    /// [`JetOrder::Second`] its second, each enclosed per coordinate;
    /// every channel past `order` is [`Interval::refused`]. On every
    /// nonempty span cell the rectangle touches, each quantity's net over
    /// the cell is restricted to the rectangle's part of the cell, a side
    /// of no width read at its one value, so a rectangle that is a point
    /// reads the jet there and a crease line's stretch the line's own,
    /// and read as the hull of its coefficient ratios; the cells'
    /// readings are hulled. The nets: the point's [`CellPointAt`]; the
    /// first partials' the cell's [`CellNet`] quotients (the regularity
    /// readings' own) on a rational cell, and on a polynomial one the
    /// point net's own, at their degree ([`CellPointNet`]); the second
    /// partials' a [`CellSecondNet`]. A
    /// reading is a convex combination of the restricted net's
    /// coefficients, so its width follows the rectangle and the wall's
    /// shape over it, never the parameter's width times the basis'
    /// growth, which is what moved an interval-parameter evaluation
    /// with the wall's distance from the origin.
    ///
    /// **Which cells a knot reads.** The cell range is
    /// [`KnotVector::span_range`]'s: a knot read as a rectangle's lower
    /// end (or both ends, a point or a line on it) falls in the span it
    /// starts, so only that span reads it; read as the upper end of a
    /// rectangle of positive width, it is also the right span's lower
    /// end, read there as a side of no width, so both spans' polynomials
    /// are read at it. Across a crease the point agrees from both sides,
    /// and the partials are each span's own.
    ///
    /// `None` for a rectangle not inside the knot rectangle (no reading
    /// here clamps it) or a refused cell; a refused restriction or ratio
    /// leaves its channel uncertified.
    pub(crate) fn jet(&self, w: UvWindow, order: JetOrder) -> Option<geom::SurfaceJet<Interval>> {
        self.jet_over(w, None, order)
    }

    /// **[`Self::jet`] read from inside `cell`**, a rectangle holding `w`:
    /// only the spans `cell` meets in more than their ends are read. On a
    /// knot at a side of `cell` each partial is then the limit from inside,
    /// where [`Self::jet`] reads the upper span's at a point or a line on
    /// it, and both spans' at a rectangle ending there. `None` also where
    /// `w` is not inside `cell`.
    pub(crate) fn jet_within(
        &self,
        w: UvWindow,
        cell: UvWindow,
        order: JetOrder,
    ) -> Option<geom::SurfaceJet<Interval>> {
        let inside = |r: ParamRange, of: ParamRange| of.start() <= r.start() && r.end() <= of.end();
        (self.clamped(cell) == cell && inside(w.u, cell.u) && inside(w.v, cell.v))
            .then(|| self.jet_over(w, Some(cell), order))
            .flatten()
    }

    /// [`Self::jet`], or [`Self::jet_within`] a cell.
    fn jet_over(
        &self,
        w: UvWindow,
        cell: Option<UvWindow>,
        order: JetOrder,
    ) -> Option<geom::SurfaceJet<Interval>> {
        if self.clamped(w) != w {
            return None;
        }
        self.jet_of_cells(w, cell, order)
    }

    /// **The jet of the wall carried past its sides**, over any closed
    /// rectangle: [`Self::jet`] on the part of it on the wall, and past a
    /// side the jet of the polynomials of the cells at that side, read off
    /// their nets over the rectangle ([`CellPointNet::carried`]). Across
    /// an interior knot the carried cells join as smoothly as the wall
    /// does, the join being an identity along the knot's line. No point
    /// past a side is a point of the wall.
    pub(crate) fn jet_carried(
        &self,
        w: UvWindow,
        order: JetOrder,
    ) -> Option<geom::SurfaceJet<Interval>> {
        self.jet_of_cells(w, None, order)
    }

    /// The jet over `w` of every cell that it meets, or of those alone
    /// that `cell` meets in more than their ends: what [`Self::jet`],
    /// [`Self::jet_within`] and [`Self::jet_carried`] each read.
    fn jet_of_cells(
        &self,
        w: UvWindow,
        cell: Option<UvWindow>,
        order: JetOrder,
    ) -> Option<geom::SurfaceJet<Interval>> {
        let (ku, kv) = self.cell_knots();
        let range = self.cells(cell.unwrap_or(w));
        let met = |k: &KnotVector, span: usize, of: Option<ParamRange>| {
            of.is_none_or(|of| {
                of.start() == of.end()
                    || k.knots()
                        .get(span)
                        .zip(k.knots().get(span + 1))
                        .is_some_and(|(&a, &b)| of.start().max(a) < of.end().min(b))
            })
        };
        let cut = |k: &KnotVector, span: usize, r: ParamRange| {
            let (&ta, &tb) = k.knots().get(span).zip(k.knots().get(span + 1))?;
            // The cell at a side reads on past it.
            let (first, last) = k.domain();
            let (a, b) = (
                if ta > first {
                    r.start().max(ta)
                } else {
                    r.start()
                },
                if tb < last { r.end().min(tb) } else { r.end() },
            );
            // A side met in no point keeps the cell out; the whole span is
            // read uncut.
            Some((a <= b).then_some((a != ta || b != tb).then_some(((ta, tb), (a, b)))))
        };
        let refused = || {
            Vec3::new(
                Interval::refused(),
                Interval::refused(),
                Interval::refused(),
            )
        };
        let mut out: Option<geom::SurfaceJet<Interval>> = None;
        for su in range.u.0..=range.u.1 {
            for sv in range.v.0..=range.v.1 {
                if !(ku.span_is_nonempty(su) && kv.span_is_nonempty(sv)) {
                    continue;
                }
                if !(met(ku, su, cell.map(|c| c.u)) && met(kv, sv, cell.map(|c| c.v))) {
                    continue;
                }
                let (Some(cu), Some(cv)) = (cut(ku, su, w.u)?, cut(kv, sv, w.v)?) else {
                    continue;
                };
                self.count_read();
                // A cell read past its span is its polynomials' own net
                // there, read whole.
                let past = [cu, cv]
                    .into_iter()
                    .flatten()
                    .any(|((ta, tb), (a, b))| a < ta || b > tb);
                let ends = (cu, cv);
                let cuts = if past { (None, None) } else { ends };
                let at = self.held.points.get((su, sv), || {
                    let block = self.block(su, sv)?;
                    Some(CellPointAt {
                        frame: block.frame,
                        net: block.read(cell_point_net)?,
                    })
                })?;
                let carried = past.then(|| at.net.carried(ends));
                let net = carried.as_ref().unwrap_or(&at.net);
                let p = ratio_hull(&net.cut(cuts)?)?;
                let c = |k: usize, x: Interval| Interval::point(at.frame[k]) + x;
                let mut piece = geom::SurfaceJet {
                    point: Point3::new(c(0, p.x), c(1, p.y), c(2, p.z)),
                    du: refused(),
                    dv: refused(),
                    duu: refused(),
                    duv: refused(),
                    dvv: refused(),
                };
                if order != JetOrder::Point {
                    let [du, dv] = if net.polynomial() {
                        net.cut_first(cuts)?
                    } else {
                        let raised = self.cell(su, sv)?.0.raised.as_ref()?;
                        if past {
                            raised.carried(ends).cut(cuts)?
                        } else {
                            raised.cut(cuts)?
                        }
                    };
                    piece.du = ratio_hull(&du)?;
                    piece.dv = ratio_hull(&dv)?;
                }
                if order == JetOrder::Second {
                    let net = self
                        .held
                        .seconds
                        .get((su, sv), || self.block(su, sv)?.read(cell_second_net))?;
                    let [uu, uv, vv] = if past {
                        net.carried(ends).cut(cuts)?
                    } else {
                        net.cut(cuts)?
                    };
                    piece.duu = ratio_hull(&uu)?;
                    piece.duv = ratio_hull(&uv)?;
                    piece.dvv = ratio_hull(&vv)?;
                }
                out = Some(match out {
                    None => piece,
                    Some(acc) => hull_jet(&acc, &piece),
                });
            }
        }
        out
    }

    /// **The wall's points over the closed rectangle**, enclosed per
    /// coordinate: [`Self::jet`]'s point at [`JetOrder::Point`], each
    /// touched cell's point net restricted to the rectangle about the
    /// cell's frame. `None` as [`Self::jet`].
    ///
    /// It is the second reading of [`Self::rect_box`], which meets the
    /// first-order box with it ([`RectRead::met`]). The surface's own
    /// [`NurbsSurface::rect_enclosure`] and
    /// [`geom::NurbsSurface::rect_jet`] read a rectangle's restricted
    /// net uncached; this reads each touched cell's net, built once.
    pub(crate) fn point_over(&self, w: UvWindow) -> Option<Point3<Interval>> {
        self.jet(w, JetOrder::Point).map(|j| j.point)
    }

    /// An upper bound on `‖∂S/∂u‖` (or `‖∂S/∂v‖`) over the rectangle,
    /// read per span cell from the quotient numerator's vector terms
    /// ([`CellNet::derivative_norm_sup`]), each cell cut to the rectangle
    /// as [`NurbsBoxes::deriv_box`] cuts it. A function of the geometry:
    /// a rigid map moves it by its rounding width, where the norm of
    /// [`NurbsBoxes::deriv_box`] reads between 1× and √3× it depending on
    /// how the field sits against the axes. Per net it is never above
    /// that box's norm in real arithmetic; the box meets the cut and
    /// whole readings per axis, though, and the norm of a per-axis meet
    /// can sit below both nets' norms, so over a cut window it is not
    /// bounded by the box's. `NaN` when refused.
    pub(crate) fn speed_sup(&self, w: UvWindow, along_u: bool) -> f64 {
        self.fold_cells(
            w,
            Some((along_u, !along_u)),
            |net| net.derivative_norm_sup(along_u),
            min_bound,
            max_bound,
        )
        .unwrap_or(f64::NAN)
    }

    /// The chart probe's readings over the rectangle along the chart
    /// direction `(ex, ey)` ([`CellNet::transverse_readings`]), each cell
    /// cut to the rectangle and met with its whole net: two readings of
    /// one cell meet (the tighter bound of each kind), and cells join
    /// (the looser).
    fn transverse_readings(
        &self,
        w: UvWindow,
        n: [Interval; 3],
        ex: Interval,
        ey: Interval,
    ) -> TransverseReadings {
        self.fold_cells(
            w,
            Some((true, true)),
            |net| net.transverse_readings(n, ex, ey),
            |a, b| TransverseReadings {
                along: a.along.meet(b.along),
                sup: min_bound(a.sup, b.sup),
                inf: max_bound(a.inf, b.inf),
            },
            |a, b| TransverseReadings {
                along: Interval::hull(a.along, b.along),
                sup: max_bound(a.sup, b.sup),
                inf: min_bound(a.inf, b.inf),
            },
        )
        .unwrap_or_else(TransverseReadings::refused)
    }

    /// `read` over every nonempty span cell the rectangle touches,
    /// `join`ed across cells. With `cut` (the axes `read` reads), each
    /// cell's net is also cut to the rectangle ([`CellNet::cut`]) and
    /// the two readings `meet`:
    /// both hold over the rectangle's part of the cell. `None` for a
    /// malformed net.
    fn fold_cells<R>(
        &self,
        w: UvWindow,
        cut: Option<(bool, bool)>,
        read: impl Fn(&CellNet) -> R,
        meet: impl Fn(R, R) -> R,
        join: impl Fn(R, R) -> R,
    ) -> Option<R> {
        self.fold_cells_where(self.cells(w), cut, |_| true, read, meet, join)
    }

    /// [`NurbsBoxes::fold_cells`] over the cells of `range` whose spans
    /// `keep` admits; `None` when it admits none.
    fn fold_cells_where<R>(
        &self,
        range: CellRange,
        cut: Option<(bool, bool)>,
        keep: impl Fn((Span<'a>, Span<'a>)) -> bool,
        read: impl Fn(&CellNet) -> R,
        meet: impl Fn(R, R) -> R,
        join: impl Fn(R, R) -> R,
    ) -> Option<R> {
        let mut out: Option<R> = None;
        for su in range.u.0..=range.u.1 {
            for sv in range.v.0..=range.v.1 {
                // An EMPTY span cell covers no parameters, so skipping
                // it is sound and strictly tighter. The corner cell is
                // always nonempty (`cells` locates its ends with
                // `span_at`), so the fold is never left unseeded.
                let (ku, kv) = self.cell_knots();
                if !(ku.span_is_nonempty(su) && kv.span_is_nonempty(sv)) {
                    continue;
                }
                let (whole, spans) = self.cell(su, sv)?;
                if !keep(spans) {
                    continue;
                }
                self.count_read();
                let r = read(whole);
                let r = match cut.and_then(|axes| whole.cut(spans, range.clamped, axes)) {
                    Some(net) => meet(r, read(&net)),
                    None => r,
                };
                out = Some(match out {
                    None => r,
                    Some(acc) => join(acc, r),
                });
            }
        }
        out
    }

    /// A certified box for `S` over an arbitrary sub-rectangle: the
    /// first-order box [`NurbsBoxes::first_order_box`] met with the wall's
    /// points over the rectangle ([`NurbsBoxes::point_over`], each touched
    /// cell's net restricted to it), each where it is certified.
    ///
    /// Both shrink with the rectangle below a span cell. The first-order
    /// box reads its slope off the whole cells, so it stays
    /// `|S_d|_cell · h` wide where the slope over the rectangle is far
    /// smaller (beside a dome's apex); the restricted net converges to
    /// the patch quadratically in `h`, and is the tighter there.
    pub(crate) fn rect_box(&self, w: UvWindow) -> Box3 {
        self.rect_box_unless(w, |_| false)
    }

    /// [`NurbsBoxes::rect_box`] for a reader that decides on the box: the
    /// first-order box where `decides` takes it, read alone, and the met
    /// box otherwise. The restricted net costs a few times the
    /// first-order box, and a box that already decides gains nothing
    /// from being narrower.
    pub(crate) fn rect_box_unless(&self, w: UvWindow, decides: impl Fn(Box3) -> bool) -> Box3 {
        let read = self.rect_read(w);
        if decides(read.first()) {
            return read.first();
        }
        read.met()
    }

    /// The wall's box over `w` read in two steps ([`RectRead`]).
    pub(crate) fn rect_read(&self, w: UvWindow) -> RectRead<'_, 'a, T> {
        RectRead {
            boxes: self,
            w,
            first: self.first_order_box(w),
            again: true,
        }
    }

    /// **[`Self::rect_read`] in a frame that few windows are read in**: over
    /// more than [`FRAMED_CELLS`] cells, the box of the control points that
    /// those cells read, where these reach no further than [`FRAMED_REACH`]
    /// of the window's lengths. The wall over the window is a mean of them,
    /// each weight being positive. It is wider than the wall there by what of
    /// the wall that reach takes in past the window, and it writes no cell's
    /// nets in the frame, which over a window of many cells is most of what a
    /// reading costs in time and in what it keeps.
    /// A refined net's cells are not the control points', and are read.
    pub(crate) fn framed_read(&self, w: UvWindow) -> RectRead<'_, 'a, T> {
        let whole = self.clamped(w);
        let (ku, kv) = self.cell_knots();
        // The cells `r` touches, the control points they read, and whether
        // those lie about it: point `i` is of the knots `i + 1` to `i + p`.
        let reads = |k: &KnotVector, r: ParamRange| {
            let (first, last) = k.span_range(r);
            let (first, last, p) = (first.index(), last.index(), k.degree());
            let reach = k.knots()[last + p] - k.knots()[first + 1 - p];
            let about = reach <= FRAMED_REACH * (r.end() - r.start());
            (cells_of(k, first..=last), first - p..=last, about)
        };
        let ((us, rows, u_about), (vs, columns, v_about)) =
            (reads(ku, whole.u), reads(kv, whole.v));
        if self.grid.is_some() || us * vs <= FRAMED_CELLS || !(u_about && v_about) {
            return self.rect_read(w);
        }
        let across = self.surface.control().len() / ku.control_count().max(1);
        let points = rows.flat_map(|i| columns.clone().map(move |j| i * across + j));
        let boxed = points
            .map(|at| {
                let p = self.surface.control()[at];
                let p = [p.x, p.y, p.z].map(Interval::from_certified);
                let [x, y, z] = self.seat.map_or(p, |seat| seat.point(p));
                Box3 { x, y, z }
            })
            .reduce(Box3::hull);
        RectRead {
            boxes: self,
            w,
            first: boxed.unwrap_or_else(refused_box),
            again: false,
        }
    }

    /// [`Self::point_over`] as a box, over the window clamped to the knot
    /// domains; refused where that is.
    pub(crate) fn points_box(&self, w: UvWindow) -> Box3 {
        self.point_over(self.clamped(w))
            .map_or_else(refused_box, |p| Box3 {
                x: p.x,
                y: p.y,
                z: p.z,
            })
    }

    /// A **first-order** certified box for `S` over an arbitrary
    /// sub-rectangle: `S(mid) ⊕ S_u·[−h_u, h_u] ⊕ S_v·[−h_v, h_v]`
    /// with the derivative boxes taken over the whole span cells the
    /// rectangle touches ([`NurbsBoxes::cell_deriv_box`]).
    ///
    /// Sound by the mean value theorem componentwise, and — unlike a
    /// span cell's control hull — it **keeps shrinking below the span
    /// cell**.
    fn first_order_box(&self, w: UvWindow) -> Box3 {
        let w = self.clamped(w);
        let (u0, u1, v0, v1) = (w.u.start(), w.u.end(), w.v.start(), w.v.end());
        let um = geom::mid_param(u0, u1);
        let vm = geom::mid_param(v0, v1);
        // The midpoint evaluation is the only EVALUATION in this
        // module, and it is an ENCLOSURE on every lane: the window's
        // net and knots crossed at the seam ([`Interval::from_certified`])
        // and evaluated in certification arithmetic, so a widened
        // control net widens the box rather than being silently
        // collapsed, and an `f64` net's point is not read as a rounded
        // `f64` evaluation that may sit off the surface.
        // Clamped into a finite domain, so the midpoint is a number.
        let Some(win) = self.surface.window_at(um, vm) else {
            unreachable!("a clamped window's midpoint is a number")
        };
        let c = self.enclosed_point(win, um, vm);
        let du = self.cell_deriv_box(w, true);
        let dv = self.cell_deriv_box(w, false);
        // The window's offsets from its midpoint, each end's difference
        // rounded outward: `um` is itself rounded, and `±(u1 − u0)/2`
        // formed in `f64` can fall short of an end by an ulp, which
        // leaves `S` at the window's own corner outside its box.
        let offsets = |lo: f64, mid: f64, hi: f64| {
            let mid = Interval::point(mid);
            Interval::hull(Interval::point(lo) - mid, Interval::point(hi) - mid)
        };
        let ru = offsets(u0, um, u1);
        let rv = offsets(v0, vm, v1);
        Box3 {
            x: c.x + du.x * ru + dv.x * rv,
            y: c.y + du.y * ru + dv.y * rv,
            z: c.z + du.z * ru + dv.z * rv,
        }
    }

    /// An enclosure of `S(u, v)` in `win`: [`SurfaceWindow::eval_in_span`]'s
    /// sum, term for term in its order, over the window's net and knot
    /// values crossed into certification arithmetic. At `Interval` it
    /// is that evaluation's own bounds; at `f64` it encloses the stored
    /// net's exact point, which the lane's own evaluation only rounds
    /// to.
    fn enclosed_point(&self, win: SurfaceWindow<'_, T>, u: f64, v: f64) -> Point3<Interval> {
        let (ku, kv) = self.held.knots.get_or_init(|| {
            use geom_core::scalar_map::Reads;
            (
                self.surface.knot_values_u().read_brackets(),
                self.surface.knot_values_v().read_brackets(),
            )
        });
        let (Some(su), Some(sv)) = (ku.span(win.span_u().index()), kv.span(win.span_v().index()))
        else {
            unreachable!("the window's spans are spans of the surface's own knots")
        };
        let bu = basis_funs_in(su, Interval::point(u));
        let bv = basis_funs_in(sv, Interval::point(v));
        let (control, weights) = (self.surface.control(), self.surface.held_weights());
        // Read twice, about the origin and about the window's corner
        // control point `o` (a point), and met: both enclose the one
        // exact point. `S − o = Σ bw·(P − o) / Σ bw` in ℝ, and each
        // `P − o` is a difference of nearby numbers, so that sum's
        // rounding scales with the window's extent rather than with its
        // distance from the origin, at the cost of one rounding at `o`'s
        // scale when it is added back; about the origin there is no
        // such rounding, which is the tighter where `|S|` is small next
        // to `|o|`.
        let corner = control[win.row(0)];
        let o = [corner.x, corner.y, corner.z]
            .map(|c| Interval::point(geom_core::interval::middle_of(c)));
        let zero = Interval::point(0.0);
        let (mut at, mut about, mut w) = ([zero; 3], [zero; 3], zero);
        for (i, bui) in bu.iter().enumerate() {
            let row = win.row(i);
            for (j, bvj) in bv.iter().enumerate() {
                let idx = row + j;
                let cw = (*bui * *bvj) * Interval::from_certified(weights[idx]);
                let pt = control[idx];
                let p = [pt.x, pt.y, pt.z].map(Interval::from_certified);
                for c in 0..3 {
                    at[c] = at[c] + cw * p[c];
                    about[c] = about[c] + cw * (p[c] - o[c]);
                }
                w = w + cw;
            }
        }
        let [x, y, z] = core::array::from_fn(|c| (at[c] / w).meet(o[c] + about[c] / w));
        // Where every input is a point, the double-word reading too: a
        // few ulps of the point (or `u²` of its terms where they
        // cancel), where the interval sums are as wide as their terms'
        // rounding.
        let fine = self
            .point_reading(win, (u, v))
            .map(|p| p.map(super::compensated::ErrorBounded::enclosure));
        let at = match fine {
            Some([Some(dx), Some(dy), Some(dz)]) => [x.meet(dx), y.meet(dy), z.meet(dz)],
            _ => [x, y, z],
        };
        let [x, y, z] = self.seat.map_or(at, |s| s.point(at));
        Point3::new(x, y, z)
    }

    /// The wall's world point where `w` is a single chart point of its
    /// domain, by [`Self::point_reading`]; `None` for a wider window, one
    /// off the domain, or a wall boxed in a frame of its own ([`Seat`]).
    fn bounded_point(&self, w: UvWindow) -> Option<[super::compensated::ErrorBounded; 3]> {
        let (u, v) = (w.u.start(), w.v.start());
        let c = self.clamped(w);
        let point = (w.u.end(), w.v.end()) == (u, v) && (c.u.start(), c.v.start()) == (u, v);
        if self.seat.is_some() || !point {
            return None;
        }
        self.point_reading(self.surface.window_at(u, v)?, (u, v))
    }

    /// [`super::compensated::nurbs_point`] on `win` at `(u, v)`, where
    /// the window's net and weights and the surface's knots are all
    /// points; `None` elsewhere, or where its bound is not trusted.
    fn point_reading(
        &self,
        win: SurfaceWindow<'_, T>,
        (u, v): (f64, f64),
    ) -> Option<[super::compensated::ErrorBounded; 3]> {
        let point = |x: T| x.ends()?.point();
        let (ku, kv) = self
            .held
            .point_knots
            .get_or_init(|| {
                let all = |k: &Knots<T>| {
                    k.values()
                        .iter()
                        .map(|&x| point(x))
                        .collect::<Option<Vec<f64>>>()
                };
                Some((
                    all(self.surface.knot_values_u())?,
                    all(self.surface.knot_values_v())?,
                ))
            })
            .as_ref()?;
        let (su, sv) = (win.span_u(), win.span_v());
        let (control, weights) = (self.surface.control(), self.surface.held_weights());
        let window = (0..=su.degree())
            .flat_map(|i| (0..=sv.degree()).map(move |j| win.row(i) + j))
            .map(|idx| {
                let p = control[idx];
                Some((
                    [point(p.x)?, point(p.y)?, point(p.z)?],
                    point(weights[idx])?,
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        super::compensated::nurbs_point(
            &super::compensated::PointCell {
                knots: (ku, kv),
                spans: (su.index(), sv.index()),
                degrees: (su.degree(), sv.degree()),
                window: &window,
            },
            (u, v),
        )
    }
}

/// The span cells a rectangle touches, and the rectangle clamped to
/// the knot domains ([`NurbsBoxes::cells`]).
struct CellRange {
    u: (usize, usize),
    v: (usize, usize),
    clamped: UvWindow,
}

/// A wall's control net refined in certification arithmetic, for
/// [`NurbsBoxes::on_grid`]: the knot pair it is a net over, and each
/// entry's Cartesian point and weight, row-major as
/// `NurbsSurface::control()` is.
///
/// A refinement made inside a certificate chooses nothing (C6), so it is
/// held only as enclosures: the homogeneous channels `(w·P, w)` are
/// refined in the ring ([`RingRefinement`]), both ratios taken from the
/// knots, so each entry encloses the described surface's refined
/// coefficient. The grid keeps them homogeneous; a cell reads its
/// points as the quotient and cuts from the channels themselves
/// ([`CellNet::cut`]). Knot insertion is exact in ℝ, so the grid
/// describes the same surface over the same parameters.
#[derive(Clone, Debug)]
pub(crate) struct CellGrid {
    ku: KnotVector,
    kv: KnotVector,
    hom: Vec<[Interval; 4]>,
}

impl CellGrid {
    /// `surface`'s net with `new_u` inserted along `u` and `new_v` along
    /// `v`.
    ///
    /// `None` when an insertion chain refuses, or a refined weight is not
    /// certainly positive ([`certainly_positive`]): the quotient would
    /// enclose no point, and the caller reads the surface's own cells
    /// instead, coarser and sound.
    pub(crate) fn refined<T: CertifiedBounds>(
        surface: &NurbsSurface<T>,
        new_u: &[f64],
        new_v: &[f64],
    ) -> Option<Self> {
        let (ku, kv) = (surface.knots_u_f64_interim(), surface.knots_v_f64_interim());
        let ref_u = RingRefinement::new(ku, new_u).ok()?;
        let ref_v = RingRefinement::new(kv, new_v).ok()?;
        let homogeneous: Vec<[Interval; 4]> = surface
            .control()
            .iter()
            .zip(surface.held_weights())
            .map(|(p, &w)| {
                let w = Interval::from_certified(w);
                let [x, y, z] = [p.x, p.y, p.z].map(|x| w * Interval::from_certified(x));
                [x, y, z, w]
            })
            .collect();
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let nets: [TensorNet; 4] = core::array::from_fn(|c| {
            TensorNet::from_flat(nu, nv, homogeneous.iter().map(|h| h[c]).collect())
                .refine_u(&ref_u)
                .refine_v(&ref_v)
        });
        let [x, y, z, w] = nets.each_ref().map(TensorNet::as_flat);
        if !certainly_positive(w) {
            return None;
        }
        let hom = x
            .iter()
            .zip(y)
            .zip(z)
            .zip(w)
            .map(|(((x, y), z), w)| [*x, *y, *z, *w])
            .collect();
        Some(Self {
            ku: ref_u.knots().clone(),
            kv: ref_v.knots().clone(),
            hom,
        })
    }

    /// Entry `k`'s point (the quotient), weight and homogeneous
    /// channels.
    fn entry(&self, k: usize) -> Option<([Interval; 3], Interval, [Interval; 4])> {
        let h = *self.hom.get(k)?;
        Some(([h[0] / h[3], h[1] / h[3], h[2] / h[3]], h[3], h))
    }

    /// The refined `u` vector.
    #[cfg(test)]
    pub(crate) fn knots_u(&self) -> &KnotVector {
        &self.ku
    }

    /// The refined `v` vector.
    #[cfg(test)]
    pub(crate) fn knots_v(&self) -> &KnotVector {
        &self.kv
    }

    /// The refined net's points, row-major: the quotients.
    #[cfg(test)]
    pub(crate) fn points(&self) -> Vec<[Interval; 3]> {
        (0..self.hom.len())
            .filter_map(|k| Some(self.entry(k)?.0))
            .collect()
    }

    /// The refined net's weights, row-major.
    #[cfg(test)]
    pub(crate) fn weights(&self) -> Vec<Interval> {
        self.hom.iter().map(|h| h[3]).collect()
    }
}

/// One span cell's first-order quotients `S_u = N_u/W²` and
/// `S_v = N_v/W²` in certification arithmetic, over the cell or cut to a
/// sub-rectangle of it ([`geom_core::spline::CellFirstQuotients`]),
/// formed once from the cell's control block in a frame `c` at its first
/// point: off the points and weights for the surface's own cells, off
/// the homogeneous channels `(w·(P − c), w)` for a grid's. Every reading
/// is a coefficient ratio of `N_u` or `N_v` over `W²`; `N_d` is
/// translation-free (`A ↦ A + t·W` leaves `A_d·W − A·W_d` fixed) and
/// carried by a rotation to its image, so a rigid map moves a reading by
/// its rounding width alone.
#[derive(Debug)]
struct CellNet {
    /// The quotients over the whole cell, which a cut restricts; `None`
    /// on a cut net, and where the statement refused.
    raised: Option<CellFirstQuotients<Interval>>,
    /// `S_u` on each of the block's [`BLOCK_PIECE_SPLITS`]² pieces,
    /// `None` where the statement refused (every reading of it then
    /// refuses) or, on a cut net, where its reader did not ask for it.
    u: Option<IntervalPieces>,
    /// `S_v` likewise, piece for piece in `u`'s order.
    v: Option<IntervalPieces>,
}

impl CellNet {
    /// The quotients of `block`, read along its spans.
    fn of_block(block: &Block<'_>) -> Self {
        let raised = block.read(cell_first_quotients);
        // Both axes or neither: a refusal of either refuses the cell.
        let splits = (BLOCK_PIECE_SPLITS, BLOCK_PIECE_SPLITS);
        let (u, v) = raised
            .as_ref()
            .and_then(|r| Some((r.axis_pieces(true, splits)?, r.axis_pieces(false, splits)?)))
            .unzip();
        Self { raised, u, v }
    }

    /// This cell's quotients cut to `wu × wv`: along each axis whose
    /// window is a proper part of the cell's span ([`inside`]), the whole
    /// cell's quotients restricted to the window's part of the
    /// span ([`CellFirstQuotients::restrict`]), so its readings enclose
    /// that part alone. `None` when no axis is cut, or on a net with
    /// no whole-cell quotients: the whole cell is the caller's answer
    /// either way, and a sound one.
    ///
    /// Only the `axes` its reader reads are restricted (`(S_u, S_v)`): a
    /// reader of one axis's quotient restricts its numerator and `W²`
    /// alone, bit for bit the pieces restricting both would give it.
    fn cut(
        &self,
        (span_u, span_v): (Span<'_>, Span<'_>),
        w: UvWindow,
        axes: (bool, bool),
    ) -> Option<Self> {
        let (cut_u, cut_v) = (inside(span_u, w.u), inside(span_v, w.v));
        if cut_u.is_none() && cut_v.is_none() {
            return None;
        }
        let (u, v) = self.raised.as_ref()?.cut_pieces(
            (cut_u, cut_v),
            axes,
            (BLOCK_PIECE_SPLITS, BLOCK_PIECE_SPLITS),
        );
        Some(Self { raised: None, u, v })
    }

    /// The coefficient ratios `a_k/b_k` of `S_u` (`along_u`) or `S_v`
    /// on every piece; `None` where the statement refused.
    fn ratios(&self, along_u: bool) -> Option<Vec<[Interval; 3]>> {
        Some(
            if along_u { &self.u } else { &self.v }
                .as_ref()?
                .iter()
                .flat_map(|q| {
                    q.numer()
                        .iter()
                        .zip(q.denom())
                        .map(|(a, b)| a.map(|x| x / *b))
                })
                .collect(),
        )
    }

    /// The box for `S_d` over the block's region: the hull of its pieces'
    /// coefficient ratios `a_k/b_k`, of which `S_d` is a convex
    /// combination on each piece (`geom_core::spline::derivative`'s
    /// module docs).
    fn derivative_box(&self, along_u: bool) -> Box3 {
        self.ratios(along_u)
            .and_then(|r| {
                r.into_iter()
                    .map(|[x, y, z]| Box3 { x, y, z })
                    .reduce(Box3::hull)
            })
            .unwrap_or_else(refused_box)
    }

    /// An upper bound on `‖S_d‖` over the block's region: the largest
    /// `‖a_k/b_k‖`, rounded outward ([`norm_sup`]); `NaN` when refused.
    /// The norm is convex, so its max over a piece's ratio hull is at a
    /// ratio, and a rigid map carries every ratio to its image. In real
    /// arithmetic it is never above the norm of the box
    /// [`CellNet::derivative_box`] reads, which holds every ratio.
    fn derivative_norm_sup(&self, along_u: bool) -> f64 {
        self.ratios(along_u)
            .and_then(|r| r.iter().map(norm_sup).reduce(max_bound))
            .unwrap_or(f64::NAN)
    }

    /// The chart probe's readings along the chart direction
    /// `e = (ex, ey)` over the block's region ([`TransverseReadings`]).
    ///
    /// On each piece `S_u` and `S_v` are quotients over the one weight
    /// power `W²` at one degree, so `S_u·ex + S_v·ey` is the quotient of
    /// `ex·N_u + ey·N_v` over `W²`: a convex combination of the ratios
    /// `(ex·a_k + ey·a′_k)/b_k`. Their `n·` hull encloses `n·(S_u·ex +
    /// S_v·ey)`, their largest norm bounds its norm from above, and their
    /// box, which holds every convex combination, bounds it from below.
    fn transverse_readings(
        &self,
        n: [Interval; 3],
        ex: Interval,
        ey: Interval,
    ) -> TransverseReadings {
        let (Some(us), Some(vs)) = (self.u.as_ref(), self.v.as_ref()) else {
            return TransverseReadings::refused();
        };
        let mut ratios: Vec<[Interval; 3]> = Vec::new();
        for (qu, qv) in us.iter().zip(vs) {
            if qu.denom().len() != qv.denom().len() {
                return TransverseReadings::refused();
            }
            ratios.extend(
                qu.numer()
                    .iter()
                    .zip(qv.numer())
                    .zip(qu.denom())
                    .map(|((a, b), w)| core::array::from_fn(|k| (a[k] * ex + b[k] * ey) / *w)),
            );
        }
        let along = ratios
            .iter()
            .map(|r| dot(&n, r))
            .reduce(Interval::hull)
            .unwrap_or_else(Interval::refused);
        let sup = ratios
            .iter()
            .map(norm_sup)
            .reduce(max_bound)
            .unwrap_or(f64::NAN);
        let inf = ratios
            .iter()
            .copied()
            .reduce(|a, b| core::array::from_fn(|k| Interval::hull(a[k], b[k])))
            .map_or(f64::NAN, |hull| norm_inf(&hull));
        TransverseReadings { along, sup, inf }
    }
}

/// **A span cell's control block** in the frame `c` of its first point's
/// lower bracket end ([`translate`]), as [`CellNet`], [`CellPointAt`] and
/// the second-order nets read it: off the points and weights for the
/// surface's own cells, off the homogeneous channels `(w·(P − c), w)`
/// for a grid's.
struct Block<'a> {
    spans: (Span<'a>, Span<'a>),
    points: Vec<[Interval; 3]>,
    weights: Vec<Interval>,
    frame: [f64; 3],
    /// A grid's own homogeneous channels `(w·(P − c), w)`; `None` for
    /// the surface's own cells, read off the points and weights.
    hom: Option<Vec<[Interval; 4]>>,
}

impl<'a> Block<'a> {
    /// The cell's own control block. `None` when a read leaves the net
    /// or the knots: the window's invariants (`index ≥ degree`,
    /// `index ≤ last_span()`) put every read in range, so this is the
    /// total spelling (D9: an out-of-range read is a refused box, never
    /// an index panic), not a refusal any input reaches.
    /// Its points are written in `seat` where one is given.
    fn of_cell<T: CertifiedBounds>(win: SurfaceWindow<'a, T>, seat: Option<&Seat>) -> Option<Self> {
        let s = win.surface();
        let (ctl, wts) = (s.control(), s.held_weights());
        Self::of_spans((win.span_u(), win.span_v()), win.stride(), |k| {
            let (p, &w) = ctl.get(k).zip(wts.get(k))?;
            let p = [p.x, p.y, p.z].map(Interval::from_certified);
            Some((
                seat.map_or(p, |s| s.point(p)),
                Interval::from_certified(w),
                None,
            ))
        })
    }

    /// The control block of the cell at `(spu, spv)` of a row-major net
    /// `stride` columns wide, each entry's point, weight and (from a
    /// grid) homogeneous channels read through `at` by flat index.
    /// `None` when a read leaves the net or the knots.
    fn of_spans(
        (spu, spv): (Span<'a>, Span<'a>),
        stride: usize,
        at: impl Fn(usize) -> Option<([Interval; 3], Interval, Option<[Interval; 4]>)>,
    ) -> Option<Self> {
        let (pu, pv) = (spu.degree(), spv.degree());
        let mut points = Vec::with_capacity((pu + 1) * (pv + 1));
        let mut weights = Vec::with_capacity((pu + 1) * (pv + 1));
        let mut hom = Some(Vec::with_capacity((pu + 1) * (pv + 1)));
        for i in 0..=pu {
            let row = (spu.first_control() + i) * stride + spv.first_control();
            for j in 0..=pv {
                let (p, w, h) = at(row + j)?;
                points.push(p);
                weights.push(w);
                hom = hom.zip(h).map(|(mut v, h)| {
                    v.push(h);
                    v
                });
            }
        }
        let (frame, hom) = translate(&points, hom.as_deref())?;
        Some(Self {
            spans: (spu, spv),
            points,
            weights,
            frame,
            hom,
        })
    }

    /// `build` over the block along its spans: off the homogeneous
    /// channels where they are a grid's, else off the points and weights
    /// about the frame, whose pair form reads equal points with equal
    /// weights as an exact zero, which differencing their translated
    /// channels would not.
    fn read<R>(
        &self,
        build: impl FnOnce(
            (CellAxis<'_, Interval>, CellAxis<'_, Interval>),
            CellBlock<'_, Interval>,
        ) -> Option<R>,
    ) -> Option<R> {
        let (held_u, held_v) = (held(self.spans.0), held(self.spans.1));
        let axes = (
            CellAxis::Span(self.spans.0, &held_u),
            CellAxis::Span(self.spans.1, &held_v),
        );
        if let Some(h) = &self.hom {
            let (a, w): (Vec<[Interval; 3]>, Vec<Interval>) =
                h.iter().map(|c| ([c[0], c[1], c[2]], c[3])).unzip();
            build(axes, CellBlock::Homogeneous { a: &a, w: &w })
        } else {
            build(
                axes,
                CellBlock::points_about(&self.points, &self.weights, self.frame),
            )
        }
    }
}

/// **One span cell's point net** ([`geom_core::spline::CellPointNet`]):
/// `S − c` over the cell, formed once from the cell's [`Block`] in its
/// frame `c` ([`NurbsBoxes::jet`]). The frame keeps the net's rounding
/// at the cell's own scale; the reading's width follows the net either
/// way.
#[derive(Debug)]
struct CellPointAt {
    frame: [f64; 3],
    net: CellPointNet<Interval>,
}

/// How far [`NurbsBoxes::jet`] reads: the point, then the first
/// partials, then the second. A reader names the least it takes, and
/// each order restricts only its own nets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JetOrder {
    /// The point alone.
    Point,
    /// The point and `S_u`, `S_v`.
    First,
    /// The point and the first and second partials.
    Second,
}

/// The hull of a piece's coefficient ratios, per coordinate: the piece's
/// quantity is a convex combination of them.
fn ratio_hull(piece: &QuotientPiece<Interval, 3>) -> Option<Vec3<Interval>> {
    piece
        .ratio_vectors()
        .into_iter()
        .reduce(|a, b| core::array::from_fn(|c| Interval::hull(a[c], b[c])))
        .map(|[x, y, z]| Vec3::new(x, y, z))
}

/// Two jets hulled channel by channel.
fn hull_jet(
    a: &geom::SurfaceJet<Interval>,
    b: &geom::SurfaceJet<Interval>,
) -> geom::SurfaceJet<Interval> {
    let v = |a: Vec3<Interval>, b: Vec3<Interval>| {
        Vec3::new(
            Interval::hull(a.x, b.x),
            Interval::hull(a.y, b.y),
            Interval::hull(a.z, b.z),
        )
    };
    geom::SurfaceJet {
        point: Point3::new(
            Interval::hull(a.point.x, b.point.x),
            Interval::hull(a.point.y, b.point.y),
            Interval::hull(a.point.z, b.point.z),
        ),
        du: v(a.du, b.du),
        dv: v(a.dv, b.dv),
        duu: v(a.duu, b.duu),
        duv: v(a.duv, b.duv),
        dvv: v(a.dvv, b.dvv),
    }
}

/// The block reading's piece schedule per direction (D9: structure,
/// never a decision): every block, whole or cut, is read on this many
/// exact dyadic pieces along each axis, as `geom::NurbsSurface`'s
/// stretch bounds read a cell. With one piece a polynomial wall's
/// derivative box keeps its degree-elevated hull, which on
/// `m5_pr7_ssi`'s bent-path flat wall reads the slope across the
/// `v = 0` side at two thirds of its true least (`5.3e-9` against
/// `8e-9`, inside the band at `ε = 1e-9`); two pieces read it exactly
/// (`tests::a_block_is_read_on_its_pieces` re-takes the two-piece
/// reading; the one-piece `5.3e-9` is this measurement's alone).
// work-bound: unspendable — every piece is read, and how wide a block's derivative box is turns on how many
const BLOCK_PIECE_SPLITS: usize = 2;

/// A span's knot vector held as points.
fn held(span: Span<'_>) -> Vec<Interval> {
    span.knots_f64_interim()
        .knots()
        .iter()
        .map(|&k| Interval::point(k))
        .collect()
}

/// The part of `span`'s knot interval inside `w`, with the span's own
/// interval, when it is a proper part; `None` when the window covers the
/// span whole or does not reach it. A window of no width, a coordinate
/// held at one value, is a part like any other: its readings are those of
/// that line. A window of positive width that meets the span in one point
/// is no part of it, since the span beside it holds the rest.
fn inside(span: Span<'_>, w: ParamRange) -> Option<AxisCut> {
    let (lo, hi) = (w.start(), w.end());
    let t = span.knots_f64_interim().knots();
    let (&ta, &tb) = t.get(span.index()).zip(t.get(span.index() + 1))?;
    let (a, b) = (lo.max(ta), hi.min(tb));
    let part = a < b || (lo == hi && a == b);
    (part && (a > ta || b < tb)).then_some(((ta, tb), (a, b)))
}

/// A block's frame `c`, its first point's lower bracket end, an exact
/// point on the data, and the homogeneous channels `hom` where the
/// block holds them, read in it: `(w·(P − c), w)`.
#[allow(clippy::type_complexity)]
fn translate(
    pts: &[[Interval; 3]],
    hom: Option<&[[Interval; 4]]>,
) -> Option<([f64; 3], Option<Vec<[Interval; 4]>>)> {
    let c = pts.first()?.map(certified_lo);
    let at_c = c.map(Interval::point);
    let h = hom.map(|hom| {
        hom.iter()
            .map(|h| {
                let at = |k: usize| h[k] - at_c[k] * h[3];
                [at(0), at(1), at(2), h[3]]
            })
            .collect()
    });
    Some((c, h))
}

/// The box every reading over a window that names no region answers.
pub(crate) fn refused_box() -> Box3 {
    Box3 {
        x: Interval::refused(),
        y: Interval::refused(),
        z: Interval::refused(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod tests {
    use super::*;
    use geom_core::scalar_map::Included as _;
    use geom_core::test_support::RawEnds as _;

    std::thread_local! {
        /// Whole-cell nets built on this thread ([`NurbsBoxes`]' `cell`).
        pub(in crate::ssi) static WHOLE_NETS: core::cell::Cell<usize> =
            const { core::cell::Cell::new(0) };
    }

    /// A test's window, ordered by construction.
    fn win((u0, u1, v0, v1): (f64, f64, f64, f64)) -> UvWindow {
        UvWindow::new(u0, u1, v0, v1).expect("an ordered window")
    }
    use crate::curve_face::conic_oracle::held_up;
    use crate::implicit::{implicit_gradient, implicit_residual};

    fn sphere() -> Surface<f64> {
        Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.2, -0.1, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    fn cylinder() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.5, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(0.6, geom_core::Tol::witness()),
        }
    }

    /// A leaning wall of semi-axes 0.7 and 0.4.
    fn oval() -> Surface<f64> {
        let radius = |r| geom::Radius::fixture(r, geom_core::Tol::witness());
        Surface::EllipticCylinder {
            frame: geom::Frame::new(
                Point3::new(-0.2, 0.1, 0.3),
                Vec3::new(0.4, 0.1, 0.9),
                Vec3::new(0.9, 0.3, -0.4),
            ),
            section: geom::SectionAxes::new(radius(0.7), radius(0.4)),
        }
    }

    /// [`oval`]'s form `(m/2)(x²/a² + y²/b² − 1)` and its gradient, each
    /// written out in the section's coordinates.
    fn oval_form(s: &Surface<f64>, p: Point3<f64>) -> (f64, Vec3<f64>) {
        let Surface::EllipticCylinder { frame, section } = *s else {
            panic!("an elliptic cylinder")
        };
        let (a, b) = (section.semi_u(), section.semi_v());
        let m = a.min(b);
        let q = p - frame.origin();
        let (x, y) = (q.dot(frame.u_ref()), q.dot(frame.v_ref()));
        (
            0.5 * m * (x * x / (a * a) + y * y / (b * b) - 1.0),
            frame.u_ref() * (m * x / (a * a)) + frame.v_ref() * (m * y / (b * b)),
        )
    }

    /// **An elliptic wall's enclosures hold its form and its gradient, and
    /// read a distance in metres from below.** At a grid of a box's points
    /// both hold the form written out; at a point a hundredth of a
    /// millimetre off the wall along its normal, all round, the form is at
    /// most that distance and at least the semi-axes' ratio of it, to
    /// first order. [`implicit_reach`] is at least the distance there.
    ///
    /// Mutants, each red: the greater semi-axis for the lesser in the scale,
    /// which reads past the distance at the ends of the shorter axis; the
    /// reach without the ratio.
    #[test]
    fn an_elliptic_walls_enclosures_hold_its_form_and_floor_its_distance() {
        let wall = oval();
        for size in [0.5, 0.01] {
            let corner = Point3::new(0.3, -0.2, 0.1);
            let b = Box3::between(corner, corner + Vec3::new(0.4, 0.4, 0.3) * size);
            let (f, g) = (
                implicit_enclosure(&wall, b),
                implicit_gradient_enclosure(&wall, b),
            );
            assert!(f.is_certified() && g.iter().all(|g| g.is_certified()));
            for n in 0..125 {
                let at = |s: Interval, n: i32| s.lo() + (s.hi() - s.lo()) * f64::from(n) / 4.0;
                let x = Point3::new(at(b.x, n % 5), at(b.y, n / 5 % 5), at(b.z, n / 25));
                let (v, d) = oval_form(&wall, x);
                assert!(f.lo() - 1e-14 <= v && v <= f.hi() + 1e-14, "{v} in {f:?}");
                for (g, d) in g.iter().zip([d.x, d.y, d.z]) {
                    assert!(g.lo() - 1e-14 <= d && d <= g.hi() + 1e-14, "{d} in {g:?}");
                }
            }
        }
        let off = 1e-5;
        for k in 0..32 {
            let u = core::f64::consts::TAU * f64::from(k) / 32.0;
            let on = wall.eval(u, 0.3);
            let p = on + implicit_gradient(&wall, on).normalize() * off;
            let f = implicit_enclosure(&wall, Box3::between(p, p));
            assert!(
                f.hi() <= off * (1.0 + 1e-4) && f.lo() >= off * (0.4 / 0.7) * (1.0 - 1e-4),
                "at {u}: {f:?} for {off}"
            );
            let reach = implicit_reach(&wall, Box3::between(p, p)).unwrap();
            assert!(
                reach >= off * (1.0 - 1e-4),
                "at {u}: a reach of {reach} for {off}"
            );
        }
    }

    /// A rational surface whose u direction carries an interior knot of
    /// **multiplicity 2**, so `[0.5, 0.5]` is an empty span sitting
    /// between two nonempty ones — the cell the box loops now skip.
    fn multiplicity_2_patch() -> NurbsSurface<f64> {
        let ku =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2)
                .expect("clamped quadratic");
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("clamped linear");
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let mut control = Vec::with_capacity(nu * nv);
        let mut weights = Vec::with_capacity(nu * nv);
        for iu in 0..nu {
            for iv in 0..nv {
                let (a, b) = (iu as f64, iv as f64);
                control.push(Point3::new(a * 0.4, b * 1.1, 0.3 * a * b - 0.2 * a.powi(2)));
                weights.push(0.6 + 0.35 * ((iu * 3 + iv) % 5) as f64);
            }
        }
        NurbsSurface::new(ku, kv, control, weights).expect("valid patch")
    }

    /// **A crease that does not certify is no proof of continuity.** The
    /// quadratic patch's crease at `u = 0.5`, lifted as a refused point
    /// bracket on the knot: a window clear of `0.5` by its ordinary ends
    /// is not read as continuous. Red under a read of the crease's ends.
    #[test]
    fn a_refused_crease_reads_as_not_continuous() {
        let refused = geom_core::test_support::refused_point;
        let w = win((0.0, 0.3, 0.0, 1.0));
        let certified = multiplicity_2_patch().included::<geom_core::Interval>();
        assert!(NurbsBoxes::new(&certified).first_order_continuous_in(w));
        let s = multiplicity_2_patch().fixture_at(refused);
        assert!(!NurbsBoxes::new(&s).first_order_continuous_in(w));
    }

    /// **A span cell's whole net is built once per [`NurbsBoxes`]**,
    /// however many reads touch it: the point box, both derivative
    /// boxes and a second pass all read the one build, and read it
    /// alike.
    #[test]
    fn a_cells_whole_net_is_built_once_however_often_it_is_read() {
        let s = multiplicity_2_patch();
        let boxes = NurbsBoxes::new(&s);
        let w = win((0.2, 0.8, 0.0, 1.0));
        assert_eq!(
            boxes.held.nets.built(),
            0,
            "a net was built before any read"
        );
        let first = format!("{:?}", boxes.rect_box(w));
        assert_eq!(
            boxes.held.nets.built(),
            2,
            "the window touches the patch's two nonempty cells, each built once"
        );
        let _ = (boxes.deriv_box(w, true), boxes.deriv_box(w, false));
        assert_eq!(
            format!("{:?}", boxes.rect_box(w)),
            first,
            "a second read of the window boxed it differently"
        );
        assert_eq!(boxes.held.nets.built(), 2, "a later read built a net again");
        let (a, _) = boxes.cell(2, 1).expect("the first cell");
        let (b, _) = boxes.cell(2, 1).expect("the first cell");
        assert!(
            core::ptr::eq(a, b),
            "a second read of cell (2, 1) rebuilt its net"
        );
    }

    /// **A window with a NaN or inverted end names no region: it mints
    /// no `UvWindow`, so no box is read over it.** A NaN window read as
    /// the first span's control block would be a certified box that is
    /// a strict subset of this two-span patch's. The ordered window
    /// beside them mints and certifies, so the rows are about the window
    /// and not the patch.
    #[test]
    fn a_nan_or_inverted_window_is_not_a_window() {
        let s = multiplicity_2_patch();
        let boxes = NurbsBoxes::new(&s);
        let ok = win((0.2, 0.8, 0.0, 1.0));
        for (which, b) in [
            ("deriv_box u", boxes.deriv_box(ok, true)),
            ("deriv_box v", boxes.deriv_box(ok, false)),
            ("rect_box", boxes.rect_box(ok)),
        ] {
            assert!(
                b.is_certified(),
                "CONTROL: {which} over an ordered window refused"
            );
        }
        let nan = f64::NAN;
        for (name, w) in [
            ("NaN window", (nan, nan, nan, nan)),
            ("NaN u start", (nan, 0.8, 0.0, 1.0)),
            ("NaN v end", (0.2, 0.8, 0.0, nan)),
            ("inverted u", (0.8, 0.2, 0.0, 1.0)),
            ("inverted v", (0.2, 0.8, 1.0, 0.0)),
        ] {
            assert!(
                UvWindow::new(w.0, w.1, w.2, w.3).is_none(),
                "{name}: minted a window"
            );
        }
        // An unordered corner pair orders itself, and a NaN corner
        // refuses where `min`/`max` would have kept the other corner.
        assert_eq!(
            UvWindow::spanning((0.8, 1.0), (0.2, 0.0)),
            Some(win((0.2, 0.8, 0.0, 1.0)))
        );
        assert!(UvWindow::spanning((nan, 1.0), (0.2, 0.0)).is_none());
        assert!(UvWindow::spanning((0.8, 1.0), (0.2, nan)).is_none());
    }

    /// An inverted window past a domain end would clamp to an ordered
    /// point, so it is refused where it is minted, before any clamp; an
    /// ordered one past the end clamps to the end's point and boxes.
    #[test]
    fn an_inverted_window_past_the_domain_is_not_a_window() {
        let s = multiplicity_2_patch();
        let b = NurbsBoxes::new(&s);
        assert!(
            UvWindow::new(1.5, 1.2, 0.0, 1.0).is_none(),
            "inverted past hi"
        );
        assert!(
            UvWindow::new(-0.2, -0.5, 0.0, 1.0).is_none(),
            "inverted past lo"
        );
        let x = b.rect_box(win((1.2, 1.5, 0.0, 1.0)));
        assert!(
            x.is_certified(),
            "an ordered window past the end refused: {x:?}"
        );
    }

    /// The derivative box SKIPS an empty span cell, and the skip never
    /// leaves its hull unseeded: a rectangle straddling the empty cell
    /// still reads a certified box in both directions.
    #[test]
    fn a_skipped_empty_span_cell_leaves_the_derivative_box_seeded() {
        let s = multiplicity_2_patch();
        let ku = s.knots_u_f64_interim();
        // Anti-slack: the fixture must really present an empty cell, or
        // this row covers nothing.
        let empty: Vec<usize> = (ku.first_span()..=ku.last_span())
            .filter(|i| ku.span(*i).is_none())
            .collect();
        assert_eq!(
            empty,
            vec![3],
            "the fixture must carry exactly one empty span"
        );
        let boxes = NurbsBoxes::new(&s);
        let (u0, u1, v0, v1) = (0.2, 0.8, 0.0, 1.0);
        let (su0, su1) = boxes.cells(win((u0, u1, v0, v1))).u;
        assert!(
            (su0..=su1).contains(&3),
            "the rectangle must straddle the empty cell, got {su0}..={su1}"
        );
        for along_u in [true, false] {
            let d = boxes.deriv_box(win((u0, u1, v0, v1)), along_u);
            assert!(
                d.is_certified(),
                "deriv box (along_u = {along_u}) refused across the empty cell"
            );
        }
    }

    /// A strongly rational cubic × linear wall (weights 1.8 and 0.7 on
    /// the inner columns), its net translated by `t` along `(1, 1, 1)`.
    fn rational_wall(t: f64) -> NurbsSurface<f64> {
        let ku =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .expect("clamped cubic");
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("clamped linear");
        let mut control = Vec::with_capacity(8);
        for (x, y) in [(0.0, 0.0), (0.35, 0.14), (0.70, 0.24), (1.05, 0.30)] {
            control.push(Point3::new(x + t, y + t, t));
            control.push(Point3::new(x + t, y + t, 0.8 + t));
        }
        let weights = vec![1.0, 1.0, 1.8, 1.8, 0.7, 0.7, 1.0, 1.0];
        NurbsSurface::new(ku, kv, control, weights).expect("valid wall")
    }

    /// A window strictly inside one span cell of every net the rows
    /// below build, in both directions: a cut below the span on each.
    const INSIDE_ONE_CELL: (f64, f64, f64, f64) = (0.41, 0.43, 0.62, 0.635);

    /// The translations the invariance rows read: the origin, a
    /// building's reach and the edge of a site.
    const TRANSLATIONS: [f64; 3] = [0.0, 100.0, 1.0e5];

    /// **A rational wall's chart speeds move under a translation by
    /// their rounding width alone, and every floor minted from them
    /// certifies or refuses as it does at the origin.** The derivative
    /// enclosure reads every control point as a difference with
    /// another, so the coordinates' magnitude enters only through the
    /// rounding of those differences: a few ulps of the translation,
    /// scaled by the weight ratio and the knot scale. Assembled in the
    /// absolute frame instead, this wall read about `t·|w_d|/w` too
    /// fast (1420 at 100 m, 1.4e6 at 1e5 m), and the 1e-12 m floor
    /// refused at 1e5 m on the width alone.
    #[test]
    fn a_translated_rational_wall_reads_the_origins_chart_speed_and_floors() {
        use super::super::exhaust::{FloorKind, SweepFloor, UvRect};

        let at0 = NurbsBoxes::new(&rational_wall(0.0))
            .chart_speeds()
            .expect("the origin wall mints");
        let root = UvRect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        };
        let floors = |speed: SupSpeed<f64>| {
            [1e-16, 1e-15, 1e-13, 1e-12, 1e-9, 1e-3]
                .map(|m| SweepFloor::chart(root, m, speed, FloorKind::Accounting).is_ok())
        };
        let origin_floors = floors(at0.max());
        // Static witness, not a search: the scan straddles the floor's
        // boundary at the origin, so "identical" below compares both arms.
        assert!(
            origin_floors.contains(&true) && origin_floors.contains(&false),
            "the meter scan must reach both sides of the floor at the origin: {origin_floors:?}"
        );
        for t in TRANSLATIONS {
            let got = NurbsBoxes::new(&rational_wall(t))
                .chart_speeds()
                .unwrap_or_else(|e| panic!("at {t} m the wall refused its chart speed: {e:?}"));
            // The rounding width: 64 ulps of the coordinates' magnitude
            // per unit of `k·max|Δw|/w_min` (3·1.1/0.7 on this wall).
            let width = 64.0 * f64::EPSILON * (t + 1.05) * (3.0 * 1.1 / 0.7);
            for (axis, s, s0) in [("u", got.u, at0.u), ("v", got.v, at0.v)] {
                assert!(
                    (s.get() - s0.get()).abs() <= width,
                    "at {t} m the {axis} speed reads {} against the origin's {} \
                     (rounding width {width:e})",
                    s.get(),
                    s0.get()
                );
            }
            assert_eq!(
                floors(got.max()),
                origin_floors,
                "at {t} m a chart floor decides differently from the origin's"
            );
        }
    }

    /// The chart readings a rigid map must carry: both speeds, the pads
    /// and floor decisions minted from them, and the transversality
    /// margin over three windows of one chart direction against the
    /// plane normal `n`.
    #[derive(Debug, PartialEq)]
    struct ChartReadings {
        speeds: [f64; 2],
        pads: [f64; 2],
        floors: [bool; 6],
        margins: Vec<f64>,
    }

    /// A chart margin's distance from zero, the rigid-map rows' reading
    /// of it: a straddle's is `0`, and a refused enclosure's `NaN`.
    fn mignitude(margin: Option<Clearance>) -> f64 {
        match margin {
            Some(Clearance::Clear(m)) => m.lo(),
            Some(Clearance::Straddles(_)) => 0.0,
            None => f64::NAN,
        }
    }

    /// The windows [`chart_readings`] reads the margin over: the whole
    /// domain, a sub-rectangle across span cells, and one cut inside a
    /// cell.
    const MARGIN_WINDOWS: [(f64, f64, f64, f64); 3] = [
        (0.0, 1.0, 0.0, 1.0),
        (0.0, 0.34, 0.2, 0.55),
        INSIDE_ONE_CELL,
    ];

    fn chart_readings(wall: &NurbsSurface<f64>, n: Vec3<f64>) -> ChartReadings {
        use super::super::exhaust::{FloorKind, SweepFloor, UvRect};
        let boxes = NurbsBoxes::new(wall);
        let speeds = boxes.chart_speeds().expect("the wall mints");
        let root = UvRect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        };
        let (pu, pv) = speeds.pad(1e-3);
        let plane = plane_form(n);
        let (tx, ty) = (1.0_f64, 0.3_f64);
        let tangent = (tx, ty, tx.hypot(ty));
        let margins = MARGIN_WINDOWS
            .into_iter()
            .map(|rect| {
                let margin = chart_transverse_margin(&boxes, ChartPhi(&plane), win(rect), tangent)
                    .expect("no window is degenerate")
                    .clearance()
                    .expect("every stretch is finite");
                mignitude(margin)
            })
            .collect();
        ChartReadings {
            speeds: [speeds.u.get(), speeds.v.get()],
            pads: [pu, pv],
            floors: [1e-16, 1e-15, 1e-13, 1e-12, 1e-9, 1e-3]
                .map(|m| SweepFloor::chart(root, m, speeds.max(), FloorKind::Accounting).is_ok()),
            margins,
        }
    }

    /// Whether a rigid map moved a seated reading `a` to `b` by its
    /// rounding width alone: some ulps of the coordinates' `reach`,
    /// relative to the reading's `magnitude`, times the window's
    /// `scale` — 256 for a speed or pad, 32 for a margin (its measured
    /// worst, 9.44 at `CAD_FUZZ_EFFORT=64`, with about three times
    /// over).
    ///
    /// The magnitude is what the reading's rounding is relative to. A
    /// speed or pad rounds relative to itself
    /// ([`Magnitude::Own`]). A transverse margin does not:
    /// it is `mig(n·d_k) / stretch`, where each `d_k` is no longer than
    /// the stretch, so every coefficient it reads, and the rounding of
    /// each, sits at the stretch's scale, and the margin is that
    /// rounding divided by the stretch. It rounds at magnitude `1`, the
    /// most it can read, whatever small value it lands on
    /// ([`Magnitude::Unit`]).
    fn within_rounding(a: f64, b: f64, reach: f64, scale: f64, magnitude: Magnitude) -> bool {
        let (ulps, m) = match magnitude {
            Magnitude::Own => (256.0, a.abs().max(b.abs())),
            Magnitude::Unit => (32.0, 1.0),
        };
        (a - b).abs() <= ulps * f64::EPSILON * (1.0 + reach) * scale * m
    }

    /// What a reading's rounding is relative to ([`within_rounding`]).
    #[derive(Clone, Copy, Debug)]
    enum Magnitude {
        /// The reading itself: a speed, a pad.
        Own,
        /// One: a margin, a fraction of the stretch its coefficients
        /// are no longer than.
        Unit,
    }

    /// A rigid map of the rotation row's kind: a rotation by `angle`
    /// about the unit `axis` through `pivot`, with the reach its
    /// [`within_rounding`] reads.
    fn rigid_map(
        axis: Vec3<f64>,
        pivot: Point3<f64>,
        angle: f64,
    ) -> (geom_core::Affine3<f64>, f64) {
        let map = geom_core::Affine3::rotation_about_axis(pivot, axis.normalize(), angle);
        (map, 2.0 * (pivot - Point3::origin()).norm() + 4.0)
    }

    /// **A rigid map moves a wall's chart readings by their rounding
    /// width alone, and every floor and tube decision minted from them
    /// stands as it does seated.** Each reading is a norm or a dot with
    /// the plane normal of a vector built from differences of control
    /// points, and a rigid map carries each such vector to its image, so
    /// only the rounding of the image's coordinates enters: a few hundred
    /// ulps of the coordinates' reach, relative, scaled up on a window by
    /// the cut's `1 / width` (a cut net's differences are divided by the
    /// window's width, and its coordinates round at the reach). Relative
    /// to what is [`within_rounding`]'s magnitude: a speed or pad to
    /// itself, a margin to one, since a small margin is a cancellation
    /// among coefficients at the stretch's scale (sampled over 4000 maps,
    /// the worst margin moved 8.1 of these units at magnitude one and 257
    /// at its own 0.0027; 9.44 at magnitude one is the worst measured, at
    /// `CAD_FUZZ_EFFORT=64`). A norm
    /// read off a
    /// per-coordinate box would move by up to √3 instead (5.88 to 8.20
    /// over 32 maps of the 1.8 / 0.7 wall's `u` speed).
    #[test]
    fn a_rigidly_mapped_wall_reads_the_seated_chart_speeds_floors_and_tube() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("enclose::rigid_map_chart_readings");
        let mut walls = vec![
            ("rational wall", rational_wall(0.0)),
            ("two-span patch", multiplicity_2_patch()),
        ];
        walls.extend(varied_nets());
        let n0 = Vec3::new(0.2, -0.5, 0.84).normalize();
        let seated: Vec<ChartReadings> = walls.iter().map(|(_, w)| chart_readings(w, n0)).collect();
        // Static witness, not a search: the margin rows compare a
        // nonzero reading on some seated wall.
        assert!(
            seated.iter().any(|r| r.margins.iter().any(|&m| m > 0.0)),
            "some seated margin must be zero-free: {seated:?}"
        );
        let window_scale = MARGIN_WINDOWS.map(|(u0, u1, v0, v1)| 1.0 / (u1 - u0).min(v1 - v0));
        for _ in 0..fuzz::scaled(32) {
            let axis = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            let pivot = Point3::new(
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
            );
            let angle = rng.range(0.0, core::f64::consts::TAU);
            let (map, reach) = rigid_map(axis, pivot, angle);
            for ((name, wall), at) in walls.iter().zip(&seated) {
                let image = chart_readings(
                    &wall.map_points(|p| map.transform_point(p)),
                    map.linear * n0,
                );
                let pairs = at
                    .speeds
                    .iter()
                    .zip(&image.speeds)
                    .chain(at.pads.iter().zip(&image.pads))
                    .map(|(&a, &b)| (a, b, 1.0, Magnitude::Own))
                    .chain(
                        at.margins
                            .iter()
                            .zip(&image.margins)
                            .zip(window_scale)
                            .map(|((&a, &b), k)| (a, b, k, Magnitude::Unit)),
                    );
                for (a, b, scale, magnitude) in pairs {
                    assert!(
                        within_rounding(a, b, reach, scale, magnitude),
                        "{name}: a rigid map about {axis:?} through {pivot:?} by {angle} moved \
                         a chart reading {a} to {b}: seated {at:?}, mapped {image:?} — {}",
                        fuzz::replay()
                    );
                }
                assert_eq!(
                    image.floors,
                    at.floors,
                    "{name}: a chart floor decides differently under the map about {axis:?} \
                     by {angle} — {}",
                    fuzz::replay()
                );
            }
        }
    }

    /// **The fuzzer's recorded maps, as fixed rows.** Four seeds of
    /// [`a_rigidly_mapped_wall_reads_the_seated_chart_speeds_floors_and_tube`]
    /// went red on the two-span patch's second-window margin, which sits
    /// at 0.0027 of its stretch: each map moved it by about 4e-15, past
    /// a few hundred ulps of 0.0027 and within a few dozen of one.
    /// Each map, written down: every speed and pad stays within its
    /// rounding at its own value, every margin within its rounding at
    /// one, and every floor decides as seated.
    #[test]
    fn the_recorded_rigid_maps_move_a_small_margin_by_its_stretchs_rounding() {
        // (seed, axis, pivot, angle), as each failure printed them.
        let maps = [
            (
                "0x8371abdecebb95f9 (effort 8)",
                Vec3::new(0.8892767327884497, -0.3111456490169011, 0.529547310454898),
                Point3::new(-0.7856759962338078, 0.5412358116783427, 1.931254384335574),
                3.30562505731778,
            ),
            (
                "0x166d62361818555e",
                Vec3::new(
                    -0.9254990197806239,
                    -0.1674496796624283,
                    -0.38154305676260414,
                ),
                Point3::new(
                    1.1971011302698784,
                    -0.13768816972372022,
                    -0.5807137925187895,
                ),
                0.5675790275065047,
            ),
            (
                "0xdfa19917eaceb89e",
                Vec3::new(0.2896241433614475, -0.1361927893414525, 0.6967084815427922),
                Point3::new(0.40140272923285636, 0.4976481229205518, -0.6405201135113732),
                3.6398997930903314,
            ),
            (
                "0x1d0a3b646ab0444b",
                Vec3::new(-0.15680770128407673, 0.9181613401775988, 0.3246244410860559),
                Point3::new(0.4461639737775851, 0.612123104391344, -0.458107698741939),
                2.91710539156148,
            ),
        ];
        let wall = multiplicity_2_patch();
        let n0 = Vec3::new(0.2, -0.5, 0.84).normalize();
        let at = chart_readings(&wall, n0);
        let window_scale = MARGIN_WINDOWS.map(|(u0, u1, v0, v1)| 1.0 / (u1 - u0).min(v1 - v0));
        for (seed, axis, pivot, angle) in maps {
            let (map, reach) = rigid_map(axis, pivot, angle);
            let image = chart_readings(
                &wall.map_points(|p| map.transform_point(p)),
                map.linear * n0,
            );
            for (&a, &b) in at
                .speeds
                .iter()
                .zip(&image.speeds)
                .chain(at.pads.iter().zip(&image.pads))
            {
                assert!(
                    within_rounding(a, b, reach, 1.0, Magnitude::Own),
                    "{seed}: a speed or pad moved {a} to {b}"
                );
            }
            for ((&a, &b), k) in at.margins.iter().zip(&image.margins).zip(window_scale) {
                assert!(
                    within_rounding(a, b, reach, k, Magnitude::Unit),
                    "{seed}: a margin moved {a} to {b}"
                );
            }
            assert_eq!(
                image.floors, at.floors,
                "{seed}: a floor decides differently"
            );
        }
    }

    /// **The rotation row goes red on a per-coordinate fold.** The
    /// mutation of the reading the row pins: the outward norm of the
    /// derivative box (and of the transverse stretch's box), the fold
    /// the chart readings took before. Under two written-down rotations
    /// of the 1.8 / 0.7 wall the fold moves far past
    /// [`within_rounding`] while [`NurbsBoxes::speed_sup`] and the
    /// transverse stretch stay inside it, so the row's comparator tells
    /// the two apart on these maps alone. The `v` fold stays too: that
    /// field keeps one direction, and a box of one direction scaled by
    /// an interval reads the same norm in any frame.
    #[test]
    fn the_rotation_row_reads_red_on_a_per_coordinate_fold() {
        let tangent: (f64, f64) = (1.0, 0.3);
        let tn = tangent.0.hypot(tangent.1);
        let (ex, ey) = (
            Interval::point(-tangent.1 / tn),
            Interval::point(tangent.0 / tn),
        );
        let n = Vec3::new(0.2, -0.5, 0.84).normalize();
        let whole = (0.0, 1.0, 0.0, 1.0);
        // `[fold u, fold v, fold stretch, speed u, speed v, stretch]`.
        let readings = |wall: &NurbsSurface<f64>, n: Vec3<f64>| {
            let boxes = NurbsBoxes::new(wall);
            let fold = |b: Box3| norm_sup(&[b.x, b.y, b.z]);
            let (du, dv) = (
                boxes.deriv_box(win((0.0, 1.0, 0.0, 1.0)), true),
                boxes.deriv_box(win((0.0, 1.0, 0.0, 1.0)), false),
            );
            let fold_stretch = fold(Box3 {
                x: du.x * ex + dv.x * ey,
                y: du.y * ex + dv.y * ey,
                z: du.z * ex + dv.z * ey,
            });
            let n = [n.x, n.y, n.z].map(Interval::point);
            [
                fold(du),
                fold(dv),
                fold_stretch,
                boxes.speed_sup(win((0.0, 1.0, 0.0, 1.0)), true),
                boxes.speed_sup(win((0.0, 1.0, 0.0, 1.0)), false),
                boxes.transverse_readings(win(whole), n, ex, ey).sup,
            ]
        };
        let wall = rational_wall(0.0);
        let seated = readings(&wall, n);
        for (axis, pivot, angle) in [
            (
                Vec3::new(0.0, 0.0, 1.0),
                Point3::origin(),
                core::f64::consts::FRAC_PI_4,
            ),
            (Vec3::new(1.0, 1.0, 1.0), Point3::new(3.0, -2.0, 5.0), 1.0),
        ] {
            let (map, reach) = rigid_map(axis, pivot, angle);
            let image = readings(&wall.map_points(|p| map.transform_point(p)), map.linear * n);
            let moved: Vec<bool> = seated
                .iter()
                .zip(&image)
                .map(|(&a, &b)| !within_rounding(a, b, reach, 1.0, Magnitude::Own))
                .collect();
            assert_eq!(
                moved,
                [true, false, true, false, false, false],
                "about {axis:?} by {angle}: which readings moved past the rounding width \
                 (fold u, fold v, fold stretch, speed u, speed v, stretch); seated {seated:?}, \
                 mapped {image:?}"
            );
        }
    }

    /// A net of degree `pu × pv` over the given clamped knots: a curved
    /// sheet, with weights `1 + spread·((3i + 2j) mod 5 − 2)/2`, so
    /// `spread` near 0 is nearly polynomial and larger is strongly
    /// rational.
    fn varied_net(
        pu: usize,
        ku: Vec<f64>,
        pv: usize,
        kv: Vec<f64>,
        spread: f64,
    ) -> NurbsSurface<f64> {
        let ku = geom_core::spline::KnotVector::clamped(ku, pu).expect("clamped u");
        let kv = geom_core::spline::KnotVector::clamped(kv, pv).expect("clamped v");
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let mut control = Vec::with_capacity(nu * nv);
        let mut weights = Vec::with_capacity(nu * nv);
        for iu in 0..nu {
            for iv in 0..nv {
                let (a, b) = (iu as f64, iv as f64);
                control.push(Point3::new(
                    0.4 * a + 0.05 * b * b,
                    0.5 * b + 0.1 * a * a,
                    0.2 * ((iu * 7 + iv * 3) % 5) as f64 - 0.3 * a,
                ));
                let step = (((3 * iu + 2 * iv) % 5) as f64 - 2.0) / 2.0;
                weights.push(if spread < 1.0 {
                    1.0 + spread * step
                } else {
                    spread.powf(step)
                });
            }
        }
        NurbsSurface::new(ku, kv, control, weights).expect("valid net")
    }

    /// The nets the dominance rows read beyond the rational wall and
    /// the two-span patch: polynomial and near-polynomial weights,
    /// non-uniform knots, and higher degree, where the quotient's own
    /// slack is small. A `spread` below one reads the weights as
    /// `1 ± spread`, at one and above as `spread^{±1}`
    /// ([`wide_weight_nets`]).
    fn varied_nets() -> Vec<(&'static str, NurbsSurface<f64>)> {
        let cubic_nonuniform = vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.45, 1.0, 1.0, 1.0, 1.0];
        let quadratic_nonuniform = vec![0.0, 0.0, 0.0, 0.6, 1.0, 1.0, 1.0];
        let quartic = vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.35, 1.0, 1.0, 1.0, 1.0, 1.0];
        let linear = vec![0.0, 0.0, 1.0, 1.0];
        vec![
            (
                "cubic × quadratic, non-uniform, polynomial",
                varied_net(
                    3,
                    cubic_nonuniform.clone(),
                    2,
                    quadratic_nonuniform.clone(),
                    0.0,
                ),
            ),
            (
                "cubic × quadratic, non-uniform, weights within 2% of 1",
                varied_net(
                    3,
                    cubic_nonuniform.clone(),
                    2,
                    quadratic_nonuniform.clone(),
                    0.02,
                ),
            ),
            (
                "cubic × quadratic, non-uniform, weights 0.7 to 1.3",
                varied_net(3, cubic_nonuniform, 2, quadratic_nonuniform, 0.3),
            ),
            (
                "quartic × linear, weights within 10% of 1",
                varied_net(4, quartic.clone(), 1, linear.clone(), 0.1),
            ),
            (
                "quartic × linear, weights 0.4 to 1.6",
                varied_net(4, quartic, 1, linear, 0.6),
            ),
        ]
    }

    /// Nets with weights spread over decades, for the dominance rows: a
    /// cut's restriction and halving run there on weight powers up to
    /// eighteen orders apart (`W³` at `10^{±3}`).
    fn wide_weight_nets() -> Vec<(&'static str, NurbsSurface<f64>)> {
        vec![
            (
                "cubic × quadratic, non-uniform, weights 1e-3 to 1e3",
                varied_net(
                    3,
                    vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.45, 1.0, 1.0, 1.0, 1.0],
                    2,
                    vec![0.0, 0.0, 0.0, 0.6, 1.0, 1.0, 1.0],
                    1e3,
                ),
            ),
            (
                "quartic × linear, weights 1e-2 to 1e2",
                varied_net(
                    4,
                    vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.35, 1.0, 1.0, 1.0, 1.0, 1.0],
                    1,
                    vec![0.0, 0.0, 1.0, 1.0],
                    1e2,
                ),
            ),
        ]
    }

    /// **A block is read on its pieces.** The flat wall `z = 1e-6·x` of
    /// `m5_pr7_ssi`'s bent chart path (`x` quadratic in `u`, its `v`
    /// slope `α·x_v` running from `−1.6e-8` to `−8e-9` across the
    /// `v = 0` side): over the strip `v ∈ [0, 10⁻³]` the box's `z` is the
    /// true range to rounding. Read as one piece the strip keeps the
    /// degree-elevated hull of `x_v`'s `u` coefficients and its upper end
    /// sits at `−5.3e-9`, which the boundary pass reads as a slope inside
    /// the band at `ε = 1e-9`.
    #[test]
    fn a_block_is_read_on_its_pieces() {
        let (alpha, width, kappa, mu) = (1e-6, 0.01, 0.8, 0.2);
        let (lin, square, hump) = ([-0.5, 0.0, 0.5], [0.25, -0.25, 0.25], [0.0, 2.0, 0.0]);
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let mut control = Vec::new();
        for i in 0..3 {
            for (j, h) in hump.iter().enumerate() {
                let x = width * (lin[i] - kappa * square[i] * h - mu * h);
                control.push(Point3::new(x, 0.25 * j as f64, alpha * x));
            }
        }
        let s = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap();
        let z = NurbsBoxes::new(&s)
            .deriv_box(win((0.0, 1.0, 0.0, 1e-3)), false)
            .z;
        // The true range: `α·width·4·(1 − 2v)·(−κ(u − ½)² − μ)` at
        // `v ∈ [0, 10⁻³]`.
        let (lo, hi) = (-1.6e-8, -7.984e-9);
        assert!(
            z.lo() <= lo && hi <= z.hi() && z.lo() >= lo - 1e-22 && z.hi() <= hi + 1e-20,
            "the strip's z box [{:e}, {:e}] against the true [{lo:e}, {hi:e}]",
            z.lo(),
            z.hi()
        );
    }

    /// **A coordinate held at one value is read at that value.** Over a
    /// line `u = c` or `v = c` of a wall, at a side and inside a span, a
    /// partial's box holds the partial sampled along the line, and is no
    /// wider than the box over a thin strip that holds the line.
    ///
    /// Red where a window of no width reads its whole span: the box is
    /// then as wide as the wall.
    #[test]
    fn a_held_coordinate_is_read_at_its_value() {
        let ends = |t: &[f64]| (t[0], t[t.len() - 1]);
        for (name, s) in &varied_nets() {
            let boxes = NurbsBoxes::new(s);
            let (du, dv) = (
                ends(s.knot_values_u().values()),
                ends(s.knot_values_v().values()),
            );
            for held_u in [true, false] {
                let ((lo, hi), (a, b)) = if held_u { (du, dv) } else { (dv, du) };
                let within = |t: f64| lo + t * (hi - lo);
                let run = (a + 0.31 * (b - a), a + 0.34 * (b - a));
                let rect = |c: (f64, f64)| {
                    win(if held_u {
                        (c.0, c.1, run.0, run.1)
                    } else {
                        (run.0, run.1, c.0, c.1)
                    })
                };
                for c in [lo, within(0.37), hi] {
                    let w = 1e-6 * (hi - lo);
                    let strip = ((c - w).max(lo), (c + w).min(hi));
                    for along_u in [true, false] {
                        let line = boxes.deriv_box(rect((c, c)), along_u);
                        let thin = boxes.deriv_box(rect(strip), along_u);
                        let what = format!("{name}, u held {held_u}, at {c}, S_u {along_u}");
                        for k in 0..=8 {
                            let t = run.0 + (run.1 - run.0) * f64::from(k) / 8.0;
                            let (u, v) = if held_u { (c, t) } else { (t, c) };
                            let j = s.ders(u, v);
                            let d = if along_u { j.du } else { j.dv };
                            for (d, x) in [(d.x, line.x), (d.y, line.y), (d.z, line.z)] {
                                let e = 1e-12 * (1.0 + d.abs());
                                assert!(x.lo() - e <= d && d <= x.hi() + e, "{what}: {d} {x:?}");
                            }
                        }
                        for (l, t) in [(line.x, thin.x), (line.y, thin.y), (line.z, thin.z)] {
                            let e = 1e-12 * (1.0 + t.hi().abs().max(t.lo().abs()));
                            assert!(
                                t.lo() - e <= l.lo() && l.hi() <= t.hi() + e,
                                "{what}: the line's {l:?} against the strip's {t:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **Each cell's derivative box holds the true derivative.** The box
    /// is the hull of the cell's coefficient ratios `a_k/b_k`, of which
    /// `S_d` is a convex combination; it must contain `S_d` read from
    /// `ders` at a dense grid of the cell's parameters (ends included).
    /// The slack is the f64 rounding of `ders`.
    #[test]
    fn each_cells_derivative_box_holds_the_sampled_derivative() {
        let mut nets = varied_nets();
        nets.extend(wide_weight_nets());
        nets.push(("rational wall", rational_wall(0.0)));
        nets.push(("two-span patch", multiplicity_2_patch()));
        let n = 16;
        for (name, s) in &nets {
            let (ku, kv) = (s.knots_u_f64_interim(), s.knots_v_f64_interim());
            for su in ku.first_span()..=ku.last_span() {
                for sv in kv.first_span()..=kv.last_span() {
                    let Some(win) = s.window(su, sv) else {
                        continue;
                    };
                    let (ua, ub) = (ku.knots()[su], ku.knots()[su + 1]);
                    let (va, vb) = (kv.knots()[sv], kv.knots()[sv + 1]);
                    let net =
                        CellNet::of_block(&Block::of_cell(win, None).expect("the cell's block"));
                    for along_u in [true, false] {
                        let b = net.derivative_box(along_u);
                        // A cell's far end belongs to the next span (`ders`
                        // reads the span starting there), so it is sampled
                        // only where it is the domain's end.
                        let iu_end = if ub == ku.domain().1 { n } else { n - 1 };
                        let jv_end = if vb == kv.domain().1 { n } else { n - 1 };
                        for i in 0..=iu_end {
                            for j in 0..=jv_end {
                                let u = ua + (ub - ua) * f64::from(i) / f64::from(n);
                                let v = va + (vb - va) * f64::from(j) / f64::from(n);
                                let jet = s.ders(u, v);
                                let d = if along_u { jet.du } else { jet.dv };
                                for (c, x) in [(b.x, d.x), (b.y, d.y), (b.z, d.z)] {
                                    let slack = 32.0 * f64::EPSILON * x.abs().max(1.0);
                                    assert!(
                                        c.lo() - slack <= x && x <= c.hi() + slack,
                                        "{name}: S_d (along_u = {along_u}) {x} at ({u}, {v}) \
                                         outside [{}, {}] on cell ({su}, {sv})",
                                        c.lo(),
                                        c.hi()
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// **The derivative box dominates the true derivative, sampled
    /// densely**, over the whole domain and over sub-rectangles, on the
    /// rational wall and the two-span patch at every translation, and on
    /// [`varied_nets`]: each
    /// sampled component lies in the box, and the chart speed and the
    /// window's [`NurbsBoxes::speed_sup`] are at least every sampled
    /// speed. The chart probe's readings along a chart direction `e`
    /// dominate too: `n·(S_u·e.x + S_v·e.y)` lies in their enclosure and
    /// `‖S_u·e.x + S_v·e.y‖` is at most their stretch. The true derivative is evaluated on
    /// the origin wall, so the samples carry no rounding of the far
    /// coordinates. The translated net is not exactly the origin's
    /// moved, though: each control point rounds to an ulp of `t` as it
    /// is built, and a derivative box tight at a cell corner (one cut
    /// below its span) reads that rounding times the knot scale and
    /// the weight ratio. So the slack is `ders`' own f64 rounding at
    /// the origin plus `64·ε_mach·t`.
    #[test]
    fn the_derivative_box_dominates_the_dense_sampled_true_derivative() {
        let patch = multiplicity_2_patch();
        let mut cases: Vec<(String, NurbsSurface<f64>, NurbsSurface<f64>, f64)> = TRANSLATIONS
            .iter()
            .map(|&t| {
                (
                    format!("rational wall at {t} m"),
                    rational_wall(t),
                    rational_wall(0.0),
                    t,
                )
            })
            .collect();
        for t in TRANSLATIONS {
            let shifted = patch.map_points(|p| Point3::new(p.x + t, p.y + t, p.z + t));
            cases.push((
                format!("two-span patch at {t} m"),
                shifted,
                patch.clone(),
                t,
            ));
        }
        for (name, net) in varied_nets().into_iter().chain(wide_weight_nets()) {
            cases.push((name.to_string(), net.clone(), net, 0.0));
        }
        let n = 16;
        let plane_n = [0.2, -0.5, 0.84];
        let e = (-0.3 / 1.0_f64.hypot(0.3), 1.0 / 1.0_f64.hypot(0.3));
        for (name, wall, origin, t) in &cases {
            let slack = |x: f64| 8.0 * f64::EPSILON * x.abs().max(1.0) + 64.0 * f64::EPSILON * t;
            let boxes = NurbsBoxes::new(wall);
            let speeds = boxes.chart_speeds().expect("mints");
            // The whole domain, a narrow window inside one span cell,
            // then a 3×3 grid of sub-rectangles.
            let mut rects = vec![(0.0, 1.0, 0.0, 1.0), INSIDE_ONE_CELL];
            for i in 0..3 {
                for j in 0..3 {
                    let (a, b) = (f64::from(i) / 3.0, f64::from(j) / 3.0);
                    rects.push((a, a + 1.0 / 3.0, b, b + 1.0 / 3.0));
                }
            }
            for (u0, u1, v0, v1) in rects {
                let du = boxes.deriv_box(win((u0, u1, v0, v1)), true);
                let dv = boxes.deriv_box(win((u0, u1, v0, v1)), false);
                let sup =
                    [true, false].map(|along_u| boxes.speed_sup(win((u0, u1, v0, v1)), along_u));
                let TransverseReadings {
                    along: phi,
                    sup: stretch,
                    inf: stretch_inf,
                } = boxes.transverse_readings(
                    win((u0, u1, v0, v1)),
                    plane_n.map(Interval::point),
                    Interval::point(e.0),
                    Interval::point(e.1),
                );
                for i in 0..=n {
                    for j in 0..=n {
                        let u = u0 + (u1 - u0) * f64::from(i) / f64::from(n);
                        let v = v0 + (v1 - v0) * f64::from(j) / f64::from(n);
                        let jet = origin.ders(u, v);
                        let along = jet.du * e.0 + jet.dv * e.1;
                        let dot =
                            plane_n[0] * along.x + plane_n[1] * along.y + plane_n[2] * along.z;
                        assert!(
                            phi.lo() - slack(dot) <= dot && dot <= phi.hi() + slack(dot),
                            "{name}: n·(S_u·e.x + S_v·e.y)({u}, {v}) = {dot} outside [{}, {}] \
                             over [{u0}, {u1}]×[{v0}, {v1}]",
                            phi.lo(),
                            phi.hi()
                        );
                        assert!(
                            along.norm() <= stretch + slack(along.norm()),
                            "{name}: |S_u·e.x + S_v·e.y|({u}, {v}) = {} above the stretch \
                             {stretch} over [{u0}, {u1}]×[{v0}, {v1}]",
                            along.norm()
                        );
                        assert!(
                            stretch_inf.is_nan()
                                || stretch_inf <= along.norm() + slack(along.norm()),
                            "{name}: |S_u·e.x + S_v·e.y|({u}, {v}) = {} below the stretch's \
                             lower bound {stretch_inf} over [{u0}, {u1}]×[{v0}, {v1}]",
                            along.norm()
                        );
                        for (which, b, d, s) in
                            [("u", du, jet.du, speeds.u), ("v", dv, jet.dv, speeds.v)]
                        {
                            for (c, x) in [(b.x, d.x), (b.y, d.y), (b.z, d.z)] {
                                assert!(
                                    c.lo() - slack(x) <= x && x <= c.hi() + slack(x),
                                    "{name}: S_{which}({u}, {v}) component {x} outside \
                                     [{}, {}] over [{u0}, {u1}]×[{v0}, {v1}]",
                                    c.lo(),
                                    c.hi()
                                );
                            }
                            let speed = d.norm();
                            let window = sup[usize::from(which == "v")];
                            assert!(
                                speed <= s.get().min(window) + slack(speed),
                                "{name}: |S_{which}({u}, {v})| = {speed} above the chart \
                                 speed {} or the window's {window} over \
                                 [{u0}, {u1}]×[{v0}, {v1}]",
                                s.get()
                            );
                        }
                    }
                }
            }
        }
    }

    /// The plane through the origin normal to `n`, by its form, the one
    /// way limb 3 reads a plane.
    fn plane_form(n: Vec3<f64>) -> super::super::residual::ImplicitForm {
        let u_ref = if n.x.abs() < 0.5 * n.norm() {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        super::super::residual::ImplicitForm::of(&Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), n, u_ref),
        })
        .expect("a plane has a form")
    }

    /// **A straddling chart margin holds every sine the window reads,
    /// where the stretch varies across it.** The flat quad in `z = 0`
    /// with its far corner drawn out to `(3, 2)`, so `S_u = (1 + 2v, v)`
    /// grows threefold from `v = 0` to `v = 1` and turns, against the
    /// plane whose normal is `(−½, 2, 0)`. Read along `u`, `n·S_u` changes
    /// sign at `v = ½`, so the enclosure straddles, and its normalised
    /// ends must hold the sine `n̂·S_u/‖S_u‖` at every sampled point: about
    /// `−0.24` at `v = 0`, where the stretch is least. Red against a
    /// straddle divided by the upper bound on the stretch alone, which
    /// shrinks its ends toward zero to about `±0.08`.
    #[test]
    fn a_straddling_chart_margin_holds_every_sampled_sine() {
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("clamped linear");
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(3.0, 2.0, 0.0),
        ];
        let quad = NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).expect("quad");
        let boxes = NurbsBoxes::new(&quad);
        let n = Vec3::new(-0.5, 2.0, 0.0);
        let plane = plane_form(n);
        // e⊥ = (−t.y, t.x)/‖t‖ = (1, 0): the transverse direction is `u`.
        let margin = chart_transverse_margin(
            &boxes,
            ChartPhi(&plane),
            win((0.0, 1.0, 0.0, 1.0)),
            (0.0, -1.0, 1.0),
        )
        .expect("the window is not degenerate");
        let ChartMargin::Read(Clearance::Straddles(i)) = margin else {
            panic!("the margin straddles: {margin:?}");
        };
        for j in 0..=20 {
            let v = f64::from(j) / 20.0;
            let su = Vec3::new(1.0 + 2.0 * v, v, 0.0);
            let sine = n.dot(su) / (n.norm() * su.norm());
            assert!(
                i.lo() <= sine && sine <= i.hi(),
                "v = {v}: the sine {sine} outside the margin [{}, {}]",
                i.lo(),
                i.hi()
            );
        }
    }

    /// **A curved partner's chart margin is a sine, whatever the form's
    /// scale.** The flat unit square in `z = 0` against spheres of radius
    /// `R` through its middle, each centred below it 60° off the square,
    /// so every sphere crosses the square there at the same angle: a
    /// window about the middle, read across the section, reads `cos 60°`
    /// at `R = 1` and at `R = 100` alike, never above 1. Red against the
    /// margin read without `‖∇f‖` (it then grows with the canonical
    /// form's `2R`).
    #[test]
    fn a_curved_partners_chart_margin_is_a_sine_at_every_scale() {
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("clamped linear");
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
        ];
        let square = NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).expect("square");
        let boxes = NurbsBoxes::new(&square);
        let (tx, ty) = (0.0_f64, 1.0_f64);
        let margin = |radius: f64| {
            // The sphere's centre below the square's middle, along the
            // direction 60° off the square, so its surface crosses the
            // square at `(½, ½)` at 30° to it.
            let (s, c) = (
                std::f64::consts::FRAC_PI_3.sin(),
                std::f64::consts::FRAC_PI_3.cos(),
            );
            let sphere = Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.5 - radius * c, 0.5, -radius * s),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            };
            let form = super::super::residual::ImplicitForm::of(&sphere).expect("a sphere");
            chart_transverse_margin(
                &boxes,
                ChartPhi(&form),
                win((0.499, 0.501, 0.499, 0.501)),
                (tx, ty, 1.0),
            )
            .expect("the window is not degenerate")
            .clearance()
            .expect("the stretch is finite")
            .and_then(Clearance::clear)
            .unwrap_or(f64::NAN)
        };
        let (unit, large) = (margin(1.0), margin(100.0));
        for (r, m) in [(1.0, unit), (100.0, large)] {
            assert!(
                (0.45..=0.5 + 1e-3).contains(&m),
                "R = {r}: the margin {m} is no lower bound near cos 60° = ½"
            );
        }
        assert!(
            (unit / large - 1.0).abs() < 0.05,
            "the margin moved with the form's scale: {unit} at R = 1, {large} at R = 100"
        );
    }

    /// **A curved partner's chart margin bounds the sine from below over
    /// a window where `‖∇f‖` varies.** The flat unit square in `z = 0`,
    /// read across `u` over the whole square, against a sphere centred at
    /// `(−1, ½, 0)`: `∇f ∝ (x + 1, y − ½, 0)`, so the sine of the angle
    /// between the partner and the square's `u` direction is
    /// `(x + 1)/√((x + 1)² + (y − ½)²)`, least (`2/√5 ≈ 0.894`) at the
    /// square's `x = 0` corners, while `‖∇f‖` doubles across the square.
    /// The margin lies below every sampled sine. Red against the margin
    /// divided by a lower bound on `‖∇f‖` (it reads 1), and against it
    /// divided by half the upper bound (0.97).
    #[test]
    fn a_curved_partners_chart_margin_is_below_every_sine_in_its_window() {
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("clamped linear");
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
        ];
        let square = NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).expect("square");
        let boxes = NurbsBoxes::new(&square);
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(-1.0, 0.5, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.2, geom_core::Tol::witness()),
        };
        let form = super::super::residual::ImplicitForm::of(&sphere).expect("a sphere");
        let m = chart_transverse_margin(
            &boxes,
            ChartPhi(&form),
            win((0.0, 1.0, 0.0, 1.0)),
            (0.0, 1.0, 1.0),
        )
        .expect("the window is not degenerate")
        .clearance()
        .expect("the stretch is finite")
        .and_then(Clearance::clear)
        .unwrap_or(f64::NAN);
        let least = (0..=20)
            .flat_map(|i| (0..=20).map(move |j| (f64::from(i) / 20.0, f64::from(j) / 20.0)))
            .map(|(x, y)| (x + 1.0) / (x + 1.0).hypot(y - 0.5))
            .fold(f64::INFINITY, f64::min);
        assert!(
            m > 0.0 && m <= least,
            "the margin {m} against the least sampled sine {least}"
        );
    }

    /// The unit sphere about `(0, 0, 1)` resting on the biquadratic wall
    /// `z = 0.505x² + 0.495y²` over `[−0.1, 0.1]²`, its chart
    /// `x = −0.1 + 0.2u`, `y = −0.1 + 0.2v`: they touch at the chart's
    /// middle and stand `0.005(x² − y²)` apart to second order, so the
    /// section runs along the chart's diagonals and crosses at a sine of
    /// about a hundredth of its distance from the middle in metres.
    pub(in crate::ssi) fn nearly_osculating() -> (NurbsSurface<f64>, Surface<f64>) {
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
            .expect("clamped quadratic");
        let bern = |a: f64| [a * 0.01, -a * 0.01, a * 0.01];
        let (zx, zy) = (bern(0.505), bern(0.495));
        let at = [-0.1, 0.0, 0.1];
        let control = (0..9)
            .map(|n| Point3::new(at[n / 3], at[n % 3], zx[n / 3] + zy[n % 3]))
            .collect();
        let wall = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).expect("the wall");
        let ball = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        (wall, ball)
    }

    /// **A wall boxed in a frame of its own is read at no point as the
    /// world's**: [`nearly_osculating`], seated about a window at a point of
    /// the section, where the box's reading holds zero. The seated wall has
    /// no point reading, and `φ` read on it holds the world's fine value.
    /// Red against the seat not asked: the world's point is then put
    /// through the partner written in the seat, which stands about another
    /// origin.
    #[test]
    fn a_seated_wall_has_no_point_reading_of_the_world() {
        let (wall, ball) = nearly_osculating();
        let form = super::super::residual::ImplicitForm::of(&ball).expect("a sphere");
        let boxes = NurbsBoxes::new(&wall);
        let w = UvWindow::new(0.5, 0.5, 0.5, 0.5).expect("a point");
        let partner = ChartPhi(&form);
        let world = partner.at_point(&boxes, w).expect("a value");
        let seated = partner.seat_about(&boxes, Some(w));
        assert!(seated.boxes.bounded_point(w).is_none());
        let phi = ChartPhi(&seated.form);
        let b = seated.boxes.rect_box(w);
        let box_reading = seated.form.value(seated.form.framed(b));
        assert!(
            box_reading.lo() <= 0.0 && 0.0 <= box_reading.hi(),
            "FIXTURE: the box's reading holds zero: {box_reading:?}"
        );
        assert!(phi.at_point(&seated.boxes, w).is_none());
        assert!(box_reading.lo() <= world.lo() && world.hi() <= box_reading.hi());
    }

    /// **A window's transverse margin follows the surfaces' relative
    /// curvature** (C2's limb 3): on [`nearly_osculating`], windows along
    /// the diagonal, a fifth of the chart wide and closer in a fifth of
    /// their distance from the middle, one of them padded past the wall's
    /// corner, read across the diagonal: each is zero-free, and its
    /// enclosure holds the sine `0.01·√2·|x|` the pair crosses at there,
    /// to a hundredth of it. A cell off the section by a fifth of its
    /// distance from the middle, half as wide, on the side where `φ`'s
    /// quartic term adds to its quadratic one, is read clear of zero.
    ///
    /// Red against the slope read at first order alone (every window
    /// straddles), against a window read uncut past the wall's corner
    /// (the last straddles), and against the cell read on the wall's box
    /// alone (it holds zero).
    #[test]
    fn a_nearly_osculating_windows_readings_follow_the_relative_curvature() {
        let (wall, ball) = nearly_osculating();
        let form = super::super::residual::ImplicitForm::of(&ball).expect("a sphere");
        let boxes = NurbsBoxes::new(&wall);
        let root = 0.5_f64.sqrt();
        for (at, half) in [(0.05, 0.005), (0.1, 0.01), (0.3, 0.03), (0.49, 0.05)] {
            let c = 0.5 + at;
            let margin = chart_transverse_margin(
                &boxes,
                ChartPhi(&form),
                win((c - half, c + half, c - half, c + half)),
                (root, root, 1.0),
            )
            .expect("the window is not degenerate");
            let ChartMargin::Read(Clearance::Clear(sine)) = margin else {
                panic!("{at} from the middle the window reads {margin:?}");
            };
            let truth = 0.01 * std::f64::consts::SQRT_2 * 0.2 * at;
            assert!(
                sine.lo() <= 1.01 * truth && 0.99 * truth <= sine.hi(),
                "{at} from the middle: {sine:?} misses the sine {truth}"
            );
        }
        for at in [0.01, 0.1, 0.4] {
            let (u, v, half) = (0.5 + 0.8 * at, 0.5 + at, 0.05 * at);
            assert_eq!(
                ChartPhi(&form)
                    .clear_of_zero(&boxes, Some(win((u - half, u + half, v - half, v + half)))),
                Some(true),
                "a cell {at} from the middle, off the section"
            );
        }
    }

    /// The curved partner `s` carried by the rigid map `map`.
    fn carried(s: &Surface<f64>, map: &geom_core::Affine3<f64>) -> Surface<f64> {
        let of = |f: &geom::Frame<f64>| {
            geom::Frame::new(
                map.transform_point(f.origin()),
                map.linear * f.axis(),
                map.linear * f.u_ref(),
            )
        };
        match s.clone() {
            Surface::Cylinder { frame, radius } => Surface::Cylinder {
                frame: of(&frame),
                radius,
            },
            Surface::Sphere { frame, radius } => Surface::Sphere {
                frame: of(&frame),
                radius,
            },
            Surface::Torus { frame, ring } => Surface::Torus {
                frame: of(&frame),
                ring,
            },
            Surface::Cone(cone) => Surface::Cone(cone.placed(of(&cone.held_frame()))),
            other => unreachable!("not a curved partner: {other:?}"),
        }
    }

    /// **Two certified readings that disagree refuse, whatever the third
    /// says** ([`meet_readings`]), in a build with assertions by its
    /// assertion and in one without by the refused enclosure; a refused
    /// reading is passed over. Red against the pairs met before the
    /// triple, each refused pair then passed over as a refused reading
    /// is: the odd one out meets nothing and the value certifies.
    #[test]
    fn a_reading_disjoint_from_the_others_refuses() {
        let i = Interval::from_bounds;
        let (low, wide, high) = (i(0.0, 1.0), i(0.5, 1.5), i(2.0, 3.0));
        for odd in [[high, low, wide], [low, high, wide], [low, wide, high]] {
            let met = std::panic::catch_unwind(|| meet_readings(odd));
            assert!(
                met.is_err() || met.is_ok_and(|m| !m.is_certified()),
                "{odd:?}"
            );
        }
        let refused = Interval::refused();
        let met = meet_readings([low, refused, wide]);
        assert_eq!((met.lo(), met.hi()), (0.5, 1.0));
        assert!(!meet_readings([refused; 3]).is_certified());
    }

    /// The curved partner `s` stored otherwise: a sphere's frame turned by
    /// `spin` (an axis and an angle) about its centre; a cylinder's or a
    /// torus's turned by the angle about its own axis, stored the other
    /// way round where `flipped`, a cylinder's origin slid by `slide`
    /// along it; a cone's turned about its axis alone, which points into
    /// its opening nappe.
    fn restored(
        s: &Surface<f64>,
        (axis, angle): (Vec3<f64>, f64),
        slide: f64,
        flipped: bool,
    ) -> Surface<f64> {
        let turned = |f: &geom::Frame<f64>, about: Vec3<f64>, slide: f64, flipped: bool| {
            let map = geom_core::Affine3::rotation_about_axis(
                Point3::new(0.0, 0.0, 0.0),
                about.normalize(),
                angle,
            );
            let axis = map.linear * f.axis();
            geom::Frame::new(
                f.origin() + f.axis() * slide,
                if flipped { -axis } else { axis },
                map.linear * f.u_ref(),
            )
        };
        match s.clone() {
            Surface::Cylinder { frame, radius } => Surface::Cylinder {
                frame: turned(&frame, frame.axis(), slide, flipped),
                radius,
            },
            Surface::Sphere { frame, radius } => Surface::Sphere {
                frame: turned(&frame, axis, 0.0, false),
                radius,
            },
            Surface::Torus { frame, ring } => Surface::Torus {
                frame: turned(&frame, frame.axis(), 0.0, flipped),
                ring,
            },
            Surface::Cone(cone) => {
                Surface::Cone(cone.placed(turned(&cone.held_frame(), cone.axis(), 0.0, false)))
            }
            other => unreachable!("not a curved partner: {other:?}"),
        }
    }

    /// **A partner whose axis is not certified is never given the frame of
    /// one with the same ends that is** ([`NurbsBoxes::seated_at`]).
    /// Red against the frames kept by the ends alone.
    #[test]
    fn an_uncertified_axis_takes_no_certified_frame() {
        use super::super::residual::Turns;
        let wall = rational_wall(0.0);
        let boxes = NurbsBoxes::new(&wall);
        let (o, i) = (Interval::point(0.0), Interval::point(1.0));
        // Zero, by way of the root of an interval holding negatives.
        let doubt = Interval::from_bounds(-1.0, 1.0).sqrt() * o;
        let turns = |axis: [Interval; 3]| Turns {
            centre: [o; 3],
            axis: Some(axis),
        };
        let (sure, unsure) = ([o, o, i], [o + doubt, o + doubt, i + doubt]);
        let ends = |a: [Interval; 3]| a.map(|x| (x.lo(), x.hi()));
        assert_eq!(ends(sure), ends(unsure), "the two axes' ends");
        assert!(unsure.iter().all(|x| !x.is_certified()), "{unsure:?}");
        let w = UvWindow::new(0.2, 0.3, 0.2, 0.3).expect("a window");
        for (axis, certified) in [(sure, true), (unsure, false)] {
            let (seat, _) = boxes.seated_at(turns(axis), w);
            let all = seat.axes.iter().flatten().all(|x| x.is_certified());
            assert_eq!(all, certified, "the frame on {axis:?}: {:?}", seat.axes);
        }
    }

    /// The unit square in a tilted plane, its control net a square's four
    /// corners.
    fn flat_square() -> NurbsSurface<f64> {
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("clamped linear");
        let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(u, v)| Point3::new(0.4 + 0.8 * u, 0.3 + v, 0.2 + 0.6 * u))
            .to_vec();
        NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).expect("the square")
    }

    /// A cone about [`cylinder`]'s axis, its section `0.51` in radius at
    /// `z = 0` and opening upward.
    fn horn() -> Surface<f64> {
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.5, 0.0, -2.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(0.25),
        ))
    }

    /// A curved partner of each kind and a wall by it: the nearly
    /// osculating pair, and a rational wall against a cylinder, a torus
    /// and a cone; and a flat square against each.
    fn curved_pairs() -> [(&'static str, NurbsSurface<f64>, Surface<f64>); 8] {
        let (osculating, unit) = nearly_osculating();
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.1, 0.2, -0.3),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        [
            ("nearly osculating", osculating, unit),
            ("a cylinder", rational_wall(0.0), cylinder()),
            ("a torus", rational_wall(0.0), torus.clone()),
            (
                "a flat square and a sphere",
                flat_square(),
                nearly_osculating().1,
            ),
            ("a flat square and a cylinder", flat_square(), cylinder()),
            ("a flat square and a torus", flat_square(), torus),
            ("a cone", rational_wall(0.0), horn()),
            ("a flat square and a cone", flat_square(), horn()),
        ]
    }

    /// Two readings of one pair ([`curved_readings`]) decide alike and
    /// stand within rounding of each other, their coordinates up to
    /// `reach` in magnitude. A reading of `f` rounds at `f`'s own scale,
    /// and a window a tenth of the chart wide divides a cut net's
    /// rounding by its width.
    fn held_to_rounding(at: &CurvedReadings, image: &CurvedReadings, reach: f64, what: &str) {
        assert_eq!(
            at.1, image.1,
            "{what}: a verdict changes: {at:?} to {image:?}"
        );
        let scale = at.0[3].1.hi().max(1.0) * 10.0;
        for ((name, a), (_, b)) in at.0.iter().zip(&image.0) {
            let moved = (a.lo() - b.lo()).abs().max((a.hi() - b.hi()).abs());
            let unit = f64::EPSILON * (1.0 + reach) * scale;
            assert!(
                moved <= 32.0 * unit,
                "{what}: {name} moves from {a:?} to {b:?} ({} units)",
                moved / unit
            );
        }
    }

    /// What [`curved_readings`] reads: the readings by name, and the
    /// verdicts off them.
    type CurvedReadings = (Vec<(&'static str, Interval)>, [Option<bool>; 2]);

    /// Every reading of `φ` over the window `w` of the wall, the slopes'
    /// direction `e` the margin's, and the verdicts read off them: whether
    /// the margin is zero-free (`None` where it is no reading) and whether
    /// `φ` is.
    fn curved_readings(
        boxes: &NurbsBoxes<'_, f64>,
        form: &super::super::residual::ImplicitForm,
        w: UvWindow,
        e: (f64, f64),
    ) -> CurvedReadings {
        use super::super::boundary::Partner as _;
        let phi = ChartPhi(form);
        let (margin, clear) = match chart_transverse_margin(boxes, phi, w, (e.0, e.1, 1.0)) {
            Ok(ChartMargin::Read(Clearance::Clear(m))) => (m, Some(true)),
            Ok(ChartMargin::Read(Clearance::Straddles(m))) => (m, Some(false)),
            other => panic!("the window's margin is no reading: {other:?}"),
        };
        let closed = phi.closed(boxes, w);
        let mut out = vec![
            ("the margin", margin),
            ("φ", phi.over(boxes, Some(w))),
            ("φ in metres", phi.metres(boxes, Some(w))),
            ("sup‖∇f‖", Interval::point(closed.length)),
        ];
        for (along_u, [open, shut, pass]) in [
            (true, ["φ_u", "φ_u, closed", "φ_u, the boundary pass's"]),
            (false, ["φ_v", "φ_v, closed", "φ_v, the boundary pass's"]),
        ] {
            out.push((open, phi.partial(boxes, Some(w), along_u)));
            out.push((shut, closed.partial(along_u)));
            out.push((pass, (&form).partial(boxes, w, along_u)));
        }
        (out, [clear, phi.clear_of_zero(boxes, Some(w))])
    }

    /// **A rigid map that carries a wall and its curved partner moves
    /// every reading of `φ` by its rounding width alone, and decides each
    /// as it does unmoved** ([`ChartPhi::seat`]): the nearly osculating
    /// pair, and a rational wall against a cylinder, a torus and a cone, over
    /// narrow windows, one of them off the locus, under random maps and
    /// one fixed map. The nearly osculating pair's margin is zero-free
    /// over the first window at about a hundredth of what its two terms
    /// are, so a box that turning widens takes it from it.
    ///
    /// Red against the readings taken on the wall's world boxes: the
    /// fixed map alone turns that margin from zero-free to straddling.
    #[test]
    fn a_rigidly_mapped_pair_reads_a_curved_partner_as_seated() {
        use super::super::residual::ImplicitForm;
        use test_utils::fuzz;
        let mut rng = fuzz::start("enclose::rigid_map_curved_partner");
        let pairs = curved_pairs();
        let root = 0.5_f64.sqrt();
        let windows = [(0.55, 0.65, 0.55, 0.65), (0.2, 0.3, 0.35, 0.45)];
        let all = |wall: &NurbsSurface<f64>, partner: &Surface<f64>| {
            let form = ImplicitForm::of(partner).expect("a partner");
            let boxes = NurbsBoxes::new(wall);
            windows.map(|w| curved_readings(&boxes, &form, win(w), (root, root)))
        };
        let seated = pairs
            .each_ref()
            .map(|(_, wall, partner)| all(wall, partner));
        assert_eq!(
            [seated[0][0].1[0], seated[0][1].1[1]],
            [Some(true), Some(true)],
            "the osculating pair's margin along the locus, and its φ off it"
        );
        let mut maps = vec![(Vec3::new(1.0, 2.0, 3.0), Point3::new(3.0, -2.0, 1.0), 0.7)];
        for _ in 0..fuzz::scaled(2) {
            let mut coordinate = |r: f64| rng.range(-r, r);
            maps.push((
                Vec3::new(coordinate(1.0), coordinate(1.0), coordinate(1.0)),
                Point3::new(coordinate(10.0), coordinate(10.0), coordinate(10.0)),
                coordinate(core::f64::consts::PI),
            ));
        }
        for (axis, pivot, angle) in maps {
            let (map, reach) = rigid_map(axis, pivot, angle);
            for ((name, wall, partner), at) in pairs.iter().zip(&seated) {
                let image = all(
                    &wall.map_points(|p| map.transform_point(p)),
                    &carried(partner, &map),
                );
                for (at, image) in at.iter().zip(&image) {
                    let what = format!(
                        "{name} under the map about {axis:?} through {pivot:?} by {angle} — {}",
                        fuzz::replay()
                    );
                    held_to_rounding(at, image, reach, &what);
                }
            }
        }
    }

    /// **A wall lying along its partner's axis takes a world axis across
    /// it** ([`Seat::at`]): what its directions have across the axis is
    /// rounding, and no frame is drawn from it. Red against the first
    /// part that is not zero.
    #[test]
    fn a_wall_along_the_axis_draws_no_frame_from_rounding() {
        let point = |d: [f64; 3]| d.map(Interval::point);
        let turns = super::super::residual::Turns {
            centre: point([0.0; 3]),
            axis: Some(point([0.0, 0.0, 1.0])),
        };
        let at = |noise: f64| {
            let run = [[noise, -noise, 1.0], [-noise, 0.0, 0.5]];
            Seat::at([0.0; 3], turns, [noise, noise, 2.0], run)
                .axes
                .map(|a| a.map(|x| (x.lo(), x.hi())))
        };
        assert_eq!(at(0.0), at(1e-16));
        assert_ne!(at(0.0), at(1e-3), "a real part gives the frame");
        for (lo, hi) in at(1e-16).concat() {
            assert!(hi - lo < 1e-14, "[{lo}, {hi}]");
        }
    }

    /// **A window reads a slope as tightly anywhere on a wall that turns
    /// about its partner** ([`Seat`]): a band of a cone tangent to a
    /// sphere along a quarter of a circle of latitude, a hundredth of it
    /// read at five places from end to end.
    ///
    /// Red against one frame for the whole wall, wherever along it that
    /// frame is taken.
    #[test]
    fn a_window_reads_as_tightly_along_a_wall_that_turns() {
        let k2 = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
            .expect("clamped quadratic");
        let k1 = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("clamped linear");
        let (sin, cos) = 0.5_f64.sin_cos();
        let (r, far) = (cos, cos - 0.3 * sin);
        let control = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .into_iter()
            .flat_map(|(x, y)| {
                [
                    Point3::new(r * x, r * y, sin),
                    Point3::new(far * x, far * y, sin + 0.3 * cos),
                ]
            })
            .collect();
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let wall =
            NurbsSurface::new(k2, k1, control, vec![1.0, 1.0, h, h, 1.0, 1.0]).expect("the band");
        let ball = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let form = super::super::residual::ImplicitForm::of(&ball).expect("a sphere's form");
        let boxes = NurbsBoxes::new(&wall);
        let width = |u: f64| {
            let w = win((u - 0.005, u + 0.005, 0.0, 0.01));
            let chart = ChartPhi(&form);
            let seated = chart.seat(&boxes, Some(w));
            let n = ChartPhi::gradient(&seated.form, &seated.boxes, Some(w));
            let (none, one) = (Interval::point(0.0), Interval::point(1.0));
            let along = seated.boxes.transverse_readings(w, n, none, one).along;
            assert!(along.is_certified(), "at {u} the slope reads");
            along.hi() - along.lo()
        };
        let widths = [0.005, 0.26, 0.5, 0.74, 0.995].map(width);
        let (least, most) = widths
            .into_iter()
            .fold((f64::INFINITY, 0.0_f64), |(l, m), w| (l.min(w), m.max(w)));
        assert!(
            most <= 1.5 * least,
            "the slope's widths along the wall: {widths:?}"
        );
    }

    /// **How a curved partner's frame is stored moves no reading of `φ`
    /// past its rounding width, nor a verdict** ([`Seat`]): a sphere's
    /// frame turned about its centre, a cylinder's, a torus's or a cone's
    /// spun about its axis, the first two's stored the other way round, and a
    /// cylinder's origin slid along it, each one surface stored
    /// otherwise, against the pairs of
    /// [`a_rigidly_mapped_pair_reads_a_curved_partner_as_seated`].
    ///
    /// Red against a seat on the partner's stored axes: the nearly
    /// osculating pair's margin then straddles once the sphere's frame
    /// alone is turned.
    #[test]
    fn a_curved_partners_stored_frame_moves_no_reading() {
        use super::super::residual::ImplicitForm;
        use test_utils::fuzz;
        let mut rng = fuzz::start("enclose::stored_frame_curved_partner");
        let root = 0.5_f64.sqrt();
        let windows = [(0.55, 0.65, 0.55, 0.65), (0.2, 0.3, 0.35, 0.45)];
        let mut spins = vec![(Vec3::new(1.0, 2.0, 3.0), 0.7, 0.0)];
        for _ in 0..fuzz::scaled(8) {
            let mut c = |r: f64| rng.range(-r, r);
            let axis = Vec3::new(c(1.0), c(1.0), c(1.0));
            spins.push((axis, c(core::f64::consts::PI), c(2.0)));
        }
        for (name, wall, partner) in curved_pairs() {
            let boxes = NurbsBoxes::new(&wall);
            let read = |partner: &Surface<f64>| {
                let form = ImplicitForm::of(partner).expect("a partner");
                windows.map(|w| curved_readings(&boxes, &form, win(w), (root, root)))
            };
            let at = read(&partner);
            for (k, &(axis, angle, slide)) in spins.iter().enumerate() {
                let stored = restored(&partner, (axis, angle), slide, k % 2 == 1);
                for (at, image) in at.iter().zip(&read(&stored)) {
                    let what = format!("{name} stored as {stored:?} — {}", fuzz::replay());
                    held_to_rounding(at, image, 4.0, &what);
                }
            }
        }
    }

    /// **`φ` and its slope along a direction, read about a window's
    /// middle, hold their values at every point of the window**
    /// ([`AboutMiddle::taylor`], [`AboutMiddle::mean_value_along`]): the
    /// varied and wide-weight nets against a sphere, a cylinder, a torus
    /// and a cone, over random windows, in random directions. At each window's
    /// corners and at random points of it the readings meet the point's
    /// own enclosures, which hold the same values. Red against the Taylor form without its
    /// Hessian term or with the mixed term halved, and against a slope
    /// whose Hessian is read along one axis alone.
    #[test]
    fn the_readings_about_a_windows_middle_hold_every_point() {
        use super::super::node::read;
        use test_utils::fuzz;
        let mut rng = fuzz::start("enclose::about_middle_holds_every_point");
        let mut nets = varied_nets();
        nets.extend(wide_weight_nets());
        nets.push(("nearly osculating", nearly_osculating().0));
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.1, 0.2, -0.3),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let mut held = 0u32;
        for (name, net) in &nets {
            let boxes = NurbsBoxes::new(net);
            for partner in [
                sphere(),
                cylinder(),
                torus.clone(),
                horn(),
                nearly_osculating().1,
            ] {
                let form = super::super::residual::ImplicitForm::of(&partner).expect("a form");
                for _ in 0..fuzz::scaled(2) {
                    let side = |rng: &mut fuzz::Rng| {
                        let width = 10f64.powf(rng.range(-3.0, -0.3));
                        let lo = rng.range(0.0, 1.0 - width);
                        (lo, lo + width)
                    };
                    let (u, v) = (side(&mut rng), side(&mut rng));
                    let Some(about) =
                        ChartPhi(&form).about_middle(&boxes, win((u.0, u.1, v.0, v.1)))
                    else {
                        continue;
                    };
                    let turn = rng.range(0.0, std::f64::consts::TAU);
                    let e = [turn.cos(), turn.sin()].map(Interval::point);
                    let (phi, slope) = (about.taylor(), about.mean_value_along(e));
                    if !(phi.is_certified() && slope.is_certified()) {
                        continue;
                    }
                    // The corners, where the Taylor form's terms are at
                    // their most, and two points inside.
                    let mut points = vec![(u.0, v.0), (u.0, v.1), (u.1, v.0), (u.1, v.1)];
                    for _ in 0..2 {
                        points.push((rng.range(u.0, u.1), rng.range(v.0, v.1)));
                    }
                    for (a, b) in points {
                        let at = [a, b].map(Interval::point);
                        let here = read(&boxes, &form, (at[0], at[1]), JetOrder::First);
                        let along = here.gradient[0] * e[0] + here.gradient[1] * e[1];
                        for (what, over, point) in
                            [("φ", phi, here.value), ("the slope", slope, along)]
                        {
                            assert!(
                                over.lo() <= point.hi() && point.lo() <= over.hi(),
                                "{name}, {:?}, window {u:?} × {v:?}: {what} at {at:?} is \
                                 {point:?}, outside {over:?}; {}",
                                partner.kind(),
                                fuzz::replay()
                            );
                        }
                        held += 1;
                    }
                }
            }
        }
        assert!(held > 0, "no window was read about its middle");
    }

    /// **The derivative box shrinks with its window below a span cell.**
    /// The dome `x = s, z = t, y = −4d·s(1−s)·t(1−t)` is one quadratic
    /// Bézier patch, so every window touches the same single cell, whose
    /// net puts `S_u.y` in `[−2d, 2d]`. Over a window cut to
    /// `[0.41, 0.43] × [0.62, 0.635]`, `S_u.y = −4d(1−2s)·t(1−t)` stays in
    /// about `[−0.17d, −0.13d]`, and `S_v.y = −4d·s(1−s)(1−2t)` in about
    /// `[0.23d, 0.25d]`: the box must hold every sampled value and keep
    /// both zero-free, which a box read off the whole cell cannot.
    #[test]
    fn the_derivative_box_shrinks_with_its_window_below_a_span_cell() {
        let d = 1.5;
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
            .expect("clamped quadratic");
        let mut control = Vec::with_capacity(9);
        for i in 0..3u8 {
            for j in 0..3u8 {
                let y = if i == 1 && j == 1 { -d } else { 0.0 };
                control.push(Point3::new(f64::from(i) / 2.0, y, f64::from(j) / 2.0));
            }
        }
        let dome = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).expect("the dome");
        let boxes = NurbsBoxes::new(&dome);
        let (u0, u1, v0, v1) = INSIDE_ONE_CELL;
        let du = boxes.deriv_box(win((u0, u1, v0, v1)), true);
        let dv = boxes.deriv_box(win((u0, u1, v0, v1)), false);
        assert!(
            du.y.hi() < 0.0 && dv.y.lo() > 0.0,
            "S_u.y in [{}, {}] and S_v.y in [{}, {}] must be zero-free over the window",
            du.y.lo(),
            du.y.hi(),
            dv.y.lo(),
            dv.y.hi()
        );
        let n = 8;
        for i in 0..=n {
            for j in 0..=n {
                let u = u0 + (u1 - u0) * f64::from(i) / f64::from(n);
                let v = v0 + (v1 - v0) * f64::from(j) / f64::from(n);
                let jet = dome.ders(u, v);
                for (which, b, x) in [("S_u.y", du.y, jet.du.y), ("S_v.y", dv.y, jet.dv.y)] {
                    assert!(
                        b.contains(x),
                        "{which}({u}, {v}) = {x} outside [{}, {}]",
                        b.lo(),
                        b.hi()
                    );
                }
            }
        }
    }

    /// **A tilted cylinder's form over a small box is about its range.**
    /// The radial vector's two terms share the point, so the direct form
    /// over a box off the axes' directions reads about twice the form's
    /// range; met with the mean-value form, the reading is the range to
    /// within the box's curvature term.
    #[test]
    fn a_tilted_cylinders_form_over_a_box_is_about_its_range() {
        let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                axis,
                Vec3::new(2.0, -1.0, 0.0).normalize(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let f = |p: Point3<f64>| {
            let q = Vec3::new(p.x, p.y, p.z);
            let w = q - axis * q.dot(axis);
            (w.dot(w) - 1.0) / 2.0
        };
        let c = Point3::new(0.7, -0.4, 0.2);
        let h = 1.0e-2;
        let b = Box3::between(
            Point3::new(c.x - h, c.y - h, c.z - h),
            Point3::new(c.x + h, c.y + h, c.z + h),
        );
        let read = implicit_enclosure(&cylinder, b);
        let n = 8;
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..=n {
            for j in 0..=n {
                for k in 0..=n {
                    let at = |t: i32, m: f64| m - h + 2.0 * h * f64::from(t) / f64::from(n);
                    let v = f(Point3::new(at(i, c.x), at(j, c.y), at(k, c.z)));
                    assert!(
                        read.lo() - 1e-12 <= v && v <= read.hi() + 1e-12,
                        "{v} outside {read:?}"
                    );
                    (lo, hi) = (lo.min(v), hi.max(v));
                }
            }
        }
        let ratio = (read.hi() - read.lo()) / (hi - lo);
        assert!(ratio <= 1.1, "the form reads {ratio}× its sampled range");
    }

    /// **A box with an unbounded side keeps the direct form.** The unit
    /// cylinder about the `z` axis over `[0.5, ∞) × [0, 1] × [0, 1]`: the
    /// box has no finite centre, so the mean-value form refuses, and the
    /// direct form `[−0.375, ∞]` stands alone. Red against the two met
    /// with a meet that refuses on either side refusing.
    #[test]
    fn a_cylinders_form_over_an_unbounded_box_keeps_the_direct_form() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let b = Box3 {
            x: Interval::from_bounds(0.5, f64::INFINITY),
            y: Interval::from_bounds(0.0, 1.0),
            z: Interval::from_bounds(0.0, 1.0),
        };
        let read = implicit_enclosure(&cylinder, b);
        assert!(
            read.is_certified() && read.lo() <= -0.375 && read.hi() == f64::INFINITY,
            "the cylinder over an unbounded box reads {read:?}"
        );
    }

    /// **The point box over a small window beside a dome's apex is about
    /// the surface's own range there.** The dome `y = −4·s(1−s)·t(1−t)`
    /// at `h = 1/256`: the first-order box reads the whole cell's slope,
    /// about `h` in `y`, where the true range at the apex is about
    /// `h²/4`; the restricted net's hull is within a small factor of it.
    /// At a generic point the box holds the sampled surface too.
    #[test]
    fn the_point_box_beside_a_domes_apex_is_its_ranges_width() {
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
            .expect("clamped quadratic");
        let control = (0..9u8)
            .map(|n| {
                let y = if n == 4 { -1.0 } else { 0.0 };
                Point3::new(f64::from(n / 3) / 2.0, y, f64::from(n % 3) / 2.0)
            })
            .collect();
        let dome = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).expect("the dome");
        let boxes = NurbsBoxes::new(&dome);
        let h = 1.0 / 256.0;
        for (at, ceiling) in [((0.5, 0.5), 4.0), ((0.3, 0.6), 1.5)] {
            let w = win((
                at.0 - h / 2.0,
                at.0 + h / 2.0,
                at.1 - h / 2.0,
                at.1 + h / 2.0,
            ));
            let b = boxes.rect_box(w);
            // `eval` rounds; the box encloses the exact surface.
            let slack = b.pad(1e-15);
            let n = 16;
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for i in 0..=n {
                for j in 0..=n {
                    let u = at.0 - h / 2.0 + h * f64::from(i) / f64::from(n);
                    let v = at.1 - h / 2.0 + h * f64::from(j) / f64::from(n);
                    let p = dome.eval(u, v);
                    assert!(
                        slack.x.contains(p.x) && slack.y.contains(p.y) && slack.z.contains(p.z),
                        "S({u}, {v}) = {p:?} outside {b:?}"
                    );
                    (lo, hi) = (lo.min(p.y), hi.max(p.y));
                }
            }
            let ratio = b.y.width() / (hi - lo);
            assert!(
                ratio <= ceiling,
                "at {at:?} the box's y side is {ratio}× the sampled range {}",
                hi - lo
            );
        }
    }

    /// **The met box holds the wall over its window and lies inside the
    /// first-order box.** Random nets (degree 1 to 3 per axis, 1 to 3
    /// spans, a crease on every fourth, weights 0.5 to 2, every third far
    /// from the origin) and random windows: interior, touching the
    /// domain's edge, an iso line, and across a knot. At a grid of points
    /// in each window the lifted surface's point enclosure meets the met
    /// box on every axis (the box holds the exact point, the enclosure
    /// does too), and the met box is certified and inside the first-order
    /// box wherever that is certified. Red against a net hull that misses
    /// part of its window (restricted to the wrong rectangle, or not
    /// rounded outward), and against a meet that refuses an axis the
    /// first-order box certifies.
    #[test]
    fn the_met_box_holds_the_wall_inside_its_first_order_box() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("enclose::met_box_holds_the_wall");
        let knots = |rng: &mut fuzz::Rng, p: usize, spans: usize, crease: bool| {
            let mut k = vec![0.0; p + 1];
            let mut inner: Vec<f64> = (1..spans).map(|_| rng.range(0.05, 0.95)).collect();
            inner.sort_by(f64::total_cmp);
            if crease && let Some(&c) = inner.first() {
                inner.extend(vec![c; p - 1]);
                inner.sort_by(f64::total_cmp);
            }
            k.extend(inner);
            k.extend(vec![1.0; p + 1]);
            geom_core::spline::KnotVector::clamped(k, p).expect("clamped")
        };
        for case in 0..fuzz::scaled(16) {
            let (pu, pv) = (1 + rng.below(3), 1 + rng.below(3));
            let (su, sv) = (1 + rng.below(3), 1 + rng.below(3));
            let crease = case % 4 == 1;
            let (ku, kv) = (
                knots(&mut rng, pu, su, crease),
                knots(&mut rng, pv, sv, false),
            );
            let (nu, nv) = (ku.knots().len() - pu - 1, kv.knots().len() - pv - 1);
            let far = if case % 3 == 0 { 100.0 } else { 0.0 };
            let (control, weights): (Vec<_>, Vec<_>) = (0..nu * nv)
                .map(|_| {
                    (
                        Point3::new(
                            far + rng.range(-1.0, 1.0),
                            far + rng.range(-1.0, 1.0),
                            far + rng.range(-1.0, 1.0),
                        ),
                        rng.range(0.5, 2.0),
                    )
                })
                .unzip();
            let net = NurbsSurface::new(ku, kv, control, weights).expect("a valid net");
            let lifted = net.fixture_at(Interval::from_certified);
            let boxes = NurbsBoxes::new(&net);
            for shape in 0..8 {
                let side = |rng: &mut fuzz::Rng| {
                    let width = 10f64.powf(rng.range(-6.0, 0.0));
                    let lo = rng.range(0.0, 1.0 - width);
                    (lo, lo + width)
                };
                let ((mut u0, mut u1), (v0, mut v1)) = (side(&mut rng), side(&mut rng));
                match shape % 4 {
                    1 => (u0, u1) = (0.0, u1 - u0),
                    2 => v1 = v0,
                    3 => (u0, u1) = (0.04, 0.96),
                    _ => {}
                }
                let read = boxes.rect_read(win((u0, u1, v0, v1)));
                let (first, met) = (read.first(), read.met());
                let n = 4;
                for i in 0..=n {
                    for j in 0..=n {
                        let u = u0 + (u1 - u0) * f64::from(i) / f64::from(n);
                        let v = v0 + (v1 - v0) * f64::from(j) / f64::from(n);
                        let at = lifted.point_eval(u.min(u1), v.min(v1));
                        for (axis, m, e) in
                            [("x", met.x, at.x), ("y", met.y, at.y), ("z", met.z, at.z)]
                        {
                            assert!(
                                !e.is_certified() || (m.lo() <= e.hi() && e.lo() <= m.hi()),
                                "case {case}, window {shape}: S({u}, {v}) {axis} = {e:?} outside \
                                 {m:?}; {}",
                                fuzz::replay()
                            );
                        }
                    }
                }
                for (axis, f, m) in [
                    ("x", first.x, met.x),
                    ("y", first.y, met.y),
                    ("z", first.z, met.z),
                ] {
                    assert!(
                        !f.is_certified()
                            || (m.is_certified() && f.lo() <= m.lo() && m.hi() <= f.hi()),
                        "case {case}, window {shape}, axis {axis}: met {m:?} not inside first {f:?}; {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }

    /// **`rect_box_unless` reads the first-order box where it decides, and
    /// the met box where it does not.** On the dome beside its apex the
    /// first-order box's `y` side is wider than the met box's: a reader
    /// that takes any box gets the first-order one, a reader that takes
    /// none gets the met one, which is `rect_box`.
    #[test]
    fn rect_box_unless_reads_the_net_only_where_the_first_box_does_not_decide() {
        let k = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
            .expect("clamped quadratic");
        let control = (0..9u8)
            .map(|n| {
                let y = if n == 4 { -1.0 } else { 0.0 };
                Point3::new(f64::from(n / 3) / 2.0, y, f64::from(n % 3) / 2.0)
            })
            .collect();
        let dome = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).expect("the dome");
        let boxes = NurbsBoxes::new(&dome);
        let w = win((0.49, 0.51, 0.49, 0.51));
        let read = boxes.rect_read(w);
        assert!(read.met().y.width() < read.first().y.width());
        let same = |a: Box3, b: Box3| {
            [(a.x, b.x), (a.y, b.y), (a.z, b.z)]
                .iter()
                .all(|(p, q)| p.lo() == q.lo() && p.hi() == q.hi())
        };
        assert!(same(boxes.rect_box_unless(w, |_| true), read.first()));
        assert!(same(boxes.rect_box_unless(w, |_| false), read.met()));
        assert!(same(boxes.rect_box(w), read.met()));
    }

    /// **`meet_sound` meets where both sides are certified and keeps the
    /// certified side where one is not.** Per axis: two certified sides
    /// meet; a refused side gives the other; two refused sides stay
    /// refused.
    #[test]
    fn meet_sound_keeps_the_certified_side() {
        let (a, b) = (
            Interval::from_bounds(0.0, 2.0),
            Interval::from_bounds(1.0, 3.0),
        );
        let refused = Interval::refused();
        let got = Box3 {
            x: a,
            y: refused,
            z: refused,
        }
        .meet_sound(Box3 {
            x: b,
            y: b,
            z: refused,
        });
        assert_eq!((got.x.lo(), got.x.hi()), (1.0, 2.0), "both certified meet");
        assert_eq!(
            (got.y.lo(), got.y.hi()),
            (1.0, 3.0),
            "the certified side is kept"
        );
        assert!(!got.z.is_certified(), "two refused sides stay refused");
        let kept = Box3 { x: a, y: a, z: a }.meet_sound(Box3 {
            x: refused,
            y: refused,
            z: refused,
        });
        assert_eq!(
            (kept.x.lo(), kept.x.hi()),
            (0.0, 2.0),
            "a refused other is ignored"
        );
    }

    /// **The derivative box over a window is never wider than the whole
    /// cells' box.** Random nets (degree 1 to 3 per axis, 1 to 3 spans,
    /// weights 0.5 to 2, every other one constant along `v`) and random
    /// windows from a few ulps to the whole domain, some placed far from
    /// the origin: on every axis the box `deriv_box` reads must lie
    /// inside the one `cell_deriv_box` reads over the same rectangle. The
    /// cut alone is not: its recurrence rounds, and a window a few ulps
    /// wide divides that rounding by its width.
    #[test]
    fn the_derivative_box_is_never_wider_than_the_whole_cells() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("enclose::deriv_box_within_cell_deriv_box");
        let clamped = |rng: &mut fuzz::Rng, p: usize, spans: usize| {
            let mut k = vec![0.0; p + 1];
            let mut inner: Vec<f64> = (1..spans).map(|_| rng.range(0.05, 0.95)).collect();
            inner.sort_by(f64::total_cmp);
            k.extend(inner);
            k.extend(vec![1.0; p + 1]);
            geom_core::spline::KnotVector::clamped(k, p).expect("clamped")
        };
        for case in 0..fuzz::scaled(40) {
            let (pu, pv) = (1 + rng.below(3), 1 + rng.below(3));
            let (su, sv) = (1 + rng.below(3), 1 + rng.below(3));
            let (ku, kv) = (clamped(&mut rng, pu, su), clamped(&mut rng, pv, sv));
            let (nu, nv) = (ku.knots().len() - pu - 1, kv.knots().len() - pv - 1);
            let far = if case % 3 == 0 { 100.0 } else { 0.0 };
            let flat_v = case % 2 == 0;
            let mut control = Vec::with_capacity(nu * nv);
            let mut weights = Vec::with_capacity(nu * nv);
            for _ in 0..nu {
                let row = Point3::new(
                    far + rng.range(-1.0, 1.0),
                    far + rng.range(-1.0, 1.0),
                    far + rng.range(-1.0, 1.0),
                );
                let w = rng.range(0.5, 2.0);
                for _ in 0..nv {
                    let p = if flat_v {
                        row
                    } else {
                        Point3::new(
                            far + rng.range(-1.0, 1.0),
                            far + rng.range(-1.0, 1.0),
                            far + rng.range(-1.0, 1.0),
                        )
                    };
                    control.push(p);
                    weights.push(if flat_v { w } else { rng.range(0.5, 2.0) });
                }
            }
            let net = NurbsSurface::new(ku, kv, control, weights).expect("a valid net");
            let boxes = NurbsBoxes::new(&net);
            for _ in 0..8 {
                let side = |rng: &mut fuzz::Rng| {
                    let width = 10f64.powf(rng.range(-15.0, 0.0));
                    let lo = rng.range(0.0, 1.0 - width);
                    (lo, lo + width)
                };
                let ((u0, u1), (v0, v1)) = (side(&mut rng), side(&mut rng));
                for along_u in [true, false] {
                    let cut = boxes.deriv_box(win((u0, u1, v0, v1)), along_u);
                    let whole = boxes.cell_deriv_box(win((u0, u1, v0, v1)), along_u);
                    for (axis, c, w) in [
                        ("x", cut.x, whole.x),
                        ("y", cut.y, whole.y),
                        ("z", cut.z, whole.z),
                    ] {
                        assert!(
                            c.is_certified()
                                && w.is_certified()
                                && w.lo() <= c.lo()
                                && c.hi() <= w.hi(),
                            "case {case} (degrees {pu}×{pv}, flat along v: {flat_v}, at {far} m), \
                             along_u = {along_u}, axis {axis}: [{}, {}] not inside the whole \
                             cells' [{}, {}] over [{u0}, {u1}]×[{v0}, {v1}]; {}",
                            c.lo(),
                            c.hi(),
                            w.lo(),
                            w.hi(),
                            fuzz::replay()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn implicit_enclosure_contains_the_residual_at_every_sampled_point() {
        let b = Box3 {
            x: Interval::from_bounds(0.1, 0.9),
            y: Interval::from_bounds(-0.4, 0.3),
            z: Interval::from_bounds(-0.2, 0.7),
        };
        for s in [sphere(), cylinder()] {
            let e = implicit_enclosure(&s, b);
            assert!(e.is_certified());
            for i in 0..5 {
                for j in 0..5 {
                    for k in 0..5 {
                        let p = Point3::new(
                            b.x.lo() + (b.x.hi() - b.x.lo()) * (i as f64 / 4.0),
                            b.y.lo() + (b.y.hi() - b.y.lo()) * (j as f64 / 4.0),
                            b.z.lo() + (b.z.hi() - b.z.lo()) * (k as f64 / 4.0),
                        );
                        let f = implicit_residual(&s, p);
                        assert!(e.contains(f), "{f} not in [{}, {}]", e.lo(), e.hi());
                    }
                }
            }
        }
    }

    #[test]
    fn gradient_enclosure_contains_the_gradient() {
        let b = Box3::around(Point3::new(0.8, 0.2, 0.1), 0.05);
        for s in [sphere(), cylinder()] {
            let g = implicit_gradient_enclosure(&s, b);
            let at = implicit_gradient(&s, b.center());
            for (i, v) in at.to_array().iter().enumerate() {
                assert!(
                    g[i].contains(*v),
                    "{v} not in [{}, {}]",
                    g[i].lo(),
                    g[i].hi()
                );
            }
        }
    }

    #[test]
    fn a_definitely_transverse_box_has_a_zero_free_graph_margin() {
        // A point on the cylinder×sphere locus, well away from tangency.
        let b = Box3::around(Point3::new(1.1, 0.0, 0.5), 0.02);
        let e = Vec3::new(0.0, 1.0, 0.0);
        let m = graph_margin(&sphere(), &cylinder(), b, e);
        assert!(m.is_certified());
        assert!(
            m.lo() > 0.0 || m.hi() < 0.0,
            "expected a zero-free margin, got [{}, {}]",
            m.lo(),
            m.hi()
        );
    }

    /// The wall of radius `1/2` about `z` and the ball of radius `0.699`
    /// centred `0.2` from the axis, whose loop turns back a millimetre
    /// short of the far ruling; and the loop's point at height `z` on
    /// the side `y > 0`.
    fn sliver_pair() -> (Surface<f64>, Surface<f64>) {
        let at =
            |x: f64| geom::Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        (
            Surface::Cylinder {
                frame: at(0.0),
                radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
            },
            Surface::Sphere {
                frame: at(0.2),
                radius: geom::Radius::fixture(0.699, geom_core::Tol::witness()),
            },
        )
    }

    fn on_sliver(z: f64) -> Point3<f64> {
        let cos = (z * z + 0.29 - 0.699 * 0.699) / 0.2;
        Point3::new(0.5 * cos, 0.5 * (1.0 - cos * cos).sqrt(), z)
    }

    /// **One point proves a quadric box that two points leave no graph**
    /// (C2): a box hulling 35 mm of the sliver loop beside its tip, where
    /// the surfaces cross at about 0.1 rad. The two-point enclosure
    /// straddles zero, the one-point quantity is zero-free at every
    /// sampled point of the box, and limb 3's reading, which a quadric
    /// pair takes at one point, is zero-free and holds every sample.
    #[test]
    fn one_point_proves_a_quadric_box_two_points_leave_no_graph() {
        let (wall, ball) = sliver_pair();
        let (p, q) = (on_sliver(0.012), on_sliver(0.047));
        let b = Box3::between(p, q);
        let e = (q - p).normalize();
        let two = graph_margin(&wall, &ball, b, e);
        assert!(
            matches!(tube_margin(two), Some(Clearance::Straddles(_))),
            "two points straddle: {two:?}"
        );
        let one = graph_quantity(&wall, &ball, b, e);
        let margin = tube_margin(one)
            .and_then(Clearance::clear)
            .unwrap_or_else(|| panic!("one point is zero-free: {one:?}"));
        let mut least = f64::INFINITY;
        for i in 0..=6 {
            for j in 0..=6 {
                for k in 0..=6 {
                    let at = |s: Interval, n: i32| s.lo() + (s.hi() - s.lo()) * f64::from(n) / 6.0;
                    let x = Point3::new(at(b.x, i), at(b.y, j), at(b.z, k));
                    let value = implicit_gradient(&wall, x)
                        .cross(implicit_gradient(&ball, x))
                        .dot(e);
                    assert!(
                        one.lo() <= value && value <= one.hi(),
                        "{value:e} at {x:?} outside {one:?}"
                    );
                    least = least.min(value.abs());
                }
            }
        }
        // Tight as well as sound: within a quarter of the least sample.
        assert!(
            margin > 0.75 * least,
            "margin {margin:e}, least sample {least:e}"
        );
        // The other order reads the same margin: a reader of a
        // certificate's cover need not know the pair's order.
        assert_eq!(
            tube_margin(graph_quantity(&ball, &wall, b, e)).and_then(Clearance::clear),
            Some(margin)
        );
    }

    /// **The one-point enclosure holds the quantity on every quadratic
    /// pairing**: plane, sphere and either cylinder, each against each, at a
    /// grid of a box's points, its corners among them. Over a box wide
    /// against their radii the second-order term carries the width, and
    /// over one a fiftieth of that the first-order term does.
    #[test]
    fn the_one_point_reading_encloses_the_quantity_on_every_quadratic_pairing() {
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.1, 0.2, -0.1),
                Vec3::new(0.3, -0.5, 0.8).normalize(),
                Vec3::new(0.8, 0.0, -0.3).normalize(),
            ),
        };
        let tilted = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(-0.2, 0.1, 0.3),
                Vec3::new(0.4, 0.1, 0.9).normalize(),
                Vec3::new(0.9, 0.0, -0.4).normalize(),
            ),
            radius: geom::Radius::fixture(0.7, geom_core::Tol::witness()),
        };
        let kinds = [plane, sphere(), cylinder(), tilted, oval()];
        let gradient = |s: &Surface<f64>, x| match s {
            Surface::EllipticCylinder { .. } => oval_form(s, x).1,
            _ => implicit_gradient(s, x),
        };
        let corner = Point3::new(0.9, -0.3, 0.2);
        let e = Vec3::new(0.2, 0.9, -0.4).normalize();
        for size in [1.0, 0.02] {
            let b = Box3::between(corner, corner + Vec3::new(0.4, 0.4, 0.3) * size);
            for s1 in &kinds {
                for s2 in &kinds {
                    let one = OnePoint::of(s1, s2, b)
                        .expect("two quadratic forms")
                        .margin(e);
                    assert!(one.is_certified(), "{:?} × {:?}", s1.kind(), s2.kind());
                    for n in 0..125 {
                        let at =
                            |s: Interval, n: i32| s.lo() + (s.hi() - s.lo()) * f64::from(n) / 4.0;
                        let x = Point3::new(at(b.x, n % 5), at(b.y, n / 5 % 5), at(b.z, n / 25));
                        let value = gradient(s1, x).cross(gradient(s2, x)).dot(e);
                        assert!(
                            one.lo() <= value && value <= one.hi(),
                            "{:?} × {:?}, size {size}: {value:e} at {x:?} outside {one:?}",
                            s1.kind(),
                            s2.kind()
                        );
                    }
                }
            }
        }
    }

    /// **A torus pair reads two points, and one would be wrong** (C2):
    /// the torus `R = 1`, `r = 0.4` and a sphere through two of its
    /// points `x`, `y`, with `e` square to their chord, so both lie on
    /// one slice of the box that hulls them: no graph. The one-point
    /// quantity `(∇g(p) × ∇f(p))·e` is zero-free over that whole box all
    /// the same, shown by reading it over the box's parts, so a
    /// one-point reading would call the box a graph. Limb 3's reading
    /// of a torus pair is the two-point one, bound for bound, and
    /// straddles. A cone pair's is the two-point one too.
    #[test]
    fn a_torus_pair_reads_two_points_where_one_would_call_two_solutions_a_graph() {
        let donut = Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(1.0, 0.4, geom_core::Tol::witness()),
        };
        let on = |u: f64, v: f64| {
            let rho = 1.0 + 0.4 * v.cos();
            Point3::new(rho * u.cos(), rho * u.sin(), 0.4 * v.sin())
        };
        let (x, y) = (on(0.6, 1.63), on(-0.06, 2.05));
        let chord = (x - y).normalize();
        let mid = x + (y - x) * 0.5;
        // The centre, moved onto the chord's bisecting plane.
        let near = Point3::new(0.3445, 0.2619, 0.1320);
        let centre = near - chord * (near - mid).dot(chord);
        let radius = (x - centre).norm();
        let ball = Surface::Sphere {
            frame: geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let across = Vec3::new(-0.211, -0.0744, 0.9747);
        let e = (across - chord * across.dot(chord)).normalize();
        for (what, p) in [("x", x), ("y", y)] {
            assert!(
                torus_g(&donut, p).abs() < 1e-14
                    && ((p - centre).norm() - radius).abs() < 1e-14
                    && (p - mid).dot(e).abs() < 1e-14,
                "{what} is a solution on the slice through the chord's midpoint"
            );
        }
        let b = Box3::between(x, y).pad(1e-9);
        // The one-point quantity over the box, as the hull of the
        // two-point enclosure over parts small against the crossing.
        let cuts = [4, 192, 12];
        let part = |s: Interval, n: usize, of: usize| {
            let at = |k: usize| s.lo() + (s.hi() - s.lo()) * (k as f64) / (of as f64);
            Interval::from_bounds(at(n), at(n + 1))
        };
        let mut one_point: Option<Interval> = None;
        for i in 0..cuts[0] {
            for j in 0..cuts[1] {
                for k in 0..cuts[2] {
                    let sub = Box3 {
                        x: part(b.x, i, cuts[0]),
                        y: part(b.y, j, cuts[1]),
                        z: part(b.z, k, cuts[2]),
                    };
                    let m = graph_margin(&donut, &ball, sub, e);
                    one_point = Some(one_point.map_or(m, |acc| Interval::hull(acc, m)));
                }
            }
        }
        let one_point = one_point.expect("parts");
        assert!(
            tube_margin(one_point).and_then(Clearance::clear).is_some(),
            "the one-point quantity is zero-free over the box: {one_point:?}"
        );
        let read = graph_quantity(&donut, &ball, b, e);
        let two = graph_margin(&donut, &ball, b, e);
        assert_eq!(
            (read.lo(), read.hi()),
            (two.lo(), two.hi()),
            "a torus pair reads two points"
        );
        assert!(
            matches!(tube_margin(read), Some(Clearance::Straddles(_))),
            "and is no graph: {read:?}"
        );
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.6),
        ));
        let beside = Box3::around(Point3::new(0.6, 0.1, 0.9), 0.02);
        let (read, two) = (
            graph_quantity(&cone, &sphere(), beside, e),
            graph_margin(&cone, &sphere(), beside, e),
        );
        assert!(two.is_certified(), "the cone box reads");
        assert_eq!(
            (read.lo(), read.hi()),
            (two.lo(), two.hi()),
            "a cone pair reads two points"
        );
    }

    /// A plane, a sphere or a cylinder drawn from `rng` about `far`, its
    /// axis within `1e-6` of `near` where one is given.
    fn drawn_quadric(
        rng: &mut test_utils::fuzz::Rng,
        far: Point3<f64>,
        near: Option<Vec3<f64>>,
    ) -> Surface<f64> {
        let mut jitter = |scale: f64| {
            Vec3::new(
                rng.range(-scale, scale),
                rng.range(-scale, scale),
                rng.range(-scale, scale),
            )
        };
        let origin = far + jitter(1.0);
        let axis = match near {
            Some(axis) => (axis + jitter(1e-6)).normalize(),
            None => (jitter(1.0) + Vec3::new(0.0, 0.0, 1e-3)).normalize(),
        };
        let frame = geom::Frame::new(origin, axis, axis.orthonormal_basis().0);
        let radius = rng.log_uniform(0.05, 2.0);
        match rng.below(3) {
            0 => Surface::Plane { frame },
            1 => Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            },
            _ => Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            },
        }
    }

    /// **The one-point reading holds the quantity at every point**,
    /// counterexample search: plane, sphere and cylinder pairs about
    /// origins from zero to a thousand kilometres out, a third of them with
    /// near-parallel axes and a seventh sharing a frame (coaxial,
    /// concentric, a plane through a centre), over boxes from a micron
    /// to ten metres. At each of 27 points of a box, corners among them,
    /// the quantity is enclosed rigorously by the two-point reading over
    /// the point's own box, and limb 3's reading over the whole box must
    /// meet it.
    #[test]
    fn the_one_point_reading_meets_the_quantity_at_every_point_of_random_quadric_boxes() {
        let mut rng = test_utils::fuzz::start("one-point graph quantity");
        let replay = test_utils::fuzz::replay();
        for case in 0..test_utils::fuzz::scaled(700) {
            let far = match case % 6 {
                0 => Point3::origin(),
                1 => Point3::new(1e3, -7e2, 3e2),
                2 => Point3::new(4.9e4, 1.0, -3e4),
                3 => Point3::new(1e6, -1e6, 5e5),
                _ => Point3::new(0.3, 0.2, 0.1),
            };
            let s1 = drawn_quadric(&mut rng, far, None);
            let (Surface::Plane { frame }
            | Surface::Sphere { frame, .. }
            | Surface::Cylinder { frame, .. }) = s1
            else {
                unreachable!("a drawn quadric")
            };
            let mut s2 = drawn_quadric(&mut rng, far, (case % 3 == 0).then_some(frame.axis()));
            if case % 7 == 0 {
                s2 = match s2 {
                    Surface::Sphere { radius, .. } => Surface::Sphere { frame, radius },
                    Surface::Cylinder { radius, .. } => Surface::Cylinder { frame, radius },
                    _ => Surface::Plane { frame },
                };
            }
            let size = [1e-6, 1e-3, 0.1, 1.0, 10.0][case % 5];
            let corner = far + Vec3::new(rng.unit(), rng.unit(), rng.unit()) * 1.5;
            let b = Box3::between(
                corner,
                corner + Vec3::new(rng.unit(), rng.unit(), rng.unit()) * size,
            );
            let e = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(0.1, 1.0),
            )
            .normalize();
            let read = graph_quantity(&s1, &s2, b, e);
            assert!(
                read.is_certified(),
                "case {case}: {:?} × {:?} refused ({replay})",
                s1.kind(),
                s2.kind()
            );
            for n in 0..27 {
                let at = |s: Interval, k: i32| match k {
                    0 => s.lo(),
                    1 => 0.5 * (s.lo() + s.hi()),
                    _ => s.hi(),
                };
                let x = Point3::new(at(b.x, n % 3), at(b.y, n / 3 % 3), at(b.z, n / 9));
                let exact = graph_margin(&s1, &s2, Box3::between(x, x), e);
                assert!(
                    exact.is_certified() && exact.lo() <= read.hi() && read.lo() <= exact.hi(),
                    "case {case}: {:?} × {:?}, size {size}: the quantity {exact:?} at {x:?} \
                     misses {read:?} ({replay})",
                    s1.kind(),
                    s2.kind()
                );
            }
        }
    }

    /// **No box holding two solutions on one slice reads as a graph**,
    /// counterexample search on the theorem itself: a wall of radius
    /// `1/2` against balls of drawn centre and radius, two points of
    /// their section drawn at random, `e` drawn square to their chord,
    /// and the box that hulls them, padded by up to a centimetre. Both
    /// points lie on one slice of it, so limb 3's reading must not be
    /// zero-free.
    #[test]
    fn no_box_holding_two_solutions_on_a_slice_reads_as_a_graph() {
        let mut rng = test_utils::fuzz::start("two solutions on a slice");
        let replay = test_utils::fuzz::replay();
        let upright = |at: Point3<f64>| geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x());
        let wall = Surface::Cylinder {
            frame: upright(Point3::origin()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        for _ in 0..test_utils::fuzz::scaled(300) {
            let (d, big) = (rng.range(0.05, 0.45), rng.range(0.3, 0.8));
            let ball = Surface::Sphere {
                frame: upright(Point3::new(d, 0.0, 0.0)),
                radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
            };
            let on_section = |rng: &mut test_utils::fuzz::Rng| {
                let t = rng.range(0.0, core::f64::consts::TAU);
                let z2 = big * big - 0.25 - d * d + d * t.cos();
                let side = if rng.below(2) == 0 { 1.0 } else { -1.0 };
                (z2 >= 0.0).then(|| Point3::new(0.5 * t.cos(), 0.5 * t.sin(), side * z2.sqrt()))
            };
            for _ in 0..20 {
                let (Some(x), Some(y)) = (on_section(&mut rng), on_section(&mut rng)) else {
                    continue;
                };
                if (x - y).norm() < 1e-6 {
                    continue;
                }
                let chord = (x - y).normalize();
                let across = Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                );
                let e = across - chord * across.dot(chord);
                if e.norm() < 0.1 {
                    continue;
                }
                let b = Box3::between(x, y).pad(1e-9 + rng.range(0.0, 0.01));
                let read = graph_quantity(&wall, &ball, b, e.normalize());
                assert!(
                    tube_margin(read).and_then(Clearance::clear).is_none(),
                    "d {d}, R {big}: {x:?} and {y:?} on one slice of a box read a graph, \
                     {read:?} ({replay})"
                );
            }
        }
    }

    /// A spindle sheet has no arm: off the roster, every box refuses,
    /// even one clear of its tips.
    #[test]
    fn unsupported_kinds_refuse_rather_than_guess() {
        let spindle = Surface::Spindle {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            sheet: geom::SpindleSheet::fixture(0.2, 0.5, geom_core::Tol::witness()),
        };
        let b = Box3::around(Point3::new(0.7, 0.0, 0.0), 0.05);
        assert!(!implicit_enclosure(&spindle, b).is_certified());
        assert!(!implicit_gradient_enclosure(&spindle, b)[0].is_certified());
        assert!(!graph_margin(&spindle, &sphere(), b, Vec3::new(1.0, 0.0, 0.0)).is_certified());
    }

    /// A torus `(centre, axis, R, r)`, its axis normalized in `f64` and so
    /// not exactly unit.
    pub(in crate::ssi) fn torus(c: [f64; 3], a: [f64; 3], big: f64, small: f64) -> Surface<f64> {
        let axis = Vec3::new(a[0], a[1], a[2]).normalize();
        let u_ref = axis.cross(Vec3::new(0.3, -0.7, 0.2)).normalize();
        Surface::Torus {
            frame: geom::Frame::new(Point3::new(c[0], c[1], c[2]), axis, u_ref),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        }
    }

    /// The torus point at `(u, v)`: `u` about the axis, `v` about the tube.
    pub(in crate::ssi) fn on_torus(s: &Surface<f64>, u: f64, v: f64) -> Point3<f64> {
        let Surface::Torus {
            frame: carrier_frame,
            ring: torus_ring,
        } = *s
        else {
            unreachable!("a torus fixture")
        };
        let major_radius = torus_ring.major_radius();
        let minor_radius = torus_ring.minor_radius();
        let (center, axis, u_ref) = (
            carrier_frame.origin(),
            carrier_frame.axis(),
            carrier_frame.u_ref(),
        );
        let e2 = axis.cross(u_ref);
        let radial = u_ref * u.cos() + e2 * u.sin();
        center + radial * (major_radius + minor_radius * v.cos()) + axis * (minor_radius * v.sin())
    }

    /// `g = F/(4rA)` at a point, in `f64`.
    fn torus_g(s: &Surface<f64>, p: Point3<f64>) -> f64 {
        let Surface::Torus {
            frame,
            ring: torus_ring,
            ..
        } = *s
        else {
            unreachable!("a torus fixture")
        };
        let big = torus_ring.major_radius();
        let small = torus_ring.minor_radius();
        let (center, axis) = (frame.origin(), frame.axis());
        let q = p - center;
        let h = q.dot(axis);
        let w = q - axis * h;
        let a = q.norm_squared() + big * big - small * small;
        (a * a - 4.0 * big * big * w.norm_squared()) / (4.0 * small * a)
    }

    /// **The torus enclosures hold every point they claim**, counterexample
    /// search over thin and fat ring tori on tilted axes and boxes from
    /// 1e-4 to a third of the tube (a ring torus's enclosures never
    /// refuse): at sampled points of each box the residual's
    /// point enclosure meets the box's (an unsound mean-value term or a
    /// gradient that is not `g`'s own misses it), a box holding a surface
    /// point keeps zero (exclusion there would lose a section), and the
    /// gradient is `g`'s derivative, by central differences.
    #[test]
    fn a_torus_enclosure_holds_every_point_of_its_box() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("torus enclosure");
        let (draws, mut ran) = (fuzz::scaled(200), 0usize);
        for _ in 0..draws {
            let small = rng.log_uniform(1e-3, 1.0);
            let big = small * rng.range(0.5, 30.0);
            // A torus holds a ring (`geom::RingTorus`): the draws that
            // were spindle or horn data are skipped, the stream unmoved.
            if big <= 1.05 * small {
                continue;
            }
            ran += 1;
            let c = [
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            ];
            let a = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.5];
            let t = torus(c, a, big, small);
            let on = on_torus(&t, rng.range(0.0, 6.3), rng.range(0.0, 6.3));
            let half = small * rng.log_uniform(1e-4, 0.3);
            let off = |rng: &mut fuzz::Rng| rng.range(-half, half);
            let centre = on + Vec3::new(off(&mut rng), off(&mut rng), off(&mut rng));
            let b = Box3::around(centre, half);
            let enc = implicit_enclosure(&t, b);
            let grad = implicit_gradient_enclosure(&t, b);
            let ctx = format!("{t:?} over {b:?}: {enc:?}; {}", fuzz::replay());
            let certified = enc.is_certified() && grad.iter().all(|g| g.is_certified());
            assert!(certified, "a ring torus never refuses: {ctx}");
            if !certified {
                continue;
            }
            if b.x.contains(on.x) && b.y.contains(on.y) && b.z.contains(on.z) {
                assert!(enc.contains(0.0), "a box on the surface keeps zero: {ctx}");
            }
            for _ in 0..8 {
                let p = Point3::new(
                    rng.range(b.x.lo(), b.x.hi()),
                    rng.range(b.y.lo(), b.y.hi()),
                    rng.range(b.z.lo(), b.z.hi()),
                );
                let at = implicit_enclosure(&t, Box3::between(p, p));
                assert!(
                    at.lo() <= enc.hi() && enc.lo() <= at.hi(),
                    "g at {p:?} is {at:?}, outside {ctx}"
                );
                let step = 1e-6 * small;
                let g_at = implicit_gradient_enclosure(&t, Box3::between(p, p));
                for (k, e) in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
                    .into_iter()
                    .enumerate()
                {
                    let fd = (torus_g(&t, p + e * step) - torus_g(&t, p - e * step)) / (2.0 * step);
                    let mid = 0.5 * (g_at[k].lo() + g_at[k].hi());
                    assert!(
                        (fd - mid).abs() <= 1e-4 * (1.0 + mid.abs()),
                        "∂g/∂x{k} at {p:?}: differences {fd}, enclosure {:?}: {ctx}",
                        g_at[k]
                    );
                    assert!(
                        grad[k].lo() <= g_at[k].hi() && g_at[k].lo() <= grad[k].hi(),
                        "∇g at {p:?} outside the box's: {ctx}"
                    );
                }
            }
        }
        // A skip that took every draw would pass vacuously.
        assert!(2 * ran >= draws, "only {ran} of {draws} draws were rings");
    }

    /// **The torus enclosures hold adversarial boxes**, counterexample
    /// search on ring tori from barely ring (`R/r` within 5 % of 1) to
    /// thin (`R/r` up to 60), boxes from 10⁻⁷ of the torus to twice it,
    /// placed at the centre, along the axis, at the inner equator and
    /// anywhere about: each corner's point enclosures meet the box's.
    #[test]
    fn a_torus_enclosure_holds_adversarial_boxes() {
        use test_utils::fuzz;
        let mut rng = fuzz::start("torus adversarial boxes");
        let (draws, mut ran) = (fuzz::scaled(500), 0usize);
        for it in 0..draws {
            let small = rng.log_uniform(1e-3, 3.0);
            let big = small
                * match it % 3 {
                    0 => rng.range(1.0005, 1.05),
                    1 => rng.range(20.0, 60.0),
                    _ => rng.range(1.001, 30.0),
                };
            let c = [
                rng.range(-2.0, 2.0),
                rng.range(-2.0, 2.0),
                rng.range(-2.0, 2.0),
            ];
            let a = [
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            ];
            // Only a ring the run's band reads is a torus (`geom::RingTorus`).
            let run = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
            if geom::RingTorus::new(big, small, run).is_err() {
                continue;
            }
            ran += 1;
            let t = torus(c, a, big, small);
            let Surface::Torus { frame, .. } = t else {
                unreachable!("a torus")
            };
            let (center, axis) = (frame.origin(), frame.axis());
            let e = axis.cross(Vec3::new(0.3, -0.7, 0.2)).normalize();
            let jitter = |rng: &mut fuzz::Rng, s: f64| {
                Vec3::new(rng.range(-s, s), rng.range(-s, s), rng.range(-s, s))
            };
            let ctr = match it % 4 {
                0 => center + jitter(&mut rng, 0.01 * small),
                1 => center + axis * rng.range(-2.0 * small, 2.0 * small),
                2 => center + e * (big - small) + jitter(&mut rng, 0.1 * small),
                _ => center + jitter(&mut rng, 1.3 * (big + small)),
            };
            let b = Box3::around(ctr, (big + small) * rng.log_uniform(1e-7, 2.0));
            let (enc, grad) = (
                implicit_enclosure(&t, b),
                implicit_gradient_enclosure(&t, b),
            );
            let ctx = format!("{t:?} over {b:?}; {}", fuzz::replay());
            assert!(enc.is_certified(), "a ring torus never refuses: {ctx}");
            for k in 0..8 {
                let p = Point3::new(
                    if k & 1 == 0 { b.x.lo() } else { b.x.hi() },
                    if k & 2 == 0 { b.y.lo() } else { b.y.hi() },
                    if k & 4 == 0 { b.z.lo() } else { b.z.hi() },
                );
                let at = implicit_enclosure(&t, Box3::between(p, p));
                let ga = implicit_gradient_enclosure(&t, Box3::between(p, p));
                assert!(
                    at.lo() <= enc.hi() && enc.lo() <= at.hi(),
                    "at {p:?}: {ctx}"
                );
                for j in 0..3 {
                    assert!(
                        ga[j].lo() <= grad[j].hi() && grad[j].lo() <= ga[j].hi(),
                        "∇g axis {j} at {p:?}: {ctx}"
                    );
                }
            }
        }
        // A skip that took every draw would pass vacuously.
        assert!(2 * ran >= draws, "only {ran} of {draws} draws were rings");
    }

    /// **On the surface the torus gradient is the unit normal**, the
    /// implicit layer's own: the uniqueness tube reads it as a sine.
    #[test]
    fn the_torus_gradient_is_the_unit_normal_on_the_surface() {
        let t = torus([0.1, -0.2, 0.3], [0.2, 0.3, 0.9], 1.0, 0.1);
        for (u, v) in [(0.0, 0.0), (1.0, 2.0), (2.5, 3.1), (4.0, 4.7), (5.5, 1.6)] {
            let p = on_torus(&t, u, v);
            let g = implicit_gradient_enclosure(&t, Box3::between(p, p));
            let n = implicit_gradient(&t, p);
            for (k, nk) in [n.x, n.y, n.z].into_iter().enumerate() {
                let mid = 0.5 * (g[k].lo() + g[k].hi());
                assert!(
                    (mid - nk).abs() < 1e-9,
                    "({u}, {v}) axis {k}: {g:?} vs {n:?}"
                );
            }
            let r = implicit_enclosure(&t, Box3::between(p, p));
            assert!(r.contains(0.0) || r.mag() < 1e-15, "({u}, {v}): {r:?}");
            assert!(
                implicit_residual(&t, p).abs() < 1e-15,
                "the fixture is on the torus"
            );
        }
    }

    /// **A spindle sheet has no enclosure, and a ring torus's `A` clears
    /// zero**: on a sheet `A = |q|² + R² − r²` reaches zero near the axis,
    /// and `g` and `∇g` divide by it, so the sheet's kind has no arm; a
    /// torus holds a ring (`geom::RingTorus`), whose `A > 0`.
    #[test]
    fn a_torus_enclosure_refuses_where_a_touches_zero() {
        let spindle = Surface::Spindle {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            sheet: geom::SpindleSheet::fixture(0.2, 0.5, geom_core::Tol::witness()),
        };
        let b = Box3::around(Point3::new(0.0, 0.0, 0.0), 0.05);
        assert!(!implicit_enclosure(&spindle, b).is_certified());
        assert!(
            implicit_gradient_enclosure(&spindle, b)
                .iter()
                .all(|g| !g.is_certified())
        );
        let clear = Box3::around(Point3::new(0.0, 0.0, 0.0), 0.05);
        let ring = torus([0.0; 3], [0.0, 0.0, 1.0], 0.5, 0.2);
        assert!(
            implicit_enclosure(&ring, clear).is_certified(),
            "a ring torus's A > 0"
        );
    }

    /// A cone with its apex at `apex`, opening along `axis`.
    pub(in crate::ssi) fn cone(apex: [f64; 3], axis: [f64; 3], half_angle: f64) -> Surface<f64> {
        let axis = Vec3::new(axis[0], axis[1], axis[2]);
        let x_ref = if axis.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::new(apex[0], apex[1], apex[2]), axis, x_ref),
            geom::ConeSlope::fixture_half_angle(half_angle),
        ))
    }

    fn plane(origin: [f64; 3], normal: [f64; 3]) -> Surface<f64> {
        let n = Vec3::new(normal[0], normal[1], normal[2]);
        let x_ref = if n.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        Surface::Plane {
            frame: geom::Frame::new(Point3::new(origin[0], origin[1], origin[2]), n, x_ref),
        }
    }

    /// **What a cone box's three enclosures claim, checked at its
    /// points**: the box about `centre` of half-width `r`, read at its
    /// eight corners and at `centre + interior[i]`. Where `g`'s
    /// enclosure is certified it holds the `f64` residual at each, within
    /// that residual's own rounding; so does each component of `∇g`'s;
    /// where the sign enclosure excludes zero each point lies on its side
    /// of the cone; and a box holding the apex encloses neither. Answers
    /// whether `g` and `∇g` both certified.
    pub(in crate::ssi) fn cone_box_reads(
        c: &Surface<f64>,
        apex: Point3<f64>,
        (centre, r): (Point3<f64>, f64),
        interior: &[Vec3<f64>],
        case: &str,
    ) -> bool {
        let b = Box3::around(centre, r);
        let (g, grad, sign) = (
            implicit_enclosure(c, b),
            implicit_gradient_enclosure(c, b),
            implicit_sign_enclosure(c, b),
        );
        let reach = (centre - apex).norm() + r + 1.0;
        let tol = 64.0 * f64::EPSILON * reach;
        let corner = |k: usize, s: usize| if (k >> s) & 1 == 0 { -r } else { r };
        let points = (0..8)
            .map(|k| centre + Vec3::new(corner(k, 0), corner(k, 1), corner(k, 2)))
            .chain(interior.iter().map(|&d| centre + d));
        for p in points {
            let at = implicit_residual(c, p);
            if g.is_certified() {
                assert!(
                    g.lo() - tol <= at && at <= g.hi() + tol,
                    "g {g:?} misses {at} at {p:?}: {case}"
                );
            }
            if grad.iter().all(|e| e.is_certified()) {
                let n = implicit_gradient(c, p);
                for (e, v) in grad.iter().zip([n.x, n.y, n.z]) {
                    assert!(
                        e.lo() - tol <= v && v <= e.hi() + tol,
                        "∇g {grad:?} misses {n:?} at {p:?}: {case}"
                    );
                }
            }
            if sign.is_certified() && sign.lo() > 0.0 {
                assert!(at > -tol, "sign {sign:?} but g = {at} at {p:?}: {case}");
            }
            if sign.is_certified() && sign.hi() < 0.0 {
                assert!(at < tol, "sign {sign:?} but g = {at} at {p:?}: {case}");
            }
        }
        if Box3::between(apex, apex).contained_in(b) {
            assert!(
                !g.is_certified() && grad.iter().all(|e| !e.is_certified()),
                "a box holding the apex is enclosed: {case}"
            );
        }
        g.is_certified() && grad.iter().all(|e| e.is_certified())
    }

    /// **The cone enclosures certify, and hold, on boxes clear of the
    /// gate**: the fuzz's floor, as a static witness. A tilted cone, each
    /// nappe, from beside the apex (a slant of `10⁻³`) to ten metres out,
    /// a narrow and a wide angle, each box a tenth of its slant: every one
    /// certifies `g` and `∇g`, and holds at its points, the cone held at
    /// its apex and at two circles. Red under an arm
    /// that refuses every box, which the fuzz alone would pass, and under
    /// a gate that reads the height from where the cone is held.
    #[test]
    fn the_cone_enclosures_certify_and_hold_on_fixed_boxes() {
        let axis = Vec3::new(0.3, -0.5, 0.81).normalize();
        let apex = Point3::new(1.5, -2.0, 0.7);
        let out = axis.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
        let interior = [
            Vec3::new(0.3, -0.2, 0.1),
            Vec3::new(-0.4, 0.5, -0.3),
            Vec3::new(0.0, 0.0, 0.45),
        ];
        let cones = [0.1, 1.3].into_iter().flat_map(|alpha| {
            let c = cone([apex.x, apex.y, apex.z], [axis.x, axis.y, axis.z], alpha);
            let up = [0.9, 30.0].map(|h| held_up(&c, h, geom_core::Tol::witness()));
            [c].into_iter().chain(up).map(move |c| (alpha, c))
        });
        for (alpha, c) in cones {
            for sigma in [1.0, -1.0] {
                for slant in [1e-3, 1.0, 10.0] {
                    let on =
                        apex + axis * (sigma * slant * alpha.cos()) + out * (slant * alpha.sin());
                    let r = 0.1 * slant * alpha.sin().min(alpha.cos());
                    let interior = interior.map(|d| d * r);
                    let case = format!("{c:?}, nappe {sigma}, slant {slant}");
                    assert!(
                        cone_box_reads(&c, apex, (on, r), &interior, &case),
                        "{case}: a box clear of the gate does not certify"
                    );
                }
            }
        }
    }

    /// **The cone arm encloses either nappe and feeds the graph
    /// criterion.** The planes `z = ±1` cut the 45° cone about `z` in
    /// the circle `ρ = 1` on each nappe. A box about `(1, 0, ±1)`
    /// encloses `g` about zero and `∇g` about `(x̂ ∓ ẑ)/√2`, the mirror
    /// nappe's gradient leaning the other way along the axis, and the
    /// graph margin against the plane along `ŷ`, the circle's tangent
    /// there, excludes zero. Red if a nappe's sign is read the other's
    /// way, or if the arm refuses a box clear of its gate.
    #[test]
    fn the_cone_arm_encloses_either_nappe_and_reads_a_graph_margin() {
        let c = cone([0.0; 3], [0.0, 0.0, 1.0], core::f64::consts::FRAC_PI_4);
        let half = core::f64::consts::FRAC_1_SQRT_2;
        for sigma in [1.0, -1.0] {
            let b = Box3::around(Point3::new(1.0, 0.0, sigma), 1e-3);
            let g = implicit_enclosure(&c, b);
            assert!(
                g.is_certified() && g.lo() < 0.0 && g.hi() > 0.0 && g.hi() - g.lo() < 1e-2,
                "nappe {sigma}: g over a box on the circle {g:?}"
            );
            let grad = implicit_gradient_enclosure(&c, b);
            for (i, want) in [half, 0.0, -sigma * half].into_iter().enumerate() {
                assert!(
                    grad[i].is_certified() && grad[i].lo() <= want && want <= grad[i].hi(),
                    "nappe {sigma}: ∂{i}g {:?} misses {want}",
                    grad[i]
                );
                assert!(
                    grad[i].hi() - grad[i].lo() < 1e-2,
                    "nappe {sigma}: ∂{i}g {:?}",
                    grad[i]
                );
            }
            let cut = plane([0.0, 0.0, sigma], [0.0, 0.0, 1.0]);
            let m = graph_margin(&c, &cut, b, Vec3::new(0.0, 1.0, 0.0));
            assert!(
                tube_margin(m)
                    .and_then(Clearance::clear)
                    .is_some_and(|m| (m - half).abs() < 1e-2),
                "nappe {sigma}: the graph margin {m:?}, against |sin α| = {half}"
            );
        }
    }

    /// **The gate: a box holding both nappes refuses both enclosures**,
    /// and so does one at the apex or on the axis. The plane `x = d`
    /// cuts the 45° cone about `z` in a hyperbola with one branch on
    /// each nappe, through `(d, 0, ±d)`. A box about the apex's plane
    /// holding both points stays clear of the axis by `0.9 d`, so only
    /// `h`'s straddle refuses it; on each slice `y = const` it holds two
    /// of the system's solutions, and a uniqueness proof over it would
    /// be false. Red if the gate on `h` is dropped. The gate on `|w|`
    /// has no red here, since a box reaching the axis refuses both
    /// enclosures at the division by `ρ` without it; its reds are the
    /// sign rows' (`the_cone_sign_enclosure_excludes_far_cells_off_the_gate`,
    /// `exhaust`'s `a_cone_sweep_ends_across_its_apex_plane`), where
    /// without it an axis box reads the refused elevation instead of
    /// the quadric.
    #[test]
    fn a_cone_box_holding_both_nappes_refuses_both_enclosures() {
        let c = cone([0.0; 3], [0.0, 0.0, 1.0], core::f64::consts::FRAC_PI_4);
        let d = 0.01;
        let both = Box3 {
            x: Interval::from_bounds(0.9 * d, 1.1 * d),
            y: Interval::from_bounds(-0.1 * d, 0.1 * d),
            z: Interval::from_bounds(-2.0 * d, 2.0 * d),
        };
        for sigma in [1.0, -1.0] {
            let p = Point3::new(d, 0.0, sigma * d);
            let on = Box3::between(p, p);
            assert!(
                on.contained_in(both) && implicit_residual(&c, p).abs() < 1e-15,
                "fixture: ({d}, 0, {}) is on the cone and in the box",
                sigma * d
            );
        }
        let wall = plane([d, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let axis_far = Box3::around(Point3::new(0.0, 0.0, 1.0), 0.01);
        let apex = Box3::around(Point3::new(0.0, 0.0, 0.0), 0.01);
        for (name, b) in [
            ("both nappes", both),
            ("the axis", axis_far),
            ("the apex", apex),
        ] {
            assert!(
                !implicit_enclosure(&c, b).is_certified(),
                "{name}: g is enclosed off the gate"
            );
            assert!(
                implicit_gradient_enclosure(&c, b)
                    .iter()
                    .all(|g| !g.is_certified()),
                "{name}: ∇g is enclosed off the gate"
            );
            assert!(
                tube_margin(graph_margin(&c, &wall, b, Vec3::new(0.0, 1.0, 0.0))).is_none(),
                "{name}: the graph margin measured a box off the gate"
            );
        }
    }

    /// **Off the gate, exclusion reads the quadric's sign.** A cell
    /// straddling the apex's plane far out from the axis, and one
    /// straddling the axis far along it, are refused the elevation but
    /// excluded by [`implicit_sign_enclosure`], outside the double cone
    /// and inside it; a cell at the apex is not excluded, since the apex
    /// lies on the cone. Red if the sign enclosure falls back to the
    /// refused elevation, or reads the quadric with a sign flipped.
    #[test]
    fn the_cone_sign_enclosure_excludes_far_cells_off_the_gate() {
        let c = cone([0.0; 3], [0.0, 0.0, 1.0], 0.4);
        let out = Box3::around(Point3::new(2.0, 0.5, 0.0), 0.1);
        let inside = Box3::around(Point3::new(0.0, 0.0, -2.0), 0.1);
        let apex = Box3::around(Point3::new(0.0, 0.0, 0.0), 0.1);
        for b in [out, inside, apex] {
            assert!(!implicit_enclosure(&c, b).is_certified(), "{b:?}");
        }
        let s = implicit_sign_enclosure(&c, out);
        assert!(s.is_certified() && s.lo() > 0.0, "outside: {s:?}");
        let s = implicit_sign_enclosure(&c, inside);
        assert!(s.is_certified() && s.hi() < 0.0, "inside: {s:?}");
        let s = implicit_sign_enclosure(&c, apex);
        assert!(s.lo() <= 0.0 && s.hi() >= 0.0, "the apex: {s:?}");
    }

    /// **[`super::has_implicit_enclosure`] answers what the enclosures
    /// do**, kind by kind, on a box clear of every operand's degenerate
    /// set. It asks both: the tube's one-arc proof (`one_arc_r3`)
    /// reads the residual enclosure as well as the gradient, so an arm
    /// that encloses the gradient alone does not admit a kind.
    #[test]
    fn the_enclosure_roster_is_the_enclosures_own() {
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, -2.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(0.4),
        ));
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(1.0, 0.2, geom_core::Tol::witness()),
        };
        let b = Box3::around(Point3::new(0.8, 0.2, 0.1), 0.05);
        let mut seen = Vec::new();
        for s in [plane, cylinder(), oval(), cone, sphere(), torus] {
            let kind = s.kind();
            seen.push(kind);
            let encloses = implicit_enclosure(&s, b).is_certified()
                && implicit_gradient_enclosure(&s, b)
                    .iter()
                    .all(|g| g.is_certified());
            assert_eq!(super::has_implicit_enclosure(kind), encloses, "{kind:?}");
        }
        for kind in geom::SurfaceKind::ALL {
            assert!(
                seen.contains(&kind) || !super::has_implicit_enclosure(kind),
                "{kind:?} is claimed and not measured here"
            );
        }
    }

    #[test]
    fn refused_boxes_are_never_disjoint_and_never_contained() {
        let good = Box3::around(Point3::new(0.0, 0.0, 0.0), 1.0);
        let bad = refused_box();
        assert!(!good.definitely_disjoint(bad));
        assert!(!bad.definitely_disjoint(good));
        assert!(!bad.contained_in(good));
        assert!(!good.contained_in(bad));
    }

    #[test]
    fn splitting_covers_the_parent() {
        let b = Box3 {
            x: Interval::from_bounds(0.0, 2.0),
            y: Interval::from_bounds(0.0, 1.0),
            z: Interval::from_bounds(0.0, 0.5),
        };
        let (l, r) = b.split();
        // Widest axis is x.
        assert!((l.x.hi() - 1.0).abs() < 1e-15 && (r.x.lo() - 1.0).abs() < 1e-15);
        assert!(l.width() < b.width());
    }

    /// **The two crossings agree with the door, whichever way it
    /// answers.** The bracket crossing destructures a refusal to NaI and
    /// `pad_interval` reads the bracket's upper end, so the door
    /// beginning to REFUSE a value it used to hand over as a NaN bracket
    /// takes a different branch through both of them. The `f64` lane is
    /// where that is reachable without a feature: NaN is its poison, and
    /// the door stops it here rather than leaving it to
    /// `Interval::from_bounds`.
    ///
    /// **An infinite radius is a different case and deliberately not
    /// poison** — ∞ is not `f64` poison (D4's Q1 residue), so the door
    /// hands it over and `[−∞, ∞]` is what a pad of unbounded radius
    /// honestly encloses. It is useless rather than wrong, and what
    /// stops it is its width, downstream. The row pins the boundary
    /// between the two so neither can drift into the other unnoticed.
    #[test]
    fn a_poisoned_f64_refuses_at_the_door_and_still_lands_on_a_refused_box() {
        let origin = Point3::new(0.0, 0.0, 0.0);
        let nan_pad = Box3::around(origin, f64::NAN);
        assert!(
            !nan_pad.x.is_certified() && !nan_pad.y.is_certified() && !nan_pad.z.is_certified(),
            "a NaN radius padded to {:?}",
            nan_pad.x
        );
        let inf_pad = Box3::around(origin, f64::INFINITY);
        assert_eq!(
            (inf_pad.x.lo(), inf_pad.x.hi()),
            (f64::NEG_INFINITY, f64::INFINITY),
            "an infinite radius must enclose everything, not refuse"
        );

        let bad_centre = Box3::around(Point3::new(f64::NAN, 0.0, 0.0), 0.5);
        assert!(!bad_centre.x.is_certified(), "a NaN centre built a box");
        assert!(
            bad_centre.y.is_certified(),
            "the healthy coordinates must still build: a refusal is per-axis here"
        );
        let good = Box3::around(origin, 0.5);
        assert!(
            good.x.is_certified() && good.x.contains(-0.5) && good.x.contains(0.5),
            "the healthy pad must still build, or the row proves nothing: {:?}",
            good.x
        );
        assert!(
            good.x.width() < 1.5,
            "the healthy pad widened to {:?}",
            good.x
        );
    }

    /// `cos²α·(|w|² − (r + k·h)²)` of the stored cone at `p`, exactly but
    /// for the axis's length: `h = q·â/|â|` and `|w|² = |q|² − h²`, the
    /// reciprocal length summed to the square of its `10⁻¹⁶` excess, so
    /// off by some `10⁻⁴⁸` of its terms.
    pub(in crate::ssi) fn exact_quadric(
        cone: &geom::Cone<f64>,
        p: Point3<f64>,
    ) -> crate::exact_q::Q {
        use crate::exact_q::Q;
        let (held, a) = (cone.held_point(), cone.axis());
        let q = [(p.x, held.x), (p.y, held.y), (p.z, held.z)].map(|(p, o)| Q::of(p).sub(&Q::of(o)));
        let a = [a.x, a.y, a.z].map(Q::of);
        let dot =
            |u: &[Q; 3], v: &[Q; 3]| u[0].mul(&v[0]).add(&u[1].mul(&v[1])).add(&u[2].mul(&v[2]));
        let h = dot(&q, &a).mul(&over_length(&a));
        let (k, r) = (Q::of(cone.slope().get()), Q::of(cone.radius()));
        let radius = r.add(&k.mul(&h));
        dot(&q, &q)
            .sub(&h.mul(&h))
            .sub(&radius.mul(&radius))
            .div(&Q::of(1.0).add(&k.mul(&k)))
    }

    /// `1/|a|` of a vector within a few roundings of a unit: with
    /// `|a|² = 1 + d`, `1 − d/2 + 3d²/8`.
    fn over_length(a: &[crate::exact_q::Q; 3]) -> crate::exact_q::Q {
        use crate::exact_q::Q;
        let one = Q::of(1.0);
        let d = a.iter().fold(Q::of(-1.0), |sum, x| sum.add(&x.mul(x)));
        one.sub(&d.mul(&Q::of(0.5)))
            .add(&d.mul(&d).mul(&Q::of(0.375)))
    }

    /// `n` cones, needles to near-flat, held at the apex or at a circle a
    /// centimetre to ten metres in radius, up to a kilometre off the
    /// origin, and with each a point beside its wall.
    pub(in crate::ssi) fn drawn_cones(n: usize) -> Vec<(geom::Cone<f64>, Point3<f64>)> {
        use test_utils::fuzz;
        let mut g = fuzz::start("ssi::enclose::drawn_cones");
        (0..fuzz::scaled(n))
            .map(|_| {
                let mut free = || crate::curve_face::conic_oracle::unit(|lo, hi| g.range(lo, hi));
                let (axis, off) = (free(), free());
                let frame = geom::Frame::new(
                    Point3::origin() + off * g.log_uniform(1e-2, 1e3),
                    axis,
                    axis.orthonormal_basis().0,
                );
                let slope = geom::ConeSlope::fixture(match g.below(3) {
                    0 => g.log_uniform(1e-6, 0.05),
                    1 => g.log_uniform(20.0, 1e4),
                    _ => g.range(0.05, 4.0),
                });
                let cone = if g.below(3) == 0 {
                    geom::Cone::at_apex(frame, slope)
                } else {
                    let r = g.log_uniform(1e-2, 10.0);
                    let r = geom::Radius::fixture(r, geom_core::Tol::witness());
                    geom::Cone::at_circle(frame, r, slope)
                };
                let (u, h) = (g.range(0.0, 6.0), g.range(-3.0, 3.0));
                let radial = frame.u_ref() * u.cos() + frame.v_ref() * u.sin();
                let rho = cone.radius_at(h) * (1.0 + g.range(-1.0, 1.0) * 1e-9);
                (cone, frame.origin() + frame.axis() * h + radial * rho)
            })
            .collect()
    }

    /// **The quadric at a point holds the exact quadric of the cone along
    /// its unit axis, wherever the cone is held** ([`ConeParts::quadric`],
    /// [`exact_quadric`]), at a point beside each of [`drawn_cones`]'
    /// walls, where it all but vanishes. Red where the apex of a cone held
    /// at a circle is derived at `f64` and read as exact, and where the
    /// stored axis is read as the unit.
    #[test]
    fn a_cones_quadric_holds_the_exact_one_wherever_it_is_held() {
        for (cone, p) in drawn_cones(2000) {
            let got = ConeParts::over(Box3::between(p, p), &HeldCone::of(&cone)).quadric();
            assert!(
                exact_quadric(&cone, p).within(got.lo(), got.hi()),
                "{got:?} misses the exact quadric of {cone:?} at {p:?} — {}",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **The box of a cone's apex holds `held − û·r/k`** ([`cone_apex`]),
    /// its axis the unit one, and is the stored point itself where that is
    /// where the cone is held. Red under the apex derived at `f64`, which
    /// is one point and not that one.
    #[test]
    fn the_box_of_a_cones_apex_holds_it_and_is_the_stored_point_at_the_apex() {
        use crate::exact_q::Q;
        for (cone, _) in drawn_cones(500) {
            let got = cone_apex(&Surface::Cone(cone)).unwrap();
            let got = [got.x, got.y, got.z];
            let (held, a) = (cone.held_point(), cone.axis());
            let held = [held.x, held.y, held.z];
            if matches!(cone.hold(), geom::ConeHold::Apex) {
                let ends = got.map(|i| (i.lo(), i.hi()));
                assert_eq!(ends, held.map(|x| (x, x)), "{cone:?}");
                continue;
            }
            let a = [a.x, a.y, a.z].map(Q::of);
            let depth = Q::of(cone.radius())
                .div(&Q::of(cone.slope().get()))
                .mul(&over_length(&a));
            for ((got, held), a) in got.iter().zip(held).zip(&a) {
                assert!(
                    Q::of(held).sub(&a.mul(&depth)).within(got.lo(), got.hi()),
                    "{got:?} misses the apex of {cone:?} — {}",
                    test_utils::fuzz::replay()
                );
            }
        }
    }

    /// **The apex claims its cube only as a node, the cube's one
    /// tangency** ([`apex_alone`]), the cone held at its apex and at a
    /// circle. A cone of half-angle 0.5 at the
    /// origin about `z`: the plane `x = 0` through the apex, steeper than
    /// the cone, cuts it in two rulings, a node (claimed, over a cube
    /// small and large); the plane `z = 0` square to the axis meets it at
    /// the apex alone, a touch (refused); the plane through the apex
    /// tangent along a ruling holds the critical gradient on the cube, a
    /// tangency at every point of that ruling (refused); and the sphere
    /// through the apex whose normal there is square to the axis is a
    /// node over a cube small against it (claimed), its gradient turning
    /// past the critical cone over one as wide as it (refused). Each
    /// refused row is red under the claim's sign read the other way, or
    /// read at the apex's gradient alone.
    #[test]
    fn the_apex_claims_its_cube_only_as_the_nodes_one_tangency() {
        let alpha: f64 = 0.5;
        let apex = cone([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], alpha);
        for k in [held_up(&apex, 0.8, geom_core::Tol::witness()), apex] {
            let cube = |h: f64| {
                let i = Interval::from_bounds(-h, h);
                Box3 { x: i, y: i, z: i }
            };
            let o = [0.0, 0.0, 0.0];
            let steep = plane(o, [1.0, 0.0, 0.0]);
            assert!(apex_alone(&k, &steep, cube(1e-6)));
            assert!(apex_alone(&k, &steep, cube(10.0)));
            assert!(!apex_alone(&k, &plane(o, [0.0, 0.0, 1.0]), cube(1e-6)));
            let tangent = plane(o, [alpha.cos(), 0.0, -alpha.sin()]);
            assert!(!apex_alone(&k, &tangent, cube(1e-6)));
            let near_tangent = plane(o, [alpha.cos(), 0.0, -alpha.sin() * 0.999]);
            assert!(
                apex_alone(&k, &near_tangent, cube(1e-6)),
                "FIXTURE: a plane past the critical cone"
            );
            let ball = Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.0, 1.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            };
            assert!(apex_alone(&k, &ball, cube(1e-6)));
            assert!(!apex_alone(&k, &ball, cube(1.0)));
        }
    }

    /// **The M6-2 seam requires the certified door.**
    ///
    /// [`Interval::from_certified`] is the only way an evaluation
    /// scalar enters certification arithmetic here, and it is the one place the
    /// operand's own verdict is read — an operand whose bracket is sound
    /// but whose computation left a domain arrives capped at certification's
    /// refusal, and nothing across the seam consults the evaluation
    /// scalar again.
    /// The rows sweep the operand across the domain boundary: the
    /// enclosure must refuse on exactly the side where the decoration
    /// degrades, which neither a laundering nor a uniformly-refusing
    /// implementation can satisfy.
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    mod decoration_seam {
        use geom_core::{CertifiedEnclosure, Interval, Real};

        use super::{Box3, Point3, Surface, Vec3, implicit_enclosure};

        /// One named entry point from an evaluation scalar into certification arithmetic.
        type Crossing = (&'static str, fn(Interval) -> Interval);

        /// `sqrt([a, 4])`: `Trv` with finite endpoints when `a < 0` forces
        /// a clamp, certified otherwise.
        fn operand(a: f64) -> Interval {
            Interval::from_bounds(a, 4.0).sqrt()
        }

        fn h(x: f64) -> Interval {
            Interval::from_f64(x)
        }

        fn unit_box() -> Box3 {
            Box3 {
                x: Interval::from_bounds(0.1, 0.9),
                y: Interval::from_bounds(-0.4, 0.3),
                z: Interval::from_bounds(-0.2, 0.7),
            }
        }

        /// A sphere whose centre carries `c` in x — the operand reaches
        /// `implicit_enclosure` through `subp`, the same crossing door
        /// every other entry point uses.
        fn sphere(c: Interval) -> Surface<Interval> {
            Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(c, h(0.0), h(0.0)),
                    Vec3::new(h(0.0), h(0.0), h(1.0)),
                    Vec3::new(h(1.0), h(0.0), h(0.0)),
                ),
                radius: geom::Radius::fixture(h(1.0), geom_core::Tol::witness()),
            }
        }

        fn crossings() -> [Crossing; 3] {
            [
                ("implicit_enclosure", |c| {
                    implicit_enclosure(&sphere(c), unit_box())
                }),
                ("Box3::around", |c| {
                    Box3::around(Point3::new(c, h(0.0), h(0.0)), h(0.5)).x
                }),
                ("Box3::between", |c| {
                    Box3::between(
                        Point3::new(c, h(0.0), h(0.0)),
                        Point3::new(h(3.0), h(0.0), h(0.0)),
                    )
                    .x
                }),
            ]
        }

        /// Each entry point, swept. Both mutation directions are caught:
        /// laundering certifies the whole sweep, uniform refusal refuses
        /// the whole sweep, and the non-vacuity assertions reject both.
        #[test]
        fn every_ring_crossing_refuses_exactly_where_the_decoration_degrades() {
            for (name, cross) in crossings() {
                let (mut certified, mut refused) = (0, 0);
                for a in [-4.0, -1.0, -0.25, -1e-300, 0.0, 1e-300, 0.25, 1.0] {
                    let c = operand(a);
                    let e = cross(c);
                    assert_eq!(
                        !e.is_certified(),
                        !c.is_certified(),
                        "{name}: sqrt([{a}, 4]) is {} but crossed as {e:?}",
                        if c.is_certified() {
                            "certified"
                        } else {
                            "domain-violated"
                        }
                    );
                    if c.is_certified() {
                        certified += 1;
                    } else {
                        refused += 1;
                    }
                }
                assert!(certified > 0, "{name}: sweep never certified — vacuous");
                assert!(refused > 0, "{name}: sweep never refused — vacuous");
            }
        }

        /// **The crossings must follow the certified door, not the
        /// bracket door** — the row that goes red if any of them is ever
        /// re-bounded to plain `Bounds`.
        ///
        /// The fixture's two doors disagree visibly: the bracket is a
        /// sound, finite `[0, 2]`, and the certified door refuses. So the
        /// crossing's output says which one it consulted, and a
        /// `Bounds`-bounded crossing is caught by name here rather than
        /// as an anonymous boolean.
        #[test]
        fn no_crossing_may_be_rebounded_to_the_bracket_door() {
            let c = operand(-1.0);
            let bracket = (
                geom_core::test_support::RawEnds::lo(c),
                geom_core::test_support::RawEnds::hi(c),
            );
            assert_eq!(bracket, (0.0, 2.0), "fixture drifted");
            assert!(c.certified_bracket().is_none(), "fixture drifted");
            for (name, cross) in crossings() {
                let e = cross(c);
                assert!(
                    !e.is_certified(),
                    "{name} consumed the BRACKET answer {bracket:?} and produced \
                     {e:?}. It is reading `Bounds`, not `CertifiedEnclosure` — the \
                     crossing's bound must require the certified door."
                );
            }
        }

        /// A radius is read at its UPPER end only (`pad_interval`), so it
        /// is the one crossing where forwarding a single endpoint could
        /// have been thought safe. It is not: the pad is a widening
        /// derived from a quantity whose computation left its domain.
        #[test]
        fn a_violated_radius_refuses_the_pad() {
            let c = Point3::new(h(0.0), h(0.0), h(0.0));
            let bad = Box3::around(c, operand(-1.0));
            assert!(!bad.x.is_certified() && !bad.y.is_certified() && !bad.z.is_certified());
            let good = Box3::around(c, operand(1.0));
            assert!(good.x.is_certified(), "the healthy half must still build");
        }
    }

    /// The six channels of a jet, point first, as `[x, y, z]` triples.
    fn channels<T: geom_core::Real>(j: &geom::SurfaceJet<T>) -> [[T; 3]; 6] {
        let v = |d: Vec3<T>| [d.x, d.y, d.z];
        [
            [j.point.x, j.point.y, j.point.z],
            v(j.du),
            v(j.dv),
            v(j.duu),
            v(j.duv),
            v(j.dvv),
        ]
    }

    /// Each sample of `s`'s `f64` jet over `w` (an `(n + 1)²` grid of it)
    /// inside `jet`, up to the sample's own rounding.
    fn holds_samples(
        name: &str,
        s: &NurbsSurface<f64>,
        jet: &geom::SurfaceJet<Interval>,
        w: (f64, f64, f64, f64),
    ) {
        let got = channels(jet);
        let n = 12;
        for i in 0..=n {
            for j in 0..=n {
                let u = w.0 + (w.1 - w.0) * f64::from(i) / f64::from(n);
                let v = w.2 + (w.3 - w.2) * f64::from(j) / f64::from(n);
                let want = channels(&s.ders(u, v));
                for (k, (g, x)) in got.iter().zip(want).enumerate() {
                    for (c, x) in g.iter().zip(x) {
                        let slack = 64.0 * f64::EPSILON * x.abs().max(1.0);
                        assert!(
                            c.lo() - slack <= x && x <= c.hi() + slack,
                            "{name}: channel {k} {x} at ({u}, {v}) outside [{}, {}] over {w:?}",
                            c.lo(),
                            c.hi()
                        );
                    }
                }
            }
        }
    }

    /// The windows the jet rows read: the whole domain, one inside one
    /// cell, one across the patches' interior knots, a side of no width
    /// and a single point.
    const JET_WINDOWS: [(f64, f64, f64, f64); 5] = [
        (0.0, 1.0, 0.0, 1.0),
        INSIDE_ONE_CELL,
        (0.25, 0.7, 0.3, 0.65),
        (0.37, 0.37, 0.2, 0.9),
        (0.52, 0.52, 0.61, 0.61),
    ];

    /// **The jet over a closed rectangle holds the wall's jet at every
    /// point of it** ([`NurbsBoxes::jet`]), on the varied and wide-weight
    /// nets, the rational wall, the two-span patch, and a patch whose
    /// first cells have equal weights of 1.7 and whose last do not, over
    /// each of [`JET_WINDOWS`]. Each sample is `ders`' `f64` jet there,
    /// inside the enclosure up to its own rounding. A reading to a lower
    /// order leaves the channels past it refused. Red if a cell's frame
    /// is left off the point, if a channel reads another's net, or if a
    /// cut keeps the wrong part.
    #[test]
    fn the_jet_holds_the_sampled_jet() {
        let mut nets = varied_nets();
        nets.extend(wide_weight_nets());
        nets.push(("rational wall", rational_wall(0.0)));
        nets.push(("two-span patch", multiplicity_2_patch()));
        nets.push(("equal then unequal weights", mixed_weight_patch()));
        for (name, s) in &nets {
            let boxes = NurbsBoxes::new(s);
            for w in JET_WINDOWS {
                let jet = boxes.jet(win(w), JetOrder::Second).expect("the jet reads");
                holds_samples(name, s, &jet, w);
                let point = boxes.jet(win(w), JetOrder::Point).expect("the point reads");
                let first = boxes.jet(win(w), JetOrder::First).expect("the slopes read");
                let bits = |j: &geom::SurfaceJet<Interval>, n: usize| {
                    channels(j)[..n]
                        .iter()
                        .flatten()
                        .map(|c| (c.lo().to_bits(), c.hi().to_bits()))
                        .collect::<Vec<_>>()
                };
                let over = boxes.point_over(win(w)).expect("the point reads");
                let p = |p: Point3<Interval>| {
                    [p.x, p.y, p.z].map(|c| (c.lo().to_bits(), c.hi().to_bits()))
                };
                assert_eq!(p(over), p(point.point), "{name}: the point read alone");
                assert_eq!(
                    bits(&point, 1),
                    bits(&jet, 1),
                    "{name}: the point at each order"
                );
                assert_eq!(
                    bits(&first, 3),
                    bits(&jet, 3),
                    "{name}: the slopes at each order"
                );
                assert!(
                    [point.du, point.dv, first.duu, first.duv, first.dvv]
                        .iter()
                        .all(|d| [d.x, d.y, d.z].iter().all(|c| !c.is_certified())),
                    "{name}: a channel past the order asked reads"
                );
            }
        }
    }

    /// **A jet on a refined grid holds the wall's jet**: the rational
    /// wall and the equal-then-unequal patch on grids with knots
    /// inserted along both axes ([`NurbsBoxes::on_grid`]), whose cells
    /// are read off the grid's homogeneous channels, over each of
    /// [`JET_WINDOWS`].
    #[test]
    fn the_jet_on_a_grid_holds_the_sampled_jet() {
        for (name, s) in [
            ("rational wall", rational_wall(0.0)),
            ("equal then unequal weights", mixed_weight_patch()),
        ] {
            let grid = CellGrid::refined(&s, &[0.3, 0.55], &[0.4]).expect("the grid refines");
            let boxes = NurbsBoxes::on_grid(&s, &grid);
            for w in JET_WINDOWS {
                let jet = boxes.jet(win(w), JetOrder::Second).expect("the jet reads");
                holds_samples(name, &s, &jet, w);
            }
        }
    }

    /// A biquadratic patch over two spans each way, its weights 1.7 on
    /// the first three rows of control points, so the cells over the
    /// first `u` span are polynomial (equal weights other than one), and
    /// varied on the last row, so those over the second are rational.
    fn mixed_weight_patch() -> NurbsSurface<f64> {
        let k = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2)
                .expect("clamped quadratic")
        };
        let mut control = Vec::with_capacity(16);
        let mut weights = Vec::with_capacity(16);
        for iu in 0..4 {
            for iv in 0..4 {
                let (a, b) = (f64::from(iu), f64::from(iv));
                control.push(Point3::new(0.3 * a, 0.3 * b, 0.1 * a * b - 0.05 * a * a));
                weights.push(if iu < 3 { 1.7 } else { 0.6 + 0.4 * b });
            }
        }
        NurbsSurface::new(k(), k(), control, weights).expect("valid patch")
    }

    /// **A knot is read from the span it starts.** The two-span patch's
    /// C0 crease at `u = ½`, where `S_u` jumps: the point there and the
    /// rectangle `[½, 0.6]` read only the right span, holding its `S_u`
    /// and not the left span's; `[0.4, ½]` reads both at `½`, holding
    /// each. The point agrees from both sides.
    #[test]
    fn a_knot_is_read_from_the_span_it_starts() {
        let s = multiplicity_2_patch();
        let boxes = NurbsBoxes::new(&s);
        let v = 0.3;
        // Each span's `S_u` at `½`: the right one's own value, and the
        // left one's as its limit, read just inside the span and run on
        // by its `S_uu`.
        let right = s.ders(0.5, v).du;
        let h = 2f64.powi(-30);
        let near = s.ders(0.5 - h, v);
        let left = near.du + near.duu * h;
        assert!((right - left).norm() > 1e-3, "the crease does not crease");
        let holds = |d: Vec3<Interval>, x: Vec3<f64>, tol: f64| {
            [(d.x, x.x), (d.y, x.y), (d.z, x.z)]
                .iter()
                .all(|(c, x)| c.lo() - tol <= *x && *x <= c.hi() + tol)
        };
        let du = |w: (f64, f64, f64, f64)| {
            boxes
                .jet(win(w), JetOrder::First)
                .expect("the jet reads")
                .du
        };
        let point = boxes
            .jet(win((0.5, 0.5, v, v)), JetOrder::First)
            .expect("the jet reads");
        let p = s.ders(0.5, v).point;
        assert!(
            [
                (point.point.x, p.x),
                (point.point.y, p.y),
                (point.point.z, p.z)
            ]
            .iter()
            .all(|(c, x)| c.lo() - 1e-12 <= *x && *x <= c.hi() + 1e-12),
            "the point at the crease"
        );
        for (what, d) in [("the point", point.du), ("[½, 0.6]", du((0.5, 0.6, v, v)))] {
            assert!(holds(d, right, 1e-12), "{what} holds the right span's S_u");
            assert!(!holds(d, left, 1e-6), "{what} reads the left span too");
        }
        let both = du((0.4, 0.5, v, v));
        assert!(
            holds(both, right, 1e-12) && holds(both, left, 1e-6),
            "[0.4, ½] reads both spans at ½"
        );
    }

    /// **A window on a crease line reads the derivative from each side**
    /// ([`NurbsBoxes::deriv_box_closed`]): over the two-span patch's C0
    /// crease at `u = ½`, at a point of it and along a stretch, the closed
    /// box of `S_u` holds the value the crease has from either side. A
    /// window ending on the crease still reads its own span's alone.
    #[test]
    fn a_window_on_a_crease_reads_its_derivative_from_each_side() {
        let s = multiplicity_2_patch();
        let boxes = NurbsBoxes::new(&s);
        let h = 2f64.powi(-30);
        // Each side's `S_u` at `(½, v)`, the lower as its limit.
        let sides = |v: f64| {
            let near = s.ders(0.5 - h, v);
            [near.du + near.duu * h, s.ders(0.5, v).du]
        };
        let holds = |d: Box3, x: Vec3<f64>| {
            [(d.x, x.x), (d.y, x.y), (d.z, x.z)]
                .iter()
                .all(|(c, x)| c.lo() - 1e-6 <= *x && *x <= c.hi() + 1e-6)
        };
        for (lo, hi) in [(0.3, 0.3), (0.2, 0.4), (0.0, 1.0)] {
            let d = boxes.deriv_box_closed(win((0.5, 0.5, lo, hi)), true);
            for v in [lo, 0.5 * (lo + hi), hi] {
                let [below, above] = sides(v);
                assert!((above - below).norm() > 1e-3, "FIXTURE: a crease at {v}");
                assert!(holds(d, below), "[{lo}, {hi}] at {v}, from below: {d:?}");
                assert!(holds(d, above), "[{lo}, {hi}] at {v}, from above: {d:?}");
            }
        }
        let [below, above] = sides(0.3);
        let ends_there = boxes.deriv_box_closed(win((0.499, 0.5, 0.3, 0.3)), true);
        assert!(holds(ends_there, below) && !holds(ends_there, above));
    }

    /// **The jet shrinks with its window.** `S_uu` of the rational wall
    /// (cubic in `u`) over the square of half-width `h` about
    /// `(0.45, 0.5)`, for `h` from `1/16` to `1/128`: each coordinate's
    /// width is within twice its sampled range plus rounding, and a
    /// window half as wide reads it at most 0.6 times as wide. Red if a
    /// cell is read whole rather than cut to the window.
    #[test]
    fn the_jet_shrinks_with_its_window() {
        let s = rational_wall(0.0);
        let boxes = NurbsBoxes::new(&s);
        let (cu, cv) = (0.45, 0.5);
        let widths = |h: f64| {
            let w = (cu - h, cu + h, cv - h, cv + h);
            let duu = boxes
                .jet(win(w), JetOrder::Second)
                .expect("the jet reads")
                .duu;
            let n = 24;
            let mut range = [(f64::INFINITY, f64::NEG_INFINITY); 3];
            for i in 0..=n {
                for j in 0..=n {
                    let u = w.0 + (w.1 - w.0) * f64::from(i) / f64::from(n);
                    let v = w.2 + (w.3 - w.2) * f64::from(j) / f64::from(n);
                    let x = s.ders(u, v).duu;
                    for (r, x) in range.iter_mut().zip([x.x, x.y, x.z]) {
                        *r = (r.0.min(x), r.1.max(x));
                    }
                }
            }
            let got = [duu.x, duu.y, duu.z].map(|c| c.hi() - c.lo());
            for (k, (g, r)) in got.iter().zip(range).enumerate() {
                assert!(
                    *g <= 2.0 * (r.1 - r.0) + 1e-9,
                    "S_uu's coordinate {k} reads {g:e} wide over half-width {h}, its samples \
                     span {:e}",
                    r.1 - r.0
                );
            }
            got
        };
        let mut h = 1.0 / 16.0;
        let mut wide = widths(h);
        while h > 1.0 / 128.0 {
            h /= 2.0;
            let narrow = widths(h);
            for (k, (n, w)) in narrow.iter().zip(wide).enumerate() {
                assert!(
                    *n <= 0.6 * w || w < 1e-9,
                    "S_uu's coordinate {k} reads {n:e} wide over half-width {h}, {w:e} over twice it"
                );
            }
            wide = narrow;
        }
    }

    /// **The jet's width does not move with the wall.** The rational
    /// wall over `u ∈ [0.4, 0.41]`, `v ∈ [0.45, 0.55]` at each of
    /// [`TRANSLATIONS`]: every channel's width is the origin's, up to the
    /// rounding of the translated net's differences, `2⁻⁴⁰·(1 + t)`. Red
    /// against the interval `ders` at the window's parameters, the
    /// reading this replaced, which read `S_u`'s `x` 0.26 wide there at
    /// the origin and 54 wide at 100 m.
    #[test]
    fn the_jets_width_does_not_move_with_the_wall() {
        let w = win((0.4, 0.41, 0.45, 0.55));
        let width = |t: f64| {
            let s = rational_wall(t);
            let jet = NurbsBoxes::new(&s)
                .jet(w, JetOrder::Second)
                .expect("the jet reads");
            channels(&jet).map(|c| c.map(|i| i.hi() - i.lo()))
        };
        let origin = width(0.0);
        for &t in &TRANSLATIONS[1..] {
            let moved = width(t);
            for (k, (a, b)) in origin.iter().zip(moved).enumerate() {
                for (a, b) in a.iter().zip(b) {
                    assert!(
                        (b - a).abs() <= (1.0 + t) * 2f64.powi(-40),
                        "channel {k} reads {b:e} wide at {t} m, {a:e} at the origin"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod cone_fuzz;
