//! **A cone face's shape term and area, read at the face**
//! (`[geom-brep.face-anchored.shape]`).
//!
//! # The two integrals
//!
//! Take the cone's nappe that holds the face, its axis `k` pointing from
//! the apex into it. A point at slant `v` and azimuth `u` is
//! `apex + v·(cos α·k + sin α·e(u))`, its outward normal
//! `n = cos α·e(u) − sin α·k`, and the chart `(u, v)` is right-handed
//! about `n` with `dA = v·sin α du dv`. Let `a` be the face's anchor, `ρ`
//! its distance from the axis, `h` its height above the apex, `u`
//! counted from its own azimuth, and `d = ρ·cos α − h·sin α` its standing
//! off the cone. Then `(x − a)·n = h·sin α − ρ·cos α·cos u`, which is
//!
//! `cos α·(ρ − d·cos α)·(1 − cos u) − d·(n·nₐ)`, `nₐ` the normal at `u = 0`,
//!
//! so the shape term is a curvature term of one sign over the face and
//! the anchor's offset times the face's projected area:
//!
//! `S(a) = (ρ − d·cos α)·B − d·(A⃗·nₐ)`, `B = cos α·∬(1 − cos u) dA`.
//!
//! Neither is a difference of terms at the apex's distance. The apex
//! enters only through the anchor's foot ([`Real::cone_foot`]), whose
//! offset `d` is read to its own digits. Where the anchor stands nearer
//! the axis than half the cone's radius at its height, `S(a) = h·sin α·A −
//! w⊥·A⃗` as written loses nothing (`w⊥` the anchor's offset across the
//! axis, `A` the face's signed area) and needs no azimuth of the anchor,
//! so it is read there.
//!
//! # Green on the chart
//!
//! `A` and `B` are read off the boundary: with `vᵣ` any fixed slant,
//! `A = −∮ ½ sin α·(v² − vᵣ²) du`, and `B` the same with
//! `cos α·(1 − cos u)` beside it. The loops of a face that does not hold
//! the apex wind the axis zero times together, so `vᵣ` drops out, and it
//! is taken at the boundary's own ([`Frame::reference`]): each edge then
//! reads `w·(rᵣ + ½ sin α·w)`, `w = v − vᵣ` a slant within the face and
//! `rᵣ = vᵣ·sin α`, the size of the face and not of its distance from the
//! apex. A face whose closure holds the apex takes `vᵣ = 0`: the apex is
//! then no lever, being a point of the face. `w` is a height over `cos α`
//! on a steep cone and a radius over `sin α` on a flat one, whichever
//! divisor is at least `1/√2`, so nothing is divided by a sine that
//! vanishes with the half angle but an ellipse's closed form, below.
//!
//! - **A generator** has no `du` and adds nothing.
//! - **A rim** holds one slant, so it adds `w·(rᵣ + ½ sin α·w)` times its
//!   turn `Δu`, or `cos α·(Δu − Δsin u)` for `B` ([`turn_less_sine`]).
//! - **An ellipse** has a closed form, its fan's vector area about the
//!   apex, but it is the slant's square and not its difference from the
//!   anchor's: far from the apex it cancels to the face as every datum
//!   form does, by the apex's distance over the face's size, and no
//!   elementary form of the difference is free of it (it is `v²(1 − cos
//!   u)du`, a trigonometric polynomial, less `vᵣ²·(u − sin u)`). So where the
//!   edge is small against its distance from the apex it is read by a
//!   fixed quadrature with a proved bound ([`ellipse_far`]), and nearer
//!   the apex by the closed form ([`ellipse_near`]), which then loses no
//!   more than a digit to the apex. It divides the fan's axial part by
//!   `sin α`, which on a needle magnifies the points' rounding by what
//!   their own azimuths about the axis already carry.

use geom::Curve3;
use geom_core::{Decide, Lit, Point3, Real, Vec3, lit};

use super::closure::turn_arms;
use super::{FaceAnchor, LoopEdge, loop_vector_area};

/// What a cone face's shape term and area are read from, once its loops
/// are decided to bound it.
pub(super) struct ConeFace<'a, T: Real> {
    pub(super) apex: Point3<T>,
    /// The stored axis.
    pub(super) axis: Vec3<T>,
    pub(super) half_angle: T,
    /// `±1`: whether the face's nappe is the one the axis points into.
    pub(super) nappe: T,
    pub(super) anchor: FaceAnchor<T>,
    /// Every edge of every loop, with its turn about the stored axis in
    /// its traversal (zero on a generator).
    pub(super) edges: Vec<(&'a LoopEdge<T>, T)>,
    /// Whether the face's closure holds the apex.
    pub(super) holds_apex: bool,
    /// The boundary's vector area.
    pub(super) va: Vec3<T>,
}

/// A face's shape term about its anchor, and its signed area: positive
/// where its loops wind it about the cone's outward normal.
pub(super) struct ShapeAndArea<T> {
    pub(super) shape: T,
    pub(super) area: T,
}

/// A two-way choice of a vector by a value's sign
/// ([`Real::select_le_zero`]).
fn pick<T: Real>(by: T, le: Vec3<T>, gt: Vec3<T>) -> Vec3<T> {
    Vec3::new(
        by.select_le_zero(le.x, gt.x),
        by.select_le_zero(le.y, gt.y),
        by.select_le_zero(le.z, gt.z),
    )
}

/// The nappe's frame at the anchor.
struct Frame<T: Real> {
    /// The axis from the apex into the face's nappe.
    k: Vec3<T>,
    /// The direction from the axis to the anchor.
    e: Vec3<T>,
    /// `k × e`.
    t: Vec3<T>,
    sin_a: T,
    cos_a: T,
    /// The anchor's offset across the axis, and its length.
    radial: Vec3<T>,
    rho: T,
    /// The anchor's height above the apex.
    height: T,
    /// The anchor's standing off the cone.
    stand: T,
    anchor: FaceAnchor<T>,
    /// The reference slant `vᵣ` less the anchor's, and `rᵣ = vᵣ·sin α`.
    level: T,
    radius: T,
}

impl<T: Decide> Frame<T> {
    /// A slant less the anchor's `h·cos α + ρ·sin α`, off its height
    /// `rise` above the anchor and its radius `gap` past the anchor's: by
    /// height on a cone no flatter than 45°, by radius on a flatter one,
    /// each less what the anchor's standing off the cone puts between the
    /// two.
    fn slant(&self, rise: T, gap: T) -> T {
        self.steep(
            (rise - self.stand * self.sin_a) / self.cos_a,
            (gap + self.stand * self.cos_a) / self.sin_a,
        )
    }

    /// Its first argument on a cone no flatter than 45°, else its second.
    fn steep(&self, steep: T, flat: T) -> T {
        (self.sin_a - self.cos_a).select_le_zero(steep, flat)
    }

    /// `½ sin α·(v² − vᵣ²)` for the slant `v` less the anchor's.
    fn half_square(&self, slant: T) -> T {
        let w = slant - self.level;
        w * (self.radius + self.sin_a * w * T::from_f64(0.5))
    }

    /// The slant of a point `x` past the anchor, `x_across` its part
    /// across the axis, and the point's distance from the axis.
    fn slant_of(&self, x: Vec3<T>, x_across: Vec3<T>) -> (T, T) {
        let q = self.radial + x_across;
        let rho = q.norm();
        let gap = x_across.dot(self.radial + q) / (rho + self.rho);
        (self.slant(x.dot(self.k), gap), rho)
    }

    /// A point less the anchor, and its part across the axis.
    fn past_anchor(&self, p: Point3<T>) -> (Vec3<T>, Vec3<T>) {
        let x = (p - self.anchor.lever) - self.anchor.offset;
        (x, x - self.k * x.dot(self.k))
    }

    /// A rim's slant less the anchor's, off its circle's centre and
    /// radius.
    fn rim_slant(&self, centre: Point3<T>, radius: T) -> T {
        let (pt, arr) = (|p: Point3<T>| [p.x, p.y, p.z], |v: Vec3<T>| [v.x, v.y, v.z]);
        let rise = T::difference_dot(pt(centre), pt(self.anchor.lever), arr(self.k))
            - self.anchor.offset.dot(self.k);
        self.slant(rise, radius - self.rho)
    }

    /// **The reference slant `vᵣ`** less the anchor's: the least a rim or
    /// an ellipse's end holds, or the apex's where the face's closure
    /// holds it. Every `v² − vᵣ²` is then of the face's own size, and a
    /// rim near the apex, whose azimuths read to no better than their
    /// points' rounding over its radius, weighs next to nothing.
    fn reference(&mut self, face: &ConeFace<'_, T>) {
        let anchors = self.height * self.cos_a + self.rho * self.sin_a;
        if face.holds_apex {
            self.level = -anchors;
            self.radius = T::zero();
            return;
        }
        let least = face.edges.iter().fold(None, |least: Option<T>, (edge, _)| {
            let slant = match edge.carrier {
                Curve3::Circle(circle) => self.rim_slant(centre_of(circle), circle.radius()),
                Curve3::Ellipse(_) => {
                    let of = |p| {
                        let (x, x_across) = self.past_anchor(p);
                        self.slant_of(x, x_across).0
                    };
                    of(edge.p0()).min(of(edge.p1()))
                }
                _ => return least,
            };
            Some(least.map_or(slant, |l| l.min(slant)))
        });
        self.level = least.unwrap_or_else(T::zero);
        self.radius = (anchors + self.level) * self.sin_a;
    }
}

/// A circle's centre.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn centre_of<T: Real>(circle: geom::Circle<T>) -> Point3<T> {
    circle.frame().origin()
}

/// **The shape term and the signed area of a cone face** (module docs).
/// `None` for a boundary with no curved edge, which bounds no area.
pub(super) fn shape_and_area<T: Decide>(face: &ConeFace<'_, T>) -> Option<ShapeAndArea<T>> {
    let (pt, arr) = (|p: Point3<T>| [p.x, p.y, p.z], |v: Vec3<T>| [v.x, v.y, v.z]);
    let anchor = face.anchor;
    let foot = T::cone_foot(
        pt(anchor.lever),
        arr(anchor.offset),
        pt(face.apex),
        arr(face.axis),
        face.half_angle,
    );
    let (sin_a, cos_a) = face.half_angle.sin_cos();
    let k = face.axis * face.nappe;
    let [rx, ry, rz] = foot.radial;
    let radial = Vec3::new(rx, ry, rz);
    let rho = radial.norm();
    let height = foot.height * face.nappe;
    // An anchor on the axis has no azimuth and its face reads the near
    // form; the far one is still evaluated, at a direction the face has.
    let first = face
        .edges
        .iter()
        .find(|(e, _)| e.carrier.is_curved())
        .map(|(e, _)| e.p0() - face.apex)?;
    let along = pick(rho, first - k * first.dot(k), radial);
    let e = along.normalize();
    let zero = T::zero();
    let mut frame = Frame {
        k,
        e,
        t: k.cross(e),
        sin_a,
        cos_a,
        radial,
        rho,
        height,
        stand: foot.offset,
        anchor,
        level: zero,
        radius: zero,
    };
    frame.reference(face);
    // Green's sums run clockwise about the outward normal.
    let (area, bend) = face
        .edges
        .iter()
        .fold((zero, zero), |(area, bend), (edge, du)| {
            let turn = *du * face.nappe;
            let (a, b) = match edge.carrier {
                Curve3::Circle(circle) => rim(&frame, edge, circle, turn),
                Curve3::Ellipse(_) => ellipse(&frame, face, edge, turn),
                _ => (zero, zero),
            };
            (area - a, bend - b)
        });
    let normal = e * cos_a - k * sin_a;
    let far = (rho - foot.offset * cos_a) * bend - foot.offset * face.va.dot(normal);
    let near = height * sin_a * area - radial.dot(face.va);
    let across = rho * cos_a;
    Some(ShapeAndArea {
        shape: (across + across - height * sin_a).select_le_zero(near, far),
        area,
    })
}

/// **`Δu − Δsin u` of an edge**, `u` its azimuth about `k` from `e`, off
/// its traversal ends' offsets `from` and `to` from a point of the axis
/// and its turn `du`: `g(u₁) − g(u₀)`, `g(t) = t − sin t`
/// ([`Real::less_sin`]), where both ends stand on `e`'s side of the axis
/// and it turns under a half, so that a thin face's cube of the turn is
/// no cancellation; elsewhere as written, `sin u` read off the ends'
/// arms, where nothing cancels. Read the other way, its exact negative.
pub(super) fn turn_less_sine<T: Decide>(
    k: Vec3<T>,
    e: Vec3<T>,
    (from, to): (Vec3<T>, Vec3<T>),
    du: T,
) -> T {
    let (c0, s0) = turn_arms(k, e, from);
    let (c1, s1) = turn_arms(k, e, to);
    let sin = |c: T, s: T| s / (c.powi(2) + s.powi(2)).sqrt();
    let front = c0.min(c1).min(T::pi() - du.abs());
    // atan2: turn — each end arm's angle from `e`, atan2(cross, dot)
    let ahead = s1.atan2(c1).less_sin() - s0.atan2(c0).less_sin();
    let past = du - (sin(c1, s1) - sin(c0, s0));
    front.select_le_zero(past, ahead)
}

/// A rim's part of the two Green sums (module docs): it holds one slant.
fn rim<T: Decide>(frame: &Frame<T>, edge: &LoopEdge<T>, circle: geom::Circle<T>, du: T) -> (T, T) {
    let centre = centre_of(circle);
    let level = frame.half_square(frame.rim_slant(centre, circle.radius()));
    let (from, to) = edge.traversal_ends();
    let less = turn_less_sine(frame.k, frame.e, (from - centre, to - centre), du);
    (level * du, frame.cos_a * level * less)
}

/// An ellipse arc's part of the two Green sums, in its traversal: far
/// from the apex by the quadrature, near it by the closed form, chosen
/// by whether the quadrature's bound is proved ([`ellipse_far`]).
fn ellipse<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    edge: &LoopEdge<T>,
    du: T,
) -> (T, T) {
    let sense = if edge.forward { T::one() } else { -T::one() };
    let near = ellipse_near(frame, face, edge, du * sense);
    let far = ellipse_far(frame, edge);
    let by = far.proved;
    (
        by.select_le_zero(near.0, far.area) * sense,
        by.select_le_zero(near.1, far.bend) * sense,
    )
}

/// **An ellipse arc's closed form**, in its stored sense: with `F⃗` the
/// vector area of its fan about the apex, the generators to its ends
/// closing it, `∫½ sin α·v² du = F⃗·k/sin α` and
/// `∫½ sin α·v²·cos u du = −F⃗·e/cos α`; the reference slant's part is a
/// rim's.
fn ellipse_near<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    edge: &LoopEdge<T>,
    du: T,
) -> (T, T) {
    let (p0, p1) = (edge.p0(), edge.p1());
    // Its carrier alone, run with its parameter.
    let bare = LoopEdge {
        forward: true,
        vertices: None,
        ..edge.clone()
    };
    let Ok(fan) = loop_vector_area(core::slice::from_ref(&bare), face.apex) else {
        unreachable!("an ellipse arc has a closed-form vector area")
    };
    let less = turn_less_sine(frame.k, frame.e, (p0 - face.apex, p1 - face.apex), du);
    let half_square = frame.radius.powi(2) * T::from_f64(0.5);
    let along = fan.dot(frame.k);
    (
        (along - half_square * du) / frame.sin_a,
        (along - half_square * less) * frame.cos_a / frame.sin_a + fan.dot(frame.e),
    )
}

/// What the quadrature reads of an ellipse arc, in its stored sense.
struct Far<T> {
    area: T,
    bend: T,
    /// Positive where the bound on the rule's truncation is proved.
    proved: T,
}

/// The positive nodes and their weights of the ten-point Gauss–Legendre
/// rule on `[−1, 1]`, each the nearest `f64`.
const RULE: [(Lit, Lit); 5] = [
    (
        lit!(0.973_906_528_517_171_7),
        lit!(0.066_671_344_308_688_14),
    ),
    (lit!(0.865_063_366_688_984_5), lit!(0.149_451_349_150_580_6)),
    (
        lit!(0.679_409_568_299_024_4),
        lit!(0.219_086_362_515_982_04),
    ),
    (
        lit!(0.433_395_394_129_247_2),
        lit!(0.269_266_719_309_996_35),
    ),
    (
        lit!(0.148_874_338_981_631_22),
        lit!(0.295_524_224_714_752_87),
    ),
];

/// The equal pieces of its parameter an arc is read in.
const PIECES: u16 = 8;

/// How far past a piece, in its half-widths about its middle, the
/// integrand is bounded.
const REACH: f64 = 4.0;

/// **What the rule can leave out of a piece**, over the piece's
/// half-width `H` times the most `M` the integrand reads in the disc of
/// radius `4H` about its middle ([`ellipse_far`]):
///
/// - *truncation*: the disc holds the Bernstein ellipse of the piece with
///   semi-axis sum `r = 4 + √15`, so the integrand's `j`th Chebyshev
///   coefficient is at most `2M·r⁻ʲ`; the rule is exact through degree
///   19, and on each even `Tⱼ` past it the integral and the rule are at
///   most `2/(j² − 1)` and `2`, so it misses by at most
///   `4.02·M·r⁻²⁰/(1 − r⁻²)`, under `5e-18·M`;
/// - *the nodes' rounding*: each at most `2⁻⁵⁴` of a half-width off,
///   where the integrand's slope is at most `M/3` per half-width, under
///   `4e-17·M`;
/// - *the weights' rounding*: at most `2⁻⁵⁴` of each, under `2e-16·M`
///   summed over the ten.
///
/// Together under `2⁻⁵¹`.
const LEFT_OUT: f64 = 4.440_892_098_500_626e-16;

/// **An ellipse arc read by quadrature**: `∫½ sin α·(v² − vᵣ²) du` and the
/// same with `cos α·(1 − cos u)` beside it, in its stored sense, by the
/// ten-point Gauss–Legendre rule on each of [`PIECES`] equal pieces.
///
/// The integrand is read off the arc's own point at each node, as the
/// point stands from the anchor: its slant past the anchor's
/// ([`Frame::slant`]), its azimuth's rate `u′ = k·(q × q′)/|q|²`, `q` its
/// offset across the axis, and `1 − cos u` as `η²/(|q|·(|q| + ξ))` on the
/// anchor's side of the axis, `(ξ, η)` its coordinates along and across
/// the anchor's direction. None is a difference of terms at the apex's
/// distance.
///
/// **Its bound** ([`LEFT_OUT`]) needs the most the integrand reads in a
/// complex disc about each piece's middle `m`. There the arc is
/// `q(φ) = c + a·cos φ + b·sin φ`, `φ = t − m`, `a = −C″(m)`, `b =
/// C′(m)`, `c` what is left of the point at `m`, and on `|φ| ≤ R`,
/// `|sin φ| ≤ sinh R` and `|1 − cos φ| ≤ cosh R − 1`. So the integrand's
/// only divisor, `|q|² = |q(m)|² + 2c·b sin φ − 2c·a(1 − cos φ) +
/// (|b|² − |a|²)sin²φ + 2a·b sin φ cos φ`, moves by no more than those
/// coefficients allow, and where that is under three quarters of itself on
/// every piece the bound is proved. It is not where the arc's distance
/// from the apex varies by as much as itself, and there the closed form
/// cancels nothing.
///
/// The bound widens each sum at an enclosure ([`Real::left_out`]).
fn ellipse_far<T: Decide>(frame: &Frame<T>, edge: &LoopEdge<T>) -> Far<T> {
    let (k, half) = (frame.k, T::from_f64(0.5));
    let across = |v: Vec3<T>| v - k * v.dot(k);
    let step = (edge.t1 - edge.t0) / T::integer(PIECES);
    let h = step * half;
    // `sinh R ≤ 3R/2` and `cosh R − 1 ≤ 5R²/8` for `R ≤ 1.6`, which a
    // conic's span, at most a turn, keeps to with a margin.
    let reach = h * T::from_f64(REACH);
    let sinh = reach * T::from_f64(1.5);
    let cosh_less = reach.powi(2) * T::from_f64(0.625);

    let (mut area, mut bend) = (T::zero(), T::zero());
    let (mut area_left, mut bend_left) = (T::zero(), T::zero());
    let mut proved = T::one();
    // At `t`: the point past the anchor, its offset across the axis, its
    // distance from the axis, and its slant past the anchor's.
    let at = |t: T| {
        let (x, x_across) = frame.past_anchor(edge.carrier.eval(t));
        let (slant, rho) = frame.slant_of(x, x_across);
        (x, frame.radial + x_across, rho, slant)
    };
    for i in 0..PIECES {
        let mid = edge.t0 + step * (T::integer(i) + half);
        for (node, weight) in RULE {
            let (node, weight) = (T::lit(node), T::lit(weight));
            for node in [-node, node] {
                let t = mid + h * node;
                let (x, q, rho, w) = at(t);
                let rate = q.cross(edge.carrier.deriv(t)).dot(k) / rho.powi(2);
                let (xi, eta) = (q.dot(frame.e), x.dot(frame.t));
                let less_cos =
                    xi.select_le_zero(T::one() - xi / rho, eta.powi(2) / (rho * (rho + xi)));
                let term = frame.half_square(w) * rate * weight;
                area = area + term;
                bend = bend + term * less_cos;
            }
        }

        // The most the integrand reads in the disc.
        let (_, q, rho, w) = at(mid);
        let (rate, bow) = (edge.carrier.deriv(mid), edge.carrier.deriv2(mid));
        let (a, b) = (-across(bow), across(rate));
        let c = q - a;
        let two = T::integer(2);
        let moves = two * c.dot(b).abs() * sinh
            + two * c.dot(a).abs() * cosh_less
            + (b.norm_squared() - a.norm_squared()).abs() * sinh.powi(2)
            + two * a.dot(b).abs() * sinh * (T::one() + cosh_less);
        let square = rho.powi(2);
        let least = square - moves;
        proved = proved.min(T::one() - moves / (square * T::from_f64(0.75)));
        let rise_moves = rate.dot(k).abs() * sinh + bow.dot(k).abs() * cosh_less;
        let w_most = (w - frame.level).abs()
            + frame.steep(rise_moves / frame.cos_a, moves / (rho * frame.sin_a));
        let level = w_most * (frame.radius + frame.sin_a * w_most * half);
        let swept = q.cross(b).dot(k).abs()
            + c.cross(b).dot(k).abs() * cosh_less
            + c.cross(a).dot(k).abs() * sinh;
        let most = level * swept / least;
        let far_side = rho + b.norm() * sinh + a.norm() * cosh_less;
        area_left = area_left + most;
        bend_left = bend_left + most * (T::one() + far_side / least.abs().sqrt());
    }
    let left = h * T::from_f64(LEFT_OUT);
    Far {
        area: area * h + (left * area_left).left_out(),
        bend: (bend * h + (left * bend_left).left_out()) * frame.cos_a,
        proved,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use core::f64::consts::PI;

    /// The cone of half angle `alpha` about `z` with its apex at the
    /// origin, an anchor on it at slant `v` and azimuth 0, and the ellipse
    /// a plane leaning by `slope` cuts from it there, over `span` of its
    /// parameter either way from the anchor.
    fn cut(alpha: f64, v: f64, slope: f64, span: f64) -> (Vec3<f64>, LoopEdge<f64>) {
        let (s, c) = Real::sin_cos(alpha);
        let (r, z, tan) = (v * s, v * c, s / c);
        let flat = 1.0 - (tan * slope).powi(2);
        let radius = r * (1.0 - tan * slope);
        let (along, across) = (radius / flat, radius / flat.sqrt());
        let lean = (1.0 + slope * slope).sqrt();
        let centre = tan * slope * along;
        let carrier = Curve3::ellipse(
            Point3::new(centre, 0.0, z + slope * (centre - r)),
            Vec3::new(-slope, 0.0, 1.0) / lean,
            geom_core::Size::fixture(along * lean),
            geom_core::Size::fixture(across),
            Vec3::new(1.0, 0.0, slope) / lean,
        )
        .unwrap();
        (
            Vec3::new(r, 0.0, z),
            LoopEdge::hand_built(carrier, -span, span, true, 0, 1),
        )
    }

    fn face(alpha: f64, anchor: Vec3<f64>) -> ConeFace<'static, f64> {
        ConeFace {
            apex: Point3::origin(),
            axis: Vec3::unit_z(),
            half_angle: alpha,
            nappe: 1.0,
            anchor: FaceAnchor {
                lever: Point3::origin() + anchor,
                offset: Vec3::zero(),
            },
            edges: Vec::new(),
            holds_apex: false,
            va: Vec3::zero(),
        }
    }

    fn frame(face: &ConeFace<'_, f64>) -> Frame<f64> {
        let (sin_a, cos_a) = Real::sin_cos(face.half_angle);
        let at = face.anchor.lever - face.apex;
        Frame {
            k: Vec3::unit_z(),
            e: Vec3::unit_x(),
            t: Vec3::unit_y(),
            sin_a,
            cos_a,
            radial: Vec3::new(at.x, 0.0, 0.0),
            rho: at.x,
            height: at.z,
            stand: 0.0,
            anchor: face.anchor,
            level: 0.0,
            radius: at.x,
        }
    }

    /// The turn of an arc of [`cut`] about the axis.
    fn turn(arc: &LoopEdge<f64>, span: f64) -> f64 {
        let at = |t: f64| {
            let p = arc.carrier.eval(t);
            Real::atan2(p.y, p.x)
        };
        if span < PI {
            at(span) - at(-span)
        } else {
            2.0 * PI
        }
    }

    /// **An ellipse arc's quadrature is its closed form** wherever its
    /// bound is proved and the apex near enough for the closed form to
    /// keep its digits: within a few ulps of the arc's own terms, over
    /// short arcs and whole turns, on steep cones and flat ones. And the
    /// bound is proved for a plane that leans little against its cone.
    #[test]
    fn an_ellipse_arcs_two_readings_agree() {
        let mut read = 0;
        for alpha in [0.05, 0.4, 0.785, 0.79, 1.1, 1.4] {
            for steepness in [0.01, 0.05, 0.12, 0.6, 0.9] {
                for span in [0.01, 0.4, 1.5, PI] {
                    let (at, arc) = cut(alpha, 1.0, steepness / Real::tan(alpha), span);
                    let face = face(alpha, at);
                    let frame = frame(&face);
                    let far = ellipse_far(&frame, &arc);
                    let what = format!("α {alpha}, steepness {steepness}, span {span}");
                    if far.proved <= 0.0 {
                        assert!(steepness > 0.1, "{what}: the bound is not proved");
                        continue;
                    }
                    read += 1;
                    let near = ellipse_near(&frame, &face, &arc, turn(&arc, span));
                    let size = Real::sin(alpha) * span;
                    for (name, near, far) in
                        [("area", near.0, far.area), ("bend", near.1, far.bend)]
                    {
                        assert!(
                            (near - far).abs() <= 32.0 * f64::EPSILON * size,
                            "{what}: {name} {far:e} against its closed form {near:e}"
                        );
                    }
                }
            }
        }
        assert!(read > 40, "the quadrature reads {read} arcs");
    }

    /// **An arc that runs most of the way to the apex is read by its
    /// closed form**, where eight pieces miss: each agrees with the
    /// quadrature of its five hundred parts, and one read by eight does
    /// not.
    #[test]
    fn an_arc_close_to_the_apex_reads_its_closed_form() {
        let mut missed = 0.0_f64;
        for alpha in [0.05, 0.4, 0.785, 0.79, 1.1, 1.4] {
            for steepness in [0.9, 0.99, 0.999] {
                let (at, arc) = cut(alpha, 1.0, -steepness / Real::tan(alpha), PI);
                let face = face(alpha, at);
                let frame = frame(&face);
                let what = format!("α {alpha}, steepness {steepness}");
                let whole = ellipse_far(&frame, &arc);
                assert!(whole.proved <= 0.0, "{what}: the bound is proved");
                let (mut area, mut bend) = (0.0, 0.0);
                let step = 2.0 * PI / 500.0;
                for i in 0..500 {
                    let t0 = -PI + step * f64::from(i);
                    let part = LoopEdge::hand_built(arc.carrier.clone(), t0, t0 + step, true, 0, 1);
                    let part = ellipse_far(&frame, &part);
                    (area, bend) = (area + part.area, bend + part.bend);
                }
                let read = ellipse(&frame, &face, &arc, 2.0 * PI);
                let size = area.abs();
                for (name, read, parts) in [("area", read.0, area), ("bend", read.1, bend)] {
                    assert!(
                        (read - parts).abs() <= 256.0 * f64::EPSILON * size,
                        "{what}: {name} {read:e} against its parts' {parts:e}"
                    );
                }
                missed = missed.max((whole.area - area).abs() / size);
            }
        }
        assert!(missed > 1e-8, "eight pieces miss by {missed:e}");
    }
}
