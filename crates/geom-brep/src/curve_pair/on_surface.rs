//! **Two carriers on one surface** (C5's co-surface arm). A curve built on
//! a surface ([`SurfaceCurve`]) and an edge of a face on it ([`OnSurface`])
//! lie on one surface record, so their gap is zero in the model: a 3D
//! curve-pair reading ([`super::meet`]) of the pair decides only the
//! construction's rounding against the band. They meet instead where one
//! crosses the other's plane, or a surface square to the face along the
//! other, through the curve × face crossing reading
//! ([`crate::curve_face::cross()`], whose plane arm reads
//! [`geom::Conic::height_along`], the one [`super::meet`]'s transverse reading is
//! built on), at a meeting that lies on both curves' own sections of those
//! surfaces ([`Section`]). Which one crosses which is fixed per pair
//! of a curve's family and an edge's kind by the arm's direction table
//! ([`direction`]), on the transversality rule, and read by
//! [`OnSurface::meet`], which places each meeting on the edge's span. A
//! parallel whose plane does not hold the surface's normals along it has no
//! plane the rule takes, and an edge is read across a surface square to
//! the face along it instead ([`SurfaceCurve::square`]).
//!
//! On a plane record no plane of either crosses the surface along it, and
//! the pair is met by the table's in-plane arms
//! ([`InOnePlane`](super::InOnePlane)).
//!
//! A plane through a curve on the surface cuts the surface in that curve
//! and a few others: a plane's square plane through a line of it in that
//! line alone, a cylinder's plane through the axis in two rulings, a
//! cone's in four half-generators, a torus's planes in two circles. Which
//! of them a root lies on is read through the chart's channels
//! ([`geom::ChartChannels::read`]) on the caller's row, so the reading
//! decides it as a length.
//!
//! A [`SurfaceCurve`]'s **locus** is built from a surface record's surface
//! and chart coordinates and from nothing else: its centre, radius and
//! direction are that surface's own at those coordinates, so no curve off
//! it can be built as one (C5, `crates/geom-brep/README.md`: "a curve on a
//! surface is built from chart coordinates on a surface record"). Its
//! parametrisation may start at a point the
//! caller holds on it ([`SurfaceCurve::starting_at`]): a circle's `θ = 0`
//! names where along the locus places are counted from, and moves no
//! point of it. The surface is the record's as stored, or turned about
//! its own axis onto another seam ([`Charted::turned`]: the sphere
//! cut-in's meridian), the same surface on another chart.
//!
//! A curve and an edge are tied by record: a curve carries the key of the
//! surface record it was charted from ([`Charted`]), an edge the key of
//! its face's record ([`OnSurface::edge`]), and every reading of the pair,
//! [`OnSurface::meet`] and [`OnSurface::across`], refuses a pair on two
//! records ([`AcrossRefusal::OffRecord`], [`MeetRefusal::OffRecord`]). That the key and the surface
//! a caller hands [`Charted::record`] are one record's stays the
//! caller's: each reads both off one face.

use std::borrow::Cow;

use geom::{Azimuth, ChartAngle, ChartArm, ChartChannels, ChartInverse, Circle, Curve3, Frame};
use geom_core::UnitVec3;
use geom_core::k_stats::{Pick, decide, decide_positive, steer};
use geom_core::solved::{Reach, decide_reaching_signed};
use geom_core::{
    Band, Decide, Indeterminate, Margin, Point2, Point3, Real, RigidMotion, Sign, Vec3,
};

use crate::curve_face::{CrossRefusal, Meeting, OnSpan, Pose};
use crate::curve_pair::Place;
use crate::curve_pair::SpanEnd;

use crate::keys::SurfaceKey;

geom_core::decisions! {
    /// What two curves on one surface read of it.
    pub enum OnSurfaceRead {
        /// A circle has a radius to frame it by.
        CircleFrame,
        /// A parallel stands off the apex.
        ParallelRadius,
        /// Two points and the centre span a plane.
        GreatCirclePlane,
        /// A leg's nearer extreme is clear of an edge's plane.
        ///
        /// Read by [`OnSurface::stand`].
        LegClear,
        /// A meeting is clear of an edge's end.
        ///
        /// Its distance from the end, less what its reach can turn the
        /// edge's parameter ([`OnSurface::place`]).
        EndClear,
        /// Which surface an edge is read across along a parallel.
        ///
        /// Picked by [`SurfaceCurve::square`].
        SquareArm,
    }
}

/// **A parallel's own plane stands for the surface's normals along it where
/// they climb out of it by no more than one in this many**
/// ([`SurfaceCurve::square`]). It picks a method.
///
/// What the plane leaves of an edge's stand `m` off the surface, `m` over
/// this at most, is in the reach of the meetings found ([`Left`]). An edge
/// the plane misses has no meeting to hold it, so **the plane is sound
/// while `m` over this stays under the band's top**: the plane then comes
/// within the band of every edge whose foot meets the parallel, and the
/// crossing reading passes over no such edge as clear. The caller holds
/// that, and nothing here can ask it: how far a spline, or any edge of a
/// cone or a sphere, stands off its face is not read here. A body at rest
/// holds it with room: tier 3 keeps an edge within `ε` of its faces, and
/// the point doors read at a band whose top is `10 ε`, or the trim's own
/// certified error where every edge carries one under that.
///
/// The sphere the plane gives way to is up to this many of the parallel's
/// radii large, and its radius is a length the crossing reading rounds at,
/// and a lever that a spline's crossing refuses past the session box: at 64
/// a sphere of 200 m loses paths beside a spline (`topo`'s
/// `on_a_wide_sphere_every_path_reads_its_side`). A smaller one leaves the
/// plane where it holds the normals worse, so the reach grows with it, and
/// a leg gives no reading of a station nearer an edge's foot than that.
const LEVEL: geom_core::Lit = geom_core::lit!(8.0);

/// How far, relative to a radius of at least 1, [`SurfaceCurve::starting_at`]'s
/// point may lie off its circle in a debug build.
const ON_CIRCLE: f64 = 1e-6;

/// **Which of the curves its plane, or the surface square to the face
/// along it, cuts from the surface a curve is**: what a root on that plane
/// or surface is read against ([`SurfaceCurve::section_of`],
/// [`SurfaceCurve::section_side_as`]).
#[derive(Clone, Copy, Debug)]
pub enum Section<T: Real> {
    /// The plane cuts the surface in this curve alone.
    Whole,
    /// The plane holds the axis: the curve is its curve on the half-plane
    /// of chart azimuth `toward`, and on a cone on the nappe `opening`.
    HalfPlane {
        /// The half-plane's azimuth direction.
        toward: Azimuth<T>,
        /// The nappe, on a cone (`true` the opening one).
        opening: Option<bool>,
    },
    /// A plane square to a torus's or a spindle sheet's axis, or a sphere
    /// about it ([`SurfaceCurve::square`]), cuts the tube in two parallels:
    /// the one on the tube side `toward`, a unit across the line that parts
    /// them. The plane's stand along the radial component of the tube
    /// angle, the sphere's across the line from the tube's centre to its
    /// own.
    TubeSide {
        /// The tube side's unit direction.
        toward: Azimuth<T>,
    },
    /// A sphere about a cone's apex, square to it: the parallel on the
    /// nappe that opens along `toward`.
    Nappe {
        /// The nappe's unit direction from the apex along the axis.
        toward: Vec3<T>,
    },
    /// An edge's circle, or the circle nearest its ellipse, of its plane's
    /// section: the one about `centre`
    /// at `radius`, where the plane holds its mirror through the torus's
    /// centre (a meridian's, a Villarceau circle's). Read as how much
    /// nearer a point is to it than to its mirror, so an edge that stands
    /// off its torus is told from its mirror as one on it is. A parallel
    /// is its own mirror but for how far it stands off the torus, so the
    /// reading tells nothing of one: a parallel leg that crosses its plane
    /// crosses it at so shallow an angle that the root's reach is the
    /// edge's whole turn, and has no place on it ([`OnSurface::place`]).
    Circle {
        /// The circle's centre.
        centre: Point3<T>,
        /// Its mirror's.
        mirror: Point3<T>,
        /// Its radius.
        radius: T,
    },
    /// An edge's spiric oval: the one on the side `side` (a unit) of the
    /// axis's projection on its plane, through `foot`.
    Oval {
        /// A point of the axis's projection.
        foot: Point3<T>,
        /// The oval's side of it.
        side: Vec3<T>,
    },
}

impl<T: Decide> Section<T> {
    /// **Whether `y`, a point of the section's plane on the surface, lies
    /// on this section's curve**, read from the section's own data, on
    /// `row`: the whole section always; an edge's circle where `y` is
    /// nearer it than its mirror; an edge's oval on its side of the axis's
    /// projection. `Zero` where the reading cannot tell the two apart.
    ///
    /// # Errors
    ///
    /// A reading in band.
    ///
    /// # Panics
    ///
    /// On a section read through a chart ([`Self::HalfPlane`],
    /// [`Self::TubeSide`], [`Self::Nappe`]): its curve's
    /// ([`SurfaceCurve::section_of`]).
    fn of_its_own<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        reach: Option<Reach>,
        row: N,
        band: Band,
    ) -> Result<Sign, Indeterminate> {
        let decide = |value| decide_reaching_signed(row, value, reach, band);
        match *self {
            Self::Whole => Ok(Sign::Positive),
            // Read at the root alone. The leg's two roots are each other's
            // mirror as the two circles are, one each circle's, and as
            // near one as the other only where the leg stands at its
            // extreme over the plane, which it is decided clear of.
            Self::Circle {
                centre,
                mirror,
                radius,
            } => {
                let off = |c: Point3<T>| ((y - c).norm() - radius).abs();
                let nearer = off(mirror) - off(centre);
                decide_reaching_signed(row, nearer, None, band)
            }
            Self::Oval { foot, side } => decide((y - foot).dot(side)),
            Self::HalfPlane { .. } | Self::TubeSide { .. } | Self::Nappe { .. } => {
                unreachable!("a section read through a chart is its curve's")
            }
        }
    }
}

/// **A curve on a surface's family**: what the co-surface arm's direction
/// table reads of the curve built on the surface ([`direction`]). A
/// parallel whose plane does not hold the surface's normals along it
/// carries them ([`Leaning`]).
#[derive(Clone, Copy, Debug)]
pub enum Family<T: Real> {
    /// A cylinder's parallel: its plane is square to the surface.
    Parallel,
    /// A cone's parallel: its plane is transversal to the surface all along
    /// it, and leans from the normals by the half-angle.
    ConeParallel(Leaning<T>),
    /// A torus's or a spindle sheet's parallel: its plane is square to the
    /// axis, tangent to the surface along the crest parallels (its top and
    /// bottom circles, which a lemon has none of) and all but tangent along
    /// the parallels near them.
    TorusParallel(Leaning<T>),
    /// A torus's, a spindle sheet's or a sphere's meridian: its plane holds
    /// the axis and is normal to the surface everywhere but at a sheet's
    /// apexes, where the surface has no normal.
    Meridian,
    /// A cylinder's or a cone's ruling through a chart point.
    Ruling,
    /// A cone's generator from its apex.
    Generator,
    /// A plane's `u`-line: its plane is square to the surface.
    ULine,
    /// A sphere's great circle.
    GreatCircle,
    /// A sphere's small circle about a pole: its plane leans from the
    /// normals by the circle's angular height over the great circle.
    SmallCircle(Leaning<T>),
}

/// **The surface's unit normals along a parallel**, a cone's about their
/// axis: each is `axis·rise` and `run` along its own radial.
#[derive(Clone, Copy, Debug)]
pub struct Leaning<T: Real> {
    axis: Vec3<T>,
    rise: T,
    run: T,
    /// The parallel's radius.
    radius: T,
}

/// **Which curve of a co-surface pair crosses a surface through the other,
/// and which surface** ([`direction`]).
#[derive(Clone, Copy, Debug)]
pub enum Read<T: Real> {
    /// The edge across the curve's plane ([`OnSurface::across`]).
    EdgeOverLeg,
    /// The edge across the surface square to the face along the curve,
    /// whose plane leans from the face's normals
    /// ([`SurfaceCurve::square`]).
    EdgeOverSquare(Leaning<T>),
    /// The curve across the edge's own plane.
    LegOverEdge,
}

/// **The co-surface arm's direction table** (C5): one row per pair of a
/// curve family and an edge's kind, fixed here, on the transversality
/// rule: what is crossed is transversal to the surface all along the curve
/// it goes through.
///
/// - **Across the curve's own plane** where it holds the surface's normals
///   along the curve: a cylinder's parallel's, a meridian's, a ruling's, a
///   generator's, a great circle's and a plane's `u`-line's. An edge
///   crosses it where the edge's foot crosses the curve, however far off
///   the face it stands.
/// - **Across the surface square to the face along the curve** where its
///   plane does not: a cone's parallel, a sphere's small circle, and a
///   torus's or a sheet's parallel against an edge that lies in no plane.
/// - **The curve across the edge's plane**: a torus's parallel against a
///   planar edge (a circle, an ellipse, a spiric), since the parallel's own
///   plane is tangent to the torus along the crest parallels. A torus's
///   circle edge is a meridian, whose plane is normal to the torus, or a
///   parallel, whose plane is the leg's or parallel to it, or a Villarceau
///   circle, whose plane is tangent to the torus at two points: that row
///   has no transversal choice, is fixed all the same, and escalates in
///   band there. And any curve of a curved surface against a spiric edge,
///   whose plane is parallel to the torus's axis and stands inside the
///   inner equator, so is transversal to the torus all along the oval. A
///   plane's `u`-line reads a spiric over its own plane (the planar walk's
///   ray, through the spiric × plane door).
///
/// An edge stands off the surface by as much as its body was admitted
/// with, and a curve read across the edge's plane meets the surface's
/// section by that plane, not the edge: how far apart the two may be is
/// in the meeting's reach ([`OnSurface::meet`], "An edge off its
/// surface").
#[must_use]
pub const fn direction<T: Real>(curve: Family<T>, edge: geom::CurveKind) -> Read<T> {
    use geom::CurveKind::{Circle, Ellipse, Line, Nurbs, Periodic, Spiric};
    match (curve, edge) {
        (Family::TorusParallel(_), Circle | Ellipse | Spiric)
        | (
            Family::Parallel
            | Family::ConeParallel(_)
            | Family::Meridian
            | Family::Ruling
            | Family::Generator
            | Family::GreatCircle
            | Family::SmallCircle(_),
            Spiric,
        ) => Read::LegOverEdge,
        (Family::TorusParallel(leaning), Line | Nurbs | Periodic)
        | (
            Family::ConeParallel(leaning) | Family::SmallCircle(leaning),
            Line | Circle | Ellipse | Nurbs | Periodic,
        ) => Read::EdgeOverSquare(leaning),
        (Family::ULine, Line | Circle | Ellipse | Spiric | Nurbs | Periodic)
        | (
            Family::Parallel
            | Family::Meridian
            | Family::Ruling
            | Family::Generator
            | Family::GreatCircle,
            Line | Circle | Ellipse | Nurbs | Periodic,
        ) => Read::EdgeOverLeg,
    }
}

/// A curve built on a surface: a circle or a line.
#[derive(Clone, Copy, Debug)]
pub enum Shape<T: Real> {
    /// A circle of the surface.
    Circle(Circle<T>),
    /// A ruling, from the point it was built at.
    Line(geom::Line<T>),
}

/// **A curve on a surface, built from its chart**: the surface's parallel,
/// meridian or ruling through a chart point, or a sphere's great or small
/// circle through one. Its section of its own plane is part of what it is
/// ([`Section`]).
#[derive(Clone, Copy, Debug)]
pub struct SurfaceCurve<T: Real> {
    chart: Placed<T>,
    family: Family<T>,
    shape: Shape<T>,
    plane: (Point3<T>, Vec3<T>),
    section: Section<T>,
}

/// **What an edge is read across, along a curve on its face**
/// ([`SurfaceCurve::square`]): the surface, which of the curves it cuts
/// from the face the curve is, and what it leaves of the edge's stand off
/// the face. A caller that reads where the edge may be asks
/// [`Self::reach`], which holds that.
#[derive(Clone, Debug)]
pub struct Square<T: Real> {
    surface: geom::Surface<T>,
    section: Section<T>,
    /// `None` where the surface holds the face's normals along the curve.
    left: Option<Left<T>>,
}

/// **What a parallel's own plane leaves of an edge's stand** where it
/// stands for the face's normals and does not hold them.
#[derive(Clone, Copy, Debug)]
struct Left<T: Real> {
    /// How far a unit normal along the parallel climbs out of the plane.
    rise: T,
    centre: Point3<T>,
    normal: Vec3<T>,
    radius: T,
}

impl<T: Real> Square<T> {
    /// The curve's section of the surface
    /// ([`SurfaceCurve::section_side_as`]).
    pub fn section(&self) -> Section<T> {
        self.section
    }

    /// **How far from `y`, a point of the edge, the edge's foot may cross
    /// the curve**, the edge running along `run` there and crossing this
    /// surface within `within` of `y`: `within` alone where the surface
    /// holds the face's normals along the curve.
    ///
    /// Where the parallel's plane stands for them, a `y` that is `δ` from
    /// the parallel within the plane and `h` over it has its foot at most
    /// `d = δ·rise + h` from the parallel, down the face. Let the edge cross
    /// the parallel's direction at the sine `s`, and bend from it at the
    /// rate `κ`. Its foot then comes onto the parallel at the root
    /// `2d/(s + √(s² − 2κd))`, `d/s` where the edge runs straight and
    /// `2d/s` where it just touches the parallel; past that it does not
    /// cross. So `2d/s` is the bound, met at the touch, and no allowance.
    pub fn reach(&self, y: Point3<T::Value>, run: Vec3<T::Value>, within: T::Value) -> T::Value {
        let Some(left) = &self.left else {
            return within;
        };
        let normal = left.normal.map(T::without_tangent);
        let out = y - left.centre.map(T::without_tangent);
        let over = out.dot(normal);
        let across = out - normal * over;
        let offset = (across.norm() - left.radius.without_tangent()).abs();
        let foot = offset * left.rise.without_tangent() + over.abs();
        let sine = run
            .normalize()
            .cross(normal.cross(across).normalize())
            .norm();
        within + (foot + foot) / sine
    }
}

/// **A surface record's surface and its key**: what a [`SurfaceCurve`]
/// is built on. It is the record's own surface as stored
/// ([`Self::record`]), or that surface turned about its own axis
/// ([`Self::turned`]): the same surface on another chart. A surface a
/// caller builds instead is [`Self::held`], its premise the caller's.
/// The key names the record, so a curve built on it is read only against
/// edges of faces on that record ([`OnSurface::across`]).
#[derive(Clone, Debug)]
pub struct Charted<T: Real> {
    key: SurfaceKey,
    surface: geom::Surface<T>,
}

impl<T: Real> Charted<T> {
    /// The record `key`'s surface, `surface` as the record stores it.
    pub fn record(key: SurfaceKey, surface: &geom::Surface<T>) -> Self {
        Self {
            key,
            surface: surface.clone(),
        }
    }

    /// **A surface the caller builds rather than reads off the record**,
    /// under the record's key: one the caller holds to carry the curves of
    /// the record's face it reads it against, on a premise of its own that
    /// it names where it builds it (the planar loop walk's ray plane).
    pub fn held(key: SurfaceKey, surface: geom::Surface<T>) -> Self {
        Self { key, surface }
    }

    /// **The same surface turned about its own axis**, its seam at
    /// `u_ref`, a unit direction square to the axis (conventional, as a
    /// surface's own `u_ref` is): every other field is the record's. A
    /// cylinder, cone, sphere or torus is its own image under a turn about
    /// its axis, so this is the record's surface on another chart.
    ///
    /// # Panics
    ///
    /// On a plane or a spline surface, which no caller turns: a fault in
    /// the caller.
    #[must_use]
    pub fn turned(self, u_ref: Vec3<T>) -> Self {
        let surface = match self.surface {
            geom::Surface::Cylinder {
                frame: carrier_frame,
                radius,
                ..
            } => geom::Surface::Cylinder {
                frame: carrier_frame.turned_onto(u_ref),
                radius,
            },
            geom::Surface::Cone(cone) => {
                geom::Surface::Cone(cone.placed(cone.held_frame().turned_onto(u_ref)))
            }
            geom::Surface::Sphere {
                frame: carrier_frame,
                radius,
                ..
            } => geom::Surface::Sphere {
                frame: carrier_frame.turned_onto(u_ref),
                radius,
            },
            geom::Surface::Torus {
                frame: carrier_frame,
                ring,
                ..
            } => geom::Surface::Torus {
                frame: carrier_frame.turned_onto(u_ref),
                ring,
            },
            other => unreachable!("only a surface of revolution is turned: {:?}", other.kind()),
        };
        Self { surface, ..self }
    }

    /// The record's key.
    pub fn key(&self) -> SurfaceKey {
        self.key
    }

    /// The surface the curve is charted on.
    pub fn surface(&self) -> &geom::Surface<T> {
        &self.surface
    }
}

/// A curve's chart: the surface's inversion and the record it was charted
/// from.
#[derive(Clone, Copy, Debug)]
struct Placed<T: Real> {
    inverse: ChartInverse<T>,
    record: SurfaceKey,
}

impl<T: Real> Placed<T> {
    fn arm(&self) -> ChartArm<T> {
        self.inverse.arm()
    }

    fn frame(&self) -> &Frame<T> {
        self.inverse.frame()
    }
}

/// A surface kind a curve family is not built on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSuchFamily {
    /// The family asked for.
    pub family: &'static str,
    /// The surface kind it was asked of.
    pub kind: geom::SurfaceKind,
}

/// **Why a circle family has no member through a point**: the surface
/// has no such family, or the family's circle there has no frame, decided
/// or not.
#[derive(Clone, Debug)]
pub enum FamilyRefusal {
    /// The surface kind has no such family, or none built on it (a
    /// spheroid's parallels and meridians, an elliptic cylinder's rulings
    /// and sections) ([`NoSuchFamily`]).
    NoSuchFamily(NoSuchFamily),
    /// The circle through the point is decided a point: the point stands
    /// on the circle's axis (a cone's apex, a sphere's pole on its own
    /// axis), so it has no seam (`OnSurfaceRead::CircleFrame`, decided zero),
    /// or a spindle sheet's parallel radius `R + r·cos v` is decided zero,
    /// at the sheet's apex (`OnSurfaceRead::ParallelRadius`).
    PointCircle {
        /// The family asked for.
        family: &'static str,
    },
    /// Whether the point stands off the circle's axis the band left
    /// undecided (`OnSurfaceRead::CircleFrame` or
    /// `OnSurfaceRead::ParallelRadius`, in band).
    Escalated {
        /// The family asked for.
        family: &'static str,
        /// The undecided length, the seam's or the plane's normal's.
        diag: Indeterminate,
    },
    /// The circle has no plane to mint it in: its plane's normal has no
    /// direction (a great circle's tangent along its radius), or the seam
    /// is not a finite number. Decided, typed with the mint's refusal.
    NoFrame {
        /// The family asked for.
        family: &'static str,
        /// The frame mint's refusal.
        error: geom_core::OrthonormalizeError,
    },
    /// The circle's radius, as the surface states it at the point, is no
    /// size ([`geom_core::Size`]'s mint, read before the frame): past what
    /// the representation carries, not a number, or a spindle sheet's
    /// parallel radius `R + r·cos v` decided negative, the point past the
    /// sheet's apex, off the sheet.
    Size {
        /// The family asked for.
        family: &'static str,
        /// The mint's refusal.
        refusal: geom_core::SizeRefusal,
    },
}

impl From<NoSuchFamily> for FamilyRefusal {
    fn from(refused: NoSuchFamily) -> Self {
        Self::NoSuchFamily(refused)
    }
}

impl<T: Decide> SurfaceCurve<T> {
    fn chart(on: &Charted<T>, family: &'static str) -> Result<Placed<T>, NoSuchFamily> {
        let inverse = ChartInverse::of(&on.surface).map_err(|_| NoSuchFamily {
            family,
            kind: on.surface.kind(),
        })?;
        Ok(Placed {
            inverse,
            record: on.key,
        })
    }

    fn refused(family: &'static str, surface: &geom::Surface<T>) -> NoSuchFamily {
        NoSuchFamily {
            family,
            kind: surface.kind(),
        }
    }

    /// The circle of the family about `center` in the plane of `normal`,
    /// its seam toward `start`. Its frame is minted decided
    /// ([`RigidMotion::from_axis_and_reference`] at the least band, under
    /// `OnSurfaceRead::CircleFrame`), the seam read from `start − center`
    /// itself, so a seam whose squared length the format holds decides,
    /// down to about `1e-154`: shorter, its square underflows and it reads
    /// as a point. Where `start` stands on the axis through `center` (a
    /// cone's apex, a sphere's pole on its own axis), or that close to it,
    /// the circle is a point and refuses as one
    /// ([`FamilyRefusal::PointCircle`]); where the band leaves the seam or
    /// the normal open it escalates ([`FamilyRefusal::Escalated`]); and a
    /// normal with no direction, or a seam not finite, refuses as no frame
    /// ([`FamilyRefusal::NoFrame`]). Never a poisoned frame.
    ///
    /// `radius` is minted first ([`geom_core::Size::new`]), its pose
    /// already settled by the door: every door's radius is a magnitude
    /// (a held size, an absolute value, a norm, a ring torus's `R + r·cos v`
    /// positive by its ring) but a spindle sheet's parallel, whose sign the
    /// parallel door decides before it calls here. A
    /// radius that is exactly zero is the circle's point
    /// ([`FamilyRefusal::PointCircle`], a cone's apex), and one past the
    /// range, not a number, or decided negative is
    /// [`FamilyRefusal::Size`]: minted before the frame, so a circle
    /// whose radius the format cannot hold refuses at its size rather than
    /// at its seam's length.
    #[allow(clippy::too_many_arguments)] // the chart, the family, the circle and its section
    fn circle(
        name: &'static str,
        chart: Placed<T>,
        family: Family<T>,
        (center, normal): (Point3<T>, Vec3<T>),
        radius: T,
        start: Point3<T>,
        section: Section<T>,
    ) -> Result<Self, FamilyRefusal> {
        let radius = geom_core::Size::new(radius).map_err(|refusal| match refusal {
            geom_core::SizeRefusal::Zero { .. } => FamilyRefusal::PointCircle { family: name },
            refusal => FamilyRefusal::Size {
                family: name,
                refusal,
            },
        })?;
        let frame = RigidMotion::from_axis_and_reference(
            center,
            normal,
            start - center,
            OnSurfaceRead::CircleFrame,
            Band::least(),
        )
        .map_err(|refused| {
            use geom_core::{OrthoAxis, UnitVec3Error as E};
            match (refused.axis, refused.error) {
                (_, E::Escalated(diag)) => FamilyRefusal::Escalated { family: name, diag },
                // The seam's length decided zero, or under the format: the
                // start stands on the axis, a point circle.
                (OrthoAxis::V, E::Degenerate | E::UnderflowedLength) => {
                    FamilyRefusal::PointCircle { family: name }
                }
                _ => FamilyRefusal::NoFrame {
                    family: name,
                    error: refused,
                },
            }
        })?;
        Ok(Self {
            chart,
            family,
            shape: Shape::Circle(Circle::new(Frame::of_motion(&frame), radius)),
            plane: (center, normal),
            section,
        })
    }

    /// **The parallel through `uv`** on a cylinder, a cone, a torus or a
    /// spindle sheet, run `forward` (right-handed about the axis) or back,
    /// starting at the point `uv` names: at the surface's own radius
    /// there, which is zero at a sheet's apex.
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::NoSuchFamily`] on any other surface, and the
    /// circle's own refusal at a point on its axis ([`FamilyRefusal`]).
    pub fn parallel(on: &Charted<T>, uv: Point2<T>, forward: bool) -> Result<Self, FamilyRefusal> {
        let surface = &on.surface;
        let chart = Self::chart(on, "parallel")?;
        let f = *chart.frame();
        let normal = if forward { f.axis() } else { -f.axis() };
        let start = surface.eval(uv.x, uv.y);
        let (family, center, radius, section) = match chart.arm() {
            ChartArm::Cylinder { radius } => (
                Family::Parallel,
                f.origin() + f.axis() * uv.y,
                radius,
                Section::Whole,
            ),
            ChartArm::Cone(cone) => {
                let (sin, cos) = cone.slope().sin_cos();
                // Outward from the axis and back toward the apex, on
                // either nappe.
                let rho = cone.radius_along(uv.y);
                let back = rho.select_le_zero(sin, -sin);
                let radius = rho.abs();
                (
                    Family::ConeParallel(Leaning {
                        axis: f.axis(),
                        rise: back,
                        run: cos,
                        radius,
                    }),
                    f.origin() + f.axis() * (uv.y * cos),
                    radius,
                    Section::Whole,
                )
            }
            ChartArm::Torus { major, minor } | ChartArm::Spindle { major, minor } => {
                let (sin, cos) = uv.y.sin_cos();
                // The tube side `uv` lies on, as a unit: a root's `ρ − R`
                // is read along it in metres.
                let side = cos.select_le_zero(-T::one(), T::one());
                // The parallel's radius `R + r·cos v`. On a ring torus it is
                // positive by the ring's own decision (`R > r`, held by its
                // witness), so nothing is decided again. On a spindle sheet
                // it is a difference where `cos v < 0`: at the sheet's apex
                // it reads rounding of either sign, not zero. Its pose is
                // decided there before the mint, over the larger of the two
                // terms that formed it, which is `r` (a sheet holds
                // `|R| ≤ r`) and which no sum overflows
                // (`OnSurfaceRead::ParallelRadius`, at the rounding a sum
                // carries): in the band it is the apex's point circle,
                // unsettled it escalates, and only a radius decided past it
                // reaches the mint.
                let rho = major + minor * cos;
                if matches!(chart.arm(), ChartArm::Spindle { .. }) {
                    match geom_core::k_stats::decide(
                        OnSurfaceRead::ParallelRadius,
                        Margin::over_lever(rho, minor),
                        Band::rounding(),
                    ) {
                        Ok(Sign::Positive | Sign::Negative) => {}
                        Ok(Sign::Zero) => {
                            return Err(FamilyRefusal::PointCircle { family: "parallel" });
                        }
                        Err(diag) => {
                            return Err(FamilyRefusal::Escalated {
                                family: "parallel",
                                diag: diag.erased(),
                            });
                        }
                    }
                }
                (
                    Family::TorusParallel(Leaning {
                        axis: f.axis(),
                        rise: sin,
                        run: cos,
                        radius: rho,
                    }),
                    f.origin() + f.axis() * (minor * sin),
                    rho,
                    Section::TubeSide {
                        toward: Azimuth::of(T::zero(), side),
                    },
                )
            }
            _ => return Err(Self::refused("parallel", surface).into()),
        };
        Self::circle(
            "parallel",
            chart,
            family,
            (center, normal),
            radius,
            start,
            section,
        )
    }

    /// **A meridian through `uv`**: a torus's or a spindle sheet's tube
    /// circle at `uv`'s azimuth, or a sphere's great circle through its
    /// poles there, run `forward` (the second chart angle increasing) or
    /// back. A sheet's tube circle leaves the sheet at its apexes, and
    /// runs past them on the spindle's other sheet: a reader that walks
    /// it stops at the apex.
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::NoSuchFamily`] on any other surface, and the
    /// circle's own refusal at a point on its axis ([`FamilyRefusal`]).
    pub fn meridian(on: &Charted<T>, uv: Point2<T>, forward: bool) -> Result<Self, FamilyRefusal> {
        let surface = &on.surface;
        let chart = Self::chart(on, "meridian")?;
        let f = *chart.frame();
        let radial = f.radial(uv.x).get();
        let normal = radial.cross(f.axis());
        let normal = if forward { normal } else { -normal };
        let start = surface.eval(uv.x, uv.y);
        let (sin_u, cos_u) = uv.x.sin_cos();
        let section = Section::HalfPlane {
            toward: Azimuth::of(sin_u, cos_u),
            opening: None,
        };
        let (center, radius) = match chart.arm() {
            ChartArm::Torus { major, minor } | ChartArm::Spindle { major, minor } => {
                (f.origin() + radial * major, minor)
            }
            ChartArm::Sphere { radius } => (f.origin(), radius),
            _ => return Err(Self::refused("meridian", surface).into()),
        };
        Self::circle(
            "meridian",
            chart,
            Family::Meridian,
            (center, normal),
            radius,
            start,
            section,
        )
    }

    /// **The ruling through `uv`** on a cylinder or a cone, on the nappe
    /// `opening` (a cylinder has one), run `outward` (away from a cone's
    /// apex; along the axis on a cylinder) or back.
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::NoSuchFamily`] on any other surface.
    pub fn ruling(
        on: &Charted<T>,
        uv: Point2<T>,
        opening: bool,
        outward: bool,
    ) -> Result<Self, FamilyRefusal> {
        let surface = &on.surface;
        let chart = Self::chart(on, "ruling")?;
        let f = *chart.frame();
        let start = surface.eval(uv.x, uv.y);
        let (dir, opening) = match chart.arm() {
            ChartArm::Cylinder { .. } => (f.axis_unit(), None),
            ChartArm::Cone(cone) => (Self::slope(&f, cone.slope(), uv.x, opening), Some(opening)),
            _ => return Err(Self::refused("ruling", surface).into()),
        };
        let dir = if outward { dir } else { -dir };
        Ok(Self::line(
            chart,
            Family::Ruling,
            geom::Line { origin: start, dir },
            uv.x,
            opening,
        ))
    }

    /// **The direction of a cone's ruling at the azimuth `u`**, away from
    /// the apex on the nappe `opening`: the chart's own `∂v`, off the frame
    /// and the cone's slope. It is not read as a point of the ruling less the
    /// apex: near the apex that difference is short, and the point's
    /// rounding turns it out of the ruling's plane.
    ///
    /// `u` itself is noise there, read off the same short difference, and
    /// harmless: the point's rounding over its distance `ρ` from the axis,
    /// so the ruling at `u` still passes the point within `ρ` times that,
    /// a rounding. It is a ruling of the cone all the same, in its own
    /// plane, and any ruling by the point is a path from it.
    fn slope(f: &Frame<T>, slope: geom::ConeSlope<T>, u: T, opening: bool) -> UnitVec3<T> {
        let (sin, cos) = slope.sin_cos();
        let out = UnitVec3::along(f.axis() * cos + f.radial(u).get() * sin);
        if opening { out } else { -out }
    }

    /// **A cone's generator from its apex** through the point `toward`
    /// names, on the nappe `opening` that point lies on.
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::NoSuchFamily`] on any surface but a cone.
    pub fn from_apex(
        on: &Charted<T>,
        toward: Point2<T>,
        opening: bool,
    ) -> Result<Self, FamilyRefusal> {
        let surface = &on.surface;
        let chart = Self::chart(on, "generator from the apex")?;
        let ChartArm::Cone(cone) = chart.arm() else {
            return Err(Self::refused("generator from the apex", surface).into());
        };
        let apex = surface.eval(toward.x, cone.apex_v());
        let dir = Self::slope(chart.frame(), cone.slope(), toward.x, opening);
        Ok(Self::line(
            chart,
            Family::Generator,
            geom::Line { origin: apex, dir },
            toward.x,
            Some(opening),
        ))
    }

    /// **The circle with its parametrisation started at `p`**, a point the
    /// caller holds on it: `θ = 0` is `p`'s offset from the centre with its
    /// component along the axis projected out, so the frame stays square to
    /// the axis. The locus (centre, axis, radius) is the chart's, as built
    /// from chart coordinates on the record (C5); only where places along
    /// it are counted from moves. The cone and torus region doors start
    /// their circle legs at the query's closed-form foot
    /// ([`geom::Surface::foot`]), and the sphere door its great circle and
    /// its circle about the query at the foot and the corner it holds, so a
    /// crossing's place along a leg reads no chart frame in the leg's start,
    /// which `surface.eval(uv)` carries in its last ulps.
    ///
    /// # Panics
    ///
    /// On a line: a line's origin is a point of its locus, so it does not
    /// move, and asking is a caller's defect. In debug builds, where `p`
    /// lies farther from the circle's point nearest it than
    /// `1e-6·max(r, 1)`: `1e-6` of the radius `r`, and an absolute `1e-6`
    /// below a radius of 1 (point values only; an enclosure is not checked).
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::PointCircle`] where `p` stands on the circle's
    /// axis, so no azimuth is toward it ([`geom::Circle::started_toward`]).
    pub fn starting_at(self, p: Point3<T>) -> Result<Self, FamilyRefusal> {
        let Shape::Circle(c) = self.shape else {
            unreachable!("only a circle's start moves: a line's origin is its locus")
        };
        // `p` is on the circle (the caller's, asserted below), so the
        // circle started toward it starts there: its own frame turned
        // about its axis, nothing decided.
        let started = c
            .started_toward(p)
            .map_err(|_| FamilyRefusal::PointCircle {
                family: "a circle's start",
            })?;
        debug_assert!(
            {
                let off = geom::Conic::point_at(&started, T::zero()).distance(p);
                match (off.point_value(), c.radius().point_value()) {
                    (Some(off), Some(r)) => off <= ON_CIRCLE * r.max(1.0),
                    _ => true,
                }
            },
            "a circle's start is a point the caller holds on it"
        );
        Ok(Self {
            shape: Shape::Circle(started),
            ..self
        })
    }

    fn line(
        chart: Placed<T>,
        family: Family<T>,
        line: geom::Line<T>,
        u: T,
        opening: Option<bool>,
    ) -> Self {
        let f = *chart.frame();
        let (sin, cos) = u.sin_cos();
        let normal = f.axis().cross(f.radial(u).get());
        Self {
            chart,
            family,
            shape: Shape::Line(line),
            plane: (line.origin, normal.normalize()),
            section: Section::HalfPlane {
                toward: Azimuth::of(sin, cos),
                opening,
            },
        }
    }

    /// **A plane's `u`-line through `uv`**: the line from the point `uv`
    /// names along the plane's `u_ref`, normalised as [`Self::ruling`]'s
    /// direction is, so places along it are metres. Its plane is the one
    /// through it square to the surface, of unit normal `v_ref`, which cuts
    /// the plane in this line alone ([`Section::Whole`]).
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::NoSuchFamily`] on any surface but a plane.
    pub fn u_line(on: &Charted<T>, uv: Point2<T>) -> Result<Self, FamilyRefusal> {
        let surface = &on.surface;
        let chart = Self::chart(on, "u-line")?;
        if !matches!(chart.arm(), ChartArm::Plane) {
            return Err(Self::refused("u-line", surface).into());
        }
        let f = *chart.frame();
        let start = surface.eval(uv.x, uv.y);
        Ok(Self {
            chart,
            family: Family::ULine,
            shape: Shape::Line(geom::Line {
                origin: start,
                dir: UnitVec3::along(f.u_ref()),
            }),
            plane: (start, f.v_ref().normalize()),
            section: Section::Whole,
        })
    }

    /// **A sphere's great circle through `uv`** along `t` there: the
    /// great circle in the plane of `t` and the radius to `uv`'s point.
    /// `t` must not be parallel to that radius (a debug assertion), as
    /// the sphere ray's unit tangent never is.
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::NoSuchFamily`] on any surface but a sphere, and
    /// the circle's own refusal ([`FamilyRefusal`]).
    pub fn great_circle(on: &Charted<T>, uv: Point2<T>, t: Vec3<T>) -> Result<Self, FamilyRefusal> {
        let surface = &on.surface;
        let chart = Self::chart(on, "great circle")?;
        let ChartArm::Sphere { radius } = chart.arm() else {
            return Err(Self::refused("great circle", surface).into());
        };
        let center = chart.frame().origin();
        let start = surface.eval(uv.x, uv.y);
        let w = start - center;
        // The circle is the sphere's great circle in the plane of `w` and
        // `t`, whatever `t`'s tilt off the tangent plane. A `t` along the
        // radius spans no plane: the tangent's sine off the radius,
        // `|ŵ × t| / |t|`, is decided against the rounding a computed
        // cross product carries (`OnSurfaceRead::GreatCirclePlane`), so a
        // normal of rounding alone refuses as no frame rather than naming
        // a plane of noise.
        let normal = (w.normalize()).cross(t);
        let no_plane = |error| FamilyRefusal::NoFrame {
            family: "great circle",
            error: geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::U,
                error,
            },
        };
        match geom_core::k_stats::decide(
            OnSurfaceRead::GreatCirclePlane,
            Margin::of(normal.norm() / t.norm()),
            Band::rounding(),
        ) {
            Ok(Sign::Positive) => {}
            Ok(Sign::Zero | Sign::Negative) => {
                return Err(no_plane(geom_core::UnitVec3Error::Degenerate));
            }
            Err(diag) => {
                return Err(FamilyRefusal::Escalated {
                    family: "great circle",
                    diag: diag.erased(),
                });
            }
        }
        Self::circle(
            "great circle",
            chart,
            Family::GreatCircle,
            (center, normal),
            radius,
            start,
            Section::Whole,
        )
    }

    /// **A sphere's small circle about the axis through `pole`** (chart
    /// coordinates), through the point `through` names, run `forward`
    /// (right-handed about that axis) or back.
    ///
    /// # Errors
    ///
    /// [`FamilyRefusal::NoSuchFamily`] on any surface but a sphere, and
    /// the circle's own refusal at a point on its axis ([`FamilyRefusal`]).
    pub fn about(
        on: &Charted<T>,
        pole: Point2<T>,
        through: Point2<T>,
        forward: bool,
    ) -> Result<Self, FamilyRefusal> {
        let surface = &on.surface;
        let chart = Self::chart(on, "circle about a pole")?;
        if !matches!(chart.arm(), ChartArm::Sphere { .. }) {
            return Err(Self::refused("circle about a pole", surface).into());
        }
        let c = chart.frame().origin();
        let a = surface.eval(pole.x, pole.y) - c;
        let a = a.normalize();
        let q = surface.eval(through.x, through.y);
        let w = (q - c).normalize();
        let (rise, out) = (a.dot(w), q - c - a * a.dot(q - c));
        let center = c + a * a.dot(q - c);
        let radius = (q - center).norm();
        let run = out.norm() / (q - c).norm();
        let normal = if forward { a } else { -a };
        Self::circle(
            "circle about a pole",
            chart,
            Family::SmallCircle(Leaning {
                axis: a,
                rise,
                run,
                radius,
            }),
            (center, normal),
            radius,
            q,
            Section::Whole,
        )
    }

    /// The key of the record the curve's surface was charted from
    /// ([`Charted`]).
    pub fn record(&self) -> SurfaceKey {
        self.chart.record
    }

    /// The curve's family ([`direction`]).
    pub fn family(&self) -> Family<T> {
        self.family
    }

    /// The curve's shape.
    pub fn shape(&self) -> Shape<T> {
        self.shape
    }

    /// The curve as a carrier.
    pub fn carrier(&self) -> Curve3<T> {
        match self.shape {
            Shape::Circle(c) => Curve3::Circle(c),
            Shape::Line(l) => Curve3::Line(l),
        }
    }

    /// The plane the curve lies in, a point and a unit normal: a circle's
    /// own, a ruling's through the surface's axis.
    pub fn plane(&self) -> (Point3<T>, Vec3<T>) {
        self.plane
    }

    /// **The curve's plane as a surface**, charted along the curve: a
    /// circle's reference, or a line's direction, each in its plane. The
    /// plane an edge is read across ([`OnSurface::across`]).
    pub fn plane_surface(&self) -> geom::Surface<T> {
        let (origin, normal) = self.plane;
        let u_ref = match self.shape {
            Shape::Circle(c) => c.u_ref(),
            Shape::Line(l) => l.dir.get(),
        };
        // A circle's seam and a line's direction lie in the curve's own
        // plane, square to its normal by the curve's frame: the normal as
        // it is held, a frame's axis in a bare vector,
        // and the seam squared about it, nothing decided.
        let normal = UnitVec3::along(normal);
        debug_assert!(
            RigidMotion::square_to_rounding(normal, u_ref),
            "a curve's seam or direction lies in its own plane"
        );
        geom::Surface::Plane {
            frame: Frame::of_motion(&RigidMotion::squared_about_stated(origin, normal, u_ref)),
        }
    }

    /// Which curve of its plane's section of the surface it is.
    pub fn section(&self) -> Section<T> {
        self.section
    }

    /// **What an edge is read across along this curve where its own plane
    /// holds the surface's normals**: that plane, which leaves nothing.
    fn own_plane(&self) -> Square<T> {
        Square {
            surface: self.plane_surface(),
            section: self.section,
            left: None,
        }
    }

    /// **What an edge is read across along this curve, a parallel whose
    /// plane leans from the face's normals**: a surface square to the face
    /// along it.
    ///
    /// A point off the face has its foot down the face's normal there, so a
    /// surface that holds the normals along the parallel is met by an edge
    /// exactly where the edge's foot meets the parallel, however far the
    /// edge stands off. The normals along a parallel of radius `ρ` make up
    /// a cone about its axis, or its plane; they climb `rise` along the
    /// axis for `run` away from it ([`Leaning`]). Two surfaces stand for
    /// them, `m` off the face:
    ///
    /// - **the sphere** about the axis through the parallel, of radius
    ///   `P = ρ/|rise|`, touches the normals all along it and leaves them by
    ///   `m²/2P`, no length the band can read. Its centre is where the
    ///   face's own tangents along the parallel meet: a cone's apex,
    ///   whatever its half-angle. It cuts a sphere in the parallel alone, a
    ///   cone in it and its mirror on the other nappe ([`Section::Nappe`]),
    ///   and a tube in it and one other ([`Section::TubeSide`]);
    /// - **the parallel's own plane**, where the normals are all but level
    ///   (`|run| > `[`LEVEL`]`·|rise|`: by a torus's equators, a sphere's
    ///   great circles, on a slender cone) and that sphere grows without
    ///   bound. It leaves them by `m·|rise/run|`, which the reach holds
    ///   ([`Square::reach`]), on [`LEVEL`]'s premise.
    ///
    /// # Errors
    ///
    /// [`MeetRefusal::NoSquare`].
    fn square(&self, leaning: Leaning<T>) -> Result<Square<T>, MeetRefusal<T>> {
        let Leaning {
            axis,
            rise,
            run,
            radius: out,
        } = leaning;
        let (centre, normal) = self.plane;
        // At a tie `|rise|` is comparable with `|run|`, so far from zero: the
        // sphere holds.
        let most = rise.abs() * T::lit(LEVEL);
        if steer(
            OnSurfaceRead::SquareArm,
            Margin::sign_of(run.abs() - most),
            "F60",
        ) == Pick::Positive
        {
            return Ok(Square {
                left: Some(Left {
                    rise: rise.abs(),
                    centre,
                    normal,
                    radius: out,
                }),
                ..self.own_plane()
            });
        }
        let chart = self.chart.frame();
        let to = out * run / rise;
        let radius = geom::Radius::new(out / rise.abs(), Band::least())
            .map_err(|_| MeetRefusal::NoSquare)?;
        let side = rise.select_le_zero(-T::one(), T::one());
        let section = match self.chart.arm() {
            ChartArm::Torus { major, .. } | ChartArm::Spindle { major, .. } => {
                let up = chart.height(centre) + to;
                let length = (up.powi(2) + major.powi(2)).sqrt();
                Section::TubeSide {
                    toward: Azimuth::of(side * major / length, side * up / length),
                }
            }
            // The normals climb toward the apex.
            ChartArm::Cone(_) => Section::Nappe {
                toward: -axis * side,
            },
            ChartArm::EllipticCylinder { .. } | ChartArm::Spheroid { .. } => {
                unreachable!("no family of curves is built on a stretched quadric")
            }
            ChartArm::Cylinder { .. } | ChartArm::Sphere { .. } | ChartArm::Plane => Section::Whole,
        };
        Ok(Square {
            surface: geom::Surface::Sphere {
                frame: chart.with_origin(centre + axis * to),
                radius,
            },
            section,
            left: None,
        })
    }

    /// **Whether `y`, a point of this curve's plane on the surface, lies
    /// on this curve's own section of it, as every point within `reach` of
    /// `y` does** (metres; `None` for `y` alone), on `row`: `Positive` on
    /// it, `Negative` on another curve of the plane, `Zero` where the
    /// reading cannot tell them apart (the axis, a torus's top or bottom
    /// circle). The point is read through the chart's channels: its
    /// azimuth or tube direction along the curve's, and on a cone its nappe
    /// on its height first. A cone's apex lies on every generator: a point
    /// there is the curve's (`Positive`). Each margin it reads (a distance
    /// from a centre, a component along a unit, a height) moves by at most
    /// the reach between two points, so each is decided with the reach as
    /// its allowance ([`decide_reaching_signed`]). A point of another
    /// surface that an edge was read across is
    /// [`Self::section_side_as`]'s.
    ///
    /// # Errors
    ///
    /// A reading in band, or one whose reach holds two answers.
    pub fn section_of<N: geom_core::decision::Names>(
        &self,
        y: Point3<T>,
        reach: Option<Reach>,
        row: N,
        band: Band,
    ) -> Result<Sign, Indeterminate> {
        self.section_side_as(self.section, y, reach, row, band)
    }

    /// [`Self::section_of`] for the curve's own `section` of the surface an
    /// edge was read across: its plane, or the one square to the face along
    /// it. A reading hands it on with what it leaves to the caller
    /// ([`Met::InPlane`], [`MeetRefusal::Windows`]).
    ///
    /// # Errors
    ///
    /// As [`Self::section_of`]'s.
    pub fn section_side_as<N: geom_core::decision::Names>(
        &self,
        section: Section<T>,
        y: Point3<T>,
        reach: Option<Reach>,
        row: N,
        band: Band,
    ) -> Result<Sign, Indeterminate> {
        let decide = |value| decide_reaching_signed(row, value, reach, band);
        let (x, yy, h) = self.chart.frame().local(y);
        let (toward, opening) = match section {
            Section::HalfPlane { toward, opening } => (toward, opening),
            Section::TubeSide { toward } => (toward, None),
            Section::Nappe { toward } => {
                let ChartArm::Cone(cone) = self.chart.arm() else {
                    unreachable!("a nappe is a cone's")
                };
                return decide((y - cone.apex()).dot(toward));
            }
            Section::Whole | Section::Circle { .. } | Section::Oval { .. } => {
                return section.of_its_own(y, reach, row, band);
            }
        };
        let channels = match self.chart.arm() {
            ChartArm::Cylinder { .. } => ChartChannels::Cylinder,
            ChartArm::Sphere { .. } => ChartChannels::Sphere,
            ChartArm::Torus { major, .. } => ChartChannels::Torus { major },
            ChartArm::Spindle { major, .. } => ChartChannels::Spindle { major },
            ChartArm::Cone(cone) => {
                let mirror = match decide(cone.above_apex(h))? {
                    Sign::Zero => return Ok(Sign::Positive),
                    Sign::Positive => false,
                    Sign::Negative => true,
                };
                if opening.is_some_and(|opening| opening == mirror) {
                    return Ok(Sign::Negative);
                }
                let (sin, cos) = cone.slope().sin_cos();
                ChartChannels::Cone {
                    radius: cone.radius(),
                    sin,
                    cos,
                    mirror,
                }
            }
            ChartArm::Plane => unreachable!("no surface curve is built on a plane"),
            ChartArm::EllipticCylinder { .. } | ChartArm::Spheroid { .. } => {
                unreachable!("no family of curves is built on a stretched quadric")
            }
        };
        let tube = matches!(section, Section::TubeSide { .. });
        let mut read = None;
        channels.read((x, yy, h), |angle, direction| {
            let wanted = match angle {
                ChartAngle::Tube | ChartAngle::SheetTube => tube,
                ChartAngle::Azimuth => !tube,
                ChartAngle::Latitude => false,
            };
            if wanted {
                read = Some(direction);
            }
            T::zero()
        });
        let Some(direction) = read else {
            unreachable!("the channels read the angle the section names")
        };
        decide(direction.along(toward))
    }
}

/// **An edge on a surface**: a span of a face's boundary edge, on the
/// surface of that face. It is read only against a [`SurfaceCurve`] on
/// the same surface ([`OnSurface::across`]), never as a bare
/// [`super::Span`].
#[derive(Clone, Copy, Debug)]
pub struct OnSurface<'a, T: Real> {
    on: SurfaceKey,
    carrier: &'a Curve3<T>,
    span: (T, T),
}

/// **Why an edge gives no reading against a curve**
/// ([`OnSurface::across`]).
#[derive(Clone, Debug)]
pub enum AcrossRefusal<T: Real> {
    /// The crossing reading left windows: the meetings it decided outside
    /// them, and the stretches it could not read
    /// ([`crate::curve_face::CrossRefusal`]).
    Windows(CrossRefusal<T>),
    /// The edge's face is on another record than the one the curve was
    /// charted from: the pair is not known to be co-surface, so the arm
    /// does not read it.
    OffRecord {
        /// The edge's face's record.
        edge: SurfaceKey,
        /// The curve's record.
        curve: SurfaceKey,
    },
    /// The edge lies in no one plane (a line), so no curve is read across
    /// its plane.
    NoPlane,
    /// The direction table does not read the edge across the curve's plane
    /// ([`direction`]): [`OnSurface::meet`] reads the pair.
    AgainstTheTable,
}

/// **Where a meeting sits on the edge's span** ([`CoMeeting::on_edge`]):
/// strictly inside it, at the edge's parameter, or at one of its ends.
/// On a spline edge the parameter is the crossing reading's candidate
/// ([`crate::curve_face::Proposal`]): a region reads it to decide, and it
/// is no value a body stores.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OnEdge<T> {
    /// Strictly inside the span.
    Inside {
        /// The edge's parameter, within half a turn of the span's middle.
        t: T,
    },
    /// Within the band of an end's point.
    End(SpanEnd),
}

/// **A meeting's point and its reach**: every point the meeting could
/// stand at is within `reach` of `point` ([`MeetingReach`]; geom-core README,
/// DL5.2). A searched crossing's reach is the edge's length over the
/// bracket its door proved holds it ([`crate::curve_face::Along`]); a
/// leg's crossing of an edge's plane reaches as far along the leg as the
/// edge's own crossing of it may stand ([`OnSurface::meet`]); an edge's
/// closed-form root and its own end have none (`None`, the point
/// alone). The point leaves only beside its reach ([`Self::into_parts`]),
/// so a reader that decides where the meeting stands decides for every
/// point it could be.
#[derive(Clone, Copy, Debug)]
pub struct Reached<V: Real> {
    point: Point3<V>,
    reach: Option<MeetingReach<V>>,
}

/// **How far from its point a meeting could stand** ([`Reached`]), by what
/// it is measured along: a length at the scalar while a construction still
/// works on it (another run added, its image on a leg), and a
/// [`Reach`] where a reading takes it ([`Reach::of`]).
#[derive(Clone, Copy, Debug)]
pub enum MeetingReach<V: Real> {
    /// Metres along the curve met, the point on it, either way: a curve
    /// read across an edge's plane.
    Arc(V),
    /// Metres in space.
    Space(V),
}

impl<V: Real> MeetingReach<V> {
    /// The reach as a distance in space, which an arc is no shorter than.
    pub fn in_space(self) -> V {
        match self {
            Self::Arc(reach) | Self::Space(reach) => reach,
        }
    }

    fn map<U: Real>(self, f: impl FnOnce(V) -> U) -> MeetingReach<U> {
        match self {
            Self::Arc(reach) => MeetingReach::Arc(f(reach)),
            Self::Space(reach) => MeetingReach::Space(f(reach)),
        }
    }
}

impl<V: Real> Reached<V> {
    /// The point, and the reach about it.
    pub fn into_parts(self) -> (Point3<V>, Option<MeetingReach<V>>) {
        (self.point, self.reach)
    }
}

/// **A meeting of an edge and a curve on one surface**
/// ([`OnSurface::meet`]): on both curves' own sections of the planes or
/// surfaces they are read across, placed on the edge's span.
///
/// Its point and its parameter are on the value channel ([`Real::Value`]):
/// a reader of it decides, and stores nothing, and a spline edge's
/// meeting is a proposal, with no `T` (DUAL-DESIGN DL5.3).
#[derive(Clone, Copy, Debug)]
pub struct CoMeeting<T: Real> {
    /// The meeting's point and its reach.
    pub at: Reached<T::Value>,
    /// Its place on the edge's span: inside at the edge's parameter, or
    /// at an end.
    pub on_edge: OnEdge<T::Value>,
    /// Whether it is known to be on the curve's own section.
    pub side: MeetSide,
}

/// **What a kept meeting's section reading said** ([`CoMeeting::side`]).
/// A meeting not known to be the curve's may be none of it: the caller
/// reads it where the meeting's own place and reach decide it (past the
/// curve's end, no section matters), and otherwise sets it aside.
#[derive(Clone, Copy, Debug)]
pub enum MeetSide {
    /// On the curve's own section, at every point the meeting could be.
    Own,
    /// The section reading could not tell the curve from another of its
    /// section's at any point the meeting could be (a point both share: the
    /// axis, where a chart's angle has no direction).
    Shared,
    /// The reading decided nothing: in band, or one way at one bound of
    /// the meeting's reach and another way at the other. It carries the
    /// escalation, which the caller owes where it does not drop the
    /// meeting.
    Unread(Indeterminate),
}

/// **A touch of an edge and a curve on one surface, not decided off
/// either** ([`Met::Touch`]).
#[derive(Clone, Copy, Debug)]
pub struct CoTouch<V: Real> {
    /// The touch's point, and how far along the read curve from it the
    /// curve is within the band's escalation of what it is read across.
    pub at: Reached<V>,
    /// Whether it is known to be on both curves' own sections.
    pub side: MeetSide,
}

/// **Where an edge on a surface meets a curve on it, read by the direction
/// table** ([`OnSurface::meet`]).
#[derive(Debug)]
pub enum Met<T: Real> {
    /// The edge lies in the curve's plane, or in the surface square to the
    /// face it is read across: the caller reads whether the edge is on
    /// the curve's own of this section ([`SurfaceCurve::section_side_as`]).
    InPlane(Section<T>),
    /// The read curve touches the plane or surface it is read across: a
    /// double root, no crossing. A touch decided off the other curve's own
    /// section of it is no meeting of the two, and is none of
    /// [`Self::Meets`]. It is the read curve's one root there: each lane
    /// that answers a touch has one double root in all, so no second
    /// meeting is lost with it.
    Touch(CoTouch<T::Value>),
    /// The meetings, in the read curve's order.
    Meets(Vec<CoMeeting<T>>),
}

/// **Why [`OnSurface::meet`] gave no reading.**
#[derive(Clone, Debug)]
pub enum MeetRefusal<T: Real> {
    /// The crossing reading left windows, in the parameter of the curve
    /// that was read: the meetings decided outside every window, on both
    /// sections and placed on the edge.
    Windows {
        /// What the edge was read across; `None` where the curve was read
        /// across the edge's plane.
        across: Option<Box<Square<T>>>,
        /// The meetings decided outside every window; none where the curve
        /// was read across the edge's plane, whose window leaves open how
        /// far from the edge a root beside it stands.
        found: Vec<CoMeeting<T>>,
        /// The stretches not read.
        windows: Vec<crate::curve_face::Undecided<T, crate::curve_face::CrossWhy>>,
        /// Whether an end of what was read, outside every window, was left
        /// open ([`crate::curve_face::CrossRefusal::open_end`]).
        open_end: bool,
    },
    /// A meeting's place on the edge's span read in band.
    Place(Indeterminate),
    /// The curve's nearer extreme over the edge's plane is not clear of
    /// how far the edge stands off the surface: the curve may meet the
    /// edge where it misses the plane, or miss it where it meets the
    /// plane.
    Grazes(Indeterminate),
    /// A parallel holds no surface square to the face along it: its radius
    /// or the face's normal there is enclosed too loosely, or it is too
    /// near a point.
    NoSquare,
    /// The edge is read by its plane on a surface that is no torus or
    /// spindle sheet, where how far it stands off the surface is not
    /// read.
    NoTorus,
    /// A leg's crossing of an edge's plane came back searched, not
    /// solved (a line's or a circle's crossing of a plane is closed form),
    /// or a meeting held an end of a span with none: a kernel fault.
    Unsolved,
    /// The pair is on two records ([`AcrossRefusal::OffRecord`]).
    OffRecord {
        /// The edge's face's record.
        edge: SurfaceKey,
        /// The curve's record.
        curve: SurfaceKey,
    },
}

/// **Where an edge on a surface crosses a curve on it**
/// ([`OnSurface::across`]), read across the curve's plane; within
/// [`OnSurface::meet`], also across the surface square to the face along
/// the curve, or the curve across the edge's plane.
#[derive(Debug)]
pub enum CoSurface<T: Real> {
    /// The edge lies in the curve's plane: on the curve's own section or
    /// another curve of the plane, which the caller reads
    /// ([`SurfaceCurve::section_of`]) where it needs to.
    InPlane,
    /// The edge touches the curve's plane: a double root, no crossing.
    Touch(crate::curve_face::Touch<T>),
    /// The edge's meetings with the curve's plane, ascending along the
    /// edge: one is a meeting of the pair where it lies on the curve's own
    /// section of the plane ([`SurfaceCurve::section_of`]), which the
    /// caller reads, after what it reads first (a pole, an end).
    Roots(Vec<Meeting<T>>),
}

/// **An end a run joins roots to** ([`OnSpan::Joined`]), as
/// [`reach_of`] reads it: the end's parameter on the read carrier, and
/// whether the run joins several roots.
#[derive(Clone, Copy)]
struct JoinedEnd<T> {
    at: T,
    several: bool,
}

/// **The one site a meeting's reach is made** ([`Reached`]), on the read
/// carrier over its span `(t0, t1)`. A meeting its place stands for is
/// that place's ([`crate::curve_face::Place::reach`]): a searched
/// crossing's bracket length, the arc of an end the ring composite reads
/// as the meeting, none for a root in closed form. An end a run joins roots to ([`JoinedEnd`]) may stand
/// anywhere on the run: its reach is an upper bound on the carrier's
/// length over the run ([`geom::carrier_speed::length_hi`], read off the
/// carrier's own speed, so a body placed by an enclosure does not widen
/// it by its placement), from the end to the place's bracket.
fn reach_of<T: Decide>(
    place: &crate::curve_face::Place<T>,
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    joined: Option<JoinedEnd<T>>,
) -> Option<T> {
    use crate::curve_face::Place;
    let Some(JoinedEnd { at, several }) = joined else {
        return place.reach();
    };
    let (lo, hi) = if several {
        // The run's hull, which holds every root it joins, is carried on
        // the value channel alone (`OnSpan::Joined`'s `run`), and this
        // reach is read at `T`, where the section is decided: no value
        // enters `T`. The span holds the run, so it bounds it. No row
        // joins several roots at an end
        // (work/scalar/the-walks-unclosed-and-stretch-end-arms-have-no-row.md).
        (t0, t1)
    } else {
        let (lo, hi) = match place {
            Place::Solved { t, .. } => (*t, *t),
            Place::Proposed(found) => {
                let (lo, hi) = found.along().over();
                (lo.min(found.iterate()), hi.max(found.iterate()))
            }
        };
        (lo.min(at), hi.max(at))
    };
    Some(geom::carrier_speed::length_hi(carrier, lo, hi))
}

/// **What an edge off its surface leaves open of a curve read across its
/// plane** ([`OnSurface::meet`], "An edge off its surface").
#[derive(Clone, Copy, Debug)]
struct Stand<T: Real> {
    /// How far the edge stands off the surface, at most
    /// ([`OnSurface::off_surface`]).
    off: T,
    /// How far along the curve from a root on the plane the edge's foot
    /// may cross it, at most ([`MeetingReach::Arc`]).
    reach: T,
}

impl<'a, T: Decide> OnSurface<'a, T> {
    /// The span `(t0, t1)` of `carrier`, an edge of a face whose surface
    /// record is `on`. Tier 3 places each edge on its faces' carriers at
    /// rest, so the edge lies on that record's surface, and it is read
    /// only against a curve charted from the same record
    /// ([`Self::across`]).
    pub fn edge(on: SurfaceKey, carrier: &'a Curve3<T>, span: (T, T)) -> Self {
        Self { on, carrier, span }
    }

    /// The edge's carrier.
    pub fn carrier(&self) -> &'a Curve3<T> {
        self.carrier
    }

    /// The edge's span.
    pub fn span(&self) -> (T, T) {
        self.span
    }

    /// **The edge across `curve`'s plane** (module docs), where the
    /// direction table reads the pair that way ([`direction`]): the
    /// crossing reading of the edge's span against the plane
    /// ([`crate::curve_face::cross()`]), its pose deciding an edge in the
    /// plane, touching it, or apart from it; its meetings in the edge's
    /// own parameter.
    ///
    /// # Errors
    ///
    /// [`AcrossRefusal::OffRecord`] where the edge's record is not the
    /// curve's; [`AcrossRefusal::AgainstTheTable`] where the table reads
    /// no edge across the curve's plane; [`AcrossRefusal::Windows`] where
    /// the crossing reading left a stretch of the edge unread.
    pub fn across(
        &self,
        curve: &SurfaceCurve<T>,
        band: Band,
    ) -> Result<CoSurface<T>, AcrossRefusal<T>>
    where
        T: crate::ScalarLanes,
    {
        self.same_record(curve)?;
        match direction(curve.family(), self.carrier.kind()) {
            Read::EdgeOverLeg => self.over(&curve.plane_surface(), band),
            Read::EdgeOverSquare(_) | Read::LegOverEdge => Err(AcrossRefusal::AgainstTheTable),
        }
    }

    /// The edge's span across `surface`, by the crossing reading.
    fn over(&self, surface: &geom::Surface<T>, band: Band) -> Result<CoSurface<T>, AcrossRefusal<T>>
    where
        T: crate::ScalarLanes,
    {
        co_surface(&super::Span::new(self.carrier, self.span), surface, band)
    }

    /// **The plane the edge's carrier lies in**, as a frame whose axis is
    /// its unit normal: a circle's own frame, at its stored centre; an
    /// ellipse's stored axis (its direction door) and its
    /// seam squared to it, standing at the edge's point at the middle of
    /// its span, which lies on the curve it states; a spiric's cutting
    /// plane with the spiric's `u_ref` as its axis. A line
    /// lies in no one plane (`None`).
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: a circle's datum (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
    )]
    pub fn plane(&self) -> Option<Frame<T>> {
        match *self.carrier {
            Curve3::Circle(_) => self.carrier.frame(),
            Curve3::Ellipse(e) => {
                let (t0, t1) = self.span;
                let at = geom::Conic::point_at(&e, geom::mid_param(t0, t1));
                Some(Frame::of_motion(
                    &geom_core::RigidMotion::squared_about_stated(
                        at,
                        geom::Conic::axis_unit(&e),
                        e.plane_basis().0,
                    ),
                ))
            }
            Curve3::Spiric { frame, offset, .. } => {
                let (center, u_ref) = (frame.origin(), frame.u_ref());
                Some(Frame::of_motion(
                    &geom_core::RigidMotion::squared_about_stated(
                        center + u_ref * offset,
                        frame.u_ref_unit(),
                        frame.axis(),
                    ),
                ))
            }
            _ => None,
        }
    }

    /// **`carrier`, a curve's on the edge's surface, over `span` across
    /// the edge's plane** ([`Self::plane`]):
    /// the pair read the other way, by the crossing reading of the curve's
    /// span against that plane, in the curve's own parameter. A whole
    /// turn (`endless`) has no ends. [`Self::meet`] places each meeting on
    /// the edge: the plane cuts the surface in the edge's curve and
    /// others.
    ///
    /// # Errors
    ///
    /// [`AcrossRefusal::NoPlane`] for an edge in no one plane;
    /// [`AcrossRefusal::Windows`] where the reading left a stretch of the
    /// curve unread.
    pub(super) fn under(
        &self,
        carrier: &Curve3<T>,
        span: (T, T),
        endless: bool,
        band: Band,
    ) -> Result<CoSurface<T>, AcrossRefusal<T>>
    where
        T: crate::ScalarLanes,
    {
        let frame = self.plane().ok_or(AcrossRefusal::NoPlane)?;
        let plane = geom::Surface::Plane { frame };
        let span = super::Span::new(carrier, span);
        let span = if endless { span.endless() } else { span };
        co_surface(&span, &plane, band)
    }

    /// **How far the edge's carrier stands off the torus or spindle
    /// `curve` is charted on**, in metres and at most, wherever on it:
    /// the two carriers' data compared in closed form, so an edge at
    /// rounding reads rounding. `None` on any other surface or for an
    /// edge in no one plane.
    ///
    /// - **A spiric** lies on the torus it states. A point of that torus
    ///   is `r′` from a point of its core circle, which the axes' turn,
    ///   the centres' step and the major radii's difference carry to a
    ///   point of the surface's core circle.
    /// - **A circle** is compared with the parallel, the meridian and (on
    ///   a ring torus) the two Villarceau circles nearest its centre,
    ///   the least of the four: its centre's distance from the other's,
    ///   the radii's difference, and the turn between their axes at its
    ///   radius.
    /// - **An ellipse** is read as the circle nearest it, and stands
    ///   farther by its distance from that ([`Self::round`]).
    ///
    /// On a sheet it is the distance from the whole spindle, whose tube
    /// circles run on past the sheet's apexes: an edge's own span lies on
    /// the sheet.
    pub(super) fn off_surface(&self, curve: &SurfaceCurve<T>) -> Option<T> {
        let (major, minor, ring) = match curve.chart.arm() {
            ChartArm::Torus { major, minor } => (major, minor, true),
            ChartArm::Spindle { major, minor } => (major, minor, false),
            _ => return None,
        };
        let (origin, axis) = (curve.chart.frame().origin(), curve.chart.frame().axis());
        // How far a unit turns to lie along `to`, either way round.
        let turn = |from: Vec3<T>, to: Vec3<T>| (from - to).norm().min((from + to).norm());
        let circle = |centre: Point3<T>, normal: Vec3<T>, radius: T| {
            let w = centre - origin;
            let height = w.dot(axis);
            let across = w - axis * height;
            let out = across.norm();
            // By the axis the centre has no direction from it, and is
            // compared with the parallel's alone, whose centre is there:
            // the other two's stand `R` and `r` off.
            let least = minor.min(major.abs()) * T::from_f64(0.25);
            let side = axis.cross(across / out.max(least));
            let parallel = ((radius - major).powi(2) + height.powi(2)).sqrt() - minor;
            let parallel = parallel.abs() + out + radius * turn(normal, axis);
            let meridian = height.abs()
                + (out - major.abs()).abs()
                + (radius - minor).abs()
                + radius * turn(normal, side);
            let nearer = |other: T| (least - out).select_le_zero(parallel.min(other), parallel);
            if !ring {
                return nearer(meridian);
            }
            let sin = minor / major;
            let cos = (T::one() - sin.powi(2)).sqrt();
            let (up, tip) = (axis * cos, side * sin);
            let villarceau = height.abs()
                + (out - minor).abs()
                + (radius - major).abs()
                + radius * turn(normal, up + tip).min(turn(normal, up - tip));
            nearer(meridian.min(villarceau))
        };
        if let Curve3::Spiric { frame, ring, .. } = *self.carrier {
            return Some(
                (ring.minor_radius() - minor).abs()
                    + (ring.major_radius() - major).abs()
                    + (frame.origin() - origin).norm()
                    + ring.major_radius() * turn(frame.axis(), axis),
            );
        }
        let (centre, normal, radius, off) = self.round()?;
        Some(circle(centre, normal, radius) + off)
    }

    /// **The circle the edge's carrier is, or is nearest**: its centre, its
    /// axis, its radius, and how far the carrier stands from it at most. A
    /// circle is its own; an ellipse's is at its mean semi-axis. `None` for
    /// any other kind.
    fn round(&self) -> Option<(Point3<T>, Vec3<T>, T, T)> {
        let conic = self.carrier.conic()?;
        let half = T::from_f64(0.5);
        let (u, v) = conic.semi_axes();
        Some((
            conic.point_at(T::zero()).mid(conic.point_at(T::pi())),
            conic.axis_unit().get(),
            (u + v) * half,
            (u - v).abs() * half,
        ))
    }

    /// **What the edge's stand off its surface leaves open of `curve`, a
    /// circle leg, read across the edge's plane** ([`Stand`]): its nearer
    /// extreme over the plane decided past the stand `m`, on either side.
    ///
    /// The leg's height over the plane is `c + A cos φ`. About a root at
    /// depth `d` under the nearer extreme the height changes at
    /// `√(k(2A − k))` a radian, `k` the depth, which over the stretch
    /// where the height is within `m` is least at `k = d − m`. So the
    /// stretch runs at most `m/√((d − m)(2A − d + m))` round from the
    /// root. `None` where the leg misses the plane by more than `m`, and so
    /// the edge.
    ///
    /// By the plane of a torus's figure-eight the edge's oval and its
    /// mirror stand within `m` of touching, and the surface's section may
    /// join them. A leg through the join has its extreme there inside `m`.
    ///
    /// # Errors
    ///
    /// [`MeetRefusal::Grazes`]; [`MeetRefusal::NoTorus`] for a pair
    /// [`Self::off_surface`] does not read.
    fn stand(
        &self,
        curve: &SurfaceCurve<T>,
        band: Band,
    ) -> Result<Option<Stand<T>>, MeetRefusal<T>> {
        let (Some(off), Some(plane), Shape::Circle(leg)) =
            (self.off_surface(curve), self.plane(), curve.shape)
        else {
            return Err(MeetRefusal::NoTorus);
        };
        let height = geom::Conic::height_along(&leg, plane.origin(), plane.axis());
        let (lo, hi) = height.extremes();
        // The nearer extreme's depth, negative where the leg misses the
        // plane.
        let depth = hi.min(T::zero() - lo);
        let misses = Sign::Negative
            == decide(OnSurfaceRead::LegClear, Margin::of(depth), band)
                .map_err(|e| MeetRefusal::Grazes(e.erased()))?;
        let past = if misses { T::zero() - depth } else { depth } - off;
        decide_positive(OnSurfaceRead::LegClear, Margin::of(past), band)
            .map_err(|e| MeetRefusal::Grazes(e.erased()))?;
        if misses {
            return Ok(None);
        }
        let rate = (past * (hi - lo - past)).sqrt();
        Ok(Some(Stand {
            off,
            reach: leg.radius() * off / rate,
        }))
    }

    /// **The edge's own section of its plane** ([`Section`]), on the torus
    /// or spindle sheet `curve` is charted on: a circle's own of the
    /// plane's curves, an ellipse's as the circle's nearest it, a spiric's
    /// oval on its side of the axis's projection; the whole section for any
    /// other edge.
    fn own_section(&self, curve: &SurfaceCurve<T>) -> Section<T> {
        if let Curve3::Spiric { frame, offset, .. } = *self.carrier {
            let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
            return Section::Oval {
                foot: center + u_ref * offset,
                side: axis.cross(u_ref),
            };
        }
        let Some((centre, normal, radius, _)) = self.round() else {
            return Section::Whole;
        };
        let to = curve.chart.frame().origin() - centre;
        let across = to - normal * to.dot(normal);
        Section::Circle {
            centre,
            mirror: centre + across + across,
            radius,
        }
    }

    /// **Whether a touch of `curve` with the edge's plane is the edge's**:
    /// `at` its point, and how far along the curve from it the curve is
    /// within the band's escalation of the plane. `Negative` where the edge
    /// is decided off it, `Zero` where nothing is told.
    ///
    /// An edge that stands `m` off its surface can meet the curve only
    /// where the curve is within `m` of the edge's plane. So the reach holds
    /// every such point where `m` is decided within the band's zero, and
    /// only then is a side read. It is read of a spiric alone: an edge's
    /// circle is told from its mirror at a crossing the curve makes clear
    /// of its extreme over the plane ([`Section::Circle`]), which is where
    /// a touch is.
    fn touch_side<N: geom_core::decision::Names>(
        &self,
        curve: &SurfaceCurve<T>,
        (point, reach): (Point3<T>, T),
        row: N,
        band: Band,
    ) -> Result<Sign, Indeterminate> {
        let own = self.own_section(curve);
        let (Section::Oval { .. }, Some(off)) = (own, self.off_surface(curve)) else {
            return Ok(Sign::Zero);
        };
        match decide(OnSurfaceRead::LegClear, Margin::of(off), band) {
            Ok(Sign::Zero) => own.of_its_own(point, Some(Reach::of(reach + off)), row, band),
            Ok(Sign::Positive | Sign::Negative) => Ok(Sign::Zero),
            Err(why) => Err(why.erased()),
        }
    }

    /// **Where the edge meets `curve`**, read in the direction the table
    /// fixes for the pair ([`direction`]): one curve across the other's
    /// plane, or the edge across the surface square to the face along the
    /// curve ([`SurfaceCurve::square`]), by the crossing reading.
    ///
    /// Each meeting is kept where it lies on both curves' own sections of
    /// what they are read across: the read curve's by construction, the
    /// other's decided on `row`, and one that reading cannot tell, or reads in band, kept
    /// with what it said ([`CoMeeting::side`]) for the caller to place. A
    /// searched crossing's side is decided for every point within its
    /// reach ([`Reached`]): where the reach's two bounds read apart, that
    /// is not decided. It is then
    /// placed on the edge's span by the span's own reading, and a meeting
    /// past the span is none. `span` gives the
    /// curve's span and whether it is a whole turn with no ends; it is
    /// asked only where the curve is read across the edge's plane.
    ///
    /// # An edge off its surface
    ///
    /// A curve read across the edge's plane crosses the surface's section
    /// by that plane, and the edge stands within some `m` of the surface
    /// ([`Self::off_surface`]). What bounds the face there is the edge's
    /// foot on the surface. The edge lies in its plane, so its foot lies
    /// within `m` of the plane, and the curve can meet the foot only
    /// where its own height over the plane is at most `m`. Each root is
    /// therefore read for the whole stretch of the curve about it where
    /// that holds: the meeting's reach, `m` over the sine at which the
    /// curve crosses the plane ([`Stand`]). The curve passes from one side of
    /// the foot to the other once along each such stretch, provided that
    /// its extremes stand past `m` from the plane, which is decided
    /// first ([`MeetRefusal::Grazes`]).
    ///
    /// An edge read across a surface that holds the face's normals along the
    /// curve crosses it where its foot crosses the curve, so its stand is
    /// in no reach. Where a parallel's plane stands for such a surface, the
    /// share of the stand it leaves is ([`Square::reach`]).
    ///
    /// # Errors
    ///
    /// [`MeetRefusal`], as its variants say.
    pub fn meet<N: geom_core::decision::Names>(
        &self,
        curve: &SurfaceCurve<T>,
        span: impl FnOnce() -> ((T, T), bool),
        row: N,
        band: Band,
    ) -> Result<Met<T>, MeetRefusal<T>>
    where
        T: crate::ScalarLanes,
    {
        self.same_record(curve)
            .map_err(|_| MeetRefusal::OffRecord {
                edge: self.on,
                curve: curve.record(),
            })?;
        let read = direction(curve.family(), self.carrier.kind());
        let mut stand = None;
        let square = match read {
            Read::EdgeOverLeg => Some(curve.own_plane()),
            Read::EdgeOverSquare(leaning) => Some(curve.square(leaning)?),
            Read::LegOverEdge => None,
        };
        // The read span's ends: a meeting an end holds by its run is at
        // that end's point.
        let (reading, ends, read_carrier, read_span) = match &square {
            Some(square) => (
                self.over(&square.surface, band),
                super::Span::new(self.carrier, self.span)
                    .ends()
                    .collect::<Vec<_>>(),
                Cow::Borrowed(self.carrier),
                self.span,
            ),
            None => {
                let (span, endless) = span();
                let carrier = curve.carrier();
                let ends = if endless {
                    Vec::new()
                } else {
                    super::Span::new(&carrier, span).ends().collect()
                };
                let reading = self.under(&carrier, span, endless, band);
                if matches!(reading, Ok(CoSurface::Roots(_))) {
                    let Some(crossed) = self.stand(curve, band)? else {
                        return Ok(Met::Meets(Vec::new()));
                    };
                    stand = Some(crossed);
                }
                (reading, ends, Cow::Owned(carrier), span)
            }
        };
        let read_carrier: &Curve3<T> = &read_carrier;
        // A region's reading decides on its meetings (which side a point
        // stands, how many crossings a leg holds) and stores none: a
        // meeting's section is decided through the place's door
        // ([`crate::curve_face::Place::decide`]) for every point within
        // its reach, and what it hands on is on the value channel. A
        // spline edge's proposed crossing holds no `T`.
        let keep = |meetings: Vec<Meeting<T>>| -> Result<Vec<CoMeeting<T>>, MeetRefusal<T>> {
            let edges = self.own_section(curve);
            let mut out = Vec::new();
            for m in meetings {
                let section_at = |point, reach: Option<T>| match &square {
                    Some(square) => {
                        let reach = reach.map(Reach::of);
                        curve.section_side_as(square.section, point, reach, row, band)
                    }
                    None => edges.of_its_own(point, reach.map(Reach::of), row, band),
                };
                // A joined end's meeting is at the end's own point, which is
                // the span's; any other is read at its point for every point
                // within its reach.
                let joined = match m.on_span {
                    OnSpan::Joined { end, several, .. } => Some(
                        ends.get(usize::from(end == SpanEnd::Stop))
                            .map(|&(at, point)| (at, point, several))
                            .ok_or(MeetRefusal::Unsolved)?,
                    ),
                    OnSpan::Inside | OnSpan::End(_) => None,
                };
                let joined_at = joined.map(|(_, point, _)| point);
                let reach = reach_of(
                    &m.place,
                    read_carrier,
                    read_span,
                    joined.map(|(at, _, several)| JoinedEnd { at, several }),
                );
                // The edge's foot crosses the leg within the stand's reach
                // of the root, and the edge is within its `off` of that.
                let off = stand.map_or_else(T::zero, |stand: Stand<T>| stand.off);
                let reach = match (reach, stand) {
                    (reach, None) => reach.map(MeetingReach::Space),
                    (None, Some(stand)) => Some(MeetingReach::Arc(stand.reach)),
                    (Some(run), Some(stand)) => Some(MeetingReach::Space(run + stand.reach)),
                };
                let from_edge = reach.map(|reach| reach.in_space() + off);
                let side = match joined_at {
                    Some(point) => section_at(point, from_edge),
                    None => m.place.decide(|_, point| section_at(point, from_edge)),
                };
                let side = match side {
                    Ok(Sign::Positive) => MeetSide::Own,
                    Ok(Sign::Zero) => MeetSide::Shared,
                    Ok(Sign::Negative) => continue,
                    Err(why) => MeetSide::Unread(why),
                };
                let on_edge = match square {
                    Some(_) => match m.on_span {
                        OnSpan::Inside => OnEdge::Inside { t: m.place.value() },
                        // An end's meeting, by its chord or by its run.
                        OnSpan::End(end) | OnSpan::Joined { end, .. } => OnEdge::End(end),
                    },
                    // The leg is read across the edge's plane: a line's or
                    // a circle's crossing of a plane, solved.
                    None => {
                        let Some(point) = joined_at.or(m.place.solved().map(|(_, p)| p)) else {
                            return Err(MeetRefusal::Unsolved);
                        };
                        match self.place(point, from_edge, band)? {
                            Some(OnEdge::Inside { t }) => OnEdge::Inside {
                                t: t.without_tangent(),
                            },
                            Some(OnEdge::End(end)) => OnEdge::End(end),
                            None => continue,
                        }
                    }
                };
                let point =
                    joined_at.map_or_else(|| m.place.point(), |p| p.map(T::without_tangent));
                let reach = reach.map(|reach| reach.map(T::without_tangent));
                let reach = match &square {
                    Some(square) if square.left.is_some() => {
                        let t = match on_edge {
                            OnEdge::Inside { t } => t,
                            OnEdge::End(SpanEnd::Start) => self.span.0.without_tangent(),
                            OnEdge::End(SpanEnd::Stop) => self.span.1.without_tangent(),
                        };
                        let run = self.carrier.value_view().deriv(t);
                        let within = reach.map_or_else(Real::zero, MeetingReach::in_space);
                        Some(MeetingReach::Space(square.reach(point, run, within)))
                    }
                    _ => reach,
                };
                out.push(CoMeeting {
                    at: Reached { point, reach },
                    on_edge,
                    side,
                });
            }
            Ok(out)
        };
        match reading {
            Ok(CoSurface::InPlane) => Ok(Met::InPlane(
                square.map_or(curve.section, |square| square.section),
            )),
            Ok(CoSurface::Touch(touch)) => {
                let reach =
                    geom::carrier_speed::length_hi(read_carrier, touch.reach.0, touch.reach.1);
                let side = match &square {
                    Some(square) => {
                        let reach = Some(Reach::of(reach));
                        curve.section_side_as(square.section, touch.point, reach, row, band)
                    }
                    None => self.touch_side(curve, (touch.point, reach), row, band),
                };
                let side = match side {
                    Ok(Sign::Negative) => return Ok(Met::Meets(Vec::new())),
                    Ok(Sign::Positive) => MeetSide::Own,
                    Ok(Sign::Zero) => MeetSide::Shared,
                    Err(why) => MeetSide::Unread(why),
                };
                let point = touch.point.map(T::without_tangent);
                let reach = reach.without_tangent();
                let reach = square.as_ref().map_or(reach, |square| {
                    let run = read_carrier.value_view().deriv(touch.at.without_tangent());
                    square.reach(point, run, reach)
                });
                Ok(Met::Touch(CoTouch {
                    at: Reached {
                        point,
                        reach: Some(MeetingReach::Space(reach)),
                    },
                    side,
                }))
            }
            Ok(CoSurface::Roots(meetings)) => Ok(Met::Meets(keep(meetings)?)),
            Err(AcrossRefusal::Windows(refusal)) => Err(MeetRefusal::Windows {
                found: match square {
                    Some(_) => keep(refusal.found)?,
                    None => Vec::new(),
                },
                across: square.map(Box::new),
                windows: refusal.windows,
                open_end: refusal.open_end,
            }),
            Err(AcrossRefusal::OffRecord { edge, curve }) => {
                Err(MeetRefusal::OffRecord { edge, curve })
            }
            Err(AcrossRefusal::NoPlane | AcrossRefusal::AgainstTheTable) => unreachable!(
                "the table reads a curve across an edge's plane only for a circle, an ellipse \
                 or a spiric edge"
            ),
        }
    }

    /// **Where `y`, a point of the edge's plane on the surface, lies on
    /// its span, as every point of the edge within `reach` of it does**
    /// (metres; `None` for `y` alone): its
    /// parameter within half a turn of the span's middle, the carrier's
    /// own reading ([`Curve3::param_near`]), read against the span by its
    /// own reading
    /// ([`super::Span::place_param`]); `None` past it.
    ///
    /// Every carrier read here is parametrised by an angle about a centre
    /// (a conic's own, a spiric's the core circle's nearest point), at an
    /// arm `r` no less than its smaller semi-axis or its tube radius, its
    /// least speed. A point `a` from one at the arm `r` or more is at most
    /// `asin(a/r)` round from it, or any way round where `a` is past `r`:
    /// under `π·a/r` either way. So a place
    /// inside or past the span is every such point's where the nearest
    /// end is farther round than that. The two are compared metered at the
    /// carrier's greatest speed, as the span's sides are.
    fn place(
        &self,
        y: Point3<T>,
        reach: Option<T>,
        band: Band,
    ) -> Result<Option<OnEdge<T>>, MeetRefusal<T>> {
        let (t0, t1) = self.span;
        let mid = geom::mid_param(t0, t1);
        let Some(t) = self.carrier.param_near(y, mid) else {
            unreachable!(
                "the table reads a curve across a circle's, an ellipse's or a spiric's plane"
            )
        };
        let span = super::Span::new(self.carrier, self.span);
        let at = match span.place_param(t, band).map_err(MeetRefusal::Place)? {
            Place::Inside => Some(OnEdge::Inside { t }),
            Place::End(end) => return Ok(Some(OnEdge::End(end))),
            Place::Past => None,
        };
        if let Some(reach) = reach {
            let (arm, sup) = (span.speed_inf(), span.speed_sup());
            let turn = geom::conic_period::<T>().length();
            let round = |end: T| {
                let d = (t - end).abs();
                d.min((turn - d).abs())
            };
            let clear = round(t0).min(round(t1));
            // The parameter the reach moves, metered as the clearance is.
            let moved = Reach::of(sup.to_meters(T::pi() * reach / arm.get()));
            decide_positive(
                OnSurfaceRead::EndClear,
                Margin::metered_sup(clear, sup).less_reach(moved),
                band,
            )
            .map_err(|e| MeetRefusal::Place(e.erased()))?;
        }
        Ok(at)
    }

    /// The pair's records agree, or the arm refuses it.
    fn same_record(&self, curve: &SurfaceCurve<T>) -> Result<(), AcrossRefusal<T>> {
        if self.on == curve.record() {
            Ok(())
        } else {
            Err(AcrossRefusal::OffRecord {
                edge: self.on,
                curve: curve.record(),
            })
        }
    }
}

/// The crossing reading of `span` against `surface`, a curve's plane or the
/// surface square to the face along it, as the pair's reading
/// ([`CoSurface`]).
fn co_surface<T: crate::ScalarLanes>(
    span: &super::Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<CoSurface<T>, AcrossRefusal<T>> {
    use crate::curve_face::{CrossWhy, Door, MeetingKind, Undecided};
    let read = crate::curve_face::cross(span, surface, band).map_err(AcrossRefusal::Windows)?;
    // A spline's touches are among its isolated meetings, and say no reach
    // that the pair's reading could stand on: each is a stretch not read.
    if matches!(read.pose, Pose::Isolated(_)) {
        let touch = |m: &Meeting<T>| match m.kind {
            MeetingKind::Touch { arc } => Some(arc),
            MeetingKind::Cross => None,
        };
        let windows: Vec<_> = (read.meetings.iter())
            .filter_map(touch)
            .map(|window| Undecided {
                window,
                why: CrossWhy::Method {
                    door: Door::SplineComposite,
                    fault: super::MeetFault::Unsettled(crate::roots::Unsettled::Tangency),
                },
            })
            .collect();
        if !windows.is_empty() {
            let found = (read.meetings.into_iter())
                .filter(|m| touch(m).is_none())
                .collect();
            return Err(AcrossRefusal::Windows(CrossRefusal {
                found,
                windows,
                beside_ends: Vec::new(),
                open_end: false,
            }));
        }
    }
    Ok(match read.pose {
        Pose::Lies(_) => CoSurface::InPlane,
        Pose::Tangent(touch) => CoSurface::Touch(touch),
        Pose::Apart | Pose::Isolated(_) | Pose::Through(_) => CoSurface::Roots(read.meetings),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    fn b() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// What these rows' side readings are decided under.
    const ROW: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;

    /// The one record every fixture surface is charted from.
    fn key() -> SurfaceKey {
        let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
        keys.insert(())
    }

    fn on(surface: &geom::Surface<f64>) -> Charted<f64> {
        Charted::record(key(), surface)
    }

    fn z() -> Vec3<f64> {
        Vec3::new(0.0, 0.0, 1.0)
    }

    fn x() -> Vec3<f64> {
        Vec3::new(1.0, 0.0, 0.0)
    }

    fn cylinder() -> geom::Surface<f64> {
        geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        }
    }

    /// **A circle through its own centre is a point circle, not a
    /// poisoned carrier**: a cone's parallel at the apex (`v = 0`)
    /// starts where it is centred, so its seam has no direction. The
    /// circle's decided mint refuses it as a point
    /// ([`FamilyRefusal::PointCircle`]), where the undecided square minted
    /// a frame of poison; at `Interval`, a height straddling the apex
    /// (`v ∈ [−1e-12, 1e-12]`) escalates under the circle's own predicate
    /// ([`FamilyRefusal::Escalated`]), kept apart from both a point and a
    /// surface with no such family. The apex itself states the radius
    /// `0`, which the mint, ahead of the frame, refuses as zero and the
    /// door tells as the point (red with the zero arm told as a size). At
    /// `f64` a height whose seam squares under the format (`v = 1e-300`)
    /// mints its radius and is the apex's point at the frame. A
    /// parallel off the apex mints its
    /// frame: the cone's axis, and its seam the unit radial toward its
    /// start, square to it. Red with the undecided square in the circle's
    /// mint (the apex parallel then answers `Ok`, its frame poisoned), and
    /// with an escalation folded into the point.
    #[test]
    fn a_parallel_at_the_cones_apex_is_a_point_circle() {
        let cone = cone();
        let at_apex = SurfaceCurve::parallel(&on(&cone), Point2::new(0.3, 0.0), true);
        assert!(
            matches!(
                at_apex,
                Err(FamilyRefusal::PointCircle { family: "parallel" })
            ),
            "the apex holds no parallel: {:?}",
            at_apex.as_ref().map(|c| c.carrier())
        );
        // At `f64` a height whose seam's square underflows reads as the
        // apex too: the seam is under what the format squares.
        assert!(matches!(
            SurfaceCurve::parallel(&on(&cone), Point2::new(0.3, 1e-300), true),
            Err(FamilyRefusal::PointCircle { family: "parallel" })
        ));
        let off = SurfaceCurve::parallel(&on(&cone), Point2::new(0.3, 1.0), true).unwrap();
        let geom::Curve3::Circle(c) = off.carrier() else {
            panic!("a parallel is a circle")
        };
        let (axis, seam) = (c.frame().axis(), c.frame().u_ref());
        let radial = Vec3::new(0.3f64.cos(), 0.3f64.sin(), 0.0);
        assert!(
            (axis - z()).norm() < 1e-15
                && (seam - radial).norm() < 1e-15
                && axis.dot(seam).abs() < 1e-15,
            "a parallel off the apex is the cone's circle there, its seam toward its start: {c:?}"
        );
        let lifted = cone.fixture_at(geom_core::lift::Embed);
        let straddle = Point2::new(
            geom_core::Interval::from_f64(0.3),
            geom_core::Interval::from_bounds(-1e-12, 1e-12),
        );
        match SurfaceCurve::parallel(&Charted::record(key(), &lifted), straddle, true) {
            Err(FamilyRefusal::Escalated {
                family: "parallel",
                diag,
            }) => assert_eq!(diag.predicate, OnSurfaceRead::CircleFrame.erased()),
            other => panic!(
                "a parallel straddling the apex escalates: {:?}",
                other.map(|c| c.carrier())
            ),
        }
    }

    /// The family's refusal, or the carrier it built, for a row's panic.
    fn told(got: &Result<SurfaceCurve<f64>, FamilyRefusal>) -> String {
        format!("{:?}", got.as_ref().map(SurfaceCurve::carrier))
    }

    fn unbounded(got: &Result<SurfaceCurve<f64>, FamilyRefusal>, door: &'static str) -> bool {
        matches!(
            got,
            Err(FamilyRefusal::Size {
                family,
                refusal: geom_core::SizeRefusal::Unbounded { .. },
            }) if *family == door
        )
    }

    /// **Each door's circle past the range refuses at its size**: the
    /// radius mints before the frame, so a circle the format cannot hold
    /// refuses at its size (`FamilyRefusal::Size`, `Unbounded`) and not at
    /// its seam. The parallel of a torus whose outer equator `R + r`
    /// passes `MAX`, and the circle about a pole of a sphere at `1e308`,
    /// whose radius's square overflows, reach the mint; a meridian and a
    /// great circle hold the surface's own radius, a size already, which
    /// the mint passes, so on that sphere they refuse at their seam
    /// (`NoFrame`, its length past the range). A finite torus's outer
    /// equator is the control.
    #[test]
    fn each_doors_circle_past_the_range_refuses_at_its_size() {
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
            ring: geom::RingTorus::fixture(1.7e308, 1e308, geom_core::Tol::witness()),
        };
        let parallel = SurfaceCurve::parallel(&on(&torus), Point2::new(0.0, 0.0), true);
        assert!(
            unbounded(&parallel, "parallel"),
            "the outer equator past the range refuses at its size: {}",
            told(&parallel)
        );
        let far = geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
            radius: geom::Radius::fixture(1e308, geom_core::Tol::witness()),
        };
        let about = SurfaceCurve::about(
            &on(&far),
            Point2::new(0.0, FRAC_PI_2),
            Point2::new(0.0, 0.0),
            true,
        );
        assert!(
            unbounded(&about, "circle about a pole"),
            "a circle about a pole whose radius's square overflows refuses at its size: {}",
            told(&about)
        );
        // A meridian and a great circle hold the sphere's radius, a size
        // already: at `1e308` their seam's length overflows in the frame's
        // mint, the one refusal left them.
        let seam = |got: &Result<SurfaceCurve<f64>, FamilyRefusal>, door: &'static str| {
            matches!(
                got,
                Err(FamilyRefusal::NoFrame {
                    family,
                    error: geom_core::OrthonormalizeError {
                        error: geom_core::UnitVec3Error::NonFiniteLength,
                        ..
                    },
                }) if *family == door
            )
        };
        let meridian = SurfaceCurve::meridian(&on(&far), Point2::new(0.0, 0.0), true);
        assert!(
            seam(&meridian, "meridian"),
            "a meridian at the top of the range refuses at its seam: {}",
            told(&meridian)
        );
        let great = SurfaceCurve::great_circle(&on(&far), Point2::new(0.0, 0.0), z());
        assert!(
            seam(&great, "great circle"),
            "a great circle at the top of the range refuses at its seam: {}",
            told(&great)
        );
        // A sheet's parallel is posed over `r`, its larger term, which
        // holds at the top of the range where `|R| + r` does not: at `v = π/2` on
        // the sheet `(1e308, 1.5e308)` its radius `R` reads positive, and
        // refuses at its seam, never as the apex's point.
        let wide = sheet(1e308, 1.5e308);
        let side = SurfaceCurve::parallel(&on(&wide), Point2::new(0.0, FRAC_PI_2), true);
        assert!(
            seam(&side, "parallel"),
            "a sheet's parallel at the top of the range refuses at its seam: {}",
            told(&side)
        );
        let unit = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
        };
        let outer =
            SurfaceCurve::parallel(&on(&unit), Point2::new(0.0, 0.0), true).map(|c| c.carrier());
        assert!(
            matches!(&outer, Ok(Curve3::Circle(c)) if c.radius() == 3.0),
            "a finite torus's outer equator is the control: {outer:?}"
        );
    }

    fn sheet(major: f64, minor: f64) -> geom::Surface<f64> {
        geom::Surface::Spindle {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
            sheet: geom::SpindleSheet::fixture(major, minor, geom_core::Tol::witness()),
        }
    }

    /// **A sheet's parallel at its apex is decided before its mint**
    /// (`OnSurfaceRead::ParallelRadius`): `R + r·cos v` reads rounding of
    /// either sign there, `−2.2e-16` on the spindle `(0.5, 1)` at
    /// `v = acos(−1/2)`, where the mint alone refused it as a negative
    /// size. In the band it is the apex's point circle, on a spindle and
    /// on a lemon a hair past its apex; between the band's two ends it
    /// escalates; decided past the apex it is no size (`Negative`), the
    /// point off the sheet.
    #[test]
    fn a_sheets_parallel_at_its_apex_is_its_point() {
        let spindle = sheet(0.5, 1.0);
        let at = SurfaceCurve::parallel(&on(&spindle), Point2::new(0.4, (-0.5_f64).acos()), true);
        assert!(
            matches!(&at, Err(FamilyRefusal::PointCircle { family: "parallel" })),
            "the spindle's apex parallel is a point: {}",
            told(&at)
        );
        let lemon = sheet(-0.5, 1.0);
        let apex = 0.5_f64.acos();
        let past = SurfaceCurve::parallel(&on(&lemon), Point2::new(0.4, apex + 4e-16), true);
        assert!(
            matches!(
                &past,
                Err(FamilyRefusal::PointCircle { family: "parallel" })
            ),
            "a lemon's parallel a hair past its apex is the apex's point: {}",
            told(&past)
        );
        let open = SurfaceCurve::parallel(&on(&lemon), Point2::new(0.4, apex + 3e-15), true);
        match &open {
            Err(FamilyRefusal::Escalated {
                family: "parallel",
                diag,
            }) => assert_eq!(diag.predicate, OnSurfaceRead::ParallelRadius.erased()),
            _ => panic!(
                "a lemon's parallel between the band's ends escalates: {}",
                told(&open)
            ),
        }
        let off = SurfaceCurve::parallel(&on(&lemon), Point2::new(0.4, apex + 0.1), true);
        assert!(
            matches!(
                &off,
                Err(FamilyRefusal::Size {
                    family: "parallel",
                    refusal: geom_core::SizeRefusal::Negative { .. },
                })
            ),
            "a lemon's parallel decided past its apex is no size: {}",
            told(&off)
        );
        let inside = SurfaceCurve::parallel(&on(&lemon), Point2::new(0.4, 0.0), true);
        assert!(
            matches!(&inside, Ok(c) if matches!(c.carrier(), Curve3::Circle(k) if (k.radius() - 0.5).abs() < 1e-15)),
            "the lemon's widest parallel is the control: {}",
            told(&inside)
        );
    }

    fn cone() -> geom::Surface<f64> {
        geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), z(), x()),
            geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
        ))
    }

    fn plane() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.5, -1.0, 2.0), z(), Vec3::new(0.6, 0.8, 0.0)),
        }
    }

    fn sphere() -> geom::Surface<f64> {
        geom::Surface::Sphere {
            frame: geom::Frame::new(Point3::new(1.0, -2.0, 0.5), z(), x()),
            radius: geom::Radius::fixture(3.0, geom_core::Tol::witness()),
        }
    }

    fn torus() -> geom::Surface<f64> {
        geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
            ring: geom::RingTorus::fixture(5.0, 1.5, geom_core::Tol::witness()),
        }
    }

    /// The meridian of `torus()`'s tube at azimuth `u`, as an edge's circle.
    fn meridian_edge(u: f64) -> Curve3<f64> {
        SurfaceCurve::meridian(&on(&torus()), Point2::new(u, 0.0), true)
            .unwrap()
            .carrier()
    }

    /// **Which of a ring torus's two meridians a parallel crosses is read
    /// by the side of the axis, over a box**: the torus 5 by 1.5, its tube
    /// radius `± 1e-4`, at `Interval`, the parallel at tube angle 1
    /// against the whole meridian edge at each of four azimuths. The
    /// parallel crosses the edge's plane twice, once on the edge and once
    /// on its mirror; one meeting is kept, on the edge's side, and nothing
    /// is left undecided. Red with the edge's circle read as a distance
    /// from its centre: zero on the edge, `1e-4` wide, in band.
    #[test]
    fn a_ring_meridians_side_is_decided_over_a_box() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, k_stats};
        let boxed = |x: f64| {
            if x == 1.5 {
                Interval::from_bounds(x - 1e-4, x + 1e-4)
            } else {
                Interval::from_bounds(x, x)
            }
        };
        let point = |x: f64| Interval::from_bounds(x, x);
        let surface = torus().fixture_at(geom_core::lift::Stated(&boxed));
        let leg = SurfaceCurve::parallel(
            &Charted::record(key(), &surface),
            Point2::new(point(0.2), point(1.0)),
            true,
        )
        .unwrap();
        for u in [0.9, 2.3, -2.0, -0.6] {
            let edge = meridian_edge(u).fixture_at(geom_core::lift::Stated(&boxed));
            let span = (point(-3.0), point(3.0));
            let on = OnSurface::edge(key(), &edge, span);
            let (met, record) =
                k_stats::detached(|| on.meet(&leg, || ((point(0.0), point(6.0)), false), ROW, b()));
            let Ok(Met::Meets(meetings)) = met else {
                panic!("azimuth {u}: {met:?}")
            };
            let [meeting] = &meetings[..] else {
                panic!("azimuth {u}: one meeting, got {}", meetings.len())
            };
            let (at, _) = meeting.at.into_parts();
            assert!(
                at.x.lo() * u.cos() + at.y.lo() * u.sin() > 5.0 - 1.5,
                "azimuth {u}: the meeting is on the edge's side of the axis"
            );
            assert!(matches!(meeting.side, MeetSide::Own), "azimuth {u}");
            assert!(
                record.recorded().escalations.is_empty(),
                "azimuth {u}: {:?}",
                record.recorded().escalations
            );
        }
    }

    /// **A near-horn ring's side is never read wrong.** A ring is minted
    /// with `R − r` decided positive, so its innermost parallel stands past
    /// `Kε` from the axis and its side is decided: read here at `1.1·Kε`,
    /// on the meridian's own side and on its mirror's. A point nearer the
    /// axis than any ring's is, as a wide box could hold, is undecided in
    /// the band's gap and cannot be told within the zero. Red where such a
    /// point is given a side, or a decided one the wrong side.
    #[test]
    fn a_near_horn_rings_side_is_never_read_wrong() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let least = 1.1 * band.escalate();
        let ring = geom::Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
            ring: geom::RingTorus::fixture(1.0, 1.0 - least, geom_core::Tol::witness()),
        };
        let charted = on(&ring);
        let edge = SurfaceCurve::meridian(&charted, Point2::new(0.0, 0.0), true).unwrap();
        let carrier = edge.carrier();
        let section = OnSurface::edge(charted.key(), &carrier, (0.0, 1.0)).own_section(&edge);
        let read = |x: f64| section.of_its_own(Point3::new(x, 0.0, 0.0), None, ROW, band);
        for (side, sign) in [(1.0, Sign::Positive), (-1.0, Sign::Negative)] {
            assert_eq!(
                read(side * least).ok(),
                Some(sign),
                "the ring's own, {side}"
            );
            let gap = read(side * 0.25 * band.escalate());
            assert!(
                gap.is_err_and(|why| !why.encloses_a_zero()),
                "in the gap: {gap:?}"
            );
            assert_eq!(read(side * 0.25 * band.zero()).ok(), Some(Sign::Zero));
        }
    }

    fn any_unit(rng: &mut test_utils::fuzz::Rng) -> Vec3<f64> {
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

    /// A ring: fat, thin, near-horn or plain, its frame turned and its
    /// centre up to `1e3` from the origin.
    fn any_ring(
        rng: &mut test_utils::fuzz::Rng,
        band: Band,
    ) -> (geom::Surface<f64>, Frame<f64>, f64, f64) {
        let major = rng.log_uniform((4e3 * band.escalate()).max(1e-3), 1e3);
        let gap = match rng.below(3) {
            0 => rng.log_uniform(1.01 * band.escalate(), 1e3 * band.escalate()),
            1 => major * rng.range(0.02, 0.98),
            _ => major - rng.log_uniform(2.0 * band.escalate(), 0.02 * major),
        };
        let minor = major - gap;
        let axis = any_unit(rng);
        let seam = axis.cross(any_unit(rng)).normalize();
        let far = [0.0, 1.0, 1e3][rng.below(3)];
        let origin = Point3::origin() + any_unit(rng) * far;
        let frame = Frame::new(origin, axis, seam);
        (
            geom::Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
            },
            frame,
            major,
            minor,
        )
    }

    /// **A ring's meridian and its Villarceau circle are each told from
    /// their mirror on every ring**, a thin and a near-horn one included:
    /// no point of the circle is read as its mirror's and no point of the
    /// mirror as the circle's, and each that stands past the band from the
    /// other circle is told.
    #[test]
    fn a_rings_circles_are_told_from_their_mirrors() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let mut rng = test_utils::fuzz::start("on_surface_mirrors");
        for i in 0..test_utils::fuzz::scaled(1000) {
            let (surface, frame, major, minor) = any_ring(&mut rng, band);
            let charted = on(&surface);
            let leg = SurfaceCurve::parallel(&charted, Point2::new(0.0, 0.0), true).unwrap();
            let (n, a) = (frame.axis(), frame.radial(rng.range(-PI, PI)).get());
            let b = n.cross(a);
            let sin = minor / major;
            let cos = ((major - minor) * (major + minor)).sqrt() / major;
            for (name, out, axis, radius) in [
                ("meridian", major, b, minor),
                ("Villarceau", minor, n * cos - b * sin, major),
            ] {
                let about = |side: f64| {
                    let centre = frame.origin() + a * (out * side);
                    let frame = Frame::new(centre, axis, a);
                    Curve3::Circle(Circle::new(frame, geom_core::Size::fixture(radius)))
                };
                let (own, mirror) = (about(1.0), about(-1.0));
                let section = OnSurface::edge(key(), &own, (-PI, PI)).own_section(&leg);
                for t in [0.0, 0.3, 1.9, PI, 4.0] {
                    for (circle, other, sign) in
                        [(&own, -1.0, Sign::Positive), (&mirror, 1.0, Sign::Negative)]
                    {
                        let y = circle.eval(t);
                        let centre = frame.origin() + a * (out * other);
                        let far = ((y - centre).norm() - radius).abs();
                        let got = section.of_its_own(y, None, ROW, band).ok();
                        let what = format!(
                            "{} #{i}: R {major:e} r {minor:e}, {name} at {t}, {far:e} from the other",
                            test_utils::fuzz::replay()
                        );
                        let told = far > 1.01 * band.escalate();
                        let undecided = matches!(got, None | Some(Sign::Zero));
                        assert!(got == Some(sign) || !told && undecided, "{what}: {got:?}");
                    }
                }
            }
        }
    }

    /// The largest distance of a sample of `curve` from `surface`, read
    /// through the surface's chart: the foot's point against the sample.
    fn farthest_sample(surface: &geom::Surface<f64>, curve: &SurfaceCurve<f64>) -> f64 {
        let carrier = curve.carrier();
        (0..16)
            .map(|i| {
                let p = carrier.eval(f64::from(i) * 0.4 - 3.0);
                let uv = surface.chart_point(p, b()).unwrap().uv;
                (surface.eval(uv.x, uv.y) - p).norm()
            })
            .fold(0.0, f64::max)
    }

    /// **Every family lies on its surface**: the parallels of a cylinder,
    /// a cone and a torus, the meridians of a torus and a sphere, the
    /// rulings of a cylinder and a cone, a cone's generator from its
    /// apex, and a sphere's great and small circles, each built from a
    /// surface record and chart coordinates and read back through the
    /// surface's chart at sixteen points.
    #[test]
    fn every_family_lies_on_its_surface() {
        let uv = Point2::new(0.7, 1.3);
        let built = [
            (
                cylinder(),
                SurfaceCurve::parallel(&on(&cylinder()), uv, true),
            ),
            (cone(), SurfaceCurve::parallel(&on(&cone()), uv, false)),
            (torus(), SurfaceCurve::parallel(&on(&torus()), uv, true)),
            (torus(), SurfaceCurve::meridian(&on(&torus()), uv, false)),
            (sphere(), SurfaceCurve::meridian(&on(&sphere()), uv, true)),
            (
                cylinder(),
                SurfaceCurve::ruling(&on(&cylinder()), uv, true, false),
            ),
            (cone(), SurfaceCurve::ruling(&on(&cone()), uv, true, true)),
            (cone(), SurfaceCurve::from_apex(&on(&cone()), uv, true)),
            (
                sphere(),
                SurfaceCurve::great_circle(&on(&sphere()), Point2::new(0.7, 0.3), z()),
            ),
            (
                sphere(),
                SurfaceCurve::about(&on(&sphere()), Point2::new(0.2, 0.4), uv, true),
            ),
            (plane(), SurfaceCurve::u_line(&on(&plane()), uv)),
        ];
        for (i, (surface, curve)) in built.iter().enumerate() {
            let off = farthest_sample(surface, curve.as_ref().unwrap());
            assert!(off < 1e-12, "family {i} lies {off:e} off its surface");
        }
    }

    /// **A family is built only on a surface that has it**: no parallel of
    /// a sphere (its circles about a pole are [`SurfaceCurve::about`]), no
    /// meridian of a cylinder, no ruling of a torus, each refused as no
    /// such family under its own name. A circle family that has a member
    /// at the point but whose member there is a point refuses apart from
    /// them: a sphere's circle about a pole through that pole
    /// ([`FamilyRefusal::PointCircle`]). A meridian and a great circle
    /// through the pole are circles of the sphere's radius, and mint.
    #[test]
    fn a_family_is_refused_on_a_surface_without_it() {
        let uv = Point2::new(0.0, 0.5);
        let named = |r: Result<SurfaceCurve<f64>, FamilyRefusal>, want: &str| {
            assert!(
                matches!(r, Err(FamilyRefusal::NoSuchFamily(NoSuchFamily { family, .. })) if family == want),
                "{want}: {:?}",
                r.map(|c| c.family())
            );
        };
        named(SurfaceCurve::parallel(&on(&sphere()), uv, true), "parallel");
        named(
            SurfaceCurve::meridian(&on(&cylinder()), uv, true),
            "meridian",
        );
        named(
            SurfaceCurve::ruling(&on(&torus()), uv, true, true),
            "ruling",
        );
        named(
            SurfaceCurve::from_apex(&on(&cylinder()), uv, true),
            "generator from the apex",
        );
        named(
            SurfaceCurve::great_circle(&on(&torus()), uv, z()),
            "great circle",
        );
        named(SurfaceCurve::u_line(&on(&cylinder()), uv), "u-line");
        named(SurfaceCurve::parallel(&on(&plane()), uv, true), "parallel");
        let pole = Point2::new(0.0, FRAC_PI_2);
        let about = SurfaceCurve::about(&on(&sphere()), pole, pole, true);
        assert!(
            matches!(
                about,
                Err(FamilyRefusal::PointCircle {
                    family: "circle about a pole"
                })
            ),
            "the circle about a pole through it is a point: {:?}",
            about.map(|c| c.family())
        );
        assert!(SurfaceCurve::meridian(&on(&sphere()), pole, true).is_ok());
        assert!(SurfaceCurve::great_circle(&on(&sphere()), pole, x()).is_ok());
        // A great circle along its own radius spans no plane: its normal
        // has no direction, and it refuses as no frame, not a point.
        let uv = Point2::new(0.4, 0.3);
        let radial = sphere().eval(uv.x, uv.y) - Point3::new(1.0, -2.0, 0.5);
        let along = SurfaceCurve::great_circle(&on(&sphere()), uv, radial);
        assert!(
            matches!(
                along,
                Err(FamilyRefusal::NoFrame {
                    family: "great circle",
                    error: geom_core::OrthonormalizeError {
                        axis: geom_core::OrthoAxis::U,
                        ..
                    },
                })
            ),
            "a great circle along its radius: {:?}",
            along.map(|c| c.family())
        );
    }

    /// **A cone's generator reads its own half-generator of its plane**:
    /// the plane through the axis at azimuth `0` cuts the cone in four
    /// half-generators; a point on the generator's own is `Positive`, one
    /// on the mirror nappe or the opposite azimuth `Negative`, and the
    /// apex, on every generator, `Positive`.
    #[test]
    fn a_cone_generator_reads_its_own_half_generator() {
        let cone = cone();
        let g = SurfaceCurve::ruling(&on(&cone), Point2::new(0.0, 2.0), true, true).unwrap();
        let read = |p: Point3<f64>| g.section_of(p, None, ROW, b()).unwrap();
        assert_eq!(read(Point3::new(1.0, 0.0, 1.0)), Sign::Positive, "its own");
        assert_eq!(
            read(Point3::new(-1.0, 0.0, -1.0)),
            Sign::Negative,
            "mirror nappe, through the apex"
        );
        assert_eq!(
            read(Point3::new(-1.0, 0.0, 1.0)),
            Sign::Negative,
            "the opposite azimuth"
        );
        assert_eq!(
            read(Point3::new(1.0, 0.0, -1.0)),
            Sign::Negative,
            "mirror nappe, same side"
        );
        assert_eq!(read(Point3::origin()), Sign::Positive, "the apex");
    }

    /// **A cone's curves read the wall's radius wherever it is held**: a
    /// parallel has the wall's own radius at its height, and a generator
    /// reads its own nappe, the mirror and the apex apart, as the section
    /// square to the wall reads the parallel's nappe, on one cone held
    /// at its apex and at two circles, on either side of each.
    #[test]
    fn a_cones_curves_read_its_wall_wherever_it_is_held() {
        let slope = geom::ConeSlope::fixture(0.25);
        let at = |h: f64| geom::Frame::new(Point3::new(0.0, 0.0, h), z(), x());
        let circle = |h: f64| {
            let radius = geom::Radius::fixture(0.25 * h, geom_core::Tol::witness());
            geom::Cone::at_circle(at(h), radius, slope)
        };
        for cone in [
            geom::Cone::at_apex(at(0.0), slope),
            circle(4.0),
            circle(2.0),
        ] {
            let surface = geom::Surface::Cone(cone);
            let v = |h: f64| (h - cone.held_point().z) / slope.cos();
            for h in [3.0, 1.0, -2.0] {
                let uv = Point2::new(0.4, v(h));
                let parallel = SurfaceCurve::parallel(&on(&surface), uv, true).unwrap();
                let Shape::Circle(round) = parallel.shape() else {
                    panic!("a parallel is a circle: {:?}", parallel.shape())
                };
                let radius = round.radius();
                assert!(
                    (radius - 0.25 * h.abs()).abs() < 1e-14,
                    "{cone:?} at {h}: {radius}"
                );
                // The sphere square to the wall along it cuts the wall on
                // the other nappe too, which the parallel's section parts.
                let Family::ConeParallel(leaning) = parallel.family() else {
                    panic!("a cone's parallel: {:?}", parallel.family())
                };
                let square = parallel.square(leaning).unwrap().section;
                for (side, want) in [(0.5, Sign::Positive), (-0.5, Sign::Negative)] {
                    let p = Point3::new(0.125, 0.0, side * h.signum());
                    let read = parallel.section_side_as(square, p, None, ROW, b());
                    assert_eq!(read.unwrap(), want, "{cone:?} at {h}, read at {p:?}");
                }
            }
            let ruling = SurfaceCurve::ruling(&on(&surface), Point2::new(0.0, v(3.0)), true, true);
            let ruling = ruling.unwrap();
            for (h, across, want) in [
                (3.0, 1.0, Sign::Positive),
                (1.0, 1.0, Sign::Positive),
                (1.0, -1.0, Sign::Negative),
                (-1.0, 1.0, Sign::Negative),
                (-1.0, -1.0, Sign::Negative),
                (0.0, 1.0, Sign::Positive),
            ] {
                let p = Point3::new(0.25 * h.abs() * across, 0.0, h);
                let read = ruling.section_of(p, None, ROW, b()).unwrap();
                assert_eq!(read, want, "{cone:?} at {p:?}");
            }
        }
    }

    /// **A cone's ruling lies in its plane from however near the apex it
    /// starts**: on a cone turned and off the origin, at slants from `1`
    /// down to `1e-14` on either nappe, run out and back, and from the
    /// apex, its direction is the slant's own and square to its plane to
    /// rounding, and its plane is a surface. Red where the direction is a
    /// point of the ruling less the apex: from a slant of about `1e-7` down
    /// it leaves its plane by more than any construction's rounding.
    #[test]
    fn a_ruling_started_near_the_apex_lies_in_its_plane() {
        let axis = Vec3::new(2.0, 3.0, 6.0) * (1.0 / 7.0);
        let seam = Vec3::new(6.0, 2.0, -3.0) * (1.0 / 7.0);
        let surface = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::new(1.3, -2.1, 0.7), axis, seam),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        for u in [-2.0, 0.3, 1.1] {
            for opening in [true, false] {
                let nappe = if opening { 1.0 } else { -1.0 };
                let far = surface.eval(u, 1.5 * nappe) - surface.eval(u, 0.5 * nappe);
                let ruled = |curve: SurfaceCurve<f64>, along: f64, what: &str| {
                    let (_, normal) = curve.plane();
                    let Shape::Line(line) = curve.shape() else {
                        unreachable!("a ruling is a line")
                    };
                    let dir = line.dir.get();
                    assert!(dir.dot(normal).abs() < 1e-15, "{what}: out of its plane");
                    assert!((dir - far * along).norm() < 1e-14, "{what}: {dir:?}");
                    curve.plane_surface();
                };
                for k in 0..=14 {
                    let uv = Point2::new(u, nappe * 10_f64.powi(-k));
                    for outward in [true, false] {
                        let what = format!("azimuth {u}, slant {}, out {outward}", uv.y);
                        let curve =
                            SurfaceCurve::ruling(&on(&surface), uv, opening, outward).unwrap();
                        ruled(curve, if outward { 1.0 } else { -1.0 }, &what);
                    }
                    let what = format!("azimuth {u}, from the apex toward {}", uv.y);
                    let curve = SurfaceCurve::from_apex(&on(&surface), uv, opening).unwrap();
                    ruled(curve, 1.0, &what);
                }
            }
        }
    }

    /// **A circle's seam lies in its plane from however near the axis the
    /// circle starts**: every family that is a circle, on a frame turned and
    /// `0.3` to `1e3` from the origin, its start from `1` down to `1e-15`
    /// off a cone's apex, a sheet's apex, a sphere's pole or the pole a
    /// small circle is about, as built and as started from the start's own
    /// foot ([`SurfaceCurve::starting_at`]). The start less the centre is
    /// mostly rounding there, and its part along the axis is taken out of it
    /// as the frame is squared, so the seam is square to the plane to
    /// rounding, its azimuth alone the start's rounding. A start on the axis
    /// refuses. Red where the start less the centre is a seam as it stands
    /// and the axis is squared about it.
    #[test]
    fn a_circle_started_near_its_axis_has_its_seam_in_its_plane() {
        let axis = Vec3::new(2.0, 3.0, 6.0) * (1.0 / 7.0);
        let seam = Vec3::new(6.0, 2.0, -3.0) * (1.0 / 7.0);
        let (u, tol) = (0.7, geom_core::Tol::witness());
        let mut built = 0;
        for far in [0.3, 40.0, 1e3] {
            let frame = geom::Frame::new(
                Point3::origin() + Vec3::new(0.6, -0.7, 0.4) * far,
                axis,
                seam,
            );
            let cone = geom::Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::fixture_half_angle(0.5),
            ));
            let sheet = geom::Surface::Spindle {
                frame,
                sheet: geom::SpindleSheet::fixture(0.4, 1.0, tol),
            };
            let ring = geom::Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(3.0, 1.0, tol),
            };
            let ball = geom::Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(1.0, tol),
            };
            let across = frame.tangential(u).get() + axis * 0.3;
            let apex = (-0.4_f64).acos();
            for k in 0..=15 {
                let near = 10_f64.powi(-k);
                let at = |v: f64| Point2::new(u, v);
                let (polar, tip) = (at(FRAC_PI_2 - near), at(apex - near));
                let (pole, by) = (at(0.4), at(0.4 + near));
                let (cone, sheet, ring, ball) = (on(&cone), on(&sheet), on(&ring), on(&ball));
                for (what, chart, uv, curve) in [
                    ("a cone's parallel", &cone, at(near), {
                        SurfaceCurve::parallel(&cone, at(near), true)
                    }),
                    ("its mirror's", &cone, at(-near), {
                        SurfaceCurve::parallel(&cone, at(-near), false)
                    }),
                    ("a sheet's parallel", &sheet, tip, {
                        SurfaceCurve::parallel(&sheet, tip, true)
                    }),
                    ("a sheet's meridian", &sheet, tip, {
                        SurfaceCurve::meridian(&sheet, tip, true)
                    }),
                    ("a ring's parallel", &ring, polar, {
                        SurfaceCurve::parallel(&ring, polar, true)
                    }),
                    ("a ring's meridian", &ring, polar, {
                        SurfaceCurve::meridian(&ring, polar, true)
                    }),
                    ("a sphere's meridian", &ball, polar, {
                        SurfaceCurve::meridian(&ball, polar, true)
                    }),
                    ("a great circle", &ball, polar, {
                        SurfaceCurve::great_circle(&ball, polar, across)
                    }),
                    ("a small circle", &ball, by, {
                        SurfaceCurve::about(&ball, pole, by, true)
                    }),
                ] {
                    let what = format!("{what}, {near:e} off, {far} out");
                    let start = chart.surface().eval(uv.x, uv.y);
                    let foot = chart.surface().foot(start).unwrap_or(start);
                    let started = curve.clone().and_then(|c| c.starting_at(foot));
                    for curve in [curve, started] {
                        let curve = match curve {
                            Ok(curve) => curve,
                            Err(FamilyRefusal::PointCircle { .. }) if near < 1e-10 => continue,
                            Err(FamilyRefusal::Escalated { .. }) if near < 1e-10 => continue,
                            Err(refused) => panic!("{what}: {refused:?}"),
                        };
                        let (_, normal) = curve.plane();
                        let Shape::Circle(circle) = curve.shape() else {
                            unreachable!("{what}: a circle")
                        };
                        let out = circle.u_ref().dot(normal) / normal.norm();
                        assert!(out.abs() < 1e-15, "{what}: {out:e} out of its plane");
                        curve.plane_surface();
                        built += 1;
                    }
                }
            }
        }
        assert!(built > 700, "{built} of 864 circles built");
    }

    /// **A torus's parallel crosses a meridian's plane twice**: a parallel
    /// of the outer equator crosses the meridian plane at azimuth `0` at
    /// `±x`, the root at `+x` on the meridian's own half-plane and the one
    /// at `−x` on its mirror. A parallel arc short of the plane meets it
    /// nowhere, and the meridian's own circle lies in it.
    #[test]
    fn a_torus_parallel_crosses_a_meridians_plane_twice() {
        let torus = torus();
        let meridian = SurfaceCurve::meridian(&on(&torus), Point2::new(0.0, 0.3), true).unwrap();
        let parallel =
            SurfaceCurve::parallel(&on(&torus), Point2::new(FRAC_PI_2, 0.0), true).unwrap();
        let carrier = parallel.carrier();
        let CoSurface::Roots(roots) = OnSurface::edge(key(), &carrier, (-1.0, 2.0 * PI - 1.0))
            .across(&meridian, b())
            .unwrap()
        else {
            unreachable!("a parallel crosses a meridian's plane")
        };
        assert_eq!(roots.len(), 2);
        let mut sides: Vec<(f64, Sign)> = roots
            .iter()
            .map(|m| {
                let p = m.place.point();
                (p.x, meridian.section_of(p, None, ROW, b()).unwrap())
            })
            .collect();
        sides.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!((sides[0].0 + 6.5).abs() < 1e-12 && (sides[1].0 - 6.5).abs() < 1e-12);
        assert_eq!((sides[0].1, sides[1].1), (Sign::Negative, Sign::Positive));
        let short = OnSurface::edge(key(), &carrier, (0.2, 1.0))
            .across(&meridian, b())
            .unwrap();
        assert!(
            matches!(short, CoSurface::Roots(ref r) if r.is_empty()),
            "{short:?}"
        );
        let own = meridian.carrier();
        let in_plane = OnSurface::edge(key(), &own, (0.0, 1.0))
            .across(&meridian, b())
            .unwrap();
        assert!(matches!(in_plane, CoSurface::InPlane), "{in_plane:?}");
    }

    /// **An edge of a face on another record is not read**: a parallel
    /// charted from one record against an arc of a face on another
    /// refuses as off its record, whatever the geometry says; on its own
    /// record the same pair reads its crossings.
    #[test]
    fn an_edge_on_another_record_refuses() {
        let mut keys = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
        let (mine, other) = (keys.insert(()), keys.insert(()));
        let torus = torus();
        let meridian =
            SurfaceCurve::meridian(&Charted::record(mine, &torus), Point2::new(0.0, 0.3), true)
                .unwrap();
        let parallel = SurfaceCurve::parallel(
            &Charted::record(mine, &torus),
            Point2::new(FRAC_PI_2, 0.0),
            true,
        )
        .unwrap();
        let carrier = parallel.carrier();
        let span = (-1.0, 2.0 * PI - 1.0);
        assert!(matches!(
            OnSurface::edge(other, &carrier, span)
                .across(&meridian, b())
                .unwrap_err(),
            AcrossRefusal::OffRecord { edge, curve } if edge == other && curve == mine
        ));
        assert!(matches!(
            OnSurface::edge(mine, &carrier, span).across(&meridian, b()),
            Ok(CoSurface::Roots(ref roots)) if roots.len() == 2
        ));
        // The table's reading, the parallel across the meridian edge's
        // plane, is refused alike: no reading of the pair skips the check.
        let edge = meridian.carrier();
        let whole = || ((0.0, 2.0 * PI), true);
        assert!(matches!(
            OnSurface::edge(other, &edge, (-1.0, 1.0))
                .meet(&parallel, whole, ROW, b())
                .unwrap_err(),
            MeetRefusal::OffRecord { edge, curve } if edge == other && curve == mine
        ));
        assert!(matches!(
            OnSurface::edge(mine, &edge, (-1.0, 1.0)).meet(&parallel, whole, ROW, b()),
            Ok(Met::Meets(ref meets)) if meets.len() == 1
        ));
    }

    /// The torus's crest probe: `v = π/2 − d`, `d` from `1e-1` to `1e-6`.
    const CREST: [f64; 6] = [1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6];

    /// One meeting, at `want`, inside the edge's span.
    fn lands_once(label: &str, got: Result<Met<f64>, MeetRefusal<f64>>, want: Point3<f64>) {
        let Ok(Met::Meets(meets)) = got else {
            panic!("{label}: {got:?}");
        };
        assert_eq!(meets.len(), 1, "{label}: {meets:?}");
        let m = meets[0];
        assert!(
            matches!(m.on_edge, super::OnEdge::Inside { .. }),
            "{label}: {m:?}"
        );
        assert!(
            (m.at.into_parts().0 - want).norm() < 1e-9,
            "{label}: {m:?}, want {want:?}"
        );
    }

    /// **A point is placed on an edge only where no end of it is in the
    /// point's reach**, however long that is: about a unit circle, a point
    /// `round` from the end of an arc and from the end of the arc's
    /// complement, on the circle and a tenth inside it. A reach that holds
    /// the end refuses the place, and a tenth of it does not.
    ///
    /// Mutants: the reach's turn without its `π`; with half of it.
    #[test]
    fn a_point_whose_reach_holds_an_edges_end_has_no_place() {
        let circle = Curve3::circle(Point3::origin(), z(), geom_core::Size::fixture(1.0), x());
        let end = circle.eval(0.0);
        for round in [0.1_f64, 1.0, 2.0, 2.5, 3.0] {
            for radius in [1.0, 0.9] {
                let y = Point3::origin() + (circle.eval(-round) - Point3::origin()) * radius;
                let reach = (y - end).norm() * (1.0 + 1e-6);
                for (span, inside) in [((-6.0, 0.0), true), ((0.0, 0.2), false)] {
                    let edge = OnSurface::edge(key(), &circle, span);
                    let what = format!("{round} round at {radius}, on {span:?}");
                    let held = edge.place(y, Some(reach), b());
                    assert!(
                        matches!(held, Err(MeetRefusal::Place(_))),
                        "{what}: {held:?}"
                    );
                    let clear = edge.place(y, Some(0.1 * reach), b()).unwrap();
                    assert_eq!(clear.is_some(), inside, "{what}: {clear:?}");
                }
            }
        }
    }

    /// **A reach is taken from the end's clearance in metres, as the
    /// clearance is**: on a circle of radius 3, a point 150 nm round from the
    /// end of an arc, whose reach of 45 nm moves its turn by up to π times
    /// that and leaves less than the band. Red where the reach's turn is not
    /// metered, a third of its length here.
    #[test]
    fn a_reach_is_metered_as_its_edges_clearance_is() {
        let circle = Curve3::circle(Point3::origin(), z(), geom_core::Size::fixture(3.0), x());
        let edge = OnSurface::edge(key(), &circle, (-6.0, 0.0));
        let place = |reach| {
            let band = Band::new(1e-9, 1e-8).unwrap();
            edge.place(circle.eval(-5e-8), Some(reach), band)
        };
        assert!(matches!(place(4.5e-8), Err(MeetRefusal::Place(_))));
        assert!(matches!(place(1e-8), Ok(Some(_))));
    }

    /// **A point in band of an edge's end for its reach is refused, and not
    /// finally** (E6): over a box, a point 50 nm round a unit circle from
    /// the end of an arc, whose reach of 13 nm moves its turn by up to π
    /// times that, into the band. A smaller box has a smaller reach. Red
    /// where the reach is entered as a value.
    #[test]
    fn a_point_in_band_of_an_edges_end_for_its_reach_is_not_final() {
        use geom_core::Interval;
        let iv = <Interval as geom_core::Real>::from_f64;
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(iv(1.0)),
            Vec3::unit_x(),
        );
        let edge = OnSurface::edge(key(), &circle, (iv(-6.0), iv(0.0)));
        let y = circle.eval(iv(-5e-8));
        assert!(matches!(edge.place(y, None, b()), Ok(Some(_))));
        let got = edge.place(y, Some(iv(1.3e-8)), Band::new(1e-9, 1e-8).unwrap());
        assert!(
            matches!(&got, Err(MeetRefusal::Place(d)) if d.in_band() && !d.terminal_sliver),
            "{got:?}"
        );
    }

    /// **A meeting past the edge's span is none** ([`OnSurface::meet`]'s
    /// placement): a parallel leg read across a meridian edge's plane
    /// meets the meridian's circle at its tube angle, which lands inside
    /// one span of the edge and past another.
    #[test]
    fn a_meeting_past_the_edges_span_is_none() {
        let (big, minor, v) = (5.0, 1.5, 0.7);
        let torus = torus();
        let on = on(&torus);
        let meridian = SurfaceCurve::meridian(&on, Point2::new(0.0, 0.0), true).unwrap();
        let edge = meridian.carrier();
        let parallel = SurfaceCurve::parallel(&on, Point2::new(0.0, v), true).unwrap();
        let whole = || ((-PI, PI), true);
        lands_once(
            "a span holding the meeting",
            OnSurface::edge(key(), &edge, (0.5, 1.0)).meet(&parallel, whole, ROW, b()),
            Point3::new(big + minor * v.cos(), 0.0, minor * v.sin()),
        );
        let past = OnSurface::edge(key(), &edge, (1.0, 2.5)).meet(&parallel, whole, ROW, b());
        assert!(
            matches!(past, Ok(Met::Meets(ref m)) if m.is_empty()),
            "a span past the meeting: {past:?}"
        );
    }

    /// **An edge off its face is met where its foot meets the parallel, or
    /// within the meeting's reach of there** ([`SurfaceCurve::square`]), on
    /// a torus, a cone and a sphere and either way off: a straight spline
    /// edge `m` off the face, oblique to the leg, its point over the leg
    /// known in closed form. The parallel's own plane meets the edge
    /// `m·|rise/run|/0.6` along it from there, `0.6` the edge's sine to the
    /// leg. Where that plane stands for the face's normals the reach holds
    /// it, and elsewhere the edge is met at the foot.
    #[test]
    fn an_edge_off_its_face_meets_a_parallel_at_its_foot_or_within_reach() {
        let stand = 0.9e-9;
        let mut legs = Vec::new();
        for v in [1e-3, 0.1, 0.2, 0.9, FRAC_PI_2 - 1e-2] {
            for v in [v, PI - v, -v, v - PI] {
                let torus = torus();
                let leg = SurfaceCurve::parallel(&on(&torus), Point2::new(0.0, v), true);
                let (sin, cos) = v.sin_cos();
                legs.push(("a torus", v, leg, torus.eval(0.0, v), (sin, cos)));
            }
        }
        for a in [0.05, 0.1, 0.2, 0.9, 1.5] {
            let cone = geom::Surface::Cone(geom::Cone::at_apex(
                Frame::new(Point3::origin(), z(), x()),
                geom::ConeSlope::fixture_half_angle(a),
            ));
            let (sin, cos) = f64::sin_cos(a);
            for v in [1.0, -1.0] {
                let leg = SurfaceCurve::parallel(&on(&cone), Point2::new(0.0, v), true);
                legs.push(("a cone", a * v, leg, cone.eval(0.0, v), (-sin * v, cos * v)));
            }
        }
        for lat in [0.05, -0.1, 0.2, 0.9, -1.5] {
            let sphere = geom::Surface::Sphere {
                frame: Frame::new(Point3::origin(), z(), x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            };
            let (pole, through) = (Point2::new(0.0, FRAC_PI_2), Point2::new(0.0, lat));
            let leg = SurfaceCurve::about(&on(&sphere), pole, through, true);
            legs.push(("a sphere", lat, leg, sphere.eval(0.0, lat), lat.sin_cos()));
        }
        for (what, at, leg, foot, (rise, run)) in legs {
            let leg = leg.unwrap();
            for off in [stand, -stand] {
                let what = format!("{what} at {at}, {off:e} off");
                let over = foot + Vec3::new(run, 0.0, rise) * off;
                let along = Vec3::new(-0.6 * rise, 0.8, 0.6 * run);
                let spline = geom::NurbsCurve3::new(
                    geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                    vec![over - along * 0.01, over + along * 0.015],
                    vec![1.0; 2],
                );
                let edge = Curve3::Nurbs(std::sync::Arc::new(spline.unwrap()));
                let met = OnSurface::edge(key(), &edge, (0.0, 1.0)).meet(
                    &leg,
                    || ((-PI, PI), true),
                    ROW,
                    b(),
                );
                let Ok(Met::Meets(meets)) = met else {
                    panic!("{what}: {met:?}")
                };
                let [m] = meets[..] else {
                    panic!("{what}: {meets:?}")
                };
                let (point, reach) = m.at.into_parts();
                let miss = (point - over).norm();
                let reach = reach.map_or(0.0, MeetingReach::in_space);
                let level = run.abs() > 8.0 * rise.abs();
                let most = if level { reach } else { 0.0 } + 1e-12;
                assert!(
                    matches!(m.side, MeetSide::Own) && miss < most && reach < stand,
                    "{what}: {miss:e} from the foot, {m:?}"
                );
            }
        }
    }

    /// **The reach of a crossing of a parallel's plane holds the foot's
    /// crossing up to where the foot only touches the parallel**
    /// ([`Square::reach`]): a circle edge under a slender cone, tilted so
    /// that it passes the leg's plane by a little more than the band and
    /// its foot passes the leg by a twenty-fifth of that. The foot crosses
    /// `5/3` as far along the edge as where the edge runs on straight, so
    /// a reach that holds what the plane leaves once, and not twice,
    /// misses it.
    #[test]
    fn a_reach_holds_the_foots_crossing_up_to_the_touch() {
        let half_angle = 0.124_f64.atan();
        let (sin, cos) = half_angle.sin_cos();
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            Frame::new(Point3::origin(), z(), x()),
            geom::ConeSlope::fixture(0.124_f64),
        ));
        let leg = SurfaceCurve::parallel(&on(&cone), Point2::new(0.0, 1.0), true).unwrap();
        // The edge's top over the leg's plane, and how far under the cone it
        // is there: its foot meets the leg where the edge is `stand·sin`
        // over the plane.
        let top = 1.02 * b().escalate();
        let stand = 0.96 * top / sin;
        let tilt = 1e-3_f64;
        let height = cos + top;
        let out = (height * sin - stand) / cos;
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, height - out * tilt.tan()),
            Vec3::new(-tilt.sin(), 0.0, tilt.cos()),
            geom_core::Size::fixture(out / tilt.cos()),
            Vec3::new(tilt.cos(), 0.0, tilt.sin()),
        );
        let slant = |t: f64| {
            let p = circle.eval(t);
            p.x.hypot(p.y) * sin + p.z * cos - 1.0
        };
        let met =
            OnSurface::edge(key(), &circle, (-1.0, 1.0)).meet(&leg, || ((-PI, PI), true), ROW, b());
        let Ok(Met::Meets(meets)) = met else {
            panic!("{met:?}")
        };
        assert_eq!(meets.len(), 2, "{meets:?}");
        for m in meets {
            let OnEdge::Inside { t } = m.on_edge else {
                panic!("{m:?}")
            };
            let (mut inside, mut outside) = (0.0, t);
            assert!(slant(inside) > 0.0 && slant(outside) < 0.0);
            for _ in 0..60 {
                let mid = 0.5 * (inside + outside);
                if slant(mid) > 0.0 {
                    inside = mid
                } else {
                    outside = mid
                }
            }
            let (point, reach) = m.at.into_parts();
            let reach = reach.map_or(0.0, MeetingReach::in_space);
            let from = (circle.eval(inside) - point).norm();
            assert!(
                from < reach && from > 0.75 * reach,
                "the foot crosses {from:e} from the root, whose reach is {reach:e}"
            );
        }
    }

    /// **The crest probe** ([`direction`]'s torus rows): a parallel leg
    /// near the tube's crest, whose plane is all but tangent to the torus
    /// along the leg, lands once on a meridian edge and once on an oval,
    /// read across the edge's plane; and a meridian leg lands once on a
    /// parallel edge there, the edge read across the meridian's plane.
    /// Read the other way, each pair crosses a plane all but tangent to
    /// the torus at the meeting, which the band cannot read.
    #[test]
    fn the_crest_probe_lands_at_every_depth() {
        let (big, minor) = (5.0, 1.5);
        let torus = torus();
        let on = on(&torus);
        let oval_offset = 2.0;
        let oval = Curve3::spiric(
            Point3::origin(),
            z(),
            x(),
            geom::RingTorus::fixture(big, minor, geom_core::Tol::witness()),
            oval_offset,
            b(),
        )
        .unwrap();
        // The meridian edge at azimuth 0, its parameter counted from the
        // outer equator.
        let meridian = SurfaceCurve::meridian(&on, Point2::new(0.0, 0.0), true).unwrap();
        let meridian_edge = meridian.carrier();
        for d in CREST {
            let v = FRAC_PI_2 - d;
            let (rho, h) = (big + minor * v.cos(), minor * v.sin());
            let parallel = SurfaceCurve::parallel(&on, Point2::new(0.0, v), true).unwrap();
            let whole = || ((-PI, PI), true);
            lands_once(
                &format!("d {d}: a parallel on a meridian"),
                OnSurface::edge(key(), &meridian_edge, (-0.5, 2.5)).meet(
                    &parallel,
                    whole,
                    ROW,
                    b(),
                ),
                Point3::new(rho, 0.0, h),
            );
            lands_once(
                &format!("d {d}: a parallel on an oval"),
                OnSurface::edge(key(), &oval, (-0.5, 2.5)).meet(&parallel, whole, ROW, b()),
                Point3::new(
                    oval_offset,
                    (rho * rho - oval_offset * oval_offset).sqrt(),
                    h,
                ),
            );
            let edge = parallel.carrier();
            lands_once(
                &format!("d {d}: a meridian on a parallel"),
                OnSurface::edge(key(), &edge, (-1.0, 1.0)).meet(&meridian, whole, ROW, b()),
                Point3::new(rho, 0.0, h),
            );
        }
    }

    #[test]
    fn a_turned_record_is_the_same_surface_on_another_chart() {
        let torus = torus();
        let turned = Charted::record(key(), &torus).turned(Vec3::new(0.0, 1.0, 0.0));
        let geom::Surface::Torus {
            frame: carrier_frame,
            ..
        } = *turned.surface()
        else {
            unreachable!()
        };
        let u_ref = carrier_frame.u_ref();
        assert_eq!((u_ref.x, u_ref.y, u_ref.z), (0.0, 1.0, 0.0));
        // A point of the turned chart lies on the record's surface.
        let w = turned.surface().eval(0.4, 0.9) - Point3::origin();
        let rho = (w.x * w.x + w.y * w.y).sqrt();
        assert!(
            ((rho - 5.0).powi(2) + w.z * w.z - 1.5 * 1.5).abs() < 1e-12,
            "{w:?}"
        );
        assert_eq!(turned.key(), key());
    }

    /// **A plane's line crosses a circle of the plane where the circle
    /// crosses the line's square plane**: the `u`-line along `x` through
    /// the origin meets the unit circle about `(0, 0.5)` at `x = ±√0.75`,
    /// both on the line's one section; a circle clear of the line meets
    /// it nowhere, and one tangent to it touches.
    #[test]
    fn a_planes_line_crosses_a_circle_of_the_plane_twice() {
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), z(), x()),
        };
        let line = SurfaceCurve::u_line(&on(&plane), Point2::new(0.0, 0.0)).unwrap();
        let circle = |cy: f64| {
            geom::Curve3::circle(
                Point3::new(0.0, cy, 0.0),
                z(),
                geom_core::Size::fixture(1.0),
                x(),
            )
        };
        let near = circle(0.5);
        let CoSurface::Roots(roots) = OnSurface::edge(key(), &near, (-PI, PI))
            .across(&line, b())
            .unwrap()
        else {
            unreachable!("a circle through the line crosses its plane")
        };
        let mut xs: Vec<f64> = roots.iter().map(|m| m.place.point().x).collect();
        xs.sort_by(f64::total_cmp);
        assert_eq!(xs.len(), 2);
        assert!((xs[0] + 0.75f64.sqrt()).abs() < 1e-12 && (xs[1] - 0.75f64.sqrt()).abs() < 1e-12);
        for m in &roots {
            assert_eq!(
                line.section_of(m.place.point(), None, ROW, b()).unwrap(),
                Sign::Positive
            );
        }
        let clear = circle(2.0);
        let apart = OnSurface::edge(key(), &clear, (-PI, PI))
            .across(&line, b())
            .unwrap();
        assert!(
            matches!(apart, CoSurface::Roots(ref r) if r.is_empty()),
            "{apart:?}"
        );
        let tangent = circle(1.0);
        let touch = OnSurface::edge(key(), &tangent, (-PI, PI))
            .across(&line, b())
            .unwrap();
        assert!(matches!(touch, CoSurface::Touch(_)), "{touch:?}");
    }

    /// **An edge's plane is its carrier's as stored** ([`OnSurface::plane`]):
    /// a circle edge a megametre out, on frames whose axes are unit as
    /// stored, hands its plane over bit for bit. An ulp of tilt moves
    /// the plane by `1e-10` across a megametre, past the zero band at
    /// ε `1e-12`.
    #[test]
    fn an_edges_plane_is_its_carriers_frame_as_stored() {
        let mut moved = 0;
        for i in 0..64 {
            let t = f64::from(i) * 0.37;
            let axis = Vec3::new(t.cos() * 0.6, t.sin() * 0.6, 0.8 - 0.01 * t);
            let frame = Frame::new(
                Point3::new(1e6 + t, -2e6 + 3.0 * t, 5e5),
                axis,
                Vec3::new(-axis.y, axis.x, 0.0),
            );
            let carrier = Curve3::Circle(Circle::new(frame, geom_core::Size::fixture(2.0)));
            let plane = OnSurface::edge(key(), &carrier, (0.0, 1.0))
                .plane()
                .unwrap();
            let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
            assert_eq!(
                bits(plane.axis()),
                bits(frame.axis()),
                "frame {i}: the axis"
            );
            assert_eq!(
                bits(plane.origin() - Point3::origin()),
                bits(frame.origin() - Point3::origin()),
                "frame {i}: the origin"
            );
            if bits(frame.axis() / frame.axis().norm()) != bits(frame.axis()) {
                moved += 1;
            }
        }
        // The witness the row guards against: a division moves some axes.
        assert!(moved > 0, "no stored axis moves when divided by its length");
    }
}
