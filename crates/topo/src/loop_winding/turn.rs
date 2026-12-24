//! **Which way a planar loop turns** (`docs/DESIGN.md`
//! `[topology.operators]`): the one reader, behind
//! [`super`]'s doors.
//!
//! # What is asked
//!
//! The turn is read wherever no movement of the loop's points by less
//! than ε could reverse it. Of a loop that does not cross itself, that is
//! wherever it winds round **a point `q` that stands ε or farther from
//! every edge**:
//!
//! - *With one, the turn holds.* A movement by less than ε never carries
//!   the loop over `q`, so the moved loop winds round `q` as this one
//!   does. That holds of any closed curve, whatever its edges are and
//!   however it meets itself.
//! - *With none, it does not.* Every point of the loop is touched, on the
//!   inner side, by a largest disc that stays inside: at a corner that
//!   points inwards by one for each direction between its two edges'
//!   normals, and at one that points outwards by the disc of no radius.
//!   Each of them has a radius below ε. Send every point to the centre of
//!   its disc. The centres are the region's medial axis, which is a tree
//!   since the region has no hole, and a closed curve on a tree bounds
//!   nothing: the turn is gone, by a movement of less than ε. A hair
//!   farther, the two sides of each branch have changed places.
//!
//! # How it is read
//!
//! The readings are tried in turn ([`geom_core::k_stats::read_in_turn`]),
//! and the node's record holds the turn once, under
//! [`LoopTurnRead::Turn`].
//!
//! 1. **A point beside an edge** ([`Region::turn_beside`]): half way from
//!    an edge's middle to the nearest other edge, on either side. The
//!    first few edges are looked from before the area is asked, and the
//!    others after it.
//! 2. **The area** ([`Region::turn_of_area`]). A loop with no such point
//!    lies, on its inner side, wholly within ε of itself. The pieces that
//!    it cuts the plane into are simply connected, since a loop is
//!    connected, and what lies within ε of the border of such a piece on
//!    its inner side has area at most `ε·P − π·ε²` (Sz.-Nagy). An edge
//!    inside the region has the region on both sides and is run twice, so
//!    it is charged twice in `P`. So an area past `ε·P` is proof that a
//!    point is there. Leaving out an edge that is run both ways may part
//!    the loop into several cycles, and each past the first adds up to
//!    `π·ε²`.
//! 3. **A point searched for** ([`Region::deepest`]).
//!
//! How a point was found is no part of the proof, so finding it decides
//! nothing.
//!
//! # What a loop is held to
//!
//! **It bounds a region**: it winds round no point more than once, and
//! round none the other way. The doors' callers say why theirs does
//! ([`super`]). The area rests on it, since a spiral of many turns has
//! more area than `ε·P` within ε of itself.
//!
//! In a figure of eight, points in the two lobes read opposite turns. So
//! a point is believed at once only where the area, with its sign, is
//! past what a movement can change. Else every other point found has to
//! say the same ([`Region::turn_said`]), and the area no less than the
//! disc about the point. The area alone cannot vouch for it there: two
//! lobes that cancel leave its rounding, which is past a disc of ε. A
//! loop that fails this has no one turn, and [`LoopTurnUnread::crosses`]
//! says so.
//!
//! # What is refused
//!
//! Everything else ([`LoopTurnUnread`]), naming two edges and how far
//! apart they are. Beside the loops that a movement can turn over, that
//! is a loop whose point the search does not find, which is thinner than
//! 2ε in the mean, since its area does not read.

use core::cell::RefCell;

use geom::Curve3;
use geom_brep::props::{SegmentKind, SegmentQ, SegmentTerm, closed_segment_term, segment_kind};
use geom_brep::recourse::{RefusedArm, RefusedSide, SizedDecision};
use geom_core::decision::Escalation;
use geom_core::k_stats::{AttemptEnd, Ended, Pick, checking, choose, read_in_turn};
use geom_core::{
    Band, Certifies, Decide, Indeterminate, Interval, Lit, Margin, NonzeroSign, Point3, Real, Sign,
    SizedPass, Vec3, lit,
};

use super::{ENCLOSURE_PIECES, Traversed, Unwound};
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
        /// How far apart the two edges that a refusal names are.
        Gap,
        /// Where the search for a point goes.
        Search,
        /// Whether a piece of a curved edge is cut again.
        Piece,
        /// Which pair of edges a refusal names.
        Nearer,
        /// Whether a coarser enclosure of the area settles it.
        EnclosureRefine,
    }
}

/// The ledger row of the reader's choices, on which no answer rests
/// (`docs/predicate-dimension-audit.md`).
const CHOICES: &str = "F63";

/// How far, in shares of ε, the pieces of a curved edge are cut before
/// a point beside it is given up: a piece this short that does not stand
/// ε off the point puts the edge within a share of ε of that. A means: it
/// sets how much of the last of the 2ε a curved strip needs is lost.
const FINEST_PIECE: Lit = lit!(1.0 / 64.0);

/// The most pieces a curved edge's span is halved into: past it the count
/// is no longer its `f64`, and a parameter has no more bits to cut.
const MOST_PIECES: u64 = 1 << 52;

/// From how many edges a point is looked for before the area is asked:
/// the area costs less than a loop's worth of points, and reads almost
/// every loop that the first of them do not.
const LOOKED_FIRST: usize = 16;

/// From how many edges a point is looked for in all, and a refusal's two
/// edges are, spread evenly over a loop of more. Each look measures every
/// edge, so a loop that nothing reads costs this many times its edges, and
/// not their square.
const LOOKED: usize = 256;

/// The middle of an edge.
const MIDDLE: Lit = lit!(0.5);

/// The places on an edge that a disc is grown at once neither the points
/// beside the edges nor the area have read the turn, as shares of the
/// edge.
const PLACES: [Lit; 4] = [lit!(0.125), lit!(0.375), lit!(0.625), lit!(0.875)];

/// How often such a disc is grown: each time by half of what its centre
/// still has beyond its radius.
const GROWN: usize = 6;

/// On how many edges it is grown: the ones with the most room beside them.
const GROWN_ON: usize = 16;

/// From how many centres a point is moved on to where it stands farther
/// from every edge, and how often its step is halved there.
const CLIMBS: usize = 4;
/// See [`CLIMBS`].
const HALVED: usize = 24;

/// The chords a curved edge is read as while a point beside another edge
/// is looked for, where its carrier has no closed distance. The point is
/// scratch, so the count is a means.
const SCRATCH_CHORDS: u32 = 16;

/// One edge of a loop as a refusal names it ([`LoopTurnUnread`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopTurnEdge {
    /// An edge of the body the operation is working on.
    Edge(EdgeKey),
    /// The curve that is about to close the loop, which no edge carries
    /// yet.
    Closing,
}

/// **A loop whose turn is not read**: a movement of its points by less
/// than the tolerance could reverse it, or comes near enough to that
/// ([`self`]). It names two edges that such a movement could bring
/// together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopTurnUnread {
    /// The two edges; one edge twice where the loop is that edge alone.
    pub edges: [LoopTurnEdge; 2],
    /// How far apart they stand, against the run's band.
    pub gap: Indeterminate,
    /// Whether some point ε off every edge has the loop round it one way
    /// and the area the other: the loop crosses itself, so no tolerance
    /// accounts for it.
    pub crosses: bool,
}

/// What a refused turn could not decide, as a clause.
pub(crate) const TURN_SUBJECT: &str =
    "which way a loop of a face turns where two of its edges come near each other";

/// The turn's refusal, as a decision on the distance between the two
/// edges it names: a tolerance that much smaller tells them apart.
pub(crate) const TURN_GAP: SizedDecision = SizedDecision {
    lever: "move those two edges clearly apart",
    size: "distance between them",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

impl LoopTurnUnread {
    /// The refusal's sentence, read at `at`: what is undecided, the
    /// distance, and the ending where it is read at a door.
    pub(crate) fn written(
        &self,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> impl core::fmt::Display + '_ {
        let ending = at.map(|at| TURN_GAP.recourse(RefusedArm::Undecided(&self.gap), at));
        core::fmt::from_fn(move |f| {
            write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(&self.gap, TURN_SUBJECT, ending.clone())
            )
        })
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
    pub(crate) curve: Option<Traversed<'a, T>>,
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

/// What an attempt reads.
enum Read {
    Turn(NonzeroSign),
    /// Nothing.
    Unread,
    /// Points' turns that do not agree with each other or with the area.
    Crosses,
}

/// What an attempt that reads no turn says for the refusal.
enum Report {
    /// [`Read::Crosses`].
    Crosses,
    /// The two edges.
    Near([LoopTurnEdge; 2], Indeterminate),
}

/// One attempt of the reader.
enum Attempt<T: Real> {
    /// A point beside the middle of the `.0`th of [`Region::looked`]'s
    /// sides, to its left or its right.
    Beside(usize, NonzeroSign),
    Area,
    /// A point as far from every edge as [`Region::deepest`] finds one.
    Deep(Point3<T>),
    /// The turn that every point found says.
    Points,
    /// Nothing read: the two edges, for the refusal.
    Refusal,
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
        let enclosed = sides.iter().any(|s| {
            s.curve
                .is_some_and(|((c, _), _)| segment_kind(c) == SegmentKind::Enclosed)
        });
        let measured = if enclosed {
            let lane = T::quad_lane().ok_or(Unwound::Uncertified)?;
            Measured::Enclosed(lane, lane.enclosed_sum(&sides, normal)?)
        } else {
            let terms: Vec<_> = sides
                .iter()
                .map(|s| {
                    let term = s.curve.and_then(|(c, fwd)| closed_segment_term(c, fwd));
                    (s.from, s.to, term)
                })
                .collect();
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

    /// The same where one is read by its enclosure, at the first count.
    #[cfg(test)]
    pub(crate) fn enclosure(&self) -> Option<(Interval, Interval)> {
        match &self.measured {
            Measured::Closed(..) => None,
            Measured::Enclosed(_, sum) => sum.at(ENCLOSURE_PIECES[sum.first]),
        }
    }

    /// **The turn** (module docs): `Positive` counterclockwise about the
    /// normal.
    pub(crate) fn turn(&self, band: Band) -> Result<NonzeroSign, LoopTurnUnread> {
        // Scratch: what the points beside the edges leave for the attempts
        // after them.
        let rooms = RefCell::new(Vec::new());
        let mut said = [false; 2];
        let beside = |k| TURNS.map(|to| Attempt::Beside(k, to));
        let looked = self.looked().count();
        let first = looked.min(LOOKED_FIRST);
        let attempts = (0..first)
            .flat_map(beside)
            .chain([Attempt::Area])
            .chain((first..looked).flat_map(beside))
            .chain(
                core::iter::once(())
                    .flat_map(|()| self.deepest(&rooms.borrow()))
                    .map(Attempt::Deep),
            )
            .chain([Attempt::Points, Attempt::Refusal]);
        // Each attempt is a check: every point the loop winds round reads
        // the one turn, so another sign in an attempt can only make it
        // refuse (`crate::side_reader::SIDE` has the argument).
        let read = read_in_turn(LoopTurnRead::Turn, attempts, |attempt| {
            checking(|| {
                let read = match attempt {
                    Attempt::Beside(k, to) => {
                        let mut rooms = rooms.borrow_mut();
                        if k == rooms.len() {
                            rooms.extend(self.looked().nth(k).map(|i| (self.room(i), i)));
                        }
                        self.turn_beside(rooms[k], to, &mut said, band)
                    }
                    Attempt::Deep(q) => self.turn_about(q, &mut said, band),
                    Attempt::Area => self.turn_of_area(band),
                    Attempt::Points => self.turn_said(said, band),
                    Attempt::Refusal => {
                        let (edges, gap) = self.nearest(band);
                        return Ok::<_, core::convert::Infallible>(Err(Ended {
                            ending: AttemptEnd::Undecided(gap),
                            report: Some(Report::Near(edges, gap)),
                        }));
                    }
                };
                Ok(match read {
                    Ok(Read::Turn(turn)) => Ok(turn.into()),
                    Ok(unread) => Err(Ended {
                        ending: AttemptEnd::Unread,
                        report: matches!(unread, Read::Crosses).then_some(Report::Crosses),
                    }),
                    Err(source) => Err(Ended {
                        ending: AttemptEnd::Undecided(source),
                        report: None,
                    }),
                })
            })
        });
        let Ok(read) = read;
        read.map(|sign| {
            sign.nonzero()
                .unwrap_or_else(|| unreachable!("an attempt answers a turn, never zero"))
        })
        .map_err(|unanswered| {
            let (mut crosses, mut near) = (false, None);
            // reader_door: door — the refusal the last attempt states, where none answered
            for (_, report) in unanswered.into_attempts() {
                match report {
                    Some(Report::Crosses) => crosses = true,
                    Some(Report::Near(edges, gap)) => near = Some((edges, gap)),
                    None => {}
                }
            }
            let Some((edges, gap)) = near else {
                unreachable!("the last attempt states the two edges")
            };
            LoopTurnUnread {
                edges,
                // As the record names the escalation.
                gap: Indeterminate {
                    predicate: Some(LoopTurnRead::Turn.key()),
                    ..gap
                },
                crosses,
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

    /// The point of side `i` at `share` of it, and a unit vector to the
    /// left there of the way its curve runs, in the plane.
    fn place(&self, i: usize, share: Lit) -> (Point3<T>, Vec3<T>) {
        let side = &self.sides[i];
        let share = T::lit(share);
        let (at, along) = match side.curve {
            None => {
                let along = side.to - side.from;
                (side.from + along * share, along)
            }
            Some(((carrier, (t0, t1)), _)) => {
                let t = t0 + (t1 - t0) * share;
                (carrier.eval(t), carrier.deriv(t))
            }
        };
        (at, self.normal.cross(along).normalize())
    }

    /// How far `m` stands from `side`, for the choice of a point alone:
    /// closed on a line and a circle, else read off its chords.
    fn scratch_distance(&self, m: Point3<T>, side: &Side<'_, T>) -> T {
        let Some(((carrier, span), _)) = side.curve.filter(|_| !side.is_chord()) else {
            return self.off_chord(m, side.from, side.to);
        };
        if let Some(distance) = carrier.distance_within(m, span) {
            return distance;
        }
        let at = |k: u32| carrier.eval(T::station(span.0, span.1, k, SCRATCH_CHORDS));
        (0..SCRATCH_CHORDS)
            .map(|k| self.off_chord(m, at(k), at(k + 1)))
            .fold(self.flat(side.from, m).norm(), T::min)
    }

    /// How far `m`, a point of side `i` or beside it, stands from the
    /// other sides and from its own ends: scratch.
    fn others(&self, i: usize, m: Point3<T>) -> T {
        let side = &self.sides[i];
        let ends = self
            .flat(side.from, m)
            .norm()
            .min(self.flat(side.to, m).norm());
        self.sides
            .iter()
            .enumerate()
            .filter(|&(k, _)| k != i)
            .map(|(_, other)| self.scratch_distance(m, other))
            .fold(ends, T::min)
    }

    /// The sides that a point is looked for from ([`LOOKED`]).
    fn looked(&self) -> impl Iterator<Item = usize> + use<T> {
        let n = self.sides.len();
        (0..n).step_by(n.div_ceil(LOOKED))
    }

    /// The room beside side `i`'s middle: scratch.
    fn room(&self, i: usize) -> T {
        self.others(i, self.place(i, MIDDLE).0)
    }

    /// **Points as far from every edge as a short search finds them**
    /// (module docs): scratch, on which no answer rests.
    ///
    /// A disc that touches an edge from one side grows until it meets
    /// another. Where `q` is the centre of the one of radius `r`, the
    /// farthest it can grow is past `r` by at least half of what `q`'s
    /// distance from the others has over `r`, since distance changes no
    /// faster than its point moves. So each step of [`GROWN`] stays inside.
    ///
    /// The centres that stand deepest are then moved on, by steps no
    /// longer than they stand deep, so none leaves the piece of the plane
    /// that it is in.
    fn deepest(&self, rooms: &[(T, usize)]) -> Vec<Point3<T>> {
        let depth = |q| {
            let from = |side| self.scratch_distance(q, side);
            self.sides
                .iter()
                .map(from)
                .reduce(T::min)
                .unwrap_or_else(|| unreachable!("a region has a side"))
        };
        let mut roomy = Vec::new();
        for &room in rooms {
            keep_most(&mut roomy, GROWN_ON, room);
        }
        let mut deep = Vec::new();
        for &(_, i) in &roomy {
            for share in PLACES {
                let (at, left) = self.place(i, share);
                for to in TURNS {
                    let centre = |r: T| at + left * (r * to.unit());
                    let r = (0..GROWN).fold(T::zero(), |r, _| {
                        (r + self.others(i, centre(r))) * T::lit(lit!(0.5))
                    });
                    let q = centre(r);
                    if self.scratch_wound(q) {
                        keep_most(&mut deep, CLIMBS, (depth(q), q));
                    }
                }
            }
        }
        let (_, x) = self.place(0, MIDDLE);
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
            .map(|(mut deep, mut q)| {
                let mut step = deep;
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
                        step = step * T::lit(lit!(0.5));
                    }
                }
                q
            })
            .collect()
    }

    /// Whether the loop winds round `q`, off each curved edge's chords:
    /// scratch.
    fn scratch_wound(&self, q: Point3<T>) -> bool {
        let angle = self
            .sides
            .iter()
            .map(|side| match side.curve.filter(|_| !side.is_chord()) {
                None => self.seen(q, side.from, side.to),
                Some(((carrier, span), forward)) => {
                    let at = |k: u32| carrier.eval(T::station(span.0, span.1, k, SCRATCH_CHORDS));
                    let swept = (0..SCRATCH_CHORDS)
                        .map(|k| self.seen(q, at(k), at(k + 1)))
                        .fold(T::zero(), |sum, angle| sum + angle);
                    if forward { swept } else { -swept }
                }
            })
            .fold(T::zero(), |sum, angle| sum + angle);
        more(angle.abs(), T::pi())
    }

    /// **The turn, off a point beside side `i`'s middle** (module docs),
    /// half way across the `room` beside it, to its left or its right.
    fn turn_beside(
        &self,
        (room, i): (T, usize),
        to: NonzeroSign,
        said: &mut [bool; 2],
        band: Band,
    ) -> Result<Read, Indeterminate> {
        let step = room * T::lit(lit!(0.5));
        // The point stands no farther off than the edge that it is beside.
        if !more(step, band.zero_width().at()) {
            return Ok(Read::Unread);
        }
        let (mid, left) = self.place(i, MIDDLE);
        self.turn_about(mid + left * (step * to.unit()), said, band)
    }

    /// The turn off the point `q`: the area vouches for it, or it is only
    /// noted in `said`, by its place in [`TURNS`].
    fn turn_about(
        &self,
        q: Point3<T>,
        said: &mut [bool; 2],
        band: Band,
    ) -> Result<Read, Indeterminate> {
        let Some(turn) = self.beside(q, band)? else {
            return Ok(Read::Unread);
        };
        for (said, _) in said.iter_mut().zip(TURNS).filter(|&(_, t)| t == turn) {
            *said = true;
        }
        Ok(match self.area_past(&[turn], band)? {
            Some(turn) => Read::Turn(turn),
            None => Read::Unread,
        })
    }

    /// **The turn that every point found says** (module docs), where the
    /// area does not deny it.
    fn turn_said(&self, said: [bool; 2], band: Band) -> Result<Read, Indeterminate> {
        let turn = match said {
            [false, false] => return Ok(Read::Unread),
            [true, true] => return Ok(Read::Crosses),
            [true, false] => TURNS[0],
            [false, true] => TURNS[1],
        };
        let disc = band.zero_width().at::<T>().powi(2) * T::lit(lit!(2.0));
        let agrees = match &self.measured {
            &Measured::Closed(area, _) => turn_past(area, disc, &[turn])?,
            Measured::Enclosed(lane, sum) => {
                let disc = lane.lift(disc);
                sum.turn_past(|_| disc, &[turn])?
            }
        };
        Ok(agrees.map_or(Read::Crosses, Read::Turn))
    }

    /// Which way the loop winds round `q`, `None` where some edge does not
    /// stand ε off it or the loop does not wind round it.
    ///
    /// The winding is the sum of the angles the edges are seen under. A
    /// chord is seen under less than half a turn. A piece of a curve no
    /// longer than `L` lies in the ellipse of the points whose distances
    /// to its ends add up to `L` at most, so from a `q` outside that it is
    /// seen under its chord's angle, and stands off `q` by at least half
    /// of what `q`'s two distances have over `L`.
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
            // Piece `i` of `n` equal ones. A cut stands at an exact share of
            // the span, so an enclosure of its parameter is as wide as the
            // span's ends make it however often the edge is cut.
            let at = |i: u64, n: u64| T::station(t0, t1, i, n);
            let mut pieces = vec![((0, 1), carrier.eval(t0), carrier.eval(t1))];
            while let Some(((i, n), a, b)) = pieces.pop() {
                let length = piece_length(carrier, (at(i, n), at(i + 1, n)));
                let ends = self.flat(a, q).norm() + self.flat(b, q).norm();
                let off = (ends - length) * T::lit(lit!(0.5));
                // How finely an edge is cut is a choice: every piece kept
                // is held to ε below, one kept short of it among them.
                let positive = |x: T| {
                    choose(LoopTurnRead::Piece, Margin::sign_of(x), CHOICES) == Pick::Positive
                };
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
        let winds = |angle: T| {
            decide(
                LoopTurnRead::Winding,
                Margin::sign_of(angle - T::pi()),
                Band::enclosure_sign(),
            )
            .map(|sign| sign == Sign::Positive)
            .map_err(Escalation::erased)
        };
        Ok(if winds(angle)? {
            Some(NonzeroSign::Positive)
        } else if winds(-angle)? {
            Some(NonzeroSign::Negative)
        } else {
            None
        })
    }

    /// The one of `turns` whose signed area is past twice what a movement
    /// by less than ε can change it by (module docs).
    fn area_past(
        &self,
        turns: &[NonzeroSign],
        band: Band,
    ) -> Result<Option<NonzeroSign>, Indeterminate> {
        match &self.measured {
            &Measured::Closed(area, length) => {
                turn_past(area, moved_area(length, self.dropped, band), turns)
            }
            Measured::Enclosed(_, sum) => {
                sum.turn_past(|length| moved_area(length, self.dropped, band), turns)
            }
        }
    }

    /// **The turn, off the area** (module docs).
    fn turn_of_area(&self, band: Band) -> Result<Read, Indeterminate> {
        Ok(self
            .area_past(&TURNS, band)?
            .map_or(Read::Unread, Read::Turn))
    }

    /// How far apart a closed edge's own two sides stand, for a refusal:
    /// the farthest a point of it has the chords not next to it.
    fn breadth(&self, side: &Side<'_, T>) -> T {
        let Some(((carrier, span), _)) = side.curve else {
            return self.flat(side.from, side.to).norm();
        };
        let at = |k: u32| carrier.eval(T::station(span.0, span.1, k, SCRATCH_CHORDS));
        (0..SCRATCH_CHORDS)
            .map(|k| {
                let p = at(k);
                (2..SCRATCH_CHORDS - 2)
                    .map(|far| (k + far) % SCRATCH_CHORDS)
                    .map(|far| self.off_chord(p, at(far), at(far + 1)))
                    .reduce(T::min)
                    .unwrap_or_else(|| unreachable!("the count of chords is a constant past 4"))
            })
            .fold(T::zero(), T::max)
    }

    /// **The two edges a refusal names**: of two that share no corner the
    /// nearest, read from the middle of each that is looked from, else the two that stand
    /// farthest apart there, since edges that share a corner always come
    /// together.
    fn nearest(&self, band: Band) -> ([LoopTurnEdge; 2], Indeterminate) {
        let before = |a: T, b: T| {
            choose(LoopTurnRead::Nearer, Margin::sign_of(b - a), CHOICES) == Pick::Positive
        };
        let n = self.sides.len();
        let mut apart: Option<(usize, usize, T)> = None;
        let mut meeting: Option<(usize, usize, T)> = None;
        for i in self.looked() {
            let (mid, _) = self.place(i, MIDDLE);
            let mut near: Option<(usize, T)> = None;
            for k in (0..n).filter(|&k| k != i) {
                let d = self.scratch_distance(mid, &self.sides[k]);
                if near.is_none_or(|(_, least)| before(d, least)) {
                    near = Some((k, d));
                }
            }
            let Some((k, d)) = near else {
                continue;
            };
            if (i + 1) % n == k || (k + 1) % n == i {
                if meeting.is_none_or(|(_, _, most)| before(most, d)) {
                    meeting = Some((i, k, d));
                }
            } else if apart.is_none_or(|(_, _, least)| before(d, least)) {
                apart = Some((i, k, d));
            }
        }
        let (i, k, gap) = apart
            .or(meeting)
            .unwrap_or_else(|| (0, 0, self.breadth(&self.sides[0])));
        let Err(gap) = gap_reading(gap, band);
        ([self.sides[i].name, self.sides[k].name], gap)
    }
}

/// Whether `a` is more than `b`, for a choice that no answer rests on.
fn more<T: Decide>(a: T, b: T) -> bool {
    choose(LoopTurnRead::Search, Margin::sign_of(a - b), CHOICES) == Pick::Positive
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
fn piece_length<T: AtRestPolicy>(carrier: &Curve3<T>, (a, b): (T, T)) -> T {
    match carrier {
        Curve3::Nurbs(_) | Curve3::Periodic(_) => geom::carrier_speed::length_hi(carrier, a, b),
        _ => geom::carrier_speed::speed_between(carrier, a, b)
            .1
            .to_meters((b - a).abs()),
    }
}

/// [`piece_length`], for a row.
#[cfg(test)]
pub(crate) fn piece_length_of(carrier: &Curve3<f64>, span: (f64, f64)) -> f64 {
    piece_length(carrier, span)
}

/// The distance `gap` between a refusal's two edges, as the reading that
/// refuses: in band, or decided and rejected.
fn gap_reading<T: Decide>(gap: T, band: Band) -> Result<core::convert::Infallible, Indeterminate> {
    let decided = geom_core::k_stats::decide_reported(LoopTurnRead::Gap, Margin::of(gap), band)
        .map_err(Escalation::erased)?;
    let passes = match decided.sign {
        Sign::Positive => geom_core::SizedPass::Zero,
        Sign::Zero | Sign::Negative => geom_core::SizedPass::Positive,
    };
    Err(geom_core::k_stats::gate_rejection(LoopTurnRead::Gap, decided, band, passes).erased())
}

impl<T: Real> Side<'_, T> {
    /// Whether the side is its chord.
    fn is_chord(&self) -> bool {
        self.curve
            .is_none_or(|((carrier, _), _)| matches!(carrier, Curve3::Line(_)))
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
/// [`ENCLOSURE_PIECES`]' counts in turn.
pub(crate) struct EnclosedSum {
    sides: Vec<(Point3<Interval>, Point3<Interval>, Option<SegmentQ>)>,
    normal: Vec3<Interval>,
    /// The first count at which every edge has a term.
    first: usize,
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
        let edge = |((c, span), fwd): Traversed<'_, T>| {
            let (carrier, span) = lane.lift_traversed(c, span);
            SegmentQ::of((&carrier, span), fwd).ok_or(Unwound::Uncertified)
        };
        let mut sum = Self {
            sides: sides
                .iter()
                .map(|s| Ok((point(s.from), point(s.to), s.curve.map(edge).transpose()?)))
                .collect::<Result<_, Unwound>>()?,
            normal: Vec3::new(
                lane.lift(normal.x),
                lane.lift(normal.y),
                lane.lift(normal.z),
            ),
            first: 0,
        };
        sum.first = (0..ENCLOSURE_PIECES.len())
            .find(|&k| sum.at(ENCLOSURE_PIECES[k]).is_some())
            .ok_or(Unwound::Uncertified)?;
        Ok(sum)
    }

    /// The area and length at `pieces`, `None` where an edge has no term
    /// there.
    fn at(&self, pieces: usize) -> Option<(Interval, Interval)> {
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
        for &pieces in &ENCLOSURE_PIECES[self.first..] {
            let Some((area, length)) = self.at(pieces) else {
                continue;
            };
            let past = past(length);
            for &turn in turns {
                let margin = excess(area, turn, past);
                if choose(LoopTurnRead::EnclosureRefine, margin, CHOICES) == Pick::Positive {
                    return turn_past(area, past, &[turn]);
                }
            }
            finest = Some((area, past));
        }
        let Some((area, past)) = finest else {
            unreachable!("every edge has a term at the first count kept")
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

/// A side as its area is summed: its start, its end and its curved term
/// (its bulge and length), `None` for a chord.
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
