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
use geom_core::{Band, Decide, Indeterminate, Margin, Real, Sign, Tol};

use crate::skin::{ProfileRefusal, Sides, SkinError, counted};
use crate::swept::{SweptKind, SweptSeg, decide};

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
        }
    }

    /// These struts, each by its place in the author's list, `[loop][strut]`.
    fn listed_at(self, listed: Vec<Vec<usize>>) -> Self {
        Self { listed, ..self }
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
    /// Two struts end at one point of a section, so the wall between them
    /// has a point there, which the loft does not build.
    EndsShared {
        /// The struts.
        struts: [usize; 2],
        /// The section.
        section: usize,
        /// The loop, in canonical order.
        loop_index: usize,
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
}

/// **A part of a section that a [`MatchError`] names**, for a caller that
/// knows it by another name than its number. Its own text counts from
/// one, as every number in the refusal does ([`geom_core::ordinal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchSite {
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
            Self::VertexCounts { loop_index, counts } => {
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
                write!(
                    out,
                    " has {of_b}. Recourse: match them with `struts`, one through every vertex \
                     of each, ending part way along a side where the other has no vertex to join"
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
            Self::EndsShared {
                struts: [a, b],
                section,
                loop_index,
            } => {
                write!(
                    out,
                    "struts {} and {} end at one point of ",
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
                out.write_str(
                    ", so the wall between them would come to a point there, which a loft does \
                     not build. Recourse: end them apart",
                )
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
        }
    }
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
/// [`SkinError::Section`] for a section with no loops, and
/// [`SkinError::Match`] where the match does not decide the walls.
pub(crate) fn resolve<T: Decide>(
    sections: &[Sides<T>],
    matching: &LoftMatch<T>,
    tol: Tol,
) -> Result<Struts<T>, SkinError> {
    if let Some(section) = sections.iter().position(|s| s.is_empty()) {
        return Err(SkinError::Section {
            section,
            source: ProfileRefusal::Empty,
        });
    }
    let band = Band::linear(tol).map_err(SkinError::Band)?;
    decided(sections, matching, band).map_err(SkinError::Match)
}

/// [`resolve`] over sections that each have a loop.
fn decided<T: Decide>(
    sections: &[Sides<T>],
    matching: &LoftMatch<T>,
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
        LoftMatch::InOrder => (0..loops)
            .map(|l| {
                let counts: Vec<usize> = of_loop(l).map(|lp| lp.len()).collect();
                if let Some(section) = counts.iter().position(|&n| n != counts[0]) {
                    return Err(MatchError::VertexCounts {
                        loop_index: l,
                        counts: [(0, counts[0]), (section, counts[section])],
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
                    let listed = walks[0].iter().map(|&(strut, _)| strut).collect();
                    Ok((rounds(&walks, l)?, listed))
                })
                .collect::<Result<(Vec<_>, Vec<_>), _>>()?;
            Ok(Struts::new(rounds).listed_at(listed))
        }
    }
}

/// The length of a side.
fn side_length<T: Decide>(lp: &[SweptSeg<T>], side: usize) -> T {
    match lp[side].kind.get() {
        SweptKind::Line { stride } => stride.length(),
        SweptKind::Arc { arc, turn, .. } => arc.radius * arc.angle_swept(turn),
    }
}

/// **The struts of one section's loop in the order the loop is walked**,
/// from its vertex `0`, each by its place in the author's list and with
/// its end: no two at one point, and one at every vertex.
fn walk<T: Decide>(
    lp: &[SweptSeg<T>],
    ends: impl Iterator<Item = (usize, StrutEnd<T>)>,
    (section, loop_index): (usize, usize),
    band: Band,
) -> Result<Vec<(usize, StrutEnd<T>)>, MatchError> {
    let sides = lp.len();
    let mut order: Vec<(usize, StrutEnd<T>)> = Vec::new();
    for (strut, end) in ends {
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
            let (other, before) = order[at - 1];
            let struts = [other.min(strut), other.max(strut)];
            match place(lp, before, end, band).map_err(|source| MatchError::EndsUndecided {
                struts,
                section,
                loop_index,
                source,
            })? {
                Ordering::Less => break,
                Ordering::Equal => {
                    return Err(MatchError::EndsShared {
                        struts,
                        section,
                        loop_index,
                    });
                }
                Ordering::Greater => at -= 1,
            }
        }
        order.insert(at, (strut, end));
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

/// One loop's rounds, from its struts as each section walks them: every
/// section meets them in one cyclic order.
fn rounds<T: Real>(
    walks: &[Vec<(usize, StrutEnd<T>)>],
    loop_index: usize,
) -> Result<Vec<Round<T>>, MatchError> {
    let first: Vec<usize> = walks[0].iter().map(|&(strut, _)| strut).collect();
    let n = first.len();
    walks
        .iter()
        .enumerate()
        .map(|(section, walk)| {
            let start = walk
                .iter()
                .position(|&(strut, _)| strut == first[0])
                .unwrap_or_else(|| unreachable!("a strut has an end on every section"));
            if let Some(k) = (1..n).find(|&k| walk[(start + k) % n].0 != first[k]) {
                return Err(MatchError::StrutsCross {
                    struts: [first[k - 1], first[k]],
                    section,
                    loop_index,
                });
            }
            Ok(Round::new(
                walk.iter().map(|&(_, end)| end).collect(),
                (start..start + n).collect(),
            ))
        })
        .collect()
}

/// **What each wall has on each section**, `[section][loop][wall]`: the
/// stretch of the section between the wall's two struts, a side kept as
/// it is where the struts are at its two vertices and cut at their
/// points otherwise ([`crate::swept::cut_at`]). Two stretches that meet
/// within a side hold one point there.
pub(crate) fn cut_sections<T: Real>(sections: &[Sides<T>], struts: &Struts<T>) -> Vec<Sides<T>> {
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

/// One loop's stretches, by wall ([`cut_sections`]).
fn cut_loop<T: Real>(lp: &[SweptSeg<T>], round: &Round<T>) -> Vec<SweptSeg<T>> {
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
        .map(|k| match round.rim(k) {
            Rim::Side { .. } => pieces[round.at[k] % pieces.len()],
            Rim::Point(_) => unreachable!("no match resolves two struts to one point"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Rim, Round, StrutEnd};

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
}
