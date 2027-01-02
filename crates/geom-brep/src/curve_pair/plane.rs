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
//! image is that place on the edge. Where the edge's plane leans by `γ`, its
//! true shadow is shorter across the line that it leans about, so the two
//! part. The image is the edge **rolled into the plane about that line**,
//! and stands on the shadow at the middle of the span. A point that stands
//! `w` across the line from there parts by `w(1 − cos γ)`, and is `w·sin γ`
//! higher or lower. For an edge within the band's zero `δ` of its face that
//! height is at most `2δ`, so **image and shadow part by at most
//! `2δ·tan(γ/2)`, never more than `2δ`**, whatever the edge's shape, its
//! length and its lean.
//!
//! So no answer flips: the distance of two images is within `4δ` of their
//! shadows', less than the band's gap is wide (`9δ` today), and at worst is
//! read there and escalates. Two other places lose the bound: at a conic's
//! centre or a line's origin the image of a short edge would stand off its
//! own vertices, by the lean's effect that far away; and turned to run along
//! its shadow at the middle, a whole ellipse would swing about a sharp end
//! that stood there.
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
//! checked it, and a large carrier's end can round past a fine band. A caller
//! that has checked it says so ([`SketchSpan::landing_within`]), and nothing
//! here assumes that it has. A span
//! with no ends is held to the same at its seam, and has to close there.
//!
//! **A refusal is read again from the spans.** The table's arms read two whole
//! carriers. Those can be in the band of each other where neither span is, and
//! then the pair refuses for a place that is on neither. So a refusal that found
//! no meeting but the shared vertices is put to the spans: whether they stand past
//! the escalation of each other everywhere but at those, the legs of a corner on
//! two sides of a line through it (`parted_past_ends`, by its line alone).
//! It says that or nothing. So a refusal becomes "no meeting but those" or stands, no
//! answer of the carriers' moves, and two that meet, or stay in the band of each
//! other, are refused as before.
//!
//! **A corner of an ellipse over a box is asked of the spans first**, and of the
//! carriers only where the spans are not shown apart. The two say one thing of a pair
//! that they both answer: the spans' answer is that they meet at the shared vertices and
//! nowhere else, and what the carriers find beside a vertex inside its own stretch
//! ([`Meetings::took_in`]) is not told, as it is not from a refusal. The order is for
//! the cost alone: the carriers' reading looks for feet and roots that no corner needs.
//! Whether the two are one curve is no matter of the spans, so a pair that is not shown
//! to be of two is asked of the carriers, which say it.
//! At a point the carriers are asked first, where they are cheap.
//!
//! **Lines, circles and ellipses only.** A plane record can also bound a
//! spline or a spiric, for which the table has no in-plane arm. Such a pair
//! is refused ([`PlanePairRefusal::NoArm`]) and is not handed to the 3-D
//! walk.

use bvh::Aabb;
use geom::cover::{BoxAxes, ParamWindow};
use geom::{Curve3, CurveKind, EllipseInvalid, Frame, StoresFoot, Surface};
use geom_core::{
    Affine3, Arc2, ArcSweep, Band, Decide, Ellipse2, Ends, Margin, Point2, Point3, Real,
    RigidMotion, Size, SizeRefusal, SizedPass, UnitVec2, Vec2, Vec3,
};

use super::beside::parted_past_ends;
use super::on_surface::Charted;
use super::pose::{
    Coplanarity, conic_of, one_curve_gap, read_first, shown_first, shown_two_curves,
    whether_one_left_open,
};
use super::span::OwnEnd;
use super::{
    Hit, MeetFault, MeetKind, MeetRead, MeetRefusal, Meeting, MeetingKind, Meetings, Method,
    Parting, Span, SpanEnd,
};
use crate::keys::SurfaceKey;
use crate::roots::Unsettled;
use crate::{SketchLine, placed_ellipse};

/// How many pairs of pieces a refusal may cost to read again from the spans, for
/// each two parts of them that are read by their nets. Two long arcs side by side
/// just past the escalation take the most: at 1024, one pair in some 250,000 drawn at
/// the band's edge was not shown apart. At this many the dearest refusal of those costs
/// about 30 ms in an optimised build, and most cost under a millisecond.
// work-bound: cap — the spans are not shown apart, and the carriers' refusal stands
pub(super) const PARTED_VISITS: usize = 1 << 12;

/// **Two spans in one plane** (module docs), held in the plane's
/// coordinates.
#[derive(Clone)]
pub struct InOnePlane<'a, T: Real> {
    spans: [InPlane<T>; 2],
    holder: Holder<'a, T>,
    /// An end of each that is one vertex ([`Self::sharing`]).
    vertices: Vec<(SpanEnd, SpanEnd)>,
}

/// Whose spans the two are, and so whose points an answer is given in.
#[derive(Clone)]
enum Holder<'a, T: Real> {
    /// A sketch's, whose own coordinates the plane's are.
    Sketch,
    /// A body's edges, which the two chart.
    Edges {
        edges: [Span<'a, T>; 2],
        /// The plane's normal, which its coordinates' third axis is.
        normal: Vec3<T>,
    },
}

/// A span in the plane's coordinates.
#[derive(Clone, Debug)]
struct InPlane<T: Real> {
    carrier: Curve3<T>,
    params: (T, T),
    /// Its two ends as their holder has them: a seam's two sides where it
    /// is `endless`.
    ends: [Point3<T>; 2],
    /// How far its carrier's own ends may stand from those ([`SketchSpan::landing_within`]).
    own: [OwnEnd; 2],
    /// Whether it has no ends ([`Span::endless`]).
    endless: bool,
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
            ends: [start, lifted(end)],
            own: [OwnEnd::AsRead; 2],
            endless: false,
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
        Self::arc_seamed(a, b, arc, UnitVec2::normalized(a - arc.centre))
    }

    /// [`Self::arc`] by a caller that holds `radial`, the direction from the centre to
    /// `a`, in a spelling of its own: an axis that the vector is known to lie along is
    /// exact over a box, and the vector over its length is as wide as the radius is.
    ///
    /// # Errors
    ///
    /// As [`Self::arc`].
    pub fn arc_seamed(
        a: Point2<T>,
        b: Point2<T>,
        arc: Arc2<T>,
        radial: UnitVec2<T>,
    ) -> Result<Self, SketchSpanRefusal> {
        let turn = turn_of(arc.sweep)?;
        let radius = Size::new(arc.radius).map_err(SketchSpanRefusal::Radius)?;
        let seamed = RigidMotion::world().spun_onto(radial);
        let run = match turn {
            ArcSweep::Ccw => seamed,
            ArcSweep::Cw => seamed.reversed_as_difference(),
        };
        let frame = Frame::of_motion(&run.with_origin(lifted(arc.centre)));
        Ok(Self(InPlane {
            carrier: Curve3::Circle(geom::Circle::new(frame, radius)),
            params: (T::zero(), arc.angle_swept(turn)),
            ends: [lifted(a), lifted(b)],
            own: [OwnEnd::AsRead; 2],
            endless: false,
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
            ends: [lifted(a), lifted(b)],
            own: [OwnEnd::AsRead; 2],
            endless: false,
        }))
    }

    /// **How far the two spans' carriers are from one curve**: the margin
    /// that [`InOnePlane::meet`] decides it on, its rounding charged. `None`
    /// where either is a line.
    #[must_use]
    pub fn carriers_gap(&self, other: &Self) -> Option<T> {
        let (a, b) = (conic_of(&self.0.carrier), conic_of(&other.0.carrier));
        Some(one_curve_gap(&a.ok()?, &b.ok()?))
    }

    /// **The same span, its carrier's own start and stop known to stand within `zeros`
    /// of the band's zeros of its two vertices**, at every member of a box. Told
    /// nothing, the reader takes how far they stand from the numbers, and over a box
    /// those say as much as the box is wide.
    ///
    /// **It is the caller's to hold**, by a check of the segment that it has made, as
    /// `profile` has of every segment that it validates (`seg::Landed`). A figure that is too
    /// small lets two spans that cross beside a shared vertex read as apart there.
    #[must_use]
    pub fn landing_within(self, zeros: [u8; 2]) -> Self {
        Self(InPlane {
            own: zeros.map(OwnEnd::Within),
            ..self.0
        })
    }

    /// **Where the span can lie**: a box of its plane that holds it and its two
    /// stored ends, at every member of a box, and at a point scalar to the rounding of
    /// its own coordinates, far below the escalation. It is the cover's own
    /// ([`Curve3::cover_over`]), so an arc's reaches its extremes and not its ends.
    /// Where a bound is not certain it overlaps everything ([`Aabb::poison`]).
    #[must_use]
    pub fn region(&self) -> SpanRegion {
        let span = &self.0;
        let (lo, hi) = span.params;
        let Ok(cover) = span.carrier.cover_over(ParamWindow::new(lo, hi)) else {
            return SpanRegion(Aabb::poison());
        };
        let boxed = |(lo, hi): (Point3<T>, Point3<T>)| {
            let low = |x: T| x.structure_ends().map_or(f64::NAN, Ends::lo);
            let high = |x: T| x.structure_ends().map_or(f64::NAN, Ends::hi);
            Aabb {
                min_x: low(lo.x),
                min_y: low(lo.y),
                min_z: 0.0,
                max_x: high(hi.x),
                max_y: high(hi.y),
                max_z: 0.0,
            }
            .whole_poison()
        };
        let ends = span.ends.map(|p| boxed((p, p)));
        let whole = boxed(cover.box_in(&BoxAxes::World));
        SpanRegion(ends.iter().fold(whole, |held, end| held.hull(end)))
    }

    /// The same span with no ends ([`Span::endless`]): a full turn whose
    /// start is no vertex. One that does not close on itself refuses where
    /// it is read (`MeetRead::EndOff`).
    #[must_use]
    pub fn endless(self) -> Self {
        Self(InPlane {
            endless: true,
            ..self.0
        })
    }
}

impl<T: Decide> SketchSpan<T> {
    /// **An edge as a span of the plane of `frame`**, in that plane's
    /// coordinates (module docs, "What the chart moves"), its ends where the
    /// edge's own are. That the edge lies in the plane is the caller's to
    /// hold, as it is of [`InOnePlane::on_record`].
    ///
    /// # Errors
    ///
    /// [`PlanePairRefusal::NoArm`].
    pub fn charted(frame: Frame<T>, edge: &Span<'_, T>) -> Result<Self, PlanePairRefusal> {
        Chart(frame).span(edge).map(Self)
    }

    /// The straight segment from `a` to `b`.
    pub(crate) fn chord(a: Point2<T>, b: Point2<T>) -> Self {
        let stride = b - a;
        let line = SketchLine::along(a, UnitVec2::normalized(stride), stride.norm());
        Self::line(&line, b)
    }

    /// The stretch `params` of a carrier that stands in the plane's
    /// coordinates `(x, y, 0)`, from `start` to `stop`.
    pub(crate) fn on_chart(
        carrier: Curve3<T>,
        params: (T, T),
        [start, stop]: [Point2<T>; 2],
    ) -> Self {
        Self(InPlane {
            carrier,
            params,
            ends: [lifted(start), lifted(stop)],
            own: [OwnEnd::AsRead; 2],
            endless: false,
        })
    }

    /// Its carrier, in `(x, y, 0)`.
    pub fn carrier(&self) -> &Curve3<T> {
        &self.0.carrier
    }

    /// The parameters it runs between.
    pub fn params(&self) -> (T, T) {
        self.0.params
    }
}

/// **Where a sketch's span can lie** ([`SketchSpan::region`]).
#[derive(Clone, Copy, Debug)]
pub struct SpanRegion(Aabb);

impl SpanRegion {
    /// **Whether the two stand apart by more than the escalation** along a
    /// coordinate, at every member of a box: the prune of C10
    /// (`crates/geom-brep/README.md`). `|p − q|` is no less than the difference of a
    /// coordinate, so no point of one span or end of it is then in the band of the
    /// other, and the two have no meeting and nothing left undecided between them.
    /// `false` says nothing. Two that share a vertex both hold it, and are never apart.
    #[must_use]
    pub fn parts_from(&self, other: &Self, band: Band) -> bool {
        !self.0.padded(band.escalate()).overlaps(&other.0)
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
            holder: Holder::Edges {
                edges: [a.1, b.1],
                normal: chart.0.axis(),
            },
            vertices: Vec::new(),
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
            vertices: Vec::new(),
        }
    }

    /// **The same pair, an end of the first and an end of the second being
    /// one vertex**, for each pair of ends in `vertices`: a loop's two
    /// neighbours share one, and the two segments of a two-vertex loop share
    /// both. The spans meet there because it is one vertex (C5), so no
    /// distance is read between the two ends or from either to the other
    /// span. Read as two points, a vertex that is a box stands as far from
    /// itself as the box is wide.
    ///
    /// **That they are one vertex is the caller's to hold.** A release build reads
    /// no distance between them, and two ends wrongly named so are a meeting that
    /// hides whatever is near it. In debug builds, panics where the two points are
    /// proved past the escalation of `band` from each other.
    ///
    /// The ends named are these alone: a second call replaces the first's.
    #[must_use]
    pub fn sharing(self, vertices: &[(SpanEnd, SpanEnd)], band: Band) -> Self {
        debug_assert!(
            vertices.iter().all(|&(on_a, on_b)| {
                let at = |span: &InPlane<T>, end| {
                    let [start, stop] = span.ends;
                    (!span.endless).then_some(match end {
                        SpanEnd::Start => start,
                        SpanEnd::Stop => stop,
                    })
                };
                let ends = (at(&self.spans[0], on_a), at(&self.spans[1], on_b));
                matches!(ends, (Some(p), Some(q)) if (p - q)
                    .norm()
                    .point_value()
                    .is_none_or(|off| off <= band.escalate()))
            }),
            "two ends named one vertex that stand apart, or a span with no ends"
        );
        Self {
            vertices: vertices.to_vec(),
            ..self
        }
    }

    /// **Whether, and where, the two spans meet**, by the table's in-plane
    /// arms ([`super::method`]): their ends first, each read as a point
    /// against the other span; then the pair's one pose, with no height or
    /// tilt read; then each root, by its place on each span; and the stretch
    /// rule, as [`super::meet`] has it.
    ///
    /// An edge's meeting is given at the edge's own point, a sketch's in the
    /// sketch's coordinates with `z` zero. The parameters are the spans', a
    /// touch's ends among them ([`super::Parting`]), and its normal is the
    /// plane's, on the side that its flanks are read about.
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
        super::said(|| self.meet_by_route(band))
    }

    /// [`Self::meet`], its route on the record and its answer on none.
    pub(super) fn meet_by_route(&self, band: Band) -> Result<Meetings<T>, MeetRefusal<T>>
    where
        T: StoresFoot,
    {
        self.meet_by(|arm, spans| self.closed_or_parted(arm, spans, band), band)
    }

    /// [`Self::meet`] by the carriers' reading alone, for the rows that say what the
    /// spans' adds to it.
    #[cfg(test)]
    pub(super) fn meet_by_carriers(&self, band: Band) -> Result<Meetings<T>, MeetRefusal<T>>
    where
        T: StoresFoot,
    {
        let vertices = &self.vertices;
        super::said(|| {
            self.meet_by(
                |arm, spans| super::closed(arm, spans, Coplanarity::Given, vertices, band),
                band,
            )
        })
    }

    /// The answer that `read` has for the two spans, as their holder has it.
    fn meet_by(
        &self,
        read: impl FnOnce(
            super::Arm,
            (&Span<'_, T>, &Span<'_, T>),
        ) -> Result<Meetings<T>, MeetRefusal<T>>,
        band: Band,
    ) -> Result<Meetings<T>, MeetRefusal<T>>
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
        match read(arm, (&a, &b)) {
            Ok(m) => Ok(Meetings {
                took_in: m.took_in.iter().map(|&(k, m)| (k, given(m))).collect(),
                points: m.points.into_iter().map(given).collect(),
                ..m
            }),
            Err(r) => Err(MeetRefusal {
                found: r.found.into_iter().map(given).collect(),
                ..r
            }),
        }
    }

    /// **The two carriers' reading, and where it refuses with no meeting found but
    /// the shared vertices, whether the spans themselves stand apart past those**
    /// (module docs, "A refusal is read again from the spans").
    ///
    /// Two circles are asked the other way round first, and two spans either way round, so
    /// that which is named first seldom decides whether the two answer. It still may where
    /// one order leaves open a root of theirs beside a shared vertex: that is a meeting
    /// found, and is not asked again. Drawn arcs of some hundred zeros over a box of a few
    /// have done so.
    ///
    /// An answer from either drops what the carriers left open, but whether they
    /// are one curve, which it still says ([`whether_one_left_open`]).
    ///
    /// A pair that is shown to be of two curves is asked of its spans before its
    /// carriers where that is the cheaper order ([`spans_are_cheaper`]).
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: a refusal of the carriers' that the spans answer leaves the spans' record alone (ledger row F84); any other outcome is spliced whole"
    )]
    fn closed_or_parted(
        &self,
        arm: super::Arm,
        (a, b): (&Span<'_, T>, &Span<'_, T>),
        band: Band,
    ) -> Result<Meetings<T>, MeetRefusal<T>>
    where
        T: StoresFoot,
    {
        let vertices: Vec<_> = self.vertices.iter().map(|&(x, y)| (y, x)).collect();
        let parted = || {
            let up = Some(Vec3::unit_z());
            let parted =
                |(a, b), vertices: &[_]| parted_past_ends(a, b, vertices, up, PARTED_VISITS, band);
            parted((a, b), &self.vertices) || parted((b, a), &vertices)
        };
        let why = "a member shown apart has no meeting, and its box is asked of the carriers";
        // H8 PROBE: the order as built at mode 0, and mutants of it.
        let mode = h8::mode();
        let cheaper = match mode {
            1 => false,
            2 => [a.carrier().kind(), b.carrier().kind()].contains(&CurveKind::Ellipse),
            3 => matches!(T::WITNESS, geom_core::Witness::Exact),
            _ => spans_are_cheaper::<T>(a.carrier().kind(), b.carrier().kind()),
        };
        let spans_first = (mode == 4 || !self.vertices.is_empty())
            && cheaper
            && (mode == 5
                || if mode == 6 {
                    !super::pose::h8_shown_one((a, b), band)
                } else if mode == 16 {
                    // As 6, and what it left open is dropped.
                    !geom_core::k_stats::sealed(|| super::pose::h8_shown_one((a, b), band)).dropped_under("F84")
                } else {
                    shown_two_curves((a, b), band)
                });
        if spans_first {
            h8::ASKED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        }
        let asked = || {
            if mode == 7 {
                let up = Some(Vec3::unit_z());
                parted_past_ends(a, b, &self.vertices, up, PARTED_VISITS, band)
            } else if mode == 11 {
                true
            } else {
                parted()
            }
        };
        let first = spans_first && if mode == 8 { asked() } else { read_first(why, true, asked) };
        if first {
            h8::ANSWERED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            return Ok(Meetings {
                shared: None,
                points: if mode == 9 {
                    Vec::new()
                } else {
                    super::at_vertices((a, b), &self.vertices, band)
                },
                beside: Box::default(),
                undecided: None,
                took_in: Box::default(),
            });
        }
        if mode == 12 && cheaper {
            // The spans alone: what they do not clear is left open.
            return Err(MeetFault::Desync.into());
        }
        let read = geom_core::k_stats::sealed(|| {
            super::closed(arm, (a, b), Coplanarity::Given, &self.vertices, band)
        });
        let at_vertex = |m: &Meeting<T>| match (m.on_a, m.on_b) {
            (Hit::End(x), Hit::End(y)) => self.vertices.contains(&(x, y)),
            _ => false,
        };
        let open = read.look().as_ref().is_err_and(|refusal| {
            !matches!(refusal.fault.kind(), MeetKind::Fault { .. })
                && refusal.beside.is_empty()
                && !refusal.meets(|m| !at_vertex(m))
        });
        // Two circles' meetings are placed on the first and looked for on the second, so
        // over a box either can be read where the other is not. Two conics that the
        // subdivision reads are not asked again: one reading can take a minute.
        let other_way = || {
            arm == super::Arm::CircleCircle
                && super::closed(arm, (b, a), Coplanarity::Given, &vertices, band).is_ok_and(|m| {
                    m.shared.is_none()
                        && m.undecided.is_none()
                        && m.took_in.is_empty()
                        && m.beside.is_empty()
                        && m.points.iter().all(|m| {
                            matches!((m.on_a, m.on_b), (Hit::End(x), Hit::End(y))
                                if vertices.contains(&(x, y)))
                        })
                })
        };
        let why = "a member shown apart has no meeting, and its box refuses. Whether the two are said to be one curve is asked by itself";
        if (spans_first && mode != 10) || !(open && read_first(why, true, || other_way() || parted())) {
            return read.splice();
        }
        read.dropped_under("F84").or_else(|refusal| {
            // Whether the two are one curve is still the carriers' to say.
            whether_one_left_open((a, b), refusal.shared.is_some(), band)?;
            Ok(Meetings {
                shared: refusal.shared,
                points: refusal.found,
                beside: refusal.beside,
                undecided: None,
                took_in: Box::default(),
            })
        })
    }

    /// `m` as its holder has it: at the first edge's end where it is at one,
    /// else the second's, else the first's own point there; and a touch's
    /// normal out of the plane's coordinates.
    fn given(&self, m: Meeting<T>) -> Meeting<T> {
        let Holder::Edges {
            edges: [a, b],
            normal,
        } = &self.holder
        else {
            return m;
        };
        let point = end_of(a, m.on_a)
            .or_else(|| end_of(b, m.on_b))
            .unwrap_or_else(|| a.carrier().eval(a.at(m.on_a)));
        let kind = match m.kind {
            MeetingKind::Touch { parting } => MeetingKind::Touch {
                parting: Parting {
                    normal: *normal * parting.normal.z,
                    ..parting
                },
            },
            kind => kind,
        };
        Meeting { point, kind, ..m }
    }
}

/// **H8 PROBE**: which order is read, by `H8_ORDER` or [`set`](h8::set).
pub mod h8 {
    #![allow(missing_docs, clippy::all)]
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    static MODE: AtomicUsize = AtomicUsize::new(usize::MAX);
    pub static ASKED: AtomicUsize = AtomicUsize::new(0);
    pub static ANSWERED: AtomicUsize = AtomicUsize::new(0);
    pub fn mode() -> usize {
        match MODE.load(Relaxed) {
            usize::MAX => {
                let m = std::env::var("H8_ORDER").ok().and_then(|m| m.parse().ok()).unwrap_or(0);
                MODE.store(m, Relaxed);
                m
            }
            m => m,
        }
    }
    pub fn set(m: usize) {
        MODE.store(m, Relaxed);
    }
}

/// **Whether a corner is asked of the two spans before the carriers**: at a scalar that
/// can hold a box, where either is an ellipse. There the carriers' feet and roots are
/// looked for by trial and piece by piece, and take some tens to hundreds of times as
/// long to read.
fn spans_are_cheaper<T: Real>(a: CurveKind, b: CurveKind) -> bool {
    matches!(T::WITNESS, geom_core::Witness::Exact) && [a, b].contains(&CurveKind::Ellipse)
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
    /// the band of its carrier's own end, or the two ends of an endless span
    /// of each other. A box that is not past it at every member stands, and
    /// its width is in every reading of it but the one that the span's
    /// holder bounds ([`Span::own_within`]).
    ///
    /// *Not yet*: a box says nothing of a member that is past it, which is
    /// refused. Its two points come apart by its own width, at a scalar that does
    /// not hold the one as the other, so an undecided reading does not tell such
    /// a member from none
    /// (`work/attempts/a-segment-end-off-its-line-is-refused-at-a-member-of-a-box-that-stands.md`).
    fn span(&self, band: Band) -> Result<Span<'_, T>, MeetFault> {
        let whole = Span::new(&self.carrier, self.params);
        let [start, stop] = self.ends;
        let past = band.escalate_width().at::<T>();
        let own = whole.ends().map(|(_, own)| own).zip(self.ends);
        for (p, q) in own.chain(self.endless.then_some((start, stop))) {
            let off = (q - p).norm() - past;
            let why = "a box stands off its own carrier by its width, which says nothing of a member; one past it is refused where the box stands";
            let read = geom_core::k_stats::prove_one_sided(MeetRead::EndOff, Margin::of(off), why);
            if shown_first(read, SizedPass::Positive) {
                return Err(MeetFault::Unsettled(Unsettled::Meter {
                    row: MeetRead::EndOff.erased(),
                }));
            }
        }
        if self.endless {
            return Ok(whole.endless());
        }
        Ok(whole
            .named(SpanEnd::Start, start, self.own[0])
            .named(SpanEnd::Stop, stop, self.own[1]))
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
    /// the world's frame: its plane rolled into this one about the line where
    /// the two meet, its axis onto the plane's normal on the side that it
    /// stands on, and so placed that at `mid` the image has the conic's
    /// charted point.
    fn placement(&self, at: &Frame<T>, own: &Curve3<T>, mid: T) -> Frame<T> {
        let side = at.axis().dot(self.0.axis());
        // The least rotation that takes the unit `a` onto the normal `n`
        // takes a unit `u` square to `a` to `u − (a + n)(u·n)/(1 + a·n)`.
        // `a` is the axis on the normal's side, so the divisor is at least
        // one.
        let facing = |x: T| T::select_le_zero(side, T::zero() - x, x);
        let share = at.u_ref().dot(self.0.axis()) / (T::one() + facing(side));
        let (u, a) = (self.vector(at.u_ref()), self.vector(at.axis()));
        let seam = UnitVec2::normalized(u - Vec2::new(facing(a.x), facing(a.y)) * share);
        let run = RigidMotion::world().spun_onto(seam);
        let run = RigidMotion::select_le_zero(side, run.reversed_as_difference(), run);
        // The stored origin is charted, and moved by what the image's
        // offset from it to `mid` differs by from the charted one, so what
        // rounds is of the conic's size.
        let p = own.eval(mid);
        let to = self.vector(at.u_ref() * p.x + at.v_ref() * p.y);
        let moved =
            Vec3::new(to.x, to.y, T::zero()) - (run.linear().c0 * p.x + run.linear().c1 * p.y);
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
        let mut ends = edge.ends().map(|(_, q)| q);
        let held = ends.next().zip(ends.next());
        let (start, stop) =
            held.unwrap_or_else(|| (edge.carrier().eval(t0), edge.carrier().eval(t1)));
        Ok(InPlane {
            carrier,
            params: (t0, t1),
            ends: [self.point(start), self.point(stop)],
            own: [OwnEnd::AsRead; 2],
            endless: held.is_none(),
        })
    }
}

#[cfg(test)]
mod chart_rows;
