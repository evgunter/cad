//! **Two spans in one plane** (C5, `crates/geom-brep/README.md`, "Two
//! curves"; [`InOnePlane`]): where two edges of one plane record, or two
//! segments of one sketch plane, meet.
//!
//! **The type gives the plane.** A pair is held in one plane by how it is
//! made: from two edges on one record's key ([`InOnePlane::on_record`]), or
//! from two sketch segments ([`InOnePlane::in_sketch`]). Its fields are
//! private and there is no other door, so no reading decides coplanarity
//! and no caller asserts it.
//!
//! **Both spans are held in the plane's own coordinates**, `(x, y, 0)`. A
//! sketch segment is so already. An edge of a plane record is charted: its
//! points and directions lose their part along the plane's normal, which
//! is rounding of the coordinates' own size, and up to the band's zero
//! where the edge stands off its face. So every height, tilt and offset
//! from the plane is zero in the numbers, and what the table's in-plane
//! arms, the ends and the stretch rule measure is measured in the plane.
//! None of them has a second form for it. The chart stands at the first
//! span's start, so it rounds at the pair's size and not at its distance
//! from the origin. It keeps every parameter.
//!
//! **An end is the point its holder has**, a vertex's position or a
//! sketch's stored vertex, charted. It is read as a point against the
//! other span: its distance there is a length in the plane, and no zero of
//! the model that a measurement could contradict.
//!
//! **Lines, circles and ellipses only.** A plane record can also bound a
//! spline or a spiric, for which the table has no in-plane arm. Such a pair
//! is refused ([`PlanePairRefusal::NoArm`]) and is not handed to the 3-D
//! walk.

use geom::{Curve3, CurveKind, EllipseInvalid, Frame, StoresFoot, Surface};
use geom_core::{
    Affine3, ArcSweep, Band, Decide, Point2, Point3, Real, RigidMotion, Size, SizeRefusal,
    UnitVec2, UnitVec3, Vec2, Vec3,
};

use super::on_surface::Charted;
use super::pose::Coplanarity;
use super::{Hit, MeetFault, MeetRefusal, Meeting, Meetings, Method, Span, SpanEnd};
use crate::keys::SurfaceKey;
use crate::{SketchSegment, placed_ellipse};

/// **Two spans in one plane** (module docs), held in the plane's
/// coordinates.
#[derive(Clone)]
pub struct InOnePlane<'a, T: Real> {
    a: InPlane<'a, T>,
    b: InPlane<'a, T>,
}

/// A span in the plane's coordinates.
#[derive(Clone)]
struct InPlane<'a, T: Real> {
    carrier: Curve3<T>,
    params: (T, T),
    /// Its two ends as their holder has them; `None` for a span with no
    /// ends.
    ends: Option<[Point3<T>; 2]>,
    /// The edge it charts, whose points the answer is given in; `None` for
    /// a sketch segment, whose own coordinates these are.
    edge: Option<Span<'a, T>>,
}

/// Why two edges are not held in one plane ([`InOnePlane::on_record`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanePairRefusal {
    /// The edge's face is on another record than the plane.
    OffRecord {
        /// The edge's face's record.
        edge: SurfaceKey,
        /// The plane's record.
        plane: SurfaceKey,
    },
    /// The record is no plane.
    NoPlane {
        /// The record.
        record: SurfaceKey,
    },
    /// The table has no in-plane arm for the edge's carrier (module docs).
    NoArm {
        /// The carrier's kind.
        kind: CurveKind,
    },
}

/// **A sketch segment as a span of its plane** ([`InOnePlane::in_sketch`]).
#[derive(Clone, Debug)]
pub struct SketchSpan<T: Real> {
    carrier: Curve3<T>,
    params: (T, T),
    ends: Option<[Point3<T>; 2]>,
}

/// Why a sketch segment is no span ([`SketchSpan::of`]). A validated
/// profile's segment never refuses.
#[derive(Clone, Debug, PartialEq)]
pub enum SketchSpanRefusal {
    /// An arc's sweep has no decided sign, so it names no way round.
    NoTurn,
    /// An arc's radius is no size.
    Radius(SizeRefusal),
    /// One of an ellipse arc's semi-axes is no size.
    SemiAxis(SizeRefusal),
    /// An ellipse arc's principal direction decides no frame.
    Ellipse(EllipseInvalid),
}

impl SketchSpanRefusal {
    /// What the segment lacks, as a clause.
    #[must_use]
    pub const fn sentence(&self) -> &'static str {
        match self {
            Self::NoTurn => "which way an arc sweeps is not decided",
            Self::Radius(_) => "an arc's radius is not decided a length",
            Self::SemiAxis(_) => "an ellipse arc's semi-axis is not decided a length",
            Self::Ellipse(_) => "an ellipse arc's principal direction does not decide a frame",
        }
    }
}

impl<T: Decide> SketchSpan<T> {
    /// **`segment` as a span**, its far vertex `end` as its holder stores it
    /// (a [`crate::SketchLine`] holds its stride and not that vertex); its
    /// near one is the segment's own start.
    ///
    /// A line runs `(0, length)` along its stored director. An arc is its
    /// circle, seamed at the start and run the way it sweeps, over
    /// `(0, |Δθ|)`: no angle is read off a point. An ellipse arc is its
    /// ellipse ([`placed_ellipse`]) over `(0, |ΔE|)`, its parameter zero at
    /// the start's phase. A full turn has a seam and no ends
    /// ([`Self::endless`]).
    ///
    /// # Errors
    ///
    /// [`SketchSpanRefusal`].
    pub fn of(segment: &SketchSegment<T>, end: Point2<T>) -> Result<Self, SketchSpanRefusal> {
        let world = RigidMotion::world();
        let (start, carrier, stop) = match *segment {
            SketchSegment::Line(line) => {
                let along = world.spun_onto(line.director()).u();
                let start = line.start();
                (start, Curve3::line(lifted(start), along), line.length())
            }
            SketchSegment::Arc { a, arc, .. } => {
                let turn = turn_of(arc.sweep)?;
                let radius = Size::new(arc.radius).map_err(SketchSpanRefusal::Radius)?;
                let seamed = world.spun_toward(a - arc.centre);
                let run = match turn {
                    ArcSweep::Ccw => seamed,
                    ArcSweep::Cw => seamed.reversed_as_difference(),
                };
                let frame = Frame::of_motion(&run.with_origin(lifted(arc.centre)));
                let circle = Curve3::Circle(geom::Circle::new(frame, radius));
                (a, circle, arc.angle_swept(turn))
            }
            SketchSegment::Ellipse { a, ellipse, .. } => {
                let turn = turn_of(ellipse.sweep)?;
                for semi in [ellipse.semi_u, ellipse.semi_v] {
                    Size::new(semi).map_err(SketchSpanRefusal::SemiAxis)?;
                }
                let phase = ellipse.phase_at(a);
                let (carrier, stop) = placed_ellipse(a, ellipse, turn, phase, Affine3::identity())
                    .map_err(SketchSpanRefusal::Ellipse)?;
                (a, carrier, stop)
            }
        };
        Ok(Self {
            carrier,
            params: (T::zero(), stop),
            ends: Some([lifted(start), lifted(end)]),
        })
    }

    /// The same span with no ends ([`Span::endless`]): a full turn whose
    /// start is no vertex.
    #[must_use]
    pub fn endless(self) -> Self {
        Self { ends: None, ..self }
    }
}

/// The way an arc sweeps, by its sweep's sign: structure, which no band
/// reads.
fn turn_of<T: Decide>(sweep: T) -> Result<ArcSweep, SketchSpanRefusal> {
    if sweep.structure_positive() {
        Ok(ArcSweep::Ccw)
    } else if (T::zero() - sweep).structure_positive() {
        Ok(ArcSweep::Cw)
    } else {
        Err(SketchSpanRefusal::NoTurn)
    }
}

/// A point of the plane, in it.
fn lifted<T: Real>(p: Point2<T>) -> Point3<T> {
    Point3::new(p.x, p.y, T::zero())
}

impl<'a, T: Decide> InOnePlane<'a, T> {
    /// **Two edges of faces on one plane record**, each its face's record
    /// and its span, the ends named at their vertices ([`Span::joined`]).
    ///
    /// # Errors
    ///
    /// [`PlanePairRefusal`].
    pub fn on_record(
        plane: &Charted<T>,
        [a, b]: [(SurfaceKey, Span<'a, T>); 2],
    ) -> Result<Self, PlanePairRefusal> {
        let record = plane.key();
        for (edge, _) in [&a, &b] {
            if *edge != record {
                return Err(PlanePairRefusal::OffRecord {
                    edge: *edge,
                    plane: record,
                });
            }
        }
        let Surface::Plane { frame } = plane.surface() else {
            return Err(PlanePairRefusal::NoPlane { record });
        };
        let start = a.1.carrier().eval(a.1.params().0);
        let chart = Chart(frame.with_origin(stood(start)));
        Ok(Self {
            a: chart.span(a.1)?,
            b: chart.span(b.1)?,
        })
    }

    /// Two segments of one sketch plane.
    #[must_use]
    pub fn in_sketch(a: SketchSpan<T>, b: SketchSpan<T>) -> Self {
        let own = |s: SketchSpan<T>| InPlane {
            carrier: s.carrier,
            params: s.params,
            ends: s.ends,
            edge: None,
        };
        Self {
            a: own(a),
            b: own(b),
        }
    }

    /// **Whether, and where, the two spans meet**, by the table's in-plane
    /// arms ([`super::method`]): their ends first, each read as a point
    /// against the other span; then the pair's one pose, with no height or
    /// tilt read; then each root, by its place on each span; and the stretch
    /// rule, as [`super::meet`] has it.
    ///
    /// An edge's meeting is given at the edge's own point, a sketch's in the
    /// sketch's coordinates with `z` zero. The parameters are the spans'.
    ///
    /// # Errors
    ///
    /// [`MeetRefusal`], as [`super::meet`].
    pub fn meet(&self, band: Band) -> Result<Meetings<T>, MeetRefusal<T>>
    where
        T: StoresFoot,
    {
        let (a, b) = (self.a.span(band), self.b.span(band));
        let Method::Closed(arm) = super::method(a.carrier().kind(), b.carrier().kind()) else {
            // Neither door holds a carrier with no closed form.
            return Err(MeetFault::Desync.into());
        };
        let given = |m| self.given(m);
        match super::closed(arm, (&a, &b), Coplanarity::Given, band) {
            Ok(m) => Ok(Meetings {
                points: m.points.into_iter().map(given).collect(),
                ..m
            }),
            Err(r) => Err(MeetRefusal {
                found: r.found.into_iter().map(given).collect(),
                ..r
            }),
        }
    }

    /// `m` at its holder's point: the first edge's end where it is at one,
    /// else the second's, else the first's own point there.
    fn given(&self, m: Meeting<T>) -> Meeting<T> {
        let point = match (&self.a.edge, &self.b.edge) {
            (Some(a), Some(b)) => end_of(a, m.on_a)
                .or_else(|| end_of(b, m.on_b))
                .unwrap_or_else(|| a.carrier().eval(a.at(m.on_a))),
            _ => m.point,
        };
        Meeting { point, ..m }
    }
}

/// **A point at `p`, for a chart to stand at**: `p` itself at a point
/// scalar, and at an enclosure the middle of its box, taken for a point.
/// Every point serves, since both spans are charted from it and only their
/// differences are read; a box here would widen both by its own width.
/// It is a place ([`Real::from_place`]): its tangent is zero, and the
/// spans' own motion stays in the differences.
fn stood<T: Decide>(p: Point3<T>) -> Point3<T> {
    let at = |x: T| x.middle().map_or(x, |m| T::from_place(m));
    Point3::new(at(p.x), at(p.y), at(p.z))
}

/// The point of the end `hit` names.
fn end_of<T: Decide>(span: &Span<'_, T>, hit: Hit<T>) -> Option<Point3<T>> {
    let nth = match hit {
        Hit::On { .. } => return None,
        Hit::End(SpanEnd::Start) => 0,
        Hit::End(SpanEnd::Stop) => 1,
    };
    span.ends().nth(nth).map(|(_, q)| q)
}

impl<T: Decide> InPlane<'_, T> {
    /// The span the arms read.
    fn span(&self, band: Band) -> Span<'_, T> {
        let whole = Span::new(&self.carrier, self.params);
        match self.ends {
            None => whole.endless(),
            Some([start, stop]) => {
                whole
                    .joined(SpanEnd::Start, start, band)
                    .joined(SpanEnd::Stop, stop, band)
            }
        }
    }
}

/// **A plane's coordinates**, its frame standing at a point of the pair,
/// each image `(x, y, 0)`.
struct Chart<T: Real>(Frame<T>);

impl<T: Decide> Chart<T> {
    fn point(&self, p: Point3<T>) -> Point3<T> {
        let (x, y) = self.0.in_plane(p);
        Point3::new(x, y, T::zero())
    }

    fn vector(&self, d: Vec3<T>) -> Vec2<T> {
        Vec2::new(d.dot(self.0.u_ref()), d.dot(self.0.v_ref()))
    }

    fn direction(&self, d: UnitVec3<T>) -> UnitVec2<T> {
        UnitVec2::normalized(self.vector(d.get()))
    }

    /// A conic's placement: its seam charted, its axis the plane's normal
    /// on the side the conic runs about.
    fn frame(&self, at: &Frame<T>) -> Frame<T> {
        let run = RigidMotion::world().spun_onto(self.direction(at.u_ref_unit()));
        let side = at.axis().dot(self.0.axis());
        let run = RigidMotion::select_le_zero(side, run.reversed_as_difference(), run);
        Frame::of_motion(&run.with_origin(self.point(at.origin())))
    }

    fn span<'a>(&self, edge: Span<'a, T>) -> Result<InPlane<'a, T>, PlanePairRefusal> {
        let carrier = match edge.carrier() {
            Curve3::Line(line) => {
                let along = RigidMotion::world().spun_onto(self.direction(line.dir)).u();
                Curve3::line(self.point(line.origin), along)
            }
            Curve3::Circle(circle) => Curve3::Circle(circle.placed(|at| self.frame(at))),
            Curve3::Ellipse(ellipse) => Curve3::Ellipse(ellipse.mapped(|at| self.frame(at))),
            other @ (Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_)) => {
                return Err(PlanePairRefusal::NoArm { kind: other.kind() });
            }
        };
        let mut ends = edge.ends().map(|(_, q)| self.point(q));
        Ok(InPlane {
            carrier,
            params: edge.params(),
            ends: ends.next().zip(ends.next()).map(|(p, q)| [p, q]),
            edge: Some(edge),
        })
    }
}
