//! **The region an entity can occupy: its cover** (`docs/DESIGN.md`
//! `[one-way.places]`, "The region a carrier, an edge or a face can
//! occupy", and `[one-way.readings]`, "The region an entity can occupy is
//! a reading").
//!
//! A [`Cover`] is a value over a closed set of shapes, each with a
//! closed-form support, and the meets and hulls of them. **It has no
//! whole-space value**: a reading that cannot bound its entity answers
//! [`Uncovered`], which names the entity and what was not known and has
//! no bound method. [`Lattice`] defines `meet` and `hull` on
//! [`Covered`] (`Result<Cover<T>, Uncovered>`): a refusal is the meet's
//! identity and the hull's absorber, so a reading that meets what it
//! proves keeps every constraint it could read, and a reader that hulls
//! two entities refuses when either is unbounded.
//!
//! Every bound is a method on the cover and matches on no kind:
//! [`Cover::support`] along a direction, how far it runs along one from a
//! point ([`Cover::range_along`], and [`Cover::support_from`] for one end),
//! [`Cover::box_in`] a [`BoxAxes`], how near and how far it stands, each
//! asked by its name, from a line or a point ([`Site`]:
//! [`Cover::nearest_from`], [`Cover::farthest_from`], and
//! [`Cover::distance_range`] for a reader of both) or from a circle or off
//! a cone's line too ([`Around`]: [`Cover::nearest_about`], [`Cover::farthest_about`] and
//! [`Cover::range_about`]), [`Cover::ball`], and at a bracketed scalar
//! [`Cover::aabb`], the one place the bracket is taken. The cover also says
//! what it is measured
//! about: [`Cover::about`], the axes, centres and cores of its pieces of
//! revolution. A carrier's surface that lies at a level about its own
//! site (a wall, a shell) is read there by the same readings.
//! An ellipse held on its arc is covered through its own points
//! ([`Cover::arc_of`]), so its cover stands where its stored numbers
//! put the arc and not where a derived centre would.
//! **The values follow `[simple.conditioned]`**: at `f64` each is the
//! real-arithmetic bound computed as if exact, and nothing charges float
//! rounding; at `Interval` each is an enclosure, by the scalar's own
//! arithmetic. So no reader adds a pad of its own.
//!
//! Geom's readings are [`Surface::cover`](crate::Surface::cover), a bounded
//! carrier whole, [`Surface::cover_over`](crate::Surface::cover_over), a
//! carrier over a chart rectangle, and
//! [`Curve3::cover_over`](crate::Curve3::cover_over), a curve over a span.
//! They are the only kind matches.

use std::sync::{self, OnceLock};

use bvh::Aabb;
use geom_core::{Bounds, Ends, Point3, Real, RigidMotion, SpanLocate, UnitVec3, Vec3};

use crate::curves::boxes::ArcWindow;
use crate::memo::session_memo;
use crate::{ConeSlope, Conic, CurveKind, Ellipse, Frame, Line, Position, SurfaceKind};

mod carrier;
#[cfg(test)]
mod chart_rows;
mod gauge;
mod readings;
pub mod stored;
use carrier::off_meridian_line;
pub use carrier::{
    Meridian, arc_forms, beside_spheroid, cone_lines, least_magnitude, off_meridian, off_spheroid,
    own_size, to_spheroid,
};
pub use gauge::EllipseGauge;
pub(crate) use gauge::semi_axes;
pub use readings::{Apex, SPLINE_PIECES, is_direction};
#[cfg(test)]
pub(crate) mod tests;

/// A cover, or the reason a reading has none.
pub type Covered<T> = Result<Cover<T>, Uncovered>;

/// **A parameter window**: the span `[lo, hi]` of a chart or axial
/// parameter, as data, in either orientation. The piece that holds it
/// reads its ends; the window computes nothing from them.
#[derive(Clone, Copy, Debug)]
pub struct ParamWindow<T> {
    /// One end of the window.
    pub lo: T,
    /// The other end.
    pub hi: T,
}

impl<T: Real> ParamWindow<T> {
    /// The window `[lo, hi]`.
    pub fn new(lo: T, hi: T) -> Self {
        Self { lo, hi }
    }

    fn finite(self) -> bool {
        finite(&[self.lo, self.hi])
    }

    /// The ends, least first.
    fn ordered(self) -> (T, T) {
        (self.lo.min(self.hi), self.lo.max(self.hi))
    }

    /// The larger end magnitude.
    fn reach(self) -> T {
        self.lo.abs().max(self.hi.abs())
    }
}

/// **How much of a channel that closes on itself a cover holds**: the
/// whole of it, or a window. A conic's parameter and a torus's two
/// angles are such channels, and a [`Cover`] states each by this type.
///
/// The whole channel holds every crest of every direction, so its
/// support reads no angle: that of a conic held at its centre is
/// `c·e + √(p² + q²)`, never below the centre's. *Not yet* over a box on
/// an ellipse held on its arc, whose support is its anchor's height plus
/// the crest's offset from it, two readings of one tilt
/// (`work/boxwidth/a-whole-ellipse-held-on-its-arc-loses-its-supports-lower-bound-over-a-box.md`).
///
/// The window `[0, τ]` states the same region by
/// its ends, and whether it reaches all the way round is then a
/// comparison with `π` that an enclosure cannot settle; where a
/// direction's crest stands at the window's seam, its support is the
/// hull of the crest's and the seam's. So a reader that has the whole
/// channel says [`CoverSpan::Whole`].
#[derive(Clone, Copy, Debug)]
pub enum CoverSpan<T> {
    /// The whole channel, whatever its seam.
    Whole,
    /// The window between two parameters, in either order.
    Window(ParamWindow<T>),
}

impl<T> From<ParamWindow<T>> for CoverSpan<T> {
    fn from(window: ParamWindow<T>) -> Self {
        Self::Window(window)
    }
}

impl<T: Real> CoverSpan<T> {
    fn finite(self) -> bool {
        match self {
            Self::Whole => true,
            Self::Window(window) => window.finite(),
        }
    }

    /// The span as a harmonic's extent reads it.
    pub(crate) fn arc_window(self) -> ArcWindow<T> {
        ArcWindow::of(self)
    }

    /// The span's two ends: the whole channel's are `0` and `τ`, one turn
    /// from a seam it does not depend on.
    pub(crate) fn ends(self) -> (T, T) {
        match self {
            Self::Whole => (T::zero(), T::tau()),
            Self::Window(ParamWindow { lo, hi }) => (lo, hi),
        }
    }
}

/// **The axes a box is read in** ([`Cover::box_in`]): the world's axes,
/// or three rows. Coordinate `i` of the box is the cover's support along
/// `±` row `i`, so with orthonormal rows the box is the cover's box in
/// those axes, and the first coordinate of aimed axes is the support
/// along its aim, which turns with the entity. The coordinates are the
/// world's: how far a region runs from a point is [`Cover::range_along`].
#[derive(Clone, Copy, Debug)]
pub enum BoxAxes<T: Real> {
    /// The world's axes.
    World,
    /// Three rows: each coordinate of a point is its component along one.
    Rows([Vec3<T>; 3]),
}

impl<T: Real> BoxAxes<T> {
    /// The axes whose first row is `aim`, the other two
    /// [`UnitVec3::orthonormal_basis`]'s, in the cyclic order
    /// `(aim, b1, b2)` of the right-handed `(b1, b2, aim)`.
    pub fn aimed(aim: UnitVec3<T>) -> Self {
        let (b1, b2) = aim.orthonormal_basis();
        Self::Rows([aim.get(), b1, b2])
    }

    /// The rows.
    pub fn rows(&self) -> [Vec3<T>; 3] {
        match self {
            Self::World => [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()],
            Self::Rows(rows) => *rows,
        }
    }
}

/// **What a distance is measured from** ([`Cover::nearest_from`],
/// [`Cover::farthest_from`]).
#[derive(Clone, Copy, Debug)]
pub enum Site<T: Real> {
    /// A point.
    Point(Point3<T>),
    /// A whole line; its direction need not be unit.
    Line(Line<T>),
}

/// **What a region is measured about** ([`Cover::about`],
/// [`Cover::range_about`]): a line, a point, a circle ([`Core`]), or a
/// line of the half-plane about an axis, a cone's own among them
/// ([`MeridianLine`]). Each measure changes by no more than a
/// point moves, so a gap between two regions' ranges about one site is a
/// lower bound on their distance.
#[derive(Clone, Copy, Debug)]
pub enum Around<T: Real> {
    /// A whole line; its direction need not be unit.
    Line(Line<T>),
    /// A point.
    Point(Point3<T>),
    /// A circle: a torus's core.
    Circle(Core<T>),
    /// A line of the half-plane about an axis: a cone proposes its two. The
    /// one measure here with a sign.
    Meridian(MeridianLine<T>),
}

impl<T: Real> Around<T> {
    /// **The site read through a rigid motion**: a point, a line's
    /// origin and a core's centre mapped, a line's, a core's and a meridian
    /// line's axis turned ([`RigidMotion::turn`]), a core's radius and a
    /// meridian line's slope kept. A rigid motion keeps every distance, so
    /// a region's range about the image is its preimage's range about the
    /// site; at `Interval` the image encloses each enclosed motion's.
    #[must_use]
    pub fn moved(self, motion: &RigidMotion<T>) -> Self {
        let line = |Line { origin, dir }: Line<T>| Line {
            origin: motion.transform_point(origin),
            dir: motion.turn(dir),
        };
        match self {
            Self::Line(l) => Self::Line(line(l)),
            Self::Point(p) => Self::Point(motion.transform_point(p)),
            Self::Circle(Core { axis, radius }) => Self::Circle(Core {
                axis: line(axis),
                radius,
            }),
            Self::Meridian(off) => Self::Meridian(MeridianLine {
                axis: line(off.axis),
                ..off
            }),
        }
    }
}

/// **A circle a region is measured about**: the circle of radius
/// `|radius|` about the axis line's origin, in the plane normal to it.
/// A point `ρ` from the axis line and `t` along it stands
/// `√((ρ − |radius|)² + t²)` from it.
///
/// It is not a [`crate::Circle`], whose axis is unit and whose radius is
/// positive: a core is read on a placement whose axis need not be unit,
/// which a [`Line`] reads (any nonzero direction), and its radius is read
/// by its magnitude.
#[derive(Clone, Copy, Debug)]
pub struct Core<T: Real> {
    /// Its axis line: its origin the circle's centre, its direction the
    /// plane's normal.
    pub axis: Line<T>,
    /// Its radius, read by its magnitude.
    pub radius: T,
}

/// **A line through the origin of the half-plane of `ρ` and `h`**, `ρ` the
/// distance from the axis line and `h` the height along it from its origin.
/// A point is measured by its signed distance off the line
/// ([`off_meridian_line`]). A cone's two ([`Meridian::Lines`]) are zero each
/// on its nappe and positive outside it: two faces of revolution about one
/// axis that lie past each other neither along it nor off it (a chamfer
/// inside a flare) may be parted by one. The line of no slope is the axis,
/// and measures the distance from it.
///
/// The measure is `(ρ, h)` against a unit normal, so it changes by no more
/// than a point moves; and `cos` is not negative, so it is convex.
#[derive(Clone, Copy, Debug)]
pub struct MeridianLine<T: Real> {
    axis: Line<T>,
    sin: T,
    cos: T,
}

impl<T: Real> MeridianLine<T> {
    /// The line that climbs `slope` off the axis per unit along it, of
    /// either sign.
    fn of_slope(axis: Line<T>, slope: T) -> Self {
        let (sin, cos) = slope.slope_sin_cos();
        Self { axis, sin, cos }
    }

    /// The line of no slope: the axis itself.
    fn of_axis(axis: Line<T>) -> Self {
        Self {
            axis,
            sin: T::zero(),
            cos: T::one(),
        }
    }

    /// The axis line, its origin the point the line runs through.
    pub fn axis(&self) -> Line<T> {
        self.axis
    }

    /// The signed distance off the line at `ρ` and `h`.
    fn at(&self, rho: T, h: T) -> T {
        off_meridian_line((self.sin, self.cos), (rho, h))
    }

    /// How far `p` stands off the line, with its sign.
    pub fn offset(&self, p: Point3<T>) -> T {
        let (h, rho) = self.axis.height_and_distance(p);
        self.at(rho, h)
    }

    /// **A lower bound on the measure over a region** that comes no nearer
    /// the axis than `near` and stands within `heights` along it
    /// ([`Cover::range_along`] from the axis's origin, along its direction
    /// taken to unit length).
    pub fn least_over(&self, near: T, heights: (T, T)) -> T {
        self.at(near, heights.0).min(self.at(near, heights.1))
    }

    /// An upper bound on it over a region no farther from the axis than
    /// `far`, as [`Self::least_over`].
    fn greatest_over(&self, far: T, heights: (T, T)) -> T {
        self.at(far, heights.0).max(self.at(far, heights.1))
    }
}

/// **A [`MeridianLine`]'s measure bounded over the rings of a piece of
/// revolution about an axis of its own.** The ring about the point `f` of
/// that axis, whose unit direction is `a`, is its points `f + w`, `w` square
/// to `a`. With `d` the line's axis, `D` the distance of `f` from it and `H`
/// its height along it, a point of the ring stands `ρ` off `d` within `D` of
/// `w`'s own offset, which lies in `|w|·[|a·d|, 1]`, and its height is within
/// `|w|·|a × d|` of `H`.
struct Rings<'c, T: Real> {
    line: &'c MeridianLine<T>,
    /// `|a·d|`.
    along: T,
    /// `|sin|·|a × d|`.
    tilt: T,
}

impl<'c, T: Real> Rings<'c, T> {
    fn about(axis: &Line<T>, line: &'c MeridianLine<T>) -> Self {
        let (a, d) = (axis.dir.get(), line.axis.dir.get().normalize());
        Self {
            line,
            along: a.dot(d).abs(),
            tilt: line.sin.abs() * a.cross(d).norm(),
        }
    }

    /// A lower bound on the measure over the ring about `f` with `|w|` from
    /// `inner` to `outer`.
    fn least(&self, f: Point3<T>, (inner, outer): (T, T)) -> T {
        let (h, off) = self.line.axis.height_and_distance(f);
        self.line.at(inner * self.along - off, h) - outer * self.tilt
    }

    /// An upper bound on it over the ring with `|w| ≤ outer`.
    fn greatest(&self, f: Point3<T>, outer: T) -> T {
        let (h, off) = self.line.axis.height_and_distance(f);
        self.line.at(outer + off, h) + outer * self.tilt
    }
}

/// **The rulings of a cone on a frame**: the least and the greatest slope
/// off the unit axis its generators climb at (Gram bounds: both the cone's
/// own for a unit orthogonal frame, and apart by its rounding for a built
/// one). A sine or a cosine is read off a slope and never off an angle
/// ([`Real::slope_sin_cos`]), so each keeps its own digits on a cone near a
/// line and on one near a plane.
struct Rulings<T: Real> {
    axis: Line<T>,
    slope: (T, T),
}

impl<T: Real> Rulings<T> {
    /// A generator `axis + k·ρ(u)` climbs `|axis| + k·ρ(u)·â` and goes
    /// `k·|ρ(u)|` off the axis. The greatest slope is poison where the
    /// climb is not decided positive.
    fn of(frame: &Frame<T>, slope: ConeSlope<T>) -> Self {
        let dir = UnitVec3::along(frame.axis());
        let radial = OffAxis::of(frame, dir.get());
        let k = slope.get();
        let (up, tilt) = (frame.axis().norm(), k * radial.tilt);
        let climb = up - tilt;
        let greatest = climb.select_le_zero(geom_core::poison(), k * radial.off.1 / climb);
        Self {
            axis: Line {
                origin: frame.origin(),
                dir,
            },
            slope: (k * radial.off.0 / (up + tilt), greatest),
        }
    }

    /// **A lower bound on how far off the axis an arc of a conic comes**,
    /// tight where the arc lies on the cone, however it is cut. `heights` is
    /// the arc's range along the axis.
    ///
    /// `ρ² = (k·h)² + E` for any `k`, where `E = ρ² − (k·h)²` is a polynomial
    /// along the conic ([`crate::ConicPoly`]). `|h|` is at least the heights'
    /// least, and `E` at least its own least over the arc, which is zero to
    /// rounding on a conic of the cone of slope `k`. So the bound holds
    /// wherever the arc lies, and it only loosens as the arc leaves the
    /// cone. The height is charged its own rounding, a short chain's of its
    /// terms ([`crate::ConicPoly::terms`]), since a steep `k` multiplies it.
    fn least_off(&self, at: &Position<T>, span: CoverSpan<T>, (low, high): (T, T)) -> T {
        let (Line { origin, dir }, k) = (self.axis, self.slope.0);
        let along = at.height(origin, dir.get());
        let excess = at
            .squared_distance(origin, Some(dir))
            .difference(&along.square().scaled(k.powi(2)));
        let least = excess
            .range_over(span.ends())
            .0
            .max(excess.range_over_turn().0);
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let charge = geom_core::rounding_charge(along.terms());
        let height = (low.max(-high) - charge).max(T::zero());
        ((k * height).powi(2) + least).max(T::zero()).sqrt()
    }

    /// **A lower bound on the length along its ruling of the foot of any
    /// point `q` of a region near the cone**, from the apex, negative on the
    /// nappe below it.
    ///
    /// `q`'s ruling is the nearer of the two its half-plane holds, the one
    /// on its own side of the apex. Its foot stands `h·cos + ρ·sin` along it
    /// for `h > 0`, and `h·cos − ρ·sin` for `h < 0`, the cosine and sine the
    /// ruling's. The region's heights are `low` at the least, `ρ` is `near`
    /// at the least, and at the most `far` where `h ≤ 0`. A height of zero
    /// may be on either.
    fn least_foot(&self, low: T, near: T, far: T) -> T {
        let ((sin_low, cos_top), (sin_top, cos_low)) =
            (self.slope.0.slope_sin_cos(), self.slope.1.slope_sin_cos());
        low.select_le_zero(
            low * cos_top - far * sin_top,
            low * cos_low + near * sin_low,
        )
    }

    /// The lengths along their rulings of the feet of a region's points,
    /// from its range along the axis, its least distance off it, and its
    /// greatest off it below the apex and above ([`Self::least_foot`], and
    /// that of the region upside down).
    fn feet(&self, (low, high): (T, T), near: T, (far_below, far_above): (T, T)) -> (T, T) {
        (
            self.least_foot(low, near, far_below),
            -self.least_foot(-high, near, far_above),
        )
    }
}

/// **The entity a reading could not cover.** Geom's readings name a
/// carrier by its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entity {
    /// A surface carrier.
    Surface(SurfaceKind),
    /// A curve carrier.
    Curve(CurveKind),
}

/// **What was not known** about an entity a reading could not cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unknown {
    /// The kind's locus is unbounded: a plane, a cylinder or a cone,
    /// whole.
    Unbounded,
    /// The control net bounds no region: a point of it is not a finite
    /// number in some channel.
    PoisonedNet,
    /// A datum of the carrier, or a window end, is not a finite number,
    /// so the region it names is not bounded.
    NonFinite,
}

/// **A reading's refusal to cover**: the entities it could not bound and
/// what it did not know about each, one pair per entity. A meet of two
/// refusals keeps both lists.
///
/// No bound is a method here. A reader reaches a bound only by stating
/// its own fail-loud direction on the refusal: a pruning reader takes
/// the box that overlaps everything, a granting reader refuses with this
/// as its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uncovered {
    unknowns: Vec<(Entity, Unknown)>,
}

impl Uncovered {
    /// The refusal for one entity.
    pub fn new(entity: Entity, what: Unknown) -> Self {
        Self {
            unknowns: vec![(entity, what)],
        }
    }

    /// Every entity refused and what was not known about it, in the order
    /// the refusals were combined.
    pub fn unknowns(&self) -> &[(Entity, Unknown)] {
        &self.unknowns
    }

    /// Whether every entity refused only for its locus's being unbounded,
    /// so nothing stored is at fault.
    pub fn unbounded_only(&self) -> bool {
        self.unknowns
            .iter()
            .all(|(_, what)| matches!(what, Unknown::Unbounded))
    }

    fn and(mut self, other: Self) -> Self {
        self.unknowns.extend(other.unknowns);
        self
    }
}

impl core::fmt::Display for Uncovered {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("no cover:")?;
        for (entity, what) in &self.unknowns {
            let entity = match entity {
                Entity::Surface(kind) => kind.name(),
                Entity::Curve(kind) => kind.name(),
            };
            let what = match what {
                Unknown::Unbounded => "its locus is unbounded",
                Unknown::PoisonedNet => "its control net bounds no region",
                Unknown::NonFinite => "a datum of it is not a finite number",
            };
            write!(f, " the {entity}: {what};")?;
        }
        Ok(())
    }
}

impl std::error::Error for Uncovered {}

/// **`meet` and `hull` on [`Covered`]**: `Ok ∧ Err = Ok`, the meet's
/// identity, and `Ok ∨ Err = Err`, the hull's absorber; two refusals
/// combine their reasons either way.
pub trait Lattice: Sized {
    /// What lies in both.
    #[must_use]
    fn meet(self, other: Self) -> Self;
    /// What lies in either.
    #[must_use]
    fn hull(self, other: Self) -> Self;
}

impl<T: Real> Lattice for Covered<T> {
    fn meet(self, other: Self) -> Self {
        match (self, other) {
            (Ok(a), Ok(b)) => Ok(a.meet(b)),
            (Ok(a), Err(_)) | (Err(_), Ok(a)) => Ok(a),
            (Err(a), Err(b)) => Err(a.and(b)),
        }
    }

    fn hull(self, other: Self) -> Self {
        match (self, other) {
            (Ok(a), Ok(b)) => Ok(a.hull(b)),
            (Err(e), Ok(_)) | (Ok(_), Err(e)) => Err(e),
            (Err(a), Err(b)) => Err(a.and(b)),
        }
    }
}

/// **A region an entity lies in** (module docs).
#[derive(Clone, Debug)]
pub struct Cover<T: Real>(Node<T>);

/// The region's expression. A meet and a hull are a [`Chain`] of their
/// operands, read as the left-deep chain they were built as:
/// `a.hull(b).hull(c)` is `Hull[a; b, c]`, read `(a ∪ b) ∪ c`, its
/// readers folding the operands left to right. So a chain accumulated on
/// the left, as every fold over covers accumulates (an operand's faces,
/// a face's edges), is one node however long, and every walk over the
/// expression, its drop among them, is as deep as the expression's
/// nesting of kinds.
///
/// **A right operand of the chain's own kind stays one operand**:
/// `a.hull(b.hull(c))` is `Hull[a; Hull[b; c]]`. The balls do not
/// associate (`a ∪ (b ∪ c)`'s is not `(a ∪ b) ∪ c`'s; `cover::tests` pins
/// it), so splicing it in would read another region bound. A fold that
/// accumulates on the right is as deep as its length.
///
/// A chain's copies share its operands and their extent ([`Chain`]), so
/// a copy of an expression costs what stands outside its chains.
#[derive(Clone, Debug)]
enum Node<T: Real> {
    Piece(Piece<T>),
    Meet(Chain<T>),
    Hull(Chain<T>),
    Convex(Box<Node<T>>),
    /// Every point within the length of a point of the region
    /// ([`Cover::within`]).
    Within(Box<Node<T>>, T),
}

/// **A meet's or a hull's operands, in the order they were joined**: the
/// first, and those joined after it, one or more where a combinator
/// built it ([`Cover::meet`], [`Cover::hull`]).
///
/// **Its copies are one set of operands**: a face's cover is met with
/// many partners' and an operand's with every pair's, and each region
/// built so holds the same ones. A chain joined to while a copy of it
/// stands leaves the copy as it was: it takes a list of its own, whose
/// chains are the copy's still.
#[derive(Clone)]
struct Chain<T: Real>(sync::Arc<Operands<T>>);

/// What a [`Chain`]'s copies share.
#[derive(Clone)]
struct Operands<T: Real> {
    first: Node<T>,
    rest: Vec<Node<T>>,
    /// The chain's own extent ([`Node::extent`]), a function of the
    /// operands and of whether they meet or hull, which no chain changes:
    /// kept once read, and dropped where another operand joins.
    extent: OnceLock<Extent<T>>,
}

impl<T: Real> Chain<T> {
    fn of(first: Node<T>, second: Node<T>) -> Self {
        Self(sync::Arc::new(Operands {
            first,
            rest: vec![second],
            extent: OnceLock::new(),
        }))
    }

    fn joined(mut self, next: Node<T>) -> Self {
        let operands = sync::Arc::make_mut(&mut self.0);
        operands.rest.push(next);
        operands.extent = OnceLock::new();
        self
    }

    fn iter(&self) -> impl Iterator<Item = &Node<T>> {
        core::iter::once(&self.0.first).chain(&self.0.rest)
    }

    /// The operands' extents folded by `join` ([`fold`]), which is the
    /// kind of chain this is.
    fn extent(&self, join: impl Fn(Extent<T>, Extent<T>) -> Extent<T>) -> Extent<T> {
        session_memo(&self.0.extent, || fold(self, Node::extent, join))
    }
}

/// The operands alone: whether their extent has been read is no part of
/// what the chain is.
impl<T: Real> core::fmt::Debug for Chain<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Operands {
            first,
            rest,
            extent: _,
        } = &*self.0;
        f.debug_struct("Chain")
            .field("first", first)
            .field("rest", rest)
            .finish()
    }
}

/// The closed set of shapes. A frame a piece holds is read as the
/// carrier's evaluator reads it, whatever its lengths and angles, and
/// every method is sound for it; the slab's and the frustum's axis is a
/// decided unit direction by type.
#[derive(Clone, Debug)]
enum Piece<T: Real> {
    /// Exactly these points, at least one.
    Points(Vec<Point3<T>>),
    /// The segment between two points.
    Segment([Point3<T>; 2]),
    /// `center + semi_u·cos t·u_ref + semi_v·sin t·v_ref`, `t` in the
    /// window.
    Arc(Arc<T>),
    /// An ellipse's arc over the window, read through the ellipse's own
    /// points ([`Cover::arc_of`]).
    HeldArc(HeldArc<T>),
    /// The solid cylinder about `origin + h·axis`, `h` in the window, of
    /// radius `radius`; the axis is unit. A cylinder's wall holds no
    /// point nearer the axis than its `wall` radius.
    Slab(Slab<T>),
    /// The solid cone `apex + t·axis + w`, `w ⊥ axis`,
    /// `|w| ≤ |t|·tan`, `t` in the window; the axis is unit. A cone's
    /// surface holds no point nearer the axis than `|t|` times its `wall`
    /// slope.
    Frustum(Frustum<T>),
    /// A ring torus's chart rectangle or latitude zone, or a sphere's
    /// (`major = 0`): a window, met with its carrier's [`Shell`].
    Patch(Patch<T>),
    /// The solid tube of radius `minor` about the circle of radius
    /// `major` round `axis` through `center`. A torus's or a sphere's
    /// surface is its [`Shell`].
    Tube(Tube<T>),
    /// The convex hull of the points, at least one.
    Net(Vec<Point3<T>>),
}

#[derive(Clone, Copy, Debug)]
struct Arc<T: Real> {
    frame: Frame<T>,
    semi_u: T,
    semi_v: T,
    span: CoverSpan<T>,
}

/// An ellipse's arc over a window, stated by the ellipse and read through
/// its readings alone: no frame, centre or size is held beside it.
#[derive(Clone, Copy, Debug)]
struct HeldArc<T: Real> {
    ellipse: Ellipse<T>,
    span: CoverSpan<T>,
}

/// **An arc's mean circle as a site reads it** ([`Arc::circle_about`]):
/// the circle `scale·(b1·cos t + b2·sin t)` about the arc's centre,
/// `b1` and `b2` orthogonal and `scale` their common factor, of radius
/// `|rho|`, within `dev` of the arc at every `t`, and the site's offset
/// `w` from the centre: `off_axis` of it in the circle's plane and `h`
/// off it.
struct Circle<T: Real> {
    b1: Vec3<T>,
    b2: Vec3<T>,
    scale: T,
    rho: T,
    dev: T,
    w: Vec3<T>,
    off_axis: T,
    h: T,
    /// The whole conic's gauge reading from a point site
    /// ([`EllipseGauge`]); zero from a line.
    gauge: T,
}

impl<T: Real> Circle<T> {
    /// The distance from the site to the circle's point at `t`.
    fn end(&self, t: T) -> T {
        self.end_at(t.sin_cos())
    }

    /// [`Circle::end`] at the parameter whose `(sin, cos)` is given.
    fn end_at(&self, (s, c): (T, T)) -> T {
        (self.w - (self.b1 * c + self.b2 * s) * self.scale).norm()
    }

    /// What [`Arc::near`] reads of the circle and the site, whatever
    /// the arc's window.
    fn near_side(&self) -> NearSide<'_, T> {
        let gap = ((self.off_axis - self.rho.abs()).abs() - self.dev).max(T::zero());
        NearSide {
            circle: self,
            in_azimuth: (self.h.powi(2) + (self.off_axis - self.rho.abs()).powi(2)).sqrt(),
            azimuth: self.azimuth(),
            floor: (self.h.powi(2) + gap.powi(2)).sqrt().max(self.gauge),
        }
    }

    /// The site's azimuth about the centre, as `ρ·(cos, sin)` of it.
    fn azimuth(&self) -> (T, T) {
        (
            self.scale * self.w.dot(self.b1),
            self.scale * self.w.dot(self.b2),
        )
    }
}

/// **The window-free terms of an arc's nearest distance from a site**
/// ([`Arc::near`]): the circle's nearest point in the site's azimuth,
/// that azimuth, and the whole conic's floor, the greater of its
/// annulus's and its gauge's. One site's
/// reading of many windows of one conic takes them once
/// ([`Pieced::nearest_from`]).
struct NearSide<'c, T: Real> {
    circle: &'c Circle<T>,
    in_azimuth: T,
    azimuth: (T, T),
    floor: T,
}

impl<T: Real> NearSide<'_, T> {
    /// [`Arc::near`] of the arc over `window`.
    fn over(&self, window: &ArcWindow<T>) -> T {
        let [lo, hi] = window.ends_sin_cos();
        let ends = self.circle.end_at(lo).min(self.circle.end_at(hi));
        let (x, y) = self.azimuth;
        let near = window.at_crest(x, y, self.in_azimuth, ends);
        (near - self.circle.dev).max(self.floor)
    }
}

#[derive(Clone, Copy, Debug)]
struct Slab<T: Real> {
    /// The axis line, its direction unit: the window is along it.
    axis: Line<T>,
    radius: T,
    window: ParamWindow<T>,
    /// A cylinder wall's least distance from the axis ([`Cover::wall`]):
    /// its level about the axis line, from here to `radius`. `None` for
    /// a solid slab.
    wall: Option<T>,
}

#[derive(Clone, Copy, Debug)]
struct Frustum<T: Real> {
    /// The axis line from the apex, its direction unit.
    axis: Line<T>,
    tan: T,
    window: ParamWindow<T>,
    /// A cone surface's least slope off the axis ([`Cover::cone`]). `None`
    /// for a solid frustum.
    wall: Option<T>,
}

/// A patch holds its torus's tube, whose radii are magnitudes, for the
/// bounds the whole tube serves, and its own signed radii for the closed
/// form, whose rectangle the signs place.
#[derive(Clone, Copy, Debug)]
struct Patch<T: Real> {
    tube: Tube<T>,
    major: T,
    minor: T,
    u: CoverSpan<T>,
    v: CoverSpan<T>,
}

/// The whole tube: its radii are magnitudes, taken once in
/// [`Tube::new`], because the region does not depend on their signs.
#[derive(Clone, Copy, Debug)]
struct Tube<T: Real> {
    frame: Frame<T>,
    major: T,
    minor: T,
    hub: Hub,
    /// Where the region is the carrier's surface alone, the level it
    /// lies at about its hub.
    shell: Option<Shell<T>>,
}

/// **A torus's or a sphere's surface as its tube holds it**: no point
/// nearer the hub than `inner` ([`Tube::shell_inner`]). The hub is the
/// tube's core, the circle of radius `major` round the frame's axis
/// through its origin, which for a sphere (`major = 0`) is its centre.
#[derive(Clone, Copy, Debug)]
struct Shell<T: Real> {
    inner: T,
}

/// **The site a tube is measured about** ([`Cover::about`]): its core
/// circle, which for no spine is the frame's origin, a sphere's centre.
/// Decided once, at [`Tube::new`], so a sphere is one spelling whichever
/// constructor built it: the two read the same distance where
/// `major = 0`.
#[derive(Clone, Copy, Debug)]
enum Hub {
    /// The frame's origin: a sphere's centre.
    Centre,
    /// The core circle.
    Core,
}

/// Whether every datum is a finite number: a constructor's screen, so a
/// cover names a bounded region whatever its data.
fn finite<T: Real>(xs: &[T]) -> bool {
    xs.iter().all(|&x| geom_core::is_finite_length(x))
}

/// **The largest `|coordinate|` of a box** `(lo, hi)` along the world
/// axes: a session box's reading of a cover, and the scale a foot's
/// rounding is relative to ([`crate::one_foot::with_reads`]).
pub fn box_reach<T: Real>((lo, hi): (Point3<T>, Point3<T>)) -> T {
    let origin = Point3::origin();
    (lo - origin).norm_inf().max((hi - origin).norm_inf())
}

fn finite_point<T: Real>(p: Point3<T>) -> bool {
    finite(&[p.x, p.y, p.z])
}

fn finite_vec<T: Real>(v: Vec3<T>) -> bool {
    finite(&[v.x, v.y, v.z])
}

fn finite_frame<T: Real>(f: &Frame<T>) -> bool {
    finite_point(f.origin()) && finite_vec(f.axis()) && finite_vec(f.u_ref())
}

/// `√λ_max` of the Gram matrix `[[A, C], [C, B]]`: the longest
/// `|cos t·x + sin t·y|` where it is `x`'s and `y`'s,
/// `(A + B)/2 + √(((A − B)/2)² + C²)` under the root, which is `1` for an
/// orthonormal pair. `A` and `B` are squared norms, which an enclosure
/// keeps non-negative where a self-dot product would not (`x·x` of an
/// enclosure about zero reaches below it).
fn gram_top<T: Real>(xx: T, yy: T, xy: T) -> T {
    let half = T::from_f64(0.5);
    ((xx + yy) * half + (((xx - yy) * half).powi(2) + xy.powi(2)).sqrt()).sqrt()
}

/// **A frame's radial direction `ρ(u) = cos u·u_ref + sin u·v_ref`
/// over the turn, against the direction `d`**: Gram bounds, the one
/// reading of them for every piece a frame turns. Each length is `1` and
/// `tilt` is `0` for a unit orthogonal frame and its own unit axis.
struct OffAxis<T: Real> {
    /// The longest `|ρ(u)|`.
    top: T,
    /// The shortest and longest `|ρ(u)|` off `d`'s line (not a number
    /// for a zero `d`).
    off: (T, T),
    /// The greatest `|ρ(u)·d|`, `√((u_ref·d)² + (v_ref·d)²)`: scaled by
    /// `|d|`, zero for a zero `d`.
    tilt: T,
}

impl<T: Real> OffAxis<T> {
    fn of(frame: &Frame<T>, d: Vec3<T>) -> Self {
        let (u, v) = (frame.u_ref(), frame.v_ref());
        let (p, q) = (off_line(u, d), off_line(v, d));
        let (top, low) = semi_axes(p, q);
        Self {
            top: semi_axes(u, v).0,
            off: (low, top),
            tilt: (u.dot(d).powi(2) + v.dot(d).powi(2)).sqrt(),
        }
    }
}

fn vec_of<T: Real>(p: Point3<T>) -> Vec3<T> {
    p - Point3::origin()
}

/// A free direction `v`'s part off the line direction `d` (a point's
/// offset from a line is [`Line::offset`]).
fn off_line<T: Real>(v: Vec3<T>, d: Vec3<T>) -> Vec3<T> {
    v - v.project_onto(d)
}

/// The box whose row `i` spans `±` the support along row `i`.
fn rows_box<T: Real>(axes: &BoxAxes<T>, support: impl Fn(Vec3<T>) -> T) -> (Point3<T>, Point3<T>) {
    let [a, b, c] = axes.rows();
    let span = |r: Vec3<T>| support_range(&support, r);
    let ((xl, xh), (yl, yh), (zl, zh)) = (span(a), span(b), span(c));
    (Point3::new(xl, yl, zl), Point3::new(xh, yh, zh))
}

/// **A support's range along `dir`**: its value along `−dir` negated and
/// along `dir`, from whatever point it is read from. The one spelling, for
/// [`Cover::range_along`], [`Core::through`] and every box.
fn support_range<T: Real>(support: &impl Fn(Vec3<T>) -> T, dir: Vec3<T>) -> (T, T) {
    (T::zero() - support(-dir), support(dir))
}

/// A ball, `(centre, radius)`.
type Ball<T> = (Point3<T>, T);

/// The ball of the two with the smaller radius: both hold the region, so
/// either serves, and where the scalar cannot tell them apart it holds
/// both candidates.
fn smaller<T: Real>(a: Ball<T>, b: Ball<T>) -> Ball<T> {
    let d = a.1 - b.1;
    let pick = |x: T, y: T| d.select_le_zero(x, y);
    (
        Point3::new(pick(a.0.x, b.0.x), pick(a.0.y, b.0.y), pick(a.0.z, b.0.z)),
        pick(a.1, b.1),
    )
}

/// **The one rule a ball is narrowed by**: a ball holding a region,
/// and the ball about the region's box, whichever is the narrower;
/// both hold it.
fn boxed<T: Real>(ball: Ball<T>, bx: (Point3<T>, Point3<T>)) -> Ball<T> {
    smaller(ball, box_ball(bx))
}

/// **A region's ball and its world box**: what [`Cover::ball`] reads of a
/// cover, held without the cover. A meet's and a hull's are their
/// operands', so an extent accumulated operand by operand is the one
/// [`Cover::extent`] reads of the cover accumulated so.
#[derive(Clone, Copy, Debug)]
pub struct Extent<T: Real> {
    ball: Ball<T>,
    bx: (Point3<T>, Point3<T>),
}

impl<T: Real> Extent<T> {
    /// A region's own ball, narrowed by the ball about its box ([`boxed`]).
    fn narrowed(own: Ball<T>, bx: (Point3<T>, Point3<T>)) -> Self {
        Self {
            ball: boxed(own, bx),
            bx,
        }
    }

    /// What lies in both: the narrower ball, and the lesser support along
    /// every row.
    #[must_use]
    pub fn meet(self, other: Self) -> Self {
        let ((lo, hi), (l, h)) = (self.bx, other.bx);
        Self::narrowed(smaller(self.ball, other.ball), (lo.max(l), hi.min(h)))
    }

    /// What lies in either: the ball about the two centres' midpoint, and
    /// the greater support along every row.
    #[must_use]
    pub fn hull(self, other: Self) -> Self {
        let ((c0, r0), (c1, r1)) = (self.ball, other.ball);
        let ((lo, hi), (l, h)) = (self.bx, other.bx);
        let c = c0.mid(c1);
        let r = ((c - c0).norm() + r0).max((c - c1).norm() + r1);
        Self::narrowed((c, r), (lo.min(l), hi.max(h)))
    }

    /// Every point within `pad` of the region ([`Cover::within`]): the
    /// ball's radius and the box's sides moved out by `pad`.
    fn within(self, pad: T) -> Self {
        let ((c, r), (lo, hi)) = (self.ball, self.bx);
        let out = Vec3::new(pad, pad, pad);
        Self {
            ball: (c, r + pad),
            bx: (lo - out, hi + out),
        }
    }

    /// **A ball holding the region**, as `(centre, radius)`
    /// ([`Cover::ball`]).
    pub fn ball(self) -> (Point3<T>, T) {
        self.ball
    }
}

/// The ball about a box's centre out to its corners.
fn box_ball<T: Real>((lo, hi): (Point3<T>, Point3<T>)) -> Ball<T> {
    let half = (hi - lo) * T::from_f64(0.5);
    let c = lo + half;
    let r = half.norm();
    (c, r)
}

/// The nearest a point of the world box `[lo, hi]` stands from `q`.
fn box_nearest<T: Real>((lo, hi): (Point3<T>, Point3<T>), q: Point3<T>) -> T {
    let axis = |l: T, h: T, x: T| (l - x).max(x - h).max(T::zero());
    Vec3::new(
        axis(lo.x, hi.x, q.x),
        axis(lo.y, hi.y, q.y),
        axis(lo.z, hi.z, q.z),
    )
    .norm()
}

/// The farthest a point of the world box `[lo, hi]` stands from `q`.
fn box_farthest<T: Real>((lo, hi): (Point3<T>, Point3<T>), q: Point3<T>) -> T {
    let axis = |l: T, h: T, x: T| (x - l).abs().max((h - x).abs());
    Vec3::new(
        axis(lo.x, hi.x, q.x),
        axis(lo.y, hi.y, q.y),
        axis(lo.z, hi.z, q.z),
    )
    .norm()
}

/// The nearest a ball stands from a site.
fn ball_nearest<T: Real>((c, r): Ball<T>, site: &Site<T>) -> T {
    (site.distance(c) - r).max(T::zero())
}

/// The farthest a ball stands from a site.
fn ball_farthest<T: Real>((c, r): Ball<T>, site: &Site<T>) -> T {
    site.distance(c) + r
}

impl<T: Real> Site<T> {
    /// How far `p` stands from the site: from the point, or from the line
    /// ([`Line::distance`]).
    fn distance(&self, p: Point3<T>) -> T {
        match self {
            Site::Point(q) => (p - *q).norm(),
            Site::Line(line) => line.distance(p),
        }
    }

    /// `p`, as a vector from the site: from the point, or off the line.
    fn relative(&self, p: Vec3<T>) -> Vec3<T> {
        match self {
            Site::Point(q) => p - vec_of(*q),
            Site::Line(line) => line.offset(Point3::origin() + p),
        }
    }

    /// A direction, as the site reads it: whole from a point, off the
    /// line from a line.
    fn direction(&self, v: Vec3<T>) -> Vec3<T> {
        match self {
            Site::Point(_) => v,
            Site::Line(line) => off_line(v, line.dir.get()),
        }
    }
}

impl<T: Real> Cover<T> {
    fn piece(piece: Piece<T>) -> Self {
        Self(Node::Piece(piece))
    }

    /// Exactly these points: a vertex set. `None` for no point or a
    /// coordinate that is not a finite number.
    pub fn points(points: Vec<Point3<T>>) -> Option<Self> {
        (!points.is_empty() && points.iter().all(|&p| finite_point(p)))
            .then(|| Self::piece(Piece::Points(points)))
    }

    /// The segment from `a` to `b`. `None` for a coordinate that is not a
    /// finite number.
    pub fn segment(a: Point3<T>, b: Point3<T>) -> Option<Self> {
        (finite_point(a) && finite_point(b)).then(|| Self::piece(Piece::Segment([a, b])))
    }

    /// The conic arc `origin + semi_u·cos t·u_ref + semi_v·sin t·v_ref`
    /// over `span`: a circle's or an ellipse's on its [`Frame`]. Any
    /// frame and either sign. `None` for a datum that is not a finite
    /// number.
    ///
    /// The arc over a window meets the whole conic's: both
    /// hold every point of the arc, and they round their reads apart
    /// (the window's ends and crests against the whole turn's), so the
    /// window's piece alone can read a far distance or a support an ulp
    /// past the whole conic's. The meet reads the lesser of each, so no
    /// reader of a cover built here reads past its whole conic. An arc
    /// read through its points ([`Self::arc_of`]) is not met so.
    pub fn arc(
        frame: &Frame<T>,
        (semi_u, semi_v): (T, T),
        span: impl Into<CoverSpan<T>>,
    ) -> Option<Self> {
        Self::arc_on(frame, (semi_u, semi_v), span.into())
    }

    /// [`Self::arc`], for the arcs a cover here is made of.
    fn arc_on(frame: &Frame<T>, (semi_u, semi_v): (T, T), span: CoverSpan<T>) -> Option<Self> {
        let piece = |span| {
            Self::piece(Piece::Arc(Arc {
                frame: *frame,
                semi_u,
                semi_v,
                span,
            }))
        };
        (finite_frame(frame) && finite(&[semi_u, semi_v]) && span.finite()).then(|| {
            let whole = piece(CoverSpan::Whole);
            match span {
                CoverSpan::Whole => whole,
                CoverSpan::Window(_) => piece(span).meet(whole),
            }
        })
    }

    /// **The arc of `ellipse` over `span`, read through its points**
    /// ([`Conic::cover_over`] hands an ellipse held on its arc here). The
    /// support is the ellipse's own extent ([`Conic::extent_along`]); the
    /// ball and the distances are read off its points and chords
    /// ([`HeldArc`]). So a short arc beside the anchor is covered at its
    /// own scale however far its centre lies.
    ///
    /// The arc is cut into four pieces whatever its length, and each is
    /// bounded out to its bulge, so over a long window this cover is
    /// looser than [`Self::arc`]'s by a piece's bulge either way, and it
    /// is not met with its whole conic's: a reader can read past the
    /// whole conic's extreme by that much. Its farthest from a point is
    /// read off its box as well, which is tight, and is the lesser of the
    /// two. `None` for a datum that is
    /// not a finite number.
    pub(crate) fn arc_of(ellipse: Ellipse<T>, span: CoverSpan<T>) -> Option<Self> {
        let (semi_u, semi_v) = ellipse.semi_axes();
        let stored = ellipse.point_at(span.ends().0) - Point3::origin();
        (finite_vec(stored)
            && finite_vec(ellipse.axis())
            && finite_vec(ellipse.plane_basis().0)
            && finite(&[semi_u, semi_v])
            && span.finite())
        .then(|| Self::piece(Piece::HeldArc(HeldArc { ellipse, span })))
    }

    /// **A cylinder's or a cone's chart rectangle**: the points
    /// `origin + h(v)·axis + ρ(v)·(cos u·u_ref + sin u·v_ref)` of the
    /// carrier on `frame`, `u` over `u`'s window and `v` between the two
    /// ends `ends = [(h, ρ) at one, (h, ρ) at the other]`, `h` and `ρ`
    /// affine in `v`, either sign of `ρ`. At each `u` the point moves
    /// on a segment between the two iso-`v` arcs, so the rectangle is in
    /// their convex hull ([`Cover::convex`]): each arc on the carrier's
    /// frame moved along its own axis to its height, of its signed
    /// radius, as [`Cover::arc`] holds it. [`Cover::slab`] and [`Cover::frustum`] are the carrier's solid
    /// over a whole turn; this is its surface over an azimuth window.
    /// `None` for a datum that is not a finite number.
    pub fn ruled(frame: &Frame<T>, ends: [(T, T); 2], u: ParamWindow<T>) -> Option<Self> {
        let arc = |(height, radius): (T, T)| {
            let frame = frame.translated(frame.axis() * height);
            Self::arc_on(&frame, (radius, radius), u.into())
        };
        Some(arc(ends[0])?.hull(arc(ends[1])?).convex())
    }

    /// **A spheroid's chart rectangle `u × v`**, its latitude zone where `u`
    /// is the whole channel: the points
    /// `centre + a·cos v·ρ(u) + c·sin v·axis`.
    ///
    /// `v` is cut in two. Over each half a meridian is an ellipse's arc, which
    /// lies in the triangle of its two ends and the point its tangents there
    /// meet at: `m` the half's middle and `w` its half width, the point of the
    /// ellipse at `m` moved out from the centre by `1/cos w`. Revolved over
    /// `u`, the triangle lies in the hull of the three arcs its corners run
    /// ([`Cover::ruled`]). It is as tight in `v` as the arc's sagitta, met with
    /// the whole carrier's slab, which a wide half's triangle leaves.
    ///
    /// The tangents meet only where `w` is under a quarter turn, and the
    /// canonical sheet is half a turn long, so a `v` that is not told to be at
    /// most `4` long takes the slab alone. `None` for a datum that is not a
    /// finite number.
    pub fn spheroid_patch(
        frame: &Frame<T>,
        radii: crate::SpheroidRadii<T>,
        u: impl Into<CoverSpan<T>>,
        v: ParamWindow<T>,
    ) -> Option<Self> {
        let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
        let u = u.into();
        if !(u.finite() && v.finite()) {
            return None;
        }
        let whole = Self::slab(
            frame.origin(),
            frame.axis_unit(),
            a,
            ParamWindow::new(T::zero() - c, c),
        )?;
        let long = v.hi - v.lo;
        if geom_core::size::le_zero(long - T::from_f64(4.0)) != Some(true) {
            return Some(whole);
        }
        let w = long * T::from_f64(0.25);
        let at = |v: T, out: T| {
            let (sin, cos) = v.sin_cos();
            Self::arc_on(
                &frame.translated(frame.axis() * (c * sin * out)),
                (a * cos * out, a * cos * out),
                u,
            )
        };
        let half = |lo: T, hi: T| {
            let meet = at(lo + w, T::one() / w.cos())?;
            Some(
                at(lo, T::one())?
                    .hull(at(hi, T::one())?)
                    .hull(meet)
                    .convex(),
            )
        };
        let middle = v.lo + w + w;
        Some(half(v.lo, middle)?.hull(half(middle, v.hi)?).meet(whole))
    }

    /// **The whole circle** `core` names ([`Core`]): its turn's region,
    /// which does not depend on where its seam is. The one construction
    /// of a circle a reader holds by its centre, axis and radius; a
    /// reader holding the carrier reads `Curve3::cover`. `None` for a
    /// datum that is not a finite number.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic restated on a frame the caller holds, or a point read about a centre an arc-held ellipse derives: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    pub fn circle(core: Core<T>) -> Option<Self> {
        // The axis the core holds, kept; a seam square to it by its basis.
        let axis = core.axis.dir;
        let frame = Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            core.axis.origin,
            axis,
            axis.get().orthonormal_basis().0,
        ));
        Self::arc(&frame, (core.radius, core.radius), CoverSpan::Whole)
    }

    /// The axial slab: the solid cylinder of radius `|radius|` about the
    /// axis from `origin + lo·axis` to `origin + hi·axis`. `None` for a
    /// datum that is not a finite number.
    pub fn slab(
        origin: Point3<T>,
        axis: UnitVec3<T>,
        radius: T,
        window: ParamWindow<T>,
    ) -> Option<Self> {
        (finite_point(origin) && finite_vec(axis.get()) && finite(&[radius]) && window.finite())
            .then(|| {
                Self::piece(Piece::Slab(Slab {
                    axis: Line { origin, dir: axis },
                    radius: radius.abs(),
                    window,
                    wall: None,
                }))
            })
    }

    /// **A cylinder's wall over the heights `within` spans**: the points
    /// `origin + r·ρ(u) + v·axis` of the cylinder on `frame`, for any
    /// frame and either sign of `r`, whose height along the unit axis
    /// lies in `within`'s range along it ([`Cover::range_along`]). Its
    /// points lie between `|r|` times the least and the greatest
    /// `|ρ(u)|` off the axis (Gram bounds, each `1` for a unit
    /// orthogonal frame): the wall's level about its axis line, which
    /// [`Cover::range_about`] from it reads. `None` for a datum, or a bound of
    /// `within`, that is not a finite number, an axis of zero length
    /// among them.
    pub fn wall(frame: &Frame<T>, radius: T, within: &Self) -> Option<Self> {
        let unit = UnitVec3::along(frame.axis());
        let axis = unit.get();
        let (lo, hi) = within.range_along(frame.origin(), axis);
        let window = ParamWindow::new(lo, hi);
        let (low, top) = OffAxis::of(frame, axis).off;
        let r = radius.abs();
        let (inner, outer) = (r * low, r * top);
        (finite_frame(frame) && finite_vec(axis) && finite(&[inner, outer]) && window.finite())
            .then(|| {
                Self::piece(Piece::Slab(Slab {
                    axis: Line {
                        origin: frame.origin(),
                        dir: unit,
                    },
                    radius: outer,
                    window,
                    wall: Some(inner),
                }))
            })
    }

    /// **A cone's surface whose boundary lies near `boundary`**: the stretch
    /// of its rulings between the least and the greatest foot of
    /// `boundary`'s points on the cone ([`Cover::cone_between`]). A connected
    /// part of the surface lies between its boundary's ends along the
    /// rulings, the apex in `boundary` where the part may hold it inside.
    ///
    /// **The boundary may stand off the cone, by its tolerance**, so where
    /// the surface ends is read along its own ruling and nowhere else. The
    /// foot of a point is no farther along than the point is moved, so an
    /// error in the boundary carries the end by no more than itself,
    /// whatever the slope. A height read off the boundary and multiplied
    /// by the slope would carry it by the slope times that, without bound
    /// as the cone flattens, and a radius divided by it as the cone thins.
    /// The two nappes are one plane within the tolerance where a point's
    /// height is within it and its radius is not: such a point's foot is
    /// taken on the side it stands on, and at height zero on both.
    ///
    /// `boundary` is the region itself and not its convex hull, which comes
    /// nearer the axis. `None` as [`Cover::cone_between`], and where a foot
    /// is not a finite number.
    pub fn cone(frame: &Frame<T>, slope: ConeSlope<T>, boundary: &Self) -> Option<Self> {
        let rulings = Rulings::of(frame, slope);
        let (lo, hi) = boundary.0.feet(&rulings);
        Self::cone_between(frame, slope, ParamWindow::new(lo, hi))
    }

    /// **A cone's surface over a stretch of its rulings**: the points
    /// `apex + s·g(u)` of the cone on `frame` (`apex` its origin), `g(u)` the
    /// unit direction of `cos α·axis + sin α·ρ(u)`, `tan α` the `slope`,
    /// whose length `s` along the ruling lies in `along`, signed by the
    /// nappe. A point stands `s·cos` high and `|s|·sin` off the axis at its
    /// ruling's slope, which is the cone's on a frame that is unit and
    /// orthogonal. A frame squares what states it, so it is one to its
    /// rounding (at `Interval`, over its enclosure), and the slope is held
    /// between two Gram bounds that say how far it is not. So the surface
    /// lies in the frustum ([`Cover::frustum`]) of the greater slope, and
    /// nowhere nearer the axis than the lesser, its wall, allows. Height and
    /// offset are read off the one length, so each is exact to its own
    /// rounding at every slope.
    ///
    /// It is measured about the axis and off the cone's two lines
    /// ([`Cover::about`]); it lies at no level about the axis. `None` for a
    /// datum or a window that is not a finite number, an axis of zero length
    /// among them, or where the generators are not decided to climb.
    pub fn cone_between(
        frame: &Frame<T>,
        slope: ConeSlope<T>,
        along: ParamWindow<T>,
    ) -> Option<Self> {
        let Rulings { axis, slope } = Rulings::of(frame, slope);
        let (one, other) = (slope.0.slope_sin_cos().1, slope.1.slope_sin_cos().1);
        let (lo, hi) = along.ordered();
        let window = ParamWindow::new((lo * one).min(lo * other), (hi * one).max(hi * other));
        (finite_frame(frame)
            && finite_vec(axis.dir.get())
            && finite(&[slope.0, slope.1])
            && window.finite())
        .then(|| {
            Self::piece(Piece::Frustum(Frustum {
                axis,
                tan: slope.1,
                window,
                wall: Some(slope.0),
            }))
        })
    }

    /// The cone frustum: every point `apex + t·axis + w` with `w ⊥ axis`,
    /// `|w| ≤ |t|·tan α` for the opening `slope`, and `t` in `window`.
    /// `None` for a datum that is not a finite number.
    pub fn frustum(
        apex: Point3<T>,
        axis: UnitVec3<T>,
        slope: ConeSlope<T>,
        window: ParamWindow<T>,
    ) -> Option<Self> {
        (finite_point(apex) && finite_vec(axis.get()) && window.finite()).then(|| {
            Self::piece(Piece::Frustum(Frustum {
                axis: Line {
                    origin: apex,
                    dir: axis,
                },
                tan: slope.get().abs(),
                window,
                wall: None,
            }))
        })
    }

    /// **A torus's chart rectangle `u × v`**, its latitude zone where
    /// `u` is the whole channel: the points
    /// `center + R·ρ(u) + r·(cos v·ρ(u) + sin v·axis)`,
    /// `ρ(u) = cos u·u_ref + sin u·(axis × u_ref)`, for any frame and
    /// either sign of `r`. A sphere's is `major = 0` with `v` its
    /// latitude.
    ///
    /// The closed form holds whatever the sign of the factor
    /// `R + r·cos v` over the window, so a spindle sheet's rectangle
    /// across its apex and a sphere's across its pole are patches too.
    /// `None` for a datum that is not a finite number.
    ///
    /// **A patch is a window, not a carrier reading**: it holds its tube
    /// solid and proposes no site ([`Cover::about`]). A reader that wants
    /// the carrier's level and core meets it with the carrier's whole
    /// surface ([`Cover::torus`], [`Cover::sphere`]), whose shell holds
    /// the one and proposes the other.
    /// [`Surface::cover_over`](crate::Surface::cover_over) hands out the
    /// bare patch: its support along a direction reads the window alone.
    pub fn patch(
        frame: &Frame<T>,
        (major, minor): (T, T),
        u: impl Into<CoverSpan<T>>,
        v: impl Into<CoverSpan<T>>,
    ) -> Option<Self> {
        let (u, v) = (u.into(), v.into());
        let tube = Tube::new(frame, major, minor)?;
        (u.finite() && v.finite()).then(|| {
            Self::piece(Piece::Patch(Patch {
                tube,
                major,
                minor,
                u,
                v,
            }))
        })
    }

    /// **The whole torus's tube**: every point
    /// `center + R·ρ(u) + r·(cos v·ρ(u) + sin v·axis)`, for any frame and
    /// either sign of either radius. `None` for a datum that is not a
    /// finite number.
    pub fn tube(frame: &Frame<T>, major: T, minor: T) -> Option<Self> {
        Tube::new(frame, major, minor).map(|t| Self::piece(Piece::Tube(t)))
    }

    /// **The whole torus's surface**: the points of [`Cover::tube`], its
    /// shell about its core, which [`Cover::range_about`] from it reads. `None`
    /// for a datum that is not a finite number.
    pub fn torus(frame: &Frame<T>, major: T, minor: T) -> Option<Self> {
        Tube::new(frame, major, minor).map(|t| Self::piece(Piece::Tube(t.shell())))
    }

    /// **The whole sphere's surface**: the points
    /// `center + r·(cos v·ρ(u) + sin v·axis)`, for any frame and either
    /// sign of `r`, the torus's of no spine, its shell about its
    /// centre, which [`Cover::range_about`] from it reads. `None` for a datum that
    /// is not a finite number.
    pub fn sphere(frame: &Frame<T>, radius: T) -> Option<Self> {
        Cover::torus(frame, T::zero(), radius)
    }

    /// The convex hull of a control net's points. `None` for no point or
    /// a coordinate that is not a finite number.
    pub fn net(points: Vec<Point3<T>>) -> Option<Self> {
        (!points.is_empty() && points.iter().all(|&p| finite_point(p)))
            .then(|| Self::piece(Piece::Net(points)))
    }

    /// What lies in both.
    #[must_use]
    pub fn meet(self, other: Self) -> Self {
        Self(match self.0 {
            Node::Meet(chain) => Node::Meet(chain.joined(other.0)),
            first => Node::Meet(Chain::of(first, other.0)),
        })
    }

    /// What lies in either.
    #[must_use]
    pub fn hull(self, other: Self) -> Self {
        Self(match self.0 {
            Node::Hull(chain) => Node::Hull(chain.joined(other.0)),
            first => Node::Hull(Chain::of(first, other.0)),
        })
    }

    /// **The region's convex hull**: what lies on a segment between two
    /// of its points. A face of a ruled carrier lies in its boundary's,
    /// which [`Cover::hull`] of the boundary's pieces does not hold.
    #[must_use]
    pub fn convex(self) -> Self {
        Self(Node::Convex(Box::new(self.0)))
    }

    /// **Every point within `pad` of the region**: the region widened by
    /// a geometric tolerance, such as the band a point of two regions'
    /// section is read within, which lies within the band of both and
    /// not on their meet. Each bound is the region's, moved out by `pad`
    /// (a support by `pad·|dir|`, a distance by `pad` either way, never
    /// below zero, a ball's radius and a box's sides by `pad`); a site of
    /// revolution it proposes is the region's, its level no longer
    /// claimed. `pad` is taken as a length: its magnitude is read.
    #[must_use]
    pub fn within(self, pad: T) -> Self {
        Self(Node::Within(Box::new(self.0), pad.abs()))
    }

    /// **The support along `dir`**: an upper bound on `x·dir` over the
    /// region, a coordinate in the world's frame. `dir` need not be unit;
    /// the support is linear in it. How far the region runs from a point
    /// is [`Cover::support_from`].
    pub fn support(&self, dir: Vec3<T>) -> T {
        self.support_from(Point3::origin(), dir)
    }

    /// **How far the region runs from `p` along `dir`**: an upper bound on
    /// `(x − p)·dir` over it, linear in `dir`, which need not be unit.
    ///
    /// Each piece's stored point (a control point, a centre, an axis's
    /// origin, an apex) is read less `p` before it is read along `dir`, so
    /// the reading's rounding is `dir`'s width times how far that point
    /// stands from `p`, and what the piece adds to it: a radius, a height.
    /// The world's origin is no part of it. On points, a segment, a net and
    /// an arc held on itself those are the region's own size and distance.
    /// The stored point of an arc held at its centre, a patch, a slab, a
    /// wall or a frustum can stand far off a small region of it
    /// (`work/embed/a-covers-range-is-rounded-at-its-pieces-stored-point-however-far-off-the-region-that-stands.md`).
    pub fn support_from(&self, p: Point3<T>, dir: Vec3<T>) -> T {
        self.0.support(p, dir)
    }

    /// **The cover of the region's middle, at `f64`**: each number it is stated
    /// by at the middle of its bracket, each direction and frame made afresh on
    /// those. It is no cover of this region, whose members it stands among: a
    /// place to look for a direction along, which a gap of the covers
    /// themselves then proves. `None` where a number has no middle.
    pub fn middle(&self) -> Option<Cover<f64>>
    where
        T: SpanLocate,
    {
        self.0.middle().map(Cover)
    }

    /// **Where [`Cover::support_from`] reads its height**, as an offset from
    /// `p`: a point that stands that far along `dir` in a unit orthogonal
    /// frame. It is a place to look from and no bound: a meet's is a point of
    /// the operand that bounds it, which the others need not hold, and where
    /// several points stand as far it is one of them or a point between.
    pub fn support_point_from(&self, p: Point3<T>, dir: Vec3<T>) -> Vec3<T> {
        self.0.support::<Tip<T>>(p, dir).at
    }

    /// **The region's range along `dir`, read from `p`**: the least and
    /// greatest `(x − p)·dir` any point of it can have, its support from
    /// `p` along `−dir` and `dir` ([`Cover::support_from`]); on a segment and
    /// a conic arc, the region's own range but for that rounding. Two regions
    /// compared along one direction are read from one point, whichever.
    pub fn range_along(&self, p: Point3<T>, dir: Vec3<T>) -> (T, T) {
        support_range(&|e| self.support_from(p, e), dir)
    }

    /// **The box in `axes`**: per row, the least and greatest coordinate
    /// any point of the region can have along it, as the low and high
    /// corners.
    pub fn box_in(&self, axes: &BoxAxes<T>) -> (Point3<T>, Point3<T>) {
        rows_box(axes, |e| self.support(e))
    }

    /// **The nearest the region stands from `site`**: a lower bound on the
    /// least distance of any of its points, never below zero.
    pub fn nearest_from(&self, site: &Site<T>) -> T {
        self.0.nearest_from(site)
    }

    /// **The farthest the region stands from `site`**: an upper bound on
    /// the greatest distance of any of its points.
    pub fn farthest_from(&self, site: &Site<T>) -> T {
        self.0.farthest_from(site)
    }

    /// **The nearest and farthest the region stands from `site`**, for a
    /// reader of both: [`Cover::nearest_from`] and
    /// [`Cover::farthest_from`].
    pub fn distance_range(&self, site: &Site<T>) -> (T, T) {
        (self.nearest_from(site), self.farthest_from(site))
    }

    /// **A ball holding the region**, as `(centre, radius)`: the tree's
    /// own ball, or the ball about the region's box where that is the
    /// narrower (a hull of many small pieces, whose balls combine about
    /// their centres' midpoints).
    pub fn ball(&self) -> (Point3<T>, T) {
        self.0.ball()
    }

    /// The region's [`Extent`].
    pub fn extent(&self) -> Extent<T> {
        self.0.extent()
    }

    /// **The sites the region is measured about**: every solid or
    /// surface of revolution a piece of it is proposes its own, a
    /// slab's, a cylinder wall's and a frustum's axis line
    /// ([`Cover::slab`], [`Cover::wall`], [`Cover::cone`],
    /// [`Cover::frustum`]) and a frustum's cone's two lines beside its
    /// axis ([`MeridianLine`]), a tube's or a torus's core, and a sphere's
    /// centre ([`Cover::tube`], [`Cover::torus`], [`Cover::sphere`]). A
    /// meet proposes both sides'; a hull and a convex hull none. A
    /// chart patch proposes none: it is a window met with its carrier's
    /// whole surface ([`Cover::patch`]), which proposes the core.
    /// Points, segments, arcs and nets propose none: a curve is read
    /// about its own axis by whoever holds it as a curve.
    ///
    /// A site proposes, and decides nothing: [`Cover::range_about`]
    /// from it is the bound. Where the piece that proposes it is a
    /// carrier's surface at a level about it (a cylinder's wall, a
    /// torus's or a sphere's shell), that is the level: `|r|` for a unit
    /// orthogonal frame and, on a torus, only where `|R| ≥ |r|`, since a
    /// spindle's points come nearer its core. A frustum's axis has no
    /// level; it is proposed all the same. A cone's own level is zero off
    /// one of its two lines, and which nappe a frustum stands on is not
    /// decided, so both are proposed. A meet's range reads every
    /// side, so a level one side holds survives a trim met with it.
    pub fn about(&self) -> Vec<Around<T>> {
        let mut sites = Vec::new();
        self.0.about(&mut sites);
        sites
    }

    /// **The nearest the region stands from `around`**:
    /// [`Cover::nearest_from`] from a line or a point.
    ///
    /// From a circle it is the first of [`Cover::range_about`]'s two, and
    /// the farthest is computed and dropped. Each end from a circle reads
    /// both ends of the region's range from the circle's axis line and its
    /// support both ways along it ([`Core::through`]), so an end read
    /// alone would save the last step and no more.
    pub fn nearest_about(&self, around: &Around<T>) -> T {
        match around {
            Around::Line(line) => self.nearest_from(&Site::Line(*line)),
            Around::Point(point) => self.nearest_from(&Site::Point(*point)),
            Around::Circle(core) => self.0.circle_range(core).0,
            Around::Meridian(line) => self.0.meridian_range(line).0,
        }
    }

    /// **The farthest the region stands from `around`**:
    /// [`Cover::farthest_from`] from a line or a point. From a circle it is
    /// the second of [`Cover::range_about`]'s two, the nearest computed and
    /// dropped, for the reason [`Cover::nearest_about`] gives.
    pub fn farthest_about(&self, around: &Around<T>) -> T {
        match around {
            Around::Line(line) => self.farthest_from(&Site::Line(*line)),
            Around::Point(point) => self.farthest_from(&Site::Point(*point)),
            Around::Circle(core) => self.0.circle_range(core).1,
            Around::Meridian(line) => self.0.meridian_range(line).1,
        }
    }

    /// **The nearest and farthest the region stands from `around`**: a
    /// lower bound on the measure of any of its points and an upper bound
    /// on the greatest. From a point or a line they are
    /// [`Cover::distance_range`]'s, and never below zero.
    ///
    /// Off a meridian line the two are signed ([`MeridianLine::offset`]). A
    /// piece of revolution is read ring by ring along its own axis, and any
    /// other through its distance range from the line's axis and its range
    /// along it.
    ///
    /// From a circle ([`Core`]), any region is bounded through its
    /// distance range from the circle's axis line and its support along
    /// the axis; a tube about a spine is bounded through its spine's,
    /// within its minor radius, and a shell through its level.
    pub fn range_about(&self, around: &Around<T>) -> (T, T) {
        match around {
            Around::Line(line) => self.distance_range(&Site::Line(*line)),
            Around::Point(point) => self.distance_range(&Site::Point(*point)),
            Around::Circle(core) => self.0.circle_range(core),
            Around::Meridian(line) => self.0.meridian_range(line),
        }
    }
}

impl<T: Real> Core<T> {
    /// The circle's distance range over a region read through its nearest
    /// and its farthest from the axis line and its support. Each end reads
    /// both of the two distances: the circle's radius may lie between them.
    /// The support is read from the circle's centre.
    fn through(
        &self,
        nearest: impl Fn(&Site<T>) -> T,
        farthest: impl Fn(&Site<T>) -> T,
        support: impl Fn(Vec3<T>) -> T,
    ) -> (T, T) {
        let line = Site::Line(self.axis);
        let (near, far) = (nearest(&line), farthest(&line));
        let a = self.axis.dir.get().normalize();
        let (below, above) = support_range(&support, a);
        let r = self.radius.abs();
        let outside = |x: T, lo: T, hi: T| (lo - x).max(x - hi).max(T::zero());
        let radial = (near - r).abs().max((far - r).abs());
        let height = below.abs().max(above.abs());
        (
            (outside(r, near, far).powi(2) + outside(T::zero(), below, above).powi(2)).sqrt(),
            (radial.powi(2) + height.powi(2)).sqrt(),
        )
    }

    /// The exact distance of a point from the circle.
    fn offset(&self, p: Point3<T>) -> T {
        let (t, rho) = self.axis.height_and_distance(p);
        ((rho - self.radius.abs()).powi(2) + t.powi(2)).sqrt()
    }
}

/// **A curve's span in pieces, read piece by piece**: each piece's
/// nearest from a site ([`Cover::nearest_from`]) and its
/// range along a direction ([`Cover::range_along`]), the values the
/// piece's own cover reads, with what does not depend on the site or
/// the direction taken once. A reader of many sites or directions
/// against many pieces of one curve (a face's stations against a shared
/// edge's locus) builds it once;
/// [`Curve3::pieces_over`](crate::Curve3::pieces_over) is its door.
#[derive(Clone, Debug)]
pub struct Pieced<T: Real>(Pieces<T>);

#[derive(Clone, Debug)]
enum Pieces<T: Real> {
    /// One conic's arcs on its frame, each as [`Cover::arc`] covers it:
    /// the whole conic's arc with the whole turn's window, `None` for
    /// a datum that is not a finite number, and each piece's window,
    /// `None` for an end that is not.
    Arcs {
        turn: Option<(Arc<T>, ArcWindow<T>)>,
        windows: Vec<Option<ArcWindow<T>>>,
    },
    /// Each piece's own cover, and that cover as its nearest from a
    /// point reads it; `None` for a piece with none.
    Covers(Vec<Option<Held<T>>>),
    /// Pieces whose covers are one `common` cover met with each
    /// piece's own: `None` for a piece with no cover, `Some(None)` for
    /// one covered by `common` alone. No piece has a cover where
    /// `common` is `None`.
    Met {
        common: Option<Held<T>>,
        each: Vec<Option<Option<Held<T>>>>,
    },
}

/// A cover, and that cover as its nearest from a point reads it.
type Held<T> = (Cover<T>, Near<T>);

/// `cover` with its point reading taken.
fn held<T: Real>(cover: Cover<T>) -> Held<T> {
    let near = Near::of(&cover.0);
    (cover, near)
}

/// A held cover's nearest from `site`.
fn held_near<T: Real>((cover, near): &Held<T>, site: &Site<T>) -> T {
    match site {
        Site::Point(q) => near.from(*q),
        Site::Line(_) => cover.nearest_from(site),
    }
}

/// **A cover as its nearest from a point reads it**
/// ([`Node::nearest_from`]): a net is read at its world
/// box and an arc held through its points at its four chords, their
/// bulges' lengths and its ellipse's gauge, which no point moves; a meet
/// and a hull fold their operands in order; any other node reads
/// itself.
#[derive(Clone, Debug)]
enum Near<T: Real> {
    Net((Point3<T>, Point3<T>)),
    Chords([(Point3<T>, Point3<T>, T); 4], EllipseGauge<T>),
    Meet(Vec<Near<T>>),
    Hull(Vec<Near<T>>),
    Node(Node<T>),
}

impl<T: Real> Near<T> {
    fn of(node: &Node<T>) -> Self {
        let each = |chain: &Chain<T>| chain.iter().map(Self::of).collect();
        match node {
            Node::Piece(Piece::Net(_)) => Self::Net(node.world_box()),
            Node::Piece(Piece::HeldArc(arc)) => Self::Chords(arc.chord_reaches(), arc.gauge()),
            Node::Meet(chain) => Self::Meet(each(chain)),
            Node::Hull(chain) => Self::Hull(each(chain)),
            other => Self::Node(other.clone()),
        }
    }

    fn from(&self, q: Point3<T>) -> T {
        let folded = |operands: &[Self], join: fn(T, T) -> T| {
            operands[1..]
                .iter()
                .fold(operands[0].from(q), |near, n| join(near, n.from(q)))
        };
        match self {
            Self::Net(world) => box_nearest(*world, q),
            Self::Chords(chords, gauge) => held_arc_nearest(chords, gauge, q),
            Self::Meet(operands) => folded(operands, T::max),
            Self::Hull(operands) => folded(operands, T::min),
            Self::Node(node) => node.nearest_from(&Site::Point(q)),
        }
    }
}

impl<T: Real> Pieced<T> {
    /// The arcs of the conic on `frame` over `windows`, each as
    /// [`Cover::arc`] covers it.
    pub(crate) fn arcs(
        frame: &Frame<T>,
        (semi_u, semi_v): (T, T),
        windows: &[ParamWindow<T>],
    ) -> Self {
        let turn = (finite_frame(frame) && finite(&[semi_u, semi_v])).then(|| {
            let arc = Arc {
                frame: *frame,
                semi_u,
                semi_v,
                span: CoverSpan::Whole,
            };
            (arc, CoverSpan::Whole.arc_window())
        });
        let windows = windows
            .iter()
            .map(|w| (turn.is_some() && w.finite()).then(|| ArcWindow::new(w.lo, w.hi)))
            .collect();
        Self(Pieces::Arcs { turn, windows })
    }

    /// Pieces each read through its own cover.
    pub(crate) fn covers(covers: impl IntoIterator<Item = Option<Cover<T>>>) -> Self {
        Self(Pieces::Covers(
            covers.into_iter().map(|cover| cover.map(held)).collect(),
        ))
    }

    /// Pieces each covered by `common` met with its own cover
    /// ([`Cover::meet`], `common` first): `None` in `each` for a piece
    /// with no cover, `Some(None)` for one `common` alone covers.
    pub(crate) fn met(
        common: Option<Cover<T>>,
        each: impl IntoIterator<Item = Option<Option<Cover<T>>>>,
    ) -> Self {
        Self(Pieces::Met {
            common: common.map(held),
            each: each
                .into_iter()
                .map(|piece| piece.map(|own| own.map(held)))
                .collect(),
        })
    }

    /// **Each piece's nearest from `site`**, in the pieces' order: a
    /// lower bound on the least distance of any of the piece's points,
    /// never below zero; `None` for a piece with no cover.
    pub fn nearest_from(&self, site: &Site<T>) -> Vec<Option<T>> {
        match &self.0 {
            Pieces::Arcs { turn, windows } => {
                let Some((arc, whole)) = turn else {
                    return vec![None; windows.len()];
                };
                // An arc's cover is its window's arc met with the whole
                // turn's: the site's circle and the turn's reading are
                // every piece's.
                let circle = arc.circle_about(site);
                let side = circle.near_side();
                let turn = side.over(whole);
                windows
                    .iter()
                    .map(|w| w.as_ref().map(|w| side.over(w).max(turn)))
                    .collect()
            }
            Pieces::Covers(covers) => covers
                .iter()
                .map(|piece| piece.as_ref().map(|piece| held_near(piece, site)))
                .collect(),
            Pieces::Met { common, each } => {
                let Some(common) = common else {
                    return vec![None; each.len()];
                };
                // A meet's nearest is the greatest of its operands',
                // and the common one's is every piece's.
                let shared = held_near(common, site);
                each.iter()
                    .map(|piece| {
                        piece.as_ref().map(|own| match own {
                            Some(own) => shared.max(held_near(own, site)),
                            None => shared,
                        })
                    })
                    .collect()
            }
        }
    }

    /// **Each piece's range along `dir`, read from `p`**, in the pieces'
    /// order ([`Cover::range_along`]); `None` for a piece with no cover.
    pub fn range_along(&self, p: Point3<T>, dir: Vec3<T>) -> Vec<Option<(T, T)>> {
        match &self.0 {
            Pieces::Arcs { turn, windows } => {
                let Some((arc, whole)) = turn else {
                    return vec![None; windows.len()];
                };
                // The harmonic along a direction and the whole turn's
                // support are every piece's.
                let along = |e: Vec3<T>| {
                    let harmonic = arc.harmonic_along(p, e);
                    (harmonic, Arc::support_over(whole, harmonic))
                };
                let (down, up) = (along(-dir), along(dir));
                windows
                    .iter()
                    .map(|w| {
                        w.as_ref().map(|w| {
                            let support = |(harmonic, turn): ((T, T, T), T)| {
                                Arc::support_over(w, harmonic).min(turn)
                            };
                            (T::zero() - support(down), support(up))
                        })
                    })
                    .collect()
            }
            Pieces::Covers(covers) => covers
                .iter()
                .map(|piece| piece.as_ref().map(|(cover, _)| cover.range_along(p, dir)))
                .collect(),
            Pieces::Met { common, each } => {
                let Some((common, _)) = common else {
                    return vec![None; each.len()];
                };
                // A meet's support is the least of its operands'.
                let (down, up) = (common.support_from(p, -dir), common.support_from(p, dir));
                each.iter()
                    .map(|piece| {
                        piece.as_ref().map(|own| match own {
                            Some((own, _)) => (
                                T::zero() - down.min(own.support_from(p, -dir)),
                                up.min(own.support_from(p, dir)),
                            ),
                            None => (T::zero() - down, up),
                        })
                    })
                    .collect()
            }
        }
    }
}

// sole-bounds: payload — `Cover::aabb`: the cover's world box read at its brackets' outer ends, an
// f64 box and nothing else; a dual's bracket is its value channel's
impl<T: Bounds> Cover<T> {
    /// **The world box, bracketed and padded by `pad`**: each end of
    /// [`Cover::box_in`] at [`BoxAxes::World`] taken at its bracket's outer
    /// end, then [`Aabb::padded`]. A bound that does not certify in any
    /// lane makes the whole box the poison box ([`Aabb::padded`] spreads
    /// it), which overlaps everything. **At a zero pad every side is still one ulp
    /// out** ([`Aabb::padded`] steps): a reader that needs the cover's own
    /// bounds reads [`Cover::box_in`].
    pub fn aabb(&self, pad: f64) -> Aabb {
        padded_box(self.box_in(&BoxAxes::World), pad)
    }
}

/// The world box `(lo, hi)` as [`Cover::aabb`] brackets and pads it, for a
/// caller that reads [`Cover::box_in`] too.
// sole-bounds: payload — `Cover::aabb`'s reading of a box already taken
pub fn padded_box<T: Bounds>((lo, hi): (Point3<T>, Point3<T>), pad: f64) -> Aabb {
    let low = |x: T| x.ends().map_or(f64::NAN, Ends::lo);
    let high = |x: T| x.ends().map_or(f64::NAN, Ends::hi);
    Aabb {
        min_x: low(lo.x),
        min_y: low(lo.y),
        min_z: low(lo.z),
        max_x: high(hi.x),
        max_y: high(hi.y),
        max_z: high(hi.z),
    }
    .padded(pad)
}

/// **A chain's reading, folded left to right**: `read` of each operand,
/// joined by `join` in the order they were built, `((x0 ⋅ x1) ⋅ x2) ⋅ …`,
/// the left-deep form's own order ([`Node`]).
fn fold<T: Real, R>(chain: &Chain<T>, read: impl Fn(&Node<T>) -> R, join: impl Fn(R, R) -> R) -> R {
    let Operands { first, rest, .. } = &*chain.0;
    rest.iter().fold(read(first), |acc, n| join(acc, read(n)))
}

/// **What a support is read for**: its height (`T`), or its height and the
/// point there ([`Tip`]). Each shape states the two together, once, and a
/// reader of the height alone makes no point.
trait Support<T: Real>: Sized {
    /// The height `height`, which the shape reaches at `point`, an offset
    /// from where the support is read.
    fn reached(height: T, point: impl FnOnce() -> Vec3<T>) -> Self;
    /// The farther of the two: of a hull, or of a shape's own candidates.
    fn farther(self, other: Self) -> Self;
    /// The nearer of the two: of a meet.
    fn nearer(self, other: Self) -> Self;
    /// The height counted from `base`, for a shape that compares its
    /// candidates about its own stored point: `base + height`, the point as
    /// it is.
    fn above(self, base: T) -> Self;
    /// Of the region widened by `pad`, read along `e`: farther by `pad·|e|`,
    /// at the point `pad` past this one.
    fn widened(self, pad: T, e: Vec3<T>) -> Self;
}

impl<T: Real> Support<T> for T {
    fn reached(height: T, _: impl FnOnce() -> Vec3<T>) -> Self {
        height
    }
    fn farther(self, other: Self) -> Self {
        self.max(other)
    }
    fn nearer(self, other: Self) -> Self {
        self.min(other)
    }
    fn above(self, base: T) -> Self {
        base + self
    }
    fn widened(self, pad: T, e: Vec3<T>) -> Self {
        self + pad * e.norm()
    }
}

/// A support's height and the point it is reached at, as an offset from where
/// the support is read ([`Cover::support_point_from`]).
#[derive(Clone, Copy, Debug)]
struct Tip<T: Real> {
    height: T,
    at: Vec3<T>,
}

impl<T: Real> Tip<T> {
    /// `le` where `by` is at most zero, `gt` where it is more.
    fn pick(by: T, le: Self, gt: Self) -> Self {
        let pick = |x: T, y: T| by.select_le_zero(x, y);
        Self {
            height: pick(le.height, gt.height),
            at: Vec3::new(
                pick(le.at.x, gt.at.x),
                pick(le.at.y, gt.at.y),
                pick(le.at.z, gt.at.z),
            ),
        }
    }
}

impl<T: Real> Support<T> for Tip<T> {
    fn reached(height: T, point: impl FnOnce() -> Vec3<T>) -> Self {
        Self {
            height,
            at: point(),
        }
    }
    fn farther(self, other: Self) -> Self {
        Self::pick(other.height - self.height, self, other)
    }
    fn nearer(self, other: Self) -> Self {
        Self::pick(self.height - other.height, self, other)
    }
    fn above(self, base: T) -> Self {
        Self {
            height: base + self.height,
            ..self
        }
    }
    fn widened(self, pad: T, e: Vec3<T>) -> Self {
        let length = e.norm();
        Self {
            height: self.height + pad * length,
            at: self.at + or_none(e, length) * pad,
        }
    }
}

/// `v` over `length`, and zero where `length` is: the direction square to an
/// axis that a support along the axis does not have, where any will do.
fn or_none<T: Real>(v: Vec3<T>, length: T) -> Vec3<T> {
    v * (T::one() / length.max(T::from_f64(f64::MIN_POSITIVE)))
}

impl<T: Real> Node<T> {
    /// [`Cover::middle`].
    fn middle(&self) -> Option<Node<f64>>
    where
        T: SpanLocate,
    {
        let chain = |chain: &Chain<T>| {
            let first = chain.0.first.middle()?;
            let rest = chain.0.rest.iter().map(Self::middle);
            Some(Chain(sync::Arc::new(Operands {
                first,
                rest: rest.collect::<Option<_>>()?,
                extent: OnceLock::new(),
            })))
        };
        Some(match self {
            Node::Piece(p) => Node::Piece(p.middle()?),
            Node::Meet(nodes) => Node::Meet(chain(nodes)?),
            Node::Hull(nodes) => Node::Hull(chain(nodes)?),
            Node::Convex(inner) => Node::Convex(Box::new(inner.middle()?)),
            Node::Within(inner, pad) => Node::Within(Box::new(inner.middle()?), pad.middle()?),
        })
    }

    /// [`Cover::support_from`], and [`Cover::support_point_from`].
    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        match self {
            Node::Piece(p) => p.support(from, e),
            Node::Meet(chain) => fold(chain, |n| n.support(from, e), S::nearer),
            Node::Hull(chain) => fold(chain, |n| n.support(from, e), S::farther),
            Node::Convex(inner) => inner.support(from, e),
            Node::Within(inner, pad) => inner.support::<S>(from, e).widened(*pad, e),
        }
    }

    fn world_box(&self) -> (Point3<T>, Point3<T>) {
        rows_box(&BoxAxes::World, |e| self.support(Point3::origin(), e))
    }

    fn nearest_from(&self, site: &Site<T>) -> T {
        match self {
            Node::Piece(p) => p.nearest_from(site),
            Node::Meet(chain) => fold(chain, |n| n.nearest_from(site), T::max),
            Node::Hull(chain) => fold(chain, |n| n.nearest_from(site), T::min),
            // The hull's least is its box's or its ball's.
            Node::Convex(inner) => {
                let ball = ball_nearest(inner.ball(), site);
                match site {
                    Site::Point(q) => box_nearest(self.world_box(), *q).max(ball),
                    Site::Line(_) => ball,
                }
            }
            Node::Within(inner, pad) => (inner.nearest_from(site) - *pad).max(T::zero()),
        }
    }

    fn farthest_from(&self, site: &Site<T>) -> T {
        match self {
            Node::Piece(p) => p.farthest_from(site),
            Node::Meet(chain) => fold(chain, |n| n.farthest_from(site), T::min),
            Node::Hull(chain) => fold(chain, |n| n.farthest_from(site), T::max),
            // A distance from a point or a line is convex, so its
            // greatest over the hull is its greatest over the region.
            Node::Convex(inner) => inner.farthest_from(site),
            Node::Within(inner, pad) => inner.farthest_from(site) + *pad,
        }
    }

    fn about(&self, sites: &mut Vec<Around<T>>) {
        match self {
            Node::Piece(p) => sites.extend(p.about()),
            Node::Meet(chain) => {
                for n in chain.iter() {
                    n.about(sites);
                }
            }
            // A widened region keeps its sites, which propose and decide
            // nothing; its range about them is its own ([`Node::circle_range`]).
            Node::Within(inner, _) => inner.about(sites),
            Node::Hull(_) | Node::Convex(_) => {}
        }
    }

    fn ball(&self) -> Ball<T> {
        self.extent().ball
    }

    /// **The node's ball and its world box**, built in one pass. A chain
    /// is read as its left-deep form ([`fold`]), so each prefix is a node
    /// of its own, its ball narrowed by its own box.
    fn extent(&self) -> Extent<T> {
        match self {
            Node::Piece(p) => Extent::narrowed(p.shape_ball(), p.world_box()),
            Node::Meet(chain) => chain.extent(Extent::meet),
            Node::Hull(chain) => chain.extent(Extent::hull),
            Node::Convex(inner) => inner.extent(),
            Node::Within(inner, pad) => inner.extent().within(*pad),
        }
    }
}

impl<T: Real> Node<T> {
    /// **A range read over the node**, the least and the greatest of one
    /// measure: `piece` of each piece, the narrower ends of a meet's two
    /// sides and the wider of a hull's, and `convex` of a convex hull, given
    /// the hull and what it is the hull of, and `within` of a region
    /// widened by a length ([`Cover::within`]), given the widened node, the
    /// region and the length.
    fn range(
        &self,
        piece: &impl Fn(&Piece<T>) -> (T, T),
        convex: &impl Fn(&Self, &Self) -> (T, T),
        within: &impl Fn(&Self, &Self, T) -> (T, T),
    ) -> (T, T) {
        match self {
            Node::Piece(p) => piece(p),
            Node::Meet(chain) => fold(
                chain,
                |n| n.range(piece, convex, within),
                |(n0, f0), (n1, f1)| (n0.max(n1), f0.min(f1)),
            ),
            Node::Hull(chain) => fold(
                chain,
                |n| n.range(piece, convex, within),
                |(n0, f0), (n1, f1)| (n0.min(n1), f0.max(f1)),
            ),
            Node::Within(inner, pad) => within(self, inner, *pad),
            Node::Convex(inner) => convex(self, inner),
        }
    }

    fn circle_range(&self, core: &Core<T>) -> (T, T) {
        self.range(
            &|p| p.circle_range(core),
            // A circle's distance is not convex, so the hull is read
            // whole.
            &|hull, _| {
                core.through(
                    |line| hull.nearest_from(line),
                    |line| hull.farthest_from(line),
                    |e| hull.support(core.axis.origin, e),
                )
            },
            // A distance changes by no more than a point moves.
            &|_, inner, pad| {
                let (near, far) = inner.circle_range(core);
                ((near - pad).max(T::zero()), far + pad)
            },
        )
    }

    fn meridian_range(&self, line: &MeridianLine<T>) -> (T, T) {
        self.range(
            &|p| p.meridian_range(line),
            // The measure is convex, so its greatest over the hull is its
            // greatest over the region; its least is read off the hull's
            // own bounds.
            &|hull, inner| {
                let heights = heights_on(&line.axis, |from, e| hull.support(from, e));
                let near = hull.nearest_from(&Site::Line(line.axis));
                (line.least_over(near, heights), inner.meridian_range(line).1)
            },
            // The measure changes by no more than a point moves
            // ([`MeridianLine`]), and it is signed.
            &|_, inner, pad| {
                let (least, greatest) = inner.meridian_range(line);
                (least - pad, greatest + pad)
            },
        )
    }

    /// The lengths along their rulings of the feet of the node's points on a
    /// cone ([`Rulings::feet`]).
    fn feet(&self, rulings: &Rulings<T>) -> (T, T) {
        // Read off the node's own bounds, which hold for any region. A foot
        // steps across the apex as its point does, so a widened region is
        // read so too, off its widened bounds.
        let bounds = |node: &Self| {
            let site = Site::Line(rulings.axis);
            let far = node.farthest_from(&site);
            rulings.feet(
                heights_on(&rulings.axis, |from, e| node.support(from, e)),
                node.nearest_from(&site),
                (far, far),
            )
        };
        self.range(
            &|p| p.feet(rulings),
            &|hull, _| bounds(hull),
            &|widened, _, _| bounds(widened),
        )
    }
}

/// The range along `axis`'s direction, from its origin, of the region whose
/// support from a point along a direction is `support`.
fn heights_on<T: Real>(axis: &Line<T>, support: impl Fn(Point3<T>, Vec3<T>) -> T) -> (T, T) {
    support_range(&|e| support(axis.origin, e), axis.dir.get().normalize())
}

impl<T: Real> Tube<T> {
    fn new(frame: &Frame<T>, major: T, minor: T) -> Option<Self> {
        // An exact zero is no spine (a sphere): its core circle is its
        // centre, one spelling.
        let hub = if geom_core::is_exact_zero(major) {
            Hub::Centre
        } else {
            Hub::Core
        };
        (finite_frame(frame) && finite(&[major, minor])).then(|| Self {
            frame: *frame,
            major: major.abs(),
            minor: minor.abs(),
            hub,
            shell: None,
        })
    }

    /// The tube's surface alone, at its level about its hub.
    fn shell(self) -> Self {
        Self {
            shell: Some(Shell {
                inner: self.shell_inner(),
            }),
            ..self
        }
    }

    /// **The least distance of the surface from its core**, the circle
    /// `C` of radius `R` about the axis line through the origin. A point
    /// `c + k·ρ(u) + r·sin v·a`, `k = R + r·cos v`, stands
    /// `|(k·s − R, k·τ·cos u + r·α·sin v)|` from `C` where `k ≥ 0`, with
    /// `s = |ρ(u)|` off the axis, `α = |a|` and `τ = u_ref·â`. That is
    /// `r·(s·cos v, α·sin v)`, at least `r·min(s, α)` long, plus
    /// `(R·(s − 1), k·τ·cos u)`, at most `R·|s − 1| + (R + r)·|τ|`
    /// long, with `s` between the Gram bounds of `u_ref` and `v_ref` off
    /// the axis and `|τ|` within their tilt ([`OffAxis`]): `r` for a unit
    /// orthogonal frame. `k ≥ 0` holds where `R ≥ r`; where `R = 0` the
    /// first component's sign does not change the length; otherwise (a
    /// spindle) zero. So the bound drops to zero as `R` passes below `r`:
    /// a step, and the sound side of it, since a spindle's points reach
    /// its core.
    fn shell_inner(&self) -> T {
        let (r, big) = (self.minor, self.major);
        let (unit, alpha) = self.frame.axis().direction_and_length();
        let OffAxis {
            off: (low, top),
            tilt: tau,
            ..
        } = OffAxis::of(&self.frame, unit);
        let one = T::one();
        let spread = (one - low).abs().max((top - one).abs());
        let error = big * spread + (big + r) * tau;
        let inner = (r * low.min(alpha) - error).max(T::zero());
        big.select_le_zero(inner, (r - big).select_le_zero(inner, T::zero()))
    }

    /// The site the tube is measured about ([`Hub`]).
    fn hub(&self) -> Around<T> {
        match self.hub {
            Hub::Centre => Around::Point(self.frame.origin()),
            Hub::Core => Around::Circle(self.core()),
        }
    }

    /// The core circle a shell's level is read from.
    fn core(&self) -> Core<T> {
        Core {
            axis: self.frame.axis_line(),
            radius: self.major,
        }
    }

    /// `e`'s components along `u_ref`, `v_ref` and the axis.
    fn components(&self, e: Vec3<T>) -> (T, T, T) {
        (
            self.frame.u_ref().dot(e),
            self.frame.v_ref().dot(e),
            self.frame.axis().dot(e),
        )
    }

    /// The whole tube's support from `from`: `c·e + |R|·M + |r|·√(M² + aₑ²)`,
    /// `M` the norm of `e`'s components along `u_ref` and `v_ref`. A point of
    /// the torus is `c + R·ρ + r·(cos v·ρ + sin v·axis)` and `ρ·e`
    /// reaches `±M` round the turn, so the bound is attained for any
    /// frame and either sign: `R·|e⊥| + r` along a unit `e` in a unit
    /// orthogonal frame. `c` is the centre less `from`.
    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        let (p, q, a) = self.components(e);
        let m = (p.powi(2) + q.powi(2)).sqrt();
        let whole = (m.powi(2) + a.powi(2)).sqrt();
        let reach = self.major * m + self.minor * whole;
        let centre = self.frame.origin() - from;
        S::reached(centre.dot(e) + reach, || {
            let out = self.frame.u_ref() * p + self.frame.v_ref() * q;
            let tube = or_none(out + self.frame.axis() * a, whole);
            centre + or_none(out, m) * self.major + tube * self.minor
        })
    }

    /// The longest radial direction `|ρ(u)|`, and the longest tube offset
    /// `|cos v·ρ(u) + sin v·axis|` over the turn: Gram bounds, each `1`
    /// for a unit orthogonal frame. The second reads `|ρ|² ≤ ρ_max²` and
    /// `|ρ·axis| ≤ √((u_ref·a)² + (v_ref·a)²)`, in which the Gram bound is
    /// non-decreasing.
    fn reaches(&self) -> (T, T) {
        let a = self.frame.axis();
        let OffAxis { top: rho, tilt, .. } = OffAxis::of(&self.frame, a);
        (rho, gram_top(rho.powi(2), a.norm_squared(), tilt))
    }

    fn ball(&self) -> Ball<T> {
        let (rho, off) = self.reaches();
        let r = self.major * rho + self.minor * off;
        (self.frame.origin(), r)
    }

    /// The spine circle's range from a circle, read through the spine
    /// alone ([`Core::through`]), less and plus the longest tube offset.
    fn circle_range(&self, core: &Core<T>) -> (T, T) {
        let spine = self.spine();
        let (near, far) = core.through(
            |line| spine.nearest_from(line),
            |line| spine.farthest_from(line),
            |e| spine.support(core.axis.origin, e),
        );
        let tube = self.offset();
        let near = (near - tube).max(T::zero());
        let near = self
            .shell
            .map_or(near, |shell| near.max(shell.inner - self.reach_to(core)));
        (near, far + tube)
    }

    /// **An upper bound on how far a point of `other` stands from the
    /// core**, so that a shell's points stand at least `inner` less it
    /// from `other`. A point `c' + R'·w'` of `other`, `w'` unit normal to
    /// its axis, lies within `|c' − c| + |R' − R| + R·|w' − w|` of the
    /// core's point `c + R·w`, `w` the unit projection of `w'` normal to
    /// the core's axis, and `|w' − w| ≤ 2·|â × â'|`.
    fn reach_to(&self, other: &Core<T>) -> T {
        let own = self.core();
        let turn = own
            .axis
            .dir
            .get()
            .normalize()
            .cross(other.axis.dir.get().normalize())
            .norm();
        (other.axis.origin - own.axis.origin).norm()
            + (other.radius.abs() - own.radius).abs()
            + own.radius * turn * T::from_f64(2.0)
    }

    /// The spine circle, whole.
    fn spine(&self) -> Arc<T> {
        Arc {
            frame: self.frame,
            semi_u: self.major,
            semi_v: self.major,
            span: CoverSpan::Whole,
        }
    }

    /// The spine circle's nearest ([`Arc::nearest_from`], which holds any
    /// frame), less the longest tube offset.
    ///
    /// A shell's points stand at least `inner` from the core, so at
    /// least `inner` less the core's distance from a point site.
    fn nearest_from(&self, site: &Site<T>) -> T {
        let near = self.spine().nearest_from(site);
        let near = (near - self.offset()).max(T::zero());
        match (self.shell, site) {
            (Some(shell), Site::Point(q)) => near.max(shell.inner - self.core().offset(*q)),
            _ => near,
        }
    }

    /// The spine circle's farthest ([`Arc::farthest_from`]) plus the
    /// longest tube offset.
    fn farthest_from(&self, site: &Site<T>) -> T {
        self.spine().farthest_from(site) + self.offset()
    }

    /// The longest tube offset, as a length ([`Self::reaches`]).
    fn offset(&self) -> T {
        self.minor * self.reaches().1
    }
}

impl<T: Real> Patch<T> {
    /// `c·e + max over g ∈ {g₀, g₁} of (R·g + B(g))`: `[g₀, g₁]` the
    /// range of `g = p·cos u + q·sin u` over the azimuth window and
    /// `B(g)` the greatest `r·(g·cos v + a·sin v)` over the latitude
    /// window, `r`'s sign inside the harmonic. At each `v` the scalar
    /// `R·g + r·(g·cos v + a·sin v)` is affine in `g`, so over
    /// `[g₀, g₁]` it is greatest at an end whatever the sign of its
    /// slope `R + r·cos v`: this is the rectangle's own support. Where
    /// the slope is non-negative at every `v` (a ring torus, a sphere's
    /// latitude chart) `g₁` is the greater. `c` is the centre less `from`.
    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        let t = &self.tube;
        let (p, q, a) = t.components(e);
        let u = self.u.arc_window();
        let (g0, g1) = u.extent(T::zero(), p, q);
        let v = self.v.arc_window();
        let centre = t.frame.origin() - from;
        // The azimuth that reads `g`: the crest of `(p, q)`, or of its reverse.
        let at = |g: T, (p, q): (T, T)| {
            let (vp, vq) = (self.minor * g, self.minor * a);
            let height = self.major * g + v.extent(T::zero(), vp, vq).1;
            S::reached(height, || {
                let ((cu, su), (cv, sv)) = (u.crest(p, q), v.crest(vp, vq));
                let out = t.frame.u_ref() * cu + t.frame.v_ref() * su;
                centre + out * (self.major + self.minor * cv) + t.frame.axis() * (self.minor * sv)
            })
        };
        at(g0, (-p, -q))
            .farther(at(g1, (p, q)))
            .above(centre.dot(e))
    }
}

impl<T: Real> Slab<T> {
    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        let (lo, hi) = self.window.ordered();
        let axis = self.axis.dir.get();
        let ae = axis.dot(e);
        let room = axis.cross(e).norm();
        let foot = self.axis.origin - from;
        let height = foot.dot(e) + (lo * ae).max(hi * ae) + self.radius * room;
        S::reached(height, || {
            let t = ae.select_le_zero(lo, hi);
            foot + axis * t + or_none(e - axis * ae, room) * self.radius
        })
    }

    /// The least distance from the axis: a wall's, or zero.
    fn inner(&self) -> T {
        self.wall.unwrap_or_else(T::zero)
    }

    /// The slab's exact nearest from a point: a point `ρ` off the axis
    /// stands at least `|s − ρ|` from one `s` off it. Reads the axis as
    /// unit.
    fn nearest_from_point(&self, q: Point3<T>) -> T {
        let (lo, hi) = self.window.ordered();
        let (h, rho) = self.axis.height_and_distance(q);
        let dh = (lo - h).max(h - hi).max(T::zero());
        let radial = (rho - self.radius).max(self.inner() - rho).max(T::zero());
        (dh.powi(2) + radial.powi(2)).sqrt().max(T::zero())
    }

    /// The slab's exact farthest from a point. Reads the axis as unit.
    fn farthest_from_point(&self, q: Point3<T>) -> T {
        let (lo, hi) = self.window.ordered();
        let (h, rho) = self.axis.height_and_distance(q);
        let fh = (h - lo).abs().max((h - hi).abs());
        (fh.powi(2) + (rho + self.radius).powi(2)).sqrt()
    }

    /// **The slab's range off a meridian line** ([`Rings`]). `|w|` is the
    /// same all along the axis, `D` is convex and `H` affine there, so each
    /// extreme is at an end.
    fn meridian_range(&self, line: &MeridianLine<T>) -> (T, T) {
        let (rings, [f, g]) = (Rings::about(&self.axis, line), self.ends());
        let w = (self.inner(), self.radius);
        (
            rings.least(f, w).min(rings.least(g, w)),
            rings.greatest(f, w.1).max(rings.greatest(g, w.1)),
        )
    }

    /// The axis's points at the window's two ends.
    fn ends(&self) -> [Point3<T>; 2] {
        let (lo, hi) = self.window.ordered();
        [lo, hi].map(|t| self.axis.origin + self.axis.dir.get() * t)
    }

    /// The nearest from a site. From a line it is the greater of the
    /// ball's and the slab's own off the line's axis ([`Self::meridian_range`]).
    fn nearest_from(&self, site: &Site<T>) -> T {
        match site {
            Site::Point(q) => self.nearest_from_point(*q),
            Site::Line(line) => {
                let level = self.meridian_range(&MeridianLine::of_axis(*line)).0;
                ball_nearest(self.ball(), site).max(level.max(T::zero()))
            }
        }
    }

    /// The farthest from a site. From a line it is the lesser of the
    /// ball's and the slab's own ([`Self::meridian_range`]).
    fn farthest_from(&self, site: &Site<T>) -> T {
        match site {
            Site::Point(q) => self.farthest_from_point(*q),
            Site::Line(line) => {
                let level = self.meridian_range(&MeridianLine::of_axis(*line)).1;
                ball_farthest(self.ball(), site).min(level)
            }
        }
    }

    fn ball(&self) -> Ball<T> {
        let (lo, hi) = self.window.ordered();
        let half = T::from_f64(0.5);
        let c = self.axis.origin + self.axis.dir.get() * ((lo + hi) * half);
        let r = (((hi - lo) * half).powi(2) + self.radius.powi(2)).sqrt();
        (c, r)
    }
}

impl<T: Real> Frustum<T> {
    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        let (lo, hi) = self.window.ordered();
        let axis = self.axis.dir.get();
        let ae = axis.dot(e);
        let room = axis.cross(e).norm();
        let k = self.tan * room;
        let apex = self.axis.origin - from;
        // Convex in `t`, so greatest at an end.
        let at = |t: T| {
            S::reached(t * ae + t.abs() * k, || {
                apex + axis * t + or_none(e - axis * ae, room) * (t.abs() * self.tan)
            })
        };
        at(lo).farther(at(hi)).above(apex.dot(e))
    }

    /// The slab the frustum lies in: its widest radius over the window,
    /// and a wall's narrowest.
    fn slab(&self) -> Slab<T> {
        let (lo, hi) = self.window.ordered();
        let least = lo.max(T::zero() - hi).max(T::zero());
        Slab {
            axis: self.axis,
            radius: self.window.reach() * self.tan,
            window: self.window,
            wall: self.wall.map(|tan| least * tan),
        }
    }

    /// **The frustum's range off a meridian line** ([`Rings`]). `|w|` lies
    /// in `|t|·[wall, tan]`. The greatest is convex in `t`, so it is at an
    /// end; the least is concave on each side of the apex, so it is at an
    /// end or at the apex, read at the window's point nearest it.
    fn meridian_range(&self, line: &MeridianLine<T>) -> (T, T) {
        let rings = Rings::about(&self.axis, line);
        let (lo, hi) = self.window.ordered();
        let at = |t: T| {
            let f = self.axis.origin + self.axis.dir.get() * t;
            let (inner, outer) = (self.wall.unwrap_or_else(T::zero), self.tan);
            (f, (t.abs() * inner, t.abs() * outer))
        };
        let least = |t| {
            let (f, w) = at(t);
            rings.least(f, w)
        };
        let greatest = |t| {
            let (f, w) = at(t);
            rings.greatest(f, w.1)
        };
        let apex = T::zero().max(lo).min(hi);
        (
            least(lo).min(least(hi)).min(least(apex)),
            greatest(lo).max(greatest(hi)),
        )
    }
}

impl<T: Real> Arc<T> {
    /// Where the arc's conic is, about its centre.
    fn position(&self) -> Position<T> {
        Position::centred(&self.frame, (self.semi_u, self.semi_v))
    }

    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        let window = self.span.arc_window();
        let harmonic @ (_, p, q) = self.harmonic_along(from, e);
        S::reached(Self::support_over(&window, harmonic), || {
            let (c, s) = window.crest(p, q);
            (self.frame.origin() - from)
                + self.frame.u_ref() * (self.semi_u * c)
                + self.frame.v_ref() * (self.semi_v * s)
        })
    }

    /// The conic along `e` from `from`, whatever the window: `c`, `p` and
    /// `q` of `(x − from)·e = c + p·cos t + q·sin t`.
    fn harmonic_along(&self, from: Point3<T>, e: Vec3<T>) -> (T, T, T) {
        (
            (self.frame.origin() - from).dot(e),
            self.semi_u * self.frame.u_ref().dot(e),
            self.semi_v * self.frame.v_ref().dot(e),
        )
    }

    /// The support of the arc over `window` along the direction whose
    /// harmonic is `(c, p, q)` ([`Arc::harmonic_along`]).
    fn support_over(window: &ArcWindow<T>, (c, p, q): (T, T, T)) -> T {
        window.extent(c, p, q).1
    }

    /// **The nearest from a site**, posed as a distance over the circle
    /// [`Arc::circle_about`] reads ([`Arc::near`]): no squared form, which
    /// cancels where the site is near the arc, and on a short arc far from
    /// its centre.
    fn nearest_from(&self, site: &Site<T>) -> T {
        self.near(&self.circle_about(site))
    }

    /// **The farthest from a site**, posed as [`Arc::nearest_from`] is
    /// ([`Arc::far`]).
    fn farthest_from(&self, site: &Site<T>) -> T {
        self.far(&self.circle_about(site), site)
    }

    /// **The circle the arc is read against from `site`.**
    ///
    /// - From a point: the orthonormalized `(û, v̂)`, the mean radius `ρ̄`
    ///   as that frame reads the two semi-axes, the Gram bound `dev` of
    ///   the semi-axis vectors' departures from it (zero for a circle in
    ///   an orthonormal frame, half the axes' difference for an ellipse),
    ///   and the point's offset in that frame.
    /// - From a line: the distance to the line is the length of the
    ///   arc's offset off it, `w' + p·cos t + q·sin t` with `p`, `q` the
    ///   semi-axis vectors off the line, a plane curve normal to the
    ///   line's unit `â`. `p·cos t + q·sin t` splits exactly into a part
    ///   turning with `t`, `g·cos t + (â × g)·sin t` with
    ///   `g = (p − â × q)/2`, and one turning against it,
    ///   `k·cos t − (â × k)·sin t` with `k = (p + â × q)/2`, each of
    ///   constant length. The longer is the circle and the shorter its
    ///   departure; with `p` and `q` both zero the circle is the centre.
    fn circle_about(&self, site: &Site<T>) -> Circle<T> {
        match site {
            Site::Point(at) => {
                let half = T::from_f64(0.5);
                let (u_hat, u_len) = self.frame.u_ref().direction_and_length();
                let v_off = self.frame.v_ref() - u_hat * self.frame.v_ref().dot(u_hat);
                let v_hat = v_off.normalize();
                let rho =
                    (self.semi_u * u_len + self.semi_v * self.frame.v_ref().dot(v_hat)) * half;
                let dp = self.frame.u_ref() * self.semi_u - u_hat * rho;
                let dq = self.frame.v_ref() * self.semi_v - v_hat * rho;
                let dev = semi_axes(dp, dq).0;
                let w = *at - self.frame.origin();
                let (x, y, h) = (w.dot(u_hat), w.dot(v_hat), w.dot(u_hat.cross(v_hat)));
                Circle {
                    b1: u_hat,
                    b2: v_hat,
                    scale: rho,
                    rho,
                    dev,
                    w,
                    off_axis: (x.powi(2) + y.powi(2)).sqrt(),
                    h,
                    gauge: self.gauge().distance_below(*at),
                }
            }
            Site::Line(line) => {
                let a = line.dir.get().normalize();
                let p = site.direction(self.frame.u_ref() * self.semi_u);
                let q = site.direction(self.frame.v_ref() * self.semi_v);
                let half = T::from_f64(0.5);
                let with = (p - a.cross(q)) * half;
                let against = (p + a.cross(q)) * half;
                let (s_with, s_against) = (with.norm(), against.norm());
                let choose = |x: T, y: T| (s_with - s_against).select_le_zero(x, y);
                let choose_vec = |x: Vec3<T>, y: Vec3<T>| {
                    Vec3::new(choose(x.x, y.x), choose(x.y, y.y), choose(x.z, y.z))
                };
                let w = -site.relative(vec_of(self.frame.origin()));
                Circle {
                    b1: choose_vec(against, with),
                    b2: choose_vec(-a.cross(against), a.cross(with)),
                    scale: T::one(),
                    rho: choose(s_against, s_with),
                    dev: choose(s_with, s_against),
                    w,
                    off_axis: w.norm(),
                    h: T::zero(),
                    gauge: T::zero(),
                }
            }
        }
    }

    /// **The nearest distance from the site, as a distance.** The arc
    /// lies within `dev` of the circle's arc over the same window
    /// ([`Arc::circle_about`]). That arc's nearest point is the one in
    /// the site's azimuth where the window holds that azimuth,
    /// `√(h² + (ρ_at − |ρ̄|)²)`, and the nearer end where it does not;
    /// every term is a distance, so none cancels near the arc.
    ///
    /// The whole conic also lies within `dev` of that circle, so in the
    /// annulus between `|ρ̄| − dev` and `|ρ̄| + dev` about its centre (its
    /// semi-axes, in an orthonormal frame), and the site is no nearer than
    /// `√(h² + (||ρ_at − |ρ̄|| − dev)²)`, the gap clipped at zero: exact on
    /// an ellipse beside its centre and off its plane, where the arc's
    /// floor less `dev` is not. That annulus holds every point between
    /// the semi-axes at zero, however far from the conic; from a point the
    /// floor is also the conic's gauge ([`EllipseGauge`]), which reads
    /// there within `σ/σ_max` of the distance.
    fn near(&self, c: &Circle<T>) -> T {
        c.near_side().over(&self.span.arc_window())
    }

    /// **The farthest distance from the site, as a distance**: the lesser
    /// of two bounds whose every term is a distance, so neither cancels
    /// on a short arc read from near it.
    ///
    /// - The circular arc of [`Arc::circle_about`], widened by `dev`: its
    ///   farthest point is the crest opposite the site's azimuth where
    ///   the window holds it, `√(h² + (ρ_at + |ρ̄|)²)`, and the farther
    ///   end where it does not. Exact for a circle in an orthonormal
    ///   frame read from a point, and for one normal to the line read
    ///   from a line.
    /// - The arc cut into four pieces of half-width `h ≤ π/4` (the window
    ///   capped at one turn either way). The arc is an affine image of
    ///   the unit circle, on which a piece about its middle `m` lies in
    ///   the rectangle its chord spans out to its crest, so the piece lies
    ///   in the parallelogram on its ends shifted by its bulge
    ///   `(1 − cos h)·(x(m) − c)`, and a distance from a point or a line
    ///   is convex, so it peaks at a corner. Past the arc by at most a
    ///   piece's bulge.
    fn far(&self, c: &Circle<T>, site: &Site<T>) -> T {
        let crest = (c.h.powi(2) + (c.off_axis + c.rho.abs()).powi(2)).sqrt();
        let (lo, hi) = self.span.ends();
        let ends = c.end(lo).max(c.end(hi));
        let (x, y) = c.azimuth();
        let circle = ends.max(self.span.arc_window().at_crest(
            T::zero() - x,
            T::zero() - y,
            crest,
            T::zero(),
        )) + c.dev;
        let turn = T::tau();
        let quarter = ((hi - lo).max(T::zero() - turn).min(turn)) * T::from_f64(0.25);
        let shift = bulge_factor(quarter);
        let point = |t: T| self.point(t);
        let pieces = (0..4).fold(site.distance(point(lo)), |far, k| {
            let s0 = lo + quarter * T::integer(k);
            let s1 = s0 + quarter;
            let bulge = (point(s0 + quarter * T::from_f64(0.5)) - self.frame.origin()) * shift;
            let (x0, x1) = (point(s0), point(s1));
            [x0 + bulge, x1, x1 + bulge]
                .into_iter()
                .fold(far, |far, p| far.max(site.distance(p)))
        });
        circle.min(pieces)
    }

    /// The arc's point at `t`.
    fn point(&self, t: T) -> Point3<T> {
        let (s, c) = t.sin_cos();
        self.frame.origin()
            + self.frame.u_ref() * (self.semi_u * c)
            + self.frame.v_ref() * (self.semi_v * s)
    }

    /// The whole conic's ball: its centre, out to the Gram bound on its
    /// frame's two semi-axis vectors.
    fn ball(&self) -> Ball<T> {
        let (p, q) = (
            self.frame.u_ref() * self.semi_u,
            self.frame.v_ref() * self.semi_v,
        );
        (self.frame.origin(), semi_axes(p, q).0)
    }

    /// The whole conic's gauge ([`EllipseGauge`]), on its frame's two
    /// semi-axis vectors.
    fn gauge(&self) -> EllipseGauge<T> {
        EllipseGauge::new(
            self.frame.origin(),
            self.frame.u_ref() * self.semi_u,
            self.frame.v_ref() * self.semi_v,
        )
    }
}

/// `1 − cos h` for a piece of signed width `quarter = 2h`, read as
/// `2·sin²(h/2)`: the difference cancels on a short piece, and is zero
/// below `h ≈ 1e-8`, where the square keeps every digit.
fn bulge_factor<T: Real>(quarter: T) -> T {
    T::from_f64(2.0) * (quarter * T::from_f64(0.25)).sin().powi(2)
}

impl<T: Real> HeldArc<T> {
    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        let window = self.span.arc_window();
        S::reached(self.ellipse.extent_along(&window, from, e).1, || {
            let (p, q) = self.ellipse.along(e);
            let (c, s) = window.crest(p, q);
            self.ellipse.point_at(crate::azimuth::of_unit_pair(c, s)) - from
        })
    }

    /// The window capped at one turn either way and cut into four: a
    /// piece's signed width, and each piece's start.
    fn pieces(&self) -> (T, [T; 4]) {
        let (lo, hi) = self.span.ends();
        let turn = T::tau();
        let quarter = ((hi - lo).max(T::zero() - turn).min(turn)) * T::from_f64(0.25);
        let half = quarter + quarter;
        (quarter, [lo, lo + quarter, lo + half, lo + half + quarter])
    }

    /// **The nearest from a site.** A piece about its middle `m` of
    /// half-width `h` lies in the parallelogram on its chord shifted by
    /// its bulge `(1 − cos h)·(x(m) − c)`, which is `−(1 − cos h)·x″(m)`
    /// and reads no position. So every point of it is within the bulge's
    /// length of its chord, and the site is no nearer than the chord's
    /// nearest point less that length.
    ///
    /// From a point the nearest is also the ellipse's gauge
    /// ([`held_arc_nearest`]), read from the window's middle ([`Ellipse::gauge_at`]), which a long piece's
    /// bulge cannot reach below: the greater of the two. Any point of the
    /// ellipse is a sound base, the gauge bounding the whole ellipse; the
    /// reading's rounding is ulps of the site's offset from the base, and
    /// the window's middle keeps that within the window's own reach for
    /// every site beside the arc, wherever the anchor and the centre lie.
    fn nearest_from(&self, site: &Site<T>) -> T {
        let chords = self.chord_reaches();
        match site {
            Site::Point(q) => held_arc_nearest(&chords, &self.gauge(), *q),
            Site::Line(_) => chords_near(&chords, site),
        }
    }

    /// **The farthest from a site**: a distance from a point or a line is
    /// convex, so over a piece's parallelogram ([`Self::nearest_from`]) it
    /// is greatest at a corner.
    fn farthest_from(&self, site: &Site<T>) -> T {
        let piece = |(x0, x1, bulge): (Point3<T>, Point3<T>, Vec3<T>)| {
            [x0, x0 + bulge, x1, x1 + bulge]
                .into_iter()
                .fold(T::zero(), |far, p| far.max(site.distance(p)))
        };
        let chords = self.chords();
        chords[1..]
            .iter()
            .fold(piece(chords[0]), |far, &chord| far.max(piece(chord)))
    }

    /// The ellipse's gauge, read from the window's middle.
    fn gauge(&self) -> EllipseGauge<T> {
        let (lo, hi) = self.span.ends();
        self.ellipse.gauge_at(crate::mid_param(lo, hi))
    }

    /// Each of the four pieces' chord, end to end, and its bulge
    /// ([`HeldArc::nearest_from`]).
    fn chords(&self) -> [(Point3<T>, Point3<T>, Vec3<T>); 4] {
        let (quarter, starts) = self.pieces();
        let shift = bulge_factor(quarter);
        let point = |t: T| self.ellipse.point_at(t);
        starts.map(|s0| {
            let s1 = s0 + quarter;
            let bulge = -self
                .ellipse
                .second_derivative_at(s0 + quarter * T::from_f64(0.5))
                * shift;
            (point(s0), point(s1), bulge)
        })
    }

    /// Each piece's chord and its bulge's length.
    fn chord_reaches(&self) -> [(Point3<T>, Point3<T>, T); 4] {
        self.chords().map(|(x0, x1, bulge)| (x0, x1, bulge.norm()))
    }

    /// The arc's ball: about its middle's point, out to the farthest
    /// the arc runs from it. A point `δ` of parameter from the middle is
    /// a chord of the unit circle `2·sin(|δ|/2)` long, which the
    /// ellipse's map stretches by at most its larger semi-axis; past
    /// half a turn either way the chord is the diameter.
    fn ball(&self) -> Ball<T> {
        let half = T::from_f64(0.5);
        let (lo, hi) = self.span.ends();
        let reach = ((hi - lo) * half).abs().min(T::pi());
        let chord = T::from_f64(2.0) * (reach * half).sin();
        (
            self.ellipse.point_at(crate::mid_param(lo, hi)),
            self.ellipse.speed_hi() * chord,
        )
    }
}

/// The middle of each number of a point ([`Cover::middle`]).
fn middle_point<T: SpanLocate>(p: Point3<T>) -> Option<Point3<f64>> {
    Some(Point3::new(p.x.middle()?, p.y.middle()?, p.z.middle()?))
}

/// The middle of each number of a vector ([`Cover::middle`]).
fn middle_vec<T: SpanLocate>(v: Vec3<T>) -> Option<Vec3<f64>> {
    Some(Vec3::new(v.x.middle()?, v.y.middle()?, v.z.middle()?))
}

/// A frame at `f64` on the middles of `frame`'s directions, squared there.
#[expect(
    clippy::disallowed_methods,
    reason = "a place to look from, off decided directions: an enclosed frame has no f64 shadow to hold, and nothing is decided on this one"
)]
fn middle_frame<T: SpanLocate>(frame: &Frame<T>) -> Option<Frame<f64>> {
    Some(Frame::new(
        middle_point(frame.origin())?,
        middle_vec(frame.axis())?,
        middle_vec(frame.u_ref())?,
    ))
}

/// A line at `f64` through the middle of `line`'s point, along the middle of
/// its direction.
fn middle_line<T: SpanLocate>(line: &Line<T>) -> Option<Line<f64>> {
    Some(Line {
        origin: middle_point(line.origin)?,
        dir: UnitVec3::along(middle_vec(line.dir.get())?),
    })
}

fn middle_window<T: SpanLocate>(w: ParamWindow<T>) -> Option<ParamWindow<f64>> {
    Some(ParamWindow::new(w.lo.middle()?, w.hi.middle()?))
}

fn middle_span<T: SpanLocate>(span: CoverSpan<T>) -> Option<CoverSpan<f64>> {
    Some(match span {
        CoverSpan::Whole => CoverSpan::Whole,
        CoverSpan::Window(w) => CoverSpan::Window(middle_window(w)?),
    })
}

/// A length that may not be there, at its middle.
fn middle_of_some<T: SpanLocate>(length: Option<T>) -> Option<Option<f64>> {
    length.map_or(Some(None), |x| x.middle().map(Some))
}

impl<T: SpanLocate> Tube<T> {
    /// [`Cover::middle`].
    fn middle(&self) -> Option<Tube<f64>> {
        let Tube {
            frame,
            major,
            minor,
            hub,
            shell,
        } = self;
        Some(Tube {
            frame: middle_frame(frame)?,
            major: major.middle()?,
            minor: minor.middle()?,
            hub: *hub,
            shell: middle_of_some(shell.map(|s| s.inner))?.map(|inner| Shell { inner }),
        })
    }
}

impl<T: SpanLocate> Piece<T> {
    /// [`Cover::middle`].
    fn middle(&self) -> Option<Piece<f64>> {
        let points = |ps: &[Point3<T>]| {
            ps.iter()
                .map(|&p| middle_point(p))
                .collect::<Option<Vec<_>>>()
        };
        Some(match self {
            Piece::Points(ps) => Piece::Points(points(ps)?),
            Piece::Net(ps) => Piece::Net(points(ps)?),
            Piece::Segment([a, b]) => Piece::Segment([middle_point(*a)?, middle_point(*b)?]),
            Piece::Arc(Arc {
                frame,
                semi_u,
                semi_v,
                span,
            }) => Piece::Arc(Arc {
                frame: middle_frame(frame)?,
                semi_u: semi_u.middle()?,
                semi_v: semi_v.middle()?,
                span: middle_span(*span)?,
            }),
            Piece::HeldArc(HeldArc { ellipse, span }) => Piece::HeldArc(HeldArc {
                ellipse: ellipse.middle_by(middle_frame)?,
                span: middle_span(*span)?,
            }),
            Piece::Slab(Slab {
                axis,
                radius,
                window,
                wall,
            }) => Piece::Slab(Slab {
                axis: middle_line(axis)?,
                radius: radius.middle()?,
                window: middle_window(*window)?,
                wall: middle_of_some(*wall)?,
            }),
            Piece::Frustum(Frustum {
                axis,
                tan,
                window,
                wall,
            }) => Piece::Frustum(Frustum {
                axis: middle_line(axis)?,
                tan: tan.middle()?,
                window: middle_window(*window)?,
                wall: middle_of_some(*wall)?,
            }),
            Piece::Patch(Patch {
                tube,
                major,
                minor,
                u,
                v,
            }) => Piece::Patch(Patch {
                tube: tube.middle()?,
                major: major.middle()?,
                minor: minor.middle()?,
                u: middle_span(*u)?,
                v: middle_span(*v)?,
            }),
            Piece::Tube(tube) => Piece::Tube(tube.middle()?),
        })
    }
}

impl<T: Real> Piece<T> {
    /// [`Cover::support_from`].
    fn support<S: Support<T>>(&self, from: Point3<T>, e: Vec3<T>) -> S {
        match self {
            Piece::Points(points) | Piece::Net(points) => points_support(points, from, e),
            Piece::Segment(ends) => points_support(ends, from, e),
            Piece::Arc(arc) => arc.support(from, e),
            Piece::HeldArc(arc) => arc.support(from, e),
            Piece::Slab(slab) => slab.support(from, e),
            Piece::Frustum(f) => f.support(from, e),
            Piece::Patch(patch) => patch.support(from, e),
            Piece::Tube(tube) => tube.support(from, e),
        }
    }

    fn world_box(&self) -> (Point3<T>, Point3<T>) {
        rows_box(&BoxAxes::World, |e| self.support(Point3::origin(), e))
    }

    fn nearest_from(&self, site: &Site<T>) -> T {
        let in_box = |q: &Point3<T>| box_nearest(self.world_box(), *q);
        match self {
            Piece::Points(points) => points_nearest(points, site),
            Piece::Segment([a, b]) => segment_nearest(*a, *b, site),
            Piece::Arc(arc) => arc.nearest_from(site),
            Piece::HeldArc(arc) => arc.nearest_from(site),
            Piece::Slab(slab) => slab.nearest_from(site),
            Piece::Frustum(f) => match site {
                Site::Point(q) => f.slab().nearest_from(site).max(in_box(q)),
                Site::Line(line) => {
                    let own = f.meridian_range(&MeridianLine::of_axis(*line)).0;
                    ball_nearest(self.ball(), site).max(own)
                }
            },
            Piece::Patch(patch) => match site {
                Site::Point(q) => patch.tube.nearest_from(site).max(in_box(q)),
                Site::Line(_) => patch.tube.nearest_from(site),
            },
            Piece::Tube(tube) => tube.nearest_from(site),
            Piece::Net(_) => match site {
                Site::Point(q) => in_box(q),
                Site::Line(_) => ball_nearest(self.ball(), site),
            },
        }
    }

    fn farthest_from(&self, site: &Site<T>) -> T {
        let in_box = |q: &Point3<T>| box_farthest(self.world_box(), *q);
        match self {
            Piece::Points(points) | Piece::Net(points) => points_farthest(points, site),
            Piece::Segment([a, b]) => segment_farthest(*a, *b, site),
            // An arc's four pieces are loose by their bulge, which on a long
            // ellipse is a good share of its length; its box is tight.
            Piece::Arc(arc) => match site {
                Site::Point(q) => arc.farthest_from(site).min(in_box(q)),
                Site::Line(_) => arc.farthest_from(site),
            },
            Piece::HeldArc(arc) => match site {
                Site::Point(q) => arc.farthest_from(site).min(in_box(q)),
                Site::Line(_) => arc.farthest_from(site),
            },
            Piece::Slab(slab) => slab.farthest_from(site),
            Piece::Frustum(f) => match site {
                Site::Point(q) => f.slab().farthest_from(site).min(in_box(q)),
                Site::Line(line) => {
                    let own = f.meridian_range(&MeridianLine::of_axis(*line)).1;
                    ball_farthest(self.ball(), site).min(own)
                }
            },
            Piece::Patch(patch) => match site {
                Site::Point(q) => patch.tube.farthest_from(site).min(in_box(q)),
                Site::Line(_) => patch.tube.farthest_from(site),
            },
            Piece::Tube(tube) => tube.farthest_from(site),
        }
    }

    fn circle_range(&self, core: &Core<T>) -> (T, T) {
        let whole = || {
            core.through(
                |line| self.nearest_from(line),
                |line| self.farthest_from(line),
                |e| self.support(core.axis.origin, e),
            )
        };
        match self {
            Piece::Points(points) => {
                let d0 = core.offset(points[0]);
                points[1..].iter().fold((d0, d0), |(near, far), &p| {
                    let d = core.offset(p);
                    (near.min(d), far.max(d))
                })
            }
            Piece::Tube(tube) => tube.circle_range(core),
            Piece::Patch(patch) => {
                let ((n0, f0), (n1, f1)) = (patch.tube.circle_range(core), whole());
                (n0.max(n1), f0.min(f1))
            }
            _ => whole(),
        }
    }

    /// [`Cover::range_about`] off a meridian line: bounded through the
    /// piece's distance range from the axis and its range along it, met with
    /// its points' own where it has them or is of revolution.
    fn meridian_range(&self, line: &MeridianLine<T>) -> (T, T) {
        let site = Site::Line(line.axis);
        let heights = heights_on(&line.axis, |from, e| self.support(from, e));
        let whole = (
            line.least_over(self.nearest_from(&site), heights),
            line.greatest_over(self.farthest_from(&site), heights),
        );
        let points = |points: &[Point3<T>]| {
            let first = line.offset(points[0]);
            points[1..].iter().fold((first, first), |(near, far), &p| {
                let d = line.offset(p);
                (near.min(d), far.max(d))
            })
        };
        let own = match self {
            Piece::Points(ps) => points(ps),
            // The measure is convex, so its greatest is at a point.
            Piece::Segment(ps) => (whole.0, points(ps).1),
            Piece::Net(ps) => (whole.0, points(ps).1),
            Piece::Slab(slab) => slab.meridian_range(line),
            Piece::Frustum(f) => f.meridian_range(line),
            Piece::Arc(_) | Piece::HeldArc(_) | Piece::Patch(_) | Piece::Tube(_) => whole,
        };
        (whole.0.max(own.0), whole.1.min(own.1))
    }

    /// The lengths along their rulings of the feet of the piece's points on
    /// a cone ([`Rulings::feet`]).
    fn feet(&self, rulings: &Rulings<T>) -> (T, T) {
        let axis = rulings.axis;
        let at = |p: Point3<T>| {
            let (h, rho) = axis.height_and_distance(p);
            rulings.feet((h, h), rho, (rho, rho))
        };
        let whole = || {
            let site = Site::Line(axis);
            (
                heights_on(&axis, |from, e| self.support(from, e)),
                self.nearest_from(&site),
                self.farthest_from(&site),
            )
        };
        // A circle about the axis is read by its distance alone, and a cut
        // askew by where it lies on the cone.
        let conic = |at: &Position<T>, span: CoverSpan<T>| {
            let (heights, near, far) = whole();
            let near = near.max(rulings.least_off(at, span, heights));
            rulings.feet(heights, near, (far, far))
        };
        match self {
            Piece::Points(ps) => ps[1..].iter().fold(at(ps[0]), |(lo, hi), &p| {
                let (l, h) = at(p);
                (lo.min(l), hi.max(h))
            }),
            // A ruling through the apex rounds past it: only the part past
            // it is on the far nappe, and it goes no farther off the axis
            // than its end does and the part is long.
            Piece::Segment([p, q]) => {
                let site = Site::Line(axis);
                let ((h, rho), (k, sigma)) =
                    (axis.height_and_distance(*p), axis.height_and_distance(*q));
                let (low, high) = (h.min(k), h.max(k));
                let (rise, long) = (high - low, (*q - *p).norm());
                let part = |of: T| {
                    let share = (of / rise).max(T::zero()).min(T::one());
                    long * rise.select_le_zero(T::one(), share)
                };
                let below = (h - k).select_le_zero(rho, sigma) + part(-low);
                let above = (h - k).select_le_zero(sigma, rho) + part(high);
                let far = self.farthest_from(&site);
                rulings.feet(
                    (low, high),
                    self.nearest_from(&site),
                    (below.min(far), above.min(far)),
                )
            }
            Piece::Arc(arc) => conic(&arc.position(), arc.span),
            Piece::HeldArc(arc) => conic(&arc.ellipse.position(), arc.span),
            Piece::Slab(_)
            | Piece::Frustum(_)
            | Piece::Patch(_)
            | Piece::Tube(_)
            | Piece::Net(_) => {
                let (heights, near, far) = whole();
                rulings.feet(heights, near, (far, far))
            }
        }
    }

    /// The sites a piece of revolution is measured about
    /// ([`Cover::about`]). Every kind is named, so a kind added with an
    /// axis says here whether it proposes it.
    fn about(&self) -> Vec<Around<T>> {
        match self {
            Piece::Slab(slab) => vec![Around::Line(slab.axis)],
            Piece::Frustum(f) => vec![
                Around::Line(f.axis),
                Around::Meridian(MeridianLine::of_slope(f.axis, f.tan)),
                Around::Meridian(MeridianLine::of_slope(f.axis, T::zero() - f.tan)),
            ],
            Piece::Tube(tube) => vec![tube.hub()],
            Piece::Patch(_)
            | Piece::Points(_)
            | Piece::Segment(_)
            | Piece::Arc(_)
            | Piece::HeldArc(_)
            | Piece::Net(_) => Vec::new(),
        }
    }

    /// The piece's ball under the one rule ([`boxed`]).
    fn ball(&self) -> Ball<T> {
        boxed(self.shape_ball(), self.world_box())
    }

    /// The ball the shape names, before its box narrows it.
    fn shape_ball(&self) -> Ball<T> {
        match self {
            Piece::Points(points) | Piece::Net(points) => points_ball(points),
            Piece::Segment(ends) => points_ball(ends),
            Piece::Arc(arc) => arc.ball(),
            Piece::HeldArc(arc) => arc.ball(),
            Piece::Slab(slab) => slab.ball(),
            Piece::Frustum(f) => f.slab().ball(),
            Piece::Patch(patch) => patch.tube.ball(),
            Piece::Tube(tube) => tube.ball(),
        }
    }
}

/// The greatest `(p − from)·e` over the points.
fn points_support<T: Real, S: Support<T>>(points: &[Point3<T>], from: Point3<T>, e: Vec3<T>) -> S {
    let at = |p: Point3<T>| S::reached((p - from).dot(e), || p - from);
    points[1..]
        .iter()
        .fold(at(points[0]), |best, &p| best.farther(at(p)))
}

/// The least distance of the points from the site.
fn points_nearest<T: Real>(points: &[Point3<T>], site: &Site<T>) -> T {
    points[1..]
        .iter()
        .fold(site.distance(points[0]), |near, &p| {
            near.min(site.distance(p))
        })
}

/// The greatest distance of the points from the site, which is also a
/// net's hull's: a distance from a point or a line is convex, so its
/// greatest over a hull is at a point of it.
fn points_farthest<T: Real>(points: &[Point3<T>], site: &Site<T>) -> T {
    points[1..]
        .iter()
        .fold(site.distance(points[0]), |far, &p| {
            far.max(site.distance(p))
        })
}

/// The nearest the pieces of a held arc stand from `site`, each within its
/// bulge's length of its chord ([`HeldArc::nearest_from`]).
fn chords_near<T: Real>(chords: &[(Point3<T>, Point3<T>, T); 4], site: &Site<T>) -> T {
    let near = |(x0, x1, bulge)| tube_nearest((x0, x1), bulge, site);
    chords[1..]
        .iter()
        .fold(near(chords[0]), |least, &chord| least.min(near(chord)))
}

/// A held arc's nearest from a point: the greater of its chords' and its
/// ellipse's gauge's ([`HeldArc::nearest_from`]).
fn held_arc_nearest<T: Real>(
    chords: &[(Point3<T>, Point3<T>, T); 4],
    gauge: &EllipseGauge<T>,
    q: Point3<T>,
) -> T {
    chords_near(chords, &Site::Point(q)).max(gauge.distance_below(q))
}

/// **The nearest a curve within `bulge` of its chord stands from `site`**:
/// the chord's nearest less the bulge, never below zero. The one home of the
/// tube round a chord: a held arc's pieces and a curve's stretches
/// ([`crate::NearestOn`]) are each held in one.
pub(crate) fn tube_nearest<T: Real>(
    (from, to): (Point3<T>, Point3<T>),
    bulge: T,
    site: &Site<T>,
) -> T {
    (segment_nearest(from, to, site) - bulge).max(T::zero())
}

/// The points a stretch of a curve is held by, beside its own two ends
/// ([`stretch_hull`]).
pub(crate) enum StretchHull<'a, T: Real> {
    /// The hull of these and the ends holds it.
    Net(&'a [Point3<T>]),
    /// A spline's, where no knot span holds the stretch's start.
    Unread,
    /// A conic or a spiric turns on no net: its second derivative bounds
    /// how far it stands off its chord.
    Turns,
}

/// **What holds a stretch of `held` that begins at `from` and leaves no knot
/// span**: a line its two ends alone, and a spline, at positive weights, the
/// controls of that span. `curve` is `held` at `f64`, whose knots find it.
pub(crate) fn stretch_hull<'a, T: Real>(
    curve: &crate::Curve3<f64>,
    held: &'a crate::Curve3<T>,
    from: f64,
) -> StretchHull<'a, T> {
    use crate::Curve3;
    match (curve, held) {
        (Curve3::Line(_), _) => StretchHull::Net(&[]),
        // The span that starts at the stretch's start, or holds it: a middle
        // may round up to the next span's start.
        (Curve3::Nurbs(n), Curve3::Nurbs(held)) => match n.span_at(from) {
            Some(span) => StretchHull::Net(&held.control()[span.window()]),
            None => StretchHull::Unread,
        },
        _ => StretchHull::Turns,
    }
}

/// The distance of `p` from the whole of a line; `None` for any other kind,
/// which is read in stretches.
pub(crate) fn whole_line_distance<T: Real>(curve: &crate::Curve3<T>, p: Point3<T>) -> Option<T> {
    match curve {
        crate::Curve3::Line(line) => Some(line.distance(p)),
        _ => None,
    }
}

/// The segment's nearest point's distance: the clamped foot of the site on
/// it as the site reads it.
fn segment_nearest<T: Real>(a: Point3<T>, b: Point3<T>, site: &Site<T>) -> T {
    let (a_rel, b_rel) = (site.relative(vec_of(a)), site.relative(vec_of(b)));
    let d = b_rel - a_rel;
    let den = d.norm_squared();
    let s = den.select_le_zero(
        T::zero(),
        (T::zero() - a_rel.dot(d) / den)
            .max(T::zero())
            .min(T::one()),
    );
    (a_rel + d * s).norm()
}

/// The segment's farthest, at an end: a distance from a point or a line is
/// convex. From a line it is the length of the end's offset, which
/// [`segment_nearest`] reads too, so the segment's nearest and farthest are
/// one spelling's. [`points_farthest`] reads the line's own distance
/// ([`Line::distance`]), as [`points_nearest`] does; the two spellings
/// differ in their last places.
fn segment_farthest<T: Real>(a: Point3<T>, b: Point3<T>, site: &Site<T>) -> T {
    let norm = |p| site.relative(vec_of(p)).norm();
    norm(a).max(norm(b))
}

/// The ball about the points' box centre, out to the farthest.
fn points_ball<T: Real>(points: &[Point3<T>]) -> Ball<T> {
    let (lo, hi) = points[1..]
        .iter()
        .fold((points[0], points[0]), |(lo, hi), &p| {
            (lo.min(p), hi.max(p))
        });
    let c = lo.mid(hi);
    let r = points.iter().fold(T::zero(), |r, &p| r.max((p - c).norm()));
    (c, r)
}
