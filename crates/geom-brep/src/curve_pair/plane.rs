//! **Two spans in one plane** (C5, `crates/geom-brep/README.md`, "Two
//! curves"; [`InOnePlane`]): where two edges of one plane record, or two
//! segments of one sketch plane, meet.
//!
//! **The type gives the plane, and each door rests on something its caller
//! holds.** A pair is made from two edges on one record's key
//! ([`InOnePlane::on_record`]) or from two sketch segments
//! ([`InOnePlane::in_sketch`]). Its fields are private and there is no
//! other door, so no reading decides coplanarity. What a door is told and
//! does not check:
//!
//! - **that a span is an edge of the face whose key comes with it**, and
//!   that the keys are of one body: a span names no edge, and two bodies'
//!   arenas can give out equal keys;
//! - **that the plane is the record's**, where the caller builds it
//!   ([`Charted::held`]) and does not read it ([`Charted::record`]);
//! - **that two sketch segments are of one sketch**: a segment is stated in
//!   its sketch's coordinates and holds no name of the sketch, and there is
//!   no key for one that it could hold.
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
//! from the origin.
//!
//! **What the chart moves.** A line's image is a line and a conic's is a
//! conic of its own radii, on the edge's own parameter, so a place on the
//! image is that place on the edge. Where the edge's plane leans, its true
//! shadow is slightly shorter, so the image is placed to agree with the
//! shadow, in point and in tangent, at the middle of the span. For an edge
//! within the band's zero `δ` of its face they then part, over the span,
//!
//! - on an arc, by at most `4δ²/s`, `s` its rise over its chord: the
//!   heights bound the lean `γ` of its bend by `sin γ ≤ 2δ/s`, and the
//!   shadow loses `s(1 − cos γ) ≤ s·sin²γ`. It is also at most `s`, so
//!   never more than `2δ`, and more than `δ` only for `s < 4δ`, an arc
//!   that is a straight line to within the band;
//! - along the edge, by about `δ²/ℓ`, `ℓ` its length.
//!
//! So no answer flips: the distance of two images is within `4δ` of their
//! shadows', less than the band's gap is wide (`9δ` today), and at worst is
//! read there and escalates. Placed at a conic's
//! centre or a line's origin instead, the image of a short edge would
//! stand off its own vertices, by the lean's effect that far away.
//!
//! **An edge off its face is not caught here**, since nothing here reads
//! its height: a line a metre over the plane meets what it crosses in the
//! plane's coordinates, where [`super::meet`] finds nothing. It is a broken
//! body, and its check at rest says so (`topo`'s
//! `ValidationError::PlanarBoundaryResidual`, by
//! [`crate::read_edge_incidence_held`]). So a reader that takes its pairs
//! from here owes that check first.
//!
//! **An end is the point its holder has**, a vertex's position or a
//! sketch's stored vertex, charted. It is read as a point against the
//! other span: its distance there is a length in the plane, and no zero of
//! the model that a measurement could contradict. **It has to be its
//! carrier's end too.** One proved past the band of it refuses
//! (`MeetRead::EndOff`): a sketch's segment can be read before anything has
//! checked it, and a large carrier's end can round past a fine band.
//!
//! **Lines, circles and ellipses only.** A plane record can also bound a
//! spline or a spiric, for which the table has no in-plane arm. Such a pair
//! is refused ([`PlanePairRefusal::NoArm`]) and is not handed to the 3-D
//! walk.

use geom::{Curve3, CurveKind, EllipseInvalid, Frame, StoresFoot, Surface};
use geom_core::{
    Affine3, Arc2, ArcSweep, Band, Decide, Ellipse2, Margin, Point2, Point3, Real, RigidMotion,
    Sign, Size, SizeRefusal, UnitVec2, Vec2, Vec3,
};

use super::on_surface::Charted;
use super::pose::{Coplanarity, first_road};
use super::{Hit, MeetFault, MeetRead, MeetRefusal, Meeting, Meetings, Method, Span, SpanEnd};
use crate::keys::SurfaceKey;
use crate::roots::Unsettled;
use crate::{SketchLine, placed_ellipse};

/// **Two spans in one plane** (module docs), held in the plane's
/// coordinates.
#[derive(Clone)]
pub struct InOnePlane<'a, T: Real> {
    spans: [InPlane<T>; 2],
    holder: Holder<'a, T>,
}

/// Whose spans the two are, and so whose points an answer is given in.
#[derive(Clone)]
enum Holder<'a, T: Real> {
    /// A sketch's, whose own coordinates the plane's are.
    Sketch,
    /// A body's edges, which the two chart.
    Edges([Span<'a, T>; 2]),
}

/// A span in the plane's coordinates.
#[derive(Clone, Debug)]
struct InPlane<T: Real> {
    carrier: Curve3<T>,
    params: (T, T),
    /// Its two ends as their holder has them; `None` for a span with no
    /// ends.
    ends: Option<[Point3<T>; 2]>,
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
pub struct SketchSpan<T: Real>(InPlane<T>);

/// Why a sketch's arc is no span ([`SketchSpan::arc`],
/// [`SketchSpan::ellipse`]). A validated
/// profile's arc never refuses.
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
    /// **A line as a span**, over `(0, length)` along its stored director,
    /// from its own start to `end`, its far vertex as its holder stores it:
    /// a [`SketchLine`] holds its stride and not that vertex.
    #[must_use]
    pub fn line(line: &SketchLine<T>, end: Point2<T>) -> Self {
        let along = RigidMotion::world().spun_onto(line.director()).u();
        let start = lifted(line.start());
        Self(InPlane {
            carrier: Curve3::line(start, along),
            params: (T::zero(), line.length()),
            ends: Some([start, lifted(end)]),
        })
    }

    /// **The arc from `a` to `b` as a span**, the three as a
    /// [`crate::SketchSegment::Arc`] holds them: `arc`'s circle, seamed at
    /// `a` and run the way it sweeps, over `(0, |Δθ|)`. No angle is read off
    /// a point. A full turn has a seam and no ends ([`Self::endless`]).
    ///
    /// # Errors
    ///
    /// [`SketchSpanRefusal`].
    pub fn arc(a: Point2<T>, b: Point2<T>, arc: Arc2<T>) -> Result<Self, SketchSpanRefusal> {
        let turn = turn_of(arc.sweep)?;
        let radius = Size::new(arc.radius).map_err(SketchSpanRefusal::Radius)?;
        let seamed = RigidMotion::world().spun_toward(a - arc.centre);
        let run = match turn {
            ArcSweep::Ccw => seamed,
            ArcSweep::Cw => seamed.reversed_as_difference(),
        };
        let frame = Frame::of_motion(&run.with_origin(lifted(arc.centre)));
        Ok(Self(InPlane {
            carrier: Curve3::Circle(geom::Circle::new(frame, radius)),
            params: (T::zero(), arc.angle_swept(turn)),
            ends: Some([lifted(a), lifted(b)]),
        }))
    }

    /// **The ellipse arc from `a` to `b` as a span**, the three as a
    /// [`crate::SketchSegment::Ellipse`] holds them: `ellipse`
    /// ([`placed_ellipse`]) run the way it sweeps, over `(0, |ΔE|)`, its
    /// parameter zero at `a`'s phase. A full turn has a seam and no ends
    /// ([`Self::endless`]).
    ///
    /// # Errors
    ///
    /// [`SketchSpanRefusal`].
    pub fn ellipse(
        a: Point2<T>,
        b: Point2<T>,
        ellipse: Ellipse2<T>,
    ) -> Result<Self, SketchSpanRefusal> {
        let turn = turn_of(ellipse.sweep)?;
        for semi in [ellipse.semi_u, ellipse.semi_v] {
            Size::new(semi).map_err(SketchSpanRefusal::SemiAxis)?;
        }
        let phase = ellipse.phase_at(a);
        let (carrier, stop) = placed_ellipse(a, ellipse, turn, phase, Affine3::identity())
            .map_err(SketchSpanRefusal::Ellipse)?;
        Ok(Self(InPlane {
            carrier,
            params: (T::zero(), stop),
            ends: Some([lifted(a), lifted(b)]),
        }))
    }

    /// The same span with no ends ([`Span::endless`]): a full turn whose
    /// start is no vertex.
    #[must_use]
    pub fn endless(self) -> Self {
        Self(InPlane {
            ends: None,
            ..self.0
        })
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
            spans: [chart.span(&a.1)?, chart.span(&b.1)?],
            holder: Holder::Edges([a.1, b.1]),
        })
    }

    /// **Two segments of one sketch plane.** That they are of one sketch is
    /// the caller's to hold (module docs): two sketches' segments are read as
    /// if they lay in one.
    #[must_use]
    pub fn in_sketch(a: SketchSpan<T>, b: SketchSpan<T>) -> Self {
        Self {
            spans: [a.0, b.0],
            holder: Holder::Sketch,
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
    /// [`MeetRefusal`], as [`super::meet`]; and [`Unsettled::Meter`] under
    /// `MeetRead::EndOff` for a span whose end, as its holder has it, is
    /// not its carrier's (module docs).
    pub fn meet(&self, band: Band) -> Result<Meetings<T>, MeetRefusal<T>>
    where
        T: StoresFoot,
    {
        let [a, b] = &self.spans;
        let (a, b) = (a.span(band)?, b.span(band)?);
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
        let point = match &self.holder {
            Holder::Sketch => m.point,
            Holder::Edges([a, b]) => end_of(a, m.on_a)
                .or_else(|| end_of(b, m.on_b))
                .unwrap_or_else(|| a.carrier().eval(a.at(m.on_a))),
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

impl<T: Decide> InPlane<T> {
    /// The span the arms read, its ends named as their holder has them
    /// ([`Span::joined`]).
    ///
    /// # Errors
    ///
    /// [`Unsettled::Meter`] under `MeetRead::EndOff` where one is proved past
    /// the band of its carrier's own end. A box that is not past it at every
    /// member stands, and its width is in every reading of it.
    fn span(&self, band: Band) -> Result<Span<'_, T>, MeetFault> {
        let whole = Span::new(&self.carrier, self.params);
        let Some(ends) = self.ends else {
            return Ok(whole.endless());
        };
        let past = band.escalate_width().at::<T>();
        for ((_, own), held) in whole.ends().zip(ends) {
            let off = (held - own).norm() - past;
            if first_road(Sign::Positive, || {
                geom_core::k_stats::prove(MeetRead::EndOff, Margin::of(off))
                    .map_err(geom_core::Escalation::erased)
            }) {
                return Err(MeetFault::Unsettled(Unsettled::Meter {
                    row: MeetRead::EndOff.erased(),
                }));
            }
        }
        let [start, stop] = ends;
        Ok(whole
            .joined(SpanEnd::Start, start, band)
            .joined(SpanEnd::Stop, stop, band))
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

    /// **The placement of a conic's image**, `own` the conic standing at
    /// the world's frame: the plane's normal for its axis, on the side the
    /// conic runs about, and so placed that at `mid` the image has the
    /// conic's charted point and runs along its charted tangent.
    fn placement(&self, at: &Frame<T>, own: &Curve3<T>, mid: T) -> Frame<T> {
        let side = at.axis().dot(self.0.axis());
        let (p, d) = (own.eval(mid), own.deriv(mid));
        let charted = |x: T, y: T| self.vector(at.u_ref() * x + at.v_ref() * y);
        // The seam's direction is the tangent's, turned back by the angle
        // the conic's own tangent stands at from its seam.
        let back = T::select_le_zero(side, d.y, T::zero() - d.y);
        let seam = UnitVec2::normalized(charted(d.x, d.y))
            .turned_by(UnitVec2::normalized(Vec2::new(d.x, back)));
        let run = RigidMotion::world().spun_onto(seam);
        let run = RigidMotion::select_le_zero(side, run.reversed_as_difference(), run);
        // The stored origin is charted, and moved by what the image's
        // offset from it to `mid` differs by from the charted one, so what
        // rounds is of the conic's size.
        let to = charted(p.x, p.y);
        let moved = Vec3::new(to.x, to.y, T::zero()) - (run.u().get() * p.x + run.v().get() * p.y);
        Frame::of_motion(&run.with_origin(self.point(at.origin()) + moved))
    }

    /// The edge's image: a line for a line and a conic for a conic of its
    /// own radii, on the edge's own parameter (module docs, "What the
    /// chart moves").
    fn span(&self, edge: &Span<'_, T>) -> Result<InPlane<T>, PlanePairRefusal> {
        let (t0, t1) = edge.params();
        let mid = geom::mid_param(t0, t1);
        let world = Frame::of_motion(&RigidMotion::world());
        let carrier = match edge.carrier() {
            Curve3::Line(line) => {
                let along = self.vector(line.dir.get());
                let run = RigidMotion::world()
                    .spun_onto(UnitVec2::normalized(along))
                    .u();
                let moved = Vec3::new(along.x, along.y, T::zero()) - run.get();
                Curve3::line(self.point(line.origin) + moved * mid, run)
            }
            Curve3::Circle(circle) => {
                let own = Curve3::Circle(circle.placed(|_| world));
                Curve3::Circle(circle.placed(|at| self.placement(at, &own, mid)))
            }
            Curve3::Ellipse(ellipse) => {
                let own = Curve3::Ellipse(ellipse.mapped(|_| world));
                Curve3::Ellipse(ellipse.mapped(|at| self.placement(at, &own, mid)))
            }
            other @ (Curve3::Spiric { .. } | Curve3::Nurbs(_) | Curve3::Periodic(_)) => {
                return Err(PlanePairRefusal::NoArm { kind: other.kind() });
            }
        };
        let mut ends = edge.ends().map(|(_, q)| self.point(q));
        Ok(InPlane {
            carrier,
            params: edge.params(),
            ends: ends.next().zip(ends.next()).map(|(p, q)| [p, q]),
        })
    }
}

#[cfg(test)]
mod chart_rows;
