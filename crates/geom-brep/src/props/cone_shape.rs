//! **A cone face's shape term and area, read at the face**
//! (`[geom-brep.face-anchored.shape]`, `.strip`).
//!
//! # The face
//!
//! Take the cone's nappe that holds the face, its axis `k` pointing from
//! the apex into it. A point `x` at height `z` and azimuth `u`, `ρ` off the
//! axis, has its foot on the cone at the slant `v` and stands `w` off it:
//!
//! `v = z·cos α + ρ·sin α`, `w = ρ·cos α − z·sin α`,
//! `x = apex + v·g(u) + w·n(u)`, `g = cos α·k + sin α·e(u)`,
//! `n = cos α·e(u) − sin α·k`,
//!
//! a turn by `α`, so neither is divided by anything. The chart `(u, v)` is
//! right-handed about `n`, with `dA = v·sin α du dv`. A face is its cone out
//! to its boundary's feet, and the strip of segments from each foot to its
//! boundary point.
//!
//! # The shape term
//!
//! Let `a` be the face's anchor, `h`, `ρₐ`, `vₐ` and `d` its height,
//! distance from the axis, slant and stand, and `u` counted from its own
//! azimuth. On the cone `(x − a)·n = vₐ·sin α·cos α·(1 − cos u) − d·(n·nₐ)`,
//! `nₐ` the normal at `u = 0`, so with `A⃗` the vector area of the whole
//! face, which is its boundary's,
//!
//! `S(a) = vₐ·sin α·B − d·(A⃗·nₐ) + T`, `B = cos α·∬(1 − cos u) dA`,
//!
//! a curvature term of one sign over the face, the anchor's stand times the
//! face's projected area, and the strip's flux `T` about the anchor's foot.
//! None is a difference of terms at the apex's distance. The apex
//! enters only through the anchor's foot ([`Real::cone_foot`]), whose
//! stand `d` is read to its own digits. Two other spellings of the same
//! real serve where this one does not:
//!
//! - **An anchor near the axis**, nearer than half the cone's radius at its
//!   height: `S(a) = h·sin α·A − w⊥·A⃗ + T′`, `w⊥` the anchor's offset across
//!   the axis, `A` the face's signed area and `T′` the strip's flux about the
//!   axis at `h`. It loses nothing there and needs no azimuth of the anchor.
//! - **An ellipse the quadrature does not read** ([`ellipse_far`]): the face
//!   then spans a good part of its distance from the apex, and is read about
//!   the apex, where the cone has no flux: `S(a) = T₀ − (a − apex)·A⃗`, `T₀`
//!   the strip's flux about the apex. It loses no more than a digit.
//!
//! # Green on the chart
//!
//! `A` and `B` are read off the boundary's feet: with `vᵣ` any fixed slant,
//! `A = −∮ ½ sin α·(v² − vᵣ²) du`, and `B` the same with
//! `cos α·(1 − cos u)` beside it. The loops of a face that does not hold
//! the apex wind the axis zero times together, so `vᵣ` drops out, and it
//! is taken at the boundary's own ([`Frame::reference`]): each edge then
//! reads `l·(rᵣ + ½ sin α·l)`, `l = v − vᵣ` a slant within the face and
//! `rᵣ = vᵣ·sin α`, the size of the face and not of its distance from the
//! apex. A face whose closure holds the apex takes `vᵣ = 0`: the apex is
//! then no lever, being a point of the face. `l` is counted from a stored
//! centre of the boundary ([`Frame::slant`]), so the anchor's own rounding
//! is no part of it.
//!
//! The strip reads two more forms exactly: `m = w·(ρ − ½w·cos α) du`, its
//! moment along the axis, and `m·l`; and a third for its lean about the
//! anchor's azimuth ([`Sums`]). `A⃗` holds the strip's own vector area, so
//! `k·A⃗ = −sin α·A + cos α·∮m`, exactly.
//!
//! - **A generator, and the short path that joins two edges at a vertex**,
//!   is a segment: it turns by no more than its stand over its radius
//!   ([`segment`]).
//! - **A rim** is a circle whose centre stands off the axis, and whose plane
//!   tips, by no more than the band ([`rim`]).
//! - **An ellipse** far from the apex is read by a fixed quadrature of the
//!   exact forms with a proved bound ([`ellipse_far`]), and near it by a
//!   closed form ([`ellipse_near`]), whose slant's square would cancel to the
//!   face far off. The closed form divides the fan's axial part
//!   by `sin α`, which a needle's cut loses digits to
//!   (`work/nearpoint/a-needles-oblique-cut-reads-its-area-over-the-half-angles-sine.md`).
//!
//! All but the quadrature read the boundary to first order in how far it
//! stands from a generator, a coaxial rim or a plane section. What that
//! leaves out is of the second order, and is stated beside each sum as a
//! bound ([`Real::left_out`]), whose rate is not bounded yet ([`rests`]).
//!
//! **At the apex** the foot of a point inside the cone's normals there is the
//! apex itself. That region is no wider than the stand, so reading its points
//! at `v = z·cos α + ρ·sin α` all the same errs at the second order, and the
//! bound holds it.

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
    /// Every loop's edges in its order, each with its turn about the stored
    /// axis in its traversal: a rim's about its own centre, and zero on a
    /// generator.
    pub(super) loops: Vec<Vec<(&'a LoopEdge<T>, T)>>,
    /// Whether the face's closure holds the apex.
    pub(super) holds_apex: bool,
    /// The boundary's vector area.
    pub(super) va: Vec3<T>,
}

impl<'a, T: Real> ConeFace<'a, T> {
    fn edges(&self) -> impl Iterator<Item = (&'a LoopEdge<T>, T)> + '_ {
        self.loops.iter().flatten().copied()
    }
}

/// A face's shape term about its anchor, and its signed area: positive
/// where its loops wind it about the cone's outward normal.
pub(super) struct ShapeAndArea<T> {
    pub(super) shape: T,
    pub(super) area: T,
}

/// **The forms a face is read from, summed over a run of its boundary**
/// (module docs), `l = v − vᵣ` and `m = w·(ρ − ½w·cos α) du`.
#[derive(Clone, Copy, Debug)]
struct Sums<T> {
    /// `∫½ sin α·(v² − vᵣ²) du`.
    area: T,
    /// The same with `cos α·(1 − cos u)` beside it.
    bend: T,
    /// `∫m`.
    gain: T,
    /// `∫l·m`.
    lift: T,
    /// `vₐ·(∫sin²α·(1 − cos u)·m − ∫sin α·sin u·w dv)`.
    lean: T,
}

impl<T: Real> Sums<T> {
    fn zero() -> Self {
        let z = T::zero();
        Self::of([z, z, z, z, z])
    }

    fn of([area, bend, gain, lift, lean]: [T; 5]) -> Self {
        Self {
            area,
            bend,
            gain,
            lift,
            lean,
        }
    }

    fn with(self, o: Self, f: impl Fn(T, T) -> T) -> Self {
        Self {
            area: f(self.area, o.area),
            bend: f(self.bend, o.bend),
            gain: f(self.gain, o.gain),
            lift: f(self.lift, o.lift),
            lean: f(self.lean, o.lean),
        }
    }

    fn plus(self, more: Self) -> Self {
        self.with(more, |a, b| a + b)
    }

    fn times(self, by: T) -> Self {
        self.with(self, |a, _| a * by)
    }

    /// Each sum with the most its reading leaves out of it, and what that
    /// rests on.
    fn leaving(self, out: Self, rests: impl Fn() -> RestsOn<T>) -> Self {
        self.with(out, |a, left| a + left.left_out(&rests))
    }
}

/// **What an edge's remainders rest on**, none of it bounded, so where any of
/// it moves an enclosure of a sum's rate is the whole line: `own` names the
/// edge's own numbers, and a reading takes nothing else but its [`Frame`].
///
/// *Not yet* bounded
/// (`work/nearpoint/a-cones-ellipse-arc-has-no-rate-in-a-duals-enclosure.md`).
/// A first-order form stands off at once where a number lifts the edge off
/// its cone, as it is off by nothing, and a quadrature's rate wants the
/// integrand's own over the disc.
fn rests<T: Decide>(frame: &Frame<T>, points: &[Vec3<T>], own: &[T]) -> RestsOn<T> {
    let held = [
        frame.sin_a,
        frame.cos_a,
        frame.rho,
        frame.height,
        frame.stand,
        frame.foot_radius,
        frame.base_height,
        frame.base_radius,
        frame.base_stand,
        frame.anchor_gap,
        frame.anchor_slant,
        frame.level,
        frame.radius,
        frame.nothing,
    ];
    let from = Point3::origin();
    let vectors = [
        frame.apex - from,
        frame.anchor.lever - from,
        frame.base - from,
        frame.anchor.offset,
        frame.k,
        frame.e,
        frame.t,
        frame.radial,
    ];
    let along = |v: &Vec3<T>| RestsOn::unbounded([v.x, v.y, v.z]);
    let own = own.iter().map(|&x| RestsOn::unbounded([x]));
    vectors
        .iter()
        .chain(points)
        .map(along)
        .chain(own)
        .fold(RestsOn::unbounded(held), RestsOn::and)
}

/// What an ellipse arc's remainders rest on ([`rests`]): its carrier, its
/// span and its turn.
fn arc_rests<T: Decide>(frame: &Frame<T>, edge: &LoopEdge<T>, du: T) -> RestsOn<T> {
    let carrier = &edge.carrier;
    let points = [
        carrier.eval(T::zero()) - Point3::origin(),
        carrier.deriv(T::zero()),
        carrier.deriv2(T::zero()),
    ];
    rests(frame, &points, &[edge.t0, edge.t1, du])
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
    /// The radius of the anchor's foot, `vₐ·sin α`.
    foot_radius: T,
    anchor: FaceAnchor<T>,
    /// The point the edges' slants are counted from: the first rim's
    /// centre, the first ellipse's on a face with no rim, or the apex.
    base: Point3<T>,
    /// Its height above the apex.
    base_height: T,
    /// The radius its slant is read at: the rim's own, or the cone's at
    /// that height.
    base_radius: T,
    /// How far that radius stands off the cone: the rim's stand.
    base_stand: T,
    /// The anchor's distance from the axis past [`Self::base_radius`].
    anchor_gap: T,
    /// The anchor's slant less the base's.
    anchor_slant: T,
    /// The reference slant `vᵣ` less the base's, and `rᵣ = vᵣ·sin α`.
    level: T,
    radius: T,
    /// A length that no reading of the face tells from zero, `2⁻⁸⁰` of its
    /// distance from the apex or of its own reach from there: a divisor is
    /// held over it where it can vanish, and what it divides is then bounded
    /// apart.
    nothing: T,
}

fn arr<T: Real>(v: Vec3<T>) -> [T; 3] {
    [v.x, v.y, v.z]
}

fn pt<T: Real>(p: Point3<T>) -> [T; 3] {
    [p.x, p.y, p.z]
}

impl<T: Decide> Frame<T> {
    /// The frame of a face, `None` for a boundary with no edge.
    ///
    /// The anchor's foot is read twice, as itself and off the base's: the
    /// base is a stored point, so at an enclosure its foot is read from
    /// exact expansions ([`Real::cone_foot`]) where the anchor's, a mean
    /// of points off their carriers, reads the plain one at the apex's
    /// distance.
    fn of(face: &ConeFace<'_, T>) -> Option<Self> {
        let anchor = face.anchor;
        let first = face.edges().next()?.0;
        let conic = |rims: bool| {
            face.edges().find_map(|(e, _)| match e.carrier {
                Curve3::Circle(_) if rims => Some(e),
                Curve3::Ellipse(_) if !rims => Some(e),
                _ => None,
            })
        };
        let rim = conic(true);
        let base = rim
            .or_else(|| conic(false))
            .and_then(|e| centre_of(&e.carrier))
            .unwrap_or(face.apex);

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
        // Every vertex of a face can stand at its apex, and its anchor then.
        let inside = first.carrier.eval(geom::mid_param(first.t0, first.t1)) - face.apex;
        let e = pick(rho, across - k * across.dot(k), radial).normalize();
        // `ρₐ − R_b`, off the two stands and the heights between: on a flat
        // cone with a rim, whose cosine vanishes, off the radii.
        let gap = |base_stand: T| (stand - base_stand + rise * sin_a) / cos_a;
        let (base_radius, base_stand, anchor_gap) = match rim.map(|e| &e.carrier) {
            Some(Curve3::Circle(rim)) => {
                let base_stand = rim_stand(face, (rim, base), &bases);
                let radius = rim.radius();
                let steep = (sin_a - cos_a).select_le_zero(gap(base_stand), rho - radius);
                (radius, base_stand, steep)
            }
            _ => (bases.height * face.slope.get(), T::zero(), gap(T::zero())),
        };
        let mut frame = Self {
            apex: face.apex,
            k,
            e,
            t: k.cross(e),
            sin_a,
            cos_a,
            radial,
            rho,
            height,
            stand,
            foot_radius: rho - stand * cos_a,
            anchor,
            base,
            base_height: bases.height,
            base_radius,
            base_stand,
            anchor_gap,
            anchor_slant: rise * cos_a + anchor_gap * sin_a,
            level: T::zero(),
            radius: T::zero(),
            nothing: (height.abs() + rho).max(inside.norm()) * T::from_f64(NOTHING),
        };
        frame.reference(face)?;
        Some(frame)
    }

    /// **A slant less the base's**, at the foot of a point `rise` above the
    /// base and `gap` further from the axis than the base's radius.
    fn slant(&self, rise: T, gap: T) -> T {
        rise * self.cos_a + gap * self.sin_a
    }

    /// `½ sin α·(v² − vᵣ²)` for the slant `v` less the base's.
    fn half_square(&self, slant: T) -> T {
        let l = slant - self.level;
        l * (self.radius + self.sin_a * l * T::from_f64(0.5))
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
        let slants = face.edges().filter_map(|(edge, _)| match edge.carrier {
            Curve3::Circle(circle) => {
                centre_of(&edge.carrier).map(|centre| self.rim_slant(centre, circle.radius()))
            }
            Curve3::Ellipse(_) => Arc::of(self, face, edge)
                .map(|arc| arc.at(self, edge.t0).slant.min(arc.at(self, edge.t1).slant)),
            _ => None,
        });
        self.level = slants.reduce(T::min)?;
        self.radius = (bases + self.level) * self.sin_a;
        Some(())
    }

    /// The boundary point `from_lever` off the anchor's lever. It is read
    /// against the anchor, so each of its readings rounds at the face's
    /// size.
    fn placed(&self, from_lever: Vec3<T>) -> Placed<T> {
        let past = from_lever - self.anchor.offset;
        let rise = past.dot(self.k);
        let side = past - self.k * rise;
        let across = self.radial + side;
        let radius = across.norm();
        let gap = side.dot(across + self.radial) / (radius + self.rho).max(self.nothing);
        Placed {
            across,
            radius,
            level: self.anchor_slant - self.level + self.slant(rise, gap),
            stand: self.stand + gap * self.cos_a - rise * self.sin_a,
        }
    }

    /// **The square of a stand `s` over its radius**, the unit a first-order
    /// reading's remainder is bounded in: `(s/(r − 8s))²`. The divisor holds
    /// the powers of `1 + 2s/r` that the radii along an edge bring to a bound;
    /// where `s` is over an eighth of `r` the bound is as good as none.
    fn second_order(&self, stand: T, radius: T) -> T {
        let clear = (radius - stand * T::from_f64(8.0)).max(self.nothing);
        (stand / clear).powi(2)
    }
}

/// `2⁻⁸⁰` ([`Frame::nothing`]).
const NOTHING: f64 = 8.271_806_125_530_277e-25;

/// A point of the boundary against a [`Frame`].
struct Placed<T: Real> {
    /// Its offset from the axis, and that offset's length.
    across: Vec3<T>,
    radius: T,
    /// Its foot's slant less the reference's.
    level: T,
    stand: T,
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

/// **How far a rim stands off the cone**, `R·cos α − z·sin α` with `z` its
/// centre's height, to its own digits: a difference of two lengths of the
/// cone's radius, where a small face of a wide cone has none of them. It is
/// the stand of one of its points, `by` off its centre, which is read so
/// ([`Real::cone_foot`]), less what that point's own distance `ρ` from the
/// axis misses `R` by and its lean along the axis. `ρ² − R²` is the centre's
/// offset, `|by|`'s rounding and that lean alone, so the difference is read
/// to its own digits too.
fn rim_stand<T: Decide>(
    face: &ConeFace<'_, T>,
    (rim, at): (&geom::Circle<T>, Point3<T>),
    centre: &Foot<T>,
) -> T {
    let (sin_a, cos_a) = face.slope.sin_cos();
    let radius = rim.radius();
    let by = rim.u_ref() * radius;
    let none = [T::zero(); 3];
    let k = face.axis * face.nappe;
    let long = T::sphere_offset(arr(by), none, radius);
    let up = T::difference_dot(arr(by), none, arr(k));
    // `ρ² − R²` over `ρ + R`.
    let square = centre.radial.norm_squared()
        + centre.radial.dot(by) * T::integer(2)
        + long * (radius + radius + long)
        - up.powi(2);
    let out = square / ((centre.radial + (by - k * up)).norm() + radius);
    T::meet_readings(
        foot_of(face, at, by).stand - out * cos_a + up * sin_a,
        || radius * cos_a - centre.height * sin_a,
    )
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
/// length and its part square to the anchor's direction, its slant
/// less the base's, and its stand.
struct ArcPoint<T: Real> {
    sideways: T,
    across: Vec3<T>,
    rho: T,
    slant: T,
    stand: T,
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
        let up = past.dot(frame.k);
        let past_across = past - frame.k * up;
        let past_anchor = past_across.dot(frame.radial + across) / (rho + frame.rho);
        let gap = T::meet_readings(past_anchor + frame.anchor_gap, || rho - frame.base_radius);
        ArcPoint {
            sideways: across.dot(frame.t),
            across,
            rho,
            slant: frame.slant(self.rise - along, gap),
            stand: frame.stand + past_anchor * frame.cos_a - up * frame.sin_a,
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

/// A face's [`Sums`] over its whole boundary, and how far the quadrature's
/// bound is proved on every ellipse of it: not positive where one is read by
/// its closed form.
struct Boundary<T> {
    sums: Sums<T>,
    proved: T,
}

/// **Every edge's part of a face's sums, and every junction's**: the short
/// path from an edge's end through its vertex to the next edge's start. An
/// edge of another carrier has its junctions read here, and the rest of it
/// by its own lane ([`strip_about_apex`]).
fn boundary<T: Decide>(frame: &Frame<T>, face: &ConeFace<'_, T>) -> Boundary<T> {
    let mut sums = Sums::zero();
    let mut proved = T::one();
    for lp in &face.loops {
        let lever = frame.anchor.lever;
        let ends: Vec<[Vec3<T>; 2]> = lp
            .iter()
            .map(|(e, _)| {
                // Carried to the lever before they are evaluated, so each is
                // rounded once, at the face's size.
                let carrier = e.carrier_carried(lever);
                let [a, b] = [e.t0, e.t1].map(|t| carrier.eval(t) - Point3::origin());
                if e.forward { [a, b] } else { [b, a] }
            })
            .collect();
        for (i, &(e, du)) in lp.iter().enumerate() {
            let [from, to] = ends[i];
            sums = sums.plus(match &e.carrier {
                Curve3::Line(_) => segment(frame, face.holds_apex, (from, to), T::zero()),
                Curve3::Circle(circle) => rim(frame, face, circle, (from, to), du * face.nappe),
                Curve3::Ellipse(_) => {
                    let (read, by) = ellipse(frame, face, e, du * face.nappe);
                    proved = proved.min(by);
                    read
                }
                _ => Sums::zero(),
            });
            let next = ends[(i + 1) % lp.len()][0];
            let path = match e.vertex_points() {
                Some((_, vertex)) => {
                    let vertex = vertex - lever;
                    (vertex - to).norm() + (next - vertex).norm()
                }
                None => (next - to).norm(),
            };
            sums = sums.plus(segment(frame, face.holds_apex, (to, next), path));
        }
    }
    Boundary { sums, proved }
}

/// **The shape term and the signed area of a cone face** (module docs).
/// `None` for a boundary with no curved edge, which bounds no area.
pub(super) fn shape_and_area<T: Decide>(face: &ConeFace<'_, T>) -> Option<ShapeAndArea<T>> {
    face.edges().find(|(e, _)| e.carrier.is_curved())?;
    let frame = Frame::of(face)?;
    let Boundary { sums, proved } = boundary(&frame, face);
    // Green's sums run clockwise about the outward normal.
    let (area, bend) = (-sums.area, -sums.bend);
    let Frame {
        sin_a, cos_a, rho, ..
    } = frame;
    let normal = frame.e * cos_a - frame.k * sin_a;
    // The strip's flux about a point of the axis or of the anchor's
    // generator: its moment is counted from the reference slant, which
    // stands this far past the anchor's foot.
    let past = frame.level - frame.anchor_slant;
    let far = frame.foot_radius * bend - frame.stand * face.va.dot(normal)
        + (sums.lift + past * sums.gain)
        + sums.lean;
    let near = frame.height * sin_a * area - frame.radial.dot(face.va)
        + (sums.lift + (past + rho * sin_a) * sums.gain);
    let across = rho * cos_a;
    let anchored = (across + across - frame.height * sin_a).select_le_zero(near, far);
    let from_apex = frame.radial + frame.k * frame.height;
    let about_apex = sums.lift + frame.radius / sin_a * sums.gain - from_apex.dot(face.va);
    Some(ShapeAndArea {
        shape: proved.select_le_zero(about_apex, anchored),
        area,
    })
}

/// **A strip's moment along its cone's axis and its flux about the apex**,
/// `∮w·(ρ − ½w·cos α) du` and the same times `v` (module docs).
#[derive(Clone, Copy, Debug)]
pub(super) struct ApexStrip<T> {
    pub(super) moment: T,
    pub(super) flux: T,
}

/// **The strip of a cone cap about its apex**, over the edges this module
/// reads and every junction; a spiric or a spline edge's own part is its
/// lane's. `face` counts as holding its apex, so that every slant is read
/// from it, and its vector area is not read. `None` for a face of no edge.
pub(super) fn strip_about_apex<T: Decide>(face: &ConeFace<'_, T>) -> Option<ApexStrip<T>> {
    let sums = boundary(&Frame::of(face)?, face).sums;
    Some(ApexStrip {
        moment: sums.gain,
        flux: sums.lift,
    })
}

/// **A circle's arc as first-order harmonics are read over it**: `x·ê`, `ê`
/// the direction from its centre, for a vector `x` given by `m × x`, `m` its
/// unit axis. What a vector has along `m` is read nowhere, so a harmonic
/// that vanishes with a tip or an offset is as small as it is.
struct Swing<T: Real> {
    /// Its unit axis, on `k`'s side, and its turn about it.
    m: Vec3<T>,
    own: T,
    radius: T,
    /// Its ends' offsets from its centre, in its traversal.
    from: [Vec3<T>; 2],
}

impl<T: Real> Swing<T> {
    /// `∫x·ê dφ`.
    fn harmonic(&self, x: Vec3<T>) -> T {
        (self.from[1] - self.from[0]).dot(x) / self.radius
    }

    /// `∫(x·ê)·(y·ê) dφ`, `y` given as itself: half `x·y` in the arc's plane
    /// times its turn, less half the change of `(x·ê)·(y·ê′)`.
    fn against(&self, x: Vec3<T>, y: Vec3<T>) -> T {
        let (x, turned) = (x.cross(self.m), y.cross(self.m));
        let ends = |a: Vec3<T>| a.dot(x) * a.dot(turned);
        let swung = (ends(self.from[1]) - ends(self.from[0])) / self.radius.powi(2);
        (x.dot(y) * self.own - swung) * T::from_f64(0.5)
    }
}

/// **A rim's part of the sums**, `from` and `to` its ends off the anchor's
/// lever and `du` its turn about its own centre. Its centre stands `p` off
/// the axis and its axis `m` tips off `k`, each within the band, so to first
/// order its foot's slant is its centre's `v` and the harmonic
/// `(R·cos α·k + sin α·p)·ê`, its stand its centre's `w` and
/// `(cos α·p − R·sin α·k)·ê`, and its azimuth turns by `dφ − (p·ê)/R dφ`.
/// With `v` and `w` the cone's own, `ρ − ½w·cos α` is the mean of its radius
/// and its foot's, so a coaxial rim's parts are exact.
///
/// **What that leaves out.** With `s` a bound on `|p|`, the tip over its
/// radius and `|w|` together, and `σ = (s/(R − 8s))²` ([`second_order`]),
/// each of these is off by at most, per unit of turn: the azimuth's rate
/// `10σ`; the slant `3σR`, and its first-order part is at most `s`; the
/// stand the same. Carried through the forms those come to the bounds
/// stated below.
fn rim<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    circle: &geom::Circle<T>,
    (from, to): (Vec3<T>, Vec3<T>),
    du: T,
) -> Sums<T> {
    let Some(centre) = centre_of(&Curve3::Circle(*circle)) else {
        unreachable!("a circle has a centre")
    };
    let (k, sin_a, cos_a) = (frame.k, frame.sin_a, frame.cos_a);
    let half = T::from_f64(0.5);
    let radius = circle.radius();
    let p = foot_of(face, centre, Vec3::zero()).radial;
    let axis = circle.axis();
    let m = pick(-axis.dot(k), axis, -axis);
    let reach = centre - frame.anchor.lever;
    let swing = Swing {
        m,
        own: du,
        radius,
        from: [from - reach, to - reach],
    };
    // `m × p` and `m × k`.
    let (moved, tip) = (m.cross(p), m.cross(k));
    let slant = frame.rim_slant(centre, radius);
    let stand =
        frame.base_stand + (radius - frame.base_radius) * cos_a - frame.rise(centre) * sin_a;
    let arms = swing.from.map(|a| a + p);
    let turn = du - swing.harmonic(moved) / radius;
    let less = turn_less_sine(k, frame.e, (arms[0], arms[1]), turn);

    let l = slant - frame.level;
    let level = frame.half_square(slant);
    let foot_radius = frame.radius + l * sin_a;
    let slants = tip * (radius * cos_a) + moved * sin_a;
    let stands = moved * cos_a - tip * (radius * sin_a);
    // `∫(x·ê)·(1 − cos u) dφ`, which is no more than `|x|` of what `less` is:
    // on a short arc of a wide rim a difference of two sums keeps none of it.
    let off = p.norm() + radius * tip.norm() + stand.abs();
    let spread = less.abs() + off * du.abs() * T::integer(2) / radius;
    let bent = |x: Vec3<T>| {
        let most = x.norm() * spread;
        (swing.harmonic(x) - swing.against(x, frame.e))
            .max(-most)
            .min(most)
    };
    let (slants, slants_bent) = (swing.harmonic(slants), bent(slants));
    let (stands, stands_bent) = (swing.harmonic(stands), bent(stands));
    let arm = (foot_radius + radius) * half;
    let gain = arm * (stand * du + stands);

    let sigma = frame.second_order(off, radius.min(foot_radius)) * du.abs();
    let square = radius.powi(2);
    Sums {
        area: level * turn + foot_radius * slants,
        bend: cos_a * (level * less + foot_radius * slants_bent),
        gain,
        lift: gain * l,
        lean: frame.foot_radius * sin_a * arm * (stand * less + stands_bent),
    }
    .leaving(
        Sums {
            area: level.abs() * T::integer(10) + square * T::integer(6),
            bend: cos_a * (level.abs() * T::integer(20) + square * T::integer(14)),
            gain: square * T::from_f64(6.5),
            lift: square * (l.abs() * T::from_f64(6.5) + radius * T::from_f64(1.2)),
            lean: square * frame.foot_radius * T::integer(17),
        }
        .times(sigma),
        || {
            let centre = centre - Point3::origin();
            rests(frame, &[centre, axis, from, to], &[radius, du])
        },
    )
}

/// **A segment's part of the sums**: a generator's, or the short path
/// between two edges' ends at a vertex, read as the chord of its ends, which
/// are `from` and `to` off the anchor's lever. `path` is the path's own
/// length, zero for a generator.
///
/// The segment runs along the direction `m̂` of its ends' mean offset from
/// the axis and crosses it by `y` either way, no more than it stands off its
/// generator. Its azimuth's rate is `c/ρ²` in its own parameter, `c = k·(p ×
/// q)` of its ends' offsets, and the distance from the axis is `v·sin α` to
/// first order, so `∫v² du = v₀v₁·c/(ρ₀ρ₁) = c/sin²α`: the first is read
/// where the slant is counted from `vᵣ`, and the second where the face holds
/// its apex, whose points have no azimuth. The strip's forms have `du` and
/// `w` both and are of the second order, but for `w dv` in its lean.
///
/// **What that leaves out.** With `s` a bound on its stand, `y` and its path
/// together, `∫ρ|du| ≤ Q` and `∫|du| ≤ N`:
///
/// - away from the apex, where `ρ` stays over `ρ₀₁ − 8s`, `Q` and `N` are
///   `s` times its length over that and twice `y` and its path over it;
/// - on a face that holds the apex, `N` is a whole turn, a half for each
///   straight part, and `Q` is the integral of a secant, which passes the
///   axis at some `b ≤ s` and is at most `2b·ln(2ρ/b)`, under
///   `80s + 2⁻⁵²·ρ` whatever `b` is.
fn segment<T: Decide>(
    frame: &Frame<T>,
    holds_apex: bool,
    (from, to): (Vec3<T>, Vec3<T>),
    path: T,
) -> Sums<T> {
    let (k, sin_a, cos_a) = (frame.k, frame.sin_a, frame.cos_a);
    let half = T::from_f64(0.5);
    let (p, q) = (frame.placed(from), frame.placed(to));
    let step = to - from;
    let nothing = frame.nothing;
    let middle = p.across + q.across;
    let long = middle.norm().max(nothing);
    // `m̂`, and the cosine's defect and the sine of its azimuth. They and
    // the ends' parts along and across it are each held to its range where
    // the middle is on the axis.
    let (xi, eta) = (middle.dot(frame.e), middle.dot(frame.t));
    let less_cos = xi
        .select_le_zero(
            T::one() - xi / long,
            eta.powi(2) / (long * (long + xi).max(long)),
        )
        .max(T::zero())
        .min(T::integer(2));
    let sine = (eta / long).max(-T::one()).min(T::one());
    let along = |at: &Placed<T>| {
        (at.across.dot(middle) / long)
            .max(-at.radius)
            .min(at.radius)
    };
    let (xi_p, xi_q) = (along(&p), along(&q));

    // Off the step's part across the axis: along it a needle's ruling runs
    // many times its radius, which would lever `k`'s own rounding.
    let rise = step.dot(k);
    let turned = k.dot(p.across.cross(step - k * rise));
    // Each end's part across `m̂`, and what its distance from the axis is past
    // its part along it: `y²/(ρ + ξ)`, where a difference of the two would be
    // their rounding.
    let aside = (turned.abs() / long).min(p.radius + q.radius);
    let past = |at: &Placed<T>, xi: T| {
        xi.select_le_zero(
            at.radius - xi,
            aside.powi(2) / (at.radius + xi).max(nothing),
        )
        .max(T::zero())
        .min(at.radius * T::integer(2))
    };
    let bent = past(&p, xi_p) + past(&q, xi_q);
    let area = if holds_apex {
        turned * half / sin_a
    } else {
        // `½ sin α·(v₀v₁ − vᵣ²)`.
        let square = (frame.radius * (p.level + q.level) + sin_a * p.level * q.level) * half;
        square * turned / (p.radius * q.radius).max(nothing.powi(2))
    };
    // Its stand at each end along `m̂`, where the distance from the axis
    // runs straight.
    let lifted = bent * cos_a;
    let stands = p.stand + q.stand - lifted;
    let climb = rise * cos_a + (xi_q - xi_p) * sin_a;
    let lean = -frame.foot_radius * sine * stands * half * climb;

    let stand = p.stand.abs() + q.stand.abs() + lifted + path;
    let s = stand + bent + aside + path;
    let length = step.norm() + path;
    let (swept, turn) = if holds_apex {
        (
            s * T::integer(80) + (long + length) * T::from_f64(2.220_446_049_250_313e-16),
            T::tau(),
        )
    } else {
        let clear = (p.radius.min(q.radius) - s * T::integer(8)).max(nothing);
        (
            s * (length + long) / clear,
            (aside + path) * T::integer(2) / clear,
        )
    };
    let most = p.level.abs().max(q.level.abs()) + s;
    let cot = cos_a / sin_a;
    let gain = stand * (swept + stand * turn * half);
    let area_left = (cot * swept + cot * cos_a * stand * turn) * stand * T::integer(2)
        + frame.radius.powi(2) / sin_a * turn.powi(3) / T::integer(12)
        + path.powi(2)
        + if holds_apex {
            sin_a * s.powi(2) * turn
        } else {
            T::zero()
        };
    // What its azimuth's spread about its middle's moves the cosine by: at
    // `ρ` from the axis no more than `s/ρ`, where `½ sin α·v² du` is
    // `½ρ² du/sin α`, and no more than its turn anywhere.
    let spread = s * swept * T::from_f64(2.5) / sin_a;
    let swung = if holds_apex {
        spread
    } else {
        spread.min(most * (frame.radius + sin_a * most * half) * turn.powi(2))
    };
    Sums {
        area,
        bend: cos_a * area * less_cos,
        gain: T::zero(),
        lift: T::zero(),
        lean,
    }
    .leaving(
        Sums {
            area: area_left,
            bend: cos_a * (area_left * T::integer(2) + swung),
            gain,
            lift: gain * most,
            lean: frame.foot_radius
                * ((sin_a * gain + (stand + s) * swept) * T::integer(2)
                    + s.powi(2) * (T::one() + turn) * T::integer(8)),
        },
        || rests(frame, &[from, to], &[path]),
    )
}

/// An ellipse arc's part of the sums, in its traversal, and how far the
/// quadrature's bound is proved for it: by the quadrature where it is
/// ([`ellipse_far`]), and by the closed form elsewhere, which reads the area
/// and the strip's two moments. The other two are then the quadrature's
/// without its bound, and the face is read without them
/// ([`shape_and_area`]).
fn ellipse<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    edge: &LoopEdge<T>,
    du: T,
) -> (Sums<T>, T) {
    let sense = if edge.forward { T::one() } else { -T::one() };
    let near = ellipse_near(frame, face, edge, du * sense);
    let Far { sums, left, proved } = ellipse_far(frame, face, edge);
    let far = sums.leaving(left, || arc_rests(frame, edge, du));
    let pick = |near: T, far: T| proved.select_le_zero(near, far);
    let read = Sums {
        area: pick(near.area, far.area),
        gain: pick(near.gain, far.gain),
        lift: pick(near.lift, far.lift),
        ..far
    };
    (read.times(sense), proved)
}

/// An ellipse arc's closed form.
struct Near<T> {
    area: T,
    gain: T,
    lift: T,
}

/// **An ellipse arc's closed form**, in its stored sense. With `q` a point's
/// offset across the axis, `½ρ² du = ½k·(q × dq)` is a trigonometric
/// polynomial, its fan's axial vector area `F` about the apex, and
/// `½ sin α·v² du = (½ρ² du − cos α·m)/sin α` exactly (module docs), so the
/// area wants `∫m` and nothing else that is not one.
///
/// `∫m` and `∫v·m` are the strip's, of the size of the arc's stand. Read
///
/// `G = ρ²cos²α − z²sin²α = w·(ρ·cos α + z·sin α)`,
///
/// a trigonometric polynomial that vanishes on the cone. To first order
/// `cos α·m = ½G du` and `v·m = G·ρ du/(2 sin α cos α)`. On a section of the
/// cone `ρ = z·tan α` is linear in `q`, so `J = k·(q × q′)` is `κ·z`, and
/// `ρ² du = J dt` gives `z du = λ dt` with `λ = κ·cot²α`. Count the parameter
/// `τ` from the section's highest point, where `z = z₀ + h·cos τ`, and divide
/// `G` by `z`:
///
/// `G = P + H·sin τ + (z/h)·(r₀ + r₁·cos τ + r₂·sin τ)`,
///
/// `P` and `H` its parts at `z = 0`. So `∫G du` is `P·Δu`, the turn being
/// known, `(λ/h)·∫(r₀ + r₁·cos τ + r₂·sin τ) dτ`, and `H·λ∫sin τ/z dτ =
/// −(H·λ/h)·ln(z₁/z₀)`; and `∫v·m = κ/(2 sin²α)·∫G dτ`, by the same parts:
/// `G`'s own coefficients are squares of the ellipse's length, whose rounding
/// outweighs the arc of one all but a parabola. It divides by `h`,
/// and is read only where the arc runs a good part of the way to the apex
/// ([`ellipse_far`]), so `h` is then of `z`'s own size.
///
/// **What that leaves out.** On the arc `|w| ≤ ŵ`, the less of
/// `√Ĝ + 2b·sin α` and `Ĝ/(z·sin α)`, `Ĝ` the sum of `G`'s coefficients'
/// sizes, `z` the arc's least height and `b` how far the whole ellipse reaches
/// below the apex, which only rounding makes positive. `J − κz` is a harmonic
/// of the arc's stand, at most `Ĵ`. Where `Ĵ/κ` and `ŵ/sin α` are both under
/// half of `z`, `z du` is `λ dt` to within `2(Ĵ/κ + 5ŵ/(2 sin α)) du`, and `ρ
/// du` is `κ·cot α dt` to within `3·tan α·(Ĵ/κ + ŵ/sin α) du`, and the bounds
/// below are what those carry. Where either is not, the arc comes within its
/// own stand of the apex, and each form is held by the most that it and its
/// reading can be.
fn ellipse_near<T: Decide>(
    frame: &Frame<T>,
    face: &ConeFace<'_, T>,
    edge: &LoopEdge<T>,
    du: T,
) -> Near<T> {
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
    let (half, two) = (T::from_f64(0.5), T::integer(2));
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
    // `F⃗·k`, and off the parts across the axis alone, whose size the half
    // angle's sine is.
    let along = T::meet_readings(fan.dot(k), || {
        let moved = split(edge.carrier.deriv2(edge.t0) - edge.carrier.deriv2(edge.t1)).0;
        (c.0.cross(moved).dot(k) + a.0.cross(b.0).dot(k) * span) * half
    });

    // The same from the highest point: `z = c₁ + h·cos τ`.
    let h = (a.1.powi(2) + b.1.powi(2)).sqrt();
    let (cos_top, sin_top) = (a.1 / h, b.1 / h);
    let high = (a.0 * cos_top + b.0 * sin_top, h);
    let side = (b.0 * cos_top - a.0 * sin_top, T::zero());
    let at = |t: T| {
        let (s, c) = t.sin_cos();
        (c * cos_top + s * sin_top, s * cos_top - c * sin_top)
    };
    let ((c0, s0), (c1, s1)) = (at(edge.t0), at(edge.t1));
    let (dc, ds) = (c1 - c0, s1 - s0);

    // `G = g₀ + g₁·cos τ + g₂·cos²τ + sin τ·(h₀ + h₁·cos τ)`.
    let off = |(x, xk): (Vec3<T>, T), (y, yk): (Vec3<T>, T)| {
        cos_a.powi(2) * x.dot(y) - sin_a.powi(2) * xk * yk
    };
    let sides = off(side, side);
    let g0 = off(c, c) + sides;
    let g1 = two * off(c, high);
    let g2 = off(high, high) - sides;
    let h0 = two * off(c, side);
    let h1 = two * off(high, side);
    let gap = g0.abs() + g1.abs() + g2.abs() + h0.abs() + h1.abs();

    let apex = -c.1 / h;
    // `P` and `H`. At `z = 0` `G` is `ρ²cos²α`, which is read off the parts
    // across the axis alone where the ellipse comes that low, and the
    // coefficients where it stands well clear and the parts would cancel.
    let low_side = c.0 + high.0 * apex;
    let across = two * cos_a.powi(2);
    let by = apex.powi(2) - T::integer(4);
    let p_part = by.select_le_zero(
        (low_side.dot(low_side) + side.0.dot(side.0) * (T::one() - apex) * (T::one() + apex))
            * cos_a.powi(2),
        g0 + apex * (g1 + g2 * apex),
    );
    let h_part = by.select_le_zero(across * low_side.dot(side.0), h0 + h1 * apex);
    let r0 = g1 + g2 * apex;
    let spin = k.dot(high.0.cross(side.0));
    let kappa = spin / c.1;
    let lambda = kappa * (cos_a / sin_a).powi(2);

    // `z₀` off the ends of equal pieces of the arc, between which `z` falls
    // by at most its bow's.
    let (low, most) = (c.1 - h, c.1 + h);
    let step = span / T::integer(PIECES);
    let ends = (0..=PIECES)
        .map(|i| c.1 + h * at(edge.t0 + step * T::integer(i)).0)
        .fold(most, T::min);
    let least = low.max(ends - h * step.powi(2) * T::from_f64(0.125));
    let floor = most * T::from_f64(NEAR_APEX);
    let held = least.max(floor);
    let climb = log_ratio((c.1 + h * c1).max(floor), (c.1 + h * c0).max(floor));

    let swept = p_part * du + lambda / h * (r0 * span + g2 * ds - h1 * dc - h_part * climb);
    let level = by.select_le_zero(
        p_part * span - h_part * dc
            + r0 * (ds - apex * span)
            + g2 * ((span + s1 * c1 - s0 * c0) * half - apex * ds)
            + h1 * ((s1.powi(2) - s0.powi(2)) * half + apex * dc),
        (g0 + g2 * half) * span + g1 * ds - h0 * dc
            + (g2 * (s1 * c1 - s0 * c0) + h1 * (s1.powi(2) - s0.powi(2))) * half,
    );
    let flux = kappa / (two * sin_a.powi(2)) * level;

    // What they leave out.
    let below = (-low).max(T::zero());
    let widest = gap.sqrt() + two * below * sin_a;
    let stand = widest.min(gap / (held * sin_a));
    let skew = (k.dot(c.0.cross(side.0)) - kappa * h).abs() + k.dot(c.0.cross(high.0)).abs();
    let skew = skew / kappa.abs();
    let clear = held * half - skew.max(stand / sin_a);
    let clear = (least - floor).min(clear);
    let drift = two * (skew + stand / sin_a * T::from_f64(2.5));
    let turn = du.abs();
    let second = (stand * sin_a).powi(2) * turn
        + drift * turn * ((r0.abs() + g2.abs() + h1.abs()) / h + h_part.abs() / held);
    let radius = (most * sin_a + stand) / cos_a;
    let scale = turn / (sin_a * cos_a);
    let second_flux = scale
        * (stand.powi(2) * (two * radius + stand)
            + gap * T::from_f64(1.5) * (skew + stand / sin_a) * sin_a / cos_a);
    // Under nothing but the ellipse's own size, over a convex curve's whole
    // turn.
    let (square, turn) = (widest.powi(2), two * T::pi());
    let first = square * turn * two + swept.abs();
    let radius = (most * sin_a + widest) / cos_a;
    let first_flux =
        square * (radius + widest) * T::integer(3) * turn / (sin_a * cos_a) + flux.abs();
    let held_to = |first: T, second: T| {
        let most = clear.select_le_zero(first, second);
        most.left_out(|| arc_rests(frame, edge, du))
    };

    // `cos α·∫m`.
    let moment = (swept + held_to(first, second)) * half;
    let gain = moment / cos_a;
    Near {
        area: (along - moment - frame.radius.powi(2) * half * du) / sin_a,
        gain,
        lift: flux + held_to(first_flux, second_flux) - frame.radius / sin_a * gain,
    }
}

/// The least share of an ellipse's greatest height that [`ellipse_near`]
/// reads a height at, `2⁻²⁶`.
const NEAR_APEX: f64 = 1.490_116_119_384_765_6e-8;

/// **`ln(to/from)`** of two heights whose ratio is between `2⁻²⁶` and `2²⁶`:
/// `2⁷·artanh((x − 1)/(x + 1))`, `x` the ratio's 64th root, by the artanh's
/// first eight terms. `(x − 1)/(x + 1)` is under `0.141`, so what they leave
/// out is under the ninth over `0.98`, and its rate under twice the ninth's.
fn log_ratio<T: Real>(to: T, from: T) -> T {
    let root = (0..6).fold(to / from, |x, _| x.sqrt());
    let y = (root - T::one()) / (root + T::one());
    let square = y.powi(2);
    let sum = (0..8u8).rev().fold(T::zero(), |sum, i| {
        sum * square + T::one() / T::integer(2 * i + 1)
    });
    let left = y * square.powi(8) / T::integer(16u8);
    let rests = || RestsOn::at_most(square.powi(8) * T::integer(2), [y]);
    (y * sum + left.left_out(rests)) * T::integer(128u8)
}

/// What the quadrature reads of an ellipse arc, in its stored sense.
struct Far<T> {
    sums: Sums<T>,
    /// The most the rule leaves out of each ([`LEFT_OUT`]).
    left: Sums<T>,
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

/// **An ellipse arc read by quadrature**: each of its [`Sums`] in its stored
/// sense, by the ten-point Gauss–Legendre rule on each of [`PIECES`] equal
/// pieces, of its exact form wherever the arc stands.
///
/// The integrands are read off the arc's own point at each node
/// ([`Arc::at`]): its slant past the base's ([`Frame::slant`]) and its
/// stand, its azimuth's rate `u′ = k·(q × q′)/|q|²`, `q` its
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
/// coefficients allow, `|q|` by no more than that over `|q(m)|`, and where that is under three quarters of itself on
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
    let (sin_a, cos_a) = (frame.sin_a, frame.cos_a);
    let across = |v: Vec3<T>| v - k * v.dot(k);
    let step = (edge.t1 - edge.t0) / T::integer(PIECES);
    let h = step * half;
    // `R`, and what bounds `sinh R` and `cosh R − 1` ([`REACH_MOST`]).
    let reach = h * T::from_f64(REACH);
    let sinh = reach * T::from_f64(1.5);
    let cosh_less = reach.powi(2) * T::from_f64(0.625);

    let (mut sums, mut left) = (Sums::zero(), Sums::zero());
    let mut proved = T::from_f64(REACH_MOST) - reach.abs();
    for i in 0..PIECES {
        let mid = edge.t0 + step * (T::integer(i) + half);
        for (node, weight) in RULE {
            let (node, weight) = (T::lit(node), T::lit(weight));
            for node in [-node, node] {
                let t = mid + h * node;
                let p = arc.at(frame, t);
                let (rho, ahead) = (p.rho, edge.carrier.deriv(t));
                let rate = p.across.cross(ahead).dot(k) / rho.powi(2) * weight;
                let climb = ahead.dot(k) * cos_a + p.across.dot(ahead) / rho * sin_a;
                let (xi, eta) = (p.across.dot(frame.e), p.sideways);
                let less_cos =
                    xi.select_le_zero(T::one() - xi / rho, eta.powi(2) / (rho * (rho + xi)));
                let area = frame.half_square(p.slant) * rate;
                let gain = p.stand * (rho - p.stand * cos_a * half) * rate;
                let lean = gain * less_cos * sin_a - p.stand * (eta / rho) * climb * weight;
                sums = sums.plus(Sums {
                    area,
                    bend: area * less_cos,
                    gain,
                    lift: gain * (p.slant - frame.level),
                    lean,
                });
            }
        }

        // The most the integrands read in the disc.
        let ArcPoint {
            across: q,
            rho,
            slant,
            stand,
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
        let (up, bowed) = (rate.dot(k).abs(), bow.dot(k).abs());
        let rises = up * sinh + bowed * cosh_less;
        let widens = moves / rho;
        let l_most = (slant - frame.level).abs() + rises * cos_a + widens * sin_a;
        let stands = stand.abs() + widens * cos_a + rises * sin_a;
        let level = l_most * (frame.radius + sin_a * l_most * half);
        let swept = q.cross(b).dot(k).abs()
            + c.cross(b).dot(k).abs() * cosh_less
            + c.cross(a).dot(k).abs() * sinh;
        let turns = swept / least;
        let far_side = rho + b.norm() * sinh + a.norm() * cosh_less;
        let clear = least.abs().sqrt();
        // `|cos u|` and `|sin u|` are under this, and the slant's rate under
        // `climbs`.
        let round = far_side / clear;
        let cosh = T::one() + cosh_less;
        let climbs = (up * cosh + bowed * sinh) * cos_a
            + round * (b.norm() * cosh + a.norm() * sinh) * sin_a;
        let most = level * turns;
        let gains = stands * (rho + widens + stands * cos_a * half) * turns;
        left = left.plus(Sums {
            area: most,
            bend: most * (T::one() + round),
            gain: gains,
            lift: gains * l_most,
            lean: gains * (T::one() + round) * sin_a + stands * round * climbs,
        });
    }
    // The constant factors of each form.
    let scaled = |s: Sums<T>| Sums {
        bend: s.bend * cos_a,
        lean: s.lean * frame.foot_radius,
        ..s
    };
    Far {
        sums: scaled(sums.times(h)),
        left: scaled(left.times(h * T::from_f64(LEFT_OUT))),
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
            loops: vec![vec![(arc, T::zero())]],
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
                    for (name, near, far) in compared(&near, &far.sums) {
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

    /// What the closed form reads, each beside the quadrature's.
    fn compared<T: Copy, U: Copy>(near: &Near<T>, far: &Sums<U>) -> [(&'static str, T, U); 3] {
        [
            ("area", near.area, far.area),
            ("the strip's moment", near.gain, far.gain),
            ("the strip's lift", near.lift, far.lift),
        ]
    }

    /// An arc's sums, by the quadrature of its five hundred parts.
    fn in_parts(frame: &Frame<f64>, face: &ConeFace<'_, f64>, arc: &LoopEdge<f64>) -> Sums<f64> {
        let step = (arc.t1 - arc.t0) / 500.0;
        (0..500).fold(Sums::zero(), |sums, i| {
            let t0 = arc.t0 + step * f64::from(i);
            let part = LoopEdge::hand_built(arc.carrier.clone(), t0, t0 + step, true, 0, 1);
            sums.plus(ellipse_far(frame, face, &part).sums)
        })
    }

    /// **The closed form of an ellipse all but a parabola keeps the digits
    /// of its points**: an arc about the near end of one `l` long stands on
    /// points rounded at `l`, and its closed form is within that of the
    /// quadrature of its parts, where a square of `l` rounds at `l²`.
    #[test]
    fn a_long_ellipses_closed_form_rounds_as_its_points_do() {
        for alpha in [0.2, 0.785, 1.3] {
            for short in [1e-3, 1e-5, 1e-7] {
                let span = Real::sqrt(6.0 * short);
                let (at, arc) = cut(alpha, 1.0, (short - 1.0) / Real::tan(alpha), span);
                let face = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
                let frame = Frame::of(&face).unwrap();
                let near = ellipse_near(&frame, &face, &arc, turn(&arc, span));
                let parts = in_parts(&frame, &face, &arc);
                for (name, near, parts) in compared(&near, &parts) {
                    assert!(
                        (near - parts).abs() <= 64.0 * f64::EPSILON / short,
                        "α {alpha}, {short:e} short of a parabola: {name} {near:e} against its \
                         parts' {parts:e}"
                    );
                }
            }
        }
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
                let parts = in_parts(&frame, &face, &arc);
                let (read, _) = ellipse(&frame, &face, &arc, 2.0 * PI);
                // The lift is a volume: the area's rounding times the arc's
                // farthest slant.
                let size = parts.area.abs();
                let reach = 2.0 / (1.0 - steepness);
                for (name, read, parts, size) in [
                    ("area", read.area, parts.area, size),
                    ("the strip's moment", read.gain, parts.gain, size),
                    ("the strip's lift", read.lift, parts.lift, size * reach),
                ] {
                    assert!(
                        (read - parts).abs() <= 256.0 * f64::EPSILON * size,
                        "{what}: {name} {read:e} against its parts' {parts:e}"
                    );
                }
                missed = missed.max((whole.sums.area - parts.area).abs() / size);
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
                    ("area", far.left.area, area * unit),
                    ("bend", far.left.bend, bend * unit),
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

    /// A closed form's readings hold the quadrature's, and are no wider than
    /// `width`.
    fn holds(what: &str, near: &Near<Interval>, far: &Sums<f64>, width: f64) {
        for (name, near, far) in compared(near, far) {
            // The reference is an `f64` reading, a rounding or two off what
            // the enclosure holds.
            let slack = 4.0 * f64::EPSILON * far.abs();
            assert!(
                near.lo() <= far + slack && far - slack <= near.hi(),
                "{what}: {name} {near:?} misses {far:e}"
            );
            assert!(
                near.hi() - near.lo() <= width,
                "{what}: {name} is {:e} wide",
                near.hi() - near.lo()
            );
        }
    }

    /// **The closed form reads the quadrature's real** where the ellipse
    /// stands off the cone: one a millionth of a radian narrower or wider
    /// than the arc was cut from, so its strip is some `1e-6` of its area and
    /// what the closed form leaves out is of the square of that. An enclosure
    /// that held two readings of a slant would be as wide as the strip.
    #[test]
    fn a_closed_form_encloses_an_arc_that_stands_off_its_cone() {
        for alpha in [0.05, 0.4, 0.77, 0.8, 1.4] {
            for off in [-1e-6, 1e-6] {
                for lean in [0.2, 0.6] {
                    let (at, arc) = cut(alpha, 1.0, lean / Real::tan(alpha), 0.4);
                    let stored = face(geom::ConeSlope::fixture_half_angle(alpha + off), at, &arc);
                    let far = ellipse_far(&Frame::of(&stored).unwrap(), &stored, &arc);
                    assert!(far.proved > 0.0, "α {alpha}: the quadrature reads it");
                    assert!(
                        far.sums.gain.abs() > 1e-9 * alpha.min(1.0),
                        "α {alpha}: the strip is {:e}",
                        far.sums.gain
                    );

                    let (at, wide) = enclosed(at, &arc);
                    let held = face(
                        geom::ConeSlope::fixture_half_angle_at(alpha + off),
                        at,
                        &wide,
                    );
                    let du = Interval::from_f64(turn(&arc, 0.4));
                    let near = ellipse_near(&Frame::of(&held).unwrap(), &held, &wide, du);
                    let what = format!("α {alpha} {off:+e}, steepness {lean}");
                    holds(&what, &near, &far.sums, 2e-9);
                }
            }
        }
    }

    /// **And where it runs down the cone and hardly turns**, a quarter turn
    /// from the anchor: the ellipse is stored a hundredth of a nanometre up
    /// or down its axis.
    #[test]
    fn a_closed_form_encloses_an_arc_that_runs_down_its_cone() {
        for alpha in [0.05, 0.4, 0.8, 1.4] {
            for off in [-1e-11, 1e-11] {
                let (_, whole) = cut(alpha, 1.0, 0.9999 / Real::tan(alpha), PI);
                let arc = LoopEdge::hand_built(whole.carrier, 0.3, 2.6, true, 0, 1);
                let (s, c) = Real::sin_cos(alpha);
                let at = Vec3::new(0.0, s, c);
                let azimuth = |t: f64| {
                    let p = arc.carrier.eval(t);
                    Real::atan2(p.y, p.x)
                };
                let du = azimuth(arc.t1) - azimuth(arc.t0);
                let mut stored = face(geom::ConeSlope::fixture_half_angle(alpha), at, &arc);
                stored.apex = Point3::new(0.0, 0.0, off);
                let parts = in_parts(&Frame::of(&stored).unwrap(), &stored, &arc);

                let (at, wide) = enclosed(at, &arc);
                let mut held = face(geom::ConeSlope::fixture_half_angle_at(alpha), at, &wide);
                held.apex =
                    Point3::new(Interval::zero(), Interval::zero(), Interval::from_f64(off));
                let frame = Frame::of(&held).unwrap();
                let near = ellipse_near(&frame, &held, &wide, Interval::from_f64(du));
                holds(&format!("α {alpha} {off:+e}"), &near, &parts, 1e-12);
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
            let (read, _) = ellipse(&frame, &face, &arc, Interval::one());
            for (name, bare, left, read) in [
                ("area", far.sums.area, far.left.area, read.area),
                ("bend", far.sums.bend, far.left.bend, read.bend),
                (
                    "the strip's moment",
                    far.sums.gain,
                    far.left.gain,
                    read.gain,
                ),
                ("the strip's lift", far.sums.lift, far.left.lift, read.lift),
                ("the strip's lean", far.sums.lean, far.left.lean, read.lean),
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
                    let Near { area, gain, lift } = ellipse_near(&frame, &stored, &arc, du);
                    assert!(
                        area.is_finite() && gain.is_finite() && lift.is_finite(),
                        "{what}: {area}, {gain}, {lift}"
                    );
                    let far = ellipse_far(&frame, &stored, &arc);

                    let (at, wide) = enclosed(at, &arc);
                    let mut held = face(geom::ConeSlope::fixture_half_angle_at(alpha), at, &wide);
                    held.holds_apex = true;
                    let frame = Frame::of(&held).unwrap();
                    let near = ellipse_near(&frame, &held, &wide, Interval::from_f64(du));
                    for (name, near, far) in compared(&near, &far.sums) {
                        assert!(
                            near.lo() <= far && far <= near.hi() && near.hi() - near.lo() < 4e-13,
                            "{what}: {name} {near:?} against {far:e}"
                        );
                    }
                }
            }
        }
    }

    /// **The logarithm of a ratio**, over the ratios the closed form takes it
    /// of, against the standard library's; and an enclosure holds it.
    #[test]
    fn a_ratios_logarithm_is_read_to_its_own_digits() {
        for (to, from) in [
            (1.0, 1.0),
            (3.0, 2.9),
            (1.0, 7.5),
            (1.0, NEAR_APEX),
            (NEAR_APEX, 1.0),
        ] {
            let want = (to / from).ln();
            let got = log_ratio(to, from);
            assert!(
                (got - want).abs() <= 1e-13 * (1.0 + want.abs()),
                "{got} {want}"
            );
            let [to, from] = [to, from].map(Interval::from_f64);
            let held = log_ratio(to, from);
            assert!(held.lo() <= want && want <= held.hi(), "{held:?} {want}");
            assert!(
                held.hi() - held.lo() <= 1e-12 * (1.0 + want.abs()),
                "{held:?}"
            );
        }
    }

    /// An arc's sums over its own frame, and which reading they are
    /// ([`Far::proved`]), at the numbers of its cone and its section: the
    /// half angle, the anchor's slant and the section's slope, then how far
    /// the arc is raised, by how much the cone is wider than the one the
    /// section was cut from, and where the arc starts.
    fn sums<T: Decide>([alpha, v, slope, up, wider, t0]: [T; 6]) -> (Sums<T>, T) {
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
        ellipse(&frame, &face, &arc, du)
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
                let (read, proved) = sums(core::array::from_fn(|i| {
                    let x = Interval::from_f64(at[i]);
                    if moves == Some(i) {
                        DualInterval::variable(x)
                    } else {
                        DualInterval::constant(x)
                    }
                }));
                assert_eq!(proved.value.lo() > 0.0, quadrature, "{steepness}");
                for rate in [read.area, read.gain, read.lift].map(|sum| sum.deriv) {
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
