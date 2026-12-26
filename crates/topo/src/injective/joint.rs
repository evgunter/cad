//! **What a reader may concede inside an enclosure, and the proof it holds
//! that it may.** A reader claims what is true of every value an enclosure
//! holds. The one exception is the joint: two readings of one vertex may lie
//! `4ε` apart in metres (the parent's docs, "the joint"), so what happens
//! inside an enclosure no wider than that is a meeting at the vertex.
//! ([`ThinLine`] is a second one, which a row is to remove.)
//!
//! The types here are what a reader that names, covers or empties hands on,
//! and their fields are private: each is built only by a door that either
//! measures the enclosure ([`JointEnd`], [`ThinLine`]) or states a claim that
//! holds at every value. So a shared vertex ([`CornerAt`], a [`Zero::Point`]'s),
//! and a stretch of a line said to be boundary ([`Cover`]) cannot be claimed
//! from a wide enclosure by leaving a check out.
//!
//! [`Zero::Point`]: super::Zero::Point

use super::{
    Axis, Boundary, ChartRect, Clip, OnSide, Side, certified_hi, certified_lo, chart_ball,
    line_on_side, rect_jet, span_of, speeds,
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

    /// Whether `span`, on `axis`, lies whole inside the end's enclosure.
    pub(super) fn holds(&self, axis: Axis, span: (f64, f64)) -> bool {
        let (lo, hi) = axis.of(self.end);
        lo <= span.0 && span.1 <= hi
    }
}

/// **A line no wider than a joint concedes**, all along a span: the image of
/// its enclosure is at most `4ε` across there, by the chart's speed across
/// the line.
///
/// **An exception to the rule, and no part of it**: a joint is a meeting at
/// a vertex both faces hold, and a line runs where they may share nothing.
/// What a reader leaves unread across it is a strip of the face up to `4ε`
/// wide, and a crossing in the strip goes unseen. [`super::vacuous`]'s touch
/// alone takes it, and the row that removes it, with the bodies that need
/// it, is
/// `work/embedchart/the-vacuous-touch-keeps-few-ulps-past-a-cells-side.md`.
#[derive(Clone, Copy, Debug)]
pub(super) struct ThinLine(());

impl ThinLine {
    /// The one door: the line `at` held on `held`, over `span` along it.
    pub(super) fn of(
        surface: &Surface<Interval>,
        held: Axis,
        at: Interval,
        span: (f64, f64),
        band: Band,
    ) -> Option<Self> {
        let line = span_of(at);
        if line.0 == line.1 {
            return Some(Self(()));
        }
        let (u, v) = match held {
            Axis::U => (line, span),
            Axis::V => (span, line),
        };
        let speed = super::at(speeds(rect_jet(surface, u, v))[held.index()]);
        let across = speed * (super::at(line.1) - super::at(line.0));
        (certified_hi(across) <= 4.0 * band.zero()).then_some(Self(()))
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
}

impl Cover {
    /// A whole turn's image: every place on the line.
    pub(super) const WHOLE: Self = Self {
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    };

    /// An edge from its low end to its high one, `along` the axis it runs on:
    /// each end at its near bound, which every value of it covers to, and at
    /// its far bound only where it is a joint's.
    pub(super) fn edge(
        along: Axis,
        (low, low_joint): (Interval, Option<JointEnd>),
        (high, high_joint): (Interval, Option<JointEnd>),
    ) -> Self {
        Self {
            lo: low_joint.map_or(certified_hi(low), |j| along.of(j.end).0),
            hi: high_joint.map_or(certified_lo(high), |j| along.of(j.end).1),
        }
    }

    /// Across one vertex two edges of a line share by key, `a` and `b` its
    /// place as each stores it. **Nothing is conceded to either enclosure's
    /// width**: the one edge covers the line up to the vertex and the other
    /// on from it, so the stretch is boundary wherever in the two the vertex
    /// is. That they are readings of one place is the key's, which the
    /// body's certificates bind within `4ε` (the parent's docs, "the
    /// joint").
    pub(super) fn across_vertex(a: Interval, b: Interval) -> Self {
        Self {
            lo: min_bound(certified_lo(a), certified_lo(b)),
            hi: max_bound(certified_hi(a), certified_hi(b)),
        }
    }

    /// From an edge's end `end` on past the vertex there to the far bound of
    /// `line`, a line on `side` through that vertex. **Nothing is conceded to
    /// the line's width**: what lies past the vertex is past `line`, off its
    /// face side, wherever in its enclosure `line` is, so none of the face is
    /// beside it. That the end and the line meet at one vertex is the key's,
    /// as in [`Self::across_vertex`]. What bounds the face there is `line`'s own edges, which the caller asks
    /// about apart ([`super::run_on`]).
    pub(super) fn past_corner(end: Interval, side: Side, line: Interval) -> Self {
        let (lo, hi) = span_of(end);
        if side.low() {
            Self {
                lo: min_bound(lo, certified_lo(line)),
                hi,
            }
        } else {
            Self {
                lo,
                hi: max_bound(hi, certified_hi(line)),
            }
        }
    }

    /// Its two ends, the low one first where it covers any one place for
    /// certain.
    pub(super) fn span(self) -> (f64, f64) {
        (self.lo, self.hi)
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
    /// face on past it, and that is conceded only where the vertex's place
    /// is a [`JointEnd`]. `None` where it is neither.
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

    /// The corner of a rectangle whose map is built at `vertex`'s own place:
    /// the corner is the vertex, by construction.
    pub(super) fn built_at(vertex: VertexKey) -> Self {
        Self(vertex)
    }
}

impl PartialEq<VertexKey> for CornerAt {
    fn eq(&self, other: &VertexKey) -> bool {
        self.0 == *other
    }
}
