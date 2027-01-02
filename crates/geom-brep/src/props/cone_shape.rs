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
//! vanishes with the half angle but an ellipse's closed form, below. It is
//! counted from a stored centre of the boundary ([`Frame::slant`]), so the
//! anchor's own rounding is no part of it.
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
//!   more than a digit to the apex. It divides the fan's axial part
//!   by `sin α`, which a needle's cut loses digits to
//!   (`work/nearpoint/a-needles-oblique-cut-reads-its-area-over-the-half-angles-sine.md`).

use geom::Curve3;
use geom_core::{Decide, Lit, Point3, Real, RestsOn, Vec3, lit};

use super::closure::{pick, turn_less_sine};
use super::{FaceAnchor, LoopEdge, loop_vector_area};

/// What a cone face's shape term and area are read from, once its loops
/// are decided to bound it.
pub(super) struct ConeFace<'a, T: Real> {
    pub(super) apex: Point3<T>,
    /// The stored axis.
    pub(super) axis: Vec3<T>,
    pub(super) slope: geom::ConeSlope<T>,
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

/// The nappe's frame at the anchor, and the slant every edge is read
/// against.
struct Frame<T: Real> {
    apex: Point3<T>,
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
    /// The anchor's height above the apex, along the nappe.
    height: T,
    /// The anchor's standing off the cone.
    stand: T,
    anchor: FaceAnchor<T>,
    /// The first rim's centre, or the first ellipse's on a face with no
    /// rim: the stored point the edges' slants are counted from.
    base: Point3<T>,
    /// Its height above the apex.
    base_height: T,
    /// The cone's radius there: the rim's own, or the cone's at that
    /// height.
    base_radius: T,
    /// The anchor's distance from the axis past [`Self::base_radius`].
    anchor_gap: T,
    /// The reference slant `vᵣ` less the base's, and `rᵣ = vᵣ·sin α`.
    level: T,
    radius: T,
}

fn arr<T: Real>(v: Vec3<T>) -> [T; 3] {
    [v.x, v.y, v.z]
}

fn pt<T: Real>(p: Point3<T>) -> [T; 3] {
    [p.x, p.y, p.z]
}

impl<T: Decide> Frame<T> {
    /// The frame of a face, `None` for a boundary with no curved edge.
    ///
    /// The anchor's foot is read twice, as itself and off the base's: the
    /// base is a stored point, so at an enclosure its foot is read from
    /// exact expansions ([`Real::cone_foot`]) where the anchor's, a mean
    /// of points off their carriers, reads the plain one at the apex's
    /// distance.
    fn of(face: &ConeFace<'_, T>) -> Option<Self> {
        let anchor = face.anchor;
        let curved = || face.edges.iter().map(|(e, _)| *e);
        let first = curved().find(|e| e.carrier.is_curved())?;
        let rim = curved().find_map(|e| match e.carrier {
            Curve3::Circle(circle) => Some((circle, e)),
            _ => None,
        });
        let base = centre_of(&rim.map_or(first, |(_, e)| e).carrier)?;

        let (sin_a, cos_a) = face.slope.sin_cos();
        let k = face.axis * face.nappe;
        let own = foot_of(face, anchor.lever, anchor.offset);
        let bases = foot_of(face, base, Vec3::zero());
        let past = (anchor.lever - base) + anchor.offset;
        let rise = past.dot(k);
        let radial = {
            let off = bases.radial + (past - k * rise);
            Vec3::new(
                T::meet_readings(own.radial.x, || off.x),
                T::meet_readings(own.radial.y, || off.y),
                T::meet_readings(own.radial.z, || off.z),
            )
        };
        let rho = radial.norm();
        let height = T::meet_readings(own.height, || bases.height + rise);
        let stand = T::meet_readings(own.stand, || rho * cos_a - height * sin_a);

        // An anchor on the axis has no azimuth and its face reads the near
        // form; the far one is still evaluated, at a direction the face has.
        let across = first.p0() - face.apex;
        let e = pick(rho, across - k * across.dot(k), radial).normalize();
        let (base_radius, anchor_gap) = match rim {
            Some((rim, _)) => (rim.radius(), rho - rim.radius()),
            None => {
                // `ρ − H·tan α`, `H` the centre's height: the anchor's
                // standing, and what its height past the centre's is worth.
                let tan = face.slope.get();
                (bases.height * tan, stand / cos_a + rise * tan)
            }
        };
        let mut frame = Self {
            apex: face.apex,
            base_height: bases.height,
            k,
            e,
            t: k.cross(e),
            sin_a,
            cos_a,
            radial,
            rho,
            height,
            stand,
            anchor,
            base,
            base_radius,
            anchor_gap,
            level: T::zero(),
            radius: T::zero(),
        };
        frame.reference(face)?;
        Some(frame)
    }

    /// Its first argument on a cone no flatter than 45°, else its second.
    /// Both are evaluated, so the caller spells each to be finite on every
    /// cone.
    fn steep(&self, steep: T, flat: T) -> T {
        (self.sin_a - self.cos_a).select_le_zero(steep, flat)
    }

    /// **A slant less the base's**, off its height `rise` above the base
    /// and its radius `gap` past the base's: by height on a cone no
    /// flatter than 45°, by radius on a flatter one. A stored edge stands
    /// off its cone by its record's rounding, so the two are two readings,
    /// and a face is read by this one: but an ellipse's closed form, which
    /// reads its own and at an enclosure holds this ([`ellipse_near`]).
    fn slant(&self, rise: T, gap: T) -> T {
        self.steep(rise / self.cos_a, gap / self.sin_a)
    }

    /// `½ sin α·(v² − vᵣ²)` for the slant `v` less the base's.
    fn half_square(&self, slant: T) -> T {
        let w = slant - self.level;
        w * (self.radius + self.sin_a * w * T::from_f64(0.5))
    }

    /// A rim's slant less the base's, off its circle's centre and radius.
    fn rim_slant(&self, centre: Point3<T>, radius: T) -> T {
        self.slant(self.rise(centre), radius - self.base_radius)
    }

    /// A stored centre's height above the base.
    fn rise(&self, centre: Point3<T>) -> T {
        T::difference_dot(pt(centre), pt(self.base), arr(self.k))
    }

    /// **The reference slant `vᵣ`** less the base's: the least a rim or
    /// an ellipse's end holds, or the apex's where the face's closure
    /// holds it. Every `v² − vᵣ²` is then of the face's own size, and a
    /// rim near the apex, whose azimuths read to no better than their
    /// points' rounding over its radius, weighs next to nothing.
    fn reference(&mut self, face: &ConeFace<'_, T>) -> Option<()> {
        let bases = self.slant(self.base_height, self.base_radius);
        if face.holds_apex {
            self.level = -bases;
            return Some(());
        }
        let slants =
            face.edges
                .iter()
                .filter_map(|(edge, _)| match edge.carrier {
                    Curve3::Circle(circle) => centre_of(&edge.carrier)
                        .map(|centre| self.rim_slant(centre, circle.radius())),
                    Curve3::Ellipse(_) => Arc::of(self, face, edge)
                        .map(|arc| arc.at(self, edge.t0).slant.min(arc.at(self, edge.t1).slant)),
                    _ => None,
                });
        self.level = slants.reduce(T::min)?;
        self.radius = (bases + self.level) * self.sin_a;
        Some(())
    }
}

/// A point's foot on the cone, along the face's nappe.
struct Foot<T: Real> {
    radial: Vec3<T>,
    height: T,
    stand: T,
}

/// The foot of `at + by` ([`geom::ConeSlope::foot`]). The door reads the
/// standing off the generator on the point's own side of the apex, and
/// here it is off the one on the face's nappe, which a point rounded past
/// the apex stands on the other side of.
fn foot_of<T: Decide>(face: &ConeFace<'_, T>, at: Point3<T>, by: Vec3<T>) -> Foot<T> {
    let foot = face
        .slope
        .foot((pt(at), arr(by)), pt(face.apex), arr(face.axis));
    let height = foot.height * face.nappe;
    let past = height.select_le_zero(height * face.slope.sin() * T::integer(2), T::zero());
    let [x, y, z] = foot.radial;
    Foot {
        radial: Vec3::new(x, y, z),
        height,
        stand: foot.offset - past,
    }
}

/// **An ellipse arc against a frame**: its stored centre's height above
/// the base, its offset across the axis, and its place past the anchor. A
/// point of it is the centre less its second derivative, so its height
/// and its offset are read off the stored record with neither the anchor
/// nor the point's own place in them.
struct Arc<'a, T: Real> {
    edge: &'a LoopEdge<T>,
    rise: T,
    radial: Vec3<T>,
    past: Vec3<T>,
}

/// A point of an [`Arc`]: its offset across the axis, that offset's
/// length and its part square to the anchor's direction, and its slant
/// less the base's.
struct ArcPoint<T: Real> {
    sideways: T,
    across: Vec3<T>,
    rho: T,
    slant: T,
}

impl<'a, T: Decide> Arc<'a, T> {
    fn of(frame: &Frame<T>, face: &ConeFace<'_, T>, edge: &'a LoopEdge<T>) -> Option<Self> {
        let centre = centre_of(&edge.carrier)?;
        Some(Self {
            edge,
            rise: frame.rise(centre),
            radial: foot_of(face, centre, Vec3::zero()).radial,
            past: (centre - frame.anchor.lever) - frame.anchor.offset,
        })
    }

    fn at(&self, frame: &Frame<T>, t: T) -> ArcPoint<T> {
        let inward = self.edge.carrier.deriv2(t);
        let along = inward.dot(frame.k);
        let across = self.radial - (inward - frame.k * along);
        let rho = across.norm();
        let past = self.past - inward;
        let past_across = past - frame.k * past.dot(frame.k);
        let gap = T::meet_readings(
            past_across.dot(frame.radial + across) / (rho + frame.rho) + frame.anchor_gap,
            || rho - frame.base_radius,
        );
        ArcPoint {
            sideways: across.dot(frame.t),
            across,
            rho,
            slant: frame.slant(self.rise - along, gap),
        }
    }
}

/// A conic's stored centre.
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, which it stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn centre_of<T: Real>(conic: &Curve3<T>) -> Option<Point3<T>> {
    match conic {
        Curve3::Circle(circle) => Some(circle.frame().origin()),
        Curve3::Ellipse(ellipse) => Some(ellipse.frame().origin()),
        _ => None,
    }
}

/// **The shape term and the signed area of a cone face** (module docs).
/// `None` for a boundary with no curved edge, which bounds no area.
pub(super) fn shape_and_area<T: Decide>(face: &ConeFace<'_, T>) -> Option<ShapeAndArea<T>> {
    let frame = Frame::of(face)?;
    let zero = T::zero();
    // Green's sums run clockwise about the outward normal.
    let (area, bend) = face
        .edges
        .iter()
        .fold((zero, zero), |(area, bend), (edge, du)| {
            let turn = *du * face.nappe;
            let (a, b) = match edge.carrier {
                Curve3::Circle(circle) => rim(&frame, edge, circle.radius(), turn),
                Curve3::Ellipse(_) => ellipse(&frame, face, edge, turn),
                _ => (zero, zero),
            };
            (area - a, bend - b)
        });
    let normal = frame.e * frame.cos_a - frame.k * frame.sin_a;
    let far = (frame.rho - frame.stand * frame.cos_a) * bend - frame.stand * face.va.dot(normal);
    let near = frame.height * frame.sin_a * area - frame.radial.dot(face.va);
    let across = frame.rho * frame.cos_a;
    Some(ShapeAndArea {
        shape: (across + across - frame.height * frame.sin_a).select_le_zero(near, far),
        area,
    })
}

/// A rim's part of the two Green sums (module docs): it holds one slant.
fn rim<T: Decide>(frame: &Frame<T>, edge: &LoopEdge<T>, radius: T, du: T) -> (T, T) {
    let Some(centre) = centre_of(&edge.carrier) else {
        unreachable!("a rim is a circle")
    };
    let level = frame.half_square(frame.rim_slant(centre, radius));
    let (from, to) = edge.traversal_ends();
    let less = turn_less_sine(frame.k, frame.e, (from - centre, to - centre), du);
    (level * du, frame.cos_a * level * less)
}

/// An ellipse arc's part of the two Green sums, in its traversal: by the
/// quadrature wherever its bound is proved ([`ellipse_far`]), and by the
/// closed form elsewhere. The two read one real, the arc's by
/// [`Frame::slant`]: the quadrature reads it, and the closed form encloses
/// it.
fn ellipse<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    edge: &LoopEdge<T>,
    du: T,
) -> (T, T) {
    let sense = if edge.forward { T::one() } else { -T::one() };
    let rests = || arc_rests(frame, face, edge, du);
    let near = ellipse_near(frame, face, edge, du * sense);
    let far = ellipse_far(frame, face, edge);
    let by = far.proved;
    (
        by.select_le_zero(near.0, far.area + far.area_left.left_out(rests)) * sense,
        by.select_le_zero(near.1, far.bend + far.bend_left.left_out(rests)) * sense,
    )
}

/// **What an ellipse arc's two remainders rest on**, none of it bounded, so
/// where any of it moves an enclosure of either's rate is the whole line.
///
/// *Not yet* bounded
/// (`work/nearpoint/a-cones-ellipse-arc-has-no-rate-in-a-duals-enclosure.md`).
/// The closed form's stands off the face's own slant at once where a number
/// lifts the arc off its cone, as it is off by nothing. The quadrature's is
/// its rounding's size, and its rate wants the integrand's own over the disc.
///
/// The list is whole: the two read the cone, the anchor, the arc's carrier
/// and span, the turn, and what the frame takes from the face's other edges,
/// which is its direction, its base and its reference slant.
fn arc_rests<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    edge: &LoopEdge<T>,
    du: T,
) -> RestsOn<T> {
    let point = |p: Point3<T>| RestsOn::unbounded([p.x, p.y, p.z]);
    let along = |v: Vec3<T>| RestsOn::unbounded([v.x, v.y, v.z]);
    let zero = T::zero();
    let rests = RestsOn::unbounded([
        face.slope.get(),
        face.nappe,
        edge.t0,
        edge.t1,
        du,
        frame.base_radius,
        frame.level,
        frame.radius,
    ]);
    [
        face.apex,
        face.anchor.lever,
        frame.base,
        edge.carrier.eval(zero),
    ]
    .into_iter()
    .map(point)
    .chain(
        [
            face.axis,
            face.anchor.offset,
            frame.e,
            edge.carrier.deriv(zero),
            edge.carrier.deriv2(zero),
        ]
        .map(along),
    )
    .fold(rests, RestsOn::and)
}

/// **An ellipse arc's closed form**, in its stored sense: with `F⃗` the
/// vector area of its fan about the apex, the generators to its ends
/// closing it, `∫½ sin α·v² du = F⃗·k/sin α` and
/// `∫½ sin α·v²·cos u du = −F⃗·e/cos α`; the reference slant's part is a
/// rim's. An enclosure reads `F⃗·k` off the arc's parts across the axis
/// too, whose size the half angle's sine is, so the division by it
/// magnifies only what the ellipse's length puts into their rounding.
///
/// Those hold of an arc on the cone. A stored one stands off it by its
/// record's rounding, and there `F⃗·k` reads the slant by radius and
/// `F⃗·e` by both, where the face reads it by [`Frame::slant`]. So each is
/// enclosed with the most the two can part by ([`Real::left_out`]). With
/// `z` a point's height and `ρ` its distance from the axis,
/// `G = ρ²cos²α − z²sin²α` is a trigonometric polynomial of the
/// parameter, zero on the cone, and `Ĝ`, the sum of its coefficients'
/// sizes, is over `|G|`. With `m` how far the whole ellipse reaches below
/// the apex's height, which only rounding makes positive, and
/// `W = √Ĝ + 2m sin α`, the point's own offset `w = ρ − z tan α` from the
/// cone has `|w| ≤ W/cos α` everywhere, and `K = W²` is over
/// `|z·w|·sin α cos α` and `|ρ·w|·cos²α`: each is `|G|` over a sum of the
/// two terms it factors into, one of which it cancels. Then
///
/// - by height, `½ sin α·v²` parts from the fan's by `G/(2 sin α cos²α)`,
///   and `½ sin α cos α·v²·cos u` by at most `K/(2 sin α cos α)` for each
///   of `F⃗·k` and `F⃗·e`, by radius for the second alone;
/// - `F⃗·e` carries besides `½∫sin u·(z dρ − ρ dz)`, which by parts is
///   `½[z·w·sin u] − ½∫z·w·cos u du − ∫w·sin u dz`. The first two are at
///   most `K/(sin α cos α)` and half that a unit of turn. In the last `z`
///   covers its range at most twice, and `|w|` is under `W/cos α` below
///   any height `z*` and `K/(z sin α cos α)` above it, so it is at most
///   `2W(z* − z₀)/cos α + 2K·ln(Z/z*)/(sin α cos α)`, `z₀` under the
///   arc's least `z` and `Z` over its greatest. `z*` is `z₀`, or a small
///   share of `Z` where that is more ([`NEAR_APEX`]).
///
/// None divides by the ellipse's least distance from the apex, so an arc
/// whose carrier all but passes through it is held as tightly. The turn is
/// the arc's where the ellipse is proved to clear the axis, since it then
/// runs one way about it, and otherwise the whole turn that a convex curve
/// is under from anywhere.
fn ellipse_near<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    edge: &LoopEdge<T>,
    du: T,
) -> (T, T) {
    let (p0, p1) = (edge.p0(), edge.p1());
    let (k, sin_a, cos_a) = (frame.k, frame.sin_a, frame.cos_a);
    // Its carrier alone, run with its parameter.
    let bare = LoopEdge {
        forward: true,
        vertices: None,
        ..edge.clone()
    };
    let (Ok(fan), Some(centre)) = (
        loop_vector_area(core::slice::from_ref(&bare), frame.apex),
        centre_of(&edge.carrier),
    ) else {
        unreachable!("an ellipse arc has a centre and a closed-form vector area")
    };
    let less = turn_less_sine(k, frame.e, (p0 - frame.apex, p1 - frame.apex), du);
    let half = T::from_f64(0.5);
    let half_square = frame.radius.powi(2) * half;
    let span = edge.t1 - edge.t0;

    // The arc's harmonics, each split across the axis and along it.
    let split = |v: Vec3<T>| {
        let up = v.dot(k);
        (v - k * up, up)
    };
    let foot = foot_of(face, centre, Vec3::zero());
    let c = (foot.radial, foot.height);
    let a = split(-edge.carrier.deriv2(T::zero()));
    let b = split(edge.carrier.deriv(T::zero()));
    // `F⃗·k`, and off the parts across the axis alone.
    let along = T::meet_readings(fan.dot(k), || {
        let moved = split(edge.carrier.deriv2(edge.t0) - edge.carrier.deriv2(edge.t1)).0;
        (c.0.cross(moved).dot(k) + a.0.cross(b.0).dot(k) * span) * half
    });

    let off = |(x, xk): (Vec3<T>, T), (y, yk): (Vec3<T>, T)| {
        cos_a.powi(2) * x.dot(y) - sin_a.powi(2) * xk * yk
    };
    let (aa, bb) = (off(a, a), off(b, b));
    let two = T::integer(2);
    let gap = (off(c, c) + (aa + bb) * half).abs()
        + (off(c, a).abs() + off(c, b).abs()) * two
        + ((aa - bb) * half).abs()
        + off(a, b).abs();
    let (up, swing) = (c.1, (a.1.powi(2) + b.1.powi(2)).sqrt());
    let (low, most) = (up - swing, up + swing);
    let below = (-low).max(T::zero());
    let root = gap.sqrt();
    let off_cone = root + two * below * sin_a;
    let part = off_cone.powi(2) / (sin_a * cos_a);
    let turn = (low * sin_a - root).select_le_zero(two * T::pi(), du.abs());
    // `z₀` off the ends of equal pieces of the arc, between which `z` falls
    // by at most its bow's; `z*`; and `ln(Z/z*)`.
    let step = span / T::integer(PIECES);
    let ends = (0..=PIECES)
        .map(|i| (edge.t0 + step * T::integer(i)).sin_cos())
        .map(|(sin, cos)| up + a.1 * cos + b.1 * sin)
        .fold(most, T::min);
    let low = low.max(ends - swing * step.powi(2) * T::from_f64(0.125));
    let split = low.max(most * T::from_f64(NEAR_APEX));
    let log = ((most - split) / split).min(T::from_f64(NEAR_APEX_LOG));
    let rests = || arc_rests(frame, face, edge, du);
    let area_left = frame.steep(part * turn * half / cos_a, T::zero());
    let bend_left = frame.steep(part * turn, part * turn * half)
        + part * (T::one() + turn * half + two * log)
        + two * off_cone * (split - low) / cos_a;
    (
        (along - half_square * du) / sin_a + area_left.left_out(rests),
        (along - half_square * less) * cos_a / sin_a + fan.dot(frame.e) + bend_left.left_out(rests),
    )
}

/// The least share of an ellipse's greatest height that [`ellipse_near`]
/// splits its heights at: `2⁻²⁶`: a root of the unit roundoff, where the
/// two parts of its bound are of one size.
const NEAR_APEX: f64 = 1.490_116_119_384_765_6e-8;

/// Over `ln(1/`[`NEAR_APEX`]`)`, `18.02…`.
const NEAR_APEX_LOG: f64 = 18.1;

/// What the quadrature reads of an ellipse arc, in its stored sense.
struct Far<T> {
    area: T,
    bend: T,
    /// The most the rule leaves out of each ([`LEFT_OUT`]).
    area_left: T,
    bend_left: T,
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
// work-bound: unspendable — every piece is read, and how tight the arc's bound is turns on how many
const PIECES: u16 = 8;

/// How far past a piece, in its half-widths about its middle, the
/// integrand is bounded.
const REACH: f64 = 4.0;

/// **What the rule can leave out of a piece**, over the piece's
/// half-width `H` times the most `M` the integrand reads in the disc of
/// radius `ϱH`, `ϱ` = [`REACH`], about its middle ([`ellipse_far`]):
///
/// - *truncation*: the disc holds the Bernstein ellipse of the piece with
///   semi-axis sum `r = ϱ + √(ϱ² − 1)`, so the integrand's `j`th Chebyshev
///   coefficient is at most `2M·r⁻ʲ`; the rule is exact through degree
///   19, and on each even `Tⱼ` past it the integral and the rule are at
///   most `2/(j² − 1)` and `2`, so it misses by at most
///   `4.02·M·r⁻²⁰/(1 − r⁻²)`;
/// - *the nodes' rounding*: each at most `2⁻⁵⁴` of a half-width off,
///   where the integrand's slope is at most `M/(ϱ − 1)` per half-width;
/// - *the weights' rounding*: at most `2⁻⁵³` of each, which sum to 2.
///
/// `2⁻⁵¹`, which the three together are under.
const LEFT_OUT: f64 = 4.440_892_098_500_626e-16;

/// The most a disc's radius `R` may be for the bounds on `sin` and `cos`
/// over it: `sinh R ≤ 3R/2` and `cosh R − 1 ≤ 5R²/8`.
const REACH_MOST: f64 = 1.6;

// [`LEFT_OUT`]'s three parts at [`REACH`], with `r ≥ 2ϱ − 1/ϱ`; and a
// whole turn's pieces keep their discs under [`REACH_MOST`].
const _: () = {
    let r = 2.0 * REACH - 1.0 / REACH;
    let mut power = 1.0;
    let mut j = 0;
    while j < 20 {
        power /= r;
        j += 1;
    }
    let truncation = 4.02 * power * r / (r - 1.0 / r);
    // The rule's stored constants are each within a `2⁻⁵³` of their size.
    let stored = 1.0 / 9_007_199_254_740_992.0;
    assert!(truncation + stored / (REACH - 1.0) + 2.0 * stored <= LEFT_OUT);
    assert!(REACH * core::f64::consts::PI / PIECES as f64 <= REACH_MOST);
};

/// **An ellipse arc read by quadrature**: `∫½ sin α·(v² − vᵣ²) du` and the
/// same with `cos α·(1 − cos u)` beside it, in its stored sense, by the
/// ten-point Gauss–Legendre rule on each of [`PIECES`] equal pieces.
///
/// The integrand is read off the arc's own point at each node
/// ([`Arc::at`]): its slant past the base's ([`Frame::slant`]), its
/// azimuth's rate `u′ = k·(q × q′)/|q|²`, `q` its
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
/// every piece, and each disc's radius is under [`REACH_MOST`], the bound
/// is proved. The discs reach half a turn past a whole ellipse's pieces,
/// so that is where the arc's distance from the axis varies by some tenths
/// of itself: up to about a fifth over a long arc, and by more over a
/// short one, whose discs are small. Past it the closed form is no more
/// than a digit's cancellation from the apex.
///
/// The bound is stated beside each sum, and widens it at an enclosure
/// ([`ellipse`]).
fn ellipse_far<T: Decide>(frame: &Frame<T>, face: &ConeFace<'_, T>, edge: &LoopEdge<T>) -> Far<T> {
    let Some(arc) = Arc::of(frame, face, edge) else {
        unreachable!("an ellipse has a centre")
    };
    let (k, half) = (frame.k, T::from_f64(0.5));
    let across = |v: Vec3<T>| v - k * v.dot(k);
    let step = (edge.t1 - edge.t0) / T::integer(PIECES);
    let h = step * half;
    // `R`, and what bounds `sinh R` and `cosh R − 1` ([`REACH_MOST`]).
    let reach = h * T::from_f64(REACH);
    let sinh = reach * T::from_f64(1.5);
    let cosh_less = reach.powi(2) * T::from_f64(0.625);

    let (mut area, mut bend) = (T::zero(), T::zero());
    let (mut area_left, mut bend_left) = (T::zero(), T::zero());
    let mut proved = T::from_f64(REACH_MOST) - reach.abs();
    for i in 0..PIECES {
        let mid = edge.t0 + step * (T::integer(i) + half);
        for (node, weight) in RULE {
            let (node, weight) = (T::lit(node), T::lit(weight));
            for node in [-node, node] {
                let t = mid + h * node;
                let p = arc.at(frame, t);
                let rho = p.rho;
                let rate = p.across.cross(edge.carrier.deriv(t)).dot(k) / rho.powi(2);
                let (xi, eta) = (p.across.dot(frame.e), p.sideways);
                let less_cos =
                    xi.select_le_zero(T::one() - xi / rho, eta.powi(2) / (rho * (rho + xi)));
                let term = frame.half_square(p.slant) * rate * weight;
                area = area + term;
                bend = bend + term * less_cos;
            }
        }

        // The most the integrand reads in the disc.
        let ArcPoint {
            across: q,
            rho,
            slant: w,
            ..
        } = arc.at(frame, mid);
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
        area: area * h,
        bend: bend * h * frame.cos_a,
        area_left: left * area_left,
        bend_left: left * bend_left * frame.cos_a,
        proved,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use core::f64::consts::PI;
    use geom_core::Interval;
    use geom_core::test_support::RawEnds;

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

    /// The face on the cone of [`cut`] whose one curved edge is `arc`.
    fn face<T: Decide>(
        slope: geom::ConeSlope<T>,
        anchor: Vec3<T>,
        arc: &LoopEdge<T>,
    ) -> ConeFace<'_, T> {
        ConeFace {
            apex: Point3::origin(),
            axis: Vec3::unit_z(),
            slope,
            nappe: T::one(),
            anchor: FaceAnchor {
                lever: Point3::origin() + anchor,
                offset: Vec3::zero(),
            },
            edges: vec![(arc, T::zero())],
            holds_apex: false,
            va: Vec3::zero(),
        }
    }

    /// An anchor and an arc of [`cut`] as an enclosure reads them.
    fn enclosed(at: Vec3<f64>, arc: &LoopEdge<f64>) -> (Vec3<Interval>, LoopEdge<Interval>) {
        let [x, y, z] = [at.x, at.y, at.z].map(Interval::from_f64);
        (
            Vec3::new(x, y, z),
            geom_core::scalar_map::Reads::read_brackets(arc),
        )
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
                    let face = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
                    let frame = Frame::of(&face).unwrap();
                    let far = ellipse_far(&frame, &face, &arc);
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

    /// An arc's two Green sums, by the quadrature of its five hundred parts.
    fn in_parts(frame: &Frame<f64>, face: &ConeFace<'_, f64>, arc: &LoopEdge<f64>) -> (f64, f64) {
        let step = (arc.t1 - arc.t0) / 500.0;
        (0..500).fold((0.0, 0.0), |(area, bend), i| {
            let t0 = arc.t0 + step * f64::from(i);
            let part = LoopEdge::hand_built(arc.carrier.clone(), t0, t0 + step, true, 0, 1);
            let part = ellipse_far(frame, face, &part);
            (area + part.area, bend + part.bend)
        })
    }

    /// **An arc that runs most of the way to the apex is read by its
    /// closed form**, where eight pieces miss: each agrees with the
    /// quadrature of its five hundred parts, and one read by eight does
    /// not.
    #[test]
    fn an_arc_close_to_the_apex_reads_its_closed_form() {
        let mut missed = 0.0_f64;
        for alpha in [0.05, 0.785, 1.4] {
            for steepness in [0.9, 0.999] {
                let (at, arc) = cut(alpha, 1.0, -steepness / Real::tan(alpha), PI);
                let face = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
                let frame = Frame::of(&face).unwrap();
                let what = format!("α {alpha}, steepness {steepness}");
                let whole = ellipse_far(&frame, &face, &arc);
                assert!(whole.proved <= 0.0, "{what}: the bound is proved");
                let (area, bend) = in_parts(&frame, &face, &arc);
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

    /// A complex number, for [`the_bound_covers_the_disc_it_is_stated_over`].
    #[derive(Clone, Copy)]
    struct C(f64, f64);

    impl core::ops::Add for C {
        type Output = Self;
        fn add(self, o: Self) -> Self {
            Self(self.0 + o.0, self.1 + o.1)
        }
    }

    impl core::ops::Mul for C {
        type Output = Self;
        fn mul(self, o: Self) -> Self {
            Self(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
        }
    }

    impl C {
        fn times(self, x: f64) -> Self {
            Self(self.0 * x, self.1 * x)
        }

        fn norm(self) -> f64 {
            self.0.hypot(self.1)
        }

        fn inverse(self) -> Self {
            let n = self.0 * self.0 + self.1 * self.1;
            Self(self.0 / n, -self.1 / n)
        }

        fn sqrt(self) -> Self {
            let re = f64::midpoint(self.norm(), self.0).sqrt();
            Self(re, self.1 / (2.0 * re))
        }
    }

    /// **The bound covers what the integrand reads over the disc it is
    /// stated over**: four half-widths about each piece's middle, sampled
    /// on its edge (where an analytic integrand reads its most), times
    /// `2⁻⁵¹` and the half-width, for the area and for the bend. The
    /// integrands are formed here from the arc's harmonics, by none of the
    /// rule's code.
    #[test]
    fn the_bound_covers_the_disc_it_is_stated_over() {
        let mut read = 0;
        for alpha in [0.05, 0.4, 0.79, 1.4] {
            for (steepness, span) in [(0.01, PI), (0.1, PI), (0.1, 0.4), (0.6, 0.4), (0.6, 0.01)] {
                let (at, arc) = cut(alpha, 1.0, steepness / Real::tan(alpha), span);
                let face = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
                let frame = Frame::of(&face).unwrap();
                let far = ellipse_far(&frame, &face, &arc);
                if far.proved <= 0.0 {
                    continue;
                }
                read += 1;
                let (s, c) = Real::sin_cos(alpha);
                let least = arc.carrier.eval(-span).z.min(arc.carrier.eval(span).z);
                let half = span / 8.0;
                let (mut area, mut bend) = (0.0, 0.0);
                for i in 0..8 {
                    let mid = -span + half * f64::from(2 * i + 1);
                    let (p, b, a) = (
                        arc.carrier.eval(mid),
                        arc.carrier.deriv(mid),
                        -arc.carrier.deriv2(mid),
                    );
                    let (mut most, mut bent) = (0.0_f64, 0.0_f64);
                    for j in 0..64 {
                        let (sin, cos) = Real::sin_cos(PI * f64::from(j) / 32.0);
                        let (x, y) = (4.0 * half * cos, 4.0 * half * sin);
                        let ((sx, cx), (sy, cy)) = (Real::sin_cos(x), (y.sinh(), y.cosh()));
                        let (cosine, sine) = (C(cx * cy, -sx * sy), C(sx * cy, cx * sy));
                        let part = |p: f64, a: f64, b: f64| {
                            C(p - a, 0.0) + cosine.times(a) + sine.times(b)
                        };
                        let rate = |a: f64, b: f64| cosine.times(b) + sine.times(-a);
                        let (qx, qy) = (part(p.x, a.x, b.x), part(p.y, a.y, b.y));
                        let square = qx * qx + qy * qy;
                        let turn = qx * rate(a.y, b.y) + (qy * rate(a.x, b.x)).times(-1.0);
                        // The slant by height or by radius: one on the cone.
                        let v = part(p.z, a.z, b.z).times(1.0 / c);
                        let level = v * v + C(-(least / c).powi(2), 0.0);
                        let area = level.times(0.5 * s) * turn * square.inverse();
                        let less = C(1.0, 0.0) + (qx * square.sqrt().inverse()).times(-1.0);
                        most = most.max(area.norm());
                        bent = bent.max((area * less).times(c).norm());
                    }
                    area += half * most;
                    bend += half * bent;
                }
                let unit = 0.5_f64.powi(51);
                let what = format!("α {alpha}, steepness {steepness}, span {span}");
                for (name, stated, over) in [
                    ("area", far.area_left, area * unit),
                    ("bend", far.bend_left, bend * unit),
                ] {
                    assert!(
                        stated >= over * (1.0 - 1e-9),
                        "{what}: the {name} states {stated:e} left out, over {over:e}"
                    );
                }
            }
        }
        assert!(read > 14, "the quadrature reads {read} arcs");
    }

    /// **Where the rule's bound stops being proved**: for a whole turn,
    /// past the plane that takes the arc's distance from the axis 10.7%
    /// either way, on every cone alike. There the squared distance can
    /// move by three quarters of itself over a disc, which is the premise
    /// the bound's divisor stands on.
    #[test]
    fn the_quadrature_stops_where_its_divisor_is_no_longer_held() {
        for alpha in [0.05, 0.4, 1.1] {
            for (steepness, proved) in [(0.05, true), (0.107, true), (0.108, false), (0.3, false)] {
                let (at, arc) = cut(alpha, 1.0, steepness / Real::tan(alpha), PI);
                let face = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
                let frame = Frame::of(&face).unwrap();
                let far = ellipse_far(&frame, &face, &arc);
                assert_eq!(
                    far.proved > 0.0,
                    proved,
                    "α {alpha}, steepness {steepness}: {}",
                    far.proved
                );
            }
            // More than a turn, on discs the bounds on `sin` do not reach.
            let (at, arc) = cut(alpha, 1.0, 0.0, 1.3 * PI);
            let face = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
            let frame = Frame::of(&face).unwrap();
            assert!(ellipse_far(&frame, &face, &arc).proved <= 0.0, "α {alpha}");
        }
    }

    /// **The closed form encloses the slant the face reads** where the
    /// ellipse stands off the cone: one a millionth of a radian narrower
    /// or wider than the arc was cut from, by both readings of a slant.
    #[test]
    fn a_closed_form_encloses_an_arc_that_stands_off_its_cone() {
        for alpha in [0.05, 0.4, 0.77, 0.8, 1.4] {
            for off in [-1e-6, 1e-6] {
                for lean in [0.02, 0.6] {
                    let (at, arc) = cut(alpha, 1.0, lean / Real::tan(alpha), 0.4);
                    let stored = face(geom::ConeSlope::fixture_half_angle(alpha + off), at, &arc);
                    let far = ellipse_far(&Frame::of(&stored).unwrap(), &stored, &arc);
                    assert!(far.proved > 0.0, "α {alpha}: the quadrature reads it");

                    let (at, wide) = enclosed(at, &arc);
                    let held = face(
                        geom::ConeSlope::fixture_half_angle_at(alpha + off),
                        at,
                        &wide,
                    );
                    let du = Interval::from_f64(turn(&arc, 0.4));
                    let near = ellipse_near(&Frame::of(&held).unwrap(), &held, &wide, du);
                    for (name, near, far) in
                        [("area", near.0, far.area), ("bend", near.1, far.bend)]
                    {
                        assert!(
                            near.lo() <= far && far <= near.hi(),
                            "α {alpha} {off:+e}, steepness {lean}: {name} {near:?} misses {far:e}"
                        );
                    }
                }
            }
        }
    }

    /// **And where it runs down the cone and hardly turns**, a quarter turn
    /// from the anchor: the ellipse is stored a hundredth of a nanometre up
    /// or down its axis, so its offset from the cone is levered by its
    /// height and not by its turn, and is still small enough that the
    /// ellipse clears the axis.
    ///
    /// The two sums are integrated at 60 digits off the stored numbers, by
    /// the slant that [`Frame::slant`] reads. An `f64` sum of the arc's parts
    /// is no reference here: it is `4e-15` of itself off, past what the
    /// enclosure leaves about the area.
    #[test]
    fn a_closed_form_encloses_an_arc_that_runs_down_its_cone() {
        // The half angle, how far the ellipse is off, and the two sums.
        let poses: [(f64, f64, f64, f64); 8] = [
            (
                0.05,
                -1e-11,
                2.164_075_123_846_807e-4,
                2.140_410_737_374_254_2e-4,
            ),
            (
                0.05,
                1e-11,
                2.164_075_123_718_999_6e-4,
                2.140_410_737_248_293_2e-4,
            ),
            (
                0.4,
                -1e-11,
                1.686_163_575_063_369e-3,
                1.537_998_729_340_202_4e-3,
            ),
            (
                0.4,
                1e-11,
                1.686_163_574_955_387e-3,
                1.537_998_729_242_058_5e-3,
            ),
            (
                0.8,
                -1e-11,
                3.106_118_996_900_915_7e-3,
                2.143_068_067_330_268_2e-3,
            ),
            (
                0.8,
                1e-11,
                3.106_118_996_900_915_7e-3,
                2.143_068_067_330_268_2e-3,
            ),
            (
                1.4,
                -1e-11,
                4.266_952_167_328_101e-3,
                7.182_086_495_172_706e-4,
            ),
            (
                1.4,
                1e-11,
                4.266_952_167_328_101e-3,
                7.182_086_495_172_706e-4,
            ),
        ];
        for (alpha, off, area, bend) in poses {
            let (_, whole) = cut(alpha, 1.0, 0.9999 / Real::tan(alpha), PI);
            let arc = LoopEdge::hand_built(whole.carrier, 0.3, 2.6, true, 0, 1);
            let (s, c) = Real::sin_cos(alpha);
            let (at, wide) = enclosed(Vec3::new(0.0, s, c), &arc);
            let azimuth = |t: Interval| {
                let p = wide.carrier.eval(t);
                Real::atan2(p.y, p.x)
            };
            let du = azimuth(wide.t1) - azimuth(wide.t0);
            let mut held = face(geom::ConeSlope::fixture_half_angle_at(alpha), at, &wide);
            held.apex = Point3::new(Interval::zero(), Interval::zero(), Interval::from_f64(off));
            let frame = Frame::of(&held).unwrap();
            let near = ellipse_near(&frame, &held, &wide, du);
            for (name, near, sum) in [("area", near.0, area), ("bend", near.1, bend)] {
                // The sum is stated to the nearest `f64`.
                assert!(
                    near.lo() <= sum.next_up() && sum.next_down() <= near.hi(),
                    "α {alpha} {off:+e}: {name} {near:?} misses {sum:e}"
                );
            }
        }
    }

    /// **An enclosed arc is widened by what its rule leaves out**, in its
    /// area and in its bend.
    #[test]
    fn an_enclosed_arc_holds_what_its_rule_leaves_out() {
        for alpha in [0.05, 0.4, 1.4] {
            let (at, arc) = cut(alpha, 1.0, 0.05 / Real::tan(alpha), 0.4);
            let (at, arc) = enclosed(at, &arc);
            let face = face(geom::ConeSlope::fixture_half_angle_at(alpha), at, &arc);
            let frame = Frame::of(&face).unwrap();
            let far = ellipse_far(&frame, &face, &arc);
            let read = ellipse(&frame, &face, &arc, Interval::one());
            for (name, bare, left, read) in [
                ("area", far.area, far.area_left, read.0),
                ("bend", far.bend, far.bend_left, read.1),
            ] {
                assert!(left.lo() > 0.0, "α {alpha}: the {name} leaves nothing out");
                assert!(
                    read.lo() <= bare.lo() - 0.99 * left.lo()
                        && bare.hi() + 0.99 * left.lo() <= read.hi(),
                    "α {alpha}: the {name} {read:?} is not {bare:?} widened by {left:?}"
                );
            }
        }
    }

    /// **An arc that all but passes through the apex is held to its
    /// ellipse's own size**: a metre-long one whose near end stands within
    /// a nanometre of the apex, down to where rounding puts it past. The
    /// face holds the apex, so the quadrature's integrand is a
    /// trigonometric polynomial and is the reference.
    #[test]
    fn an_arc_through_the_apex_is_enclosed_to_its_ellipses_size() {
        for alpha in [0.4, 1.2] {
            for near in [1e-6, 1e-9, 1e-12, 1e-17] {
                for span in [0.4, PI] {
                    // The near end's slant over the far end's.
                    let slope = -(1.0 - near) / (1.0 + near) / Real::tan(alpha);
                    let (at, arc) = cut(alpha, near, slope, span);
                    let what = format!("α {alpha}, near end {near:e}, span {span}");
                    let mut stored = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
                    stored.holds_apex = true;
                    let frame = Frame::of(&stored).unwrap();
                    let du = turn(&arc, span);
                    let (area, bend) = ellipse_near(&frame, &stored, &arc, du);
                    assert!(
                        area.is_finite() && bend.is_finite(),
                        "{what}: {area}, {bend}"
                    );
                    let far = ellipse_far(&frame, &stored, &arc);

                    let (at, wide) = enclosed(at, &arc);
                    let mut held = face(geom::ConeSlope::fixture_half_angle_at(alpha), at, &wide);
                    held.holds_apex = true;
                    let frame = Frame::of(&held).unwrap();
                    let near = ellipse_near(&frame, &held, &wide, Interval::from_f64(du));
                    for (name, near, far) in
                        [("area", near.0, far.area), ("bend", near.1, far.bend)]
                    {
                        assert!(
                            near.lo() <= far && far <= near.hi() && near.hi() - near.lo() < 4e-13,
                            "{what}: {name} {near:?} against {far:e}"
                        );
                    }
                }
            }
        }
    }

    /// An arc's two sums over its own frame, and which reading they are
    /// ([`Far::proved`]), at the numbers of its cone and its section: the
    /// half angle, the anchor's slant and the section's slope, then how far
    /// the arc is raised, by how much the cone is wider than the one the
    /// section was cut from, and where the arc starts.
    fn sums<T: Decide>([alpha, v, slope, up, wider, t0]: [T; 6]) -> [T; 3] {
        let ((sin, cos), zero, one) = (alpha.sin_cos(), T::zero(), T::one());
        let (r, z, tan) = (v * sin, v * cos, sin / cos);
        let radius = r * (one - tan * slope);
        let flat = one - (tan * slope).powi(2);
        let (along, across) = (radius / flat, radius / flat.sqrt());
        let lean = (one + slope.powi(2)).sqrt();
        let centre = tan * slope * along;
        let carrier = Curve3::ellipse(
            Point3::new(centre, zero, z + slope * (centre - r) + up),
            Vec3::new(-slope, zero, one) / lean,
            geom_core::Size::new(along * lean).unwrap(),
            geom_core::Size::new(across).unwrap(),
            Vec3::new(one, zero, slope) / lean,
        )
        .unwrap();
        let (p, q) = (carrier.eval(t0), carrier.eval(T::from_f64(0.9)));
        let du = (p.x * q.y - p.y * q.x).atan2(p.x * q.x + p.y * q.y);
        let arc = LoopEdge::hand_built(carrier, t0, T::from_f64(0.9), true, 0, 1);
        let slope = geom::ConeSlope::from_half_angle(alpha + wider).unwrap();
        let face = face(slope, Vec3::new(r, zero, z), &arc);
        let frame = Frame::of(&face).unwrap();
        let (area, bend) = ellipse(&frame, &face, &arc, du);
        [area, bend, ellipse_far(&frame, &face, &arc).proved]
    }

    /// **An arc's rate is not bounded, and its enclosure says so**: the whole
    /// line, by either reading, where any one number of its cone or of its
    /// section moves, and nothing where none does.
    ///
    /// Mutant: a remainder that rests on nothing, whose rate is the rule's own
    /// and misses where the arc is raised.
    #[test]
    fn a_moving_arcs_rate_is_not_known() {
        use geom_core::DualInterval;
        for (steepness, quadrature) in [(0.05, true), (0.6, false)] {
            let at = [0.4, 1.0, steepness / Real::tan(0.4), 0.0, 0.0, -1.3];
            for moves in (0..at.len()).map(Some).chain([None]) {
                let read = sums(core::array::from_fn(|i| {
                    let x = Interval::from_f64(at[i]);
                    if moves == Some(i) {
                        DualInterval::variable(x)
                    } else {
                        DualInterval::constant(x)
                    }
                }));
                assert_eq!(read[2].value.lo() > 0.0, quadrature, "{steepness}");
                for rate in [read[0].deriv, read[1].deriv] {
                    let bounds = [rate.lo(), rate.hi()];
                    let want = match moves {
                        Some(_) => [f64::NEG_INFINITY, f64::INFINITY],
                        None => [0.0; 2],
                    };
                    assert!(bounds == want, "{steepness}, {moves:?}: {bounds:?}");
                }
            }
        }
    }
}
