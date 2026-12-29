//! **What a reader may concede inside an enclosure, and the proof it holds
//! that it may.** A reader claims what is true of every value an enclosure
//! holds. The one exception is the joint: two readings of one vertex may lie
//! `4ε` apart in metres (the parent's docs, "the joint"), so what happens
//! inside a vertex's box no larger than that is a meeting at the vertex. That is
//! the box, along both axes: a strip as narrow as a joint and as long as a cell
//! is no meeting ([`JointEnd::gives_up`]).
//!
//! The types here are what a reader that names, covers or empties hands on,
//! and their fields are private: each is built only by a door that either
//! measures the enclosure ([`JointEnd`]) or states a claim that holds at every
//! value. So a shared vertex ([`CornerAt`], a [`Zero::Point`]'s), a stretch of
//! a line said to be boundary ([`Cover`]) and a part of a cell said to hold
//! none of the face ([`Behind`]) cannot be claimed from a wide enclosure by
//! leaving a check out.
//!
//! [`Zero::Point`]: super::Zero::Point

use super::at as value;
use super::{
    Axis, Boundary, ChartRect, Clip, OnSide, Side, SingularEnd, certified_hi, certified_lo,
    chart_ball, copies_near, line_on_side, rect_jet, span_of, wrap_by,
};
use crate::VertexKey;
use geom::Surface;
use geom_core::Band;
use geom_core::interval::{Interval, max_bound, min_bound};

/// **An end no wider than a joint concedes**: the box in the chart that
/// encloses one vertex's place, whose image is no larger than the `4ε`
/// of metres two readings of one vertex may lie apart. What may be left
/// unread, or named, inside an end's enclosure is a meeting of the two faces
/// at that vertex, and only this says the whole enclosure is one.
///
/// The box measured is the enclosure's own, never a cell's: a small cell
/// anywhere in a wide enclosure is no joint. The measure is an evaluation's,
/// rounded outward, so where the chart's own rounding is a part of ε (a
/// radius of `1e6` m) an end somewhat narrower than `4ε` is refused.
#[derive(Clone, Copy, Debug)]
pub(super) struct JointEnd {
    vertex: VertexKey,
    end: ChartRect,
}

impl JointEnd {
    /// The vertex.
    pub(super) fn vertex(&self) -> VertexKey {
        self.vertex
    }

    /// The one door: `vertex`'s place `end` in `surface`'s chart, on the copy
    /// it is read on, where its image is in a ball of radius `2ε`
    /// ([`chart_ball`]).
    pub(super) fn of(
        surface: &Surface<Interval>,
        vertex: VertexKey,
        end: ChartRect,
        band: Band,
    ) -> Option<Self> {
        let point = |(lo, hi): (f64, f64)| lo == hi;
        let conceded = point(end.0) && point(end.1)
            || certified_hi(chart_ball(surface, end.0, end.1).reach()) <= 2.0 * band.zero();
        conceded.then_some(Self { vertex, end })
    }

    /// This end moved `turns` whole turns along `along`, by their enclosure: the
    /// vertex is in the moved box as it is in this one. `None` where the moved box,
    /// wider by the turns' rounding, is no joint's.
    pub(super) fn moved(
        self,
        surface: &Surface<Interval>,
        along: Axis,
        turns: f64,
        band: Band,
    ) -> Option<Self> {
        let on = |(lo, hi): (f64, f64)| {
            (
                certified_lo(wrap_by(value(lo), turns)),
                certified_hi(wrap_by(value(hi), turns)),
            )
        };
        let end = match along {
            Axis::U => (on(self.end.0), self.end.1),
            Axis::V => (self.end.0, on(self.end.1)),
        };
        Self::of(surface, self.vertex, end, band)
    }

    /// **What a reading gives up by a joint lies inside its box, both ways**:
    /// the end, where it gives up `part` of a cell, a rectangle that may hold
    /// some of the face or whose place on the face's boundary is not certain.
    /// `None` where `part` runs past the end's box along either axis, or past
    /// each copy of it a whole turn off on one that is `periodic`. A range of
    /// `part` with no width gives up nothing across it.
    ///
    /// Asked of one axis alone this would give up a strip no wider than a joint
    /// and as long as the cell, which is no meeting at the vertex.
    pub(super) fn gives_up(self, part: ChartRect, periodic: [bool; 2]) -> Option<GivenUp> {
        let holds = |axis: Axis| {
            let (lo, hi) = axis.of(part);
            lo >= hi
                || copies_near(
                    axis.of(self.end),
                    geom::mid_param(lo, hi),
                    periodic[axis.index()],
                )
                .any(|c| c.possible.0 <= lo && hi <= c.possible.1)
        };
        (holds(Axis::U) && holds(Axis::V)).then_some(GivenUp(self))
    }

    /// Whether the end's enclosure spans `span` on `axis`: an edge that ends
    /// there and runs along `axis` may run through all of it.
    pub(super) fn spans(&self, axis: Axis, span: (f64, f64)) -> bool {
        let (lo, hi) = axis.of(self.end);
        lo <= span.0 && span.1 <= hi
    }
}

/// **A joint and that what is given up by it lies in its box**, along both
/// axes ([`JointEnd::gives_up`]): what each concession by a joint holds.
#[derive(Clone, Copy, Debug)]
pub(super) struct GivenUp(JointEnd);

/// **None of the face lies behind a line**: in a cell, on the side of the line
/// away from the face, up to the line, for every value of it. A presentation's
/// rectangle has its side on such a line ([`Self::bound`]), and a cell past one is
/// read as empty ([`super::vacuous`]), by this.
///
/// Take a point of the face there and go straight to the line, over a place
/// that an edge of it covers. The line is met from the side without the face, so
/// the face ends before it, at a line on the same axis with the face on the other
/// side. So where no such line may stand there, there is no such point.
///
/// - *That the way ends on an edge of the line* is the readers' to ask.
///   - Of an empty cell ([`super::vacuous`]) the way is asked over one stretch of
///     the edge, which it covers at every value. No edge runs through the cell, so
///     it is all face or none, and one stretch answers for all of it. It is to be
///     longer than two readings of a vertex may lie apart ([`Stretch`]).
///   - Of a clip ([`super::sides_are_the_faces`]) it is asked over the whole
///     side ([`super::covered`]). An edge covers to its ends' near bounds, and
///     past one only what lies in a joint's box both ways
///     ([`JointEnd::gives_up`]). Beside a corner it makes with a clip on the other
///     axis the side is run on over the part past that clip's line
///     ([`Cover::past_corner`]), and what lies there is behind both.
/// - *An edge on the other axis* is never crossed, and needs no asking.
/// - *On a periodic axis* the way is under a turn, and every copy of a facing
///   line is asked ([`super::beyond`]).
/// - *An edge that is no coordinate line* is not read here: one in the cell has
///   it read by its curve instead, and one on the way past the cell refuses.
/// - *A singular rim*, a pole or an apex, is an end of the chart. The line lies
///   on the same side of it as the cell, so the way never passes one.
/// - *The rectangle's two other sides* may be cut too, by such a line each: a
///   part of the face in the corner both cut away ends at a line facing one of
///   them. That the two lines meet at the vertex rests on its edges reading it in
///   one box, which a stored face's do (`clearance::image_ends`). A pose reads
///   each edge's end off its own map
///   (`work/embedsmooth/a-poses-uses-read-their-ends-off-the-map-not-the-joints-enclosure.md`),
///   and so does the joint that closes a loop round a period: there two readings
///   of one vertex may part by what the body's certificates bind, `4ε`. A clip
///   may then drop a strip of the face as high as they are apart and as long as
///   the cell, which is what the joint concedes there (the parent's docs, "the
///   joint"); and an empty cell no more.
#[derive(Clone, Copy, Debug)]
pub(super) struct Behind(FaceLine);

/// A line of a face's chart, with the face on `side` of it.
#[derive(Clone, Copy, Debug)]
struct FaceLine {
    side: Side,
    line: Interval,
}

impl FaceLine {
    /// A rectangle's side moved to the line, its bound outward.
    fn bound(self, x: &mut (f64, f64), y: &mut (f64, f64)) {
        super::move_side(x, y, self.side, self.line);
    }
}

impl Behind {
    /// The door for a line of the face: `line`, with the face on `side` of it,
    /// and `facing`, every line whose edges may reach into the cell `rect` or
    /// between it and `line`. Either no value of `line` is inside `rect`, so
    /// none of the cell is behind it, or every line that faces it lies past it
    /// whatever the two values are. `None` else.
    ///
    /// That `line`'s enclosure reaches across `rect` ([`PastTheSide`]) is not
    /// enough: some of the cell is behind the line at the values inside, and a
    /// part of the face past a line facing it may be there.
    pub(super) fn of(
        side: Side,
        line: Interval,
        rect: ChartRect,
        facing: &[(Side, Interval)],
    ) -> Option<Self> {
        let (lo, hi) = side.axis().of(rect);
        let inside = if side.low() {
            certified_hi(line) > lo
        } else {
            certified_lo(line) < hi
        };
        let past = |at: Interval| {
            if side.low() {
                certified_lo(at) >= certified_hi(line)
            } else {
                certified_hi(at) <= certified_lo(line)
            }
        };
        let clear = facing.iter().all(|&(s, at)| s != side.far() || past(at));
        (!inside || clear).then_some(Self(FaceLine { side, line }))
    }

    /// The door for a singular side of the chart that the face has a vertex at
    /// ([`super::singular_ends`]): all of the face is on the side's own side of
    /// it, so none is behind it. A sphere's and a spline's chart stop there. A
    /// cone's runs on past the apex, onto the other nappe, and its apex is such
    /// an end only where every vertex of the face is on one nappe
    /// ([`super::nappe`]).
    pub(super) fn end_of_face(&(side, line, _): &SingularEnd) -> Self {
        Self(FaceLine { side, line })
    }

    /// A rectangle's side moved to the line.
    pub(super) fn bound(self, x: &mut (f64, f64), y: &mut (f64, f64)) {
        self.0.bound(x, y);
    }
}

/// **A line's far bound is at a cell's side or past it**, so a rectangle whose
/// side is moved out to it still holds all of the face that it held. That is all
/// this says: the face may be on either side of the line in the cell, which only
/// [`Behind`] tells.
///
/// **So its side is to be read as no zero.** A presentation says two things of the
/// face: the rectangle that holds it, which is true here, and its zero, where the
/// separator vanishes with the face on one side of it, which is not known here. Nor
/// is an edge of another line known to stop at it. A zero, and where its edge stops,
/// are read only at what the pair shares, so [`super::present_chart`] takes this
/// ground only for a line that has none of that on it ([`super::SharedHere::on_line`]).
/// The zero is read by the same [`super::SharedHere`] ([`super::zero_of`]).
///
/// The rows are `a_cell_inside_two_facing_lines_is_presented_whole`, which shares
/// each edge and each vertex in turn, and for the edge
/// `a_face_through_an_arm_inside_a_lines_enclosure_is_not_parted_from_it`, a pair
/// that crosses and would be certified.
#[derive(Clone, Copy, Debug)]
pub(super) struct PastTheSide(FaceLine);

impl PastTheSide {
    /// The one door: `line`, with the face on `side` of it, in the cell `rect`.
    pub(super) fn of(side: Side, line: Interval, rect: ChartRect) -> Option<Self> {
        let (lo, hi) = side.axis().of(rect);
        let past = if side.low() {
            certified_lo(line) <= lo
        } else {
            certified_hi(line) >= hi
        };
        past.then_some(Self(FaceLine { side, line }))
    }

    /// A rectangle's side moved to the line.
    pub(super) fn bound(self, x: &mut (f64, f64), y: &mut (f64, f64)) {
        self.0.bound(x, y);
    }
}

/// **A stretch of a line that an edge runs over by its own ends**, every value
/// of them ([`super::Reach::Certain`]). It says that the edge bounds the face
/// there only where it is longer than two joints ([`Self::holds_the_edge`]). An
/// edge's own reading of its vertex may lie up to `4ε` from what the edge that it
/// meets there reads, where each reads its own image (the joint that closes a loop
/// round a period, and a pose), and so may the end of an edge that faces it, which
/// is read as short of the cell. A stretch no longer than the two together may lie
/// where the one edge has not begun and the other is not looked for.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stretch {
    along: Axis,
    over: (f64, f64),
}

impl Stretch {
    /// What `over`, a range the edge certainly covers `along` the axis it
    /// runs on, has in common with `want`; `None` where that has no width.
    pub(super) fn within(along: Axis, over: (f64, f64), want: (f64, f64)) -> Option<Self> {
        let over = (max_bound(over.0, want.0), min_bound(over.1, want.1));
        (over.0 < over.1).then_some(Self { along, over })
    }

    /// Whether some of the edge itself is in the stretch, and past what an edge
    /// facing it may run on, whichever reading of their vertices is taken: two
    /// places in it lie farther apart than [`BOTH_JOINTS`] in metres, on every line
    /// of the chart over `across`. Those are the cell's, the line's and any between,
    /// where another edge's end may be read twice too.
    ///
    /// The least the two may lie apart is their distance in the chart by the
    /// least norm of the chart's derivative along it, enclosed over the rectangle
    /// between them. Where the stretch is long the derivative turns, so a shorter
    /// one about its middle is asked as well.
    pub(super) fn holds_the_edge(
        self,
        surface: &Surface<Interval>,
        across: (f64, f64),
        band: Band,
    ) -> Option<EdgeThere> {
        let (mut lo, mut hi) = self.over;
        for _ in 0..NARROWINGS {
            let (u, v) = match self.along {
                Axis::U => ((lo, hi), across),
                Axis::V => (across, (lo, hi)),
            };
            let (du, dv, _) = rect_jet(surface, u, v);
            let rate = match self.along {
                Axis::U => du,
                Axis::V => dv,
            };
            let apart = rate.norm() * (value(hi) - value(lo));
            if apart.is_certified() && certified_lo(apart) > BOTH_JOINTS * band.zero() {
                return Some(EdgeThere(()));
            }
            let (middle, half) = (geom::mid_param(lo, hi), 0.125 * (hi - lo));
            (lo, hi) = (middle - half, middle + half);
        }
        None
    }
}

/// How many stretches [`Stretch::holds_the_edge`] asks, each a quarter of the one
/// before: from a whole turn down to a third of a degree.
// work-bound: cap — the stretch is not shown long enough, so the cell is not read as empty and is cut again
const NARROWINGS: usize = 6;

/// How far apart in metres, in `ε`, two readings of one vertex may lie.
const JOINT: f64 = 4.0;

/// The joints of two edges together, the one a cell is past and one facing it.
const BOTH_JOINTS: f64 = 2.0 * JOINT;

/// **Some of an edge is beside a cell**, wherever each of its vertices is read
/// ([`Stretch::holds_the_edge`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct EdgeThere(());

/// **A cell holds none of the face** ([`super::vacuous`]): no edge runs through
/// it, some of a line's edge is beside it, and it lies behind that line. Each
/// is a proof the claim takes, so none can be left out.
#[derive(Clone, Copy, Debug)]
pub(super) struct EmptyCell(());

impl EmptyCell {
    /// The one door.
    pub(super) fn of(_: Behind, _: EdgeThere) -> Self {
        Self(())
    }
}

/// **A stretch of a line that is boundary of the face**, whatever value its
/// enclosures hold but where a [`JointEnd`] concedes it: what a cell's side is
/// read covered by ([`super::covered`]). Its ends may stand the wrong way
/// round, where an edge covers no one place for certain
/// ([`super::line_run`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Cover {
    lo: f64,
    hi: f64,
    /// The vertex at its low end and at its high one, by key: `None` where the
    /// end is a line's bound, or no vertex's.
    vertices: [Option<VertexKey>; 2],
    /// The joint its low end runs to the far bound of, and its high one's
    /// ([`Self::edge`]).
    joints: [Option<JointEnd>; 2],
}

impl Cover {
    /// A whole turn's image: every place on the line.
    pub(super) const WHOLE: Self = Self {
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
        vertices: [None; 2],
        joints: [None; 2],
    };

    /// An edge from its low end to its high one, `along` the axis it runs on:
    /// each end at its near bound, which every value of it covers to. It covers
    /// to an end's far bound only where that is a joint's, and what the side
    /// claimed there gives up, `cut` across the line, lies in the joint's box
    /// too ([`JointEnd::gives_up`]).
    pub(super) fn edge(
        along: Axis,
        (first, low, low_joint): (VertexKey, Interval, Option<JointEnd>),
        (last, high, high_joint): (VertexKey, Interval, Option<JointEnd>),
        cut: (f64, f64),
        periodic: [bool; 2],
    ) -> Self {
        let far = |joint: Option<JointEnd>| {
            let joint = joint?;
            let over = along.of(joint.end);
            let part = match along {
                Axis::U => (over, cut),
                Axis::V => (cut, over),
            };
            let GivenUp(held) = joint.gives_up(part, periodic)?;
            Some(held)
        };
        let joints = [far(low_joint), far(high_joint)];
        let [low_end, high_end] = joints.map(|joint| joint.map(|j| along.of(j.end)));
        Self {
            lo: low_end.map_or(certified_hi(low), |end| end.0),
            hi: high_end.map_or(certified_lo(high), |end| end.1),
            joints,
            vertices: [Some(first), Some(last)],
        }
    }

    /// Across one vertex two edges of a line share by key, `a` and `b` its
    /// place as each stores it. **Nothing is conceded to either enclosure's
    /// width**: the one edge covers the line up to the vertex and the other
    /// on from it, so the stretch is boundary wherever in the two the vertex
    /// is, as both edges' directions are certain: [`super::forward`] refuses
    /// one shorter than its ends' enclosures, whose other end might lie in the
    /// stretch, so its run is not joined. That they are readings of one place is
    /// the key's, which the
    /// body's certificates bind within `4ε` (the parent's docs, "the
    /// joint").
    pub(super) fn across_vertex(vertex: VertexKey, a: Interval, b: Interval) -> Self {
        Self {
            lo: min_bound(certified_lo(a), certified_lo(b)),
            hi: max_bound(certified_hi(a), certified_hi(b)),
            vertices: [Some(vertex); 2],
            joints: [None; 2],
        }
    }

    /// A range of no edge, `[lo, hi]`.
    #[cfg(test)]
    pub(super) fn stated(lo: f64, hi: f64) -> Self {
        Self {
            lo,
            hi,
            vertices: [None; 2],
            joints: [None; 2],
        }
    }

    /// This range with `vertices` at its ends.
    #[cfg(test)]
    pub(super) fn between(self, vertices: [Option<VertexKey>; 2]) -> Self {
        Self { vertices, ..self }
    }

    /// From an edge's end `end` on past the vertex there to the far bound of
    /// the line that `past` is of, through that vertex: of the side of a
    /// rectangle that this line cuts too. The edge leaves the vertex `away` along its line
    /// (the sign), and only onto the line's face side: wherever in `end` the vertex
    /// is, a place there is then on the edge, or past the vertex and so past
    /// the line, where `past` proves that there is none of the face. `None` for an
    /// edge that leaves the other way, which covers nothing before its own certain
    /// start. That the end and the line meet at
    /// one vertex is the key's, as in [`Self::across_vertex`].
    pub(super) fn past_corner(
        (vertex, end): (VertexKey, Interval),
        away: f64,
        past: Behind,
    ) -> Option<Self> {
        let Behind(FaceLine { side, line }) = past;
        let (lo, hi) = span_of(end);
        (if side.low() { away > 0.0 } else { away < 0.0 }).then(|| {
            if side.low() {
                Self {
                    lo: min_bound(lo, certified_lo(line)),
                    hi,
                    vertices: [None, Some(vertex)],
                    joints: [None; 2],
                }
            } else {
                Self {
                    lo,
                    hi: max_bound(hi, certified_hi(line)),
                    vertices: [Some(vertex), None],
                    joints: [None; 2],
                }
            }
        })
    }

    /// Its two ends, the low one first where it covers any one place for
    /// certain.
    pub(super) fn span(self) -> (f64, f64) {
        (self.lo, self.hi)
    }

    /// The vertex at its low end and at its high one.
    pub(super) fn vertices(self) -> [Option<VertexKey>; 2] {
        self.vertices
    }

    /// The joint each end runs to the far bound of, the low one first.
    pub(super) fn joints(self) -> [Option<JointEnd>; 2] {
        self.joints
    }
}

/// **A corner of a presentation's rectangle that stands for a shared
/// vertex** ([`Zero::Point`]): the face's part of the rectangle lies in the
/// quadrant the corner's two sides bound from the vertex, but for what a
/// [`JointEnd`] concedes.
///
/// [`Zero::Point`]: super::Zero::Point
#[derive(Clone, Copy, Debug)]
pub(super) struct CornerAt(VertexKey);

impl CornerAt {
    /// The vertex.
    pub(super) fn key(self) -> VertexKey {
        self.0
    }

    /// The corner two clips on different axes make at `vertex`, an end of
    /// an edge of each. Each clip's side is its line's outward bound, so the
    /// vertex is in the rectangle, and the face's part is its quadrant,
    /// wherever in their enclosures the two lines are. `None` where they make
    /// none there.
    pub(super) fn of_clips(b: &Boundary, c: &Clip, d: &Clip, vertex: VertexKey) -> Option<Self> {
        let ends_there = |c: &Clip| {
            c.collapsed == Some(vertex)
                || c.edges
                    .iter()
                    .any(|&i| b.edges.get(i).is_some_and(|e| e.ends.contains(&vertex)))
        };
        (c.side.axis() != d.side.axis() && ends_there(c) && ends_there(d)).then_some(Self(vertex))
    }

    /// The corner of `rect` at `vertex` by the vertex's own two lines, one
    /// on each axis, each on the side of `rect` named with it.
    ///
    /// Where no value of either line is inside `rect` ([`OnSide::Beside`]),
    /// the vertex is at the corner or past it whatever it is, and `rect` in
    /// its quadrant. Where `rect` lies inside a line's enclosure
    /// ([`OnSide::Around`]) the vertex may lie anywhere across it, with the
    /// face on past it. The rectangle's sides move out to the two lines' far
    /// bounds, so it drops none of the face, however long it is. What is conceded
    /// is that its corner stands for the vertex, and both lie in the two lines'
    /// box, so that only where the box is a [`JointEnd`]'s. The separator is then
    /// read by its value at the corner, zero within ε, as at a corner of two exact
    /// lines whose vertex is stored within ε of them ([`super::sign_on`]).
    ///
    /// **That concession has a depth and no length.** Where the two faces cross no
    /// deeper than ε inside the lines' enclosure, this cell is certified though the
    /// crossing runs as far from the vertex as the cell does; with exact lines it
    /// is too. That they meet at the vertex alone is the pair's to say and not this
    /// cell's: past the enclosure a face that goes on through the other is in the
    /// next cell. `None` where the lines are neither.
    pub(super) fn of_lines(
        surface: &Surface<Interval>,
        vertex: VertexKey,
        rect: ChartRect,
        (s, u): (Side, Interval),
        (t, v): (Side, Interval),
        band: Band,
    ) -> Option<Self> {
        if (s.axis(), t.axis()) != (Axis::U, Axis::V) {
            return None;
        }
        let read = [line_on_side(u, s, rect)?, line_on_side(v, t, rect)?];
        let everywhere = read.iter().all(|r| matches!(r, OnSide::Beside));
        if everywhere {
            return Some(Self(vertex));
        }
        JointEnd::of(surface, vertex, (span_of(u), span_of(v)), band)
            .map(|joint| Self(joint.vertex))
    }

    /// The corner of a rectangle whose map is built at `vertex`'s own place, or
    /// at an edge's end there, which the body's certificates bind to it (the
    /// parent's docs, "the joint"). The map's origin encloses that place, so
    /// the corner is it at every value.
    pub(super) fn built_at(vertex: VertexKey) -> Self {
        Self(vertex)
    }
}

impl PartialEq<VertexKey> for CornerAt {
    fn eq(&self, other: &VertexKey) -> bool {
        self.0 == *other
    }
}
