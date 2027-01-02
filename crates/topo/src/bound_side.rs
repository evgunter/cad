//! **Which side of a face one bound of a vertex's sector leaves on**:
//! the one reading of a bound's side, taken by the boolean's sector
//! passes (`boolean::sectors`) and the split's neighbourhood
//! ([`crate::plane_side::bound_side`]) alike, over one star's bounds.
//!
//! A bound is a ray out of a vertex with what stands behind it
//! ([`BoundSupport`]): a line edge's far vertex, a curved edge's departure
//! tangent and bend, a probe's straight ray, or a subdivision bisector,
//! which bends as its sector's face does. The face is read through its
//! datum at the vertex ([`FaceDatum`]): the normal that names its sides,
//! how it bends ([`FaceBend`]), and the lever its curvature is charged
//! at.
//!
//! The reading is first order, then one order down where it ties
//! ([`read`], [`Tie::descend`]):
//!
//! - **First order** (`d̂·n̂` at the bound's reach, a line edge's far
//!   vertex in metres), charged for the face's curvature where the
//!   datum carries a lever: decided off the band and its charge off it
//!   too, the bound is [`FirstOrder::Off`] the face on that side.
//! - **A tie** is a [`Tie`] ([`TiedBy`]): the first order's own (the
//!   band's Zero, or a side the slack hid), or a decided first order
//!   whose charge the band read Zero, too shallow to outlast the face's
//!   bend. [`Tie::descend`] reads
//!   one order down, the bound's bend past the face's normal section
//!   along it, on the first order's own ladder: decided, the bound leaves
//!   the face tangent to it, [`Descent::Leaves`]; within the zero band,
//!   it rides the face, [`Descent::Rides`]; in the gap between the zero
//!   band and the escalation band, or where the bend is not certified
//!   (a spline face, a spiric or spline edge against a curved face),
//!   [`Descent::Unresolved`], which its consumers read as the first
//!   order's tie; a poisoned reading refuses. A tie the charge made is
//!   read by its jet, the rise and the parting together, and refuses
//!   what it leaves unresolved ([`ReadFault::Charge`]): its Zero is no
//!   reading of the bound on the face. A tied edge (a line or a
//!   conic) against a sphere or a cylinder is read on its witness too
//!   ([`Tie::witnessed`]): off the zero band, the verdict stands only
//!   where the edge's own point at the arm stands on that side.
//!
//! A consumer that keys on the first-order tie reads [`read`] and keeps
//! the [`Tie`] whole; one that wants the side reads
//! [`Tie::descend`] too.
//!
//! Both orders are decided at the link's metric door
//! ([`crate::link::metric::settle_as`]) on the [`Reading`] the caller
//! passes: the run band alone about the bound's own vertex, or, where
//! the side is handed to a cone, over the distance between that vertex and
//! the face's apex ([`crate::link::Cone::given_reading`]). Over a slack,
//! a side the band decides and the slack does not is a tie, and a descent
//! that does not clear the slack is [`Unresolved::Slack`].

use geom_brep::recourse::{Classified, Refused};
use geom_brep::{
    BendOver, ConicBend, EntersMaterial, LeverEscalation, OutwardNormal, ReferenceNormal,
};
use geom_core::decision::{Escalation, Names};
use geom_core::{Band, Decide, Decided, Held, Indeterminate, Mat3, Point3, Sign, Vec3};

use crate::link::metric::{self, Departure, Distance, Reading, Refusal};

geom_core::decisions! {
    /// Which side of a face a corner's bound leaves to.
    pub enum BoundSideRead {
        /// Which side of a plane a straight bound leaves to.
        ChordSide,
        /// A bound's tangent stands off a curved face.
        SectorSideCurved,
        /// Which side a tied bound's witness is on.
        WitnessSide,
    }
}

geom_core::decisions! {
    /// What a corner's bound could not be read on, which is a defect of
    /// the caller's bound and asks nothing.
    pub enum BoundSideUnraisedRead {
        /// A tied bound has no witness.
        Unwitnessed,
    }
}

/// What stands behind a sector bound, which decides how its side of a
/// face is read ([`read`]). A bound is its edge's departure from the
/// base vertex: a line's chord, a curved edge's tangent there.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) enum BoundSupport<T: geom_core::Real> {
    /// A line edge: its far vertex, read in metres off the base vertex.
    Chord {
        /// The sector's base vertex.
        base: Point3<T>,
        /// The edge's other end.
        far: Point3<T>,
    },
    /// A probe direction with no edge behind it, levered at a read of
    /// the consumed extent (`geom_brep::Reach`): a hand-stated row's
    /// probe, a straight ray.
    #[cfg_attr(not(test), expect(dead_code))]
    Extent(geom_core::Lever<T>),
    /// A curved edge — a conic, a spiric or a spline: its departure
    /// tangent at the base vertex, levered at the edge's own extent,
    /// and how it bends off that tangent ([`ConicBend`]), which
    /// [`Tie::descend`] reads where the tangent ties with a face.
    Conic {
        /// The edge's extent from below ([`geom_brep::edge_extent_inf`]):
        /// no longer than its arc, so a point at that arc length lies on
        /// the edge.
        extent: geom_core::Lever<T>,
        /// The edge's reach from the base vertex, from below and from
        /// above ([`crate::star::Departure::reach`]): what a cone of
        /// directions reads the bound over ([`crate::link::Dir::of_bound`]).
        reach: geom_brep::LeverBounds<T>,
        /// The edge's bend at the base vertex.
        bend: ConicBend<T>,
        /// The edge's arc out of the base vertex, where a witness point
        /// of it is read ([`Tie::descend`]): a circle's or an ellipse's;
        /// `None` for a spiric or a spline, whose bend is not certified,
        /// and for a conic only ever read against a plane, whose lift
        /// [`geom_brep::conic_bend_side`] certifies.
        arc: Option<ConicArc<T>>,
    },
    /// A subdivision bisector: a direction with no point behind it,
    /// levered at its sector's arm, and how its sector's face bends
    /// along it: the face's normal section's curvature vector
    /// ([`FaceBend::section`] along the face's normal), `None` on a
    /// spline face, whose bend is not certified.
    Bisector {
        /// The sector's arm.
        arm: geom_core::Lever<T>,
        /// The face's normal section's curvature vector along the
        /// bisector, `None` on a spline face.
        bend: Option<Vec3<T>>,
        /// The extent a cone of directions reads it over, from below and
        /// from above, or why it has none (`star::walk::Divider`'s).
        reach: DividerReach<T>,
        /// How far the face runs along the bisector, from below and from
        /// above; `None` where that is not known (`star::walk::Divider`'s).
        run: Option<geom_brep::LeverBounds<T>>,
    },
}

/// **The extent a cone of directions reads a divider over**, from below
/// and from above, or why the divider has none.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) enum DividerReach<T: geom_core::Real> {
    /// The extent, from below and from above.
    Over(geom_brep::LeverBounds<T>),
    /// No extent, and why.
    Without(NoReach),
}

/// **Why a divider has no extent in a cone of directions.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoReach {
    /// A ruling at a cone's apex: it bounds only the apex's own
    /// sectors, rulings of one nappe, which no cone of directions holds.
    ApexRuling,
    /// A cut inside a piece whose far side along it the walk could not
    /// bound from both sides (`star::walk::Star::cut_reach`).
    CutWithoutFarSide,
}

/// A reason names no number and no proof.
impl geom_core::scalar_map::HoldsNoScalar for NoReach {}

impl NoReach {
    /// What a reader that met it as an invariant says.
    pub(crate) fn what(self) -> &'static str {
        match self {
            Self::ApexRuling => "a cone's apex ruling reached a cone of directions",
            Self::CutWithoutFarSide => "a cut's far side has no extent",
        }
    }
}

impl<T: geom_core::Real> DividerReach<T> {
    /// The extent, or why there is none.
    pub(crate) fn over(self) -> Result<geom_brep::LeverBounds<T>, NoReach> {
        match self {
            Self::Over(reach) => Ok(reach),
            Self::Without(why) => Err(why),
        }
    }
}

impl<T: geom_core::Real> BoundSupport<T> {
    /// The circle of the edge behind the bound, where the bound is a
    /// circular arc's departure; `None` for any other bound.
    pub(crate) fn circle(self) -> Option<geom::Circle<T>> {
        match self {
            Self::Conic { arc: Some(arc), .. } => arc.circle(),
            Self::Chord { .. } | Self::Extent(_) | Self::Conic { .. } | Self::Bisector { .. } => {
                None
            }
        }
    }

    /// The length the bound reaches from its base vertex, in metres:
    /// a line edge's chord (its far vertex's distance), a curved edge's
    /// extent, a bisector's arm.
    pub(crate) fn lever(self) -> geom_core::Lever<T> {
        match self {
            Self::Chord { base, far } => geom_brep::ExtentBall::point(far).lever_from(base),
            Self::Extent(l) | Self::Conic { extent: l, .. } | Self::Bisector { arm: l, .. } => l,
        }
    }

    /// The point that fixes a bound leaving `base` along `dir`: a line
    /// edge's far vertex, and any other bound's direction out to its
    /// reach ([`Self::lever`]) — a curved edge's departure tangent at
    /// its extent, a probe's or a bisector's direction at its arm. The
    /// nappe readings at a cone's apex read a bound at it
    /// (`boolean::fan::face_side_code`, `boolean::fan::nappe_classes`);
    /// no cone of the link does.
    pub(crate) fn point(self, base: Point3<T>, dir: Vec3<T>) -> Point3<T> {
        match self {
            Self::Chord { far, .. } => far,
            Self::Extent(_) | Self::Conic { .. } | Self::Bisector { .. } => {
                base + dir.normalize() * self.lever().length()
            }
        }
    }
}

impl<T: Decide> BoundSupport<T> {
    /// **A tied edge's own point at `l` from its base vertex**, `l` no
    /// longer than its lever ([`Self::lever`]): a line edge's on its
    /// chord, a conic's at an arc no longer than `l` ([`ConicArc`]).
    /// `None` for a bound that is no edge (a probe, a bisector), and for
    /// a conic with no arc.
    fn witness(self, l: T) -> Option<Point3<T>> {
        match self {
            Self::Chord { base, far } => Some(base + (far - base) * (l / (far - base).norm())),
            Self::Conic { arc, .. } => arc.map(|arc| arc.at(l)),
            Self::Extent(_) | Self::Bisector { .. } => None,
        }
    }

    /// A bisector of a sector on `face` (outward unit normal `n`) along
    /// the unit `dir`, levered at `arm`: it bends as the face's normal
    /// section along it. A row's bisector: the star's are its dividers
    /// ([`crate::star::Bound::support`]).
    #[cfg(test)]
    pub(crate) fn bisector(
        arm: geom_core::Lever<T>,
        dir: Vec3<T>,
        n: Vec3<T>,
        face: FaceBend<T>,
    ) -> Self {
        Self::Bisector {
            arm,
            reach: DividerReach::Over(geom_brep::LeverBounds::Exact(arm)),
            run: Some(geom_brep::LeverBounds::Exact(arm)),
            bend: face.section(dir, n).map(|a| n * a),
        }
    }

    /// A bisector of a straight section, levered at `arm`: a sector on a
    /// plane, or a ruling. A row's bisector, as [`Self::bisector`].
    #[cfg(test)]
    pub(crate) fn straight_bisector(arm: geom_core::Lever<T>) -> Self {
        Self::Bisector {
            arm,
            reach: DividerReach::Over(geom_brep::LeverBounds::Exact(arm)),
            run: Some(geom_brep::LeverBounds::Exact(arm)),
            bend: Some(Vec3::zero()),
        }
    }

    /// The bound's signed first-order departure from the plane through
    /// its base vertex with unit normal `n`, as [`read`] reads it: a
    /// line edge's far vertex, in metres; any other bound's direction
    /// `dir` levered at its reach ([`rise`]). A conic's bend is
    /// [`Tie::descend`]'s.
    pub(crate) fn departure(self, dir: Vec3<T>, n: Vec3<T>) -> T {
        match self {
            Self::Chord { base, far } => geom::plane_offset(base, n, far),
            Self::Extent(l) | Self::Conic { extent: l, .. } | Self::Bisector { arm: l, .. } => {
                rise(dir, n, l)
            }
        }
    }
}

/// A direction's first-order rise off the plane with unit normal `n`,
/// levered at `arm`: `d̂·n̂·arm`, in metres.
pub(crate) fn rise<T: Decide>(dir: Vec3<T>, n: Vec3<T>, arm: geom_core::Lever<T>) -> T {
    geom_brep::rise(dir, n, arm).value()
}

/// **Whether a face is a plane** ([`FaceBend::shape`]): on a plane a
/// bound in it lies in the face, while a bound in a curved face's
/// tangent plane rides it to first order only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceShape {
    /// The face lies on a plane.
    Plane,
    /// The face lies on a curved surface.
    Curved,
}

impl FaceShape {
    /// The shape of a face on a surface of `kind`.
    pub(crate) fn of_kind(kind: geom::SurfaceKind) -> Self {
        match kind {
            geom::SurfaceKind::Plane => Self::Plane,
            _ => Self::Curved,
        }
    }
}

/// **How a face bends at the vertex**, as a bound tied with its tangent
/// plane is read against it one order down ([`Tie::descend`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) enum FaceBend<T: geom_core::Real> {
    /// A plane: it does not bend.
    Plane,
    /// A carrier with an implicit form `F`: its gradient and Hessian at
    /// the vertex, which give its normal section along any tangent, and
    /// its smallest radius of curvature there, which the descent reads
    /// no further than.
    Implicit {
        /// `∇F` at the vertex.
        gradient: Vec3<T>,
        /// `∇²F` at the vertex ([`geom_brep::implicit_hessian`]).
        hessian: Mat3<T>,
        /// `1/κ_max` at the vertex
        /// ([`geom_brep::implicit_max_normal_curvature`]).
        radius: T,
        /// The face's material by its carrier, a sphere's or a
        /// cylinder's ([`crate::link::Round`]), against which a witness
        /// point of a tied edge is read; `None` on a cone or a torus.
        round: Option<crate::link::Round<T>>,
    },
    /// A spline face: no implicit form, so no certified bend.
    Fitted,
}

impl<T: geom_core::Real> FaceBend<T> {}

impl<T: Decide> FaceBend<T> {
    /// How a face on `surface` with `Face::sense` `sense` bends at its
    /// point `p`.
    pub(crate) fn at(
        surface: &geom::Surface<T>,
        sense: geom_brep::FaceSense,
        p: Point3<T>,
    ) -> Self {
        if surface.kind() == geom::SurfaceKind::Plane {
            return Self::Plane;
        }
        match surface {
            geom::Surface::Nurbs(_) | geom::Surface::Approx(_) => Self::Fitted,
            _ => Self::Implicit {
                gradient: geom_brep::implicit_gradient(surface, p),
                hessian: geom_brep::implicit_hessian(surface, p),
                radius: T::one() / geom_brep::implicit_max_normal_curvature(surface, p),
                round: crate::link::Round::of(surface, sense),
            },
        }
    }
}

impl<T: geom_core::Real> FaceBend<T> {
    /// Whether the face is a plane.
    pub(crate) fn shape(self) -> FaceShape {
        match self {
            Self::Plane => FaceShape::Plane,
            Self::Implicit { .. } | Self::Fitted => FaceShape::Curved,
        }
    }

    /// The face's normal section's acceleration along the unit tangent
    /// `d`, toward the unit normal `n`, per arc length squared
    /// ([`geom_brep::graph_acceleration`]): zero on a plane, `None` on a
    /// spline face.
    pub(crate) fn section(self, d: Vec3<T>, n: Vec3<T>) -> Option<T> {
        match self {
            Self::Plane => Some(T::zero()),
            Self::Implicit {
                gradient, hessian, ..
            } => Some(geom_brep::graph_acceleration(
                d.dot(hessian * d),
                gradient,
                n,
            )),
            Self::Fitted => None,
        }
    }

    /// The length the face's bend is read over: its smallest radius of
    /// curvature, `None` on a plane or a spline face.
    fn radius(self) -> Option<T> {
        match self {
            Self::Implicit { radius, .. } => Some(radius),
            Self::Plane | Self::Fitted => None,
        }
    }
}

#[cfg(test)]
impl FaceBend<f64> {
    /// A sphere of `radius` whose implicit gradient at the vertex is the
    /// unit `gradient`, as a hand-stated jet with no carrier placed (so
    /// no witness reads it): read against an outward normal along the
    /// gradient, a ball, which bends off its tangent plane against the
    /// normal; against it, a hollow, which bends toward it.
    pub(crate) fn ball(gradient: Vec3<f64>, radius: f64) -> Self {
        let k = 1.0 / radius;
        Self::Implicit {
            gradient,
            hessian: Mat3::from_cols(
                Vec3::new(k, 0.0, 0.0),
                Vec3::new(0.0, k, 0.0),
                Vec3::new(0.0, 0.0, k),
            ),
            radius,
            round: None,
        }
    }

    /// A cylinder of `radius` about the unit `axis` whose implicit
    /// gradient at the vertex is the unit `gradient`, read as
    /// [`Self::ball`] is: it holds a line along `axis`.
    pub(crate) fn cylinder(gradient: Vec3<f64>, axis: Vec3<f64>, radius: f64) -> Self {
        let k = 1.0 / radius;
        let col = |e: Vec3<f64>| (e - axis * axis.dot(e)) * k;
        Self::Implicit {
            gradient,
            hessian: Mat3::from_cols(
                col(Vec3::new(1.0, 0.0, 0.0)),
                col(Vec3::new(0.0, 1.0, 0.0)),
                col(Vec3::new(0.0, 0.0, 1.0)),
            ),
            radius,
            round: None,
        }
    }
}

/// **A conic edge's arc out of its vertex**, as [`BoundSupport::witness`]
/// reads a point of it: the circle or ellipse, and its parameters at
/// the vertex and the far end.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct ConicArc<T: geom_core::Real> {
    conic: ArcConic<T>,
    from: T,
    to: T,
}

/// The carrier [`ConicArc`] walks.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
enum ArcConic<T: geom_core::Real> {
    Circle(geom::Circle<T>),
    Ellipse(geom::Ellipse<T>),
}

impl<T: geom_core::Real> ConicArc<T> {
    /// The circle the arc walks; `None` for an ellipse's.
    pub(crate) fn circle(&self) -> Option<geom::Circle<T>> {
        match self.conic {
            ArcConic::Circle(circle) => Some(circle),
            ArcConic::Ellipse(_) => None,
        }
    }

    /// The arc of `curve` its walk leaves the vertex along (`he_plus`
    /// walks `t₀ → t₁`): `None` for a carrier that is not a circle or
    /// an ellipse.
    pub(crate) fn of(curve: &geom_brep::EdgeCurve<T>, he_plus: bool) -> Option<Self> {
        let (t0, t1) = curve.params();
        let (from, to) = if he_plus { (t0, t1) } else { (t1, t0) };
        Self::on(curve.carrier(), from, to)
    }

    /// The arc of `carrier` from its parameter `from` to `to`: `None`
    /// for a carrier that is not a circle or an ellipse.
    pub(crate) fn on(carrier: &geom::Curve3<T>, from: T, to: T) -> Option<Self> {
        let conic = match *carrier {
            geom::Curve3::Circle(circle) => ArcConic::Circle(circle),
            geom::Curve3::Ellipse(ellipse) => ArcConic::Ellipse(ellipse),
            _ => return None,
        };
        Some(Self { conic, from, to })
    }
}

impl<T: Decide> ConicArc<T> {
    /// The arc's point at most `l` along it from the vertex: its
    /// parameter advanced by `l` over the carrier's greatest speed (a
    /// circle's radius, an ellipse's larger semi-axis), no further than
    /// the far end, so the point lies on the edge.
    fn at(self, l: T) -> Point3<T> {
        let (carrier, speed) = match self.conic {
            ArcConic::Circle(circle) => (geom::Curve3::Circle(circle), circle.radius().abs()),
            ArcConic::Ellipse(ellipse) => (
                geom::Curve3::Ellipse(ellipse),
                ellipse.semi_u().abs().max(ellipse.semi_v().abs()),
            ),
        };
        let span = self.to - self.from;
        let t = self.from + span * (l / (speed * span.abs())).min(T::one());
        carrier.eval(t)
    }
}

/// **A face at the vertex, as a bound's side is read against it**: the
/// normal naming its sides, how it bends, and the lever its curvature
/// is charged at (`None`: a splitting plane, which has no curvature and
/// takes no charge).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct FaceDatum<T: geom_core::Real> {
    /// The normal: against it is [`Side::Below`] (into a face's
    /// material), along it [`Side::Above`].
    pub reference: ReferenceNormal<T>,
    /// How the face bends at the vertex.
    pub bend: FaceBend<T>,
    /// The face's smallest radius of curvature within the bound's reach
    /// (`boolean::sectors::PierceLever`), where a definite first-order
    /// verdict is charged for it.
    pub lever: Option<ChargeLever<T>>,
}

/// **The length a face's curvature is charged at**: its least radius of
/// curvature, as it is known.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ChargeLever<T: geom_core::Real> {
    /// Read at `T` off an analytic carrier.
    Read(T),
    /// A bound from below formed at `T`, off a carrier's curvature bound
    /// over a run.
    Formed(T),
    /// A spline chart's certified arm.
    Bound(f64),
    /// An elliptic wall's, a bound.
    Wall(WallLever<T>),
}

/// **An elliptic wall's charge lever**: a bound on its section's, and the axis
/// along which the wall is straight.
///
/// *Not yet* a round wall's, whose lever is read: a charge that it does not
/// clear is a tie, and the descent answers it, in places with the other side
/// (`work/lathe/a-round-walls-charge-takes-its-bend-square-across-the-rulings.md`).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub(crate) struct WallLever<T: geom_core::Real> {
    /// A bound on the section's radius of curvature within half of it of the
    /// point ([`geom_brep::bend_radius_about`]).
    pub(crate) section: T,
    /// The wall's unit axis.
    pub(crate) axis: Vec3<T>,
}

impl<T: geom_core::Real> geom_core::scalar_map::MapScalar<T> for ChargeLever<T> {
    type At<U: geom_core::Real> = ChargeLever<U>;

    /// The certified arm crosses as it is: the value channel is the same
    /// chart over the same box, whose every member it bounds.
    fn walked<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> ChargeLever<W::To> {
        match self {
            Self::Read(lever) => ChargeLever::Read(lever.walked(walk)),
            Self::Formed(lever) => ChargeLever::Formed(lever.walked(walk)),
            Self::Bound(arm) => ChargeLever::Bound(*arm),
            Self::Wall(wall) => ChargeLever::Wall(wall.walked(walk)),
        }
    }
}

impl<T: geom_core::Real> ChargeLever<T> {
    /// The lever as a charge computes with it.
    pub(crate) fn held(self) -> geom_core::Held<T> {
        match self {
            Self::Read(lever) => geom_core::Held::read(lever),
            Self::Formed(lever) => geom_core::Held::bound_read(lever),
            Self::Bound(arm) => geom_core::Held::bound(arm),
            Self::Wall(wall) => geom_core::Held::bound_read(wall.section),
        }
    }

    /// **A second lever for a charge along the unit ray `dir`**, whose slope
    /// the band decided: an elliptic wall's, its section's over `sin²` of the
    /// ray's angle to the axis. `None` on any other face.
    ///
    /// A length `l` of the ray goes `l·sin` across the rulings, so the wall
    /// departs its tangent plane by at most `(l·sin)²/section` along it. The
    /// charge goes no farther than `slope·section/2sin²`, and the slope, a
    /// cosine with a normal square to the axis, is at most `sin`: so it goes
    /// `section/2` across at most, as far as the section's own lever holds.
    ///
    /// The charge at the section's own lever is a bound too, and [`read`] takes
    /// the larger: over a wide box of rays this one's peak is as wide as the box.
    /// `sin²` is held to `slope²`, which it is at least, since its enclosure over
    /// a wide box reaches zero; no row needs the guard.
    fn along(self, dir: Vec3<T>, slope: T) -> Option<Self> {
        match self {
            Self::Wall(wall) => Some(Self::Formed(
                wall.section / dir.cross(wall.axis).norm_squared().max(slope.powi(2)),
            )),
            Self::Read(_) | Self::Formed(_) | Self::Bound(_) => None,
        }
    }
}

impl<T: geom_core::Real> FaceDatum<T> {
    /// A face's datum: its outward normal at the vertex, its bend, and
    /// its curvature lever.
    pub(crate) fn of_face(
        normal: OutwardNormal<T>,
        bend: FaceBend<T>,
        lever: ChargeLever<T>,
    ) -> Self {
        Self {
            reference: ReferenceNormal::of_face_outward(normal),
            bend,
            lever: Some(lever),
        }
    }

    /// A plane's datum with no curvature charge: a splitting plane, or a
    /// face's plane a section is read against.
    pub(crate) fn of_plane(reference: ReferenceNormal<T>) -> Self {
        Self {
            reference,
            bend: FaceBend::Plane,
            lever: None,
        }
    }
}

/// A side of a face: against its datum's normal, or along it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// Against the normal: into a face's material.
    Below,
    /// Along the normal: out of a face's material.
    Above,
}

impl Side {
    fn of(verdict: EntersMaterial) -> Option<Self> {
        match verdict {
            EntersMaterial::Enters => Some(Self::Below),
            EntersMaterial::Exits => Some(Self::Above),
            EntersMaterial::Tangent => None,
        }
    }
}

/// **A bound's side of a face, to the order it is read.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoundSide {
    /// Decided at first order.
    Off(Side),
    /// Tied ([`TiedBy`]), and read one order down ([`Tie::descend`]).
    Tied(Descent),
}

/// **A tie read one order down** ([`Tie::descend`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Descent {
    /// Decided one order down: the bound leaves the face tangent or near
    /// tangent to it, toward this side. (A first-order tie, which
    /// [`EntersMaterial::Tangent`] names, is undecided; this is decided.)
    Leaves(Side),
    /// Within the zero band one order down too: the bound rides the face
    /// to the orders read (a line edge in a plane, a conic whose whole
    /// edge lies within the band of a plane).
    Rides,
    /// Neither decided nor riding, for a reason no smaller reading here
    /// settles. Its consumers read it as the first order's tie, `On`, as
    /// they did before the descent. A tie the charge made reaches it only
    /// as [`Unresolved::Returned`]; any other is its refusal
    /// ([`ReadFault::Charge`]).
    Unresolved(Unresolved),
}

/// Why a tie's descent is [`Descent::Unresolved`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unresolved {
    /// The bound's reading at its arm is finite and lies between the
    /// zero band and the escalation band, on one side: a witnessed
    /// edge's own point there ([`Tie::witnessed`]), or the parting of a
    /// bound no witness reads (a bisector, a face that is neither a
    /// sphere nor a cylinder).
    Gap,
    /// The bend is not certified: a spline face, a bisector of one, or a
    /// spiric or spline edge against a curved face.
    Uncertified,
    /// The bound is back on the face at the arm, though it leaves it
    /// first: the parting off the zero band and the edge's own point at
    /// the arm ([`Tie::witnessed`]) within it, or a tie the charge made
    /// whose jet, its rise and its parting together, is within it.
    Returned,
    /// Read over a slack ([`crate::link::metric::Reading::apart`]): the
    /// parting is decided on the band and not over the slack, or the tie
    /// is the slack's (a first order the band decided and the slack did
    /// not) and the descent reads no side clear of it.
    Slack,
}

/// The first order of [`read`]: a side, or a tie [`Tie::descend`] reads
/// one order down.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FirstOrder<T: geom_core::Real> {
    /// Decided at first order, and charged for the face's curvature.
    Off(Side),
    /// Tied at first order.
    Tied(Tie<T>),
}

/// **A bound tied at first order with a face**, and what the tie was
/// decided on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tie<T: geom_core::Real> {
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    /// The reading the tie was decided on, which its descent is read on.
    rd: Reading<T>,
    /// What made the tie.
    pub by: TiedBy,
    /// The predicate that decided the tie.
    pub predicate: geom_core::Predicate,
    /// The Zero, with the margin it was decided on (the charge's, for a
    /// tie the charge made); or, for a tie the slack made, the sign the
    /// band decided.
    pub decided: Decided,
}

/// **What a reading's slack hid** where it made a tie
/// ([`TiedBy::Slack`]): the distance moved by the slack either way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hidden {
    /// Moved toward zero by the slack, the reading lies in band: its
    /// escalation.
    Moved(Indeterminate),
    /// Moved toward zero by the slack, the reading decided another sign:
    /// the distance moved down by the slack and moved up by it, two
    /// decided bounds on it that straddle the band. It is a length that was
    /// read: a slack makes no tie of a charge at a lever that is a bound.
    Across {
        /// The distance less the slack, read.
        lower: Decided,
        /// The distance plus the slack, read.
        upper: Decided,
    },
}

/// **What made a first-order tie** ([`Tie::by`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TiedBy {
    /// The band read the first order Zero.
    Band,
    /// The band decided a side whose curvature charge, at a lever that is
    /// read, it read Zero ([`read`]): the bound leaves the face so near
    /// tangent that the face's bend could bring it back within the band, so
    /// its side is second order. The tie's Zero is the charge's.
    Charge,
    /// The band decided a side and the reading's slack refused it: the
    /// first order is the band's side, hidden in the slack, which hid
    /// what this says.
    Slack(Hidden),
}

impl TiedBy {
    /// Whether the tie is the first order's own: the band's Zero, or a
    /// side the band decided and the slack hid. A tie the charge made
    /// has a first order decided off the face's tangent plane, its Zero
    /// the charge's, so a consumer that keys on the bound lying in the
    /// tangent plane (a lump of a flat sector, the bisector's Zero
    /// between two bounds decided at first order) does not read it.
    pub(crate) fn at_first_order(self) -> bool {
        match self {
            Self::Band | Self::Slack(_) => true,
            Self::Charge => false,
        }
    }

    /// The tie a slack refusal makes: what it hid.
    fn slack(refusal: SlackRefusal) -> Self {
        Self::Slack(match refusal {
            SlackRefusal::Moved(why) => Hidden::Moved(why),
            SlackRefusal::Across { lower, upper } => Hidden::Across { lower, upper },
        })
    }
}

/// A slack's refusal, the band having decided the side
/// ([`Refusal::Slack`], [`Refusal::Moved`]).
enum SlackRefusal {
    Moved(Indeterminate),
    Across { lower: Decided, upper: Decided },
}

/// Why a reading with no curvature charge read no side: the first
/// order ([`first_order_as`]) or the descent ([`Tie::descend`]). Every arm
/// carries the indeterminate it was read on.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ReadFault<T: geom_core::Real> {
    /// A line edge's far vertex lies in the band of the plane
    /// (`BoundSideRead::ChordSide`).
    Chord(Escalation<BoundSideRead>),
    /// The direction's arm or its first-order departure lies in the
    /// band, with the arm and the departure it read.
    Departure {
        /// The arm gate's or the reading's escalation.
        escalation: LeverEscalation,
        /// The bound's reach.
        arm: T,
        /// Its first-order departure over that reach, in metres.
        departure: T,
    },
    /// A conic's lift off a plane lies in the band of its first-order
    /// residue, or is not certified (a spiric or a spline).
    Bend(Escalation<geom_brep::ConicBendRead>),
    /// The bound's parting from the face it is tied with is not read:
    /// its arm in the band, or the parting poisoned or straddling the
    /// zero band (no gap of [`Unresolved::Gap`]'s).
    Parting(LeverEscalation),
    /// The witness of a parting off the zero band does not stand it
    /// ([`Tie::witnessed`]): the edge's point at the arm decided against
    /// the parting's side (the edge comes back across the face within
    /// its reach), poisoned, or straddling the zero band.
    Witness(Escalation<BoundSideRead>),
    /// A tied edge against a sphere or a cylinder with no point to
    /// witness its side: a conic with no arc, or a point on the
    /// carrier's axis. An edge bound always has one; this is a defect of
    /// the caller's bound, quoted as a poisoned reading under
    /// `BoundSideUnraisedRead::Unwitnessed`.
    Unwitnessed(Indeterminate),
    /// A tie the charge made ([`TiedBy::Charge`]) whose descent reads no
    /// side: its bend not certified, its jet in the gap or within the
    /// slack, or its parting from the face within the zero band, where
    /// the jet's sign would be its first order's, against an order it
    /// does not read. The charge's Zero is no reading of the bound on
    /// the face, only of its first order not clearing the face's bend,
    /// so it refuses as the charge's own verdict, its margin quoted
    /// under `BoundSideRead::SectorSideCurved`.
    Charge(Classified),
}

impl<T: geom_core::Real> ReadFault<T> {
    /// The indeterminate the fault was read on.
    pub(crate) fn diag(self) -> Indeterminate {
        match self {
            Self::Chord(escalation) | Self::Witness(escalation) => escalation.erased(),
            Self::Bend(escalation) => escalation.erased(),
            Self::Unwitnessed(diag) => diag,
            Self::Departure { escalation, .. } | Self::Parting(escalation) => escalation.diag(),
            Self::Charge(Classified {
                margin,
                band,
                predicate,
            }) => Indeterminate {
                margin,
                band,
                predicate,
                terminal_sliver: false,
            },
        }
    }
}

/// Why [`read`] or `read_side` read no side.
#[derive(Clone, Copy, Debug)]
pub(crate) enum BoundSideFault<T: geom_core::Real> {
    /// The reading before any charge.
    Read(ReadFault<T>),
    /// The curvature charge was decided negative, which only rounding
    /// reaches: the charge is `s·l − l²/lever` at `l = min(s·lever/2,
    /// reach)`, at least `s·l/2`, which is not negative for either sign
    /// of the slope `s` ([`sagitta_charge`]). (A Zero ties the
    /// bound, [`TiedBy::Charge`], and the tie's descent refuses what it
    /// leaves unresolved, [`ReadFault::Charge`].)
    Charge(Refused),
    /// The curvature charge lies in the band, or is not past it at a lever
    /// that is a bound, which shows nothing else.
    ChargeEscalated(Escalation<BoundSideRead>),
}

/// **A first-order distance's reading, with what tied it**: the band's
/// Zero, or a side the band decided and the slack hid; none for a side
/// that stands.
///
/// # Errors
///
/// The reading's escalation, in band.
fn or_tied<N: Names>(
    read: Result<Decided, Refusal<N::Escalation>>,
) -> Result<(Decided, Option<TiedBy>), N::Escalation> {
    match read {
        Ok(decided) => Ok((
            decided,
            (decided.sign == Sign::Zero).then_some(TiedBy::Band),
        )),
        Err(Refusal::Slack {
            decided,
            lower,
            upper,
        }) => Ok((
            decided,
            Some(TiedBy::slack(SlackRefusal::Across { lower, upper })),
        )),
        Err(Refusal::Moved { decided, why }) => Ok((
            decided,
            Some(TiedBy::slack(SlackRefusal::Moved(N::erase(why)))),
        )),
        Err(Refusal::InBand(why)) => Err(why),
    }
}

/// [`first_order_as`]'s reading: a side with the bound's displacement off
/// the face's tangent plane, in metres, and the predicate and decision
/// it was read on; or a tie.
type Settled<T> = Result<(Side, T, geom_core::Predicate, Decided), Tie<T>>;

/// The first order of [`read`] before its charge: a side with the
/// bound's displacement off the face's tangent plane in metres, or a tie.
/// The displacement is decided on `rd` ([`metric::settle_as`]): a side the
/// band decides and the slack does not is tied, its slack the tie's.
fn first_order_as<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
) -> Result<Settled<T>, ReadFault<T>> {
    let n = face.reference.vec();
    let lever = reach.lever();
    let (predicate, (decided, tied)) = match reach {
        BoundSupport::Chord { base, far } => (
            BoundSideRead::ChordSide.erased(),
            or_tied::<BoundSideRead>(metric::settle_reported(
                BoundSideRead::ChordSide,
                Distance::of(far, base, n),
                rd,
            ))
            .map_err(ReadFault::Chord)?,
        ),
        BoundSupport::Extent(_) | BoundSupport::Conic { .. } | BoundSupport::Bisector { .. } => {
            let unread = |escalation| ReadFault::Departure {
                escalation,
                arm: lever.length(),
                departure: rise(dir, n, lever),
            };
            geom_brep::departure_arm(lever, rd.band).map_err(unread)?;
            (
                geom_brep::EntersRead::Enters.erased(),
                or_tied::<geom_brep::EntersRead>(metric::settle_reported(
                    geom_brep::EntersRead::Enters,
                    Distance::departure(Departure::Rise(dir), n, lever),
                    rd,
                ))
                .map_err(|e| unread(LeverEscalation::reading(e.erased())))?,
            )
        }
    };
    Ok(match tied {
        Some(by) => Err(Tie {
            dir,
            reach,
            face,
            rd,
            by,
            predicate,
            decided,
        }),
        None => Ok((
            if decided.sign == Sign::Negative {
                Side::Below
            } else {
                Side::Above
            },
            reach.departure(dir, n).abs(),
            predicate,
            decided,
        )),
    })
}

/// **A bound's side of a face at first order**, read as its [`BoundSupport`]
/// allows, and charged for the face's curvature where the datum carries
/// a lever.
///
/// # The reading, per reach
///
/// A `Zero` here is a [`Tie`], which a consumer may key on as "this
/// bound lies in the plane". So a Zero has to be a distance, not a
/// direction times a lever that is not the bound's own length.
/// - [`BoundSupport::Chord`] (a line edge): its far vertex's signed distance
///   from the plane through the base vertex, in metres
///   ([`geom::plane_offset`]). The edge is its chord, so
///   every point of it lies between the base's distance (`≈ 0`, the
///   vertex is On) and the far vertex's: a Zero puts the whole edge
///   within the band of the plane.
/// - [`BoundSupport::Conic`] (a curved edge): the departure tangent levered at
///   the edge's own extent. A definite sign is exact (the sign of
///   `t̂·n̂`); a Zero is a first-order tangency.
/// - [`BoundSupport::Extent`] (a probe): the direction levered at its arm.
/// - [`BoundSupport::Bisector`]: a subdivision direction has no point behind
///   it, so it is levered at its sector's arm.
///
/// # Why a definite first-order verdict is charged on a curved face
///
/// A first-order verdict is the side of the bound's tangent ray. A side
/// is the side of a stretch the band tells from the face: by the end
/// rule a stretch that stays within the band of the face from the
/// vertex is the vertex's meeting, so a side that holds only that near
/// the vertex is no side. A bound with a curve behind it is read where
/// it goes past the vertex, by its departure
/// (`boolean::sectors::side_read`); for a bound read here the charge
/// asks whether the tangent ray's side clears the band before the
/// face's bend could bring it back.
///
/// It reads the bound's tangent ray, not points of the bound. At
/// distance `l` along the ray, the face departs its tangent plane by
/// at most the sagitta `l²/lever`, so the ray sits at least
/// `g(l) = s·l − l²/lever` off the face on the verdict's side. That
/// lower bound grows faster than the first-order term, and far enough
/// out it flips sign. The witness is a hole wall (`r = 1`, material
/// outside, so the outward normal points at the axis): a direction
/// with `s ≈ 0.0995` is a definite `Exits`, and it does leave the
/// material, but by `l = 0.5` it has crossed back, and the point there
/// sits at `ρ = 1.0726`, INSIDE the material. So the charge is read
/// where `g` peaks, `l* = s·lever/2`, giving `s²·lever/4`, and capped
/// at the reach's own length: a separation witnessed only beyond the
/// bound's own extent is a direction levered at a lever that is not
/// the bound's length. The verdict stands iff that separation clears
/// the band. A bound leaving the face within about `2·sqrt(band/lever)`
/// radians of tangent (or with a reach too short to witness its slope)
/// has a side that is second order: a charge decided Zero ties it
/// ([`TiedBy::Charge`]), and its descent reads the side by the jet, and
/// a charge in the band escalates. A lever that is read is the face's least
/// radius of curvature over every direction, so the Zero is a state of the
/// face where it bends so along the bound, as a ball does, and elsewhere
/// charges more than it bends: the descent, which reads the bend along the
/// bound, tells. One that is a bound ([`ChargeLever::Formed`],
/// [`ChargeLever::Bound`]) may stand below that radius too, so a charge not
/// past the band shows nothing of the face, and escalates without a tie. So
/// does one that the reading's slack takes back from past the band: a better
/// bound might clear the slack, so the slack hid no side.
///
/// The charge asks nothing of which way the face bends, which is sound for
/// either. An elliptic wall is charged for its bend along the ray too
/// ([`ChargeLever::along`]), since a wall is straight along its axis. A plane's
/// lever is infinite, the sagitta underflows to zero, and the charge reduces
/// to the reading just decided definite.
/// A tie takes no charge: it is not a side.
///
/// # The reading it is decided on
///
/// `rd` is the caller's: the run band alone where the bound is read
/// about its own vertex, or, where the side is handed to a cone, over the
/// distance between that vertex and the face's apex
/// ([`crate::link::Cone::given_reading`]). A side the band decides and
/// the slack does not is a tie, and its descent is held to the slack too
/// ([`Tie::descend`]).
pub(crate) fn read<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
) -> Result<FirstOrder<T>, BoundSideFault<T>> {
    let band = rd.band;
    let arm = reach.lever();
    let length = arm.length();
    let (side, displacement, predicate, decided) = match first_order_as(dir, reach, face, rd) {
        Ok(Ok(off)) => off,
        Ok(Err(tie)) => return Ok(FirstOrder::Tied(tie)),
        Err(fault) => return Err(BoundSideFault::Read(fault)),
    };
    let Some(lever) = face.lever else {
        return Ok(FirstOrder::Off(side));
    };
    // **The sagitta bound, and why the textbook ½ is not in it.** At
    // lateral offset `l` a circle of radius `R` departs its tangent
    // line by exactly `R − sqrt(R² − l²) = l²/(R + sqrt(R² − l²))`. The
    // familiar `l²/2R` is that expression's small-`l` LIMIT and is a
    // LOWER bound on it, so charging `l²/2R` would under-charge exactly
    // where the distance is a large fraction of the radius. Dropping
    // the ½ gives `l²/R`, an upper bound unconditionally (`l* ≤ R/2`
    // here, inside the circle's reach).
    // Over a slack the separation clears it too ([`metric::settle_as`]), or
    // the side is the slack's tie, read one order down; at a lever that is a
    // bound it escalates as a charge in band.
    let slope = displacement / length;
    let mut charge = metric::Charge::of(slope, lever, arm);
    if let Some(along) = lever.along(dir, slope) {
        charge = charge.max(metric::Charge::of(slope, along, arm));
    }
    match metric::settle_charge(BoundSideRead::SectorSideCurved, charge, rd) {
        Ok(cleared) => match Refused::of(cleared, band) {
            None => Ok(FirstOrder::Off(side)),
            Some(Refused::Zero(_)) => Ok(FirstOrder::Tied(Tie {
                dir,
                reach,
                face,
                rd,
                by: TiedBy::Charge,
                predicate: BoundSideRead::SectorSideCurved.erased(),
                decided: cleared,
            })),
            Some(refused) => Err(BoundSideFault::Charge(refused)),
        },
        Err(Refusal::InBand(diag)) => Err(BoundSideFault::ChargeEscalated(diag)),
        Err(Refusal::Slack { lower, upper, .. }) => Ok(FirstOrder::Tied(Tie {
            dir,
            reach,
            face,
            rd,
            by: TiedBy::slack(SlackRefusal::Across { lower, upper }),
            predicate,
            decided,
        })),
        Err(Refusal::Moved { why, .. }) => Ok(FirstOrder::Tied(Tie {
            dir,
            reach,
            face,
            rd,
            by: TiedBy::slack(SlackRefusal::Moved(why.erased())),
            predicate,
            decided,
        })),
    }
}

/// [`read`], descended where first order ties ([`Tie::descend`]).
#[cfg(test)]
pub(crate) fn read_side<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    face: FaceDatum<T>,
    rd: Reading<T>,
) -> Result<BoundSide, BoundSideFault<T>> {
    match read(dir, reach, face, rd)? {
        FirstOrder::Off(side) => Ok(BoundSide::Off(side)),
        FirstOrder::Tied(tie) => tie
            .descend()
            .map(BoundSide::Tied)
            .map_err(BoundSideFault::Read),
    }
}

/// **A bound's side of a plane with no curvature charge** (a splitting
/// plane's): `read_side` with no charge to refuse, where a bound whose
/// reach the band does not read as a length is tied rather than refused
/// ([`Tie::of_unread_reach`]): such an edge lies within the band of the
/// plane wherever its bend leaves it, and the descent reads it so.
pub(crate) fn read_plane_side<T: Decide>(
    dir: Vec3<T>,
    reach: BoundSupport<T>,
    reference: ReferenceNormal<T>,
    band: Band,
) -> Result<BoundSide, ReadFault<T>> {
    let face = FaceDatum::of_plane(reference);
    let rd = Reading::plain(band);
    let tie = match first_order_as(dir, reach, face, rd) {
        Ok(Ok((side, ..))) => return Ok(BoundSide::Off(side)),
        Ok(Err(tie)) => tie,
        Err(fault) => Tie::of_unread_reach(dir, reach, face, fault, rd).ok_or(fault)?,
    };
    tie.descend().map(BoundSide::Tied)
}

/// **The curvature charge**: the least separation from a face that a
/// ray leaving it at `slope` (a sine) keeps past a bend of radius
/// `lever`, `slope·l − l²/lever`, read at `l = min(slope·lever/2,
/// reach)`, where it peaks within the reach. [`read`] carries the
/// argument and the witness; `vtxfac::faces_holding_pierce` charges a
/// held pierce's run with it.
///
/// `lever` may be a bound, and the charge is then one.
pub(crate) fn sagitta_charge<T: Decide>(slope: T, lever: ChargeLever<T>, reach: T) -> Held<T> {
    let [slope, half, reach] = [slope, T::from_f64(0.5), reach].map(Held::read);
    let lever = lever.held();
    let l = geom_core::Arithmetic::min(slope * half * lever, reach);
    slope * l - geom_core::Arithmetic::powi(l, 2) / lever
}

impl<T: Decide> Tie<T> {
    /// **A bound whose reach the band does not read as a length**, tied:
    /// `fault` is [`read`]'s, on the arm gate's rung (the reach is within
    /// the band, or decided zero there). A consumer that reads such a
    /// bound as lying within the band of the plane (the split walk: a
    /// conic edge whose whole extent is in the band) ties it here and
    /// descends it as any tie; the Zero quoted is the arm's. `None` for
    /// any other fault.
    pub(crate) fn of_unread_reach(
        dir: Vec3<T>,
        reach: BoundSupport<T>,
        face: FaceDatum<T>,
        fault: ReadFault<T>,
        rd: Reading<T>,
    ) -> Option<Self> {
        match fault {
            ReadFault::Departure { escalation, .. }
                if escalation.rung() == geom_brep::LeverRung::Arm =>
            {
                Some(Self {
                    dir,
                    reach,
                    face,
                    rd,
                    by: TiedBy::Band,
                    predicate: geom_brep::EntersRead::EntersArm.erased(),
                    decided: Decided {
                        sign: Sign::Zero,
                        margin: escalation.diag().margin,
                        predicate: geom_brep::EntersRead::EntersArm.erased(),
                    },
                })
            }
            _ => None,
        }
    }

    /// **The tied bound's side one order down**: the sign of
    /// `(κ_b·n̂ − II_F(d̂, d̂))·l²/2` ([`geom_brep::parting`]), the
    /// bound's bend past the face's normal section along it, at the
    /// shortest of the bound's reach, the face's charge lever and its
    /// smallest radius of curvature, on the first order's own ladder:
    /// within the zero band, [`Descent::Rides`]. A parting off the zero
    /// band (decided, or finite and in the gap between the zero band and
    /// the escalation band on one side) is read by [`Self::witnessed`]:
    /// a tied line or conic edge against a sphere or a cylinder stands on
    /// its own point at the arm ([`Descent::Leaves`] on the witness's
    /// side, [`Unresolved::Returned`] within its zero band,
    /// [`Unresolved::Gap`] in its gap); every other bound takes the
    /// parting's own verdict, [`Descent::Leaves`] decided and
    /// [`Unresolved::Gap`] in the gap. The bound's bend is a conic's curvature, a bisector's sector face's
    /// normal section along it, and nothing for a line edge or a probe,
    /// which are straight; a plane's section is nothing. A bend no reading
    /// certifies is [`Unresolved::Uncertified`].
    ///
    /// A conic against a plane is read by its certified lift
    /// ([`geom_brep::conic_bend_over`]), whose `Tangent` is the whole
    /// edge within the band of the plane; a line edge or a probe against
    /// a plane rides it.
    ///
    /// The parting is decided on the reading the tie was decided on
    /// ([`metric::settle_as`]): one the band decides and the slack does not
    /// is [`Unresolved::Slack`]. A tie the slack made
    /// ([`TiedBy::Slack`]) descends by its rise at the arm and its parting
    /// together ([`Departure::Jet`]), its point's displacement to second
    /// order, and rides nothing, its first order being the band's side.
    /// The certified lift takes the slack off the height that it shows
    /// ([`geom_brep::conic_bend_over`]): a side not shown past the slack is
    /// [`Unresolved::Slack`]. That is asked of the band's tie alone, since a
    /// slack's tie reads no side whatever the lift. A tie the charge
    /// made ([`TiedBy::Charge`]) descends by the same jet: its first
    /// order is decided and too shallow to outlast the face's bend, so
    /// the side at the arm is the rise and the parting together, and a
    /// jet within the zero band there is the bound back on the face
    /// ([`Unresolved::Returned`]), not riding it. Its jet stands only on
    /// a parting decided off the zero band: an osculating bound's jet is
    /// its first order alone, which the order past the parting may
    /// outweigh at the arm. What it leaves unresolved otherwise refuses:
    /// the charge's Zero is not the bound on the face.
    ///
    /// # Errors
    ///
    /// [`ReadFault::Bend`]: a conic's lift against a plane in the band of
    /// its first-order residue, or a spiric's or a spline's, which
    /// certify no bend. [`ReadFault::Parting`]: the parting's arm in the
    /// band, or the parting poisoned (a singular point's jet) or
    /// straddling the zero band. [`ReadFault::Witness`]: a witness decided
    /// against the parting's side, poisoned or straddling the zero band.
    /// [`ReadFault::Unwitnessed`]: a witnessed edge with no point to read.
    /// [`ReadFault::Charge`]: a tie the charge made whose bend is not
    /// certified, whose parting lies within the zero band or is not
    /// decided off it, or whose jet lies in the gap or within the slack.
    pub(crate) fn descend(self) -> Result<Descent, ReadFault<T>> {
        let read = self.read_down()?;
        match (self.by, read) {
            (TiedBy::Charge, Descent::Unresolved(why)) if why != Unresolved::Returned => {
                Err(self.charge_refusal())
            }
            _ => Ok(read),
        }
    }

    /// A tie the charge made that its descent reads no side of: the
    /// charge's own Zero ([`ReadFault::Charge`]).
    fn charge_refusal(self) -> ReadFault<T> {
        ReadFault::Charge(Classified {
            margin: self.decided.margin,
            band: self.rd.band,
            predicate: self.predicate,
        })
    }

    /// [`Self::descend`] before a tie the charge made refuses what it
    /// leaves unresolved.
    fn read_down(self) -> Result<Descent, ReadFault<T>> {
        let (face, reach, rd) = (self.face, self.reach, self.rd);
        let band = rd.band;
        let uncertified = Ok(Descent::Unresolved(Unresolved::Uncertified));
        let slack = Descent::Unresolved(Unresolved::Slack);
        // What a reading no order below the first parts from the face
        // reads, where the parting is read (`zero`) and where no parting
        // is (`flat`: a straight bound or a conic on a plane), and whether
        // the bound departs by its first order too (`jet`). A band tie
        // rides. A slack tie's first order is the band's side, hidden in
        // the slack, so neither its riding nor a side read on the band
        // alone is a reading of it. A charge tie's first order is decided
        // off the face's tangent plane: its jet within the zero band is
        // the bound back on the face at the arm, and a plane, which takes
        // no charge, reads it no side.
        let (zero, flat, jet) = match self.by {
            TiedBy::Band => (Descent::Rides, Descent::Rides, false),
            TiedBy::Slack(_) => (slack, slack, true),
            TiedBy::Charge => (
                Descent::Unresolved(Unresolved::Returned),
                Descent::Unresolved(Unresolved::Uncertified),
                true,
            ),
        };
        let own = match (face.bend, reach) {
            (FaceBend::Fitted, _) | (_, BoundSupport::Bisector { bend: None, .. }) => {
                return uncertified;
            }
            (FaceBend::Plane, BoundSupport::Conic { extent, bend, .. }) => {
                let (dir, extent, n) = (self.dir, extent.length(), face.reference);
                let side = || geom_brep::conic_bend_side(dir, extent, bend, n, band);
                // A tie that is not the band's reads no side whatever the lift,
                // and refuses where the lift does.
                if jet {
                    return side().map(|_| flat).map_err(ReadFault::Bend);
                }
                let over = match rd.slack {
                    None => side().map(BendOver::Side),
                    Some(by) => geom_brep::conic_bend_over(dir, extent, bend, n, by, band),
                };
                return Ok(match over.map_err(ReadFault::Bend)? {
                    BendOver::WithinSlack => slack,
                    BendOver::Side(side) => Side::of(side).map_or(flat, Descent::Leaves),
                });
            }
            (FaceBend::Plane, BoundSupport::Chord { .. } | BoundSupport::Extent(_)) => {
                return Ok(flat);
            }
            (
                _,
                BoundSupport::Bisector {
                    bend: Some(bend), ..
                },
            ) => bend,
            (FaceBend::Implicit { .. }, BoundSupport::Chord { .. } | BoundSupport::Extent(_)) => {
                Vec3::zero()
            }
            (FaceBend::Implicit { .. }, BoundSupport::Conic { bend, .. }) => match bend.bounds {
                geom_brep::BendBounds::Planar { .. } => bend.curvature,
                geom_brep::BendBounds::Unbounded | geom_brep::BendBounds::Within { .. } => {
                    return uncertified;
                }
            },
        };
        let n = face.reference.vec();
        let Some(section) = face.bend.section(self.dir.normalize(), n) else {
            return uncertified;
        };
        let lever = match face.lever {
            None => None,
            Some(
                ChargeLever::Read(lever)
                | ChargeLever::Formed(lever)
                | ChargeLever::Wall(WallLever { section: lever, .. }),
            ) => Some(lever),
            // A chart's bend is fitted, which this order does not read.
            Some(ChargeLever::Bound(_)) => return uncertified,
        };
        let arm = [lever, face.bend.radius()]
            .into_iter()
            .flatten()
            .map(geom_core::Lever::curvature_radius)
            .fold(reach.lever(), geom_core::Lever::min);
        geom_brep::parting_arm(arm.length(), band).map_err(ReadFault::Parting)?;
        let bend = own - n * section;
        // A charge tie's jet stands on its parting: where the bound's
        // bend and the face's normal section along it agree within the
        // zero band (an osculating bound), the jet at the arm is its
        // first order alone, and the order past the parting, which the
        // jet does not read, may outweigh a rise that shallow there.
        if self.by == TiedBy::Charge {
            let parted = Distance::departure(Departure::Parted(bend), n, arm);
            match metric::settle_as(TANGENT_SECTOR_ORDER2, parted, rd) {
                Ok(Sign::Positive | Sign::Negative) => {}
                Ok(Sign::Zero) | Err(_) => return Err(self.charge_refusal()),
            }
        }
        // A tie of the slack's or the charge's departs by its first order
        // too: its displacement at the arm is the rise and the parting
        // together.
        let parting = Distance::departure(
            if jet {
                Departure::Jet(self.dir, bend)
            } else {
                Departure::Parted(bend)
            },
            n,
            arm,
        );
        let leading = match metric::settle_as(TANGENT_SECTOR_ORDER2, parting, rd) {
            Ok(Sign::Zero) => return Ok(zero),
            Ok(Sign::Negative) => Some(Side::Below),
            Ok(Sign::Positive) => Some(Side::Above),
            Err(Refusal::Slack { .. } | Refusal::Moved { .. }) => return Ok(slack),
            Err(Refusal::InBand(diag)) if diag.in_band() => None,
            Err(Refusal::InBand(diag)) => {
                return Err(ReadFault::Parting(geom_brep::LeverEscalation::reading(
                    diag,
                )));
            }
        };
        self.witnessed(leading, arm.length())
    }

    /// **The witness of a parting off the zero band**: a tied edge's own
    /// point at the parting's arm ([`BoundSupport::witness`]), its signed
    /// distance from a sphere's or a cylinder's carrier
    /// ([`crate::link::Round`], [`Distance::at`]), decided on the tie's
    /// reading under `BoundSideRead::WitnessSide`. Where the parting was
    /// decided toward `leading`, a witness decided on that side is
    /// [`Descent::Leaves`], one within the zero band
    /// [`Unresolved::Returned`], one in the gap [`Unresolved::Gap`], one
    /// the slack refuses [`Unresolved::Slack`]. Where the parting lay in
    /// the gap (`leading` `None`), the witness decides alone on the same
    /// ladder. A bound that is no edge (a bisector, a probe), and a face
    /// with no round carrier (a cone, a torus), take the parting's own
    /// verdict: no witness reads them.
    ///
    /// # Errors
    ///
    /// [`ReadFault::Witness`]: a witness decided against the parting's
    /// side, poisoned or straddling the zero band.
    /// [`ReadFault::Unwitnessed`]: an edge with no point to read.
    fn witnessed(self, leading: Option<Side>, arm: T) -> Result<Descent, ReadFault<T>> {
        let unwitnessed = leading.map_or(Descent::Unresolved(Unresolved::Gap), Descent::Leaves);
        let FaceBend::Implicit {
            round: Some(round), ..
        } = self.face.bend
        else {
            return Ok(unwitnessed);
        };
        if matches!(
            self.reach,
            BoundSupport::Extent(_) | BoundSupport::Bisector { .. }
        ) {
            return Ok(unwitnessed);
        }
        let rd = self.rd;
        let Some(offset) = self
            .reach
            .witness(arm)
            .and_then(|w| Distance::at(&round, w))
        else {
            return Err(ReadFault::Unwitnessed(Indeterminate {
                margin: geom_core::MarginDiag::INVALID,
                band: rd.band,
                predicate: BoundSideUnraisedRead::Unwitnessed.erased(),
                terminal_sliver: false,
            }));
        };
        let decided = match metric::settle_reported(BoundSideRead::WitnessSide, offset, rd) {
            Ok(decided) => decided,
            Err(Refusal::Slack { .. } | Refusal::Moved { .. }) => {
                return Ok(Descent::Unresolved(Unresolved::Slack));
            }
            Err(Refusal::InBand(why)) if why.erased().in_band() => {
                return Ok(Descent::Unresolved(Unresolved::Gap));
            }
            Err(Refusal::InBand(why)) => return Err(ReadFault::Witness(why)),
        };
        let side = match decided.sign {
            Sign::Zero => return Ok(Descent::Unresolved(Unresolved::Returned)),
            Sign::Positive => Side::Above,
            Sign::Negative => Side::Below,
        };
        match leading {
            Some(lead) if lead != side => {
                Err(ReadFault::Witness(geom_core::k_stats::gate_rejection(
                    BoundSideRead::WitnessSide,
                    decided,
                    rd.band,
                    match lead {
                        Side::Above => geom_core::SizedPass::Positive,
                        Side::Below => geom_core::SizedPass::Negative,
                    },
                )))
            }
            _ => Ok(Descent::Leaves(side)),
        }
    }
}

/// The parting's reading, and a charge tie's jet ([`Tie::descend`]).
const TANGENT_SECTOR_ORDER2: geom_brep::EntersRead = geom_brep::EntersRead::SectorOrder2;

/// **A sector's bounds' curves and its face's carrier**
/// (`boolean::sectors::BoolSector::carried`).
#[derive(Clone, Debug)]
pub(crate) struct BoundCarriers<T: geom_core::Real, W> {
    /// The start bound's curve out of the base vertex: its edge, or a
    /// divider's section of its face; `None` where it has neither.
    pub start: Option<BoundCurve<T, W>>,
    /// The end bound's curve.
    pub end: Option<BoundCurve<T, W>>,
    /// The face's carrier, where the face has a tangent plane at the
    /// vertex.
    pub face: Option<geom::Surface<T>>,
    /// A spline carrier's certified arm, which a bound's side of it is
    /// charged at; `None` for any other carrier.
    pub arm: Option<ChartLever<T, W>>,
    /// The face, by the name `W` that its arm refuses under and the
    /// partner's edges hold it by ([`BoundCurve::recorded`]).
    pub who: W,
    /// The base vertex's point.
    pub at: Point3<T>,
    /// Whether the start bound, then the end bound, is a divider that
    /// stands clear of every edge and plane read at the point.
    pub clear: [bool; 2],
}

/// **A spline face's charge lever at a vertex, read when a charge first
/// asks**: its chart's certified arm at the vertex over the farthest
/// reach of the vertex's own bounds, on the value channel
/// ([`geom_brep::ValueLanes::chart_arm`], as a pierce of a spline face
/// reads it), or why none is read. A
/// spline's least radius of curvature is poison, so this is the only
/// lever it has. `who` names the face to a refusal.
///
/// The arm bounds the chart's bend within its own radius of the vertex,
/// not along every bound a charge reads: a bound of the partner star may
/// reach further. A charge stays within it by its own shape, not by this
/// lever: the sagitta charge reads no further than `slope·lever/2`, half
/// the arm (`sagitta_charge`), and a cut ray's `L/arm` past the arm is at
/// least one, past any sine (`boolean::sectors::cut_ray`).
#[derive(Clone, Debug)]
pub(crate) struct ChartLever<T: geom_core::Real, W> {
    /// Whose face it is, for the reader's refusal.
    pub who: W,
    chart: SplineChart<T>,
    at: Point3<T>,
    reach: Option<T>,
    /// The chart's net as its screw's, where it is a screw's wall.
    screw: Option<std::sync::Arc<geom::surfaces::screw_fit::ScrewNet>>,
    /// The scalar's reader of the arm ([`geom_brep::ValueLanes::chart_arm`]).
    arm_of: ChartArm<T>,
    read: std::sync::OnceLock<Result<f64, geom_brep::ChartArmRefusal>>,
}

/// [`geom_brep::ValueLanes::chart_arm`] at `T`.
type ChartArm<T> = fn(
    &geom::NurbsSurface<<T as geom_core::Real>::Value>,
    Option<&geom::surfaces::screw_fit::ScrewNet>,
    Point3<<T as geom_core::Real>::Value>,
    <T as geom_core::Real>::Value,
) -> Result<f64, geom_brep::ChartArmRefusal>;

/// A spline carrier's chart ([`geom::Surface::spline_chart`]), held.
#[derive(Clone, Debug)]
enum SplineChart<T: geom_core::Real> {
    Nurbs(std::sync::Arc<geom::NurbsSurface<T>>),
    Approx(std::sync::Arc<geom::ApproxSurface<T>>),
}

impl<T: geom_core::Real> SplineChart<T> {
    fn of(surface: &geom::Surface<T>) -> Option<Self> {
        match surface {
            geom::Surface::Nurbs(n) => Some(Self::Nurbs(n.clone())),
            geom::Surface::Approx(a) => Some(Self::Approx(a.clone())),
            _ => None,
        }
    }

    fn chart(&self) -> &geom::NurbsSurface<T> {
        match self {
            Self::Nurbs(n) => n,
            Self::Approx(a) => a.fit(),
        }
    }
}

impl<T: geom_brep::ScalarLanes, W> ChartLever<T, W> {
    /// The lever of `surface`, the face `who`'s carrier, at its vertex
    /// `at`, whose bounds reach no further than `reach` (`None`: over no
    /// length); `None` where the carrier is no spline.
    pub(crate) fn new(
        who: W,
        surface: &geom::Surface<T>,
        at: Point3<T>,
        reach: Option<T>,
    ) -> Option<Self> {
        Some(Self {
            who,
            chart: SplineChart::of(surface)?,
            at,
            reach,
            screw: surface.approx().and_then(|a| a.screw_net()),
            arm_of: T::chart_arm,
            read: std::sync::OnceLock::new(),
        })
    }
}

impl<T: geom_core::Real, W> ChartLever<T, W> {
    /// The chart's certified arm at the vertex, a bound read on the
    /// chart's value view.
    ///
    /// # Errors
    ///
    /// Why no arm is read: the chart's own refusal there.
    pub(crate) fn arm(&self) -> Result<f64, geom_brep::ChartArmRefusal> {
        *self.read.get_or_init(|| {
            let v = geom_core::Real::without_tangent;
            (self.arm_of)(
                &self.chart.chart().value_view(),
                self.screw.as_deref(),
                self.at.map(v),
                self.reach.map_or_else(geom_core::Real::zero, v),
            )
        })
    }
}

/// **A curve out of a vertex, as its departure is read**: its carrier,
/// its parameters, and the end at the vertex. `W` names a face.
#[derive(Clone, Debug)]
pub(crate) struct BoundCurve<T: geom_core::Real, W> {
    /// The carrier.
    pub carrier: geom::Curve3<T>,
    /// Its parameters.
    pub params: (T, T),
    /// The end at the vertex: `Start` where the bound's half-edge walks
    /// `t₀ → t₁`.
    pub from: geom_brep::curve_pair::SpanEnd,
    /// The partner vertex's faces it is on by the glue's record: those the
    /// glue door decided one carrier with a face the edge bounds. Empty
    /// where nothing is glued, where the sectors were built against no
    /// partner vertex, and on a divider, which is no edge.
    pub recorded: Vec<W>,
    /// The rims it stands beside: one for each junction of a face it lies on
    /// with a face of the partner vertex. An edge lies on two faces, and either
    /// may hold one; a divider lies on its sector's own. Empty where nothing is
    /// glued, and where the sectors were built against no partner vertex.
    pub rims: Vec<BesideRim<T, W>>,
}

/// **A junction of a face a curve lies on**, as the curve's departure reads
/// it: the partner's `face`, the `rim`, and the `side` of `face`'s carrier
/// the curve's own face is on, everywhere but at the rim.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BesideRim<T: geom_core::Real, W> {
    /// The partner's face.
    pub face: W,
    /// The rim both faces end on.
    pub rim: crate::rim_wedge::Rim<T>,
    /// The sign of `face`'s residual on the curve's own face.
    pub side: geom_core::Sign,
}

impl<T: geom_core::Real, W: PartialEq> BoundCurve<T, W> {
    /// Whether the glue's record puts the edge on `face`.
    pub(crate) fn recorded_on(&self, face: &W) -> bool {
        self.recorded.contains(face)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_brep::ConicBend;
    use geom_core::Tol;
    use geom_core::test_support::fixture_lever;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A quarter of the unit circle leaving the origin along `t` (in
    /// the `xz` plane, `tilt` off `+x` toward `+z`), bending toward
    /// `bend` turned by the same `tilt` about `y` (so square to `t`).
    fn quarter_arc(bend: Vec3<f64>, tilt: f64) -> (Vec3<f64>, BoundSupport<f64>) {
        let span = core::f64::consts::FRAC_PI_2;
        let (c, s) = (tilt.cos(), tilt.sin());
        let t = Vec3::new(c, 0.0, s);
        let bend = Vec3::new(c * bend.x - s * bend.z, bend.y, s * bend.x + c * bend.z);
        assert!(
            t.dot(bend).abs() < 1e-15,
            "the bend is square to the tangent"
        );
        let carrier = geom::Curve3::circle(
            Point3::origin() + bend,
            t.cross(bend),
            geom_core::Size::fixture(1.0),
            -bend,
        );
        let extent = geom_brep::edge_extent_inf(&carrier, 0.0, span);
        let tangent = carrier.deriv(0.0);
        let bend = ConicBend::of(&carrier, tangent, carrier.deriv2(0.0), span);
        (
            tangent.normalize() * extent.length(),
            BoundSupport::Conic {
                extent,
                reach: geom_brep::LeverBounds::Exact(extent),
                bend,
                arc: ConicArc::on(&carrier, 0.0, span),
            },
        )
    }

    /// **A charge in band is final only where its lever is read**, over
    /// enclosures: a carrier's least radius is the face's own, so a tangent
    /// ray whose charge lies in the band there is in it on every smaller box.
    /// A chart's arm is a bound, which a smaller box may lengthen, and so is
    /// one formed over a run, and the same charge stays open, running up
    /// without end. Red where the
    /// charge forgets which it was.
    #[test]
    fn a_charge_in_band_is_final_only_where_its_lever_is_read() {
        let i = <geom_core::Interval as geom_core::Real>::from_f64;
        let b = band();
        // `s²·lever/4`, peaking at `s·lever/2`, well inside the reach.
        let slope = (2.0 * (b.zero() + b.escalate())).sqrt();
        let refused = |lever: ChargeLever<geom_core::Interval>| {
            let charge =
                geom_core::Margin::held(sagitta_charge(i(slope), lever, i(1.0))).lower_bound();
            let e = geom_core::k_stats::decide_reported(BoundSideRead::SectorSideCurved, charge, b)
                .expect_err("the charge lies in the band");
            let e = e.erased();
            (e.in_band(), e.terminal_sliver)
        };
        assert_eq!(refused(ChargeLever::Read(i(1.0))), (true, true), "read");
        assert_eq!(
            refused(ChargeLever::Formed(i(1.0))),
            (false, false),
            "formed"
        );
        assert_eq!(refused(ChargeLever::Bound(1.0)), (false, false), "a bound");
    }

    /// **A ray near a wall's rulings is charged for the bend along it**: one
    /// whose charge at the section's own lever lies in the band has a side on a
    /// wall it crosses 0.38 rad off the rulings, where the wall bends a seventh
    /// as much, and none square across them. The charge is under what the ray
    /// stands off the wall, from inside it, where the wall bends back to it.
    ///
    /// Mutants: the section's lever along every ray, red on the side; the
    /// section's over the sine, or over its fourth power, for over its square,
    /// each red on the charge.
    #[test]
    fn a_ray_near_a_walls_rulings_is_charged_for_the_bend_along_it() {
        let b = band();
        let (axis, z) = (Vec3::unit_y(), Vec3::unit_z());
        let radius = 0.86;
        let slope = (2.0 * (b.zero() + b.escalate()) / radius).sqrt();
        let lever = ChargeLever::Wall(WallLever {
            section: radius,
            axis,
        });
        for (across, clears) in [(0.38_f64.sin(), true), (1.0, false)] {
            let ray = Vec3::new(
                (across * across - slope * slope).sqrt(),
                (1.0 - across * across).sqrt(),
                slope,
            );
            let bound = BoundSupport::Chord {
                base: Point3::origin(),
                far: Point3::origin() + ray,
            };
            let normal = OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG);
            let face = FaceDatum::of_face(normal, FaceBend::cylinder(z, axis, radius), lever);
            let read = read(ray, bound, face, Reading::plain(b));
            assert_eq!(
                matches!(read, Ok(FirstOrder::Off(Side::Above))),
                clears,
                "{across}"
            );
            let Some(ChargeLever::Formed(along)) = lever.along(ray, slope) else {
                panic!("a wall's lever along a ray is a length")
            };
            // Where the charge peaks, off a wall about `z = radius`.
            let l = 0.5 * slope * along;
            let charge = slope * l - l * l / along;
            let off = radius - (l * ray.x).hypot(radius - l * ray.z);
            assert!(
                charge > 0.0 && charge <= off && off < 1.6 * charge,
                "{across}: a charge of {charge:e}, {off:e} off"
            );
        }
    }

    /// **A box of rays that holds the axis is charged, and the axis itself is
    /// not**: a ray along a wall's axis is a first-order tie, at a point and at
    /// an enclosure, and a box about one whose slope is decided reads its side.
    #[test]
    fn a_box_of_rays_about_a_walls_axis_has_a_charge() {
        fn at<T: Decide>(ray: Vec3<T>, b: Band) -> Option<Side> {
            let k = T::from_f64;
            let (axis, z) = (Vec3::unit_y(), Vec3::unit_z());
            let normal = OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG);
            let bend = FaceBend::Implicit {
                gradient: z,
                hessian: Mat3::from_cols(Vec3::unit_x(), Vec3::zero(), Vec3::unit_z()),
                radius: k(1.0),
                round: None,
            };
            let lever = ChargeLever::Wall(WallLever {
                section: k(1.0),
                axis,
            });
            let bound = BoundSupport::Chord {
                base: Point3::origin(),
                far: Point3::origin() + ray,
            };
            let face = FaceDatum::of_face(normal, bend, lever);
            match read(ray, bound, face, Reading::plain(b)) {
                Ok(FirstOrder::Off(side)) => Some(side),
                Ok(FirstOrder::Tied(tie)) => {
                    assert_eq!(tie.by, TiedBy::Band);
                    None
                }
                Err(_) => panic!("undecided"),
            }
        }
        let b = band();
        assert_eq!(at(Vec3::<f64>::unit_y(), b), None);
        assert_eq!(at(Vec3::<geom_core::Interval>::unit_y(), b), None);
        // The rise clears the band and the box reaches a slope either side of
        // the axis's plane, whose own sine is no more than the rise.
        let wide = |lo, hi| geom_core::Interval::from_bounds(lo, hi);
        let rise = 100.0 * b.escalate();
        let ray = Vec3::new(
            wide(-0.1 * rise, 0.1 * rise),
            wide(1.0 - 1e-15, 1.0),
            wide(rise, 1.01 * rise),
        );
        assert_eq!(at(ray, b), Some(Side::Above));
    }

    /// **No side changes for the bend being read along the ray**: whatever an
    /// elliptic wall's reading decides of a ray at the section's bound alone, it
    /// decides at the lever along the ray. The sides it gains are the wall's own,
    /// at the point of the ray where its charge peaks. The wall is round, with its
    /// lever a bound, so that the truth is in closed form.
    #[test]
    fn a_walls_lever_along_a_ray_changes_no_side() {
        let b = band();
        let mut rng = test_utils::fuzz::start("wall-lever-along-a-ray");
        let (axis, z) = (Vec3::unit_y(), Vec3::unit_z());
        let (mut kept, mut gained) = (0, 0);
        for case in 0..test_utils::fuzz::scaled(20_000) {
            let radius = rng.log_uniform(1e-3, 10.0);
            // About where a charge meets the band at the radius alone.
            let slope = ((b.escalate() / radius).sqrt() * rng.log_uniform(1e-2, 1e2)).min(0.9);
            let across = slope.max(rng.log_uniform(slope, 1.0)).min(1.0);
            let sign = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
            let ray = Vec3::new(
                (across * across - slope * slope).max(0.0).sqrt(),
                (1.0 - across * across).max(0.0).sqrt(),
                sign * slope,
            )
            .normalize();
            let reach = rng.log_uniform(1e-2, 10.0);
            let bound = BoundSupport::Chord {
                base: Point3::origin(),
                far: Point3::origin() + ray * reach,
            };
            // The wall bends up to the ray, or down from it.
            let bends = if rng.unit() < 0.5 { 1.0 } else { -1.0 };
            let normal = OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG);
            let bend = FaceBend::cylinder(-z * bends, axis, radius);
            let side = |lever| {
                let face = FaceDatum::of_face(normal, bend, lever);
                match read_side(ray, bound, face, Reading::plain(b)) {
                    Ok(BoundSide::Off(side) | BoundSide::Tied(Descent::Leaves(side))) => Some(side),
                    _ => None,
                }
            };
            let what = format!(
                "case {case}, radius {radius:e}, slope {slope:e}, sine {across:e}, reach {reach:e} ({})",
                test_utils::fuzz::replay()
            );
            let new = side(ChargeLever::Wall(WallLever {
                section: radius,
                axis,
            }));
            match side(ChargeLever::Formed(radius)) {
                Some(old) => {
                    assert_eq!(new, Some(old), "{what}");
                    kept += 1;
                }
                None if new.is_some() => {
                    let l = (0.5 * slope * radius / across.powi(2)).min(reach);
                    // How far the ray stands over the wall about `bends·radius`.
                    let off = bends * (radius - (l * ray.x).hypot(radius - bends * l * ray.z));
                    let truly = if off > 0.0 { Side::Above } else { Side::Below };
                    assert_eq!(new, Some(truly), "{what}");
                    gained += 1;
                }
                None => {}
            }
        }
        println!("{kept} kept, {gained} gained");
        assert!(kept > 0 && gained > 0, "{kept} kept, {gained} gained");
    }

    /// **No box of rays loses a side for the bend being read along it**: boxes
    /// from a point to a tenth of the sine wide, their charges about the band.
    ///
    /// Mutant, red: the charge along the ray in place of the larger of the two.
    #[test]
    fn a_wide_box_of_rays_keeps_the_side_it_had() {
        use geom_core::Interval;
        let b = band();
        let mut rng = test_utils::fuzz::start("wall-lever-over-a-box");
        let point = |x: f64| Interval::from_bounds(x, x);
        let (axis, z) = (Vec3::<Interval>::unit_y(), Vec3::<Interval>::unit_z());
        let (mut kept, mut gained) = (0, 0);
        for case in 0..test_utils::fuzz::scaled(20_000) {
            let radius = rng.log_uniform(1e-3, 10.0);
            let slope = ((b.escalate() / radius).sqrt() * rng.log_uniform(0.3, 30.0)).min(0.5);
            let across = rng.log_uniform(slope, 1.0);
            let half = across * rng.log_uniform(1e-15, 0.1);
            let wide = |x: f64| Interval::from_bounds(x - half, x + half);
            let ray = Vec3::new(
                wide((across * across - slope * slope).max(0.0).sqrt()),
                wide((1.0 - across * across).max(0.0).sqrt()),
                wide(slope),
            );
            let bound = BoundSupport::Chord {
                base: Point3::origin(),
                far: Point3::origin() + ray,
            };
            let bend = FaceBend::Implicit {
                gradient: z,
                hessian: Mat3::from_cols(
                    Vec3::unit_x() * point(1.0 / radius),
                    Vec3::zero(),
                    z * point(1.0 / radius),
                ),
                radius: point(radius),
                round: None,
            };
            let normal = OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG);
            let side = |lever| {
                let face = FaceDatum::of_face(normal, bend, lever);
                match read(ray, bound, face, Reading::plain(b)) {
                    Ok(FirstOrder::Off(side)) => Some(side),
                    _ => None,
                }
            };
            let section = point(radius);
            let old = side(ChargeLever::Formed(section));
            let new = side(ChargeLever::Wall(WallLever { section, axis }));
            if old.is_some() {
                let replay = test_utils::fuzz::replay();
                assert_eq!(
                    new, old,
                    "case {case}, radius {radius:e}, slope {slope:e}, sine {across:e} ± {half:e} \
                     ({replay})"
                );
                kept += 1;
            } else if new.is_some() {
                gained += 1;
            }
        }
        assert!(kept > 0 && gained > 0, "{kept} kept, {gained} gained");
    }

    /// **A charge within the zero ties only at a lever that is read**: at
    /// one that is a bound the face may bend less, so the side is undecided
    /// there and nothing is read one order down. Red where a bound's Zero
    /// is taken for the threshold.
    #[test]
    fn a_charge_within_the_zero_ties_only_where_its_lever_is_read() {
        let b = band();
        let slope = (2.0 * b.zero()).sqrt();
        let up = Vec3::new((1.0 - slope * slope).sqrt(), 0.0, slope);
        let z = Vec3::new(0.0, 0.0, 1.0);
        let bound = BoundSupport::Chord {
            base: Point3::origin(),
            far: Point3::origin() + up,
        };
        let at = |lever| {
            let normal = OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG);
            let face = FaceDatum::of_face(normal, FaceBend::ball(z, 1.0), lever);
            read(up, bound, face, Reading::plain(b))
        };
        assert!(
            matches!(
                at(ChargeLever::Read(1.0)),
                Ok(FirstOrder::Tied(Tie {
                    by: TiedBy::Charge,
                    ..
                }))
            ),
            "read"
        );
        for lever in [ChargeLever::Formed(1.0), ChargeLever::Bound(1.0)] {
            let Err(BoundSideFault::ChargeEscalated(why)) = at(lever) else {
                unreachable!("{lever:?}: a bound's charge within the zero is undecided")
            };
            let why = why.erased();
            assert!(!why.terminal_sliver, "{why:?}");
            assert_eq!(why.margin.rejected_sign(), None, "{why:?}");
        }
    }

    /// **A tie is kept whole at first order and descended on asking**: a
    /// line in a plane rides it, and against a curved face a bound reads
    /// its bend past the face's normal section along it: a line leaves a
    /// ball outward and a hollow inward, an arc bending down leaves a
    /// plane and a ball inward and rides a ball of its own radius. A
    /// spline face's bend is not certified: unresolved.
    #[test]
    fn a_tie_descends_by_the_face_and_the_bound() {
        let b = band();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let line = BoundSupport::Chord {
            base: Point3::origin(),
            far: Point3::new(1.0, 0.0, 0.0),
        };
        let x = Vec3::new(1.0, 0.0, 0.0);
        let datum = |bend| {
            FaceDatum::of_face(
                OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
                bend,
                ChargeLever::Read(2.0),
            )
        };
        for (bend, want) in [
            (FaceBend::Plane, Descent::Rides),
            (FaceBend::ball(z, 2.0), Descent::Leaves(Side::Above)),
            (FaceBend::ball(-z, 2.0), Descent::Leaves(Side::Below)),
            (
                FaceBend::Fitted,
                Descent::Unresolved(Unresolved::Uncertified),
            ),
        ] {
            let FirstOrder::Tied(tie) = read(x, line, datum(bend), Reading::plain(b)).unwrap()
            else {
                panic!("a line in the tangent plane ties at first order");
            };
            assert_eq!(
                tie.predicate,
                BoundSideRead::ChordSide.erased(),
                "the chord's tie"
            );
            assert_eq!(tie.descend().unwrap(), want, "{bend:?}");
        }
        let (dir, arc) = quarter_arc(Vec3::new(0.0, 0.0, -1.0), 0.0);
        for (bend, want) in [
            (FaceBend::Plane, Descent::Leaves(Side::Below)),
            (FaceBend::ball(z, 2.0), Descent::Leaves(Side::Below)),
            (FaceBend::ball(z, 1.0), Descent::Rides),
            (FaceBend::ball(z, 0.5), Descent::Leaves(Side::Above)),
        ] {
            assert_eq!(
                read_side(dir, arc, datum(bend), Reading::plain(b)).unwrap(),
                BoundSide::Tied(want),
                "a unit arc bending down against {bend:?}"
            );
        }
    }

    /// **A tie's second order reads the first order's own ladder, and a
    /// poisoned reading refuses**: a unit line in a ball's tangent plane
    /// parts from it by `l²/2R` at `l = 1`, so the radius sets the
    /// parting. Within the zero band it rides the ball; in the gap
    /// between the zero band and the escalation band it is unresolved;
    /// past the escalation band it leaves. A poisoned jet (a NaN
    /// Hessian, and a cone's own apex, where it has no gradient) is no
    /// gap: it refuses.
    #[test]
    fn a_ties_parting_reads_zero_gap_and_decided_as_first_order_does() {
        let b = band();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let o = Point3::origin();
        let line = |d: Vec3<f64>| BoundSupport::Chord {
            base: o,
            far: o + d,
        };
        let descent = |dir: Vec3<f64>, face| {
            let FirstOrder::Tied(tie) = read(dir, line(dir), face, Reading::plain(b)).unwrap()
            else {
                panic!("a line in the tangent plane ties at first order");
            };
            tie.descend()
        };
        let parting_at = |margin: f64| {
            let radius = 0.5 / margin;
            let face = FaceDatum::of_face(
                OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
                FaceBend::ball(z, radius),
                ChargeLever::Read(radius),
            );
            descent(x, face)
        };
        let (zero, escalate) = (b.zero(), b.escalate());
        assert_eq!(
            parting_at(0.5 * zero).unwrap(),
            Descent::Rides,
            "within the zero band"
        );
        assert_eq!(
            parting_at(0.5 * (zero + escalate)).unwrap(),
            Descent::Unresolved(Unresolved::Gap),
            "in the gap"
        );
        assert_eq!(
            parting_at(10.0 * escalate).unwrap(),
            Descent::Leaves(Side::Above),
            "past the escalation band"
        );
        let nan = f64::NAN;
        let poisoned = FaceBend::Implicit {
            gradient: z,
            hessian: Mat3::from_cols(
                Vec3::new(nan, 0.0, 0.0),
                Vec3::new(0.0, nan, 0.0),
                Vec3::new(0.0, 0.0, nan),
            ),
            radius: 1.0,
            round: None,
        };
        let face = FaceDatum::of_face(
            OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
            poisoned,
            ChargeLever::Read(f64::MAX),
        );
        assert!(
            matches!(descent(x, face), Err(ReadFault::Parting(_))),
            "a poisoned Hessian refuses"
        );
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(o, z, x),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        let apex = FaceDatum::of_face(
            OutwardNormal::from_chart(
                Vec3::new(0.5f64.cos(), 0.0, -0.5f64.sin()),
                geom_brep::FaceSense::ALONG,
            ),
            FaceBend::at(&cone, geom_brep::FaceSense::ALONG, o),
            ChargeLever::Read(f64::MAX),
        );
        assert!(
            matches!(
                descent(Vec3::new(0.0, 1.0, 0.0), apex),
                Err(ReadFault::Parting(_))
            ),
            "a cone's apex has no jet: it refuses"
        );
    }

    /// The reading a side of a face is given on for a cone of one whole
    /// plane about the origin whose apex stands `gap` off it
    /// ([`crate::link::Cone::given_reading`]).
    fn tied_reading<T: Decide>(gap: T, band: Band) -> Reading<T> {
        let cone: crate::link::Cone<T, crate::link::Dir<T>> = crate::link::Cone::of(
            Point3::origin(),
            vec![crate::link::Sector {
                outward: Vec3::unit_z(),
                apex: Point3::new(T::zero(), gap, T::zero()),
                wedges: Vec::new(),
                closed: true,
            }],
        )
        .unwrap();
        cone.given_reading(0, band)
    }

    /// **A tie's parting read for a cone clears the cone's slack too**: a
    /// unit line in a ball's tangent plane parts from it by `1.5·zero`,
    /// read for a cone whose partner apex stands `1.8·zero` off the
    /// point. With `K = 1.4` the band decides the parting, which the
    /// slack (`1.8·zero`) does not: it reads no side. With `K = 3` the
    /// same parting is in the band's gap on the band alone, and one that
    /// clears the slack past `K·zero` leaves.
    #[test]
    fn a_ties_parting_read_for_a_cone_clears_the_cones_slack() {
        let zero = 1e-9;
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let line = BoundSupport::Chord {
            base: Point3::origin(),
            far: Point3::new(1.0, 0.0, 0.0),
        };
        let descent = |margin: f64, rd: Reading<f64>| {
            let radius = 0.5 / margin;
            let face = FaceDatum::of_face(
                OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
                FaceBend::ball(z, radius),
                ChargeLever::Read(radius),
            );
            match read_side(x, line, face, rd).unwrap() {
                BoundSide::Tied(descent) => descent,
                off => panic!("a line in the tangent plane ties at first order: {off:?}"),
            }
        };
        let k14 = Band::new(zero, 1.4 * zero).unwrap();
        assert_eq!(
            descent(1.5 * zero, Reading::plain(k14)),
            Descent::Leaves(Side::Above),
            "K 1.4, on the band alone: the parting is decided"
        );
        assert_eq!(
            descent(1.5 * zero, tied_reading(1.8 * zero, k14)),
            Descent::Unresolved(Unresolved::Slack),
            "K 1.4, over the cone's slack: no side"
        );
        let k3 = Band::new(zero, 3.0 * zero).unwrap();
        for rd in [Reading::plain(k3), tied_reading(1.8 * zero, k3)] {
            assert_eq!(
                descent(1.5 * zero, rd),
                Descent::Unresolved(Unresolved::Gap),
                "K 3: the parting in the band's gap, slack {:?}",
                rd.slack
            );
        }
        assert_eq!(
            descent(5.0 * zero, tied_reading(1.8 * zero, k3)),
            Descent::Leaves(Side::Above),
            "K 3, a parting clear of the slack past K·zero leaves"
        );
    }

    /// **A tie the slack made descends by its rise and its parting
    /// together** (the review's probe): a line edge `1.6·zero` below a
    /// ball's tangent plane at its far vertex, the ball parting it
    /// `3.3·zero` above, read on `K = 1.4` for a cone whose apex is
    /// `1.8·zero` off. The band decides the rise below and the slack
    /// (`1.8·zero`) does not: a tie. Its displacement at the arm is
    /// `1.7·zero` above, inside the slack, so it reads no side; the
    /// parting alone (`3.3·zero`) would say above.
    #[test]
    fn a_slack_ties_descent_counts_its_rise() {
        let zero = 1e-9;
        let z = Vec3::new(0.0, 0.0, 1.0);
        let k14 = Band::new(zero, 1.4 * zero).unwrap();
        let far = Point3::new(1.0, 0.0, -1.6 * zero);
        let line = BoundSupport::Chord {
            base: Point3::origin(),
            far,
        };
        let dir = (far - Point3::origin()).normalize();
        let radius = 0.5 / (3.3 * zero);
        let face = FaceDatum::of_face(
            OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
            FaceBend::ball(z, radius),
            ChargeLever::Read(radius),
        );
        let rd = tied_reading(1.8 * zero, k14);
        let FirstOrder::Tied(tie) = read(dir, line, face, rd).unwrap() else {
            panic!("a slack tie");
        };
        assert_eq!(
            tie.decided.sign,
            Sign::Negative,
            "the band decided the rise below"
        );
        assert!(
            matches!(tie.descend().unwrap(), Descent::Unresolved(_)),
            "rise + parting 1.7·zero < slack 1.8·zero: {:?}",
            tie.descend()
        );
    }

    /// **Over a slack the curvature charge clears the slack too**: a
    /// straight bound rising `12·zero` over a unit reach against a hollow
    /// whose charge (`1.5·zero`) clears `K = 1.4`, read for a cone whose
    /// apex is `10·zero` off. On the band alone the side stands; over
    /// the slack the bound's separation from the hollow (at most
    /// `3·zero`) does not clear it, so the bound is the slack's tie, and
    /// its rise and parting together (about `0`) read no side.
    #[test]
    fn a_curvature_charge_read_for_a_cone_clears_its_slack() {
        let zero = 1e-9;
        let z = Vec3::new(0.0, 0.0, 1.0);
        let k14 = Band::new(zero, 1.4 * zero).unwrap();
        let slope = 12.0 * zero;
        let dir = Vec3::new(1.0, 0.0, slope);
        let reach = BoundSupport::Extent(fixture_lever(1.0));
        let radius = 6.0 * zero / (slope * slope);
        let hollow = FaceDatum::of_face(
            OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
            FaceBend::ball(-z, radius),
            ChargeLever::Read(radius),
        );
        assert!(
            matches!(
                read(dir, reach, hollow, Reading::plain(k14)).unwrap(),
                FirstOrder::Off(Side::Above)
            ),
            "on the band alone the charge clears"
        );
        let rd = tied_reading(10.0 * zero, k14);
        let FirstOrder::Tied(tie) = read(dir, reach, hollow, rd).unwrap() else {
            panic!("over the slack the charged side is a tie");
        };
        assert_eq!(
            tie.decided.sign,
            Sign::Positive,
            "the band decided the rise"
        );
        assert!(
            matches!(tie.descend().unwrap(), Descent::Unresolved(_)),
            "the rise and the parting together read no side: {:?}",
            tie.descend()
        );
    }

    /// **A first order read over a slack is monotone in the rise** (the
    /// second review's probe): a line edge rising `m·zero` above a plane
    /// on `K = 1.4`, read for a cone whose apex is `1.8·zero` off. Every
    /// rise the band decides and the slack does not is the slack's tie,
    /// whether the moved rise reads another side (`m ≤ 2.8`) or lands in the band's gap (`2.8 < m < 3.2`); past
    /// `3.2·zero` the side clears the slack too. None refuses.
    #[test]
    fn a_first_order_over_a_slack_is_monotone_in_the_rise() {
        let zero = 1e-9;
        let z = Vec3::new(0.0, 0.0, 1.0);
        let k14 = Band::new(zero, 1.4 * zero).unwrap();
        let rd = tied_reading(1.8 * zero, k14);
        let plane = FaceDatum::of_plane(geom_brep::ReferenceNormal::of_face_outward(
            OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
        ));
        for m in [1.5, 2.0, 2.6, 2.9, 3.0, 3.1, 3.3, 3.5, 4.0] {
            let far = Point3::new(1.0, 0.0, m * zero);
            let line = BoundSupport::Chord {
                base: Point3::origin(),
                far,
            };
            let dir = (far - Point3::origin()).normalize();
            let got = read(dir, line, plane, rd);
            if m < 3.2 {
                assert!(
                    matches!(
                        got,
                        Ok(FirstOrder::Tied(Tie {
                            by: TiedBy::Slack(_),
                            decided: Decided {
                                sign: Sign::Positive,
                                ..
                            },
                            ..
                        }))
                    ),
                    "rise {m}·zero: the slack's tie, {got:?}"
                );
            } else {
                assert!(
                    matches!(got, Ok(FirstOrder::Off(Side::Above))),
                    "rise {m}·zero: above, clear of the slack, {got:?}"
                );
            }
        }
    }

    /// **An arc that leaves a plane tangent to it is read past the cone's
    /// slack**: a plane moved by the slack to either side still has the arc's
    /// far end on the side read, and where it may not, no side is read.
    #[test]
    fn an_arc_off_a_plane_reads_the_side_the_slack_leaves_it() {
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let past = band().escalate();
        for up in [z, -z] {
            let arc = geom::Curve3::circle(
                Point3::origin() + up * 0.5,
                (-up).cross(x),
                geom_core::Size::fixture(0.5),
                -up,
            );
            let end = arc.eval(0.6).z;
            let extent = geom_brep::edge_extent_inf(&arc, 0.0, 0.6);
            let bound = BoundSupport::Conic {
                extent,
                reach: geom_brep::LeverBounds::Exact(extent),
                bend: ConicBend::of(&arc, arc.deriv(0.0), arc.deriv2(0.0), 0.6),
                arc: ConicArc::on(&arc, 0.0, 0.6),
            };
            let plane = FaceDatum::of_face(
                OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
                FaceBend::Plane,
                ChargeLever::Read(f64::MAX),
            );
            for gap in [1e-17, 1e-15, 0.9 * past, 3.0 * past, 1e-3, 0.5, 2.0] {
                let read = read_side(x, bound, plane, tied_reading(gap, band())).unwrap();
                let sides = [end - gap, end + gap].map(|off| off > 0.0);
                let want = match sides {
                    [true, true] => Descent::Leaves(Side::Above),
                    [false, false] => Descent::Leaves(Side::Below),
                    _ => Descent::Unresolved(Unresolved::Slack),
                };
                assert_eq!(read, BoundSide::Tied(want), "gap {gap:e}, bent to {up:?}");
            }
        }
    }

    /// What an arc of radius a half that leaves the origin at the slope `slope`
    /// to a plane, and bends away from it, reads for a cone whose slack is `gap`:
    /// its tie, its descent, its verdicts, and how many readings it left open.
    fn arc_at_a_slope<T: Decide>(
        slope: f64,
        turn: f64,
        gap: T,
    ) -> (TiedBy, Descent, Vec<String>, usize) {
        let k = T::from_f64;
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let along = (x + z * k(slope)).normalize();
        let up = (z - x * k(slope)).normalize();
        let arc = geom::Curve3::circle(
            Point3::origin() + up * k(0.5),
            (-up).cross(along),
            geom_core::Size::fixture(k(0.5)),
            -up,
        );
        let (from, to) = (k(0.0), k(turn));
        let extent = geom_brep::edge_extent_inf(&arc, from, to);
        let tangent = arc.deriv(from);
        let bound = BoundSupport::Conic {
            extent,
            reach: geom_brep::LeverBounds::Exact(extent),
            bend: ConicBend::of(&arc, tangent, arc.deriv2(from), to),
            arc: ConicArc::on(&arc, from, to),
        };
        let plane = FaceDatum::of_face(
            OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
            FaceBend::Plane,
            ChargeLever::Read(T::from_f64(1e9)),
        );
        let rd = tied_reading(gap, band());
        let bracket = geom_core::k_stats::Bracket::open();
        let read = read(tangent.normalize(), bound, plane, rd);
        let Ok(FirstOrder::Tied(tie)) = read else {
            panic!("the slope is within the slack");
        };
        let descent = tie.descend();
        let log = bracket.finish();
        let said = |v: &geom_core::k_stats::Verdict| format!("{} {:?}", v.predicate, v.sign);
        (
            tie.by,
            descent.unwrap_or_else(|_| panic!("the lift clears the band")),
            log.verdicts.iter().map(said).collect(),
            log.escalations.len(),
        )
    }

    /// **What the slack hides of a slack's tie is not asked**: the arc's slope is
    /// hidden in the slack, so it reads no side whatever its lift. The lift less
    /// the slack passes the band at one end of the box of slacks and not at the
    /// other, and nothing is left open. Red where the slack is taken off this
    /// tie's lift too.
    #[test]
    fn a_slacks_tie_leaves_nothing_open_where_its_lift_straddles_the_slack() {
        let past = band().escalate();
        // The arc climbs 60 past its slope, and its slope climbs 20.
        let turn = 2.0 * (60.0 * past).sqrt().asin();
        let slope = 20.0 * past / (0.5 * turn);
        let (lo, hi) = (30.0 * past, 50.0 * past);
        let boxed = arc_at_a_slope(slope, turn, geom_core::Interval::from_bounds(lo, hi));
        assert!(matches!(boxed.0, TiedBy::Slack(_)), "{:?}", boxed.0);
        assert_eq!(boxed.1, Descent::Unresolved(Unresolved::Slack));
        assert_eq!(boxed.3, 0, "nothing is left open");
        for gap in [lo, 0.5 * (lo + hi), hi] {
            let member = arc_at_a_slope(slope, turn, gap);
            assert!(matches!(member.0, TiedBy::Slack(_)), "{:?}", member.0);
            assert_eq!((member.1, &member.2, member.3), (boxed.1, &boxed.2, 0));
        }
    }

    /// **A slope hidden in a cone's tie is no side, at either order**: a
    /// straight bound rising at slope `5e-5` over a reach of `1e-3` m
    /// against a hollow bending `−0.02`/m, read for a cone whose apex is
    /// `2e-7` off. On the band alone the rise (`5e-8`) decides it above the
    /// face. Over the slack (`2e-7`) it is a tie the slack made, and its
    /// rise and parting together (`4e-8`) do not clear the slack:
    /// unresolved, so the boolean reads it `On` — not `Below`, which the
    /// parting alone (`−1e-8`) would say.
    #[test]
    fn a_slope_hidden_in_a_cones_tie_reads_no_side() {
        let band = Band::new(1e-9, 5e-9).unwrap();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let dir = Vec3::new(1.0, 0.0, 5e-5);
        let reach = BoundSupport::Extent(fixture_lever(1e-3));
        let hollow = FaceDatum::of_face(
            OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
            FaceBend::ball(-z, 50.0),
            ChargeLever::Read(50.0),
        );
        assert_eq!(
            read_side(dir, reach, hollow, Reading::plain(band)).unwrap(),
            BoundSide::Off(Side::Above),
            "on the band alone: the rise decides it"
        );
        let FirstOrder::Tied(tie) = read(dir, reach, hollow, tied_reading(2e-7, band)).unwrap()
        else {
            panic!("over the slack the rise is a tie");
        };
        assert_eq!(
            (matches!(tie.by, TiedBy::Slack(_)), tie.decided.sign),
            (true, Sign::Positive),
            "the tie is the slack's: the band decided the rise"
        );
        assert_eq!(
            tie.descend().unwrap(),
            Descent::Unresolved(Unresolved::Slack),
            "over the slack: unresolved"
        );
    }

    /// The curved faces a tie is read against (a plane's descent is
    /// [`every_face_kind_reads_the_closed_form_side`]'s).
    fn surfaces() -> Vec<(&'static str, geom::Surface<f64>)> {
        let o = Point3::new(0.1, -0.2, 0.3);
        let a = Vec3::new(0.2, 0.3, 1.0).normalize();
        let u = a.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
        vec![
            (
                "cylinder",
                geom::Surface::Cylinder {
                    frame: geom::Frame::new(o, a, u),
                    radius: geom::Radius::fixture(0.7, geom_core::Tol::witness()),
                },
            ),
            (
                "cone",
                geom::Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(o, a, u),
                    geom::ConeSlope::fixture_half_angle(0.5),
                )),
            ),
            (
                "sphere",
                geom::Surface::Sphere {
                    frame: geom::Frame::new(o, a, u),
                    radius: geom::Radius::fixture(0.9, geom_core::Tol::witness()),
                },
            ),
            (
                "torus",
                geom::Surface::Torus {
                    frame: geom::Frame::new(o, a, u),
                    ring: geom::RingTorus::fixture(2.0, 0.6, geom_core::Tol::witness()),
                },
            ),
        ]
    }

    /// **The descent agrees with the side a point of the bound stands
    /// on, sampled per face kind, sense and bound kind**: a line, a
    /// circular arc bending toward a random normal of its tangent, and
    /// a bisector of a sphere tangent to the face, each tangent to the
    /// face at a point of it. A `Leaves` verdict names the side a point
    /// of the bound at a small arc length stands on; a `Rides` on a
    /// curved face is a bound the face holds. A fixed seed: a fixture,
    /// not a search (it reads more than a thousand decided verdicts).
    #[test]
    fn the_descent_matches_a_sampled_side_per_face_kind() {
        /// The point of a bound at an arc length.
        type PointAt = Box<dyn Fn(f64) -> Point3<f64>>;
        fn rng(state: &mut u64) -> f64 {
            *state ^= *state << 13;
            *state ^= *state >> 7;
            *state ^= *state << 17;
            (*state >> 11) as f64 / (1u64 << 53) as f64
        }
        /// A point on `s` near `q`: Newton along the gradient.
        fn foot(s: &geom::Surface<f64>, mut q: Point3<f64>) -> Point3<f64> {
            for _ in 0..60 {
                let f = geom_brep::implicit_residual(s, q);
                let g = geom_brep::implicit_gradient(s, q);
                q = q - g * (f / g.norm_squared());
            }
            q
        }
        let b = band();
        let mut st = 0x9e37_79b9_7f4a_7c15u64;
        let (mut checked, mut crossed, mut wrong) = (0, 0, Vec::new());
        for (name, s) in surfaces() {
            for trial in 0..400 {
                let seed = Point3::new(
                    (rng(&mut st) * 2.0 - 1.0) * 1.5,
                    (rng(&mut st) * 2.0 - 1.0) * 1.5,
                    (rng(&mut st) * 2.0 - 1.0) * 1.5,
                );
                let seed = match name {
                    "torus" => seed + Vec3::new(2.0, 0.0, 0.0),
                    _ => seed,
                };
                let p = foot(&s, seed);
                let n_out = geom_brep::implicit_outward_normal(
                    &s,
                    geom_brep::FaceSense::of_same_sense(trial % 2 == 0),
                    p,
                );
                let n = n_out.vec();
                if !n.x.is_finite() || geom_brep::implicit_residual(&s, p).abs() > 1e-13 {
                    continue;
                }
                let r = Vec3::new(rng(&mut st) - 0.5, rng(&mut st) - 0.5, rng(&mut st) - 0.5);
                let d = (r - n * r.dot(n)).normalize();
                let datum = FaceDatum::of_face(
                    n_out,
                    FaceBend::at(&s, geom_brep::FaceSense::of_same_sense(trial % 2 == 0), p),
                    ChargeLever::Read(f64::MAX),
                );
                let kind = trial % 3;
                let (reach, dir, at): (BoundSupport<f64>, Vec3<f64>, PointAt) = match kind {
                    0 => (
                        BoundSupport::Chord {
                            base: p,
                            far: p + d * 0.5,
                        },
                        d,
                        Box::new(move |l| p + d * l),
                    ),
                    1 => {
                        let w = n.cross(d);
                        let phi = rng(&mut st) * std::f64::consts::TAU;
                        let toward = (n * phi.cos() + w * phi.sin()).normalize();
                        let k = 0.2 + 3.0 * rng(&mut st);
                        let radius = 1.0 / k;
                        let center = p + toward * radius;
                        let u_ref = (p - center).normalize();
                        let carrier = geom::Curve3::circle(
                            center,
                            u_ref.cross(d).normalize(),
                            geom_core::Size::fixture(radius),
                            u_ref,
                        );
                        let span = 0.5 * k;
                        let extent = geom_brep::edge_extent_inf(&carrier, 0.0, span);
                        let tangent = carrier.deriv(0.0);
                        let bend = ConicBend::of(&carrier, tangent, carrier.deriv2(0.0), span);
                        (
                            BoundSupport::Conic {
                                extent,
                                reach: geom_brep::LeverBounds::Exact(extent),
                                bend,
                                arc: ConicArc::on(&carrier, 0.0, span),
                            },
                            tangent.normalize() * extent.length(),
                            Box::new(move |l| {
                                center + (u_ref * (k * l).cos() + d * (k * l).sin()) * radius
                            }),
                        )
                    }
                    _ => {
                        let rad = 0.3 + 3.0 * rng(&mut st);
                        let side = if rng(&mut st) < 0.5 { 1.0 } else { -1.0 };
                        let c = p + n * (side * rad);
                        let own = geom::Surface::Sphere {
                            frame: geom::Frame::new(c, n.cross(d).normalize(), d),
                            radius: geom::Radius::fixture(rad, geom_core::Tol::witness()),
                        };
                        let own_n = (p - c).normalize();
                        (
                            BoundSupport::bisector(
                                fixture_lever(0.5),
                                d,
                                own_n,
                                FaceBend::at(&own, geom_brep::FaceSense::ALONG, p),
                            ),
                            d,
                            Box::new(move |l| c + ((p + d * l) - c).normalize() * rad),
                        )
                    }
                };
                let FirstOrder::Tied(tie) = read(dir, reach, datum, Reading::plain(b)).unwrap()
                else {
                    panic!("{name}: a tangent bound ties");
                };
                let side = |q: Point3<f64>| {
                    let v = geom_brep::implicit_residual(&s, q)
                        * geom_brep::implicit_gradient(&s, p).dot(n).signum();
                    (v.abs() >= 1e-13).then_some(if v > 0.0 { Side::Above } else { Side::Below })
                };
                match (tie.descend(), side(at(2e-3))) {
                    (Ok(Descent::Leaves(got)), Some(truth)) => {
                        checked += 1;
                        if got != truth {
                            wrong.push(format!("{name} kind {kind}: {got:?}, the point {truth:?}"));
                        }
                    }
                    (Ok(Descent::Rides), Some(_)) if kind != 2 => {
                        let off = geom_brep::implicit_residual(&s, at(0.4)).abs();
                        if off > 1e-8 {
                            wrong.push(format!("{name} kind {kind}: rides, {off:e} off at 0.4"));
                        }
                    }
                    (Ok(Descent::Rides | Descent::Unresolved(_)), _) => {}
                    // The witness at the arm refuses an edge that comes
                    // back across the face within its reach.
                    (Err(ReadFault::Witness(_)), Some(truth))
                        if (1..=64).any(|i| {
                            side(at(reach.lever().length() * f64::from(i) / 64.0))
                                .is_some_and(|there| there != truth)
                        }) =>
                    {
                        crossed += 1;
                    }
                    (got, truth) => wrong.push(format!("{name} kind {kind}: {got:?}, {truth:?}")),
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
        assert!(checked > 1000, "{checked} decided verdicts checked");
        assert!(crossed > 0, "no edge came back across its face");
    }

    /// **Each face kind reads the side a bound leaves it to in closed
    /// form**: lines and arcs against a plane, a cylinder and a cone
    /// (rulings ride, a circle of the face's own rides, tighter and wider
    /// arcs part), a sphere, and a torus at its outer, inner (saddle) and
    /// top (parabolic) circles, in either sense; and a bisector of a
    /// ball's or a hollow's sector under its tangent plane.
    #[test]
    fn every_face_kind_reads_the_closed_form_side() {
        let q = core::f64::consts::FRAC_PI_4;
        let v = Vec3::new;
        let pt = Point3::new;
        let (x, y, z) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0));
        let line = |p: Point3<f64>, t: Vec3<f64>, l: f64| {
            (
                t * l,
                BoundSupport::Chord {
                    base: p,
                    far: p + t * l,
                },
            )
        };
        // An arc of `radius` leaving `p` along unit `t`, its centre
        // toward unit `c`, over `span` radians.
        let arc = |p: Point3<f64>, t: Vec3<f64>, c: Vec3<f64>, radius: f64, span: f64| {
            let u_ref = -c;
            let carrier = geom::Curve3::circle(
                p + c * radius,
                u_ref.cross(t),
                geom_core::Size::fixture(radius),
                u_ref,
            );
            let extent = geom_brep::edge_extent_inf(&carrier, 0.0, span);
            let tangent = carrier.deriv(0.0);
            let bend = ConicBend::of(&carrier, tangent, carrier.deriv2(0.0), span);
            (
                tangent.normalize() * extent.length(),
                BoundSupport::Conic {
                    extent,
                    reach: geom_brep::LeverBounds::Exact(extent),
                    bend,
                    arc: ConicArc::on(&carrier, 0.0, span),
                },
            )
        };
        let side = |s: &geom::Surface<f64>,
                    p,
                    outward: Vec3<f64>,
                    (d, r): (Vec3<f64>, BoundSupport<f64>)| {
            let sense = outward.dot(geom_brep::implicit_gradient(s, p)) > 0.0;
            let face = FaceDatum::of_face(
                OutwardNormal::from_chart(outward, geom_brep::FaceSense::ALONG),
                FaceBend::at(s, geom_brep::FaceSense::of_same_sense(sense), p),
                ChargeLever::Read(f64::MAX),
            );
            match read_side(d, r, face, Reading::plain(band())).unwrap() {
                BoundSide::Tied(descent) => descent,
                off @ BoundSide::Off(_) => panic!("a tangent bound ties: {off:?}"),
            }
        };
        let (a, b, rides) = (
            Descent::Leaves(Side::Above),
            Descent::Leaves(Side::Below),
            Descent::Rides,
        );
        let o = pt(0.0, 0.0, 0.0);
        let plane = |(d, r): (Vec3<f64>, BoundSupport<f64>)| {
            let face = FaceDatum::of_face(
                OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
                FaceBend::Plane,
                ChargeLever::Read(f64::MAX),
            );
            read_side(d, r, face, Reading::plain(band())).unwrap()
        };
        assert_eq!(plane(line(o, x, 1.0)), BoundSide::Tied(rides), "plane line");
        assert_eq!(
            plane(arc(o, x, z, 1.0, q)),
            BoundSide::Tied(a),
            "plane arc up"
        );
        assert_eq!(
            plane(arc(o, x, -z, 1.0, q)),
            BoundSide::Tied(b),
            "plane arc down"
        );
        let cyl = geom::Surface::Cylinder {
            frame: geom::Frame::new(o, z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let p = pt(1.0, 0.0, 0.0);
        for (outward, across, wide, tight) in [(x, a, a, b), (-x, b, b, a)] {
            assert_eq!(
                side(&cyl, p, outward, line(p, y, 0.5)),
                across,
                "cyl ⟂ {outward:?}"
            );
            assert_eq!(side(&cyl, p, outward, line(p, z, 0.5)), rides, "cyl ruling");
            assert_eq!(
                side(&cyl, p, outward, arc(p, y, -x, 2.0, q)),
                wide,
                "cyl wide arc"
            );
            assert_eq!(
                side(&cyl, p, outward, arc(p, y, -x, 0.5, q)),
                tight,
                "cyl tight arc"
            );
            assert_eq!(
                side(&cyl, p, outward, arc(p, y, -x, 1.0, q)),
                rides,
                "cyl circle"
            );
        }
        let sph = geom::Surface::Sphere {
            frame: geom::Frame::new(o, z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let p = pt(0.0, 0.0, 1.0);
        assert_eq!(side(&sph, p, z, line(p, x, 0.3)), a, "ball line");
        assert_eq!(side(&sph, p, -z, line(p, x, 0.3)), b, "hollow line");
        assert_eq!(side(&sph, p, z, arc(p, x, -z, 0.5, q)), b, "ball tight arc");
        assert_eq!(side(&sph, p, z, arc(p, x, -z, 3.0, q)), a, "ball wide arc");
        assert_eq!(
            side(&sph, p, z, arc(p, y, -z, 1.0, q)),
            rides,
            "great circle"
        );
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(o, z, x),
            geom::ConeSlope::fixture_half_angle(q),
        ));
        let p = pt(1.0, 0.0, 1.0);
        let n = v(1.0, 0.0, -1.0).normalize();
        assert_eq!(side(&cone, p, n, line(p, y, 0.3)), a, "cone line");
        assert_eq!(side(&cone, p, -n, line(p, y, 0.3)), b, "cone hollow");
        let ruling = v(1.0, 0.0, 1.0).normalize();
        assert_eq!(
            side(&cone, p, n, line(p, ruling, 0.3)),
            rides,
            "cone ruling"
        );
        assert_eq!(
            side(&cone, p, n, arc(p, y, -x, 0.5, q)),
            b,
            "cone tight arc"
        );
        assert_eq!(
            side(&cone, p, n, arc(p, y, -x, 1.0, q)),
            rides,
            "cone parallel"
        );
        assert_eq!(side(&cone, p, n, arc(p, y, -x, 2.0, q)), a, "cone wide arc");
        let tor = |minor| geom::Surface::Torus {
            frame: geom::Frame::new(o, z, x),
            ring: geom::RingTorus::fixture(2.0, minor, geom_core::Tol::witness()),
        };
        let p = pt(3.0, 0.0, 0.0);
        assert_eq!(side(&tor(1.0), p, x, line(p, y, 0.3)), a, "outer parallel");
        assert_eq!(side(&tor(1.0), p, x, line(p, z, 0.3)), a, "outer meridian");
        assert_eq!(
            side(&tor(1.0), p, x, arc(p, z, -x, 1.0, q)),
            rides,
            "outer meridian circle"
        );
        assert_eq!(
            side(&tor(1.0), p, x, arc(p, z, -x, 0.5, q)),
            b,
            "tighter than the meridian"
        );
        let p = pt(1.0, 0.0, 0.0);
        assert_eq!(
            side(&tor(1.0), p, -x, line(p, y, 0.3)),
            b,
            "inner parallel (saddle)"
        );
        assert_eq!(side(&tor(1.0), p, -x, line(p, z, 0.3)), a, "inner meridian");
        assert_eq!(
            side(&tor(1.0), p, -x, arc(p, z, x, 1.0, q)),
            rides,
            "inner meridian circle"
        );
        let p = pt(2.0, 0.0, 0.5);
        assert_eq!(
            side(&tor(0.5), p, z, line(p, y, 0.3)),
            rides,
            "top circle (parabolic)"
        );
        // A bisector of a ball's sector, and of a hollow's: the same
        // surface bends down, below its tangent plane.
        let p = pt(0.0, 0.0, 1.0);
        let face = FaceDatum::of_plane(geom_brep::ReferenceNormal::of_face_outward(
            OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
        ));
        for own in [z, -z] {
            let bisector = BoundSupport::bisector(
                fixture_lever(0.5),
                x,
                own,
                FaceBend::at(&sph, geom_brep::FaceSense::ALONG, p),
            );
            let FirstOrder::Tied(tie) = read(x, bisector, face, Reading::plain(band())).unwrap()
            else {
                panic!("a bisector in the tangent plane ties");
            };
            assert_eq!(tie.descend().unwrap(), b, "bisector, own normal {own:?}");
        }
    }

    /// The tie of `reach` leaving `p` along `d` against the face on
    /// `surface` (`sense`), descended on the plain band `b`.
    fn descend_on(
        surface: &geom::Surface<f64>,
        sense: geom_brep::FaceSense,
        p: Point3<f64>,
        (d, reach): (Vec3<f64>, BoundSupport<f64>),
        b: Band,
    ) -> Result<Descent, ReadFault<f64>> {
        let normal = geom_brep::implicit_outward_normal(surface, sense, p);
        let face = FaceDatum::of_face(
            normal,
            FaceBend::at(surface, sense, p),
            ChargeLever::Read(f64::MAX),
        );
        let FirstOrder::Tied(tie) = read(d, reach, face, Reading::plain(b)).unwrap() else {
            panic!("a tangent bound ties at first order");
        };
        tie.descend()
    }

    /// A bound: its departure and what stands behind it.
    type Bound = (Vec3<f64>, BoundSupport<f64>);

    /// A circle of curvature `k` leaving `p` along the unit `d`, bending
    /// toward the unit `toward` (square to `d`), over `span` radians.
    fn circle_from(
        p: Point3<f64>,
        d: Vec3<f64>,
        toward: Vec3<f64>,
        k: f64,
        span: f64,
    ) -> (Vec3<f64>, BoundSupport<f64>) {
        let (radius, u_ref) = (1.0 / k, -toward);
        let carrier = geom::Curve3::circle(
            p + toward * radius,
            u_ref.cross(d),
            geom_core::Size::fixture(radius),
            u_ref,
        );
        let extent = geom_brep::edge_extent_inf(&carrier, 0.0, span);
        let tangent = carrier.deriv(0.0);
        let bend = ConicBend::of(&carrier, tangent, carrier.deriv2(0.0), span);
        (
            tangent.normalize() * extent.length(),
            BoundSupport::Conic {
                extent,
                reach: geom_brep::LeverBounds::Exact(extent),
                bend,
                arc: ConicArc::on(&carrier, 0.0, span),
            },
        )
    }

    /// The unit cylinder about `x` through `shift` along `x`, its vertex
    /// `p = shift + z`, and a circle leaving `p` at 45° off the axis,
    /// bending into the cylinder at curvature `k`: past the normal
    /// section's `½` it dips inside at once, and at `k ≈ 0.5349` its
    /// point at arc length 1 (the arm, the cylinder's radius) is back on
    /// the carrier.
    fn arc_into_a_cylinder(shift: f64, k: f64) -> (geom::Surface<f64>, Point3<f64>, Bound) {
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let o = Point3::new(shift, 0.0, 0.0);
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(o, x, z),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let d = Vec3::new(1.0, 1.0, 0.0).normalize();
        let p = o + z;
        (cylinder, p, circle_from(p, d, -z, k, 2.0 * k))
    }

    /// The circle's height off the unit cylinder at arc length 1
    /// ([`arc_into_a_cylinder`]), in closed form.
    fn arc_offset_at_its_arm(k: f64) -> f64 {
        let s = core::f64::consts::FRAC_1_SQRT_2;
        let (y, z) = (s * k.sin() / k, 1.0 - (1.0 - k.cos()) / k);
        y.hypot(z) - 1.0
    }

    /// **A parting off the zero band stands only on its witness, the
    /// edge's own point at the arm**, decided on the tie's reading.
    ///
    /// - A line as long as a ball's radius, tangent to it: the parting at
    ///   the radius is `R/2`, past the escalation band, while the line's
    ///   far end stands `(√2 − 1)·R` off, in the gap: the verdict is the
    ///   witness's gap, not the leading term's side.
    /// - A circle dipping into a cylinder and back onto it at its arm:
    ///   the parting is decided below, the witness is within the zero
    ///   band, so the edge has returned to the face.
    /// - Bending a little less, the circle is back outside at its arm,
    ///   against its parting's side: a typed refusal.
    /// - Each of these reads alike at 0, 10, 100 and 1000 m from the
    ///   origin and at 1e4 m, at the run's band.
    #[test]
    fn a_partings_verdict_stands_on_the_edges_own_point_at_its_arm() {
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let returned = {
            let (mut lo, mut hi) = (0.5, 1.0);
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                if arc_offset_at_its_arm(mid) > 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        let across = 0.5 * (0.5 + returned);
        assert!(
            arc_offset_at_its_arm(across) > 1e-3 && (across - 0.5) * 0.5 > 1e-3,
            "the shallower circle stands outside at its arm while it parts inside"
        );
        {
            let b = band();
            let r = 2.2 * b.escalate();
            for shift in [0.0, 10.0, 100.0, 1000.0, 1e4] {
                let o = Point3::new(shift, 0.0, 0.0);
                let what = format!("ε {:e}, {shift} m", b.zero());
                let ball = geom::Surface::Sphere {
                    frame: geom::Frame::new(o - z * r, z, x),
                    radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                };
                let line = (
                    x * r,
                    BoundSupport::Chord {
                        base: o,
                        far: o + x * r,
                    },
                );
                assert_eq!(
                    descend_on(&ball, geom_brep::FaceSense::ALONG, o, line, b).unwrap(),
                    Descent::Unresolved(Unresolved::Gap),
                    "{what}: a decided parting whose witness stands in the gap"
                );
                let (cylinder, p, arc) = arc_into_a_cylinder(shift, returned);
                assert_eq!(
                    descend_on(&cylinder, geom_brep::FaceSense::ALONG, p, arc, b).unwrap(),
                    Descent::Unresolved(Unresolved::Returned),
                    "{what}: a decided parting whose witness is back on the face"
                );
                let (cylinder, p, arc) = arc_into_a_cylinder(shift, across);
                assert!(
                    matches!(
                        descend_on(&cylinder, geom_brep::FaceSense::ALONG, p, arc, b),
                        Err(ReadFault::Witness(why))
                            if why.decision() == BoundSideRead::WitnessSide),
                    "{what}: a witness against its parting refuses"
                );
                let (cylinder, p, arc) = arc_into_a_cylinder(shift, 0.9);
                assert_eq!(
                    descend_on(&cylinder, geom_brep::FaceSense::ALONG, p, arc, b).unwrap(),
                    Descent::Leaves(Side::Below),
                    "{what}: a decided parting its witness stands"
                );
            }
        }
    }

    /// **A bisector takes its parting's own verdict**: no witness reads a
    /// subdivision direction yet (its point would be its face's normal
    /// section's, `a-bisectors-tie-is-read-on-its-leading-term-with-no-witness`).
    /// The review's two poses: a unit cylinder about `x`, a bisector at
    /// `p = (0, 0, 1)` 45° off the axis, against a plane through `p`
    /// holding it, tilted by `ψ` from the cylinder's tangent plane. Its
    /// parting, `cos ψ·l²/4`, stands below the plane in both: midway in
    /// the gap at `l = 0.1`, and decided at `l = 1`.
    #[test]
    fn a_bisectors_tie_reads_its_partings_own_verdict() {
        let c = core::f64::consts::FRAC_1_SQRT_2;
        let p = Point3::new(0.0, 0.0, 1.0);
        let (z, d) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(c, c, 0.0));
        let w = z.cross(d);
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), z),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let descent = |cos_psi: f64, arm: f64| {
            let sin_psi = -(1.0 - cos_psi * cos_psi).sqrt();
            let m = (z * cos_psi + w * sin_psi).normalize();
            let face = FaceDatum::of_plane(geom_brep::ReferenceNormal::of_face_outward(
                OutwardNormal::from_chart(m, geom_brep::FaceSense::ALONG),
            ));
            let bisector = BoundSupport::bisector(
                fixture_lever(arm),
                d,
                z,
                FaceBend::at(&cylinder, geom_brep::FaceSense::ALONG, p),
            );
            let FirstOrder::Tied(tie) = read(d, bisector, face, Reading::plain(band())).unwrap()
            else {
                panic!("the bisector lies in the plane at first order");
            };
            tie.descend()
        };
        assert_eq!(
            descent(0.5 * (band().zero() + band().escalate()) / 0.0025, 0.1).unwrap(),
            Descent::Unresolved(Unresolved::Gap),
            "a parting in the gap"
        );
        assert_eq!(
            descent(0.1, 1.0).unwrap(),
            Descent::Leaves(Side::Below),
            "a decided parting"
        );
    }

    /// **A witnessed `Leaves` is the side the edge's own point at the arm
    /// stands on**, read outside `link::Round`: circles leaving spheres
    /// and cylinders tangent to them, bending near the face's own normal
    /// section, at radii from 1e-3 to 1e3 m, in both senses, at the default
    /// band and at `ε = 1e-12`. The point at arc length `arm` is the
    /// carrier's at `arm/ρ` (a circle's speed is its radius), and its
    /// offset is the closed-form distance from the carrier. A fixed seed:
    /// a fixture of 400 poses per band, not a search.
    #[test]
    fn a_witnessed_leaves_is_the_side_of_the_edges_point_at_its_arm() {
        fn rng(state: &mut u64) -> f64 {
            *state ^= *state << 13;
            *state ^= *state >> 7;
            *state ^= *state << 17;
            (*state >> 11) as f64 / (1u64 << 53) as f64
        }
        // Positive along the face's outward normal at the vertex `p`.
        let off = |s: &geom::Surface<f64>, n: Vec3<f64>, p: Point3<f64>, q: Point3<f64>| {
            let d = match *s {
                geom::Surface::Sphere { frame, radius, .. } => {
                    let center = frame.origin();
                    (q - center).norm() - radius.get()
                }
                geom::Surface::Cylinder { frame, radius, .. } => {
                    let (origin, axis) = (frame.origin(), frame.axis());
                    geom::Line {
                        origin,
                        dir: geom::stated_direction(axis),
                    }
                    .distance(q)
                        - radius.get()
                }
                _ => unreachable!("a sphere or a cylinder"),
            };
            d * n.dot(geom_brep::implicit_gradient(s, p)).signum()
        };
        for b in [band(), Band::new(1e-12, 1e-11).unwrap()] {
            let mut st = 0x1234_5678_9abc_def1u64;
            let (mut leaves, mut wrong) = (0, Vec::new());
            for trial in 0..400 {
                let rad = 10f64.powf(rng(&mut st) * 6.0 - 3.0);
                let a = Vec3::new(rng(&mut st) - 0.5, rng(&mut st) - 0.5, rng(&mut st) - 0.5)
                    .normalize();
                let u = a.cross(Vec3::new(1.0, 0.0, 0.0)).normalize();
                let o = Point3::new(0.3, -0.1, 0.2);
                let (cylinder, sense) = (trial % 2 == 0, (trial / 2) % 2 == 0);
                let s = if cylinder {
                    geom::Surface::Cylinder {
                        frame: geom::Frame::new(o, a, u),
                        radius: geom::Radius::fixture(rad, geom_core::Tol::witness()),
                    }
                } else {
                    geom::Surface::Sphere {
                        frame: geom::Frame::new(o, a, u),
                        radius: geom::Radius::fixture(rad, geom_core::Tol::witness()),
                    }
                };
                let t = Vec3::new(rng(&mut st) - 0.5, rng(&mut st) - 0.5, rng(&mut st) - 0.5);
                let (t, along) = if cylinder {
                    ((t - a * a.dot(t)).normalize(), a * (rng(&mut st) - 0.5))
                } else {
                    (t.normalize(), Vec3::zero())
                };
                let p = o + t * rad + along;
                let n_out = geom_brep::implicit_outward_normal(
                    &s,
                    geom_brep::FaceSense::of_same_sense(sense),
                    p,
                );
                let n = n_out.vec();
                let r = Vec3::new(rng(&mut st) - 0.5, rng(&mut st) - 0.5, rng(&mut st) - 0.5);
                let d = (r - n * r.dot(n)).normalize();
                let datum = FaceDatum::of_face(
                    n_out,
                    FaceBend::at(&s, geom_brep::FaceSense::of_same_sense(sense), p),
                    ChargeLever::Read(f64::MAX),
                );
                let kn = datum.bend.section(d, n).unwrap();
                let th = rng(&mut st) * core::f64::consts::TAU;
                let toward = n * th.cos() + n.cross(d) * th.sin();
                let kappa =
                    (kn.abs() / th.cos().abs().max(1e-3)) * (1.0 + (rng(&mut st) - 0.5) * 0.4);
                let radius_c = 1.0 / kappa.max(1e-3 / rad);
                let span = 0.2 + 2.5 * rng(&mut st);
                let (dir, reach) = circle_from(p, d, toward, 1.0 / radius_c, span);
                let Ok(FirstOrder::Tied(tie)) = read(dir, reach, datum, Reading::plain(b)) else {
                    continue;
                };
                let arm = datum.bend.radius().unwrap().min(reach.lever().length());
                let carrier = geom::Curve3::circle(
                    p + toward * radius_c,
                    (-toward).cross(d),
                    geom_core::Size::fixture(radius_c),
                    -toward,
                );
                let at_arm = off(&s, n, p, carrier.eval((arm / radius_c).min(span)));
                if let Ok(Descent::Leaves(side)) = tie.descend() {
                    leaves += 1;
                    if (side == Side::Above) != (at_arm > 0.0) {
                        wrong.push(format!("trial {trial} rad {rad:e}: {side:?}, {at_arm:e}"));
                    }
                }
            }
            assert!(wrong.is_empty(), "ε {:e}: {}", b.zero(), wrong.join("\n"));
            assert!(leaves > 50, "ε {:e}: {leaves} witnessed leaves", b.zero());
        }
    }
}
