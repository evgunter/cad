//! **A loft's match and the struts it gives** (`crates/sweep/README.md`,
//! "A loft's correspondence is written on the loft").
//!
//! A [`LoftMatch`] is what the author states. [`Struts`] is what the skin
//! reads: where every strut passes through every section, each section's
//! points in the order its loop is walked. One wall runs between two
//! consecutive struts, and [`Round::rim`] is what that wall has on one
//! section.

use core::cmp::Ordering;
use core::fmt;

use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Margin, Point2, Point3, Real, Sign, Tol};
use profile::SketchPlane;

use crate::skin::{ProfileRefusal, Sides, SkinError, counted};
use crate::swept::{CapEnd, SweptKind, SweptSeg, decide};
use crate::wrap::Faced;

/// **What an end of a loft is** (`crates/sweep/README.md`, "How a loft
/// ends"): its first or last outline, closed by a flat cap, or a point,
/// which closes the walls by itself.
#[derive(Clone, Copy, Debug)]
pub enum LoftEnd<T: Real> {
    /// The outline there, filled in.
    Outline,
    /// This point, past the outline there.
    Point(Point3<T>),
}

/// **The two ends of a loft** ([`LoftEnd`]), both outlines by default.
#[derive(Clone, Copy, Debug)]
pub struct LoftEnds<T: Real> {
    /// Before the first outline.
    pub start: LoftEnd<T>,
    /// After the last.
    pub end: LoftEnd<T>,
}

impl<T: Real> Default for LoftEnds<T> {
    fn default() -> Self {
        Self {
            start: LoftEnd::Outline,
            end: LoftEnd::Outline,
        }
    }
}

impl<T: Real> LoftEnds<T> {
    /// The end.
    #[must_use]
    pub const fn at(&self, end: CapEnd) -> LoftEnd<T> {
        match end {
            CapEnd::Start => self.start,
            CapEnd::End => self.end,
        }
    }

    /// The point the loft ends at there; `None` at an outline.
    #[must_use]
    pub const fn point(&self, end: CapEnd) -> Option<Point3<T>> {
        match self.at(end) {
            LoftEnd::Outline => None,
            LoftEnd::Point(at) => Some(at),
        }
    }

    /// The points, each with the end it is at.
    pub(crate) fn points(&self) -> impl Iterator<Item = (CapEnd, Point3<T>)> + '_ {
        [CapEnd::Start, CapEnd::End]
            .into_iter()
            .filter_map(|end| Some((end, self.point(end)?)))
    }

    /// The stops of a loft of `sections` outlines with these ends.
    pub(crate) const fn stops(&self, sections: usize) -> Stops {
        Stops {
            sections,
            start: self.point(CapEnd::Start).is_some(),
            end: self.point(CapEnd::End).is_some(),
        }
    }
}

/// **What a loft's walls pass through, first to last**: the point before
/// its first outline where it has one, its outlines, and the point after
/// the last. The v-direction counts these, and a body's slabs lie between
/// two of them, while the match and every number a caller gives count the
/// outlines alone.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stops {
    sections: usize,
    start: bool,
    end: bool,
}

impl Stops {
    /// How many there are.
    pub(crate) const fn len(self) -> usize {
        self.sections + self.points()
    }

    /// How many are points.
    pub(crate) const fn points(self) -> usize {
        self.start as usize + self.end as usize
    }

    /// How many are outlines.
    pub(crate) const fn sections(self) -> usize {
        self.sections
    }

    /// Which outline stop `stop` is; `None` for a point.
    pub(crate) fn section(self, stop: usize) -> Option<usize> {
        stop.checked_sub(usize::from(self.start))
            .filter(|&section| section < self.sections)
    }

    /// The stop that outline `section` is.
    pub(crate) fn stop(self, section: usize) -> usize {
        section + usize::from(self.start)
    }

    /// The stretch from stop `stop` to the next, by what is at its ends.
    pub(crate) fn slab(self, stop: usize) -> LoftSlab {
        match (self.section(stop), self.section(stop + 1)) {
            (Some(section), Some(_)) => LoftSlab::Sections(section),
            (Some(section), None) => LoftSlab::Point {
                end: CapEnd::End,
                section,
            },
            (None, Some(section)) => LoftSlab::Point {
                end: CapEnd::Start,
                section,
            },
            (None, None) => unreachable!("a loft has an outline between its points"),
        }
    }
}

/// **A slab of a loft**, the stretch between two neighbours of its stack,
/// as a refusal names it.
///
/// **Not carried to the façade's curated list, by decision**, which
/// `scripts/payload-rung-sweep.py` cites: a Python caller reads which slab
/// off the sentence. One that has to branch on it makes this false.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoftSlab {
    /// Between this section and the next.
    Sections(usize),
    /// Between the point at an end and the section beside it.
    Point {
        /// Which end the point is at.
        end: CapEnd,
        /// The section.
        section: usize,
    },
}

impl LoftSlab {
    /// What it lies between, the lower first.
    #[must_use]
    pub const fn between(self) -> [MatchSite; 2] {
        match self {
            Self::Sections(section) => [
                MatchSite::Section { section },
                MatchSite::Section {
                    section: section + 1,
                },
            ],
            Self::Point { end, section } => {
                let (point, section) = (MatchSite::Point { end }, MatchSite::Section { section });
                match end {
                    CapEnd::Start => [point, section],
                    CapEnd::End => [section, point],
                }
            }
        }
    }
}

impl fmt::Display for LoftSlab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Sections(section) => write!(f, "{}", crate::loft::SlabPair(section)),
            Self::Point { .. } => {
                let [lower, upper] = self.between();
                write!(f, "{lower} and {upper}")
            }
        }
    }
}

/// **Which point of one section joins which point of the next**, as the
/// loft's author states it. The sections do not hold it, so every loft
/// takes one and none is assumed.
#[derive(Clone, Debug, PartialEq)]
pub enum LoftMatch<T: Real> {
    /// Strut `k` passes through vertex `k` of every section's loop,
    /// counted from where each loop starts, so a loop started from
    /// another vertex carries a twist. It needs as many vertices on every
    /// section.
    InOrder,
    /// The author's own struts, in any order. Every vertex of every
    /// section needs one.
    Struts(Vec<Strut<T>>),
    /// Two points correspond where one plane touches both sections with
    /// both on one side of it: for sections in parallel planes, where the
    /// outlines face the same way. Every section's sides are walked by
    /// the direction they face, all the sections by one set of
    /// directions. It reads no written start and no centre, and needs
    /// every outline convex, but for a loft of one outline to a point,
    /// which has nothing to join and builds alike under every match. A wall that comes to a corner needs v-degree 1
    /// ([`SkinError::CornerRimDegree`]), and only there are holes held to
    /// keep clear of each other.
    Wrap,
}

/// One strut of [`LoftMatch::Struts`].
#[derive(Clone, Debug, PartialEq)]
pub struct Strut<T: Real> {
    /// The loop it is of, in canonical order: the outer `0`, then the
    /// holes as written.
    pub loop_index: usize,
    /// Where it meets each section, the first section's end first.
    pub ends: Vec<StrutEnd<T>>,
}

/// **Where a strut meets one section**, on the loop it is of, in the
/// loop's canonical numbering ([`profile::ValidatedLoop::vertices`] and
/// [`profile::ValidatedLoop::segments`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StrutEnd<T: Real> {
    /// At vertex `0`, the start of side `0`, and so on.
    Vertex(usize),
    /// Inside a side.
    Within {
        /// The side.
        side: usize,
        /// How far along it, by arc length from its start, as a part of
        /// its whole length: between 0 and 1, and at neither, where the
        /// point is a vertex.
        fraction: T,
    },
}

impl<T: Real> StrutEnd<T> {
    /// The side whose stretch leaves this point, walking the loop on.
    #[must_use]
    pub const fn leaves(&self) -> usize {
        match *self {
            Self::Vertex(v) => v,
            Self::Within { side, .. } => side,
        }
    }
}

/// **What a wall has on one section**: the stretch of the section between
/// the wall's two struts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rim<T: Real> {
    /// Nothing but a point: both struts pass through it.
    Point(StrutEnd<T>),
    /// Part of one side, or all of it. No rim turns a corner, since every
    /// vertex lies on a strut.
    Side {
        /// The side.
        side: usize,
        /// Where the wall's first strut meets it: the vertex it starts
        /// at, or a point within it.
        from: StrutEnd<T>,
        /// Where the wall's second strut meets it: a point within it, or
        /// the vertex it ends at.
        to: StrutEnd<T>,
    },
}

/// **One section's loop, walked once round, as the struts cut it.**
///
/// Two struts through one point of the section hold one entry of
/// `points`, so that they share it is this value's to say, and no reader
/// compares two ends to find out.
#[derive(Clone, Debug, PartialEq)]
pub struct Round<T: Real> {
    /// The distinct points the struts pass through, in the order the loop
    /// is walked. Every vertex of the loop is one of them.
    points: Vec<StrutEnd<T>>,
    /// Strut `k`'s place in `points`, counted on past the loop's end and
    /// never falling, so that the last strut's place is at most one whole
    /// round past the first's. Two struts at one place share its point,
    /// and two a whole round apart have the loop between them.
    at: Vec<usize>,
}

impl<T: Real> Round<T> {
    /// The walk over `points` with strut `k` at place `at[k]`.
    ///
    /// # Panics
    ///
    /// On a kernel bug: places that fall, that run more than once round,
    /// that step over a point, or that do not start in the first round.
    pub(crate) fn new(points: Vec<StrutEnd<T>>, at: Vec<usize>) -> Self {
        let n = points.len();
        let round = |k: usize| at.get(k).copied().unwrap_or(at[0] + n);
        assert!(
            n > 0
                && !at.is_empty()
                && at[0] < n
                && (0..at.len()).all(|k| round(k) <= round(k + 1) && round(k + 1) - round(k) <= 1),
            "struts at places {at:?} do not walk {n} points once round"
        );
        Self { points, at }
    }

    /// How many struts there are, and so how many walls.
    #[must_use]
    pub fn struts(&self) -> usize {
        self.at.len()
    }

    /// The distinct points the struts pass through, in the order the loop
    /// is walked.
    #[must_use]
    pub fn points(&self) -> &[StrutEnd<T>] {
        &self.points
    }

    /// Where strut `k` meets the section.
    #[must_use]
    pub fn end(&self, k: usize) -> StrutEnd<T> {
        self.points[self.at[k] % self.points.len()]
    }

    /// Whether the section gives the wall from strut `k` to the next a
    /// corner: both struts pass through one point of it.
    #[must_use]
    pub fn is_corner(&self, k: usize) -> bool {
        matches!(self.rim(k), Rim::Point(_))
    }

    /// The last of the struts that share strut `k`'s point, walking on
    /// from it: the one that starts the side leaving that point, so each
    /// point has one.
    #[must_use]
    pub fn leaving(&self, k: usize) -> usize {
        let n = self.struts();
        (0..n)
            .map(|step| (k + step) % n)
            .find(|&at| !self.is_corner(at))
            .unwrap_or_else(|| unreachable!("the walls hold every side of the loop"))
    }

    /// What the wall from strut `k` to the next has on the section.
    #[must_use]
    pub fn rim(&self, k: usize) -> Rim<T> {
        let n = self.points.len();
        let from = self.at[k];
        let to = self.at.get(k + 1).copied().unwrap_or(self.at[0] + n);
        if from == to {
            return Rim::Point(self.points[from % n]);
        }
        Rim::Side {
            side: self.points[from % n].leaves(),
            from: self.points[from % n],
            to: self.points[to % n],
        }
    }
}

/// **A loft's struts, as its skin reads them**: for each loop, one
/// [`Round`] per section, strut `k` of every round being one strut.
/// Loops are in canonical order, the outer first.
#[derive(Clone, Debug, PartialEq)]
pub struct Struts<T: Real> {
    loops: Vec<Vec<Round<T>>>,
    /// `[loop][strut]`: the strut's place in the author's list. Empty
    /// where the match lists none.
    listed: Vec<Vec<usize>>,
    /// `[loop][strut]`: what the author drew that the strut is at. Empty
    /// but under [`LoftMatch::Wrap`].
    faced: Vec<Vec<Vec<Faced>>>,
}

impl<T: Real> Struts<T> {
    /// The rounds `[loop][section]`.
    ///
    /// # Panics
    ///
    /// On a kernel bug: sections of one loop with different numbers of
    /// struts.
    pub(crate) fn new(loops: Vec<Vec<Round<T>>>) -> Self {
        assert!(
            loops
                .iter()
                .all(|lp| lp.iter().all(|r| r.struts() == lp[0].struts())),
            "a strut passes through every section"
        );
        Self {
            loops,
            listed: Vec::new(),
            faced: Vec::new(),
        }
    }

    /// These struts, each by its place in the author's list, `[loop][strut]`.
    fn listed_at(self, listed: Vec<Vec<usize>>) -> Self {
        Self { listed, ..self }
    }

    /// These struts, each by what the author drew that it is at.
    pub(crate) fn at(self, faced: Vec<Vec<Vec<Faced>>>) -> Self {
        Self { faced, ..self }
    }

    /// What the author drew that strut `k` of loop `l` is at, under
    /// [`LoftMatch::Wrap`]: a piece of each section that has one there, in
    /// the sections' order. Empty under another match.
    #[must_use]
    pub fn faced(&self, l: usize, k: usize) -> &[Faced] {
        self.faced
            .get(l)
            .and_then(|lp| lp.get(k))
            .map_or(&[], Vec::as_slice)
    }

    /// Strut `k` of loop `l`'s place in the list of
    /// [`LoftMatch::Struts`]; `None` where the match lists none.
    #[must_use]
    pub fn listed(&self, l: usize, k: usize) -> Option<usize> {
        self.listed.get(l)?.get(k).copied()
    }

    /// How many loops there are.
    #[must_use]
    pub fn loops(&self) -> usize {
        self.loops.len()
    }

    /// How many walls loop `l` has around it, one from each strut to the
    /// next.
    #[must_use]
    pub fn walls(&self, l: usize) -> usize {
        self.loops[l].first().map_or(0, Round::struts)
    }

    /// Loop `l` of section `section`, walked once round.
    #[must_use]
    pub fn round(&self, l: usize, section: usize) -> &Round<T> {
        &self.loops[l][section]
    }
}

geom_core::decisions! {
    /// What a loft decides of the struts its author lists.
    pub enum StrutRead {
        /// An end part way along a side is apart from the side's two
        /// vertices, by the length of the side between them.
        EndWithin,
        /// Which of two ends on one side comes first, by the length of
        /// the side between them.
        EndsApart,
    }
}

/// **Why a match does not decide a loft's walls.** A strut is told by its
/// place in the author's list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MatchError {
    /// Two sections have different numbers of loops. Loops pair outer to
    /// outer and holes as written, whatever the match.
    LoopCounts {
        /// The first section that differs from section 0.
        section: usize,
        /// Section 0's loops.
        first: usize,
        /// This section's.
        this: usize,
    },
    /// [`LoftMatch::InOrder`] over two sections whose loops have
    /// different numbers of vertices.
    VertexCounts {
        /// The loop, in canonical order.
        loop_index: usize,
        /// The first section and its count, then the first that differs
        /// from it and its own.
        counts: [(usize, usize); 2],
        /// Whether [`LoftMatch::Wrap`] joins the sections, and so is what
        /// the refusal offers.
        wraps: bool,
    },
    /// No strut passes through a vertex.
    VertexWithoutStrut {
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
        /// The vertex.
        vertex: usize,
    },
    /// A strut has other than one end for each section.
    EndCount {
        /// The strut.
        strut: usize,
        /// Its ends.
        ends: usize,
        /// The sections.
        sections: usize,
    },
    /// A strut is of a loop the sections do not have.
    NoSuchLoop {
        /// The strut.
        strut: usize,
        /// The loop it is of.
        loop_index: usize,
        /// How many the sections have.
        loops: usize,
    },
    /// A strut ends at a vertex or a side its section's loop does not
    /// have.
    NoSuchEnd {
        /// The strut.
        strut: usize,
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
        /// The vertex or side named.
        named: usize,
        /// How many of each the loop has.
        sides: usize,
    },
    /// An end stated part way along a side is at one of the side's
    /// vertices, or past it.
    EndNotWithin {
        /// The strut.
        strut: usize,
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
        /// The side.
        side: usize,
    },
    /// Whether an end is within its side is in the band
    /// ([`StrutRead::EndWithin`]).
    EndUndecided {
        /// The strut.
        strut: usize,
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
        /// The side.
        side: usize,
        /// The reading.
        source: Indeterminate,
    },
    /// Two struts end at one point of every section, so they are one.
    StrutTwice {
        /// The struts.
        struts: [usize; 2],
    },
    /// A loop's struts share so many points that they follow each other
    /// round every section in more than one order, each with walls of its
    /// own.
    WallsUndecided {
        /// The loop, in canonical order.
        loop_index: usize,
        /// The first section with one vertex there and no strut's end
        /// apart from it, so that any wall could go the whole way round
        /// it; `None` where no section is.
        one_point: Option<usize>,
    },
    /// Which of two ends on one side comes first is in the band
    /// ([`StrutRead::EndsApart`]).
    EndsUndecided {
        /// The struts.
        struts: [usize; 2],
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
        /// The reading.
        source: Indeterminate,
    },
    /// Two struts are neighbours round one section, and not, or the other
    /// way about, round another, so walls would cross.
    StrutsCross {
        /// The struts, in their order round the first section.
        struts: [usize; 2],
        /// The section they do not follow each other round.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
    },
    /// Along an edge that a wall shares with another, or with a cap, the
    /// corner between them turns from convex to concave where they do not
    /// lie flat: past that place they pass through each other, or,
    /// `pinched`, one of them has no width there. (Where they lie flat
    /// the edge ends there, and the loft builds.) Between two walls the
    /// match is what joined sides that run apart, and through a cap the
    /// cause is how the section is tilted.
    WallsFold {
        /// What the walls run between there.
        slab: LoftSlab,
        /// The loop, in canonical order.
        loop_index: usize,
        /// Which edge.
        at: WallsMeet,
        /// Whether a wall is without width there, rather than folded.
        pinched: bool,
        /// The side of the first section and the side of the second that
        /// one wall beside the edge joins and that run opposite ways there;
        /// `None` where none do.
        opposed: Option<[usize; 2]>,
        /// The vertex of the second section for vertex 0 of the first to
        /// be joined to, the rest in order and the later sections moved
        /// round with the second: a match that was tried, and builds.
        /// `None` where none did.
        join: Option<usize>,
    },
    /// [`LoftMatch::Wrap`] over a section whose plane is not parallel to
    /// the first one's, or faces the other way.
    NotParallel {
        /// The section.
        section: usize,
        /// Whether the sections have the vertices for
        /// [`LoftMatch::InOrder`], which is then offered.
        in_order: bool,
    },
    /// Whether a section's plane is parallel to the first one's is in the
    /// band ([`crate::WrapRead::Parallel`], [`crate::WrapRead::Facing`]).
    ParallelUndecided {
        /// The section.
        section: usize,
        /// The reading.
        source: Indeterminate,
    },
    /// [`LoftMatch::Wrap`] over an outline that is not convex.
    NotConvex {
        /// The first vertex that turns back, or arc that bends the other
        /// way.
        at: MatchSite,
        /// Whether the sections have the vertices for
        /// [`LoftMatch::InOrder`], which is then offered.
        in_order: bool,
    },
    /// Whether an outline turns on or back at a vertex is in the band
    /// ([`crate::WrapRead::Apart`]).
    ConvexUndecided {
        /// The vertex.
        at: MatchSite,
        /// The reading.
        source: Indeterminate,
    },
    /// Whether two sides face one direction, and so meet along one flat
    /// wall, is undecided ([`crate::WrapRead::Apart`],
    /// [`crate::WrapRead::Ends`]).
    FacingUndecided {
        /// The sides.
        sides: [MatchSite; 2],
        /// The reading; `None` where each reading is decided and they do
        /// not agree: each side faces as a third does, and not as the
        /// other, or an arc that faces them tells them apart.
        source: Option<Indeterminate>,
    },
    /// Whether a vertex part way along a straight run meets a vertex of the
    /// run parallel to it is in the band ([`crate::WrapRead::Ends`]).
    StationUndecided {
        /// The vertex.
        at: MatchSite,
        /// The reading; `None` where each is decided and they do not agree:
        /// it meets a vertex that another meets, and not that one.
        source: Option<Indeterminate>,
    },
    /// Two holes under [`LoftMatch::Wrap`] touch or cross between two
    /// sections, though they are clear of each other on both.
    HolesCross {
        /// The holes' loops, in canonical order.
        holes: [usize; 2],
        /// The first of the two sections.
        slab: usize,
    },
    /// Whether two holes keep clear of each other between two sections is
    /// in the band ([`crate::WrapRead::HolesApart`]).
    HolesUndecided {
        /// The holes' loops, in canonical order.
        holes: [usize; 2],
        /// The first of the two sections.
        slab: usize,
        /// The reading.
        source: Indeterminate,
    },
}

/// **An edge of a loft that a wall meets another face along**
/// ([`MatchError::WallsFold`]).
///
/// **Not carried to the façade's curated list, by decision**, which
/// `scripts/payload-rung-sweep.py` cites: a Python caller reads which edge
/// off the sentence. One that has to branch on it makes this false.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallsMeet {
    /// The seam at a strut, between the wall before it and the wall after.
    Strut {
        /// The strut.
        strut: usize,
    },
    /// A seam inside a wall, where its arcs are joined.
    Joint {
        /// The wall: from strut `wall` to the next.
        wall: usize,
        /// The joint along it.
        joint: usize,
    },
    /// The side of an interior section where the wall below meets the
    /// wall above.
    Section {
        /// The section.
        section: usize,
        /// The wall.
        wall: usize,
    },
    /// A wall's rim on the cap over an end section.
    Cap {
        /// The section.
        section: usize,
        /// The wall.
        wall: usize,
    },
}

/// **A part of a section that a [`MatchError`] names**, for a caller that
/// knows it by another name than its number. Its own text counts from
/// one, as every number in the refusal does ([`geom_core::ordinal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchSite {
    /// The point the loft ends at, which is no part of a section.
    Point {
        /// The end.
        end: CapEnd,
    },
    /// A whole section.
    Section {
        /// The section.
        section: usize,
    },
    /// A section's loop.
    Loop {
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
    },
    /// A vertex of it.
    Vertex {
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
        /// The vertex.
        vertex: usize,
    },
    /// A side of it.
    Side {
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
        /// The side.
        side: usize,
    },
}

impl fmt::Display for MatchSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let nth = geom_core::ordinal;
        let on =
            |section, loop_index| format!("section {}'s loop {}", nth(section), nth(loop_index));
        match *self {
            Self::Point { end } => f.write_str(match end {
                CapEnd::Start => "the loft's start point",
                CapEnd::End => "the loft's end point",
            }),
            Self::Section { section } => {
                write!(f, "section {}", nth(section))
            }
            Self::Loop {
                section,
                loop_index,
            } => f.write_str(&on(section, loop_index)),
            Self::Vertex {
                section,
                loop_index,
                vertex,
            } => write!(f, "vertex {} of {}", nth(vertex), on(section, loop_index)),
            Self::Side {
                section,
                loop_index,
                side,
            } => write!(f, "side {} of {}", nth(side), on(section, loop_index)),
        }
    }
}

impl MatchError {
    /// **The refusal's one sentence**, `name` writing each part of a
    /// section it speaks of. The kernel's own `Display` numbers them
    /// ([`MatchSite`]'s) and a document names what its author drew, so
    /// both say one thing. Each ends in a match that would build.
    ///
    /// What is counted is counted from one. A recourse that has the reader
    /// type an index says the values it may have, as the field takes them.
    ///
    /// # Errors
    ///
    /// The writer's.
    pub fn write_naming<W: fmt::Write>(
        &self,
        out: &mut W,
        name: impl Fn(&mut W, MatchSite) -> fmt::Result,
    ) -> fmt::Result {
        let strut = |i: usize| geom_core::ordinal(i);
        match *self {
            Self::LoopCounts {
                section,
                first,
                this,
            } => {
                out.write_str("a loft joins its sections loop by loop, but ")?;
                name(out, MatchSite::Section { section: 0 })?;
                write!(out, " has {} and ", counted(first, "loop", "loops"))?;
                name(out, MatchSite::Section { section })?;
                write!(
                    out,
                    " has {this}. Recourse: give both the same number of loops"
                )
            }
            Self::VertexCounts {
                loop_index,
                counts,
                wraps,
            } => {
                let [(a, of_a), (b, of_b)] = counts;
                let at = |section| MatchSite::Loop {
                    section,
                    loop_index,
                };
                out.write_str(
                    "the match `in_order` joins the vertices of a loft's sections one to one, \
                     but ",
                )?;
                name(out, at(a))?;
                write!(out, " has {} and ", counted(of_a, "vertex", "vertices"))?;
                name(out, at(b))?;
                write!(out, " has {of_b}. Recourse: match them with ")?;
                if wraps {
                    out.write_str("`wrap`, where they face the same way, or with ")?;
                }
                out.write_str(
                    "`struts`, one through every vertex of each, ending part way along a side \
                     where the other has no vertex to join",
                )
            }
            Self::VertexWithoutStrut {
                section,
                loop_index,
                vertex,
            } => {
                out.write_str("a loft's walls run from strut to strut and turn no corner, but ")?;
                name(
                    out,
                    MatchSite::Vertex {
                        section,
                        loop_index,
                        vertex,
                    },
                )?;
                out.write_str(
                    " has no strut. Recourse: add a strut that ends there, and part way along a \
                     side of each section that has no vertex to join it to",
                )
            }
            Self::EndCount {
                strut: s,
                ends,
                sections,
            } => write!(
                out,
                "strut {} has {} for {sections} sections. Recourse: give it one end on each \
                 section",
                strut(s),
                counted(ends, "end", "ends")
            ),
            Self::NoSuchLoop {
                strut: s,
                loop_index,
                loops,
            } => write!(
                out,
                "strut {} is of loop {}, and the sections have {}. Recourse: give it a \
                 `loop_index` below {loops}, 0 being the outer loop",
                strut(s),
                strut(loop_index),
                counted(loops, "loop", "loops")
            ),
            Self::NoSuchEnd {
                strut: s,
                section,
                loop_index,
                named,
                sides,
            } => {
                write!(
                    out,
                    "strut {} ends at vertex or side {} of ",
                    strut(s),
                    strut(named)
                )?;
                name(
                    out,
                    MatchSite::Loop {
                        section,
                        loop_index,
                    },
                )?;
                write!(
                    out,
                    ", which has {sides} of each. Recourse: give an index below {sides}, 0 being \
                     where the loop starts"
                )
            }
            Self::EndNotWithin {
                strut: s,
                section,
                loop_index,
                side,
            } => {
                write!(out, "strut {} ends at a vertex of ", strut(s))?;
                name(
                    out,
                    MatchSite::Side {
                        section,
                        loop_index,
                        side,
                    },
                )?;
                out.write_str(
                    ", or past it, and not part way along. Recourse: give a fraction between 0 \
                     and 1, or end the strut at the vertex if no other strut ends there",
                )
            }
            Self::EndUndecided {
                strut: s,
                section,
                loop_index,
                side,
                source,
            } => {
                write!(
                    out,
                    "whether strut {} ends apart from the vertices of ",
                    strut(s)
                )?;
                name(
                    out,
                    MatchSite::Side {
                        section,
                        loop_index,
                        side,
                    },
                )?;
                undecided(out, &source)
            }
            Self::StrutTwice { struts: [a, b] } => write!(
                out,
                "struts {} and {} end at one point of every section, so they are one strut. \
                 Recourse: remove one",
                strut(a),
                strut(b)
            ),
            Self::WallsUndecided {
                loop_index,
                one_point,
            } => {
                out.write_str("the struts of ")?;
                name(
                    out,
                    MatchSite::Loop {
                        section: one_point.unwrap_or(0),
                        loop_index,
                    },
                )?;
                out.write_str(match one_point {
                    None => {
                        " share so many points that they can be taken round the sections in more \
                         than one order, and the walls would differ. Recourse: on one section, end \
                         each strut at a point of its own, part way along a side where another \
                         strut has the vertex"
                    }
                    Some(_) => {
                        " all end at its one vertex, so any one wall could go the whole way round \
                         it. Recourse: on each section with one vertex, end one strut part way \
                         along its side, and on another section end each strut at a point of its \
                         own"
                    }
                })
            }
            Self::EndsUndecided {
                struts: [a, b],
                section,
                loop_index,
                source,
            } => {
                write!(
                    out,
                    "whether struts {} and {} end apart on ",
                    strut(a),
                    strut(b)
                )?;
                name(
                    out,
                    MatchSite::Loop {
                        section,
                        loop_index,
                    },
                )?;
                undecided(out, &source)
            }
            Self::StrutsCross {
                struts: [a, b],
                section,
                loop_index,
            } => {
                write!(out, "strut {} follows strut {} round ", strut(b), strut(a))?;
                name(
                    out,
                    MatchSite::Loop {
                        section: 0,
                        loop_index,
                    },
                )?;
                out.write_str(" and not round ")?;
                name(
                    out,
                    MatchSite::Loop {
                        section,
                        loop_index,
                    },
                )?;
                out.write_str(
                    ", so walls between struts would cross. Recourse: end the struts in one \
                     order round every section",
                )
            }
            Self::WallsFold {
                slab,
                loop_index,
                at,
                pinched,
                opposed,
                join,
            } => {
                let [lower, upper] = slab.between();
                let (LoftSlab::Sections(near) | LoftSlab::Point { section: near, .. }) = slab;
                let far = near + 1;
                out.write_str("between ")?;
                name(out, lower)?;
                out.write_str(" and ")?;
                name(out, upper)?;
                match at {
                    _ if pinched => out.write_str(" a wall of the loft pinches to nothing")?,
                    WallsMeet::Cap { section, .. } => {
                        out.write_str(" a wall of the loft folds through the cap on ")?;
                        name(out, MatchSite::Section { section })?;
                    }
                    WallsMeet::Strut { .. }
                    | WallsMeet::Joint { .. }
                    | WallsMeet::Section { .. } => {
                        out.write_str(" two walls of the loft fold through each other")?;
                    }
                }
                let side = |section, side| MatchSite::Side {
                    section,
                    loop_index,
                    side,
                };
                if let Some([a, b]) = opposed {
                    out.write_str(": ")?;
                    name(out, side(near, a))?;
                    out.write_str(" runs opposite to ")?;
                    name(out, side(far, b))?;
                    out.write_str(", which it is joined to")?;
                }
                let vertex = |section, vertex| MatchSite::Vertex {
                    section,
                    loop_index,
                    vertex,
                };
                match (join, opposed) {
                    _ if matches!(at, WallsMeet::Cap { .. }) => out.write_str(
                        ". Recourse: tilt the two sections less against each other, or move them \
                         further apart",
                    ),
                    (Some(to), _) => {
                        out.write_str(". Recourse: match them with `struts`, one from ")?;
                        name(out, vertex(near, 0))?;
                        out.write_str(" to ")?;
                        name(out, vertex(far, to))?;
                        out.write_str(", and the others from there on, going round both outlines the same way")
                    }
                    (None, Some(_)) => out.write_str(
                        ". Recourse: match them with `struts` that join each side to one that \
                         runs the same way",
                    ),
                    (None, None) => out.write_str(
                        ". Recourse: turn the two sections less against each other, or move them \
                         further apart",
                    ),
                }
            }
            Self::NotParallel { section, in_order } => {
                out.write_str(WRAP_PLANES)?;
                name(out, MatchSite::Section { section })?;
                out.write_str(" does not lie parallel to ")?;
                name(out, MatchSite::Section { section: 0 })?;
                out.write_str(" and face as it does. ")?;
                instead_of_wrap(out, in_order)
            }
            Self::ParallelUndecided { section, source } => {
                out.write_str(WRAP_PLANES)?;
                out.write_str("whether ")?;
                name(out, MatchSite::Section { section })?;
                out.write_str(" lies parallel to ")?;
                name(out, MatchSite::Section { section: 0 })?;
                undecided(out, &source)
            }
            Self::NotConvex { at, in_order } => {
                out.write_str(WRAP_CONVEX)?;
                name(out, at)?;
                out.write_str(" bends the other way. ")?;
                instead_of_wrap(out, in_order)
            }
            Self::ConvexUndecided { at, source } => {
                out.write_str(WRAP_CONVEX)?;
                out.write_str("whether the outline bends the other way at ")?;
                name(out, at)?;
                undecided(out, &source)
            }
            Self::StationUndecided { at, source } => {
                out.write_str("the match `wrap` carries ")?;
                name(out, at)?;
                out.write_str(" across to a parallel side, but whether it meets a vertex there")?;
                match source {
                    Some(source) => undecided(out, &source),
                    None => out.write_str(
                        " is undecided: it meets one that another section's vertex meets, and \
                         not that vertex. Recourse: move the vertices together, or further \
                         apart",
                    ),
                }
            }
            Self::HolesCross {
                holes: [a, b],
                slab,
            } => {
                between_holes(out, &name, [a, b], slab)?;
                out.write_str(
                    " meet or cross. Recourse: keep the two holes on the same sides of each \
                     other on both sections, or cut one of them as a loft of its own",
                )
            }
            Self::HolesUndecided {
                holes,
                slab,
                source,
            } => {
                out.write_str("whether ")?;
                between_holes(out, &name, holes, slab)?;
                out.write_str(" keep clear of each other")?;
                undecided(out, &source)
            }
            Self::FacingUndecided {
                sides: [a, b],
                source,
            } => {
                out.write_str(
                    "the match `wrap` joins the points where a loft's sections face the same \
                     way, but whether ",
                )?;
                name(out, a)?;
                out.write_str(" faces as ")?;
                name(out, b)?;
                match source {
                    Some(source) => undecided(out, &source),
                    None => write!(
                        out,
                        " does is undecided: the band takes each to face as a third side does, \
                         or both alike, and the other sections tell them apart. Recourse: turn \
                         the sides parallel, or further apart"
                    ),
                }
            }
        }
    }
}

/// Two holes' walls, on their way from one section to the next.
fn between_holes<W: fmt::Write>(
    out: &mut W,
    name: &impl Fn(&mut W, MatchSite) -> fmt::Result,
    [a, b]: [usize; 2],
    slab: usize,
) -> fmt::Result {
    let hole = |loop_index| MatchSite::Loop {
        section: slab,
        loop_index,
    };
    out.write_str("the walls that `wrap` runs from ")?;
    name(out, hole(a))?;
    out.write_str(" and from ")?;
    name(out, hole(b))?;
    out.write_str(" to ")?;
    name(out, MatchSite::Section { section: slab + 1 })
}

/// What `wrap` asks of the sections' planes.
const WRAP_PLANES: &str = "the match `wrap` needs a loft's sections in parallel planes, but ";
/// What it asks of their outlines.
const WRAP_CONVEX: &str = "the match `wrap` needs outlines with no inward bend, but ";
/// The matches that take what `wrap` does not.
fn instead_of_wrap(out: &mut impl fmt::Write, in_order: bool) -> fmt::Result {
    out.write_str("Recourse: match them with ")?;
    if in_order {
        out.write_str("`in_order`, vertex to vertex, or with ")?;
    }
    out.write_str("`struts`, your own list")
}

/// What follows an undecided question's subject, which holds a name and so
/// is already written.
fn undecided(out: &mut impl fmt::Write, source: &Indeterminate) -> fmt::Result {
    let ending = source.ending(geom_core::COINCIDENCE_RECOURSE);
    write!(out, "{}", source.undecided("", ending))
}

impl fmt::Display for MatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_naming(f, |f, site| write!(f, "{site}"))
    }
}

impl core::error::Error for MatchError {}

/// **The struts `matching` gives over `sections`.**
///
/// A loop's struts are numbered from the first section's vertex `0` on,
/// whatever the order of the author's list, so the order moves nothing
/// that is built.
///
/// # Errors
///
/// [`SkinError::Section`] for a section with no loops,
/// [`SkinError::HoleBesidePoint`] for an outline with a hole in a loft that
/// ends at a point, [`SkinError::Match`] where the match does not decide the walls, and
/// what no skin of `v_degree` is built with: [`SkinError::StrutsShareASlab`]
/// for two listed struts that are one across a slab and end part way along
/// a side of it, a slab beside a point of `ends` among them, and
/// [`SkinError::CornerRimDegree`] for a corner at v-degree 2 or more.
pub(crate) fn resolve<T: Decide>(
    sections: &[Sides<T>],
    places: &[SketchPlane<T>],
    ends: &LoftEnds<T>,
    matching: &LoftMatch<T>,
    v_degree: usize,
    tol: Tol,
) -> Result<Struts<T>, SkinError> {
    if let Some(section) = sections.iter().position(|s| s.is_empty()) {
        return Err(SkinError::Section {
            section,
            source: ProfileRefusal::Empty,
        });
    }
    let band = Band::linear(tol).map_err(SkinError::Band)?;
    let struts = decided(sections, places, matching, v_degree, band).map_err(SkinError::Match)?;
    if let Some((end, _)) = ends.points().next()
        && struts.loops() > 1
    {
        return Err(SkinError::HoleBesidePoint { end });
    }
    let stops = ends.stops(sections.len());
    for loop_index in 0..struts.loops() {
        for wall in 0..struts.walls(loop_index) {
            let corner = |i: usize| struts.round(loop_index, i).is_corner(wall);
            let within = |i: usize| {
                matches!(
                    struts.round(loop_index, i).end(wall),
                    StrutEnd::Within { .. }
                )
            };
            // Every strut that reaches a point ends there, so two that share
            // a point of the section beside it are one on the way.
            let at = |stop: usize| stops.section(stop);
            let shared = |stop: usize| at(stop).is_none_or(corner);
            let named = |stop: usize| at(stop).is_some_and(within);
            if struts.listed(loop_index, wall).is_some()
                && let Some(s) = (0..stops.len() - 1).find(|&s| {
                    (at(s).is_some() || at(s + 1).is_some())
                        && shared(s)
                        && shared(s + 1)
                        && (named(s) || named(s + 1))
                })
            {
                return Err(SkinError::StrutsShareASlab {
                    loop_index,
                    wall,
                    slab: stops.slab(s),
                });
            }
            if v_degree >= 2
                && let Some(section) = (0..sections.len()).find(|&i| corner(i))
            {
                return Err(SkinError::CornerRimDegree {
                    loop_index,
                    wall,
                    section,
                });
            }
        }
    }
    Ok(struts)
}

/// [`resolve`] over sections that each have a loop.
fn decided<T: Decide>(
    sections: &[Sides<T>],
    places: &[SketchPlane<T>],
    matching: &LoftMatch<T>,
    v_degree: usize,
    band: Band,
) -> Result<Struts<T>, MatchError> {
    let loops = sections.first().map_or(0, |s| s.len());
    if let Some((section, s)) = sections.iter().enumerate().find(|(_, s)| s.len() != loops) {
        return Err(MatchError::LoopCounts {
            section,
            first: loops,
            this: s.len(),
        });
    }
    let of_loop = |l: usize| sections.iter().map(move |s| &s[l]);
    match matching {
        // One outline has no pair to match, so its struts are its vertices'.
        LoftMatch::Wrap if sections.len() > 1 => {
            crate::wrap::struts(sections, places, v_degree, band)
        }
        LoftMatch::InOrder | LoftMatch::Wrap => (0..loops)
            .map(|l| {
                let counts: Vec<usize> = of_loop(l).map(|lp| lp.len()).collect();
                if let Some(section) = counts.iter().position(|&n| n != counts[0]) {
                    return Err(MatchError::VertexCounts {
                        loop_index: l,
                        counts: [(0, counts[0]), (section, counts[section])],
                        wraps: geom_core::k_stats::step(
                            "the match refuses either way: this picks what it offers instead",
                            || crate::wrap::struts(sections, places, v_degree, band),
                            |_| true,
                        )
                        .is_ok(),
                    });
                }
                Ok(counts
                    .into_iter()
                    .map(|n| Round::new((0..n).map(StrutEnd::Vertex).collect(), (0..n).collect()))
                    .collect())
            })
            .collect::<Result<_, _>>()
            .map(Struts::new),
        LoftMatch::Struts(struts) => {
            for (strut, s) in struts.iter().enumerate() {
                if s.loop_index >= loops {
                    return Err(MatchError::NoSuchLoop {
                        strut,
                        loop_index: s.loop_index,
                        loops,
                    });
                }
                if s.ends.len() != sections.len() {
                    return Err(MatchError::EndCount {
                        strut,
                        ends: s.ends.len(),
                        sections: sections.len(),
                    });
                }
            }
            let (rounds, listed) = (0..loops)
                .map(|l| {
                    let walks = of_loop(l)
                        .enumerate()
                        .map(|(section, lp)| {
                            let ends = struts
                                .iter()
                                .enumerate()
                                .filter(|(_, s)| s.loop_index == l)
                                .map(|(i, s)| (i, s.ends[section]));
                            walk(lp, ends, (section, l), band)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    rounds(&walks, l)
                })
                .collect::<Result<(Vec<_>, Vec<_>), _>>()?;
            Ok(Struts::new(rounds).listed_at(listed))
        }
    }
}

/// One section's loop as [`walk`] meets its struts: each point with the
/// struts that end there.
type Walk<T> = Vec<(Vec<usize>, StrutEnd<T>)>;

/// The length of a side.
pub(crate) fn side_length<T: Decide>(lp: &[SweptSeg<T>], side: usize) -> T {
    match lp[side].kind.get() {
        SweptKind::Line { stride } => stride.length(),
        SweptKind::Arc { arc, turn, .. } => arc.radius * arc.angle_swept(turn),
    }
}

/// **The struts of one section's loop in the order the loop is walked**,
/// from its vertex `0`, by the points they end at: each point with the
/// struts that share it, by their places in the author's list, the
/// earliest of which says where it is. Every vertex is one.
fn walk<T: Decide>(
    lp: &[SweptSeg<T>],
    ends: impl Iterator<Item = (usize, StrutEnd<T>)>,
    (section, loop_index): (usize, usize),
    band: Band,
) -> Result<Walk<T>, MatchError> {
    let sides = lp.len();
    let mut order: Walk<T> = Vec::new();
    'ends: for (strut, end) in ends {
        let named = end.leaves();
        if named >= sides {
            return Err(MatchError::NoSuchEnd {
                strut,
                section,
                loop_index,
                named,
                sides,
            });
        }
        if let StrutEnd::Within { side, fraction } = end {
            let length = side_length(lp, side);
            for along in [length * fraction, length * (T::one() - fraction)] {
                match decide(StrutRead::EndWithin, Margin::of(along), band)
                    .map_err(Escalation::erased)
                {
                    Ok(Sign::Positive) => {}
                    Ok(Sign::Zero | Sign::Negative) => {
                        return Err(MatchError::EndNotWithin {
                            strut,
                            section,
                            loop_index,
                            side,
                        });
                    }
                    Err(source) => {
                        return Err(MatchError::EndUndecided {
                            strut,
                            section,
                            loop_index,
                            side,
                            source,
                        });
                    }
                }
            }
        }
        let mut at = order.len();
        while at > 0 {
            let (sharing, before) = &mut order[at - 1];
            let other = sharing[0];
            let struts = [other.min(strut), other.max(strut)];
            match place(lp, *before, end, band).map_err(|source| MatchError::EndsUndecided {
                struts,
                section,
                loop_index,
                source,
            })? {
                Ordering::Less => break,
                Ordering::Equal => {
                    sharing.push(strut);
                    continue 'ends;
                }
                Ordering::Greater => at -= 1,
            }
        }
        order.insert(at, (vec![strut], end));
    }
    let on = |v: usize| {
        order
            .iter()
            .any(|(_, end)| matches!(end, StrutEnd::Vertex(w) if *w == v))
    };
    match (0..sides).find(|&v| !on(v)) {
        Some(vertex) => Err(MatchError::VertexWithoutStrut {
            section,
            loop_index,
            vertex,
        }),
        None => Ok(order),
    }
}

/// Which of two ends the walk from vertex `0` meets first, `Equal` where
/// they are one point.
fn place<T: Decide>(
    lp: &[SweptSeg<T>],
    a: StrutEnd<T>,
    b: StrutEnd<T>,
    band: Band,
) -> Result<Ordering, Indeterminate> {
    let by_side = a.leaves().cmp(&b.leaves());
    Ok(match (by_side, a, b) {
        (Ordering::Less | Ordering::Greater, ..) => by_side,
        (_, StrutEnd::Vertex(_), StrutEnd::Vertex(_)) => Ordering::Equal,
        (_, StrutEnd::Vertex(_), StrutEnd::Within { .. }) => Ordering::Less,
        (_, StrutEnd::Within { .. }, StrutEnd::Vertex(_)) => Ordering::Greater,
        (_, StrutEnd::Within { side, fraction: fa }, StrutEnd::Within { fraction: fb, .. }) => {
            let apart = Margin::of(side_length(lp, side) * (fb - fa));
            match decide(StrutRead::EndsApart, apart, band).map_err(Escalation::erased)? {
                Sign::Positive => Ordering::Less,
                Sign::Zero => Ordering::Equal,
                Sign::Negative => Ordering::Greater,
            }
        }
    })
}

/// **One loop's rounds, from its struts as each section walks them.**
///
/// Where no two struts share a point, each section's walk is an order of
/// the struts, and all have to be one cyclic order. Where some do, a
/// section says nothing of the order of the struts that share a point,
/// and the others say it: this is the one cyclic order that takes every
/// section round its points once, never back ([`Orders`]).
///
/// The struts are numbered in it from the first at the first section's
/// vertex `0`, and come back beside the rounds by their places in the
/// author's list.
fn rounds<T: Real>(
    walks: &[Walk<T>],
    loop_index: usize,
) -> Result<(Vec<Round<T>>, Vec<usize>), MatchError> {
    let orders = Orders::of(walks);
    if let Some(struts) = orders.alike() {
        return Err(MatchError::StrutTwice { struts });
    }
    let at = match orders.search() {
        Found::One(at) => at,
        Found::Several => {
            return Err(MatchError::WallsUndecided {
                loop_index,
                one_point: walks.iter().position(|walk| walk.len() == 1),
            });
        }
        Found::None { struts, section } => {
            return Err(MatchError::StrutsCross {
                struts,
                section,
                loop_index,
            });
        }
    };
    // The search starts at a strut on the first section's vertex 0, and
    // the last of the order may share it.
    let n = at[0].len();
    let first = (0..n).find(|&k| at[0][k] == walks[0].len()).unwrap_or(0);
    let listed = (0..n)
        .map(|k| orders.listed_at(&at, (first + k) % n))
        .collect();
    let rounds = walks
        .iter()
        .zip(&at)
        .map(|(walk, at)| {
            let points = walk.len();
            let past = at[first] - at[first] % points;
            let turned = (0..n).map(|k| match first + k {
                k if k < n => at[k] - past,
                k => at[k - n] + points - past,
            });
            Round::new(walk.iter().map(|&(_, end)| end).collect(), turned.collect())
        })
        .collect();
    Ok((rounds, listed))
}

/// **A loop's struts by the point each ends at in every section**, for
/// the search of the cyclic orders they can follow each other in.
///
/// From one strut to the next a section's walk stays at its point or
/// steps to the next one, since every point has a strut; it leaves a
/// point only once every strut there is taken, but for the point it
/// starts at, which it comes back to; and it goes round once.
struct Orders {
    /// Each strut's place in the author's list, in the order the first
    /// section meets them.
    listed: Vec<usize>,
    /// `[section][strut]`: the point the strut ends at.
    place: Vec<Vec<usize>>,
    /// `[section][point]`: the struts that end there.
    sharing: Vec<Vec<Vec<usize>>>,
}

/// What [`Orders::search`] found.
enum Found {
    /// One order: `[section][k]`, the point its `k`-th strut ends at,
    /// counted on past the walk's end.
    One(Vec<Vec<usize>>),
    /// More than one.
    Several,
    /// None: the second strut follows the first round the first section
    /// and not round `section`.
    None { struts: [usize; 2], section: usize },
}

impl Orders {
    fn of<T: Real>(walks: &[Walk<T>]) -> Self {
        let listed: Vec<usize> = walks[0].iter().flat_map(|(s, _)| s).copied().collect();
        let sharing: Vec<Vec<Vec<usize>>> = walks
            .iter()
            .map(|walk| {
                walk.iter()
                    .map(|(struts, _)| {
                        (0..listed.len())
                            .filter(|&k| struts.contains(&listed[k]))
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let place = sharing
            .iter()
            .map(|points: &Vec<Vec<usize>>| {
                let mut place = vec![0; listed.len()];
                for (p, struts) in points.iter().enumerate() {
                    for &k in struts {
                        place[k] = p;
                    }
                }
                place
            })
            .collect();
        Self {
            listed,
            place,
            sharing,
        }
    }

    /// Two struts that share a point of every section, by the author's
    /// list.
    fn alike(&self) -> Option<[usize; 2]> {
        self.sharing[0].iter().find_map(|struts| {
            struts.iter().enumerate().find_map(|(i, &a)| {
                let b = *struts[i + 1..]
                    .iter()
                    .find(|&&b| self.place.iter().all(|p| p[a] == p[b]))?;
                let (a, b) = (self.listed[a], self.listed[b]);
                Some([a.min(b), a.max(b)])
            })
        })
    }

    /// The place in the author's list of the `k`-th strut of the order
    /// `at` ([`Found::One`]): the one strut that ends at its point of
    /// every section, since no two are [`Self::alike`].
    fn listed_at(&self, at: &[Vec<usize>], k: usize) -> usize {
        (0..self.listed.len())
            .find(|&strut| {
                (at.iter().zip(&self.place).zip(&self.sharing))
                    .all(|((at, place), points)| at[k] % points.len() == place[strut])
            })
            .map_or_else(
                || unreachable!("the order takes every strut"),
                |strut| self.listed[strut],
            )
    }

    /// Whether `section` may go on from its place `now` to strut `next` in
    /// `step` points.
    fn may(&self, section: usize, now: usize, step: usize, next: usize, taken: &[bool]) -> bool {
        let sharing = &self.sharing[section];
        let points = sharing.len();
        let start = self.place[section][0];
        let to = now + step;
        to % points == self.place[section][next]
            && to <= start + points
            && (step == 0 || now == start || sharing[now % points].iter().all(|&k| taken[k]))
    }

    /// The sections' new places going on to strut `next` with every
    /// section at `at`, `None` where a section may not. A section of two
    /// points or more has one way to go on. A single point stays where it
    /// is, and goes round when the order closes.
    fn step_to(&self, at: &[usize], next: usize, taken: &[bool]) -> Option<Vec<usize>> {
        at.iter()
            .enumerate()
            .map(|(s, &now)| {
                let step = [0, 1]
                    .into_iter()
                    .find(|&step| self.may(s, now, step, next, taken))?;
                Some(now + step)
            })
            .collect()
    }

    /// Every order, up to two.
    ///
    /// A section of a single point orders nothing: its walk goes round
    /// between any two consecutive struts, whichever they are. So beside
    /// two struts or more, one order of the other sections is already
    /// several.
    fn search(&self) -> Found {
        let n = self.listed.len();
        let goes_round_anywhere = n > 1 && self.sharing.iter().any(|points| points.len() == 1);
        let start: Vec<usize> = self.place.iter().map(|p| p[0]).collect();
        let end: Vec<usize> = start
            .iter()
            .zip(&self.sharing)
            .map(|(&s, points)| s + points.len())
            .collect();
        // The path, strut by strut with the sections' places, and what is
        // left to try at each depth.
        let mut path: Vec<(usize, Vec<usize>)> = vec![(0, start)];
        let mut taken = vec![false; n];
        taken[0] = true;
        let mut found: Option<Vec<Vec<usize>>> = None;
        let mut deepest = path.clone();
        let onward = |path: &[(usize, Vec<usize>)], taken: &[bool]| {
            let (_, at) = &path[path.len() - 1];
            let points = &self.sharing[0];
            let here = at[0] % points.len();
            let next = (here + 1) % points.len();
            points[here]
                .iter()
                .chain(points[next].iter().filter(|_| next != here))
                .filter(|&&k| !taken[k])
                .filter_map(|&k| Some((k, self.step_to(at, k, taken)?)))
                .collect::<Vec<_>>()
        };
        let mut left = vec![onward(&path, &taken)];
        loop {
            if path.len() > deepest.len() {
                deepest.clone_from(&path);
            }
            if path.len() == n {
                // Back at the first strut, every section once round.
                let closes =
                    path[n - 1]
                        .1
                        .iter()
                        .zip(&end)
                        .enumerate()
                        .all(|(s, (&now, &last))| {
                            let step = last - now;
                            step <= 1 && self.may(s, now, step, 0, &taken)
                        });
                if closes {
                    if goes_round_anywhere || found.is_some() {
                        return Found::Several;
                    }
                    found = Some(
                        (0..self.place.len())
                            .map(|s| path.iter().map(|(_, at)| at[s]).collect())
                            .collect(),
                    );
                }
            }
            while left.last().is_some_and(Vec::is_empty) {
                left.pop();
                if let Some((k, _)) = path.pop() {
                    taken[k] = false;
                }
            }
            let Some((k, to)) = left.last_mut().and_then(Vec::pop) else {
                break;
            };
            taken[k] = true;
            path.push((k, to));
            left.push(onward(&path, &taken));
        }
        found.map_or_else(|| self.crossing(&deepest), Found::One)
    }

    /// Where the longest path stops: its last strut, the first one not
    /// taken that the first section meets after it, and the section that
    /// does not let it follow.
    fn crossing(&self, deepest: &[(usize, Vec<usize>)]) -> Found {
        let (last, at) = &deepest[deepest.len() - 1];
        let mut taken = vec![false; self.listed.len()];
        for (k, _) in deepest {
            taken[*k] = true;
        }
        let points = self.sharing[0].len();
        let next = (0..points)
            .flat_map(|step| &self.sharing[0][(at[0] + step) % points])
            .copied()
            .find(|&k| !taken[k])
            .unwrap_or(0);
        let section = (1..self.place.len())
            .find(|&s| {
                let points = self.sharing[s].len();
                (self.place[s][next] + points - at[s] % points) % points > 1
            })
            .unwrap_or(1);
        Found::None {
            struts: [self.listed[*last], self.listed[next]],
            section,
        }
    }
}

/// **What a wall has on one section, as the sweep lays it** ([`Rim`]), or
/// one piece of it: a wall is cut at its sub-arc joints, and every piece
/// of a wall whose rim is a corner has that corner.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RimPiece<T: Real> {
    /// A stretch of a side, or a sub-arc of one.
    Side(SweptSeg<T>),
    /// A corner, in sketch coordinates.
    Corner(Point2<T>),
}

impl<T: Real> RimPiece<T> {
    /// Where the piece starts: the point of the strut it starts at.
    pub(crate) fn start(&self) -> Point2<T> {
        match self {
            Self::Side(seg) => seg.a,
            Self::Corner(at) => *at,
        }
    }

    /// The side, or `None` at a corner.
    pub(crate) fn side(&self) -> Option<&SweptSeg<T>> {
        match self {
            Self::Side(seg) => Some(seg),
            Self::Corner(_) => None,
        }
    }
}

/// **What each wall has on each section**, `[section][loop][wall]`: the
/// stretch of the section between the wall's two struts, a side kept as
/// it is where the struts are at its two vertices and cut at their
/// points otherwise ([`crate::swept::cut_at`]), or the one point both
/// pass through. Two stretches that meet hold one point there, and so
/// does a corner between them.
pub(crate) fn cut_sections<T: Real>(
    sections: &[Sides<T>],
    struts: &Struts<T>,
) -> Vec<Vec<Vec<RimPiece<T>>>> {
    sections
        .iter()
        .enumerate()
        .map(|(i, section)| {
            section
                .iter()
                .enumerate()
                .map(|(l, lp)| cut_loop(lp, struts.round(l, i)))
                .collect()
        })
        .collect()
}

/// One loop's stretches and corners, by wall ([`cut_sections`]).
fn cut_loop<T: Real>(lp: &[SweptSeg<T>], round: &Round<T>) -> Vec<RimPiece<T>> {
    // The points are met from vertex 0 on, so the sides' pieces in side
    // order are the stretches from each point to the next.
    let pieces: Vec<SweptSeg<T>> = (0..lp.len())
        .flat_map(|j| {
            let cuts: Vec<T> = round
                .points()
                .iter()
                .filter_map(|p| match *p {
                    StrutEnd::Within { side, fraction } if side == j => Some(fraction),
                    _ => None,
                })
                .collect();
            crate::swept::cut_at(lp[j], &cuts)
        })
        .collect();
    (0..round.struts())
        .map(|k| {
            let leaving = pieces[round.at[k] % pieces.len()];
            match round.rim(k) {
                Rim::Side { .. } => RimPiece::Side(leaving),
                Rim::Point(_) => RimPiece::Corner(leaving.a),
            }
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::{MatchError, Rim, Round, StrutEnd, Walk, rounds};

    /// Walks from the struts at each point of each section.
    fn walks(sections: &[&[&[usize]]]) -> Vec<Walk<f64>> {
        sections
            .iter()
            .map(|points| {
                points
                    .iter()
                    .enumerate()
                    .map(|(v, struts)| (struts.to_vec(), StrutEnd::Vertex(v)))
                    .collect()
            })
            .collect()
    }

    /// **Struts that share a point are ordered by the sections where they
    /// are apart**, whatever order they are listed in, and numbered from
    /// the first on the first section's vertex 0.
    #[test]
    fn sections_order_the_struts_that_others_hold_at_one_point() {
        let at = |sections: &[&[&[usize]]]| {
            rounds(&walks(sections), 0)
                .map(|(r, listed)| (r.into_iter().map(|r| r.at).collect::<Vec<_>>(), listed))
        };
        // A rectangle's corners against a circle's quarters: strut 7 and
        // strut 0 share the rectangle's vertex 0, 7 before 0.
        let corners: &[&[usize]] = &[&[0, 7], &[2, 1], &[3, 4], &[6, 5]];
        let quarters: &[&[usize]] = &[&[0, 1], &[2, 3], &[5, 4], &[6, 7]];
        assert_eq!(
            at(&[corners, quarters]),
            Ok((
                vec![vec![0, 0, 1, 1, 2, 2, 3, 3], vec![3, 4, 4, 5, 5, 6, 6, 7],],
                vec![7, 0, 1, 2, 3, 4, 5, 6],
            ))
        );
        // Three struts at one point, told apart by two sections.
        assert_eq!(
            at(&[
                &[&[0, 1, 2], &[3], &[4]],
                &[&[0, 1], &[2], &[3], &[4]],
                &[&[0], &[1, 2], &[3], &[4]],
            ]),
            Ok((
                vec![
                    vec![0, 0, 0, 1, 2],
                    vec![0, 0, 1, 2, 3],
                    vec![0, 1, 1, 2, 3],
                ],
                vec![0, 1, 2, 3, 4],
            ))
        );
        // A section of one point beside a single strut.
        assert_eq!(
            at(&[&[&[0]], &[&[0]]]),
            Ok((vec![vec![0], vec![0]], vec![0]))
        );
        // Closing reads each section by itself, so a long stack of circles
        // costs one reading a section.
        let circle: &[&[usize]] = &[&[0]];
        assert_eq!(at(&[circle; 64]), Ok((vec![vec![0]; 64], vec![0])));
    }

    /// **What the sections do not order refuses**: one strut listed twice;
    /// struts that would go back; and struts that share so much that two
    /// orders fit, where a loop is one point of the sections, or two on
    /// each.
    #[test]
    fn struts_the_sections_do_not_order_refuse() {
        let refused = |sections: &[&[&[usize]]]| rounds(&walks(sections), 3).unwrap_err();
        assert_eq!(
            refused(&[&[&[0, 1], &[2], &[3]], &[&[1, 0], &[2], &[3]]]),
            MatchError::StrutTwice { struts: [0, 1] }
        );
        assert_eq!(
            refused(&[&[&[0], &[1], &[2], &[3]], &[&[0], &[2], &[1], &[3]],]),
            MatchError::StrutsCross {
                struts: [0, 1],
                section: 1,
                loop_index: 3
            }
        );
        // Struts 0 and 1 share a point, and 2 and 3 stand between them on
        // both sides.
        assert!(matches!(
            refused(&[
                &[&[0, 1], &[2], &[3], &[4]],
                &[&[0], &[2], &[1], &[3], &[4]],
            ]),
            MatchError::StrutsCross { section: 1, .. }
        ));
        for sections in [
            &[&[&[0, 1, 2][..]][..], &[&[0], &[1], &[2]]][..],
            &[&[&[0, 1], &[2, 3]], &[&[1, 2], &[3, 0]]],
        ] {
            assert_eq!(
                refused(sections),
                MatchError::WallsUndecided {
                    loop_index: 3,
                    one_point: sections.iter().position(|s| s.len() == 1),
                },
                "{sections:?}"
            );
        }
        // A one-point section orders nothing, so a stack of them costs one
        // reading a section, whether the other sections' order fits or not.
        let stacked = |others: &[&[&[usize]]], struts: &[usize]| {
            let one_point: &[&[usize]] = &[struts];
            refused(&[others, &[one_point; 64]].concat())
        };
        assert_eq!(
            stacked(&[&[&[0], &[1]]], &[0, 1]),
            MatchError::WallsUndecided {
                loop_index: 3,
                one_point: Some(1),
            }
        );
        assert_eq!(
            stacked(
                &[&[&[0], &[1], &[2], &[3]], &[&[0], &[2], &[1], &[3]]],
                &[0, 1, 2, 3]
            ),
            MatchError::StrutsCross {
                struts: [0, 1],
                section: 1,
                loop_index: 3
            }
        );
    }

    /// **A section's walk says which walls have a point for a rim there**,
    /// a loop of one point included, where one of its struts' walls has
    /// the whole loop and the others none of it.
    #[test]
    fn a_walk_tells_a_shared_point_from_a_whole_loop() {
        let v = StrutEnd::<f64>::Vertex;
        let mid = StrutEnd::Within {
            side: 1,
            fraction: 0.25,
        };
        let round = Round::new(vec![v(0), v(1), mid, v(2)], vec![0, 1, 1, 2, 3]);
        let side = |side, from, to| Rim::Side { side, from, to };
        assert_eq!(
            (0..5).map(|k| round.rim(k)).collect::<Vec<_>>(),
            [
                side(0, v(0), v(1)),
                Rim::Point(v(1)),
                side(1, v(1), mid),
                side(1, mid, v(2)),
                side(2, v(2), v(0)),
            ]
        );
        let whole = Round::new(vec![v(0)], vec![0, 0, 1]);
        assert_eq!(
            (0..3).map(|k| whole.rim(k)).collect::<Vec<_>>(),
            [Rim::Point(v(0)), side(0, v(0), v(0)), Rim::Point(v(0))]
        );
    }

    /// **The order found is the one that fits, against every order tried.**
    /// Random struts over two to four sections of one to four points, the
    /// answer compared with a count of every order of the struts under every
    /// way round the sections: a section's places start in its first round,
    /// never fall, step by one at most, and close one whole round on.
    #[test]
    fn the_order_found_is_the_one_that_fits_of_all_of_them() {
        fn permutations(n: usize) -> Vec<Vec<usize>> {
            if n == 0 {
                return vec![Vec::new()];
            }
            permutations(n - 1)
                .into_iter()
                .flat_map(|p| {
                    (0..n).map(move |at| {
                        let mut p = p.clone();
                        p.insert(at, n - 1);
                        p
                    })
                })
                .collect()
        }
        // The ways section `at` (strut to point, of `points`) is walked in
        // `order`: one, or as many as struts where it is one point.
        let ways = |order: &[usize], at: &[usize], points: usize| -> usize {
            let n = order.len();
            if points == 1 {
                return n;
            }
            let steps: Vec<usize> = (0..n)
                .map(|k| (at[order[(k + 1) % n]] + points - at[order[k]]) % points)
                .collect();
            usize::from(steps.iter().all(|&s| s <= 1) && steps.iter().sum::<usize>() == points)
        };
        let mut rng = test_utils::fuzz::start("strut::orders");
        let mut seen = [0usize; 3];
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let struts = 1 + rng.below(6);
            let sections: Vec<(usize, Vec<usize>)> = (0..2 + rng.below(3))
                .map(|_| {
                    let points = 1 + rng.below(struts.min(4));
                    // A walk of the struts, shuffled a little.
                    let mut at: Vec<usize> = (0..struts).map(|k| k * points / struts).collect();
                    at.rotate_left(rng.below(struts));
                    if rng.below(4) == 0 {
                        at.swap(rng.below(struts), rng.below(struts));
                    }
                    (points, at)
                })
                .collect();
            let alike =
                (0..struts).any(|a| (0..a).any(|b| sections.iter().all(|(_, at)| at[a] == at[b])));
            // Cyclic orders: strut 0 first.
            let fits: Vec<(Vec<usize>, usize)> = permutations(struts - 1)
                .into_iter()
                .map(|p| {
                    core::iter::once(0)
                        .chain(p.into_iter().map(|k| k + 1))
                        .collect()
                })
                .map(|order: Vec<usize>| {
                    let ways = sections
                        .iter()
                        .map(|(n, at)| ways(&order, at, *n))
                        .product();
                    (order, ways)
                })
                .filter(|&(_, ways)| ways > 0)
                .collect();
            let count: usize = fits.iter().map(|(_, ways)| ways).sum();
            let walks: Vec<Walk<f64>> = sections
                .iter()
                .map(|(points, at)| {
                    (0..*points)
                        .map(|p| {
                            let here = (0..struts).filter(|&k| at[k] == p).collect();
                            (here, StrutEnd::Vertex(p))
                        })
                        .collect()
                })
                .collect();
            let got = rounds(&walks, 0);
            let what = format!("{sections:?}, {count} fit — {}", test_utils::fuzz::replay());
            match got {
                Err(MatchError::StrutTwice { .. }) => assert!(alike, "{what}"),
                _ if alike => panic!("two struts alike: {what}, got {got:?}"),
                Ok((_, listed)) => {
                    assert_eq!(count, 1, "{what}, got {listed:?}");
                    let first = listed.iter().position(|&k| k == 0).unwrap();
                    let mut turned = listed.clone();
                    turned.rotate_left(first);
                    assert_eq!(turned, fits[0].0, "{what}");
                    seen[0] += 1;
                }
                Err(MatchError::WallsUndecided { .. }) => {
                    assert!(count > 1, "{what}");
                    seen[1] += 1;
                }
                Err(MatchError::StrutsCross { .. }) => {
                    assert_eq!(count, 0, "{what}");
                    seen[2] += 1;
                }
                Err(e) => panic!("{what}: {e:?}"),
            }
        }
        assert!(
            seen.iter().all(|&s| s > 50),
            "every answer is met: {seen:?}"
        );
    }
}
