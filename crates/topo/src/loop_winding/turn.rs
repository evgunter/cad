//! **Which way a planar loop turns** (`docs/DESIGN.md`
//! `[topology.operators]`): the one reader, behind
//! [`super`]'s doors. A loop on a cylinder's wall is one, once the wall is
//! unrolled ([`super::wall`]).
//!
//! # What is asked
//!
//! The turn is read wherever no movement of the loop's points by less
//! than ε could reverse it. Of a loop that does not cross itself, that is
//! wherever it winds round **a point `q` that stands ε or farther from
//! every edge**. With one, a movement by less than ε never carries the
//! loop over `q`, so the moved loop winds round `q` as this one does. That
//! holds of any closed curve, however it meets itself.
//!
//! With none, the turn can be lost. Send every point of the loop, edges
//! bending as they must, to the centre of the largest disc that touches it
//! there from the inner side: none goes as far as ε, and the region is
//! swept over once, so the loop is left winding round nothing. A hair
//! farther it turns the other way, or, where the centres' line branches,
//! crosses itself with no point left that it winds round the old way.
//!
//! # How it is read
//!
//! In two attempts ([`geom_core::k_stats::read_in_turn`]); the node's
//! record holds the turn once, under [`LoopTurnRead::Turn`].
//!
//! 1. **The area** ([`Region::turn_of_area`]). A loop with no such point
//!    lies, on its inner side, wholly within ε of itself. The pieces that
//!    it cuts the plane into are simply connected, since a loop is
//!    connected, and what lies within ε of the border of such a piece on
//!    its inner side has area at most `ε·P − π·ε²` (Sz.-Nagy). An edge
//!    inside the region has the region on both sides and is run twice, so
//!    it is charged twice in `P`. So an area past `ε·P` is proof that a
//!    point is there. Leaving out an edge that is run both ways may part
//!    the loop into several cycles, and each past the first adds up to
//!    `π·ε²`.
//! 2. **A point searched for** ([`Region::search`]). How it was found is no
//!    part of the proof, so finding it decides nothing.
//!
//! # What a loop is held to
//!
//! **It bounds a region**: it winds round no point more than once, and
//! round none the other way. The doors' callers say why theirs does
//! ([`super`]). The area rests on it, since a spiral of many turns has
//! more area than `ε·P` within ε of itself.
//!
//! In a figure of eight, points in the two lobes read opposite turns, and
//! the area is the lobes' difference. So the search looks for a point
//! wound round either way, every one found has to say the same, and the
//! area no less than the disc about it. A loop that fails this has no one
//! turn ([`LoopTurnWhy::Crosses`]).
//!
//! **Its edges meet.** An edge's carrier ends beside the edge's two
//! vertices, by what its certificate allows: less than ε. So the loop that
//! is read runs from vertex to vertex: along a straight edge as the segment
//! between the two, and along a curved one as its carrier with the segment
//! at each end that joins it to the vertex. Both attempts read that one
//! loop: the segments are in the area and in `P`, and no point stands clear
//! that is within ε of one. Left out, a gap would put the area off by up to
//! ε times the edge's length, as much as it is held against.
//!
//! # What is refused
//!
//! Everything else ([`LoopTurnUnread`]): beside the loops that a movement
//! can turn over, a loop whose point the search does not find.
//!
//! *Not yet*: a search that misses none
//! (`work/scalar/the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge.md`).

use geom_core::work::OnceHere;

use geom::Curve3;
use geom_brep::props::{SegmentKind, SegmentQ, SegmentTerm, closed_segment_term, segment_kind};
use geom_brep::recourse::{End, LeverOnly, ReadAt, RefusedArm, RefusedSide, SizedDecision};
use geom_core::decision::Escalation;
use geom_core::k_stats::{AttemptEnd, Ended, Pick, checking, read_in_turn, steer};
use geom_core::{
    Band, Certifies, Decide, Indeterminate, Interval, Margin, NonzeroSign, Point3, Real, Sign,
    SizedPass, SpanLocate, Vec3, lit,
};

use super::wall::Wave;
use super::{ENCLOSURE_PIECES, Traversed, Unwound};
use crate::edge_pieces::{FINEST_PIECE, MOST_PIECES, off_piece, piece_length};
use crate::entity::EdgeKey;
use crate::props::{AtRestPolicy, QuadLaneOf};
use crate::validate::decide;

geom_core::decisions! {
    /// What the reader of a planar loop's turn decides.
    pub enum LoopTurnRead {
        /// Which way the loop turns: recorded once for each reading, and
        /// the name of its escalation where nothing read it.
        Turn,
        /// Whether a point stands ε off every edge.
        Clearance,
        /// Which way the loop winds round that point.
        Winding,
        /// Whether the area is past what a movement can change, or past a
        /// clear point's own.
        Area,
        /// How far apart the two edges that a refusal names are, or how
        /// far off every edge the deepest point found stands.
        Gap,
        /// Where the search for a point goes.
        Search,
        /// Whether a piece of a curved edge is cut again.
        Piece,
        /// Which pair of edges a refusal names.
        Nearer,
        /// Whether a coarser enclosure of the area settles it.
        EnclosureRefine,
        /// Whether a run beside an edge of a slit is longer than the band.
        RunLength,
        /// Whether a place where a run stops on an edge of a slit is carried on
        /// by another run.
        Carried,
        /// Whether a run beside an edge of a slit goes the edge's way.
        Along,
    }
}

/// From how many edges a point is looked for, and a refusal's two edges
/// are, spread evenly over a loop of more. Each look measures every edge,
/// so a loop that nothing reads costs this many times its edges, and not
/// their square.
///
/// [`crate::clear_point`] is the same search over a spline face's sheet, with
/// counts of its own.
// work-bound: construction — where the search looks: another number finds another point, or none, or sees a second lobe of a loop that crosses itself, which refuses; and a refusal names another two edges
const LOOKED: usize = 256;

/// The chords that the search reads a curved edge as.
// work-bound: unspendable — every chord is read, and which points are tried turns on how many
const CHORDS: usize = 16;

/// The middle of an edge, in shares of [`CHORDS`].
// work-bound: unspendable — no loop: a place on an edge
const MIDDLE: usize = CHORDS / 2;

/// The places on an edge that a disc is grown at, in the same shares.
// work-bound: unspendable — every place is tried, and which points are found turns on them
const PLACES: [usize; 7] = [2, 4, 6, 8, 10, 12, 14];

/// How often such a disc is grown: each time by half of what its centre
/// still has beyond its radius.
// work-bound: unspendable — every growing is made, and which points are found turns on how many
const GROWN: usize = 6;

/// On how many edges it is grown: the ones with the most room beside them.
/// One of them suffices wherever a point half way from a straight edge's
/// middle to the nearest other edge stands clear.
// work-bound: construction — where the search looks: a lobe whose edges have less room than these is not seen, and a loop that crosses itself then reads a turn
const GROWN_ON: usize = 16;

/// From how many centres, of each turn, a point is moved on to where it
/// stands farther from every edge, and how often its step is halved there.
// work-bound: construction — which points the turn is read at: the deepest is always one, and one more can be the one that a box leaves undecided, which refuses
const CLIMBS: usize = 4;
/// See [`CLIMBS`].
// work-bound: unspendable — every step is taken, and how far from the edges a point comes turns on how many
const HALVED: usize = 24;

/// One edge of a loop as a refusal names it ([`LoopTurnUnread`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopTurnEdge {
    /// An edge of the body the operation is working on.
    Edge(EdgeKey),
    /// The curve that is about to close the loop, which no edge carries
    /// yet.
    Closing,
}

/// **Why a loop's turn is not read** ([`self`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as
/// `SelfMeetingUnread` is not: `pncad` re-exports `topo` whole, so a Rust
/// caller can match it, and the prelude row and the Python word are the
/// façade crate's to write
/// (`work/bind/payload-rungs-behind-struct-payloads.md`).
///
/// **The falsifier is a Python caller who must tell a loop that crosses
/// itself from a thin one**: the first is a defect and the others end in a
/// lever, and today that caller reads which out of the sentence. When the
/// façade carries it, delete this paragraph and the disposition row with
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopTurnWhy {
    /// Two of its edges stand so near each other that a movement by less
    /// than the tolerance, or little more, could bring them together: one
    /// edge twice where the loop is that edge alone.
    Together([LoopTurnEdge; 2]),
    /// No point inside it was found to stand clear of its edges, though
    /// the edges that were looked from stand apart.
    Thin,
    /// It winds round one point one way and round another the other way,
    /// or round one that its area denies: it crosses itself, so no
    /// tolerance accounts for it.
    Crosses,
}

/// **A loop whose turn is not read**: a movement of its points by less
/// than the tolerance could reverse it, or comes near enough to that
/// ([`self`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopTurnUnread {
    /// Why.
    pub why: LoopTurnWhy,
    /// The two edges' distance, else how far from every edge the deepest
    /// point found stands. Against the run's band.
    pub gap: Indeterminate,
}

/// The decision on the distance between the two edges that a refusal
/// names: a tolerance that much smaller tells them apart.
pub(crate) const TURN_GAP: SizedDecision = SizedDecision {
    lever: "move those two edges clearly apart",
    size: "distance between them",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The lever of a loop refused as [`LoopTurnWhy::Thin`].
pub(crate) const THIN_LEVER: &str =
    "make the loop wider where it is thin, or tighten the tolerance";

impl LoopTurnWhy {
    /// What is undecided, as a clause: the one spelling, for every door.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Together(_) => {
                "which way a loop of a face turns where two of its edges come near each other"
            }
            Self::Thin => {
                "which way a loop of a face turns where no point inside it is found clear of \
                 its edges"
            }
            Self::Crosses => "which way a loop of a face turns where it crosses itself",
        }
    }

    /// The ending, and with it the class a finding of it stands in: a
    /// loop that crosses itself is a defect. Of any other, `lever` is what
    /// the door's user can move, where that is not the edges themselves.
    pub(crate) fn end<'a>(self, gap: &'a Indeterminate, lever: Option<&'static str>) -> End<'a> {
        let arm = RefusedArm::Undecided(gap);
        match (self, lever) {
            (Self::Crosses, _) => End::Defect,
            (_, Some(lever)) => End::Lever(LeverOnly { lever }, arm),
            (Self::Together(_), None) => End::Sized(TURN_GAP, arm),
            (Self::Thin, None) => End::Lever(LeverOnly { lever: THIN_LEVER }, arm),
        }
    }
}

impl LoopTurnUnread {
    /// The refusal's sentence, read at `at`, with the door's `lever`
    /// ([`LoopTurnWhy::end`]).
    pub fn written(
        &self,
        lever: Option<&'static str>,
        at: Option<ReadAt>,
    ) -> impl core::fmt::Display + '_ {
        let ending = at.map(|at| self.why.end(&self.gap, lever).render(at));
        core::fmt::from_fn(move |f| {
            write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(&self.gap, self.why.subject(), ending.clone())
            )
        })
    }

    /// Two edges `gap` apart, for the rows of the refusals that carry it.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(gap: Indeterminate) -> Self {
        Self {
            why: LoopTurnWhy::Together([LoopTurnEdge::Closing; 2]),
            gap,
        }
    }
}

/// One edge of the region a loop bounds, as the loop runs it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Side<'a, T: Real> {
    /// How a refusal names it.
    pub(crate) name: LoopTurnEdge,
    /// Where the loop enters it.
    pub(crate) from: Point3<T>,
    /// Where the loop leaves it.
    pub(crate) to: Point3<T>,
    /// Its curve as run; `None` for a chord.
    pub(crate) curve: Option<Run<'a, T>>,
}

/// A side's curve, the span it covers, and whether the loop runs it with
/// its parameter.
pub(crate) type Run<'a, T> = ((Carried<'a, T>, (T, T)), bool);

/// What a side runs along.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Carried<'a, T: Real> {
    /// An edge's own carrier.
    Curve(&'a Curve3<T>),
    /// A section of a cylinder's wall, unrolled.
    Wave(Wave<T>),
}

impl<'a, T: SpanLocate> Carried<'a, T> {
    /// An edge's curve as the loop runs it.
    pub(crate) fn run(((curve, span), forward): Traversed<'a, T>) -> Run<'a, T> {
        ((Carried::Curve(curve), span), forward)
    }

    fn eval(&self, t: T) -> Point3<T> {
        match self {
            Carried::Curve(curve) => curve.eval(t),
            Carried::Wave(wave) => wave.eval(t),
        }
    }

    /// Whether its area is read by an enclosure alone.
    fn is_enclosed(&self) -> bool {
        match self {
            Carried::Curve(curve) => segment_kind(curve) == SegmentKind::Enclosed,
            Carried::Wave(_) => false,
        }
    }
}

/// Twice the signed area a loop encloses, and its length: at the
/// caller's scalar where every edge has a closed form, else as the
/// certified enclosures its lane sums.
enum Measured<T: AtRestPolicy> {
    Closed(T, T),
    Enclosed(T::QuadLane, EnclosedSum),
}

/// **A loop's region as the reader reads it**: what is left of the loop
/// once each edge it runs both ways is dropped.
pub(crate) struct Region<'a, T: AtRestPolicy> {
    sides: Vec<Side<'a, T>>,
    /// How many edges were dropped.
    dropped: usize,
    normal: Vec3<T>,
    measured: Measured<T>,
}

/// A side as the search reads it: its [`CHORDS`] chords, as the loop runs
/// them, or itself where it is straight. Taken once, since every point
/// tried is measured against every side.
struct Outline<'a, T: Real> {
    side: &'a Side<'a, T>,
    /// Its two ends and what lies between.
    at: Vec<Point3<T>>,
    /// A ball that holds its chords.
    ball: (Point3<T>, T),
}

impl<'a, T: AtRestPolicy> Outline<'a, T> {
    fn of(side: &'a Side<'a, T>) -> Self {
        let mut at = vec![side.from];
        if let Some(((carrier, (t0, t1)), forward)) = side.curve.filter(|_| !side.is_chord()) {
            at.extend((1..CHORDS).map(|k| {
                let k = if forward { k } else { CHORDS - k };
                carrier.eval(T::station(t0, t1, k, CHORDS))
            }));
        }
        at.push(side.to);
        let centre = side.from.mid(side.to);
        let reach = at.iter().map(|&p| (p - centre).norm());
        let ball = (centre, reach.fold(T::zero(), T::max));
        Self { side, at, ball }
    }

    /// The point `k` shares of [`CHORDS`] along it, and which way it runs
    /// there.
    fn place(&self, k: usize) -> (Point3<T>, Vec3<T>) {
        if self.side.is_chord() {
            let along = self.side.to - self.side.from;
            let share = T::integer(k) / T::integer(CHORDS);
            (self.side.from + along * share, along)
        } else {
            (self.at[k], self.at[k + 1] - self.at[k - 1])
        }
    }
}

impl<'a, T: AtRestPolicy> Region<'a, T> {
    /// The region `sides` bounds about unit `normal`, `dropped` edges
    /// left out of it.
    ///
    /// # Errors
    ///
    /// [`Unwound`] for an edge with no reading here.
    ///
    /// # Panics
    ///
    /// Where `sides` is empty: a loop that encloses nothing is the
    /// caller's to tell.
    pub(crate) fn of(
        sides: Vec<Side<'a, T>>,
        dropped: usize,
        normal: Vec3<T>,
    ) -> Result<Self, Unwound> {
        let enclosed = sides.iter().any(Side::is_enclosed);
        let measured = if enclosed {
            let lane = T::quad_lane().ok_or(Unwound::Uncertified)?;
            Measured::Enclosed(lane, lane.enclosed_sum(&sides, normal)?)
        } else {
            let mut terms = Vec::with_capacity(sides.len());
            for s in &sides {
                let term = s.curve.and_then(|((curve, span), fwd)| match curve {
                    Carried::Curve(curve) => closed_segment_term((curve, span), fwd),
                    Carried::Wave(wave) => Some(wave.term(span, fwd)),
                });
                joined(&mut terms, (s.from, s.to), s.ends(), term);
            }
            let (area, length) = area_and_length(&terms, normal);
            Measured::Closed(area, length)
        };
        Ok(Self {
            sides,
            dropped,
            normal,
            measured,
        })
    }

    /// Twice the region's signed area, and its length, where every edge
    /// has a closed form.
    #[cfg(test)]
    pub(crate) fn measure(&self) -> Option<(T, T)> {
        match &self.measured {
            &Measured::Closed(area, length) => Some((area, length)),
            Measured::Enclosed(..) => None,
        }
    }

    /// The same where one is read by its enclosure, at `pieces`.
    #[cfg(test)]
    pub(crate) fn enclosure(&self, pieces: usize) -> Option<(Interval, Interval)> {
        match &self.measured {
            Measured::Closed(..) => None,
            Measured::Enclosed(_, sum) => sum.enclosed(pieces),
        }
    }

    /// The piece counts that the area has been enclosed at so far.
    #[cfg(test)]
    pub(crate) fn pieces_read(&self) -> Vec<usize> {
        match &self.measured {
            Measured::Closed(..) => Vec::new(),
            Measured::Enclosed(_, sum) => sum
                .rungs
                .iter()
                .filter(|rung| rung.read.get().is_some())
                .map(|rung| rung.pieces)
                .collect(),
        }
    }

    /// **The turn** (module docs): `Positive` counterclockwise about the
    /// normal.
    pub(crate) fn turn(&self, band: Band) -> Result<NonzeroSign, LoopTurnUnread> {
        enum Attempt {
            Area,
            Search,
        }
        // Each attempt is a check: every point the loop winds round reads
        // the one turn, so the two cannot answer differently
        // (`crate::side_reader::SIDE` has the argument).
        let read = read_in_turn(
            LoopTurnRead::Turn,
            [Attempt::Area, Attempt::Search],
            |attempt| {
                checking(|| {
                    Ok::<_, core::convert::Infallible>(match attempt {
                        Attempt::Area => match self.turn_of_area(band) {
                            Ok(Some(turn)) => Ok(turn.into()),
                            Ok(None) => Err(Ended {
                                ending: AttemptEnd::Unread,
                                report: None,
                            }),
                            Err(source) => Err(Ended {
                                ending: AttemptEnd::Undecided(source),
                                report: None,
                            }),
                        },
                        Attempt::Search => {
                            self.search(band).map(Into::into).map_err(|unread| Ended {
                                ending: AttemptEnd::Undecided(unread.gap),
                                report: Some(unread),
                            })
                        }
                    })
                })
            },
        );
        let Ok(read) = read;
        read.map(|sign| {
            sign.nonzero()
                .unwrap_or_else(|| unreachable!("an attempt answers a turn, never zero"))
        })
        .map_err(|unanswered| {
            // reader_door: door — the refusal the last attempt states, where none answered
            let last = unanswered.into_attempts().into_iter().rev();
            let Some(unread) = last.filter_map(|(_, report)| report).next() else {
                unreachable!("the search states why it read nothing")
            };
            LoopTurnUnread {
                // As the record names the escalation.
                gap: Indeterminate {
                    predicate: LoopTurnRead::Turn.erased(),
                    ..unread.gap
                },
                ..unread
            }
        })
    }

    /// The offset of `p` from `q` in the plane, turned a quarter turn:
    /// `n̂ ×` drops what stands off the plane.
    fn flat(&self, p: Point3<T>, q: Point3<T>) -> Vec3<T> {
        self.normal.cross(p - q)
    }

    /// The angle that the chord `a → b` is seen under from `q`.
    fn seen(&self, q: Point3<T>, a: Point3<T>, b: Point3<T>) -> T {
        let (a, b) = (self.flat(a, q), self.flat(b, q));
        // atan2: turn — the angle a chord is seen under from a point off it
        self.normal.dot(a.cross(b)).atan2(a.dot(b))
    }

    /// How far `q` stands from the chord `a → b`, in the plane.
    fn off_chord(&self, q: Point3<T>, a: Point3<T>, b: Point3<T>) -> T {
        let origin = Point3::new(T::zero(), T::zero(), T::zero());
        let (line, length) = geom::Line::chord(origin, origin + self.flat(b, a));
        line.distance_within(origin + self.flat(q, a), (T::zero(), length))
    }

    /// How far `m` stands from a side: scratch, closed on a line and a
    /// circle, else read off its chords.
    fn off_side(&self, m: Point3<T>, outline: &Outline<'_, T>) -> T {
        if let Some(((carrier, span), _)) = outline.side.curve
            && !outline.side.is_chord()
            && let Some(distance) = match carrier {
                Carried::Curve(curve) => curve.distance_within(m, span),
                Carried::Wave(_) => None,
            }
        {
            return distance;
        }
        outline
            .at
            .windows(2)
            .map(|c| self.off_chord(m, c[0], c[1]))
            .reduce(T::min)
            .unwrap_or_else(|| unreachable!("a side has a chord"))
    }

    /// How far `m`, a point at or beside place `k` of a curved side, stands
    /// from the chords of it that lie past the ones next to that place.
    fn off_itself(&self, m: Point3<T>, outline: &Outline<'_, T>, k: usize) -> T {
        outline
            .at
            .windows(2)
            .enumerate()
            .filter(|&(j, _)| j + 2 < k || k + 1 < j)
            .map(|(_, c)| self.off_chord(m, c[0], c[1]))
            .reduce(T::min)
            .unwrap_or_else(|| unreachable!("a curved side has more chords than four"))
    }

    /// How far `m`, a point at or beside place `k` of side `i`, stands from
    /// the rest of the loop: the other sides, the side's own ends, and what
    /// of it is not next to that place.
    fn others(&self, outlines: &[Outline<'_, T>], (i, k): (usize, usize), m: Point3<T>) -> T {
        let own = &outlines[i];
        let mut least = self
            .flat(own.side.from, m)
            .norm()
            .min(self.flat(own.side.to, m).norm());
        if !own.side.is_chord() {
            least = least.min(self.off_itself(m, own, k));
        }
        let (before, after) = (&outlines[..i], &outlines[i + 1..]);
        self.off_sides(m, before.iter().chain(after), least)
    }

    /// The least of `least` and how far `m` stands from each of `sides`.
    fn off_sides<'o>(
        &self,
        m: Point3<T>,
        sides: impl Iterator<Item = &'o Outline<'o, T>>,
        least: T,
    ) -> T
    where
        T: 'o,
    {
        sides.fold(least, |least, side| {
            if self.is_past(side, m, least) {
                least
            } else {
                least.min(self.off_side(m, side))
            }
        })
    }

    /// Whether a curved side is passed over, since all of its ball stands
    /// farther from `m` than `least`. A straight one costs no more to
    /// measure.
    fn is_past(&self, side: &Outline<'_, T>, m: Point3<T>, least: T) -> bool {
        let (centre, reach) = side.ball;
        !side.side.is_chord() && more(self.flat(centre, m).norm() - reach, least)
    }

    /// The sides that a point is looked for from ([`LOOKED`]).
    fn looked(&self) -> impl Iterator<Item = usize> + use<T> {
        let n = self.sides.len();
        (0..n).step_by(n.div_ceil(LOOKED))
    }

    /// **The turn, off a point searched for** (module docs).
    fn search(&self, band: Band) -> Result<NonzeroSign, LoopTurnUnread> {
        let outlines: Vec<_> = self.sides.iter().map(Outline::of).collect();
        let deep = self.deepest(&outlines);
        let thin = |gap| LoopTurnUnread {
            why: LoopTurnWhy::Thin,
            gap,
        };
        let mut said = Vec::new();
        for &(_, q) in &deep {
            said.extend(self.beside(q, band).map_err(thin)?);
        }
        if let Some(&turn) = said.first() {
            let past = twice_disc(band);
            let agrees = said.iter().all(|&other| other == turn)
                && match &self.measured {
                    &Measured::Closed(area, _) => turn_past(area, past, &[turn]),
                    Measured::Enclosed(_, sum) => sum.turn_past(|_| twice_disc(band), &[turn]),
                }
                .map_err(thin)?
                .is_some();
            if agrees {
                return Ok(turn);
            }
        }
        let depth = deep.iter().map(|&(depth, _)| depth);
        let (Ok((_, depth)) | Err(depth)) = distance_reading(depth.fold(T::zero(), T::max), band);
        Err(if said.is_empty() {
            self.nearest(&outlines, band).unwrap_or_else(|| thin(depth))
        } else {
            LoopTurnUnread {
                why: LoopTurnWhy::Crosses,
                gap: depth,
            }
        })
    }

    /// **Points as far from every edge as a short search finds them**, and
    /// how far that is, with the loop round each one way or the other:
    /// scratch, on which no answer rests.
    ///
    /// A disc that touches an edge from one side grows until it meets
    /// another. Where `q` is the centre of the one of radius `r`, the
    /// farthest it can grow is past `r` by at least half of what `q`'s
    /// distance from the others has over `r`, since distance changes no
    /// faster than its point moves. So each step of [`GROWN`] stays inside.
    ///
    /// The centres that stand deepest are then moved on, by steps no
    /// longer than they stand deep, so none leaves the piece of the plane
    /// that it is in. A step grows with the depth until one finds nothing
    /// deeper, so that a centre beside an edge comes to the middle.
    fn deepest(&self, outlines: &[Outline<'_, T>]) -> Vec<(T, Point3<T>)> {
        let depth = |q| {
            let (first, rest) = outlines
                .split_first()
                .unwrap_or_else(|| unreachable!("a region has a side"));
            self.off_sides(q, rest.iter(), self.off_side(q, first))
        };
        let left = |along: Vec3<T>| self.normal.cross(along).normalize();
        let mut roomy = Vec::new();
        for i in self.looked() {
            let (mid, _) = outlines[i].place(MIDDLE);
            let room = self.others(outlines, (i, MIDDLE), mid);
            keep_most(&mut roomy, GROWN_ON, (room, i));
        }
        let mut deep = TURNS.map(|turn| (turn, Vec::new()));
        for &(_, i) in &roomy {
            for k in PLACES {
                let (at, along) = outlines[i].place(k);
                let left = left(along);
                for to in TURNS {
                    let centre = |r: T| at + left * (r * to.unit());
                    let r = (0..GROWN).fold(T::zero(), |r, _| {
                        (r + self.others(outlines, (i, k), centre(r))) * T::lit(lit!(0.5))
                    });
                    let q = centre(r);
                    let wound = self.scratch_wound(outlines, q);
                    for (turn, deep) in &mut deep {
                        if more(wound * turn.unit(), T::pi()) {
                            keep_most(deep, CLIMBS, (depth(q), q));
                        }
                    }
                }
            }
        }
        let x = left(outlines[0].place(MIDDLE).1);
        let y = self.normal.cross(x);
        let slant = T::lit(lit!(0.707));
        let ways = [
            x,
            (x + y) * slant,
            y,
            (y - x) * slant,
            -x,
            (x + y) * -slant,
            -y,
            (x - y) * slant,
        ];
        deep.into_iter()
            .flat_map(|(_, deep)| deep)
            .map(|(mut deep, mut q)| {
                let (mut step, mut halved) = (deep, false);
                for _ in 0..HALVED {
                    let mut moved = false;
                    for way in ways {
                        let next = q + way * step;
                        let at = depth(next);
                        if more(at, deep) {
                            (deep, q, moved) = (at, next, true);
                            break;
                        }
                    }
                    if !moved {
                        (step, halved) = (step * T::lit(lit!(0.5)), true);
                    } else if !halved {
                        step = deep;
                    }
                }
                (deep, q)
            })
            .collect()
    }

    /// The angle that the loop's chords are seen under from `q`, summed:
    /// scratch.
    fn scratch_wound(&self, outlines: &[Outline<'_, T>], q: Point3<T>) -> T {
        outlines
            .iter()
            .flat_map(|side| side.at.windows(2))
            .map(|c| self.seen(q, c[0], c[1]))
            .fold(T::zero(), |sum, angle| sum + angle)
    }

    /// Which way the loop winds round `q`, `None` where some edge does not
    /// stand ε off it or the loop does not wind round it.
    ///
    /// The winding is the sum of the angles the edges are seen under. A
    /// chord is seen under less than half a turn. A piece of a curve lies in
    /// an ellipse about its ends ([`off_piece`]), so from a `q` outside that
    /// it is seen under its chord's angle.
    ///
    /// A side runs from vertex to vertex, and its carrier's ends stand off
    /// those by what it was certified within. The chords that join them are
    /// pieces too, so the sides summed are closed curves and the sum is a
    /// whole number of turns.
    ///
    /// An edge left out of the region may stand nearer. Its two runs are
    /// the one edge and move together, so what they add stays nothing.
    fn beside(&self, q: Point3<T>, band: Band) -> Result<Option<NonzeroSign>, Indeterminate> {
        let eps: T = band.zero_width().at();
        let finest: T = band.zero_width().times(FINEST_PIECE).at();
        let (mut clear, mut angle): (Option<T>, T) = (None, T::zero());
        let nearer = |clear: &mut Option<T>, d: T| {
            *clear = Some(clear.map_or(d, |c| c.min(d)));
        };
        for side in &self.sides {
            if side.is_chord() {
                nearer(&mut clear, self.off_chord(q, side.from, side.to));
                angle = angle + self.seen(q, side.from, side.to);
            }
        }
        for side in self.sides.iter().filter(|s| !s.is_chord()) {
            let Some(((carrier, (t0, t1)), forward)) = side.curve else {
                unreachable!("a side that is no chord has a curve")
            };
            let mut swept = T::zero();
            let (first, last) = (carrier.eval(t0), carrier.eval(t1));
            let (enters, leaves) = if forward {
                (side.from, side.to)
            } else {
                (side.to, side.from)
            };
            for (a, b) in [(enters, first), (last, leaves)] {
                let ends = self.flat(a, q).norm() + self.flat(b, q).norm();
                nearer(&mut clear, off_piece(ends, self.flat(b, a).norm()));
                swept = swept + self.seen(q, a, b);
            }
            // Piece `i` of `n` equal ones. A cut stands at an exact share of
            // the span, so an enclosure of its parameter is as wide as the
            // span's ends make it however often the edge is cut.
            let at = |i: u64, n: u64| T::station(t0, t1, i, n);
            let mut pieces = vec![((0, 1), first, last)];
            let search = geom_core::work::Search::open();
            while let Some(((i, n), a, b)) = pieces.pop() {
                search.round();
                let length = carried_length(&carrier, (at(i, n), at(i + 1, n)));
                let ends = self.flat(a, q).norm() + self.flat(b, q).norm();
                let off = off_piece(ends, length);
                // How finely an edge is cut is a choice: every piece kept
                // is held to ε below, one kept short of it among them.
                let positive =
                    |x: T| steer(LoopTurnRead::Piece, Margin::sign_of(x), "F65") == Pick::Positive;
                if positive(off - eps) {
                    nearer(&mut clear, off);
                    swept = swept + self.seen(q, a, b);
                    continue;
                }
                let m = carrier.eval(at(2 * i + 1, 2 * n));
                if n < MOST_PIECES
                    && positive(self.flat(m, q).norm() - eps)
                    && positive(length - finest)
                {
                    pieces.push(((2 * i, 2 * n), a, m));
                    pieces.push(((2 * i + 1, 2 * n), m, b));
                } else {
                    nearer(&mut clear, off);
                    break;
                }
            }
            angle = if forward {
                angle + swept
            } else {
                angle - swept
            };
        }
        let clear = clear.unwrap_or_else(|| unreachable!("a region has a side"));
        // A point not clear is passed over, not refused, so which are held
        // to it is a choice.
        if !more(clear, eps) {
            return Ok(None);
        }
        let stands_off = decide(
            LoopTurnRead::Clearance,
            Margin::sign_of(clear - eps),
            Band::enclosure_sign(),
        )
        .map_err(Escalation::erased)?;
        if stands_off != Sign::Positive {
            return Ok(None);
        }
        // The winding is a whole number of turns, so past half a turn is
        // at least one.
        for turn in TURNS {
            let angle = angle * turn.unit();
            if more(angle, T::pi()) {
                let winds = decide(
                    LoopTurnRead::Winding,
                    Margin::sign_of(angle - T::pi()),
                    Band::enclosure_sign(),
                )
                .map_err(Escalation::erased)?;
                return Ok((winds == Sign::Positive).then_some(turn));
            }
        }
        Ok(None)
    }

    /// **The turn, off the area** (module docs): the one whose signed area
    /// is past twice what a movement by less than ε can change it by.
    fn turn_of_area(&self, band: Band) -> Result<Option<NonzeroSign>, Indeterminate> {
        match &self.measured {
            &Measured::Closed(area, length) => {
                turn_past(area, moved_area(length, self.dropped, band), &TURNS)
            }
            Measured::Enclosed(_, sum) => {
                sum.turn_past(|length| moved_area(length, self.dropped, band), &TURNS)
            }
        }
    }

    /// How far apart a closed edge's own two sides stand, for a refusal:
    /// the nearest that a place on it has the rest of it.
    fn breadth(&self, outline: &Outline<'_, T>) -> T {
        PLACES
            .into_iter()
            .map(|k| self.off_itself(outline.at[k], outline, k))
            .reduce(T::min)
            .unwrap_or_else(|| unreachable!("the places are a non-empty constant"))
    }

    /// **The two edges a refusal names**, where two stand together: of two
    /// that share no corner the nearest, read from the middle of each that
    /// is looked from, else the two that stand farthest apart there, since
    /// edges that share a corner always come together.
    fn nearest(&self, outlines: &[Outline<'_, T>], band: Band) -> Option<LoopTurnUnread> {
        let before = |a: T, b: T| {
            steer(LoopTurnRead::Nearer, Margin::sign_of(b - a), "F65") == Pick::Positive
        };
        let n = self.sides.len();
        let mut apart: Option<(usize, usize, T)> = None;
        let mut meeting: Option<(usize, usize, T)> = None;
        for i in self.looked() {
            let (mid, _) = outlines[i].place(MIDDLE);
            let mut near: Option<(usize, T)> = None;
            for k in (0..n).filter(|&k| k != i) {
                if near.is_some_and(|(_, least)| self.is_past(&outlines[k], mid, least)) {
                    continue;
                }
                let d = self.off_side(mid, &outlines[k]);
                if near.is_none_or(|(_, least)| before(d, least)) {
                    near = Some((k, d));
                }
            }
            let Some((k, d)) = near else {
                // The loop is this edge alone.
                meeting =
                    (!outlines[i].side.is_chord()).then(|| (i, i, self.breadth(&outlines[i])));
                break;
            };
            if (i + 1) % n == k || (k + 1) % n == i {
                if meeting.is_none_or(|(_, _, most)| before(most, d)) {
                    meeting = Some((i, k, d));
                }
            } else if apart.is_none_or(|(_, _, least)| before(d, least)) {
                apart = Some((i, k, d));
            }
        }
        [apart, meeting]
            .into_iter()
            .flatten()
            .find_map(|(i, k, d)| {
                let gap = match distance_reading(d, band) {
                    Ok((Sign::Positive, _)) => return None,
                    Ok((_, gap)) | Err(gap) => gap,
                };
                Some(LoopTurnUnread {
                    why: LoopTurnWhy::Together([self.sides[i].name, self.sides[k].name]),
                    gap,
                })
            })
    }
}

/// Whether `a` is more than `b`, for a choice that no answer rests on.
fn more<T: Decide>(a: T, b: T) -> bool {
    steer(LoopTurnRead::Search, Margin::sign_of(a - b), "F65") == Pick::Positive
}

/// Adds `item` to the `most` that weigh most, the first of them first.
fn keep_most<T: Decide, I>(kept: &mut Vec<(T, I)>, most: usize, item: (T, I)) {
    let at = kept
        .iter()
        .position(|&(weight, _)| more(item.0, weight))
        .unwrap_or(kept.len());
    kept.insert(at, item);
    kept.truncate(most);
}

/// An upper bound on the length of `carrier` over `span`.
fn carried_length<T: AtRestPolicy>(carrier: &Carried<'_, T>, span: (T, T)) -> T {
    match *carrier {
        Carried::Wave(wave) => wave.length_hi(span),
        Carried::Curve(curve) => piece_length(curve, span),
    }
}

/// The distance `d` as a refusal quotes it, with the sign it is decided at.
///
/// # Errors
///
/// The reading's own escalation, which the refusal quotes in its place.
fn distance_reading<T: Decide>(d: T, band: Band) -> Result<(Sign, Indeterminate), Indeterminate> {
    let decided = geom_core::k_stats::decide_reported(LoopTurnRead::Gap, Margin::of(d), band)
        .map_err(Escalation::erased)?;
    let passes = match decided.sign {
        Sign::Positive => SizedPass::Zero,
        Sign::Zero | Sign::Negative => SizedPass::Positive,
    };
    let gate = geom_core::k_stats::gate_rejection(LoopTurnRead::Gap, decided, band, passes);
    Ok((decided.sign, gate.erased()))
}

impl<T: geom_core::spline::SpanLocate> Side<'_, T> {
    /// Whether the side's area is read by its enclosure alone.
    pub(super) fn is_enclosed(&self) -> bool {
        self.curve
            .is_some_and(|((carrier, _), _)| carrier.is_enclosed())
    }
}

impl<T: Real> Side<'_, T> {
    /// Whether the side is its chord.
    fn is_chord(&self) -> bool {
        self.curve
            .is_none_or(|((carrier, _), _)| matches!(carrier, Carried::Curve(Curve3::Line(_))))
    }
}

impl<T: SpanLocate> Side<'_, T> {
    /// Its curve's own two ends, as the loop runs it; `None` for a chord.
    fn ends(&self) -> Option<[Point3<T>; 2]> {
        self.curve
            .filter(|_| !self.is_chord())
            .map(|((carrier, span), forward)| traversed_ends(&carrier, span, forward))
    }
}

/// Where a run of `carrier` over a span starts and ends.
fn traversed_ends<T: SpanLocate>(
    carrier: &Carried<'_, T>,
    (t0, t1): (T, T),
    forward: bool,
) -> [Point3<T>; 2] {
    let (first, last) = (carrier.eval(t0), carrier.eval(t1));
    if forward {
        [first, last]
    } else {
        [last, first]
    }
}

/// Adds to `pieces` a side from vertex to vertex, whose curve has the
/// `ends` and the `term` given: the curve, and the chord that joins each of
/// its ends to the vertex there (module docs).
fn joined<S: Real, E>(
    pieces: &mut Vec<(Point3<S>, Point3<S>, Option<E>)>,
    (from, to): (Point3<S>, Point3<S>),
    ends: Option<[Point3<S>; 2]>,
    term: Option<E>,
) {
    match ends {
        None => pieces.push((from, to, term)),
        Some([first, last]) => {
            pieces.extend([(from, first, None), (first, last, term), (last, to, None)]);
        }
    }
}

/// Both turns.
const TURNS: [NonzeroSign; 2] = [NonzeroSign::Positive, NonzeroSign::Negative];

/// How far `area`, signed by `turn`, is past `past`.
fn excess<S: Real>(area: S, turn: NonzeroSign, past: S) -> Margin<S> {
    Margin::sign_of(area * turn.unit() - past)
}

/// The one of `turns` whose signed `area` is past `past`, read for its
/// sign alone.
fn turn_past<S: Decide>(
    area: S,
    past: S,
    turns: &[NonzeroSign],
) -> Result<Option<NonzeroSign>, Indeterminate> {
    for &turn in turns {
        let read = decide(
            LoopTurnRead::Area,
            excess(area, turn, past),
            Band::enclosure_sign(),
        )
        .map_err(Escalation::erased)?;
        if read == Sign::Positive {
            return Ok(Some(turn));
        }
    }
    Ok(None)
}

/// **The area and length of a region with an edge read by its enclosure
/// alone** ([`SegmentKind::Enclosed`]), at the interval scalar: every
/// point and carrier lifted by the scalar's certified lane, each edge
/// built once, and a spiric's or a spline's bulge its enclosure at each of
/// [`ENCLOSURE_PIECES`]' counts in turn, as far as a question climbs. Each
/// count is enclosed once, and kept.
pub(crate) struct EnclosedSum {
    /// Each side in its pieces ([`joined`]).
    sides: Vec<(Point3<Interval>, Point3<Interval>, Option<SegmentQ>)>,
    normal: Vec3<Interval>,
    /// One for each of [`ENCLOSURE_PIECES`], coarse to fine.
    rungs: Vec<Rung>,
}

/// A piece count, and what [`EnclosedSum::enclosed`] reads at it, once
/// that is asked for.
struct Rung {
    pieces: usize,
    read: OnceHere<Option<(Interval, Interval)>>,
}

impl EnclosedSum {
    /// The sum over `sides` about `normal`.
    ///
    /// # Errors
    ///
    /// [`Unwound::Uncertified`] for an edge whose enclosure does not
    /// build, or has a term at no count: it is never summed as its chord.
    pub(crate) fn of<T: Certifies>(
        lane: crate::props::QuadLane<T>,
        sides: &[Side<'_, T>],
        normal: Vec3<T>,
    ) -> Result<Self, Unwound> {
        let point = |p: Point3<T>| Point3::new(lane.lift(p.x), lane.lift(p.y), lane.lift(p.z));
        let edge = |((c, span), fwd): Run<'_, T>| {
            let Carried::Curve(c) = c else {
                unreachable!("an unrolled wall has no edge that is read by an enclosure alone")
            };
            let (carrier, span) = lane.lift_traversed(c, span);
            let ends = traversed_ends(&Carried::Curve(&carrier), span, fwd);
            let term = SegmentQ::of((&carrier, span), fwd).ok_or(Unwound::Uncertified)?;
            Ok::<_, Unwound>((ends, term))
        };
        let mut pieces = Vec::with_capacity(sides.len());
        for s in sides {
            let curve = s.curve.filter(|_| !s.is_chord()).map(edge).transpose()?;
            let (ends, term) = curve.unzip();
            joined(&mut pieces, (point(s.from), point(s.to)), ends, term);
        }
        let sum = Self {
            sides: pieces,
            normal: Vec3::new(
                lane.lift(normal.x),
                lane.lift(normal.y),
                lane.lift(normal.z),
            ),
            rungs: ENCLOSURE_PIECES
                .into_iter()
                .map(|pieces| Rung {
                    pieces,
                    read: OnceHere::new(),
                })
                .collect(),
        };
        if sum.readings().next().is_none() {
            return Err(Unwound::Uncertified);
        }
        Ok(sum)
    }

    /// The area and length at each count where every edge has a term,
    /// coarse to fine, a count enclosed only once the climb comes to it.
    fn readings(&self) -> impl Iterator<Item = (Interval, Interval)> + '_ {
        self.rungs
            .iter()
            .filter_map(|rung| *rung.read.get_or_init(|| self.enclosed(rung.pieces)))
    }

    /// The area and length at `pieces`, `None` where an edge has no term
    /// there.
    fn enclosed(&self, pieces: usize) -> Option<(Interval, Interval)> {
        let terms = self
            .sides
            .iter()
            .map(|(from, to, edge)| {
                let term = match edge {
                    None => None,
                    Some(edge) => edge.term(pieces).ok()?,
                };
                Some((*from, *to, term))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(area_and_length(&terms, self.normal))
    }

    /// [`turn_past`] at the first count that reads a turn, else at the
    /// finest. Which count is read is a choice, since each encloses the
    /// one area.
    fn turn_past(
        &self,
        past: impl Fn(Interval) -> Interval,
        turns: &[NonzeroSign],
    ) -> Result<Option<NonzeroSign>, Indeterminate> {
        let mut finest = None;
        for (area, length) in self.readings() {
            let past = past(length);
            for &turn in turns {
                let margin = excess(area, turn, past);
                if steer(LoopTurnRead::EnclosureRefine, margin, "F65") == Pick::Positive {
                    return turn_past(area, past, &[turn]);
                }
            }
            finest = Some((area, past));
        }
        let Some((area, past)) = finest else {
            unreachable!("every edge has a term at some count, or the sum is not built")
        };
        turn_past(area, past, turns)
    }
}

/// Twice what lies within ε of a loop of `length` on its inner side at
/// most (module docs), `dropped` edges left out of the loop.
fn moved_area<S: Real>(length: S, dropped: usize, band: Band) -> S {
    let eps: S = band.zero_width().at();
    (length * eps + S::pi() * eps.powi(2) * S::integer(dropped)) * S::lit(lit!(2.0))
}

/// **Which way a loop turns, off twice its signed `area` alone**: the one
/// that is past what a movement of the loop by less than ε can change it by
/// (module docs), and `None` where neither is. For a reader that holds its
/// loop as a polygon and so has its area and `length` in hand.
///
/// # Errors
///
/// The reading that did not decide, as an area over a box can leave it.
pub(crate) fn turn_of_polygon<T: Decide>(
    area: T,
    length: T,
    band: Band,
) -> Result<Option<NonzeroSign>, Indeterminate> {
    turn_past(area, moved_area(length, 0, band), &TURNS)
}

/// Twice the area of a disc of ε: a loop that winds one way round the
/// centre of one that it stays out of holds as much.
fn twice_disc<S: Real>(band: Band) -> S {
    S::pi() * band.zero_width().at::<S>().powi(2) * S::lit(lit!(2.0))
}

/// A piece of a side as its area is summed ([`joined`]): its start, its end
/// and its curved term (its bulge and length), `None` for a chord.
type Summand<S> = (Point3<S>, Point3<S>, Option<SegmentTerm<S>>);

/// **Twice the signed area of the region `sides` bounds about `normal`,
/// and its length**. The area is the chords' Newell sum
/// and the bulges', taken along the normal.
pub(crate) fn area_and_length<S: Real>(sides: &[Summand<S>], normal: Vec3<S>) -> (S, S) {
    let Some(&(p0, _, _)) = sides.first() else {
        unreachable!("a region has a side")
    };
    let zero = Vec3::new(S::zero(), S::zero(), S::zero());
    let (mut twice, mut length) = (zero, S::zero());
    for &(from, to, term) in sides {
        twice = twice + (from - p0).cross(to - p0);
        length = length
            + match term {
                Some(term) => {
                    twice = twice + term.bulge;
                    term.length
                }
                None => (to - from).norm(),
            };
    }
    (normal.dot(twice), length)
}
