//! **The v1 measurement primitives** (ERROR-DESIGN E3, CONTACT-DESIGN
//! C5): closed forms over the carriers the referenced entities sit on.
//!
//! # The scope, stated honestly
//!
//! Every arm below is a CLOSED FORM with its lever named. There is no
//! general point-set distance here and no sampling: a carrier pair
//! this table has no row for refuses typed
//! ([`MeasureUnsupported`]) naming the pair class, and the general
//! pair arrives with the clearance machinery, not by silently
//! degrading to the nearest arm that compiles.
//!
//! | primitive | pair | closed form | lever |
//! |-----------|------|-------------|-------|
//! | `distance` | vertex x vertex | `‖p_b − p_a‖` | none — an exact norm |
//! | `distance` | vertex x plane face | `\|(p − o)·n̂\|` | none — a metre projection on a unit normal |
//! | `distance` | plane face x plane face | `gap`'s, without its sign | `gap`'s |
//! | `distance` | point (a vertex or a point pose) x point or plane pose | `‖q − p‖`, `\|(p − o)·n̂\|` | none |
//! | `offset` | point (a vertex or a point pose), from an axis pose | the point's distance from the line | none |
//! | `offset` | the stretch of an axis beside a part, from an axis pose | the distance of the stretch's middle from the line ([`offset_of_projection`]) | how far the two ends of the stretch can run apart off the line |
//! | `min distance` | axis pose x axis pose | their separation where parallel, else their common perpendicular's length ([`lines_pass`]) | `geom_brep::PoseRead::AxesParallel` at the session box, and how far off the lines pass closest |
//! | `min distance` | point x axis pose, either seat | the point's distance from the line | none |
//! | `angle` | plane face x plane face | `atan2(‖n̂_a × n̂_b‖, n̂_a·n̂_b)` | none — a ratio of unit quantities |
//! | `angle` | line edge x line edge | `atan2(‖d̂_a × d̂_b‖, d̂_a·d̂_b)` | none |
//! | `gap` | plane face x plane face | the mean height of the inner face's points off the outer's plane (SIGNED), along the outer face's OUTWARD normal (S10 sense folded, not the chart normal) ([`face_gap`]) | `geom_brep::PoseRead::PlanesParallel`, the spread of those heights |
//! | `gap` | sphere face x sphere face | the inner's touching point, `d = ‖Δc‖` (below) | `geom_brep::PoseRead::RoundSide`, `geom_brep::PoseRead::RoundLarger` |
//! | `gap` | cylinder face x cylinder face | the inner's touching point, `d` the axes' separation (below) | `geom_brep::PoseRead::AxesParallel`, `geom_brep::PoseRead::RoundSide`, `geom_brep::PoseRead::RoundLarger` |
//! | `gap` | plane face x sphere or cylinder face, either seat | `h ∓ r`, `h` the centre's or axis's offset along the plane's outward normal | `geom_brep::PoseRead::RoundSide`; `geom_brep::PoseRead::AxisAlongPlane` for a cylinder |
//! | `gap` | vertex x plane, sphere or cylinder face, either seat | the vertex's signed offset from the face's carrier, positive away from its material | none |
//! | `gap` | line edge x plane face, either seat | the lower end's offset `min((e − o)·ŵ)` | none |
//! | `gap` | line edge x sphere or cylinder face, either seat | the edge's lowest offset from the carrier, `±(d − r)` at the least of `d` along it or an end | none |
//! | `gap` | line edge x vertex, either seat | the vertex's offset from the edge's link (below) | `topo::link`'s door |
//! | `gap` | line edge x line edge | the inner's lowest offset from the outer's link | `topo::link`'s door |
//! | `gap` | plane pose (a split's tool; a frame as its xy plane) x point, either seat | the point's signed offset along the plane's normal | none |
//! | `gap` | vertex x vertex | the inner's offset from the outer's link | `topo::link`'s door |
//! | `diameter` | one cylinder or sphere face, or one circular edge, whole or a part of its turn | `2r`, `r` the carrier's own radius | none |
//!
//! A face pair reads the inner carrier's point that touches the outer
//! at a tangency, along the outer's outward normal. Which point that is
//! is the configuration the two meet in, decided from the values at
//! `geom_brep::PoseRead::RoundSide` (and, for two nested round carriers, which is the
//! larger at `geom_brep::PoseRead::RoundLarger`): two round carriers apart or nested, by
//! whether the smaller one's centre or axis lies inside the larger, and
//! a round carrier against a plane by which side of it the centre or
//! axis lies. At every tangency the margin is a radius, so a touch
//! never lands in band. The roles stay authored: the decision reads the
//! configuration, never which face is the socket. The configuration is
//! one reading of the pair, `geom_brep::carrier_pose`, and so is which
//! way the two faces' materials face, which the at-rest check's quieting
//! rule reads off the same pose ([`pose`]).
//!
//! A vertex's or an edge's material is its link ([`topo::Link`]): the
//! cone its faces bound at the point, convex, concave or a saddle alike.
//! A point's offset from it is its signed distance from the cone's
//! boundary, negative inside ([`topo::Link::offset`]), and an edge's its
//! lowest along it ([`topo::Link::lowest_on`]). A sphere's or a
//! cylinder's material is its carrier's side ([`topo::Round`]), and the
//! census reads the same carrier at a touch inside such a face. An edge
//! or a vertex beside a curved face has no link yet and refuses, and so
//! does a vertex of a planar face with a curved edge; a line edge of such
//! a face reads it as the disc its other edges clear
//! (`topo::link`'s cleared sector).
//!
//! Everything else — a cone, a torus, a NURBS patch, a curved edge, a
//! whole body, and every mixed pair not listed — refuses.
//!
//! A clearance is not in that table either: it is no measurement but a
//! requirement, decided by the E7 sweep at its bounds
//! ([`crate::Claim::Clearance`]).
//!
//! # Which trileans this module consumes
//!
//! The pose's decisions (`geom_brep::carrier_pose`), among them its two
//! parallelisms: `geom_brep::PoseRead::PlanesParallel` (the greatest height
//! of the inner face's points off the outer's plane less the least) and
//! `geom_brep::PoseRead::AxesParallel` (`Margin::levered(‖â_a × â_b‖, arm)`,
//! the sine of the axes' disagreement priced at a lever arm). A vertex's
//! or an edge's material decides through the link's own door, every
//! sign a point's distance from a plane (`topo::link`'s module docs). A
//! measure whose decision escalates refuses typed rather than
//! reporting a number whose meaning depends on an undecided fact.
//!
//! **Two plane faces are read over the inner one alone** (ERROR-DESIGN
//! E3): the outer is carried on as its whole plane, and the inner is read
//! as it ends. So neither the number nor the verdict turns on where either
//! plane is stored, on how the inner face's boundary is cut into edges, or
//! on how large the outer face is.
//!
//! **The arm of a round face's axis is an UPPER BOUND ON THE EXTENT of
//! the two operands together, with no floor**: the faces'
//! own reaches plus the separation of their reference points, which
//! contains their union. A parallelism verdict is consumed as "the
//! separation is constant ACROSS THESE FACES", and that is the length
//! the tilt has to be priced over — so the margin is scale-aware, a
//! sub-millimetre part is not measured against a metre it does not
//! span, and no absolute constant appears anywhere. See [`arm`] for the
//! bound, for why over-refusal is the safe direction, and for why a
//! carrier with no extent is refused structurally rather than floored.
//!
//! The C5 sign convention is binding and lives in exactly one place:
//! [`gap`]. `g = 0` is a touch for every pair of cells. Over an OPPOSED
//! pair, each face facing the other's material, `g > 0` is clearance and
//! `g < 0` interference. Over an ALIGNED pair, both facing one way (a
//! flush pair, an aligned tangency, two rods nested), the sign says
//! which face stands outside the other, positive where the inner stands
//! out of the outer's material: no clearance and no interference.

use crate::Said;
use crate::say;
use geom::{Curve3, Surface};
use geom_brep::OutwardNormal;
use geom_core::{Band, Decide, Point3, UnitVec3};
use topo::{Body, Link, LinkRefusal, TouchUnread};

use super::Seat;

use crate::names::{EntityKey, EntityRef};

/// A measure this unit has no closed form for, named by what it was
/// asked about (E3's honest refusal, never a guess).
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py`'s disposition row cites this): each
/// arm ends on the one recourse of its verb, and its fields are words the
/// sentence already says. The falsifier is a Python caller that must
/// branch on a pair against a diameter; when the façade carries it, delete
/// this paragraph and the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureUnsupported {
    /// A measure between two carriers with no row for the pair.
    ///
    /// The pair CLASS is what the message carries — "a cone and a plane",
    /// not two arena keys — because that is the fact a reader can act on:
    /// the general pair is the clearance machinery's, and no rewording of
    /// the reference changes it.
    Pair {
        /// Which primitive was asked.
        verb: &'static str,
        /// The first operand's carrier class.
        a: &'static str,
        /// The second operand's carrier class.
        b: &'static str,
    },
    /// The diameter of a cell that is not round.
    Diameter {
        /// The cell's carrier class.
        of: &'static str,
    },
}

impl core::fmt::Display for MeasureUnsupported {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let recourse = crate::sentence::Recourse(self.recourse());
        match self {
            Self::Pair { verb, a, b } => {
                let article = crate::sentence::article(verb);
                write!(
                    f,
                    "{article} {verb} cannot be measured between {a} and {b}. {recourse}"
                )
            }
            Self::Diameter { of } => write!(f, "{of} has no diameter. {recourse}"),
        }
    }
}

impl MeasureUnsupported {
    /// What to do instead, by the measure asked: what a `diameter` reads,
    /// the measures that read an axis, which a `distance` does not, the
    /// pairs an `angle` reads, the `gap` that reads a pair a
    /// `distance` does not, or a clearance, which reads any two faces.
    fn recourse(&self) -> &'static str {
        use crate::measure::PairMeasure as P;
        match *self {
            Self::Diameter { .. } => {
                "pick a round face, of a cylinder or a sphere, or a circular edge"
            }
            Self::Pair {
                verb,
                a: CYLINDER_FACE,
                b: CYLINDER_FACE,
            } if verb == P::Distance.verb() => {
                "ask for a gap, which reads the two walls, or write `offset(project(wall, onto \
                 its axis), from the other axis)`, which reads their axes"
            }
            Self::Pair {
                verb,
                a: CYLINDER_FACE,
                b: VERTEX,
            }
            | Self::Pair {
                verb,
                a: VERTEX,
                b: CYLINDER_FACE,
            } if verb == P::Distance.verb() => {
                "ask for a gap, which reads the wall, or write `offset(vertex, from axis)`, \
                 which reads its axis"
            }
            Self::Pair {
                verb,
                a: CYLINDER_FACE | AXIS,
                b: CYLINDER_FACE | AXIS | VERTEX | POINT,
            }
            | Self::Pair {
                verb,
                a: VERTEX | POINT,
                b: AXIS,
            } if verb == P::Distance.verb() => crate::measure::READ_AN_AXIS_BY,
            Self::Pair { verb, .. } if verb == P::MinDistance.verb() => {
                "ask for a distance, or pick an axis and a point, or two axes"
            }
            Self::Pair { verb, .. } if verb == P::Angle.verb() => {
                "pick two flat faces, or two straight edges"
            }
            Self::Pair { verb, a, b } if verb == P::Distance.verb() && a_gap_reads(a, b) => {
                "ask for a gap, which reads such a pair, or pick another pair"
            }
            Self::Pair { .. } => "pick another pair, or require a clearance between two faces",
        }
    }
}

/// The class of a planar face's carrier.
const PLANE_FACE: &str = "a plane face";
/// The class of a cylindrical face's carrier.
const CYLINDER_FACE: &str = "a cylinder face";
/// The class of a spherical face's carrier.
const SPHERE_FACE: &str = "a sphere face";
/// The class of a vertex's position.
const VERTEX: &str = "a vertex";
/// The class of a point pose.
const POINT: &str = "a point";
/// The class of an axis pose.
const AXIS: &str = "an axis";
/// The class of a part's stretch of an axis, in a refusal's sentence.
const STRETCH: &str = "the stretch of an axis beside a part";
/// The class of a straight edge's carrier.
const LINE_EDGE: &str = "a line edge";

/// **Whether [`gap`]'s table has a row for two carriers of these
/// classes**: every pair of a flat face, a cylinder, a sphere, a vertex
/// and a straight edge, but a sphere with a cylinder.
fn a_gap_reads(a: &str, b: &str) -> bool {
    let read = |class| [PLANE_FACE, CYLINDER_FACE, SPHERE_FACE, VERTEX, LINE_EDGE].contains(&class);
    let ball_and_rod = [(SPHERE_FACE, CYLINDER_FACE), (CYLINDER_FACE, SPHERE_FACE)];
    read(a) && read(b) && !ball_and_rod.contains(&(a, b))
}

/// **What a measure that reads parallel carriers needs of two of these
/// classes, what these are instead, and what to pick**: a
/// [`PrimitiveRefusal::NotParallel`]'s sentence, for a person who picked
/// the two. `swapped` where the other order reads them.
pub(super) fn needs_parallel(a: &str, b: &str, swapped: bool) -> [&'static str; 3] {
    const AT_AN_ANGLE: &str = "and these are at an angle";
    if swapped {
        return [
            "two faces that are parallel over the second one",
            "and these are only over the first",
            OTHER_ORDER,
        ];
    }
    match (a, b) {
        (CYLINDER_FACE, CYLINDER_FACE) => [
            "two round faces whose axes are parallel",
            AT_AN_ANGLE,
            "pick two whose axes are parallel",
        ],
        (CYLINDER_FACE, _) | (_, CYLINDER_FACE) => [
            "a round face whose axis runs along the flat one",
            AT_AN_ANGLE,
            "pick two that run along each other",
        ],
        (STRETCH, _) => [
            "two axes that are parallel along the whole part",
            AT_AN_ANGLE,
            "project a shorter part, or ask for the `min distance` of the two axes",
        ],
        (LINE_EDGE, _) | (_, LINE_EDGE) => [
            "a straight edge that runs along the plane",
            AT_AN_ANGLE,
            "pick two that run along each other",
        ],
        _ => [
            "two parallel faces",
            "and these are not",
            "pick two that are parallel",
        ],
    }
}

/// What to do where two flat faces read over the first one's points and not
/// over the second's.
pub(super) const OTHER_ORDER: &str = "name the two in the other order";

impl core::error::Error for MeasureUnsupported {}

/// A referenced entity, resolved to the carrier the closed forms read.
///
/// This is a VALUE read of stored geometry — `topo::readback`'s rule 1
/// verbatim: nothing here decides what kind of carrier something is,
/// it reports what the body stores. The decisions happen in the arms
/// below, at named funnel predicates.
#[derive(Debug, Clone)]
pub(crate) enum Carrier<'b, T: geom_core::Real> {
    /// A vertex's stored position, and where the material around it is
    /// read.
    Point {
        /// The position.
        at: Point3<T>,
        /// The vertex, its link read when an arm asks.
        cell: CellOf<'b, T>,
    },
    /// A planar face's carrier: a point on it, its chart normal, and
    /// the face's OUTWARD normal with the S10 sense folded in.
    ///
    /// Both are carried because the two questions really are
    /// different, and each door picks the one it means. `angle` reads
    /// the CHART normal: it reports the angle between two carriers,
    /// and `topo::readback` states the rule that a chart direction is
    /// not silently sense-corrected. `gap` reads `outward`: C5's gap
    /// is a MATERIAL separation, positive toward separation, and a
    /// material question needs the material side — the same reason
    /// `carrier_eq`'s plane arm folds sense before deciding.
    Plane {
        /// A point on the plane.
        origin: Point3<T>,
        /// The chart normal, uncorrected.
        normal: UnitVec3<T>,
        /// The face's outward normal: `normal` when the face's
        /// material side agrees with the chart, `-normal` when it is
        /// reversed.
        outward: OutwardNormal<T>,
        /// An UPPER bound on the distance from `origin` to any point of
        /// the face — the face's own extent, and the lever [`arm`] is
        /// built from ([`reach_of`]).
        reach: T,
        /// The face itself, as a height over another plane reads it.
        face: FlatFace<'b, T>,
    },
    /// A cylindrical face's carrier: its axis line, and the face's reach
    /// from a point on it.
    Cylinder {
        /// The axis: its origin a point on the axis, its direction unit.
        axis: geom::Line<T>,
        /// An UPPER bound on the distance from `axis.origin` to any point of
        /// the face — the face's own extent, and the lever [`arm`] is
        /// built from ([`reach_of`]).
        reach: T,
        /// The face's material, read by its carrier: a pin's or a
        /// bore's, as the face's sense says.
        round: topo::Round<T>,
    },
    /// A spherical face's carrier: its centre, and the face's reach
    /// from it.
    Sphere {
        /// The centre.
        center: Point3<T>,
        /// An UPPER bound on the distance from `center` to any point of
        /// the face ([`reach_of`]): the sphere's radius, the level its
        /// cover lies at about its centre.
        reach: T,
        /// The face's material, read by its carrier: a ball's or a
        /// socket's, as the face's sense says.
        round: topo::Round<T>,
    },
    /// A straight edge's carrier: its unit direction, its two ends in
    /// the edge's own direction, and where the material beside it is
    /// read.
    Line {
        /// The direction.
        dir: UnitVec3<T>,
        /// The edge's two vertices' positions, `None` where one does not
        /// read.
        ends: Option<[Point3<T>; 2]>,
        /// The edge, its link read when an arm asks.
        cell: CellOf<'b, T>,
    },
    /// **A pose a reference reads** (D10 `[assertions.quiet]`): a point,
    /// an axis or a plane, read off a cell or a split's tool.
    Pose {
        /// The pose.
        pose: Pose<T>,
        /// The ends of the stretch of an axis beside the cell it was read
        /// off; `None` for any other pose, and for an axis read off no
        /// cell.
        beside: Option<[Point3<T>; 2]>,
    },
    /// A carrier outside the v1 table, kept as its CLASS so a refusal
    /// can name it.
    Other(&'static str),
}

/// **A plane face's points, as their heights over another plane are
/// read**: where the face ends, and its mean point, both in its body's own
/// coordinates.
#[derive(Debug, Clone)]
pub(crate) struct FlatFace<'b, T: geom_core::Real> {
    /// Where the face's body is read from.
    seat: Seat<'b, T>,
    /// The face's cover: exact along any direction where its edges are
    /// lines and conics, and larger than the face on a spline edge.
    cover: geom::cover::Cover<T>,
    /// The face's area centroid, as an offset from a point of its boundary.
    mean: topo::FaceMean<T>,
}

impl<T: Decide> FlatFace<'_, T> {
    /// The least and the greatest `(p − at)·dir` over the face's points,
    /// `at` its [`topo::FaceMean::at`] and `dir` a vector of the reader's
    /// frame.
    fn range(&self, dir: geom_core::Vec3<T>) -> Result<(T, T), PrimitiveRefusal> {
        let dir = match self.seat.motion() {
            None => dir,
            Some(motion) => motion
                .inverse()
                .map_err(PrimitiveRefusal::Motion)?
                .transform_vec(dir),
        };
        Ok(self.cover.range_along(self.mean.at, dir))
    }

    /// The mean of `(p − from)·dir` over the face's points, `from` and
    /// `dir` of the reader's frame, `dir` a tilt that [`Self::range`] reads
    /// zero over the face. Where the face's area does not read apart from
    /// zero (an enclosure wider than the face, a sliver) it is a number
    /// known only to lie in that range.
    ///
    /// The centroid's place in its body can have no slope: a circle that
    /// stands in for an ellipse gives none for its points. There it is held
    /// still ([`Decide::still_where_unknown`]), and the mean keeps the
    /// tilt's slope and the body's motion. What that leaves out is at most
    /// `|dir|` times the rate the centroid moves at in its body.
    fn mean(&self, from: Point3<T>, dir: geom_core::Vec3<T>) -> Result<T, PrimitiveRefusal> {
        let at = self.mean.at.map(Decide::still_where_unknown);
        let offset = self.mean.offset.map(Decide::still_where_unknown);
        let beyond = self.seat.vec(offset).dot(dir);
        let beyond = if beyond.is_bounded() {
            beyond
        } else {
            let (lo, hi) = self.range(dir)?;
            T::between(lo, hi)
        };
        Ok((self.seat.point(at) - from).dot(dir) + beyond)
    }
}

/// **A pose as the measure reads it**: where it is, by a point on it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Pose<T: geom_core::Real> {
    /// A point.
    Point(Point3<T>),
    /// An axis's line, as the pose value holds it.
    Axis(crate::pose::AxisLine<T>),
    /// The plane through `through` with the unit `normal`, its sense
    /// the side a signed gap reads positive.
    Plane {
        /// A point on the plane.
        through: Point3<T>,
        /// The normal.
        normal: UnitVec3<T>,
    },
}

impl<T: geom_core::Real> Pose<T> {
    /// The pose of `value`: a point, an axis or a plane, and a frame as
    /// the plane it lies in, its xy (a split's tool read through `Xy`);
    /// `None` for a direction, and for a pivot or a flag, which a
    /// measure reads through its axis, point, plane or line.
    pub(crate) fn of(value: &crate::pose::PoseValue<T>) -> Option<Self> {
        use crate::pose::PoseValue as V;
        match value {
            V::Point { position } => Some(Self::Point(*position)),
            V::Axis(line) => Some(Self::Axis(*line)),
            V::Plane { normal, offset } => Some(Self::Plane {
                through: V::plane_foot(*normal, *offset),
                normal: *normal,
            }),
            V::Frame(f) => Some(Self::Plane {
                through: f.origin(),
                normal: f.w(),
            }),
            V::Direction { .. } | V::Pivot { .. } | V::Flag(_) => None,
        }
    }

    /// A point on the pose.
    pub(crate) fn at(&self) -> Point3<T> {
        match *self {
            Self::Axis(line) => line.foot(),
            Self::Point(at) | Self::Plane { through: at, .. } => at,
        }
    }
}

impl<T: geom_core::Real> Carrier<'_, T> {
    /// The carrier's class, for a refusal's prose.
    pub(crate) fn class(&self) -> &'static str {
        match self {
            Self::Point { .. } => VERTEX,
            Self::Plane { .. } => PLANE_FACE,
            Self::Cylinder { .. } => CYLINDER_FACE,
            Self::Sphere { .. } => SPHERE_FACE,
            Self::Line { .. } => LINE_EDGE,
            Self::Pose {
                pose: Pose::Point(_),
                ..
            } => POINT,
            Self::Pose {
                pose: Pose::Axis { .. },
                ..
            } => AXIS,
            Self::Pose {
                pose: Pose::Plane { .. },
                ..
            } => "a plane",
            Self::Other(what) => what,
        }
    }
}

/// **Where a vertex's or a line edge's link is read**: off its body,
/// in the body's own coordinates, and only when an arm of [`gap`] asks,
/// so a `distance` or an `angle` never walks the cell's faces.
#[derive(Debug, Clone, Copy)]
pub(crate) enum CellOf<'b, T: geom_core::Real> {
    /// Vertex `v` of the seat's body.
    Vertex(Seat<'b, T>, topo::entity::VertexKey),
    /// Line edge `e` of the seat's body.
    Edge(Seat<'b, T>, topo::entity::EdgeKey),
}

impl<T: Decide> CellOf<'_, T> {
    /// The seat the cell is read from.
    fn seat(&self) -> &Seat<'_, T> {
        match self {
            Self::Vertex(seat, _) | Self::Edge(seat, _) => seat,
        }
    }

    /// The cell's link, read in its body's own coordinates: at the
    /// vertex, or at the edge's middle (`at`, where the reader is in the
    /// body's own frame).
    fn link(&self, at: Point3<T>, band: Band) -> Result<Link<T>, TouchUnread>
    where
        T: geom_brep::ScalarLanes,
    {
        match self {
            Self::Vertex(seat, v) => Link::at_point(seat.body(), *v, band),
            Self::Edge(seat, e) if seat.motion().is_none() => {
                Link::on_edge(seat.body(), *e, at, band)
            }
            // Read in another frame, the middle is taken off the edge's own
            // ends, a reading within its body, not mapped there and back.
            Self::Edge(seat, e) => {
                let body = seat.body();
                let mid = body
                    .get_edge(*e)
                    .and_then(|edge| {
                        body.half_edge_start_point(edge.he_plus)
                            .zip(body.half_edge_start_point(edge.he_minus))
                    })
                    .map(|(start, end)| start.mid(end))
                    .ok_or(TouchUnread::Corrupt)?;
                Link::on_edge(body, *e, mid, band)
            }
        }
    }
}

/// **Face `k` as a plane**, in the reader's frame: a point on it, its
/// chart normal and its outward normal; `None` where it does not read or
/// is not a plane.
fn plane_of<T: Decide>(
    seat: Seat<'_, T>,
    k: topo::entity::FaceKey,
) -> Option<(Point3<T>, UnitVec3<T>, OutwardNormal<T>)> {
    let face = seat.body().get_face(k)?;
    match seat.surface(seat.body().face_surface(k).ok()?)? {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis_unit());
            Some((
                origin,
                normal,
                OutwardNormal::from_chart(normal.get(), face.sense),
            ))
        }
        _ => None,
    }
}

/// Reads the carrier a resolved entity sits on, out of the body its
/// reference lands in, in the frame its reader computes in: each datum
/// it takes off the body mapped through the seat's motion
/// ([`Seat`]), and each reach, a distance, read in the body's own
/// coordinates about the datum's own point.
///
/// A dangling entity key is a KERNEL BUG, not a document fault: the
/// entity came out of the very table this evaluation emitted for this
/// body. It comes back as [`Carrier::Other`] naming the state rather
/// than as a panic, so the refusal ladder above still gets to say
/// which measurement could not be taken. A torn link inside a live
/// entity (a face's surface, a vertex's point) is not that: it panics in
/// topo's door (`Body::face_surface`, `topo::readback::vertex_point`;
/// D2 row 4).
pub(crate) fn carrier_of<'b, T: geom_brep::ScalarLanes>(
    seat: Seat<'b, T>,
    ent: EntityRef,
    band: Band,
) -> Carrier<'b, T> {
    let body = seat.body();
    match ent.key {
        EntityKey::Body => Carrier::Other("a whole body"),
        EntityKey::Vertex(v) => match topo::readback::vertex_point(body, v) {
            Ok(at) => Carrier::Point {
                at: seat.point(at),
                cell: CellOf::Vertex(seat, v),
            },
            Err(_) => Carrier::Other("an unreadable vertex"),
        },
        EntityKey::Face(k) => {
            let Some(face) = body.get_face(k) else {
                return Carrier::Other("an unreadable face");
            };
            let own = match body.face_surface(k) {
                Ok(surface) => Some(surface),
                Err(topo::SurfaceMiss::Pending) => {
                    return Carrier::Other("a face with no surface yet");
                }
                Err(topo::SurfaceMiss::Stale) => None,
            };
            // The reach is a distance, read about the datum's own point.
            let reach = |about: fn(&Surface<T>) -> Option<Point3<T>>| {
                own.and_then(about)
                    .and_then(|at| reach_of(body, k, at, band))
            };
            if let Some((origin, normal, outward)) = plane_of(seat, k) {
                // cover-reader: refuses — the spread of a face's heights over another plane is decided zero on it, so a bigger cover refuses a tilt that the face does not run along, and a smaller one reads a tilted face as one height.
                let Ok(cover) = topo::face_cover(body, k, band) else {
                    return Carrier::Other("a face with no cover");
                };
                let (Some(Surface::Plane { frame }), Some(mean)) = (own, topo::face_mean(body, k))
                else {
                    return Carrier::Other("a face whose outline does not read");
                };
                return Carrier::Plane {
                    origin,
                    normal,
                    outward,
                    reach: far_from(&cover, frame.origin()),
                    face: FlatFace { seat, cover, mean },
                };
            }
            let Some(surface) = own.map(|s| seat.surface(s)) else {
                return Carrier::Other("an unreadable face");
            };
            let Some(surface) = surface else {
                return Carrier::Other("an unmovable face");
            };
            let round = topo::Round::of(&surface, face.sense);
            match (&surface, round) {
                (Surface::Cylinder { frame, .. }, Some(round)) => {
                    let (origin, axis) = (frame.origin(), frame.axis_unit());
                    let Some(reach) = reach(|s| s.frame().map(|f| f.origin())) else {
                        return Carrier::Other("a face with no cover");
                    };
                    Carrier::Cylinder {
                        axis: geom::Line { origin, dir: axis },
                        reach,
                        round,
                    }
                }
                (Surface::Sphere { frame, .. }, Some(round)) => {
                    let center = frame.origin();
                    let Some(reach) = reach(|s| s.frame().map(|f| f.origin())) else {
                        return Carrier::Other("a face with no cover");
                    };
                    Carrier::Sphere {
                        center,
                        reach,
                        round,
                    }
                }
                (Surface::Cone(_), _) => Carrier::Other("a cone face"),
                (Surface::EllipticCylinder { .. }, _) => {
                    Carrier::Other("an elliptic cylinder face")
                }
                (Surface::Spheroid { .. }, _) => Carrier::Other("a spheroid face"),
                (Surface::Torus { .. }, _) => Carrier::Other("a torus face"),
                (Surface::Spindle { .. }, _) => Carrier::Other("a spindle-torus sheet face"),
                _ => Carrier::Other("a free-form face"),
            }
        }
        EntityKey::Edge(k) => {
            let Some(edge) = body.get_edge(k) else {
                return Carrier::Other("an unreadable edge");
            };
            let carrier = body
                .edge(k)
                .and_then(topo::EdgeView::certified)
                .map(topo::EdgeCurve::carrier);
            match carrier {
                Some(Curve3::Line(geom::Line { dir, .. })) => Carrier::Line {
                    dir: seat.turn(*dir),
                    ends: body
                        .half_edge_start_point(edge.he_plus)
                        .zip(body.half_edge_start_point(edge.he_minus))
                        .map(|(start, end)| [seat.point(start), seat.point(end)]),
                    cell: CellOf::Edge(seat, k),
                },
                Some(Curve3::Circle(..)) => Carrier::Other("a circular edge"),
                Some(Curve3::Ellipse(..)) => Carrier::Other("an elliptical edge"),
                Some(Curve3::Nurbs(..) | Curve3::Periodic(..)) => Carrier::Other("a spline edge"),
                Some(Curve3::Spiric { .. }) => Carrier::Other("an edge cut from a torus"),
                None => Carrier::Other("an unreadable edge"),
            }
        }
    }
}

/// How a primitive could not be taken.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PrimitiveRefusal {
    /// No closed form for this carrier pair.
    Unsupported(MeasureUnsupported),
    /// The pair IS in the v1 table, but its arm needs the two carriers
    /// PARALLEL and they are decidedly not.
    ///
    /// Its own refusal rather than `Unsupported`, because the two say
    /// different things to a reader: `Unsupported` means "this
    /// vocabulary has no arm for that pair", which for two cylinder
    /// walls is FALSE and sent the author looking for a missing
    /// feature instead of at their tilt.
    NotParallel {
        /// Which primitive was asked.
        verb: &'static str,
        /// The pair class, for the message.
        a: &'static str,
        /// The second operand's class.
        b: &'static str,
        /// The funnel predicate that decided them non-parallel.
        predicate: geom_core::Predicate,
        /// Whether the two read in the other order ([`reads_swapped`]).
        swapped: bool,
    },
    /// A parallelism or coaxiality trilean landed in the band: the
    /// measurement's MEANING depends on a fact the run cannot decide,
    /// so no number is reported. The escalation rides unaltered, and
    /// names the funnel predicate that escalated.
    Escalated(geom_core::Indeterminate),
    /// [`Self::Escalated`], of two flat faces that read in the other order
    /// ([`reads_swapped`]).
    EscalatedOneWay(geom_core::Indeterminate),
    /// The measured value is not finite. The SAME ruled door
    /// [`crate::expr::eval`] applies to a document expression, applied
    /// here for the same reason and by the same function: a measure is
    /// a number a reader believes, and an assertion over `inf` would
    /// report a verdict about nothing.
    NonFinite(crate::expr::EvalError),
    /// The relative motion a cell is read through did not invert, so
    /// another operand's point could not be asked of the cell's own body.
    Motion(geom_core::RigidMotionError),
    /// Two axes pass closest farther from their parts than the run's
    /// rounding reach ([`lines_pass`]).
    PassesTooFar {
        /// How far, in metres, for the report.
        away: f64,
        /// The reach, in metres.
        reach: f64,
    },
}

/// What a closed form read.
pub(crate) struct Read<T> {
    /// The number.
    pub(crate) value: T,
    /// How far off both parts two axes pass closest
    /// ([`super::ValuePayload::Measure`]).
    pub(crate) off: Option<T>,
}

impl<T> From<T> for Read<T> {
    fn from(value: T) -> Self {
        Self { value, off: None }
    }
}

/// **The v1 primitive evaluator.** One closed form per row of the
/// module's table; every other pair refuses.
pub(crate) fn primitive<T: geom_brep::ScalarLanes + crate::mate::SolveScalar>(
    measure: crate::measure::PairMeasure,
    a: &Carrier<'_, T>,
    b: &Carrier<'_, T>,
    band: Band,
) -> Result<Read<T>, PrimitiveRefusal> {
    match measure {
        crate::measure::PairMeasure::Distance => distance(a, b, band).map(Read::from),
        crate::measure::PairMeasure::Angle => angle(a, b).map(Read::from),
        crate::measure::PairMeasure::Gap => gap(a, b, band).map(Read::from),
        crate::measure::PairMeasure::Offset => offset(a, b).map(Read::from),
        crate::measure::PairMeasure::MinDistance => min_distance(a, b, band),
    }
}

/// **The diameter of a round cell**: twice the radius its carrier states,
/// the one length of it that a motion of its body keeps.
pub(crate) fn diameter<T: geom_brep::ScalarLanes>(
    seat: Seat<'_, T>,
    ent: EntityRef,
    band: Band,
) -> Result<T, PrimitiveRefusal> {
    let body = seat.body();
    let radius = match ent.key {
        EntityKey::Face(k) => match body.face_surface(k) {
            Ok(Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. }) => {
                Some(radius.get())
            }
            _ => None,
        },
        EntityKey::Edge(k) => match body
            .edge(k)
            .and_then(topo::EdgeView::certified)
            .map(topo::EdgeCurve::carrier)
        {
            Some(Curve3::Circle(circle)) => Some(circle.radius()),
            _ => None,
        },
        EntityKey::Vertex(_) | EntityKey::Body => None,
    };
    match radius {
        Some(radius) => finite(radius + radius),
        None => Err(PrimitiveRefusal::Unsupported(
            MeasureUnsupported::Diameter {
                of: carrier_of(seat, ent, band).class(),
            },
        )),
    }
}

/// The pair is in the table; the arm's parallelism precondition is
/// not met. Names the tilt, not a missing feature (see
/// [`PrimitiveRefusal::NotParallel`]).
fn not_parallel<T: geom_core::Real, X>(
    verb: &'static str,
    predicate: geom_core::Predicate,
    a: &Carrier<'_, T>,
    b: &Carrier<'_, T>,
) -> Result<X, PrimitiveRefusal> {
    Err(PrimitiveRefusal::NotParallel {
        verb,
        a: a.class(),
        b: b.class(),
        predicate,
        swapped: false,
    })
}

/// [`unsupported`], naming a cell's class where the carrier's own
/// would not say why.
fn unsupported_as<X>(
    verb: &'static str,
    a: &'static str,
    b: &'static str,
) -> Result<X, PrimitiveRefusal> {
    Err(PrimitiveRefusal::Unsupported(MeasureUnsupported::Pair {
        verb,
        a,
        b,
    }))
}

fn unsupported<T: geom_core::Real, X>(
    verb: &'static str,
    a: &Carrier<'_, T>,
    b: &Carrier<'_, T>,
) -> Result<X, PrimitiveRefusal> {
    Err(PrimitiveRefusal::Unsupported(MeasureUnsupported::Pair {
        verb,
        a: a.class(),
        b: b.class(),
    }))
}

/// **The lever arm a parallelism verdict is consumed over: an UPPER
/// bound on the EXTENT of the two operands together, with no floor**
/// (ERROR-DESIGN E3's amendment, ratified at revision E12).
///
/// A `geom_brep::PoseRead::AxesParallel` verdict is not consumed as "these axes
/// agree"; it is consumed as "the separation is CONSTANT across the
/// faces", by [`gap`]'s sign and by the mate consumers. What that costs
/// is a deviation `sin θ · L` where `L` is the length the faces span,
/// so the honest lever is the diameter of the region the verdict is
/// read over — here bounded above by
/// `reach(a) + reach(b) + ‖ref(b) − ref(a)‖`, which contains the union
/// of the two carriers by the triangle inequality. The bound is an
/// UPPER one because over-refusal is the safe direction: an arm larger
/// than the truth prices a tilt higher and refuses sooner.
///
/// **No floor, and no predicate minted to replace one.** A zero lever
/// would price every tilt at zero and call it parallel — the direction
/// that reports numbers instead of refusing them — so no carrier that
/// reaches this function may have zero extent.
///
/// **Which carriers reach it, stated rather than assumed.** Only the
/// call sites below reach `arm`, and each one has already matched its
/// operands to a shape with extent: a face pair's pose ([`face_pose`]), where it is the lever of a
/// cylinder's axis against another or a plane, and of which way two parallel
/// planes face.
/// A [`Carrier::Plane`] or
/// [`Carrier::Cylinder`] carries the `reach` [`carrier_of`] computed
/// for it, and `carrier_of` answers [`Carrier::Other`] — the measure's
/// typed refusal — for a face whose boundary it cannot walk, so a face
/// that reaches a lever site has a walked boundary and a positive
/// reach. A [`Carrier::Line`]'s reach is its own length.
///
/// **What [`reference()`] does for `Other` is a defined answer, not an
/// invariant.** It has no reference point at all, and `reference`
/// answers the world origin with reach zero. That is not a claim that
/// such a carrier cannot arrive; it is what the function returns if one
/// does. No lever site matches one, and this paragraph is the record of
/// why, in place of an invariant nothing enforces. Another lever site
/// would have to re-establish it; `reference`'s own comment says so at
/// the arm.
///
/// It is a structural argument rather than a new metered predicate:
/// nothing here decides anything, and no ε enters.
fn arm<T: Decide>(a: &Carrier<'_, T>, b: &Carrier<'_, T>) -> T {
    let (pa, ra) = reference(a);
    let (pb, rb) = reference(b);
    ra + rb + (pb - pa).norm()
}

/// A carrier's reference point and the reach around it — the two halves
/// [`arm`] adds up. A carrier with no extent of its own (a vertex) has
/// reach zero, which is the truth about a point.
fn reference<T: Decide>(c: &Carrier<'_, T>) -> (Point3<T>, T) {
    match c {
        Carrier::Point { at, .. } => (*at, T::zero()),
        Carrier::Plane { origin, reach, .. } => (*origin, *reach),
        Carrier::Cylinder { axis, reach, .. } => (axis.origin, *reach),
        Carrier::Pose { pose, .. } => (pose.at(), T::zero()),
        Carrier::Sphere { center, reach, .. } => (*center, *reach),
        // A segment's length bounds its reach from either end.
        Carrier::Line {
            ends: Some([start, end]),
            ..
        } => (*start, (*end - *start).norm()),
        // An unsupported carrier, or an edge whose ends do not read, has
        // no reference point to measure a reach from. The world origin with reach zero is the DEFINED
        // answer for it, not a claim that one cannot arrive — see
        // [`arm`]'s "which carriers reach it". No lever site matches
        // one; a new lever site must check that again rather than
        // inherit it.
        Carrier::Line { ends: None, .. } | Carrier::Other(_) => (Point3::origin(), T::zero()),
    }
}

/// **An upper bound on the distance from `origin` to any point of face
/// `k`** — the face's reach ([`arm`]): the farthest the face's cover
/// stands from `origin` (`topo`'s reading of the region the face can
/// occupy, [`topo::face_cover`], read under `band`). `None` for a face
/// with no cover — a refusal, never a guess, because an under-estimate
/// here would price a tilt too low and certify a parallelism that does
/// not hold.
///
/// Crate-visible because the mate solve's lever reads the same bound
/// for a part body's faces (`mate::reach`).
pub(crate) fn reach_of<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    k: topo::entity::FaceKey,
    origin: Point3<T>,
    band: Band,
) -> Option<T> {
    // cover-reader: two-sided — a face's farthest distance from a part origin is the lever of a parallelism tilt: the measure grants parallel only on Zero and refuses on nonzero, but the mate solve, the at-rest check and the wire pose read it too and grant a non-parallel verdict on nonzero, so a bigger cover reads in-band tilts as decided there; a smaller one certifies a parallelism that does not hold.
    let cover = topo::face_cover(body, k, band).ok()?;
    Some(far_from(&cover, origin))
}

/// **The farthest a region's cover stands from `origin`**: the one
/// reading of a reach, a face's ([`reach_of`]) or a profile's loop's.
pub(crate) fn far_from<T: geom_core::Real>(cover: &geom::cover::Cover<T>, origin: Point3<T>) -> T {
    cover.farthest_from(&geom::cover::Site::Point(origin))
}

/// `distance(a, b)` -> Length. Unsigned throughout: a distance is a
/// magnitude, and the signed object is [`gap`].
fn distance<T: Decide>(
    a: &Carrier<'_, T>,
    b: &Carrier<'_, T>,
    band: Band,
) -> Result<T, PrimitiveRefusal> {
    match (a, b) {
        // Vertex x vertex: an exact norm, no decision.
        (Carrier::Point { at: p, .. }, Carrier::Point { at: q, .. }) => Ok((*q - *p).norm()),
        // A vertex or a point pose x plane face: the point's coordinate
        // along the unit normal, in metres by construction.
        (
            Carrier::Point { at: p, .. }
            | Carrier::Pose {
                pose: Pose::Point(p),
                ..
            },
            Carrier::Plane { origin, normal, .. },
        )
        | (
            Carrier::Plane { origin, normal, .. },
            Carrier::Point { at: p, .. }
            | Carrier::Pose {
                pose: Pose::Point(p),
                ..
            },
        ) => Ok(magnitude(geom::plane_offset(*origin, normal.get(), *p))),
        // Plane face x plane face: `gap`'s number without its sign, read
        // over `b`'s points, so only where they stand at one height off
        // `a`'s plane ([`face_pose`]).
        (Carrier::Plane { .. }, Carrier::Plane { .. }) => {
            let pose = face_pose("distance", a, b, band)
                .unwrap_or_else(|| unreachable!("two planes have a pose"));
            face_gap(&pose?, b).map(magnitude)
        }
        // A plane pose (a split's tool) and a line edge: `gap`'s, unsigned
        // ([`line_off_plane`]).
        (
            Carrier::Pose {
                pose: Pose::Plane { through, normal },
                ..
            },
            Carrier::Line {
                ends: Some(ends), ..
            },
        )
        | (
            Carrier::Line {
                ends: Some(ends), ..
            },
            Carrier::Pose {
                pose: Pose::Plane { through, normal },
                ..
            },
        ) => line_off_plane("distance", (*through, *normal), *ends, (a, b), band)
            .map(|()| magnitude(line_offset((*through, *normal), *ends))),
        _ => pose_distance(a, b),
    }
}

geom_core::decisions! {
    /// **What a measure decides of its own.**
    pub enum MeasureRead {
        /// Whether a line edge runs parallel to a plane.
        LineParallelToPlane,
        /// Whether the stretch of an axis beside a part stands at one
        /// distance from another axis.
        StretchAlongAxis,
        /// Whether two axes pass closest within the run's rounding reach
        /// of the parts they were read off.
        AxesPassWithinReach,
    }
}

/// **A line edge's offset from a plane is one number only where the line
/// runs parallel to it**: its two ends' offsets along the unit `normal`
/// decided apart by no more than the band
/// ([`MeasureRead::LineParallelToPlane`], the difference a length). A line
/// that tilts across the plane, crossing it or not, has no one offset,
/// and refuses `NotParallel`, as two planes that are not parallel have no
/// distance. A difference in the band's gap escalates.
fn line_off_plane<T: Decide>(
    verb: &'static str,
    (_, normal): (Point3<T>, UnitVec3<T>),
    [start, end]: [Point3<T>; 2],
    (a, b): (&Carrier<'_, T>, &Carrier<'_, T>),
    band: Band,
) -> Result<(), PrimitiveRefusal> {
    match geom_core::k_stats::decide(
        MeasureRead::LineParallelToPlane,
        geom_core::Margin::of(normal.get().dot(end - start)),
        band,
    ) {
        Ok(geom_core::Sign::Zero) => Ok(()),
        Ok(_) => not_parallel(verb, MeasureRead::LineParallelToPlane.erased(), a, b),
        Err(e) => Err(PrimitiveRefusal::Escalated(e.erased())),
    }
}

/// The signed offset of a line edge parallel to a plane
/// ([`line_off_plane`]), read at its midpoint along the plane's unit
/// `normal`: one number however the ends differ in the band, and zero
/// exactly where both ends are.
fn line_offset<T: Decide>(
    (through, normal): (Point3<T>, UnitVec3<T>),
    [start, end]: [Point3<T>; 2],
) -> T {
    let (normal, half) = (normal.get(), T::from_f64(0.5));
    (normal.dot(start - through) + normal.dot(end - through)) * half
}

/// The position of a vertex or a point pose.
fn point_of<T: Decide>(c: &Carrier<'_, T>) -> Option<Point3<T>> {
    match c {
        Carrier::Point { at, .. }
        | Carrier::Pose {
            pose: Pose::Point(at),
            ..
        } => Some(*at),
        _ => None,
    }
}

/// The two ends of a stretch of a line.
type Ends<T> = [Point3<T>; 2];

/// An axis pose's line, and the ends of the stretch of it beside the cell
/// it was read off.
fn axis_of<T: Decide>(c: &Carrier<'_, T>) -> Option<(crate::pose::AxisLine<T>, Option<Ends<T>>)> {
    match c {
        Carrier::Pose {
            pose: Pose::Axis(line),
            beside,
        } => Some((*line, *beside)),
        _ => None,
    }
}

/// **`distance` over a pose** (D10 `[assertions.quiet]`): a point (a
/// vertex's, or a point pose) from a point or a plane. An axis is endless
/// and has no one distance from anything (ERROR-DESIGN E3).
fn pose_distance<T: Decide>(a: &Carrier<'_, T>, b: &Carrier<'_, T>) -> Result<T, PrimitiveRefusal> {
    if let (Some(p), Some(q)) = (point_of(a), point_of(b)) {
        return Ok((q - p).norm());
    }
    for (x, other) in [(a, b), (b, a)] {
        if let (
            Some(p),
            Carrier::Pose {
                pose: Pose::Plane { through, normal },
                ..
            },
        ) = (point_of(x), other)
        {
            return Ok(magnitude((p - *through).dot(normal.get())));
        }
    }
    unsupported("distance", a, b)
}

/// **`offset` of a point** (ERROR-DESIGN E3): how far `of` stands from the
/// endless line `from`.
fn offset<T: Decide>(of: &Carrier<'_, T>, from: &Carrier<'_, T>) -> Result<T, PrimitiveRefusal> {
    match (point_of(of), axis_of(from)) {
        (Some(p), Some((line, _))) => Ok(line.line().distance(p)),
        _ => unsupported("offset", of, from),
    }
}

/// **The stretch of `line` beside `parts`**: the points of the line nearest
/// to the faces' points, by the two ends of them all. `parts` is each body's
/// faces, in the frame its seat reads in, as `line` is. Each end is the
/// faces' extreme along the line, read off their covers: exact on lines and
/// conics, and past a spline's own, which makes the stretch longer and so
/// refuses more. `None` for no faces, or a face with no cover.
pub(crate) fn beside<T: geom_brep::ScalarLanes>(
    parts: &[(Seat<'_, T>, Vec<topo::entity::FaceKey>)],
    line: crate::pose::AxisLine<T>,
    band: Band,
) -> Result<Option<Ends<T>>, PrimitiveRefusal> {
    let (foot, dir) = (line.foot(), line.dir().get());
    let mut ends: Option<(T, T)> = None;
    for (seat, faces) in parts {
        let (from, along) = match seat.motion() {
            None => (foot, dir),
            Some(motion) => {
                let own = motion.inverse().map_err(PrimitiveRefusal::Motion)?;
                (own.transform_point(foot), own.transform_vec(dir))
            }
        };
        for &face in faces {
            // cover-reader: refuses — the stretch of an axis beside a face is how far a tilt is followed, decided zero over it, so a bigger cover refuses a tilt that the face does not run along, and a smaller one reads a tilted stretch as one distance.
            let Ok(cover) = topo::face_cover(seat.body(), face, band) else {
                return Ok(None);
            };
            let (lo, hi) = cover.range_along(from, along);
            ends = Some(match ends {
                None => (lo, hi),
                Some((least, greatest)) => (least.min(lo), greatest.max(hi)),
            });
        }
    }
    Ok(ends.map(|(lo, hi)| [foot + dir * lo, foot + dir * hi]))
}

/// **`offset` of a projection** (ERROR-DESIGN E3): how far the stretch of
/// the axis `onto` beside `parts` stands from the endless line `from`, read
/// at the middle of the stretch.
///
/// It is one number only where the stretch runs along `from`: the offset of
/// one end of it from the other, taken across `from`, is decided zero
/// ([`MeasureRead::StretchAlongAxis`]). No two points of the stretch have
/// distances from `from` that differ by more than that length, and the gaps
/// between separate pieces of a part change neither it nor the number, to
/// within the band. Where it is not zero the measure refuses.
pub(crate) fn offset_of_projection<T: geom_brep::ScalarLanes>(
    parts: &[(Seat<'_, T>, Vec<topo::entity::FaceKey>)],
    onto: &Carrier<'_, T>,
    from: &Carrier<'_, T>,
    band: Band,
) -> Result<T, PrimitiveRefusal> {
    let (Some((along, _)), Some((line, _))) = (axis_of(onto), axis_of(from)) else {
        return unsupported("offset", onto, from);
    };
    let Some([start, end]) = beside(parts, along, band)? else {
        return unsupported_as("offset", "a face with no cover", from.class());
    };
    let read = MeasureRead::StretchAlongAxis;
    match geom_core::k_stats::decide(
        read,
        geom_core::Margin::of(
            geom::Line {
                origin: start,
                dir: line.dir(),
            }
            .distance(end),
        ),
        band,
    ) {
        Ok(geom_core::Sign::Zero) => finite(line.line().distance(start.mid(end))),
        Ok(_) => Err(PrimitiveRefusal::NotParallel {
            verb: "offset",
            a: STRETCH,
            b: AXIS,
            predicate: read.erased(),
        }),
        Err(e) => Err(PrimitiveRefusal::Escalated(e.erased())),
    }
}

/// **`min distance`** (ERROR-DESIGN E3): of two axes, each the endless line
/// ([`lines_pass`]), or of a point and an axis.
fn min_distance<T: crate::mate::SolveScalar>(
    a: &Carrier<'_, T>,
    b: &Carrier<'_, T>,
    band: Band,
) -> Result<Read<T>, PrimitiveRefusal> {
    match (axis_of(a), axis_of(b), point_of(a), point_of(b)) {
        (Some(a), Some(b), ..) => lines_pass(a, b, band),
        (Some((line, _)), None, _, Some(p)) | (None, Some((line, _)), Some(p), _) => {
            Ok(line.line().distance(p).into())
        }
        _ => unsupported("min distance", a, b),
    }
}

/// **How near two endless lines pass**, each with the stretch of it beside
/// the cell it was read off: their separation where they are parallel over
/// the session box, which holds every part, and else the length of their
/// common perpendicular. It is zero where they are one line, and where they
/// meet.
///
/// **Two lines that are nearly parallel pass closest a long way off, and
/// there the number is rounding**: the perpendicular's direction is known
/// only to the unit roundoff over the sine between them, so the number is
/// off by the unit roundoff times how far off that place is. So the lines
/// are read only where both reach it within the run's rounding reach
/// (`geom_core::tolerance::rounding_reach`) of the middle of their own
/// stretch ([`MeasureRead::AxesPassWithinReach`]), and else refuse
/// ([`PrimitiveRefusal::PassesTooFar`]). The margin is that reach less the
/// greater of the two lengths, scaled by the sine, which makes it a length
/// read off the parts and not a quotient.
fn lines_pass<T: crate::mate::SolveScalar>(
    (a, beside_a): (crate::pose::AxisLine<T>, Option<Ends<T>>),
    (b, beside_b): (crate::pose::AxisLine<T>, Option<Ends<T>>),
    band: Band,
) -> Result<Read<T>, PrimitiveRefusal> {
    let middle = |ends: Ends<T>| ends[0].mid(ends[1]);
    // A line read off no cell is read beside the other's.
    let (at_a, at_b) = match (beside_a.map(middle), beside_b.map(middle)) {
        (Some(p), Some(q)) => (p, q),
        (Some(p), None) => (p, b.foot_of(p)),
        (None, Some(q)) => (a.foot_of(q), q),
        (None, None) => (a.foot(), b.foot_of(a.foot())),
    };
    let (da, db) = (a.dir(), b.dir());
    if geom_brep::directions_parallel(
        geom_brep::Directions::Axes.name(),
        da.get(),
        db.get(),
        geom_core::Lever::session_box(),
        band,
    )
    .map_err(|why| PrimitiveRefusal::Escalated(why.erased()))?
    {
        return Ok(a.line().distance(at_b).into());
    }
    let across = da.get().cross(db.get());
    // Decided apart from zero just above.
    let (normal, sin) = across.direction_and_length();
    let apart = at_b - at_a;
    let off = |along: UnitVec3<T>| magnitude(apart.cross(along.get()).dot(normal));
    // How far along its own line each part's middle stands from there, times
    // the sine: what carries `a` to it is the separation taken across `b`.
    let (along_a, along_b) = (off(db), off(da));
    let farther = along_a.max(along_b);
    let reach = band.rounding_reach();
    match geom_core::k_stats::decide(
        MeasureRead::AxesPassWithinReach,
        geom_core::Margin::of(reach.at::<T>() * sin - farther),
        band,
    ) {
        // Taken straight across `a`, so that how far apart the two parts
        // stand along it does not enter.
        Ok(geom_core::Sign::Positive) => {
            let past = |along: T, beside: Option<Ends<T>>| {
                let half = beside.map_or_else(T::zero, |[start, end]| {
                    (end - start).norm() * T::from_f64(0.5)
                });
                (along / sin - half).max(T::zero())
            };
            Ok(Read {
                value: magnitude((at_b - a.foot_of(at_b)).dot(normal)),
                off: Some(past(along_a, beside_a).min(past(along_b, beside_b))),
            })
        }
        Ok(_) => Err(PrimitiveRefusal::PassesTooFar {
            away: (farther / sin).quoted(),
            reach: reach.get(),
        }),
        Err(e) => Err(PrimitiveRefusal::Escalated(e.erased())),
    }
}

/// **|d|, as a bracket that cannot contain a negative.**
///
/// `d.max(-d)` alone is SOUND at every scalar — it contains the true
/// magnitude — but at `Interval` it is loose in a way that
/// contradicts the thing it computes: for `d = [-1, 2]` it yields
/// `[-1, 2]`, so a value this module documents as a magnitude brackets
/// negative lengths. Clamping at zero afterwards costs one operation,
/// tightens the bracket to `[0, 2]`, and makes the documented
/// contract true rather than merely defensible.
///
/// It is a value operation, not a decision: `max` is `Real`'s, the
/// same lattice `Expr::max` uses, and no comparison is reified.
fn magnitude<T: Decide>(d: T) -> T {
    d.max(-d).max(T::zero())
}

/// `angle(a, b)` -> Angle: the unsigned angle in `[0, pi]` between two
/// plane normals or two line directions.
///
/// `atan2(‖u x v‖, u·v)` rather than `acos(u·v)`: the four-quadrant
/// form is accurate at both ends of the range, where the cosine form
/// loses every digit. No decision is taken — an angle is defined for
/// every pair of unit directions, including parallel ones.
fn angle<T: Decide>(a: &Carrier<'_, T>, b: &Carrier<'_, T>) -> Result<T, PrimitiveRefusal> {
    let pair = match (a, b) {
        (Carrier::Plane { normal: u, .. }, Carrier::Plane { normal: v, .. })
        | (Carrier::Line { dir: u, .. }, Carrier::Line { dir: v, .. }) => (*u, *v),
        _ => return unsupported("angle", a, b),
    };
    let (u, v) = (pair.0.get(), pair.1.get());
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    Ok(u.cross(v).norm().atan2(u.dot(v)))
}

/// **C5's signed gap.** `g > 0` clearance, `g = 0` contact, `g < 0`
/// interference — the ONE sign convention, defined here and nowhere
/// else.
///
/// Argument order is the ROLE: `outer` is the face the gap is read
/// from, `inner` the face read. It is authored, never inferred from
/// which radius is larger; what the values decide is the configuration
/// the two meet in, the pose ([`face_pose`], read by [`face_gap`]). **Two faces are
/// read by both material sides**: an OPPOSED pair, each facing the
/// other's material (a rod on a plate, two rods side by side, a pin in
/// a bore), reads the same in either order, its sign clearance or
/// interference; an ALIGNED pair, both facing one way (a flush pair, a
/// stadium's flat into its round end, two rods nested), negates, its
/// sign which face stands outside the other.
///
/// **A vertex or an edge is read by one cell's material.** A face's
/// material is the half-space of its carrier. A vertex's or an edge's is
/// its LINK ([`topo::Link`]): the directions entering its solid at the
/// point, a cone over its faces, convex, concave or a saddle alike. The
/// gap is the other cell's signed distance from that material's
/// boundary, negative inside:
///
/// - a face reads a vertex or a line edge in either seat, so a vertex
///   or an edge on a face reads the same whichever argument it is;
/// - an edge reads a vertex in either seat, through its link;
/// - between two edges, the outer edge's link reads the inner edge;
///   between two vertices, the outer vertex's link reads the inner one.
///
/// An edge reads as its segment, so its gap is its lowest point's: zero
/// where it lies on the other cell's material without entering it.
fn gap<T: geom_brep::ScalarLanes>(
    outer: &Carrier<'_, T>,
    inner: &Carrier<'_, T>,
    band: Band,
) -> Result<T, PrimitiveRefusal> {
    if let Some(pose) = face_pose("gap", outer, inner, band) {
        return face_gap(&pose?, inner);
    }
    match (outer, inner) {
        // A plane pose (a split's tool) and a point: the point's signed
        // offset along the plane's normal, in either seat.
        (
            Carrier::Pose {
                pose: Pose::Plane { through, normal },
                ..
            },
            Carrier::Point { at, .. }
            | Carrier::Pose {
                pose: Pose::Point(at),
                ..
            },
        )
        | (
            Carrier::Point { at, .. }
            | Carrier::Pose {
                pose: Pose::Point(at),
                ..
            },
            Carrier::Pose {
                pose: Pose::Plane { through, normal },
                ..
            },
        ) => Ok(normal.get().dot(*at - *through)),
        // A plane pose (a split's tool) and a line edge: the line's
        // signed offset, defined only where it runs parallel to the plane
        // ([`line_off_plane`]), as two planes' distance is.
        (
            Carrier::Pose {
                pose: Pose::Plane { through, normal },
                ..
            },
            Carrier::Line {
                ends: Some(ends), ..
            },
        )
        | (
            Carrier::Line {
                ends: Some(ends), ..
            },
            Carrier::Pose {
                pose: Pose::Plane { through, normal },
                ..
            },
        ) => line_off_plane("gap", (*through, *normal), *ends, (outer, inner), band)
            .map(|()| line_offset((*through, *normal), *ends)),
        // An edge whose ends do not read is a body this evaluation
        // built wrong; no cell arm reads it.
        (Carrier::Line { ends: None, .. }, other) | (other, Carrier::Line { ends: None, .. }) => {
            unsupported_as("gap", "a line edge whose ends do not read", other.class())
        }
        // A face and a vertex, or a point pose: the face reads it.
        (
            face @ (Carrier::Plane { .. } | Carrier::Cylinder { .. } | Carrier::Sphere { .. }),
            Carrier::Point { at, .. }
            | Carrier::Pose {
                pose: Pose::Point(at),
                ..
            },
        )
        | (
            Carrier::Point { at, .. }
            | Carrier::Pose {
                pose: Pose::Point(at),
                ..
            },
            face @ (Carrier::Plane { .. } | Carrier::Cylinder { .. } | Carrier::Sphere { .. }),
        ) => face_offset(face, *at),
        // A face and a line edge: the face reads the edge.
        (
            face @ (Carrier::Plane { .. } | Carrier::Cylinder { .. } | Carrier::Sphere { .. }),
            line @ Carrier::Line { .. },
        )
        | (
            line @ Carrier::Line { .. },
            face @ (Carrier::Plane { .. } | Carrier::Cylinder { .. } | Carrier::Sphere { .. }),
        ) => face_reads_edge(face, line),
        // A vertex or a line edge and another: an edge reads a vertex in
        // either seat, and of two edges or two vertices the outer reads
        // the inner, through its link.
        _ => match (Cell::of(outer), Cell::of(inner)) {
            (Some(vertex @ Cell::Vertex(..)), Some(edge @ Cell::Edge(..))) => {
                link_reads(edge, vertex, band)
            }
            (Some(reading), Some(read)) => link_reads(reading, read, band),
            _ => unsupported("gap", outer, inner),
        },
    }
}

/// The class a refusal names for a round face whose centre or axis the
/// side decision reads on the other carrier.
const ON_THE_CARRIER: &str = "a round face whose centre or axis lies on the other carrier";

/// A face carrier as the pose reads it ([`geom_brep::carrier_pose()`]);
/// `None` for a cell that is no plane, sphere or cylinder face.
fn posed<T: Decide>(c: &Carrier<'_, T>) -> Option<geom_brep::Posed<T>> {
    Some(match *c {
        Carrier::Plane {
            origin, outward, ..
        } => geom_brep::Posed::Plane { origin, outward },
        Carrier::Sphere { center, round, .. } => geom_brep::Posed::Sphere {
            center,
            radius: round.radius(),
            convex: round.convex(),
        },
        Carrier::Cylinder { axis, round, .. } => geom_brep::Posed::Cylinder {
            axis,
            radius: round.radius(),
            convex: round.convex(),
        },
        _ => return None,
    })
}

/// **The pose two faces stand in** ([`geom_brep::carrier_pose()`]), two
/// planes read over the inner face's points ([`FlatFace`]) and the rest
/// levered over [`arm`]: the one reading [`gap`] reads its value in and
/// the quieting rule reads the faces' facing off ([`pose`]). `None` where either cell is no
/// plane, sphere or cylinder face. A refusal names the plane of a plane
/// and a round face first, and otherwise the pair in its role order.
fn face_pose<T: Decide>(
    verb: &'static str,
    outer: &Carrier<'_, T>,
    inner: &Carrier<'_, T>,
    band: Band,
) -> Option<Result<geom_brep::CarrierPose<T>, PrimitiveRefusal>> {
    use geom_brep::CarrierPoseRefusal as R;
    let (a, b) = (posed(outer)?, posed(inner)?);
    // Unsourced lever: [`arm`], each operand's stored reach summed with their reference
    // points' separation; the union's read needs each `Carrier` to hold its region
    // (`work/lever/stored-reach-scalars-a-union-cannot-be-read-from.md`).
    let lever = geom_core::Lever::unsourced(arm(outer, inner));
    let (first, second) = match (outer, inner) {
        (Carrier::Sphere { .. } | Carrier::Cylinder { .. }, Carrier::Plane { .. }) => {
            (inner, outer)
        }
        _ => (outer, inner),
    };
    let mut unturned = None;
    let spread = |tilt| {
        let Carrier::Plane { face, .. } = inner else {
            unreachable!("the pose asks the spread of two planes alone")
        };
        match face.range(tilt) {
            Ok((lo, hi)) => hi - lo,
            Err(why) => {
                unturned = Some(why);
                geom_core::poison()
            }
        }
    };
    let pose = geom_brep::carrier_pose(&a, &b, lever, spread, band);
    if let Some(why) = unturned {
        return Some(Err(why));
    }
    let swapped = || reads_swapped(outer, a, b, band);
    Some(pose.or_else(|refusal| match refusal {
        R::Unpaired => unsupported(verb, outer, inner),
        R::NotParallel(predicate) => Err(PrimitiveRefusal::NotParallel {
            verb,
            a: first.class(),
            b: second.class(),
            predicate,
            swapped: swapped(),
        }),
        R::OnTheCarrier => unsupported_as(verb, first.class(), ON_THE_CARRIER),
        R::Escalated(source) if swapped() => Err(PrimitiveRefusal::EscalatedOneWay(source)),
        R::Escalated(source) => Err(PrimitiveRefusal::Escalated(source)),
    }))
}

/// **Whether two flat faces that do not read as parallel over the second
/// one's points do over `outer`'s**, `a` and `b` the two as posed: the
/// spread that the other order would be decided on. Asked for the words of a
/// refusal alone, and `false` where it is undecided.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, refusal (ledger row F109): the order asked for is refused, and this says whether the other one reads"
)]
fn reads_swapped<T: Decide>(
    outer: &Carrier<'_, T>,
    a: geom_brep::Posed<T>,
    b: geom_brep::Posed<T>,
    band: Band,
) -> bool {
    use geom_brep::Posed;
    let (
        Carrier::Plane { face, .. },
        Posed::Plane { outward: a, .. },
        Posed::Plane { outward: b, .. },
    ) = (outer, a, b)
    else {
        return false;
    };
    face.range(geom_brep::plane_tilt(b, a))
        .is_ok_and(|(lo, hi)| {
            let read = geom_brep::PoseRead::PlanesParallel;
            geom_core::k_stats::check_unlogged(read, hi - lo, band, "F109")
                == Ok(geom_core::Sign::Zero)
        })
}

/// **C5's gap of two faces, read in their pose**: the inner carrier's
/// point that touches the outer at a tangency, read along the outer's
/// OUTWARD normal (the face's sense folded in, never the chart normal: a
/// gap is a statement about material sides, and against a chart normal
/// its sign would say how each face was charted).
///
/// - Two planes: the mean height of the inner face's points off the
///   outer's plane, `(o_i − o_o)·ŵ_o + (c − o_i)·t`, `c` the inner face's
///   area centroid and `t` the tilt ([`geom_brep::plane_tilt`]), exactly
///   zero between equal normals. Every one of those heights is within the
///   band of it (`geom_brep::PoseRead::PlanesParallel`).
/// - Two round carriers `d` apart: apart, the inner's point nearest the
///   outer's centre or axis, at `d − r_in` from it; the inner nested
///   inside, its farthest point, `d + r_in`; the outer nested inside the
///   inner, its nearest, `r_in − d`. Read out of a ball or a pin, into a
///   socket's or a bore's hollow.
/// - A plane and a round face: `h − r` with the centre or axis at `h`
///   beyond the plane, `h + r` behind it, read from the plane; from the
///   round face where it is the outer, the same where the two face each
///   other and negated where they face one way.
///
/// So an OPPOSED pair (the pose's facing), each facing the other's
/// material, reads the same in either role order, and an ALIGNED pair
/// negates.
fn face_gap<T: Decide>(
    pose: &geom_brep::CarrierPose<T>,
    inner: &Carrier<'_, T>,
) -> Result<T, PrimitiveRefusal> {
    use geom_brep::{CarrierPose, Nest, PairSide};
    Ok(match *pose {
        CarrierPose::Planes(planes) => {
            let Carrier::Plane { face, .. } = inner else {
                unreachable!("two planes' pose is read off two plane faces")
            };
            let [oo, oi] = planes.origin;
            (oi - oo).dot(planes.outward[0].vec()) + face.mean(oi, planes.tilt)?
        }
        CarrierPose::Rounds(rounds) => {
            let ([r_out, r_in], d) = (rounds.radius, rounds.d);
            let at = match rounds.nest {
                Nest::Apart => d - r_in,
                Nest::SecondInside => d + r_in,
                Nest::FirstInside => r_in - d,
            };
            if rounds.convex[0] {
                at - r_out
            } else {
                r_out - at
            }
        }
        CarrierPose::PlaneRound(pr) => {
            let g = if pr.beyond {
                pr.h - pr.radius
            } else {
                pr.h + pr.radius
            };
            match (pr.plane, pr.facing()) {
                (PairSide::First, _) | (PairSide::Second, geom_brep::MaterialPairing::Opposed) => g,
                (PairSide::Second, geom_brep::MaterialPairing::Aligned) => -g,
            }
        }
    })
}

/// **The pose two faces' [`gap`] is read in** ([`face_pose`]): the
/// configuration a `Gap` over them was decided in, which answers which
/// way their materials face (each arm's `facing`). `None`
/// where either is no plane, sphere or cylinder face, or the pose refuses.
pub(crate) fn pose<T: Decide>(
    outer: &Carrier<'_, T>,
    inner: &Carrier<'_, T>,
    band: Band,
) -> Option<geom_brep::CarrierPose<T>> {
    face_pose("gap", outer, inner, band)?.ok()
}

/// **The signed [`gap`] of `outer` against `inner`, as the measure
/// reports it** (finite, or refused), for the quieting rule's two
/// halves, which ask whether a holding `Gap ≤ −δ` over two faces
/// bounding an overlap, or a holding `Gap = 0` over a row's two cells,
/// could exist: the measure such an assertion reads, by the one
/// definition of it.
pub(crate) fn gap_value<T: geom_brep::ScalarLanes>(
    outer: &Carrier<'_, T>,
    inner: &Carrier<'_, T>,
    band: Band,
) -> Result<T, PrimitiveRefusal> {
    gap(outer, inner, band).and_then(finite)
}

/// **The length `verb` reads of `a` and `b`, as the measure reports
/// it** (finite, or refused): what the quieting rule asks whether a
/// holding `= 0` over a row could exist over.
pub(crate) fn value_of<T: geom_brep::ScalarLanes + crate::mate::SolveScalar>(
    verb: crate::measure::PairMeasure,
    a: &Carrier<'_, T>,
    b: &Carrier<'_, T>,
    band: Band,
) -> Result<T, PrimitiveRefusal> {
    primitive(verb, a, b, band).and_then(|read| finite(read.value))
}

/// The class a refusal names for a vertex whose link does not read.
const NO_CORNER: &str = "a vertex whose faces do not all read as planes bounded by lines";

/// The class a refusal names for an edge whose link does not read.
const NO_WEDGE: &str = "a line edge whose faces do not both read as planes with closed-form edges";

/// A face reading a line edge at its lowest point: a plane at the
/// edge's lower end, its offset affine along it; a sphere or a cylinder
/// by its carrier's closed form ([`topo::Round::lowest_on`]).
fn face_reads_edge<T: Decide>(
    face: &Carrier<'_, T>,
    line: &Carrier<'_, T>,
) -> Result<T, PrimitiveRefusal> {
    let Carrier::Line {
        ends: Some([start, end]),
        ..
    } = line
    else {
        unreachable!("gap matched a line edge whose ends read")
    };
    match round_of(face) {
        Some(round) => round
            .lowest_on((*start, *end))
            .map_err(|_| at_the_axis(face, AXIS_EDGE)),
        None => Ok(face_offset(face, *start)?.min(face_offset(face, *end)?)),
    }
}

/// A cell read exactly on a round face's axis or at its centre at a
/// scalar that moves it ([`topo::link::AtTheAxis`]): the distance from
/// the axis has no derivative there, so the gap refuses, naming why.
fn at_the_axis<T: geom_core::Real>(face: &Carrier<'_, T>, cell: &'static str) -> PrimitiveRefusal {
    PrimitiveRefusal::Unsupported(MeasureUnsupported::Pair {
        verb: "gap",
        a: face.class(),
        b: cell,
    })
}

/// [`at_the_axis`]'s cell, a vertex.
const AXIS_VERTEX: &str = "a vertex on the face's axis or centre, moved across it";

/// [`at_the_axis`]'s cell, a line edge.
const AXIS_EDGE: &str = "a line edge through the face's axis or centre, moved across it";

/// A sphere or a cylinder face's material, as `topo::link` reads it.
fn round_of<T: Decide>(face: &Carrier<'_, T>) -> Option<topo::Round<T>> {
    match face {
        Carrier::Sphere { round, .. } | Carrier::Cylinder { round, .. } => Some(*round),
        _ => None,
    }
}

/// **A vertex, or a line edge whose ends read**, as a cell arm of
/// [`gap`] reads it: where it is, and where its link is read.
#[derive(Clone, Copy)]
enum Cell<'c, 'b, T: geom_core::Real> {
    Vertex(Point3<T>, &'c CellOf<'b, T>),
    Edge([Point3<T>; 2], &'c CellOf<'b, T>),
}

impl<'c, 'b, T: Decide> Cell<'c, 'b, T> {
    fn of(c: &'c Carrier<'b, T>) -> Option<Self> {
        match c {
            Carrier::Point { at, cell } => Some(Self::Vertex(*at, cell)),
            Carrier::Line {
                ends: Some(ends),
                cell,
                ..
            } => Some(Self::Edge(*ends, cell)),
            _ => None,
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Vertex(..) => "a vertex",
            Self::Edge(..) => "a line edge",
        }
    }
}

/// **`reading`'s link reading `read`**: a vertex's link at the vertex,
/// an edge's at its middle, reading a vertex by [`topo::Link::offset`]
/// and an edge by [`topo::Link::lowest_on`]. A reading in band refuses
/// escalated, carrying the reading; a link that does not read refuses
/// typed, naming why as the reading cell's class.
fn link_reads<T: geom_brep::ScalarLanes>(
    reading: Cell<'_, '_, T>,
    read: Cell<'_, '_, T>,
    band: Band,
) -> Result<T, PrimitiveRefusal> {
    // The link is a reading within its own body; the other cell's
    // points, in the reader's frame, are asked of it in that body's
    // coordinates.
    let (at, cell) = match reading {
        Cell::Vertex(at, cell) => (at, cell),
        Cell::Edge([start, end], cell) => (start.mid(end), cell),
    };
    let own = |p| cell.seat().into_own(p).map_err(PrimitiveRefusal::Motion);
    let read = match read {
        Cell::Vertex(at, cell) => Cell::Vertex(own(at)?, cell),
        Cell::Edge([start, end], cell) => Cell::Edge([own(start)?, own(end)?], cell),
    };
    let got = cell
        .link(at, band)
        .map_err(LinkRefusal::from)
        .and_then(|link| match read {
            Cell::Vertex(at, _) => link.offset(at, band),
            Cell::Edge(ends, _) => link.lowest_on((ends[0], ends[1]), band),
        });
    got.or_else(|why| {
        let class = match why {
            LinkRefusal::Undecided(source) => {
                return Err(PrimitiveRefusal::Escalated(source));
            }
            // One control ([`TouchUnread::Curved`], what
            // [`TouchUnread::curved_unread`] reads): a curved
            // cell the planar reading does not reach, whichever cause.
            LinkRefusal::Unread(TouchUnread::Curved(_)) => match reading {
                Cell::Vertex(..) => NO_CORNER,
                Cell::Edge(..) => NO_WEDGE,
            },
            LinkRefusal::Unread(TouchUnread::InBand | TouchUnread::PieceInBand) => {
                "a cell whose material does not read at this tolerance"
            }
            LinkRefusal::Unread(TouchUnread::Unanalysed) => {
                "a cell whose faces do not close around it"
            }
            LinkRefusal::Unread(TouchUnread::Degenerate) => {
                "a cell where two of its faces lie on each other"
            }
            LinkRefusal::Unread(TouchUnread::ChordScale) => {
                "a cell with an edge too long or too short to measure"
            }
            LinkRefusal::Unread(TouchUnread::EdgeTangent(_) | TouchUnread::OffInterior) => {
                "a cell on a curved edge whose direction does not read there"
            }
            LinkRefusal::Unread(TouchUnread::NormalFault(_)) => {
                "a cell where one of its faces has no normal the kernel can read"
            }
            LinkRefusal::Unread(TouchUnread::Corrupt) => "a cell whose topology does not read",
            LinkRefusal::Unread(TouchUnread::LoneLoop) => {
                "a cell on a face with a loop that is a lone vertex"
            }
            LinkRefusal::Unread(TouchUnread::PendingFace) => {
                "a cell on a face that has no surface yet"
            }
        };
        unsupported_as("gap", class, read.class())
    })
}

/// **How far `at` stands out of a face's material**, along its outward
/// normal: the signed offset from a plane, and from a sphere or a
/// cylinder the signed distance to its carrier, positive away from a
/// ball's or a pin's material and toward a socket's or a bore's centre
/// ([`topo::Round::offset`]).
fn face_offset<T: Decide>(face: &Carrier<'_, T>, at: Point3<T>) -> Result<T, PrimitiveRefusal> {
    match (face, round_of(face)) {
        (_, Some(round)) => round.offset(at).map_err(|_| at_the_axis(face, AXIS_VERTEX)),
        (
            Carrier::Plane {
                origin, outward, ..
            },
            None,
        ) => Ok(outward.vec().dot(at - *origin)),
        _ => unreachable!("the arm matched a face"),
    }
}

/// **A measured value, refused when it is not finite** — the ruled
/// door [`crate::expr::eval`] applies to a document expression,
/// [`crate::expr::refuse_non_finite`], applied to a measure for the same
/// reason: a measure is a number a reader believes, and an assertion
/// over `inf` would report a verdict about nothing.
pub(crate) fn finite<T: Decide>(value: T) -> Result<T, PrimitiveRefusal> {
    crate::expr::refuse_non_finite(value).map_err(PrimitiveRefusal::NonFinite)
}

/// **Why an observed variable has no reading** in an evaluation.
#[derive(Debug, Clone, PartialEq)]
pub enum ObservedRefusal {
    /// A measure defining an output it reads has no value: it failed,
    /// is poisoned, or did not run.
    Measure(super::NodeStanding),
    /// Its definition refused, or it reads a variable with no binding.
    Expr(crate::expr::EvalError),
}

impl crate::Say for ObservedRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Measure(standing) => say!(f, Said(&standing, by)),
            Self::Expr(source) => say!(f, Said(source, by)),
        }
    }
}

/// Its sentence, each node said by tag.
impl core::fmt::Display for ObservedRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for ObservedRefusal {}

/// **`var` read at `dim`, measured values bound**: an observed
/// variable's measure outputs are bound from `results` (the values the
/// measures computed in this evaluation), and every observed definition
/// over them is evaluated over those, at `env`'s scalar; every other
/// variable reads `env`'s binding. A variable that is not observed is
/// `env`'s reading of it. `env` itself is never written: a
/// construction's environment holds no measured value
/// ([`crate::Doc::var_env`]).
///
/// # Errors
///
/// [`ObservedRefusal::Measure`] when a measure under `var` has no value
/// in `results`, and [`ObservedRefusal::Expr`] when an evaluation over
/// the bound values refuses.
pub(crate) fn observe<T: topo::AtRestPolicy + Decide, P>(
    doc: &crate::Doc<P>,
    env: &crate::expr::VarEnv<T>,
    results: &super::results::Results<'_, T>,
    var: crate::VarId,
    dim: crate::Dimension,
) -> Result<T, ObservedRefusal> {
    use crate::expr::ParamValue;
    use std::collections::BTreeSet;
    let outputs = doc.observed_outputs(var);
    if outputs.is_empty() {
        // A count (an assertion's bound over a count of solids) is read
        // exactly, then promoted as `count_to_scalar` promotes it.
        return if dim == crate::Dimension::Count {
            crate::expr::eval_var_count(var, env).and_then(crate::expr::count_to_scalar)
        } else {
            crate::expr::eval_var(var, dim, env)
        }
        .map_err(ObservedRefusal::Expr);
    }
    // A measure's output read directly is the value the measure
    // computed, which passed the non-finite door at the measure.
    if outputs == [var] {
        return measured(doc, results, var);
    }
    // The measured values bound over `env`, then every definition under
    // `var` that reads one re-bound in definition order: the same step
    // that binds every definition of a construction's environment.
    let mut local = env.clone();
    let mut touched: BTreeSet<crate::VarId> = BTreeSet::new();
    for &output in &outputs {
        let Some(at_dim) = doc.var(output).and_then(|held| held.kind().dimension()) else {
            continue;
        };
        let value = measured(doc, results, output)?;
        local.refused.remove(&output);
        local
            .bindings
            .insert(output, ParamValue::Continuous { dim: at_dim, value });
        touched.insert(output);
    }
    let under = definitions_under(doc, var);
    for id in doc.definition_order() {
        if !under.contains(&id) {
            continue;
        }
        let mut reads = Vec::new();
        for expr in doc.var(id).map_or_else(Vec::new, |held| held.def().exprs()) {
            expr.var_reads(&mut reads);
        }
        if reads.iter().any(|read| touched.contains(&read.var)) {
            doc.bind_definition(id, &mut local);
            touched.insert(id);
        }
    }
    crate::expr::eval_var(var, dim, &local).map_err(ObservedRefusal::Expr)
}

/// **`formula` evaluated with measured values bound**: [`observe`] for
/// each observed variable it reads, every other read `env`'s. The door
/// a reader outside the document takes to a measurement's value that no
/// variable holds — `Recording::measure`'s `value` before an assertion
/// lowers it.
///
/// # Errors
///
/// As [`observe`].
pub(crate) fn observe_formula<T: topo::AtRestPolicy + Decide, P>(
    doc: &crate::Doc<P>,
    env: &crate::expr::VarEnv<T>,
    results: &super::results::Results<'_, T>,
    formula: &crate::Formula,
) -> Result<T, ObservedRefusal> {
    let mut reads = Vec::new();
    formula.var_reads(&mut reads);
    let mut local = env.clone();
    for crate::expr::VarRead { var: read, dim, .. } in reads {
        if doc.observed_outputs(read).is_empty() {
            continue;
        }
        let value = observe(doc, env, results, read, dim)?;
        local
            .bindings
            .insert(read, crate::expr::ParamValue::Continuous { dim, value });
    }
    crate::expr::eval(formula, &local).map_err(ObservedRefusal::Expr)
}

/// **The defined variables `var`'s value is computed through**: `var`
/// itself when it is defined, and every definition its definitions
/// read, transitively.
fn definitions_under<P>(
    doc: &crate::Doc<P>,
    var: crate::VarId,
) -> std::collections::BTreeSet<crate::VarId> {
    let mut under = std::collections::BTreeSet::new();
    let mut stack = vec![var];
    while let Some(at) = stack.pop() {
        let exprs = doc.var(at).map_or_else(Vec::new, |held| held.def().exprs());
        if exprs.is_empty() {
            continue;
        }
        if !under.insert(at) {
            continue;
        }
        let mut reads = Vec::new();
        for expr in exprs {
            expr.var_reads(&mut reads);
        }
        stack.extend(reads.into_iter().map(|read| read.var));
    }
    under
}

/// **What the measure defining `output` computed in this run.**
fn measured<T: topo::AtRestPolicy + Decide, P>(
    doc: &crate::Doc<P>,
    results: &super::results::Results<'_, T>,
    output: crate::VarId,
) -> Result<T, ObservedRefusal> {
    let Some(node) = doc.operation_of(output) else {
        return Err(ObservedRefusal::Expr(
            crate::expr::EvalError::UnresolvedVar { var: output },
        ));
    };
    let value = super::usable_in(results.get(&node), node, || {
        super::NodeStanding::NotInDocument { node }
    })
    .map_err(ObservedRefusal::Measure)?;
    match &value.payload {
        super::ValuePayload::Measure { value, .. } => Ok(*value),
        _ => Err(ObservedRefusal::Expr(crate::expr::EvalError::OutputRead {
            var: output,
        })),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use geom_core::Vec3;

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).expect("the witness tolerance is a band")
    }

    fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
        Point3::new(x, y, z)
    }

    fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
        Vec3::new(x, y, z)
    }

    fn plane(origin: Point3<f64>, outward: Vec3<f64>) -> Carrier<'static, f64> {
        let (u, w) = outward.orthonormal_basis();
        let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
        let corners = corners.map(|(x, y)| origin + (u * x + w * y) * 5.0);
        Carrier::Plane {
            origin,
            normal: geom::stated_direction(outward),
            outward: OutwardNormal::from_chart(outward, geom_brep::FaceSense::ALONG),
            reach: 10.0,
            face: FlatFace {
                seat: Seat::own(nobody()),
                cover: geom::cover::Cover::points(corners.to_vec()).expect("finite corners"),
                mean: topo::FaceMean {
                    at: origin,
                    offset: v(0.0, 0.0, 0.0),
                },
            },
        }
    }

    /// A body holding nothing, so a cell's link off it refuses: the face
    /// arms read no cell's link.
    fn nobody() -> &'static Body<f64> {
        Box::leak(Box::new(Body::new()))
    }

    /// **A face whose area does not read has a mean known only to lie among
    /// its heights**: the whole of them at an enclosure, and one of them at a
    /// point scalar.
    #[test]
    fn a_face_with_no_centroid_has_a_mean_among_its_heights() {
        fn mean<T: Decide>(of: impl Fn(f64) -> T) -> T {
            let at = |x: f64, y: f64| Point3::new(of(x), of(y), of(0.0));
            let corners = vec![at(1.0, 0.0), at(3.0, 0.0), at(1.0, 2.0)];
            let face = FlatFace {
                seat: Seat::own(Box::leak(Box::new(Body::new()))),
                cover: geom::cover::Cover::points(corners).expect("finite corners"),
                mean: topo::FaceMean {
                    at: at(1.0, 0.0),
                    offset: Vec3::zero().map(|_: T| geom_core::poison()),
                },
            };
            let tilt = Vec3::new(of(0.25), of(0.0), of(0.0));
            let mean = face.mean(at(0.0, 0.0), tilt).expect("a face that reads");
            assert!(mean.is_bounded());
            mean
        }
        let boxed: geom_core::Interval = mean(geom_core::Real::from_f64);
        let (lo, hi) = {
            use geom_core::test_support::RawEnds as _;
            (boxed.lo(), boxed.hi())
        };
        assert!(lo <= 0.25 && hi >= 0.75, "[{lo}, {hi}]");
        assert!((0.25..=0.75).contains(&mean(f64::from)));
    }

    /// **A split's tool reads a line edge parallel to it by its signed
    /// offset, and refuses one that tilts across it**: the line in the
    /// plane reads zero by `gap` and `distance`, in either seat; a
    /// parallel line a quarter above reads `+0.25` by `gap` and `0.25` by
    /// `distance`, one a quarter below `-0.25` and `0.25`; a line with
    /// one end on the plane and one off, and a line crossing it, refuse
    /// `NotParallel` by both. *Breaks if* a line touching the plane at
    /// one end reads zero, a crossing line reads a number, or the gap
    /// loses its sign.
    #[test]
    fn a_tool_plane_reads_a_parallel_line_by_its_signed_offset_and_refuses_a_tilted_one() {
        let tool = Carrier::Pose {
            pose: Pose::Plane {
                through: p(4.0, 1.0, 0.0),
                normal: UnitVec3::exact_y(),
            },
            beside: None,
        };
        for (what, y0, y1, want) in [
            ("in the plane", 1.0, 1.0, Some(0.0)),
            ("a quarter above", 1.25, 1.25, Some(0.25)),
            ("a quarter below", 0.75, 0.75, Some(-0.25)),
            ("one end off", 1.0, 1.5, None),
            ("crossing", 0.5, 1.5, None),
        ] {
            let l = line(p(4.0, y0, 0.0), p(4.0, y1, 1.0));
            for (seat, a, b) in [("tool first", &tool, &l), ("line first", &l, &tool)] {
                let (g, d) = (gap(a, b, band()), distance(a, b, band()));
                match want {
                    Some(w) => {
                        let (g, d) = (g.expect("a parallel line reads"), d.expect("reads"));
                        assert!((g - w).abs() < 1e-12, "{what}, {seat}: gap {g}, not {w}");
                        assert!((d - w.abs()).abs() < 1e-12, "{what}, {seat}: distance {d}");
                    }
                    None => {
                        assert!(
                            matches!(g, Err(PrimitiveRefusal::NotParallel { .. }))
                                && matches!(d, Err(PrimitiveRefusal::NotParallel { .. })),
                            "{what}, {seat}: {g:?}, {d:?}"
                        );
                    }
                }
            }
        }
    }

    fn line(start: Point3<f64>, end: Point3<f64>) -> Carrier<'static, f64> {
        Carrier::Line {
            dir: UnitVec3::chord(end - start).0,
            ends: Some([start, end]),
            cell: CellOf::Edge(Seat::own(nobody()), topo::entity::EdgeKey::default()),
        }
    }

    fn vertex(at: Point3<f64>) -> Carrier<'static, f64> {
        Carrier::Point {
            at,
            cell: CellOf::Vertex(Seat::own(nobody()), topo::entity::VertexKey::default()),
        }
    }

    /// **A distance that a gap could read says to ask for one, and no
    /// other does**: over a flat, a round and a ball face, a straight edge
    /// and a vertex, a pair that `distance` has no row for names a gap
    /// exactly where `gap` has one. An angle names what an angle reads.
    ///
    /// Red where a row added to either table leaves the sentence behind.
    /// Pairs of edges and vertices alone are left out: their gap is read
    /// off a body's link.
    #[test]
    fn an_unread_distance_names_a_gap_where_a_gap_reads_the_pair() {
        let up = v(0.0, 0.0, 1.0);
        let faces = [
            plane(p(0.0, 0.0, 0.0), up),
            pin(p(0.0, 0.0, 3.0), v(1.0, 0.0, 0.0), 0.5, true),
            ball(p(0.0, 0.0, 7.0), 0.5, true),
        ];
        let cells = [
            line(p(0.0, 0.0, 9.0), p(1.0, 0.0, 9.0)),
            vertex(p(0.0, 0.0, 11.0)),
        ];
        let mut named = Vec::new();
        for face in &faces {
            for other in faces.iter().chain(&cells) {
                for (a, b) in [(face, other), (other, face)] {
                    let Err(PrimitiveRefusal::Unsupported(said)) = distance(a, b, band()) else {
                        continue;
                    };
                    let no_row = MeasureUnsupported::Pair {
                        verb: "gap",
                        a: a.class(),
                        b: b.class(),
                    };
                    let reads = !matches!(
                        gap(a, b, band()),
                        Err(PrimitiveRefusal::Unsupported(refused)) if refused == no_row
                    );
                    let says = said.to_string();
                    assert_eq!(says.contains("ask for a gap"), reads, "{says}");
                    named.push(reads);
                }
            }
        }
        assert!(named.contains(&true) && named.contains(&false), "{named:?}");
        let Err(PrimitiveRefusal::Unsupported(said)) = angle(&faces[0], &faces[1]) else {
            panic!("an angle reads no round face")
        };
        assert_eq!(
            said.to_string(),
            "an angle cannot be measured between a plane face and a cylinder face. \
             Recourse: pick two flat faces, or two straight edges"
        );
    }

    /// The facing of the pose `outer` and `inner`'s gap is read in.
    fn facing(
        outer: &Carrier<'_, f64>,
        inner: &Carrier<'_, f64>,
    ) -> Option<geom_brep::MaterialPairing> {
        match pose(outer, inner, band())? {
            geom_brep::CarrierPose::Planes(planes) => planes.facing(band()).ok(),
            geom_brep::CarrierPose::Rounds(rounds) => Some(rounds.facing()),
            geom_brep::CarrierPose::PlaneRound(plane_round) => Some(plane_round.facing()),
        }
    }

    fn read(outer: &Carrier<'_, f64>, inner: &Carrier<'_, f64>) -> f64 {
        gap(outer, inner, band()).unwrap_or_else(|e| panic!("the gap reads: {e:?}"))
    }

    fn close(got: f64, want: f64, what: &str) {
        assert!((got - want).abs() < 1e-12, "{what}: {got}, not {want}");
    }

    /// **A vertex or a line edge on a face reads the face's signed
    /// offset, in either seat**: zero on it, positive off its material,
    /// negative in it, for a plane, a ball, a socket, a pin and a bore.
    /// An edge reads at its lowest point: an end on a plane, a socket or
    /// a bore, and where it passes nearest the centre or the axis on a
    /// ball or a pin. Red if a seat flips the sign, if a concave face
    /// reads as a convex one, or if an edge reads at its higher end or
    /// across a ball at its ends.
    #[test]
    fn a_face_reads_a_vertex_or_an_edge_by_its_outward_normal() {
        let floor = plane(p(0.0, 0.0, 1.0), v(0.0, 0.0, 1.0));
        for h in [0.0, 0.01, -0.01] {
            let at = vertex(p(0.3, -0.2, 1.0 + h));
            close(
                read(&floor, &at),
                h,
                "a vertex over the floor, outer the face",
            );
            close(
                read(&at, &floor),
                h,
                "a vertex over the floor, outer the vertex",
            );
            let tilted = line(p(0.0, 0.0, 1.0 + h), p(1.0, 0.0, 1.5 + h));
            close(
                read(&floor, &tilted),
                h,
                "a tilted edge reads at its lower end",
            );
            close(read(&tilted, &floor), h, "and in either seat");
        }
        let sphere = |convex| Carrier::Sphere {
            center: p(0.0, 0.0, 0.0),
            reach: 1.0,
            round: topo::Round::sphere(p(0.0, 0.0, 0.0), 1.0, convex),
        };
        let axis = geom::Line {
            origin: p(0.0, 0.0, 0.0),
            dir: geom::stated_direction(v(0.0, 0.0, 1.0)),
        };
        let cylinder = |convex| Carrier::Cylinder {
            axis,
            reach: 5.0,
            round: topo::Round::cylinder(axis, 1.0, convex),
        };
        let out = vertex(p(1.01, 0.0, 0.0));
        close(read(&sphere(true), &out), 0.01, "outside a ball");
        close(read(&sphere(false), &out), -0.01, "in a socket's material");
        close(read(&cylinder(true), &out), 0.01, "outside a pin");
        close(read(&out, &cylinder(false)), -0.01, "in a bore's material");
        let ruling = line(p(0.99, 0.0, -1.0), p(0.99, 0.0, 1.0));
        close(
            read(&cylinder(true), &ruling),
            -0.01,
            "a ruling inside a pin",
        );
        close(
            read(&ruling, &cylinder(false)),
            0.01,
            "a ruling inside a bore's hollow",
        );
        // An edge across the axis, passing it at 0.5: its least is there
        // against a ball or a pin, and at an end against a socket or a bore.
        let across = line(p(-2.0, 0.5, 0.3), p(2.0, 0.5, 0.3));
        let far = 1.0 - 4.25_f64.sqrt();
        close(read(&cylinder(true), &across), -0.5, "an edge across a pin");
        close(
            read(&across, &cylinder(false)),
            far,
            "an edge across a bore",
        );
        let rel = (0.25_f64 + 0.09).sqrt();
        close(
            read(&sphere(true), &across),
            rel - 1.0,
            "an edge through a ball",
        );
        close(
            read(&across, &sphere(false)),
            1.0 - (4.34_f64).sqrt(),
            "an edge through a socket",
        );
    }

    /// **A vertex or an edge whose link does not read refuses typed**,
    /// naming the reading cell: an edge reading a vertex in either seat,
    /// and a vertex reading a vertex, each off a body holding neither. The links themselves are
    /// `topo::link`'s rows, and the real bodies' are
    /// `gap_reads_vertex_and_edge_cells`. Red if a cell with no link reads
    /// a number, or an edge stops reading a vertex in the vertex's seat.
    #[test]
    fn a_cell_with_no_link_refuses_naming_the_reading_cell() {
        let edge = line(p(0.0, -1.0, 0.0), p(0.0, 1.0, 0.0));
        let tip = vertex(p(0.01, 0.5, -0.5));
        let refused =
            |outer: &Carrier<'_, f64>, inner: &Carrier<'_, f64>| match gap(outer, inner, band()) {
                Err(PrimitiveRefusal::Unsupported(MeasureUnsupported::Pair { a, .. })) => a,
                other => panic!("refused typed: {other:?}"),
            };
        assert_eq!(refused(&edge, &tip), NO_WEDGE, "the edge reads the vertex");
        assert_eq!(refused(&tip, &edge), NO_WEDGE, "in either seat");
        assert_eq!(
            refused(&tip, &vertex(p(0.0, 0.0, 0.0))),
            "a cell whose topology does not read"
        );
        assert_eq!(
            refused(&edge, &line(p(1.0, 0.0, 0.0), p(2.0, 0.0, 0.0))),
            NO_WEDGE
        );
    }

    /// **`angle` reads a line edge whose ends do not read**: the gap's
    /// arms read the ends, the angle only the direction. Red if a line
    /// edge needs its ends to be a [`Carrier::Line`].
    #[test]
    fn an_angle_reads_a_line_edge_without_its_ends() {
        let bare = |dir| Carrier::<f64>::Line {
            dir,
            ends: None,
            cell: CellOf::Edge(Seat::own(nobody()), topo::entity::EdgeKey::default()),
        };
        let (x, y) = (UnitVec3::exact_x(), UnitVec3::exact_y());
        let got = angle(&bare(x), &bare(y)).unwrap_or_else(|e| panic!("the angle reads: {e:?}"));
        close(got, core::f64::consts::FRAC_PI_2, "a right angle");
        assert!(
            matches!(
                gap(&bare(x), &bare(y), band()),
                Err(PrimitiveRefusal::Unsupported(MeasureUnsupported::Pair {
                    a: "a line edge whose ends do not read",
                    ..
                }))
            ),
            "the gap refuses typed"
        );
    }

    fn pin(
        origin: Point3<f64>,
        axis: Vec3<f64>,
        radius: f64,
        convex: bool,
    ) -> Carrier<'static, f64> {
        let axis = geom::Line {
            origin,
            dir: geom::stated_direction(axis),
        };
        Carrier::Cylinder {
            axis,
            reach: 10.0,
            round: topo::Round::cylinder(axis, radius, convex),
        }
    }

    fn ball(center: Point3<f64>, radius: f64, convex: bool) -> Carrier<'static, f64> {
        Carrier::Sphere {
            center,
            reach: radius,
            round: topo::Round::sphere(center, radius, convex),
        }
    }

    /// **A curved face reads against a plane or another round face by
    /// both faces' material sides**, each pair at zero where it touches
    /// and by its clearance where it stands off: a rod and a ball on a
    /// plate, a key under a bore's crown, a stadium's flat into its
    /// round end, a slot's flat into its round end; two rods side by
    /// side, two balls, a pin in a bore read either way round, two
    /// coaxial rods end to end and a thin rod inside a fat one. An
    /// opposed pair reads the same in either role order, an aligned one
    /// negates. Red if two touching rods read `−2r`, a plane and a round
    /// face have no arm, a stadium reads `−2r`, or a role swap keeps an
    /// aligned pair's sign.
    #[test]
    fn a_round_face_reads_by_both_material_sides() {
        let x = v(1.0, 0.0, 0.0);
        let z = v(0.0, 0.0, 1.0);
        let top = plane(p(0.0, 0.0, 0.0), z);
        let r = 0.5;
        // (what, the round face for a standoff `s`, opposed)
        type Round = fn(f64, f64) -> Carrier<'static, f64>;
        let on_the_plate: [(&str, Round, bool); 6] = [
            (
                "a rod on a plate",
                |r, s| pin(p(0.0, 0.0, r + s), v(1.0, 0.0, 0.0), r, true),
                true,
            ),
            (
                "a ball on a plate",
                |r, s| ball(p(0.0, 0.0, r + s), r, true),
                true,
            ),
            (
                "a key under a bore's crown",
                |r, s| pin(p(0.0, 0.0, s - r), v(1.0, 0.0, 0.0), r, false),
                true,
            ),
            (
                "a stadium's flat into its round end",
                |r, s| pin(p(0.0, 0.0, s - r), v(1.0, 0.0, 0.0), r, true),
                false,
            ),
            (
                "a slot's flat into its round end",
                |r, s| pin(p(0.0, 0.0, r + s), v(1.0, 0.0, 0.0), r, false),
                false,
            ),
            (
                "a socket's flat into its round",
                |r, s| ball(p(0.0, 0.0, r + s), r, false),
                false,
            ),
        ];
        for (what, round, opposed) in on_the_plate {
            for s in [0.0, 0.1, -0.1] {
                let face = round(r, s);
                // The key, the stadium and the socket stand off as their
                // crown rises; the others as their centre does.
                let want = s;
                close(
                    read(&top, &face),
                    want,
                    &format!("{what} at {s}, the plate outer"),
                );
                let swapped = if opposed { want } else { -want };
                close(
                    read(&face, &top),
                    swapped,
                    &format!("{what} at {s}, the round outer"),
                );
            }
        }
        let (r1, r2) = (0.5, 0.3);
        for s in [0.0, 0.1, -0.1] {
            let d = r1 + r2 + s;
            for (a, b, what) in [
                (
                    pin(p(0.0, 0.0, 0.0), z, r1, true),
                    pin(p(d, 0.0, 0.0), z, r2, true),
                    "two rods side by side",
                ),
                (
                    ball(p(0.0, 0.0, 0.0), r1, true),
                    ball(p(d, 0.0, 0.0), r2, true),
                    "two balls",
                ),
            ] {
                close(read(&a, &b), s, &format!("{what} at {s}"));
                close(read(&b, &a), s, &format!("{what} at {s}, swapped"));
            }
            // A pin of r2 in a bore of r1 + s, off its axis by r1 − r2.
            let bore = pin(p(0.0, 0.0, 0.0), z, r1 + s, false);
            let inside = pin(p(r1 - r2, 0.0, 0.0), z, r2, true);
            close(read(&bore, &inside), s, &format!("a pin in a bore at {s}"));
            close(
                read(&inside, &bore),
                s,
                &format!("a pin in a bore at {s}, swapped"),
            );
            // Nested and aligned: the inner sticks out by `s`.
            let fat = pin(p(0.0, 0.0, 0.0), z, 1.0, true);
            let thin = pin(p(0.7 + s, 0.0, 0.0), z, 0.3, true);
            close(
                read(&fat, &thin),
                s,
                &format!("a thin rod inside a fat one at {s}"),
            );
            let end = pin(p(0.0, 0.0, 0.0), x, r1, true);
            let on = pin(p(3.0, 0.0, 0.0), x, r1 + s, true);
            close(
                read(&end, &on),
                s,
                &format!("two coaxial rods end to end at {s}"),
            );
            close(
                read(&on, &end),
                -s,
                &format!("two coaxial rods end to end at {s}, swapped"),
            );
        }
    }

    /// **A role swap keeps an opposed round pair and negates an aligned
    /// one, off the axis**, for every pair of senses in every
    /// configuration, each read where it neither touches nor sits on one
    /// axis (`d ≠ 0`). Red if an arm reads a pair by its senses alone,
    /// or the swap of a nested pair is read as an external one.
    #[test]
    fn a_role_swap_keeps_an_opposed_round_pair_and_negates_an_aligned_one() {
        let z = v(0.0, 0.0, 1.0);
        let at = |x: f64, r: f64, convex: bool| pin(p(x, 0.0, 0.0), z, r, convex);
        for (what, a, b, opposed) in [
            (
                "two rods apart",
                at(0.0, 0.5, true),
                at(1.0, 0.3, true),
                true,
            ),
            (
                "two bores apart",
                at(0.0, 0.5, false),
                at(1.0, 0.3, false),
                true,
            ),
            (
                "a rod in a bore's wall",
                at(0.0, 0.5, false),
                at(1.0, 0.3, true),
                false,
            ),
            (
                "a thin rod in a fat one",
                at(0.0, 1.0, true),
                at(0.2, 0.3, true),
                false,
            ),
            (
                "a small hollow in a big one",
                at(0.0, 1.0, false),
                at(0.2, 0.3, false),
                false,
            ),
            (
                "a pin in a bore",
                at(0.0, 1.0, false),
                at(0.2, 0.3, true),
                true,
            ),
            (
                "a hole through a rod",
                at(0.0, 1.0, true),
                at(0.2, 0.3, false),
                true,
            ),
        ] {
            let (ab, ba) = (read(&a, &b), read(&b, &a));
            assert!(ab.abs() > 1e-6, "{what}: a reading off the touch, {ab}");
            let want = if opposed { ab } else { -ab };
            close(ba, want, &format!("{what}: swapped against {ab}"));
            let facing_as = if opposed {
                geom_brep::MaterialPairing::Opposed
            } else {
                geom_brep::MaterialPairing::Aligned
            };
            for (order, x, y) in [("a first", &a, &b), ("b first", &b, &a)] {
                assert_eq!(
                    facing(x, y),
                    Some(facing_as),
                    "{what}, {order}: the facing the swap shows"
                );
            }
        }
    }

    /// **A plane pair's and a plane and a round face's facing is the
    /// pose's, and a pair the gap reads in no pose has none.** Two plates
    /// face to face are opposed and a flush pair aligned, read over the
    /// arm their parallelism was decided on; a ball on a plate and a pin
    /// on one are opposed in either seat, a socket centred over a plate is
    /// aligned, and a bore centred under one opposed. Two plates at 120° whose outward normals point
    /// apart, which a pairing read at one point called opposed, have no
    /// pose: the gap refuses them not parallel, and so does the facing.
    /// Red if the facing is read at a point of one face, or past a pose
    /// that refused.
    #[test]
    fn the_facing_of_two_faces_is_the_pose_their_gap_is_read_in() {
        let x = v(1.0, 0.0, 0.0);
        let z = v(0.0, 0.0, 1.0);
        let floor = plane(p(0.0, 0.0, 0.0), z);
        let tilt = (2.0 * core::f64::consts::FRAC_PI_3).sin_cos();
        for (what, a, b, want) in [
            (
                "two plates face to face",
                floor.clone(),
                plane(p(0.0, 0.0, 0.1), -z),
                Some(geom_brep::MaterialPairing::Opposed),
            ),
            (
                "a flush pair",
                floor.clone(),
                plane(p(0.0, 0.0, 0.1), z),
                Some(geom_brep::MaterialPairing::Aligned),
            ),
            (
                "a ball on a plate",
                floor.clone(),
                ball(p(0.0, 0.0, 1.0), 0.5, true),
                Some(geom_brep::MaterialPairing::Opposed),
            ),
            (
                "a pin on a plate",
                floor.clone(),
                pin(p(0.0, 0.0, 1.0), x, 0.5, true),
                Some(geom_brep::MaterialPairing::Opposed),
            ),
            (
                "a socket over a plate",
                floor.clone(),
                ball(p(0.0, 0.0, 1.0), 0.5, false),
                Some(geom_brep::MaterialPairing::Aligned),
            ),
            (
                "a bore under a plate",
                floor.clone(),
                pin(p(0.0, 0.0, -1.0), x, 0.5, false),
                Some(geom_brep::MaterialPairing::Opposed),
            ),
            (
                "two plates at 120 degrees",
                floor.clone(),
                plane(p(0.0, 0.0, 0.1), v(tilt.0, 0.0, tilt.1)),
                None,
            ),
        ] {
            for (order, x, y) in [("plate first", &a, &b), ("plate second", &b, &a)] {
                assert_eq!(facing(x, y), want, "{what}, {order}");
            }
        }
    }

    /// **A round face's centre or axis on the other carrier refuses**:
    /// which side of it the centre lies is the configuration the gap
    /// reads, and in band it is not decided. Red if a centre on a plane,
    /// or a rod's axis on another rod's wall, reads a number.
    #[test]
    fn a_round_centre_on_the_other_carrier_refuses() {
        let z = v(0.0, 0.0, 1.0);
        let top = plane(p(0.0, 0.0, 0.0), z);
        for (outer, inner, what) in [
            (
                top.clone(),
                ball(p(0.0, 0.0, 1e-12), 0.5, true),
                "a ball centred on a plate",
            ),
            (
                pin(p(0.0, 0.0, 0.0), z, 1.0, true),
                pin(p(1.0, 0.0, 0.0), z, 0.3, true),
                "a rod's axis on another's wall",
            ),
        ] {
            assert!(
                gap(&outer, &inner, band()).is_err(),
                "{what}: {:?}",
                gap(&outer, &inner, band())
            );
        }
    }

    // --- R1 review probes (PR 6103) -----------------------------------

    /// R1 probe: a thin rod internally tangent inside a fat one is an
    /// ALIGNED (nested) pair, so the PR's role-swap rule says reading it
    /// with the thin rod as `outer` negates the fat-outer reading (0 at
    /// the touch). Red: the swapped read classifies the pair "external"
    /// (the fat's axis lies outside the thin's carrier) and reads −2r.
    #[test]
    fn r1_probe_a_nested_rod_read_thin_outer_reads_zero_at_its_touch() {
        let z = v(0.0, 0.0, 1.0);
        let fat = pin(p(0.0, 0.0, 0.0), z, 1.0, true);
        let thin = pin(p(0.7, 0.0, 0.0), z, 0.3, true);
        close(read(&fat, &thin), 0.0, "fat outer");
        close(
            read(&thin, &fat),
            0.0,
            "thin outer: nested is aligned, -0 = 0",
        );
    }

    /// R1 probe: the same for two balls.
    #[test]
    fn r1_probe_a_nested_ball_read_small_outer_reads_zero_at_its_touch() {
        let big = ball(p(0.0, 0.0, 0.0), 1.0, true);
        let small = ball(p(0.7, 0.0, 0.0), 0.3, true);
        close(read(&big, &small), 0.0, "big outer");
        close(read(&small, &big), 0.0, "small outer");
    }

    /// R1 probe: the ruling's margin at a tangency is ±r, so a real
    /// touch never lands in band. A thin rod of r = 0.5 internally
    /// tangent inside a fat one of R = 1 (d = 0.5), read thin-outer:
    /// `geom_brep::PoseRead::RoundSide`'s margin is d − r_out = 0.5 − 0.5 = 0. Red: a
    /// real tangency refuses in band.
    #[test]
    fn r1_probe_a_real_touch_never_lands_in_band() {
        let z = v(0.0, 0.0, 1.0);
        let fat = pin(p(0.0, 0.0, 0.0), z, 1.0, true);
        let thin = pin(p(0.5, 0.0, 0.0), z, 0.5, true);
        close(read(&fat, &thin), 0.0, "fat outer");
        let swapped = gap(&thin, &fat, band());
        assert!(swapped.is_ok(), "thin outer, a real touch: {swapped:?}");
    }

    /// R1 probe: two bores side by side, tangent (a figure-eight hole):
    /// the concave twin of "two rods side by side". Red: two concave
    /// faces always read `r_out − r_in − d`, so the touch reads −2r_in,
    /// the very −2r the PR fixes for rods.
    #[test]
    fn r1_probe_two_bores_side_by_side_read_zero_at_their_touch() {
        let z = v(0.0, 0.0, 1.0);
        let (r1, r2) = (0.5, 0.3);
        let a = pin(p(0.0, 0.0, 0.0), z, r1, false);
        let b = pin(p(r1 + r2, 0.0, 0.0), z, r2, false);
        close(read(&a, &b), 0.0, "two bores side by side");
        close(read(&b, &a), 0.0, "two bores side by side, swapped");
    }

    /// R1 probe: nested hollows (a small bore internally tangent inside a
    /// big one) are aligned, so the swap negates: 0 at the touch either
    /// way. Red: the small-outer read is r_small − r_big − d = −2d.
    #[test]
    fn r1_probe_nested_hollows_swapped_read_zero_at_their_touch() {
        let z = v(0.0, 0.0, 1.0);
        let big = pin(p(0.0, 0.0, 0.0), z, 1.0, false);
        let small = pin(p(0.7, 0.0, 0.0), z, 0.3, false);
        close(read(&big, &small), 0.0, "big outer");
        close(read(&small, &big), 0.0, "small outer");
    }

    /// **Two endless lines pass at the length of their common
    /// perpendicular, and parallel ones at their separation**: two axes that
    /// meet at a right angle read zero, skew ones 0.2 apart read that, and
    /// two parallel ones 0.3 apart read that. An axis has no `distance`.
    #[test]
    fn two_axes_read_how_near_their_lines_pass() {
        let axis = |through, dir| Carrier::Pose {
            pose: Pose::Axis(crate::pose::AxisLine::through(through, dir)),
            beside: None,
        };
        let (x, z) = (
            geom_core::UnitVec3::exact_x(),
            geom_core::UnitVec3::exact_z(),
        );
        let a = axis(p(0.0, 0.0, 0.0), z);
        for (b, want, what) in [
            (axis(p(0.0, 0.0, 0.5), x), 0.0, "two axes that meet"),
            (axis(p(0.0, 0.2, 0.5), x), 0.2, "two skew axes"),
            (axis(p(0.0, 0.3, 0.0), z), 0.3, "two parallel axes"),
        ] {
            close(
                min_distance(&a, &b, band()).expect("reads").value,
                want,
                what,
            );
            assert!(distance(&a, &b, band()).is_err(), "{what}: no distance");
        }
    }

    /// **R2 probe: an aligned nested pair negates under a role swap.**
    /// A thin rod inside a fat one, touching inside (and standing out
    /// by `s`), read with the THIN one as outer: aligned, so the swap of
    /// `a_round_face_reads_by_both_material_sides`'s `s` is `-s`. The
    /// same for two balls nested and two bores nested.
    #[test]
    fn r2_probe_nested_pair_swapped_reads_minus_s() {
        let z = v(0.0, 0.0, 1.0);
        for s in [0.0, 0.1, -0.1] {
            let fat = pin(p(0.0, 0.0, 0.0), z, 1.0, true);
            let thin = pin(p(0.7 + s, 0.0, 0.0), z, 0.3, true);
            let got = gap(&thin, &fat, band());
            assert!(
                matches!(&got, Ok(g) if (g + s).abs() < 1e-12),
                "thin rod inside a fat one at {s}, thin outer: {got:?}, want {}",
                -s
            );
        }
    }

    #[test]
    fn r2_probe_nested_balls_swapped_reads_minus_s() {
        for s in [0.0, 0.1, -0.1] {
            let fat = ball(p(0.0, 0.0, 0.0), 1.0, true);
            let small = ball(p(0.7 + s, 0.0, 0.0), 0.3, true);
            let got = gap(&small, &fat, band());
            assert!(
                matches!(&got, Ok(g) if (g + s).abs() < 1e-12),
                "small ball inside a fat one at {s}, small outer: {got:?}"
            );
        }
    }

    /// Two bores nested (a small hole inside a big hole, tangent inside):
    /// aligned like the thin rod in the fat one; touching reads 0 in
    /// both orders.
    #[test]
    fn r2_probe_nested_bores_touch_reads_zero_either_way() {
        let z = v(0.0, 0.0, 1.0);
        let big = pin(p(0.0, 0.0, 0.0), z, 1.0, false);
        let small = pin(p(0.7, 0.0, 0.0), z, 0.3, false);
        let a = gap(&big, &small, band());
        let b = gap(&small, &big, band());
        assert!(
            matches!((&a, &b), (Ok(x), Ok(y)) if x.abs() < 1e-12 && y.abs() < 1e-12),
            "nested bores touching: big outer {a:?}, small outer {b:?}"
        );
    }

    /// Two bores side by side, their walls touching (the web between
    /// them zero): opposed, locally a face-to-face touch; reads 0.
    #[test]
    fn r2_probe_bores_side_by_side_touch_reads_zero() {
        let z = v(0.0, 0.0, 1.0);
        let a = pin(p(0.0, 0.0, 0.0), z, 0.5, false);
        let b = pin(p(0.8, 0.0, 0.0), z, 0.3, false);
        let x = gap(&a, &b, band());
        let y = gap(&b, &a, band());
        assert!(
            matches!((&x, &y), (Ok(x), Ok(y)) if x.abs() < 1e-12 && y.abs() < 1e-12),
            "two bores side by side touching: {x:?}, swapped {y:?}"
        );
    }

    /// A rod outside a bore, tangent to the hole from within the wall
    /// (the bore's material around it): the configuration the senses
    /// leave open for a convex x concave pair as well.
    #[test]
    fn r2_probe_rod_in_the_wall_touching_the_hole_reads_zero() {
        let z = v(0.0, 0.0, 1.0);
        let bore = pin(p(0.0, 0.0, 0.0), z, 0.5, false);
        let rod = pin(p(0.8, 0.0, 0.0), z, 0.3, true);
        let x = gap(&bore, &rod, band());
        assert!(
            matches!(&x, Ok(x) if x.abs() < 1e-12),
            "a rod in a bore's wall touching the hole: {x:?}"
        );
    }

    /// **R2 probe: a real touch lands in `geom_brep::PoseRead::RoundSide`'s band.** A
    /// rod of 0.3 inside one of 0.6, touching inside, read with the thin
    /// one as outer: the margin `d − r_out` is `0.3 − 0.3 = 0`, so the
    /// gap refuses at a tangency. Red if it refuses.
    #[test]
    fn r2_probe_a_nested_touch_is_not_in_band() {
        let z = v(0.0, 0.0, 1.0);
        let fat = pin(p(0.0, 0.0, 0.0), z, 0.6, true);
        let thin = pin(p(0.3, 0.0, 0.0), z, 0.3, true);
        let got = gap(&thin, &fat, band());
        assert!(got.is_ok(), "a touch refuses: {got:?}");
    }
}
