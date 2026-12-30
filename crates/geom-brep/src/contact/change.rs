//! **Where the way two faces meet changes along an edge** (C7, "A crease
//! changes sign at a vertex"): each place where a convex crease turns
//! concave, or the other way, and the two faces' normals there.
//!
//! The dihedral's sine is zero at such a place whether the faces lie flat
//! there, fold back on each other, or one of them has no normal. Each
//! stretch beside the place is by itself a crease that closes toward its
//! end, so the three are told apart by the faces' normals at the place: on
//! the whole edge ([`crate::WedgeWalk::each_change`]), or at the end of a
//! piece that was cut there ([`crate::WedgeWalk::stands_at`]).
//!
//! A change lies between two pieces of the cover ([`super::explore`])
//! that are decided crossings of opposite sign, and nothing decided a
//! crossing between them. Its place is where the sine, a polynomial on
//! the row's knot span, passes through zero there: bisected to a dyadic
//! part of the span ([`ChangePlace`]), and then stepped once by Newton's
//! rule at the scalar ([`place_at`]), whose derivative is the root's own.
//! A dip within the band that comes back to the sign it left is no change.
//!
//! **No piece that the cover leaves undecided is passed over**: a stretch
//! that may hold more changes than the crossings beside it say is halved
//! until they are found, or nothing in it is past the band or longer than
//! it, and is a turn that is not told where no halving tells ([`told`]).
//!
//! Where the changes are, and how the faces stand there, is a selection
//! (`geom-core` README, DL5.3): it is read on the value channel, so a dual
//! has its base's, and only the place is formed at the build's scalar.

use geom::{Curve3, Surface};
use geom_core::k_stats::Magnitude;
use geom_core::{Band, Decide, Escalation, Indeterminate, Margin, NonzeroSign, Real, Vec3};

use crate::EdgeEnd;
use crate::dihedral::decide_magnitude;

use super::{
    Along, BVec, Bern, ContactArms, ContactRead, DEPTH, Directions, END_DEPTH, EdgeSpans,
    HeldImage, Piece, PieceRead, PosedRow, RowSpans, bvec_minus, bvec_times, classify, explore,
    norm_bounds, row_pieces, spans_whole, touch,
};

/// How many times a bracket is halved: a place within `2^-52` of its knot
/// span, which the Newton step then squares.
// work-bound: unspendable — it always runs in full: the stored place is one Newton step from the part reached
const HALVINGS: u32 = 52;

/// How far the Newton step moves a place, in its first cut, that is a zero
/// of the sine: a halved bracket is there to some `2^-52`, so more is a
/// sine that is not zero there, or too flat to say where it is. A sign that
/// jumps between two knots a few ε apart may have a zero of its next
/// stretch's polynomial that near before that stretch, which is no place
/// on the edge.
const SETTLED: f64 = 1.0 / (1_u64 << 32) as f64;

/// How short a piece that is not decided is halved to, as a part of the stretch
/// it is in, where a half says only nearer where ([`halving_may_tell`]). The
/// coefficients are then within some 1e-4 of the sine's own values there, by
/// its size over the stretch.
const AMBIGUOUS: f64 = 1.0 / 64.0;

/// How many pieces are read, over the whole edge, to find the changes that
/// undecided ones hide ([`told`]). A round reads a few at each place where the
/// sine is zero or enters the band, and there are at most [`END_DEPTH`] rounds.
// work-bound: cap — the turn is not told, as `ContactRead::Crossing` unread
const HIDDEN_READS: usize = 1 << 10;

/// One face's normal at a change.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NormalThere<T: Real> {
    /// The face's own chart normal, unit, where `run` is off zero.
    pub(crate) normal: Vec3<T>,
    /// How far a spline chart would leave the edge from there, square to it,
    /// at its rate there over its whole width, in metres: zero where the
    /// chart has no normal. `None` for an analytic face, whose normal its own
    /// form gives.
    pub(crate) run: Option<T>,
}

/// **Where a change is on its cover**: the first cut it lies in, and the
/// part `num / 2^HALVINGS` of that cut its sine changes sign at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChangePlace {
    cut: u32,
    num: u64,
}

/// One place where a crease changes sign along an edge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChangeThere<T: Real> {
    /// Where it is.
    pub(crate) place: ChangePlace,
    /// The crossing's sign past the place, the way the carrier runs, in
    /// the faces' chart normals: before it, the other.
    pub(crate) past: NonzeroSign,
    /// The two faces there, the plus face first.
    pub(crate) faces: [NormalThere<T>; 2],
    /// The end of the edge it is closer to than a class is read
    /// ([`DEPTH`]).
    pub(crate) beside: Option<EdgeEnd>,
}

/// **Which way the faces cross beside an end of the edge**: the crossing of
/// the piece nearest that end that decides one, in the faces' chart normals
/// and the carrier's direction. What lies within the band of the end along
/// the edge is the vertex's ([`near_end`]), so a piece no farther than that
/// is passed over, and a change as near. `None` as [`changes_over`];
/// `Some(None)` where no piece decides, and where the crease may turn between
/// the end and the piece that does.
pub(crate) fn crossing_beside<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    end: EdgeEnd,
    band: Band,
) -> Option<Option<NonzeroSign>> {
    let Ok(turns) = turns_along(faces, carrier, span, arms, band)? else {
        return Some(None);
    };
    // Whether what reaches `t` away from the end is the vertex's.
    let passed = |t: T| near_end(carrier, span, t, end, band);
    let decides = |(k, Asked { piece, got, .. }): (usize, &Asked<T>)| {
        let sign = got.crossing()?;
        let far = piece.param(match end {
            EdgeEnd::Start => piece.num + 1,
            EdgeEnd::Finish => piece.num,
        });
        (!passed(far)).then_some((k, sign))
    };
    let mut pieces = turns.pieces.iter().enumerate();
    let nearest = match end {
        EdgeEnd::Start => pieces.find_map(decides),
        EdgeEnd::Finish => pieces.rev().find_map(decides),
    };
    let turned = |k: usize| {
        turns.found.iter().any(|turn| match end {
            EdgeEnd::Start => turn.between.1 <= k && !passed(turn.stretch.1),
            EdgeEnd::Finish => turn.between.0 >= k && !passed(turn.stretch.0),
        })
    };
    Some(nearest.and_then(|(k, sign)| (!turned(k)).then_some(sign)))
}

/// **The two faces at an end of the edge**, the plus face first, read off
/// the directions of the cut that reaches it; `None` as [`changes_over`],
/// and where no cut reads there.
///
/// # Errors
///
/// The cover's own escalation.
pub(crate) fn faces_at_end<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    end: EdgeEnd,
    band: Band,
) -> Option<Result<[NormalThere<T>; 2], Indeterminate>> {
    let cover = match row_pieces(faces, carrier, span, band)? {
        Ok(cover) => cover,
        Err(cause) => return Some(Err(cause)),
    };
    let read = cover.iter().filter(|cut| cut.open.is_none());
    let (cut, x) = match end {
        EdgeEnd::Start => (read.min_by_key(|cut| cut.origin)?, T::zero()),
        EdgeEnd::Finish => (read.max_by_key(|cut| cut.origin)?, T::one()),
    };
    Some(Ok(cut.directions.as_deref()?.at(x)))
}

fn vec_at<T: Real>(v: &BVec<T>, x: T) -> Vec3<T> {
    Vec3::new(v[0].at(x), v[1].at(x), v[2].at(x))
}

/// **Every change of a crease's sign along an edge** beside a spline
/// face, in the carrier's order, each with its own answer; `None` where the
/// edge is no row of the faces' charts ([`row_pieces`]), and between two
/// analytic faces.
///
/// # Errors
///
/// The cover's own escalation; and of one change, one with no margin where
/// it has no single place (the sine jumps between two pieces, or passes
/// through zero too flat for its slope to say where), or where a stretch may
/// hide it ([`told`]).
pub(crate) fn changes_over<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<crate::EachChange<ChangeThere<T>, Indeterminate>> {
    let read = turns_along(faces, carrier, span, arms, band)?;
    Some(read.map(|turns| turns.found.into_iter().map(|turn| turn.answer).collect()))
}

/// What is read of an edge in metres, between two of its parameters.
#[derive(Clone, Copy)]
struct Edge<'a, T: Real> {
    /// The edge's own curve, for its length.
    along: &'a EdgeSpans<'a, T>,
    /// How far the narrower of its faces goes from it, at most, of those that
    /// say ([`reach_over`]).
    narrower: &'a dyn Fn((T, T)) -> Option<T>,
}

impl<T: Decide> Edge<'_, T> {
    /// Whether the edge from `from` to `to` is decided to be within the band.
    fn within(&self, (from, to): (T, T), band: Band) -> bool {
        matches!(self.along.place(from, to, band), Ok(geom_core::Sign::Zero))
    }
}

/// An edge's cover, each piece read, and its changes by them.
struct Turns<T: Real> {
    pieces: Vec<Asked<T>>,
    found: Vec<Turn<T>>,
}

/// A piece as read, with what its coefficients say, asked once.
struct Asked<T: Real> {
    piece: Piece<T>,
    got: PieceRead,
    signs: Signs,
}

/// One change of a crease's sign, or a stretch that may hide some.
struct Turn<T: Real> {
    /// The last piece before it and the first after it that decide a side, by
    /// place, or the edge's last piece on a side where none does.
    between: (usize, usize),
    /// Where it lies, in the carrier's parameter.
    stretch: (T, T),
    answer: Result<ChangeThere<T>, Indeterminate>,
}

/// What [`changes_over`] and [`crossing_beside`] read, `None` as the first.
///
/// # Errors
///
/// The cover's own escalation.
fn turns_along<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Turns<T>, Indeterminate>> {
    if super::conic_reaches([faces[0].0, faces[1].0], carrier) {
        return None;
    }
    let cover = row_pieces(faces, carrier, span, band)?;
    let along = EdgeSpans::of(carrier, span)?;
    let narrower = |stretch| {
        let reach = faces.map(|face| reach_over(face, span, stretch, band));
        reach.into_iter().flatten().reduce(T::min)
    };
    let edge = Edge {
        along: &along,
        narrower: &narrower,
    };
    Some(cover.map(|cover| turns_of(cover, edge, arms, band)))
}

fn turns_of<T: Decide>(
    first: Vec<Piece<T>>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Turns<T> {
    let unread = || crate::dihedral_side::unread(ContactRead::Crossing, band);
    let first_cuts = first.clone();
    let read = explore(first, arms, None, END_DEPTH, band).into_iter();
    let read = read.map(|piece| asked(piece, edge, arms, band)).collect();
    let (pieces, untold) = told(read, edge, arms, band);
    let mut turns = Turns {
        pieces,
        found: Vec::new(),
    };
    let crossings = turns.pieces.iter().enumerate();
    let crossings = crossings.filter_map(|(k, read)| read.got.crossing().map(|sign| (k, sign)));
    let mut sides = vec![None];
    sides.extend(crossings.map(Some));
    sides.push(None);
    let last = turns.pieces.len().saturating_sub(1);
    for w in sides.windows(2) {
        let between = (w[0].map_or(0, |(i, _)| i), w[1].map_or(last, |(j, _)| j));
        let read = &turns.pieces;
        let hidden = |h: &&Hiding| between.0 <= h.from && h.to <= between.1;
        if let Some(hidden) = untold.iter().find(hidden) {
            let stretch = hidden.stretch(read);
            turns.push(edge, between, stretch, Err(unread()), band);
            continue;
        }
        let (Some((i, before)), Some((j, past))) = (w[0], w[1]) else {
            continue;
        };
        if before == past {
            continue;
        }
        let leans = |k: usize, sign: NonzeroSign| {
            let leans = &read[k].signs.leans;
            leans.contains(&Some(Lean::One(sign)))
        };
        // From the last piece that leans the one way to the first after it
        // that leans the other: a flat stretch beside them is no change.
        let from = (i..=j).rev().find(|&k| leans(k, before)).unwrap_or(i);
        let to = (from..=j).find(|&k| leans(k, past)).unwrap_or(j);
        let starts = |k: usize| (read[k].piece.key(), read[k].piece.param(read[k].piece.num));
        let ends = |k: usize| {
            let piece = &read[k].piece;
            (piece.end_key(), piece.param(piece.num + 1))
        };
        let start = if from == i { ends(i) } else { starts(from) };
        let end = if to == j { starts(j) } else { ends(to) };
        let (stretch, answer) = match place(&first_cuts, (start.0, end.0), before, past) {
            None => ((start.1, end.1), Err(unread())),
            Some(change) => {
                let Some(cut) = (first_cuts.iter()).find(|cut| cut.origin == change.place.cut)
                else {
                    unreachable!("a place is in one of the first cuts")
                };
                let t = cut.map.at(share(change.place.num));
                ((t, t), Ok(change))
            }
        };
        turns.push(edge, between, stretch, answer, band);
    }
    turns
}

impl<T: Decide> Turns<T> {
    /// The next turn along the edge.
    ///
    /// Two changes decided to be within the band of each other are none: the
    /// crease is back on its side before it has run past the band. A change
    /// within the band of a turn that is not told is no more told than that
    /// one, which may be the change that takes it back, so the two are one
    /// turn that is not told. One farther from it, or from another change with
    /// such a turn between them, keeps its answer.
    fn push(
        &mut self,
        edge: Edge<'_, T>,
        between: (usize, usize),
        stretch: (T, T),
        answer: Result<ChangeThere<T>, Indeterminate>,
        band: Band,
    ) {
        let near = |last: &mut Turn<T>| edge.within((last.stretch.1, stretch.0), band);
        let Some(last) = self.found.pop_if(near) else {
            self.found.push(Turn {
                between,
                stretch,
                answer,
            });
            return;
        };
        // What is decided between the two is within the band as well.
        for read in &mut self.pieces[last.between.1..=between.0] {
            if read.got.crossing().is_some() {
                read.got = PieceRead::Touching;
            }
        }
        if let Some(cause) = last.answer.err().or(answer.err()) {
            self.found.push(Turn {
                between: (last.between.0, between.1),
                stretch: (last.stretch.0, stretch.1),
                answer: Err(cause),
            });
        }
    }
}

/// **`read` with every change along it between two of its crossings**, or a
/// stretch that may hide one: the pieces, and each such stretch, in their
/// order. [`crate::WedgeWalk::changes`] states what is a change and what may
/// be left unread.
///
/// What may be hidden is counted by [`hiding`]. The stretch is let go where it
/// is decided to be within the band by its length along the edge, or where the
/// sine goes one way over it and has its crossings' signs at both of its ends
/// ([`stands_as`], [`goes_one_way`]). Otherwise the pieces of it that may tell
/// are halved ([`halving_may_tell`]), and what lies between the crossings then
/// found is read in the same way. The coefficients choose what is halved and
/// what is not told: a change is still between two decided crossings.
fn told<T: Decide>(
    read: Vec<Asked<T>>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> (Vec<Asked<T>>, Vec<Hiding>) {
    let mut told = Told {
        edge,
        arms,
        band,
        left: HIDDEN_READS,
        pieces: Vec::with_capacity(read.len()),
        untold: Vec::new(),
    };
    told.read(None, read, None);
    (told.pieces, told.untold)
}

/// [`told`], as far as it has come.
struct Told<'a, T: Real> {
    edge: Edge<'a, T>,
    arms: ContactArms<'a, T>,
    band: Band,
    /// How many of [`HIDDEN_READS`] are left.
    left: usize,
    pieces: Vec<Asked<T>>,
    untold: Vec<Hiding>,
}

/// A decided crossing beside a run of pieces that are none.
#[derive(Clone, Copy)]
struct Side {
    sign: NonzeroSign,
    /// The cut that its piece is in.
    cut: u32,
}

impl<T: Decide> Told<'_, T> {
    /// The pieces `read`, past the crossing `before` or from the edge's start,
    /// up to the crossing `past` or to the edge's end.
    fn read(&mut self, mut before: Option<Side>, read: Vec<Asked<T>>, past: Option<Side>) {
        let mut between = Vec::new();
        for asked in read {
            if let Some(sign) = asked.got.crossing() {
                let cut = asked.piece.origin;
                let side = Some(Side { sign, cut });
                self.between(before, core::mem::take(&mut between), side);
                self.pieces.push(asked);
                before = side;
            } else {
                between.push(asked);
            }
        }
        self.between(before, between, past);
    }

    /// [`Self::read`] of pieces none of which is a crossing.
    fn between(&mut self, before: Option<Side>, between: Vec<Asked<T>>, past: Option<Side>) {
        let hidden = hiding(before.map(|s| s.sign), &between, past.map(|s| s.sign));
        let hidden = hidden.filter(|hidden| !self.lets_go(before, &between, past, hidden));
        let Some(Hiding { from, to }) = hidden else {
            self.pieces.extend(between);
            return;
        };
        let stretch = &between[from..=to];
        let least = extent(stretch) * AMBIGUOUS;
        let halved: Vec<bool> = (between.iter().enumerate())
            .map(|(k, asked)| (from..=to).contains(&k) && halving_may_tell(asked, least))
            .collect();
        let reads = 2 * halved.iter().filter(|&&halved| halved).count();
        if reads == 0 || reads > self.left {
            let start = self.pieces.len();
            self.untold.push(Hiding {
                from: start + from,
                to: start + to,
            });
            self.pieces.extend(between);
            return;
        }
        self.left -= reads;
        let mut finer = Vec::with_capacity(between.len() + reads / 2);
        for (whole, halved) in between.into_iter().zip(halved) {
            match whole.got {
                PieceRead::Undecided(cause) if halved => {
                    let halves = whole
                        .piece
                        .halves(whole.piece.asks && cause.margin.is_invalid());
                    finer.extend(halves.map(|half| {
                        let got = aside(&half, self.arms, self.band);
                        asked((half, got), self.edge, self.arms, self.band)
                    }));
                }
                _ => finer.push(whole),
            }
        }
        self.read(before, finer, past);
    }

    /// Whether nothing past the band is hidden in the stretch `hidden` of
    /// `between` ([`told`]).
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: a stretch's length is asked for whether it is read on"
    )]
    fn lets_go(
        &self,
        before: Option<Side>,
        between: &[Asked<T>],
        past: Option<Side>,
        hidden: &Hiding,
    ) -> bool {
        let stretch = hidden.stretch(between);
        let short = geom_core::k_stats::sealed(|| self.edge.within(stretch, self.band));
        short.dropped_under("F86")
            || before.zip(past).is_some_and(|sides| {
                stands_as(sides, between, hidden)
                    && goes_one_way(&between[hidden.from..=hidden.to], self.band)
            })
    }
}

/// Whether the sine has the crossings' signs at the two ends of `hidden`, or
/// none past the band. Between two pieces of one cut it is the one value, and
/// what lies from there to the crossing hides no change ([`hiding`]). Between
/// two cuts it may jump, so there the stretch's own value is asked.
fn stands_as<T: Real>(
    (before, past): (Side, Side),
    between: &[Asked<T>],
    &Hiding { from, to }: &Hiding,
) -> bool {
    let cut = |k: usize| between[k].piece.origin;
    let cut_before = from.checked_sub(1).map_or(before.cut, cut);
    let cut_past = if to + 1 < between.len() {
        cut(to + 1)
    } else {
        past.cut
    };
    let holds = |lean: Option<&Option<Lean>>, side: Side| {
        matches!(lean, Some(None)) || lean == Some(&Some(Lean::One(side.sign)))
    };
    (cut_before == cut(from) || holds(between[from].signs.leans.first(), before))
        && (cut_past == cut(to) || holds(between[to].signs.leans.last(), past))
}

/// Whether the sine is decided to go one way over all of `pieces`, abutting in
/// one cut: it changes sign there once at most, so where it has the signs of
/// two crossings at its ends ([`stands_as`]) it changes as they say. A change
/// of a box is told so, where many of its coefficients may have either sign.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a slope is asked only for whether its stretch is read on"
)]
fn goes_one_way<T: Decide>(pieces: &[Asked<T>], band: Band) -> bool {
    let (Some(first), Some(last)) = (pieces.first(), pieces.last()) else {
        return false;
    };
    let (first, last) = (&first.piece, &last.piece);
    let mut cuts = pieces.iter().map(|asked| &asked.piece);
    if !cuts.all(|piece| piece.origin == first.origin && piece.open.is_none()) {
        return false;
    }
    let Some(directions) = first.directions.as_deref() else {
        return false;
    };
    let part = |num: u64, depth: u8| T::integer(num) / T::integer(1_u64 << depth);
    let (from, to) = (part(first.num, first.depth), part(last.num + 1, last.depth));
    // A mean of the two, so that a box is no wider at each level.
    let split = |form: &Bern<T>, x: T| form.split_by(|a, b| a * (T::one() - x) + b * x);
    let (to_end, _) = split(&directions.sine.derivative(), to);
    let (_, slope) = split(&to_end, from / to);
    let mut ways = slope.0.iter().map(|&way| {
        geom_core::k_stats::sealed(|| {
            crate::dihedral::decide(ContactRead::Crossing, Margin::of(way), band)
        })
        .dropped_under("F86")
        .ok()
        .filter(|&way| way != geom_core::Sign::Zero)
    });
    let Some(Some(way)) = ways.next() else {
        return false;
    };
    ways.all(|other| other == Some(way))
}

/// `piece` as read, with its [`signs_past`]. One that is a crossing by its
/// lean, whole or one order down at an end of the edge, and parts from the
/// other face by no more than the band is within the band: rounding leans a
/// wall that is a rounding wide.
fn asked<T: Decide>(
    (piece, got): (Piece<T>, PieceRead),
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Asked<T> {
    let signs = if matches!(got, PieceRead::Touching) {
        Signs::default()
    } else {
        signs_past(&piece, edge, arms, band)
    };
    let within = signs.leans.iter().all(Option::is_none);
    let got = match got {
        got if within && got.crossing().is_some() => PieceRead::Touching,
        got => got,
    };
    Asked { piece, got, signs }
}

/// `piece`'s class, read aside.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the piece is explored aside, as the cover's own are"
)]
fn aside<T: Decide>(piece: &Piece<T>, arms: ContactArms<'_, T>, band: Band) -> PieceRead {
    geom_core::k_stats::sealed(|| classify(piece, arms, None, band)).dropped_under("F86")
}

/// **A stretch that may hide a change** ([`told`]): the pieces from one place
/// of a run to another.
struct Hiding {
    from: usize,
    to: usize,
}

impl Hiding {
    /// The carrier's parameters it runs between, over the pieces `read`.
    fn stretch<T: Decide>(&self, read: &[Asked<T>]) -> (T, T) {
        let (first, last) = (&read[self.from].piece, &read[self.to].piece);
        (first.param(first.num), last.param(last.num + 1))
    }
}

/// How long `pieces` are together, in cuts.
fn extent<T: Real>(pieces: &[Asked<T>]) -> f64 {
    pieces.iter().map(|asked| share_of(&asked.piece)).sum()
}

/// **What the pieces between two crossings may hide**, or between one and an
/// end of the edge, which has no side: `None` where the sine changes sign past
/// the band there no more often than the two sides say.
///
/// A polynomial changes sign no more often than its Bernstein coefficients do.
/// So of the signs in their order, `before`, the coefficients' and `past`,
/// each place where one differs from the last is a change that the sine may
/// have, and it has no other. Two sides that differ say one change, and any
/// other two none. Where there are more, all that is hidden lies from the
/// first of them to the last, and beside an end of the edge as far as that
/// end.
fn hiding<T: Real>(
    before: Option<NonzeroSign>,
    between: &[Asked<T>],
    past: Option<NonzeroSign>,
) -> Option<Hiding> {
    let turns = turns_at_most(before, between, past);
    let said = usize::from(
        before
            .zip(past)
            .is_some_and(|(before, past)| before != past),
    );
    if turns.len() <= said {
        return None;
    }
    Some(Hiding {
        from: before.and(turns.first().copied()).unwrap_or(0),
        to: (past.and(turns.last().copied())).unwrap_or(between.len() - 1),
    })
}

/// The piece of `between` at each place where one of `before`, its
/// coefficients' signs and `past` differs from the last: one that may have
/// either sign always does. A place between two pieces is the later one's, and
/// the last piece's before `past`.
fn turns_at_most<T: Real>(
    before: Option<NonzeroSign>,
    between: &[Asked<T>],
    past: Option<NonzeroSign>,
) -> Vec<usize> {
    let mut turns = Vec::new();
    let mut last = before.map(Lean::One);
    for (k, asked) in between.iter().enumerate() {
        let again = k
            .checked_sub(1)
            .is_some_and(|j| shares_either(&between[j], asked));
        for &lean in asked.signs.leans.iter().skip(usize::from(again)).flatten() {
            if last.is_some_and(|last| last != lean || lean == Lean::Either) {
                turns.push(k);
            }
            last = Some(lean.after(last));
        }
    }
    if let (Some(last), Some(past)) = (last, past)
        && last != Lean::One(past)
        && !between.is_empty()
    {
        turns.push(between.len() - 1);
    }
    turns
}

/// Whether `asked` starts with the coefficient that `last` ends with, the
/// sine's one value between two pieces of a cut, and that may have either
/// sign.
fn shares_either<T: Real>(last: &Asked<T>, asked: &Asked<T>) -> bool {
    let either = Some(&Some(Lean::Either));
    last.piece.origin == asked.piece.origin
        && last.signs.leans.last() == either
        && asked.signs.leans.first() == either
}

/// Which way a coefficient that may pass the band leans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lean {
    One(NonzeroSign),
    /// Its enclosure reaches past the band to both sides, or has no sign.
    Either,
}

impl Lean {
    /// The sign taken for it past `last`: the other, where it may have either.
    fn after(self, last: Option<Self>) -> Self {
        match (self, last) {
            (Self::Either, Some(Self::One(last))) => Self::One(last.flip()),
            _ => self,
        }
    }
}

/// What a piece's coefficients say ([`signs_past`]).
#[derive(Default)]
struct Signs {
    /// Of each in the edge's order, the side on which it may pass the band;
    /// `None` where it is decided to be within it.
    leans: Vec<Option<Lean>>,
    /// Whether one is undecided against the band, or may have either sign.
    vague: bool,
    /// Whether every one may have either sign, and the narrower wall has a
    /// width decided to be within the band at an end of the piece: it comes to
    /// a point there, so the rounding of a lean is as large as any lean.
    narrows: bool,
}

/// **Which of a piece's coefficients may pass the band, and to which side.**
///
/// A coefficient is within the band where one of two lengths of it is decided
/// to be: its lean, levered as the piece's touch is, or how far a lean of its
/// size parts the faces over the narrower one's width there ([`reach_over`],
/// where it reads one). Anything else may pass it. Each is read at the most
/// that the piece's norms take the coefficient to. Beside a wall's point the
/// second tells rounding from a turn: the wall is a rounding wide there, so it
/// leans any way, and parts from the other by nothing.
///
/// A piece with no direction to read a sine between may have any sign more
/// than once, and parts the faces by the narrower one's width at most. A piece that the edge may not hold ([`Piece::open`]) is asked as
/// the others are: whichever of a cut's readings the edge holds, its signs are
/// among those met.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a coefficient is asked only for whether its piece is halved"
)]
fn signs_past<T: Decide>(
    piece: &Piece<T>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Signs {
    use geom_core::k_stats::sealed;
    let narrower = |from: u64, to: u64| (edge.narrower)((piece.param(from), piece.param(to)));
    let parted = |by: T| {
        let read = sealed(|| decide_magnitude(ContactRead::ChangePast, Margin::of(by), band));
        read.dropped_under("F86").map_err(Escalation::erased)
    };
    let within = |by: Option<T>| matches!(by.map(parted), Some(Ok(Magnitude::Zero)));
    let (start, end) = (piece.num, piece.num + 1);
    let comes_to_a_point = || within(narrower(start, start)) || within(narrower(end, end));
    let Ok(norms) = norm_bounds(piece) else {
        if within(narrower(start, end)) {
            return Signs::default();
        }
        return Signs {
            leans: vec![Some(Lean::Either); 2],
            vague: true,
            narrows: comes_to_a_point(),
        };
    };
    let width = core::cell::LazyCell::new(|| narrower(start, end));
    let mut vague = false;
    // Whether a coefficient may pass the band on the side where it is `c`.
    let mut passes = |c: T| {
        let most = norms.magnitude(c.max(T::zero()));
        let lean = sealed(|| touch(most, None, arms.touching, band)).dropped_under("F86");
        if matches!(lean, Ok(Magnitude::Zero)) {
            return false;
        }
        let parts = width.map(|width| parted(most.min(T::one()) * width));
        // A lean's size is no more than one, though its norms may not say so.
        if matches!(parts, Some(Ok(Magnitude::Zero))) || within(*width) {
            return false;
        }
        vague |= lean.is_err() || parts.is_some_and(|parts| parts.is_err());
        true
    };
    let leans = piece.sine.0.iter().map(|&c| match (passes(c), passes(-c)) {
        (false, false) => None,
        (true, false) => Some(Lean::One(NonzeroSign::Positive)),
        (false, true) => Some(Lean::One(NonzeroSign::Negative)),
        (true, true) => Some(Lean::Either),
    });
    let leans: Vec<_> = leans.collect();
    let vague = vague || leans.contains(&Some(Lean::Either));
    let narrows = leans.iter().all(|&lean| lean == Some(Lean::Either)) && comes_to_a_point();
    Signs {
        leans,
        vague,
        narrows,
    }
}

/// Whether a piece is halved: it is undecided, with directions to read,
/// longer than an end's last piece ([`END_DEPTH`]), and has a coefficient that
/// may pass the band, without which it hides nothing. Where a coefficient is
/// undecided against the band or may have either sign, a half says little
/// more, only nearer where: such a piece is halved while longer than `least`,
/// and not where every coefficient may have either sign. At a wall's point a
/// half says more: the one at the point is half as wide, down to the band, and
/// the other is off it.
fn halving_may_tell<T: Decide>(asked: &Asked<T>, least: f64) -> bool {
    let Asked { piece, got, signs } = asked;
    matches!(got, PieceRead::Undecided(_))
        && piece.open.is_none()
        && piece.depth < END_DEPTH
        && signs.leans.iter().any(Option::is_some)
        && (signs.narrows
            || (!signs.vague || share_of(piece) > least)
                && (signs.leans.iter()).any(|&lean| lean != Some(Lean::Either)))
}

/// How much of its cut a piece is.
fn share_of<T: Real>(piece: &Piece<T>) -> f64 {
    0.5_f64.powi(i32::from(piece.depth))
}

/// The place between `from` and `to`, two places in the edge's order
/// ([`Piece::key`]), where the sine passes through zero from the sign
/// `before` to the sign `past`.
fn place<T: Decide>(
    first_cuts: &[Piece<T>],
    (from, to): ((u32, u64), (u32, u64)),
    before: NonzeroSign,
    past: NonzeroSign,
) -> Option<ChangeThere<T>> {
    let whole = 1_u64 << END_DEPTH;
    let origins = first_cuts.iter().map(|cut| cut.origin);
    let (first, last) = (origins.clone().min()?, origins.max()?);
    // The part of a cut nearer its end than a class is read.
    let nearest = 1_u64 << (HALVINGS - u32::from(DEPTH));
    first_cuts
        .iter()
        .filter(|cut| cut.open.is_none() && (from.0..=to.0).contains(&cut.origin))
        .find_map(|cut| {
            let lo = if cut.origin == from.0 { from.1 } else { 0 };
            let hi = if cut.origin == to.0 { to.1 } else { whole };
            let directions = cut.directions.as_deref()?;
            let num = root(&directions.sine, before, (lo, hi))?;
            Some(ChangeThere {
                place: ChangePlace {
                    cut: cut.origin,
                    num,
                },
                past,
                beside: if cut.origin == first && num <= nearest {
                    Some(EdgeEnd::Start)
                } else if cut.origin == last && num >= (1_u64 << HALVINGS) - nearest {
                    Some(EdgeEnd::Finish)
                } else {
                    None
                },
                faces: directions.at(step(&directions.sine, share(num))),
            })
        })
}

/// `num / 2^HALVINGS`: whole numbers up to `2^52`, so each is exact.
fn share<T: Real>(num: u64) -> T {
    T::integer(num) / T::integer(1_u64 << HALVINGS)
}

/// One step of Newton's rule from `x` toward `sine`'s zero.
fn step<T: Real>(sine: &Bern<T>, x: T) -> T {
    x - sine.at(x) / sine.derivative().at(x)
}

/// The part of `[lo, hi] / 2^END_DEPTH` where `sine` leaves `sign`; `None`
/// where it keeps it there, or its slope does not say where it leaves. Read
/// on one polynomial of those an enclosure holds
/// ([`geom_core::spline::SpanLocate::middle`]), between two pieces whose
/// signs hold for them all; the place itself is formed at the scalar
/// ([`place_at`]).
fn root<T: Decide>(sine: &Bern<T>, sign: NonzeroSign, (lo, hi): (u64, u64)) -> Option<u64> {
    let values = Bern(sine.0.iter().map(|c| c.middle()).collect::<Option<_>>()?);
    let holds = |n: u64| {
        let value = values.at(share(n));
        match sign {
            NonzeroSign::Positive => value > 0.0,
            NonzeroSign::Negative => value < 0.0,
        }
    };
    let shift = HALVINGS - u32::from(END_DEPTH);
    let (mut lo, mut hi) = (lo << shift, hi << shift);
    if lo >= hi || holds(hi) {
        return None;
    }
    while hi - lo > 1 {
        let middle = lo + (hi - lo) / 2;
        if holds(middle) {
            lo = middle;
        } else {
            hi = middle;
        }
    }
    // A sign that jumps where the stretch starts has no zero in it: the
    // halving ends at that start, and the step from there goes elsewhere.
    let at = share::<f64>(hi);
    ((step(&values, at) - at).abs() < SETTLED).then_some(hi)
}

/// **The carrier's parameter at `place`**, of the edge whose changes
/// [`changes_over`] read on the value channel, at the build's scalar.
/// `None` where the cover has no such cut, which one that read the place
/// has.
///
/// # Errors
///
/// The cover's own escalation.
pub(crate) fn place_at<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    place: ChangePlace,
    band: Band,
) -> Option<Result<T, Indeterminate>> {
    let cover = match row_pieces(faces, carrier, span, band)? {
        Ok(cover) => cover,
        Err(cause) => return Some(Err(cause)),
    };
    let cut = cover.iter().find(|cut| cut.origin == place.cut)?;
    let sine = &cut.directions.as_deref()?.sine;
    Some(Ok(cut.map.at(step(sine, share(place.num)))))
}

/// **Whether the edge from `t` to its `end` is the vertex's there**: decided
/// to be within the band, measured along the edge (C7, "An edge's ends are
/// its vertices"), as a stretch between two breakpoints is
/// ([`super::stretches`]).
fn near_end<T: Decide>(carrier: &Curve3<T>, span: (T, T), t: T, end: EdgeEnd, band: Band) -> bool {
    let (from, to) = match end {
        EdgeEnd::Start => (span.0, t),
        EdgeEnd::Finish => (t, span.1),
    };
    super::EdgeSpans::of(carrier, span)
        .is_some_and(|edge| matches!(edge.place(from, to, band), Ok(geom_core::Sign::Zero)))
}

/// Whether the edge's place `t` is at one of its two vertices ([`near_end`]).
pub(crate) fn at_vertex<T: Decide>(carrier: &Curve3<T>, span: (T, T), t: T, band: Band) -> bool {
    [EdgeEnd::Start, EdgeEnd::Finish]
        .into_iter()
        .any(|end| near_end(carrier, span, t, end, band))
}

/// **How far a face goes from the edge between two of the carrier's
/// parameters**, at most: its farthest point there from the edge's point at its
/// own height, in metres. Read where the face's chart runs along the edge as
/// its spline does, as a loft's wall does at any degree and through any number
/// of sections; `None` elsewhere, and for a plane.
///
/// A point of the face at `s` is a mean of its net rows' points at `s`
/// (positive weights), so it is no farther from the edge than one of those is.
/// Between a row `(A, w)` and the edge's `(A₀, w₀)` that is
/// `|A·w₀ − A₀·w| / w·w₀`, whose two parts are polynomials on each knot span:
/// no more than the greatest coefficient of the one over the least of the
/// other. At a wall's point the rows are one, so it is a rounding there. A
/// span that is decided to be past the band from the stretch is left out.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a span is asked only for whether the stretch enters it"
)]
fn reach_over<T: Decide>(
    face: (&Surface<T>, Option<HeldImage<'_, T>>),
    span: (T, T),
    (from, to): (T, T),
    band: Band,
) -> Option<T> {
    let (chart, image) = super::wall(face.0, face.1)?;
    let row = PosedRow::of(chart, image.0, span, band)?.ok()?;
    if !matches!(row.run, super::Run::Line) {
        return None;
    }
    let RowSpans { breaks, speeds, .. } = RowSpans::of(&row.row.row_curve()?)?;
    // How far the edge's `to` is past its `from`, in metres on span `k`.
    let past = |k: usize, from: T, to: T| {
        let run = (to - from) / (row.breaks[k + 1] - row.breaks[k]);
        let run = Margin::of(run * (breaks[k + 1] - breaks[k]) * speeds[k]);
        let read =
            geom_core::k_stats::sealed(|| crate::dihedral::decide(ContactRead::RowSpan, run, band));
        matches!(read.dropped_under("F86"), Ok(geom_core::Sign::Positive))
    };
    let entered: Vec<usize> = (0..speeds.len())
        .filter(|&k| !past(k, to, row.breaks[k]) && !past(k, row.breaks[k + 1], from))
        .collect();
    let knots = row.row.chart.knot_values_u();
    let rows = |j: usize| spans_whole(knots, &row.row.row(j));
    let on = rows(0)?;
    let apart = |(k, (a, w)): (usize, &(BVec<T>, Bern<T>))| {
        let within = |t: T| {
            let part = super::fraction(&row.breaks, k, t);
            part.max(T::zero()).min(T::one())
        };
        let (x, y) = (within(from), within(to));
        let over = |v: &BVec<T>| v.each_ref().map(|form| form.over(x, y));
        let ((a0, w0), (a, w)) = ((&on[k].0, &on[k].1), (over(a), w.over(x, y)));
        let (a0, w0) = (over(a0), w0.over(x, y));
        let [dx, dy, dz] = bvec_minus(&bvec_times(&a, &w0)?, &bvec_times(&a0, &w)?);
        let off = (dx.0.iter().zip(dy.0.iter()).zip(dz.0.iter()))
            .map(|((&x, &y), &z)| Vec3::new(x, y, z).norm())
            .reduce(T::max)?;
        Some(off / w.times(&w0)?.hull().0)
    };
    (1..row.row.chart.control_counts().1)
        .flat_map(|j| match rows(j) {
            Some(spans) => (entered.iter())
                .map(|&k| apart((k, &spans[k])))
                .collect::<Vec<_>>(),
            None => vec![None],
        })
        .collect::<Option<Vec<T>>>()?
        .into_iter()
        .reduce(T::max)
}

/// [`reach_over`] the edge from the carrier's `t` to its `end`.
pub(crate) fn reach_past<T: Decide>(
    face: (&Surface<T>, Option<HeldImage<'_, T>>),
    span: (T, T),
    (t, end): (T, EdgeEnd),
    band: Band,
) -> Option<T> {
    let end = match end {
        EdgeEnd::Start => span.0,
        EdgeEnd::Finish => span.1,
    };
    reach_over(face, span, (t, end), band)
}

impl<T: Decide> Directions<T> {
    /// The two faces at `x` of the first cut.
    fn at(&self, x: T) -> [NormalThere<T>; 2] {
        let along = vec_at(&self.tangent, x).norm();
        self.normals.each_ref().map(|normal| match normal {
            &Along::Plane([x, y, z]) => NormalThere {
                normal: Vec3::new(x, y, z),
                run: None,
            },
            Along::Chart {
                normal,
                rate_weight,
                widths,
                ..
            } => {
                let normal = vec_at(normal, x);
                NormalThere {
                    normal: normal.normalize(),
                    run: Some(*widths * normal.norm() / along / rate_weight.at(x).powi(2)),
                }
            }
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Interval, Point3, Tol};
    use std::sync::Arc;

    /// Asks `ask` of two walls over the row through the control points `row`,
    /// a line or a chain of degree `degree` on `knots`, each stepping off it
    /// by its own step at every point.
    fn between<T: Decide, R>(
        (degree, knots): (usize, &[(f64, usize)]),
        row: &[[f64; 3]],
        steps: [&[[T; 3]]; 2],
        ask: impl FnOnce(
            [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
            &Curve3<T>,
            (T, T),
            ContactArms<'_, T>,
        ) -> R,
    ) -> R {
        let c = T::from_f64;
        let on = |runs: &[(f64, usize)], degree| {
            let run = |&(k, n): &(f64, usize)| (c(k), core::num::NonZeroUsize::new(n).unwrap());
            geom_core::spline::Knots::new(runs.iter().map(run).collect(), degree).unwrap()
        };
        let point = |[x, y, z]: [f64; 3]| Point3::new(c(x), c(y), c(z));
        let wall = |step: &[[T; 3]]| {
            let control = row.iter().zip(step).flat_map(|(&at, &[x, y, z])| {
                let at = point(at);
                [at, Point3::new(at.x + x, at.y + y, at.z + z)]
            });
            Surface::Nurbs(Arc::new(
                geom::NurbsSurface::new(
                    on(knots, degree),
                    on(&[(0.0, 2), (1.0, 2)], 1),
                    control.collect(),
                    vec![T::one(); 2 * row.len()],
                )
                .unwrap(),
            ))
        };
        let [plus, minus] = steps.map(wall);
        let whole = (T::zero(), c(knots.last().unwrap().0));
        // A straight row is held by a line, which runs by its length.
        let (carrier, span) = match (degree, row) {
            (1, &[from, to]) => {
                let (from, to) = (point(from), point(to));
                let way = geom_core::UnitVec3::along(to - from);
                (Curve3::line(from, way), (T::zero(), (to - from).norm()))
            }
            _ => {
                let row = geom::NurbsCurve3::new(
                    on(knots, degree),
                    row.iter().copied().map(point).collect(),
                    vec![T::one(); row.len()],
                );
                (Curve3::Nurbs(Arc::new(row.unwrap())), whole)
            }
        };
        let certified = Band::linear(Tol::witness()).unwrap();
        let held = [&plus, &minus].map(|wall| {
            let image = crate::Pcurve::iso_row(T::zero(), whole, span);
            crate::PcurveCache::certify(image, span.0, span.1, &carrier, wall, certified).unwrap()
        });
        let arm = geom_core::test_support::fixture_lever(T::one());
        ask(
            [
                (&plus, Some(HeldImage::of(&held[0]))),
                (&minus, Some(HeldImage::of(&held[1]))),
            ],
            &carrier,
            span,
            ContactArms {
                crossing: super::super::LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            },
        )
    }

    /// Asks `ask` of a unit edge between two walls that leave it square to
    /// it: one by `x` to one side and the other by `x` to the other, and both
    /// up, by `e` and `lift`, less and more `t`. Each but `lift` is a cubic in
    /// the way from the edge's middle, by its coefficients. So the sine has the sign of `x·e`.
    fn on_a_unit_edge<T: Decide, R>(
        [x, t, e]: [[f64; 4]; 3],
        lift: T,
        ask: impl FnOnce(
            [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
            &Curve3<T>,
            (T, T),
            ContactArms<'_, T>,
        ) -> R,
    ) -> R {
        // A cubic's control points: its blossom at `k` ends and the rest starts.
        let control = |[a, b, c, d]: [f64; 4], k: usize| {
            let h = [0, 1, 2].map(|i| if i < k { 0.5 } else { -0.5 });
            let pairs = h[0] * h[1] + h[1] * h[2] + h[2] * h[0];
            a + b * (h[0] + h[1] + h[2]) / 3.0 + c * pairs / 3.0 + d * h[0] * h[1] * h[2]
        };
        let row = [0.0, 1.0, 2.0, 3.0].map(|k| [k / 3.0, 0.0, 0.0]);
        let steps = [1.0, -1.0].map(|way| {
            [0, 1, 2, 3].map(|k| {
                let up = control(e, k) + way * control(t, k);
                [
                    T::zero(),
                    T::from_f64(way * control(x, k)),
                    T::from_f64(up) + lift,
                ]
            })
        });
        let knots = (3, &[(0.0, 4), (1.0, 4)][..]);
        between(knots, &row, [&steps[0], &steps[1]], ask)
    }

    /// The changes along the edge of [`on_a_unit_edge`].
    fn along_a_unit_edge<T: Decide>(
        walls: [[f64; 4]; 3],
        band: Band,
    ) -> Result<Vec<f64>, Indeterminate> {
        let read = on_a_unit_edge::<T, _>(walls, T::zero(), |faces, carrier, span, arms| {
            changes_over(faces, carrier, span, arms, band).expect("one row of both walls")
        });
        let places = (read?.into_iter()).map(|c| c.map(|c| share::<f64>(c.place.num)));
        places.collect()
    }

    /// Walls that turn right round about the place `m` from the middle, each
    /// `apart` long there: so the lean between them is `e / apart`.
    fn about(m: f64, apart: f64, e: [f64; 4]) -> [[f64; 4]; 3] {
        let x = [apart + 4.0 * m * m, -8.0 * m, 4.0, 0.0];
        [x, [-m, 1.0, 0.0, 0.0], e]
    }

    /// Two changes, `apart` from each other about `m`. Between them the walls
    /// lean by up to `apart / 4` each and are `apart` wide, so they part by
    /// `apart² / 2`: a band's worth is told.
    fn two(m: f64, apart: f64) -> [[f64; 4]; 3] {
        about(m, apart, [m * m - 0.25 * apart * apart, -2.0 * m, 1.0, 0.0])
    }

    /// **Changes close to each other are each found**, however short a part
    /// of the edge lies between them: two that leave the crease as it was,
    /// and three that leave it turned once. Red if a piece that the cover
    /// leaves undecided is passed over beside a crossing of either sign.
    #[test]
    fn changes_close_together_are_each_found() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            // Off the middle, so that no halving falls on a change.
            let m = 0.1 / 7.0;
            let check = |walls: [[f64; 4]; 3], apart: f64, want: &[f64]| {
                let got = along_a_unit_edge::<T>(walls, band)
                    .unwrap_or_else(|e| panic!("{apart}, {}: {e:?}", want.len()));
                assert_eq!(got.len(), want.len(), "{apart}: {got:?}");
                for (got, want) in got.iter().zip(want) {
                    let off = got - (0.5 + m + want * apart);
                    assert!(off.abs() < 1e-3 * apart, "{apart}: off by {off:e}");
                }
            };
            let parts = |&apart: &f64| 0.5 * apart * apart > band.zero();
            for apart in [1.0 / 500.0, 1.0 / 2000.0, 1.0 / 20_000.0]
                .into_iter()
                .filter(parts)
            {
                check(two(m, apart), apart, &[-0.5, 0.5]);
            }
            for apart in [1.0 / 500.0, 1.0 / 1000.0] {
                let near = 0.25 * apart * apart;
                let e = [near * m - m * m * m, 3.0 * m * m - near, -3.0 * m, 1.0].map(|c| 1e4 * c);
                check(about(m, apart, e), apart, &[-0.5, 0.0, 0.5]);
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **So they are wherever along the edge they lie**, and however little
    /// is between them down to a ten-thousandth of it.
    #[test]
    fn two_changes_anywhere_along_an_edge_are_found() {
        let mut rng = test_utils::fuzz::start("two_changes_close_together");
        let band = Band::linear(Tol::witness()).unwrap();
        for _ in 0..test_utils::fuzz::scaled(300) {
            // Walls that part between them by a hundred bands or more.
            let apart = rng.log_uniform((200.0 * band.zero()).sqrt().max(1e-4), 1e-1);
            let (m, half) = (rng.range(-0.4, 0.4), 0.5 * apart);
            let got = along_a_unit_edge::<f64>(two(m, apart), band);
            let near = |at: f64, want: f64| (at - 0.5 - want).abs() < 1e-2 * half;
            assert!(
                matches!(got.as_deref(), Ok(&[a, b]) if near(a, m - half) && near(b, m + half)),
                "{m} by {half:e}: {got:?} ({})",
                test_utils::fuzz::replay()
            );
        }
    }

    /// **A dip that comes back is a change only past the band**: one that
    /// stays on its side, touches flat, or leans over by less than the band
    /// ends no edge and refuses nothing, one that leans over by more is two
    /// changes, and one that is not decided to do either is not told.
    #[test]
    fn a_dip_is_told_from_two_changes_by_the_band() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            let read = |bands: f64| {
                // The sine of two walls that each lean by it is twice `e`.
                let e = [-0.5 * bands * band.zero(), 0.0, 1.0, 0.0];
                let walls = [[1.0, 0.0, 0.0, 0.0], [0.0; 4], e];
                along_a_unit_edge::<T>(walls, band).map(|at| at.len())
            };
            for (bands, want) in [
                (-100.0, Some(0)),
                (-3.0, Some(0)),
                (0.0, Some(0)),
                (0.3, Some(0)),
                (3.0, None),
                (100.0, Some(2)),
            ] {
                assert_eq!(read(bands).ok(), want, "{bands} bands");
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **Two changes within the band of each other along the edge are none**,
    /// however far the walls lean between them.
    #[test]
    fn two_changes_within_the_band_of_each_other_are_none() {
        let band = Band::linear_at(Tol::witness(), 1e-2).unwrap();
        for (bands, want) in [(0.5, Some(0)), (30.0, Some(2))] {
            let read = along_a_unit_edge::<f64>(two(0.0, bands * band.zero()), band);
            assert_eq!(read.ok().map(|at| at.len()), want, "{bands} bands apart");
        }
    }

    /// **A change within the band of a turn that is not told is one turn with
    /// it that is not**, on either side of it, and one farther off has its own
    /// answer. The wall has no width over the middle of the edge, and turns
    /// before it or after.
    #[test]
    fn a_change_within_the_band_of_an_untold_turn_is_not_told() {
        let band = Band::linear_at(Tol::witness(), 1e-2).unwrap();
        for (off, want) in [(0.004, &[false][..]), (0.2, &[true, false])] {
            // Which way the wall leans at each place, level where it has no
            // width.
            let stands = [
                (0.0, -1.0),
                (0.4 - off - 0.002, -1.0),
                (0.4 - off + 0.002, 1.0),
                (0.399, 1.0),
                (0.4, 0.0),
                (0.6, 0.0),
                (0.7, 1.0),
                (1.0, 1.0),
            ];
            for turned in [false, true] {
                let mut stands = stands;
                let mut want = want.to_vec();
                if turned {
                    stands.reverse();
                    stands = stands.map(|(x, lean)| (1.0 - x, lean));
                    want.reverse();
                }
                let row = stands.map(|(x, _)| [x, 0.0, 0.0]);
                let wall = stands.map(|(_, lean)| [0.0, f64::abs(lean), lean]);
                let knots = stands.map(|(x, _)| (x, if x == 0.0 || x == 1.0 { 2 } else { 1 }));
                let floor = [[0.0, -1.0, 0.0]; 8];
                let read = between::<f64, _>(
                    (1, &knots),
                    &row,
                    [&wall, &floor],
                    |faces, carrier, span, arms| changes_over(faces, carrier, span, arms, band),
                );
                let read = read.expect("one row of both walls").expect("it is read");
                let told: Vec<_> = read.iter().map(Result::is_ok).collect();
                assert_eq!(told, want, "{off} off, {turned}: {read:?}");
            }
        }
    }

    /// **The side beside an end is the one before the first turn**, though
    /// the pieces that lean to it are undecided as the cover first reads
    /// them. From that end, where it is zero, the sine is a cubic that passes
    /// what the band decides only inside a piece that is so read, and leans to
    /// the other side past that piece's zero for the rest of the edge. Red,
    /// the side of the rest, where an undecided piece is passed over.
    #[test]
    fn a_turn_between_an_end_and_the_first_decided_piece_is_read() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            for (end, way) in [(EdgeEnd::Start, 1.0), (EdgeEnd::Finish, -1.0)] {
                // `x²·(3.9 − x)` eighths of what the band decides, `x` in units
                // of `2^-13` of the edge from that end: at most 1.1 of it, at
                // 2.6, and the pieces are cut at 1, 2 and 4. The sine is twice
                // `e`.
                let (w, h) = (8192.0, 4096.0);
                let cubic = [
                    h * h * (h - 3.9),
                    way * w * h * (3.0 * h - 7.8),
                    w * w * (3.0 * h - 3.9),
                    way * w * w * w,
                ];
                let e = cubic.map(|k| -0.0626 * band.escalate() * k);
                let walls = [[1.0, 0.0, 0.0, 0.0], [0.0; 4], e];
                let read = |end| {
                    on_a_unit_edge::<T, _>(walls, T::zero(), |faces, carrier, span, arms| {
                        crossing_beside(faces, carrier, span, arms, end, band)
                    })
                    .expect("one row of both walls")
                };
                let other = match end {
                    EdgeEnd::Start => EdgeEnd::Finish,
                    EdgeEnd::Finish => EdgeEnd::Start,
                };
                let (near, far) = (read(end), read(other));
                assert!(near.is_some() && far.is_some(), "{end:?}: {near:?} {far:?}");
                assert_ne!(near, far, "{end:?}");
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A box whose members may turn is not told to have no change**: two
    /// unit walls lean by `(x − 1/2)² + lift`, and the box holds every lift
    /// within 1e-3 of none, so one member has two changes, 0.06 of the edge
    /// apart, and another has none. Where every member has none, or two that
    /// the sine passes through one way each, the box answers as they do. Red
    /// where an enclosure's middle stands for its sign, and where nothing but
    /// the signs of coefficients is asked.
    #[test]
    fn a_box_that_may_turn_is_not_told_to_have_no_change() {
        let band = Band::linear(Tol::witness()).unwrap();
        let read = |lift: f64| {
            let walls = [[1.0, 0.0, 0.0, 0.0], [0.0; 4], [0.0, 0.0, 1.0, 0.0]];
            on_a_unit_edge(
                walls,
                Interval::from_bounds(lift - 1e-3, lift + 1e-3),
                |faces, carrier, span, arms| {
                    let read = changes_over(faces, carrier, span, arms, band);
                    read.expect("one row of both walls").expect("it is read")
                },
            )
        };
        assert!(matches!(read(0.0)[..], [Err(_)]), "{:?}", read(0.0));
        assert!(read(1e-2).is_empty(), "{:?}", read(1e-2));
        assert!(matches!(read(-0.1)[..], [Ok(_), Ok(_)]), "{:?}", read(-0.1));
    }

    /// **A turn that a jump of the sine takes back is a turn**: the edge bends
    /// at its middle, one wall leaves it the same way all along, and the other
    /// turns under it a hair before the bend and is over it again past the
    /// bend. The sine falls all the way to the jump, so its slope alone says
    /// that nothing is hidden. The first turn has its place, and the second,
    /// where the walls have two normals each, has none.
    #[test]
    fn a_turn_that_a_jump_takes_back_is_told() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            for (deep, bend) in [(1e-2, 0.5), (4e-4, 0.5), (4e-4, 1e-2)] {
                let (sin, cos) = f64::sin_cos(bend);
                let bent = [0.5 + 0.5 * cos, 0.5 * sin, 0.0];
                let row = [[0.0; 3], [0.5, 0.0, 0.0], bent];
                let up = [[T::zero(), T::zero(), T::one()]; 3];
                let side = [-1.0, deep, -1.0].map(|y| [T::one(), T::from_f64(y), T::zero()]);
                let knots = (1, &[(0.0, 2), (0.5, 1), (1.0, 2)][..]);
                let read = between(knots, &row, [&up, &side], |faces, carrier, span, arms| {
                    changes_over(faces, carrier, span, arms, band)
                });
                let read = read.expect("one row of both walls").expect("it is read");
                let [Ok(first), Err(_)] = &read[..] else {
                    panic!("{deep} past a bend of {bend}: {read:?}")
                };
                let at = 0.5 * share::<f64>(first.place.num);
                let want = 0.5 / (1.0 + deep);
                assert!(
                    first.place.cut == 0 && (at - want).abs() < 1e-9,
                    "{at} for {want}"
                );
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A lean that is not decided to be within the band may hide a change as
    /// far as the edge's end**: from a decided crossing, the sine passes zero
    /// a hair before that end, and past it is five bands to the other side.
    /// Red where the stretch that may hide a change stops short of the end.
    #[test]
    fn a_lean_not_told_up_to_an_edges_end_is_not_told() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            for way in [1.0, -1.0] {
                let e = [0.25 - 2.5 * band.zero(), way, 1.0, 0.0];
                let walls = [[1.0, 0.0, 0.0, 0.0], [0.0; 4], e];
                let read = along_a_unit_edge::<T>(walls, band);
                assert!(read.is_err(), "{way}: {read:?}");
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **So is one past a jump of the sine**, where no coefficient on either
    /// side of it says that there is a change: the walls cross decidedly up to
    /// a bend of the edge, and past it lean five bands to the other side.
    #[test]
    fn a_lean_not_told_past_a_jump_is_not_told() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            let (sin, cos) = f64::sin_cos(-0.5);
            let past = sin / cos + 5.0 * band.zero();
            let bent = [0.5 + 0.5 * cos, 0.5 * sin, 0.0];
            for turned in [false, true] {
                let mut row = [[0.0; 3], [0.5, 0.0, 0.0], bent];
                let mut side = [-1.0, past, past].map(|y| [T::one(), T::from_f64(y), T::zero()]);
                if turned {
                    row.reverse();
                    side.reverse();
                }
                let up = [[T::zero(), T::zero(), T::one()]; 3];
                let knots = (1, &[(0.0, 2), (0.5, 1), (1.0, 2)][..]);
                let read = between(knots, &row, [&up, &side], |faces, carrier, span, arms| {
                    changes_over(faces, carrier, span, arms, band)
                });
                let read = read.expect("one row of both walls").expect("it is read");
                assert!(matches!(read[..], [Err(_)]), "{turned}: {read:?}");
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **What a box may hide is let go by its length along the edge**, where
    /// that is decided to be within the band, and not where it is undecided:
    /// two walls lean by `steep·(x − 1/2)²`, less 0.005 and by up to 0.0125
    /// more either way, so their sine may have either sign past the band's
    /// 0.01 over a stretch some 0.006 of the edge long, or 0.05.
    #[test]
    fn a_stretch_that_may_hide_a_change_is_let_go_by_its_length() {
        let band = Band::linear_at(Tol::witness(), 1e-2).unwrap();
        for (steep, told) in [(8888.0, true), (64.0, false)] {
            let walls = [[1.0, 0.0, 0.0, 0.0], [0.0; 4], [-0.005, 0.0, steep, 0.0]];
            let lift = Interval::from_bounds(-0.0125, 0.0125);
            let read = on_a_unit_edge(walls, lift, |faces, carrier, span, arms| {
                let read = changes_over(faces, carrier, span, arms, band);
                read.expect("one row of both walls").expect("it is read")
            });
            let ok = if told {
                read.is_empty()
            } else {
                matches!(read[..], [Err(_)])
            };
            assert!(ok, "{steep}: {read:?}");
        }
    }

    /// **Two changes are found as close as the band tells the lean between
    /// them**, on walls that bend about as sharply as leaves the rounding of a
    /// lean under the band: each halving from the edge's length down to theirs
    /// takes a few reads.
    #[test]
    fn two_changes_that_the_band_just_tells_are_found() {
        let band = Band::linear(Tol::witness()).unwrap();
        // The lean between them, twice `sharp·(apart / 2)²`, is 20 bands.
        let sharp = 1e9 * (1e3 * band.zero()).sqrt();
        let apart = (40.0 * band.zero() / sharp).sqrt();
        for m in [0.1 / 7.0, -0.31] {
            let e = [m * m - 0.25 * apart * apart, -2.0 * m, 1.0, 0.0].map(|c| sharp * c);
            let walls = [[1.0, 0.0, 0.0, 0.0], [0.0; 4], e];
            let got = along_a_unit_edge::<f64>(walls, band);
            assert!(matches!(got.as_deref(), Ok([_, _])), "{m}: {got:?}");
        }
    }

    /// **A change is where the sine last leans the one way**, and not where it
    /// is a rounding past zero before that: from its first side it comes to
    /// half a band past zero, leans five bands back, and goes to the other.
    #[test]
    fn a_change_is_past_the_last_lean_before_it() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            let e = band.zero();
            let stands = [(0.0, 1.0), (0.3, -0.5 * e), (0.6, 5.0 * e), (1.0, -1.0)];
            for turned in [false, true] {
                let mut stands = stands;
                if turned {
                    stands.reverse();
                    stands = stands.map(|(x, lean)| (1.0 - x, lean));
                }
                let row = stands.map(|(x, _)| [x, 0.0, 0.0]);
                let wall = stands.map(|(_, lean)| [0.0, 1.0, lean].map(T::from_f64));
                let floor = [[0.0, -1.0, 0.0].map(T::from_f64); 4];
                let knots = stands.map(|(x, _)| (x, if x == 0.0 || x == 1.0 { 2 } else { 1 }));
                let read = between(
                    (1, &knots),
                    &row,
                    [&wall, &floor],
                    |faces, carrier, span, arms| changes_over(faces, carrier, span, arms, band),
                );
                let read = read.expect("one row of both walls").expect("it is read");
                let [Ok(change)] = &read[..] else {
                    panic!("{turned}: {read:?}")
                };
                let want = if turned { 0 } else { 2 };
                assert_eq!(change.place.cut, want, "{turned}: {read:?}");
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A wall is no farther from the edge than it is read to be**, though
    /// the weights along one of its rows differ: half way up the edge the
    /// wall's far row is nine tenths of its own way along.
    #[test]
    fn a_walls_reach_bounds_a_row_of_uneven_weights() {
        let band = Band::linear(Tol::witness()).unwrap();
        let unit = |degree| {
            let end = |k| (k, core::num::NonZeroUsize::new(2).unwrap());
            geom_core::spline::Knots::new(vec![end(0.0), end(1.0)], degree).unwrap()
        };
        let net = [[0.0, 0.0], [0.0, 0.01], [1.0, 0.0], [1.0, 1.0]];
        let net = net.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec();
        let wall = geom::NurbsSurface::new(unit(1), unit(1), net, vec![1.0, 1.0, 1.0, 9.0]);
        let wall = Surface::Nurbs(Arc::new(wall.unwrap()));
        let carrier = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
        let span = (0.0, 1.0);
        let image = crate::Pcurve::iso_row(0.0, span, span);
        let held = crate::PcurveCache::certify(image, 0.0, 1.0, &carrier, &wall, band).unwrap();
        let read = reach_over(
            (&wall, Some(HeldImage::of(&held))),
            span,
            (0.45, 0.55),
            band,
        );
        // The far row's point at the edge's middle, against the edge's there.
        let far = (0.9_f64 - 0.5).hypot(0.1 * 0.01 + 0.9);
        assert!(read.is_some_and(|read| read >= far), "{read:?} for {far}");
    }

    /// **A wall that comes to a point narrows to nothing there at any degree
    /// along the edge**, through one knot span or two: beside the point it is
    /// read to be no wider than it is by much, and at the edge's middle no
    /// narrower than it is.
    #[test]
    fn a_wall_that_comes_to_a_point_is_read_to_narrow_there() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            let c = T::from_f64;
            // The edge runs evenly along `x`; the wall's far row closes on it at 1.
            let conic = (2, &[(0.0, 3), (1.0, 3)][..], &[0.0, 0.5, 1.0][..]);
            let two = (
                2,
                &[(0.0, 3), (0.5, 1), (1.0, 3)][..],
                &[0.0, 0.25, 0.75, 1.0][..],
            );
            for (degree, knots, row) in [conic, two] {
                let last = row.len() - 1;
                let at: Vec<[f64; 3]> = row.iter().map(|&x| [x, 0.0, 0.0]).collect();
                let step = |k: usize| {
                    let y = if k == last { 0.0 } else { 1.0 };
                    [T::zero(), c(y), T::zero()]
                };
                let steps: Vec<[T; 3]> = (0..=last).map(step).collect();
                let (middle, beside) = between(
                    (degree, knots),
                    &at,
                    [&steps, &steps],
                    |faces, _, span, _| {
                        let read = |a: f64, b: f64| reach_over(faces[0], span, (c(a), c(b)), band);
                        (read(0.4, 0.5), read(1.0 - 1e-6, 1.0))
                    },
                );
                // How wide it is at `x`, from its far row's coefficients.
                let wide = |x: f64| match last {
                    2 => 1.0 - x * x,
                    _ if x <= 0.5 => 1.0,
                    _ => 1.0 - (2.0 * x - 1.0) * (2.0 * x - 1.0),
                };
                let holds = |read: Option<T>, least: f64, most: f64| {
                    let read = read.unwrap_or_else(|| panic!("{last}: read"));
                    let below = |off: T| {
                        let off = Margin::of(off);
                        let sign = crate::dihedral::decide(ContactRead::ChangePast, off, band);
                        matches!(sign, Ok(geom_core::Sign::Negative))
                    };
                    assert!(!below(read - c(least)), "{last}: {read:?} < {least}");
                    assert!(!below(c(most) - read), "{last}: {read:?} > {most}");
                };
                holds(middle, wide(0.4), 1.2);
                holds(beside, wide(1.0 - 1e-6), 1e-5);
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A smooth joint that runs to a wall's point has no change**, at any
    /// degree along it: two walls that leave the edge opposite ways, a metre
    /// wide at its start and nothing at its end, and level but for a rounding.
    /// Red if a piece at the point is not halved, or is asked for a lean where
    /// it has no width.
    #[test]
    fn a_smooth_joint_runs_on_to_a_walls_point() {
        fn case<T: Decide>(rounding: T) {
            let band = Band::linear(Tol::witness()).unwrap();
            for (degree, row) in [
                (1, &[0.0, 1.0][..]),
                (2, &[0.0, 0.5, 1.0]),
                (3, &[0.0, 0.25, 0.75, 1.0]),
            ] {
                let last = row.len() - 1;
                let at: Vec<[f64; 3]> = row.iter().map(|&x| [x, 0.0, 0.0]).collect();
                let wall = |way: f64| -> Vec<[T; 3]> {
                    let step = |k: usize| {
                        let wide = if k == last { 0.0 } else { way };
                        [rounding, T::from_f64(wide) + rounding, rounding]
                    };
                    (0..=last).map(step).collect()
                };
                let knots = (degree, &[(0.0, degree + 1), (1.0, degree + 1)][..]);
                let read = between(
                    knots,
                    &at,
                    [&wall(1.0), &wall(-1.0)],
                    |faces, on, span, arms| {
                        changes_over(faces, on, span, arms, band).expect("one row of both walls")
                    },
                );
                let read = read.unwrap_or_else(|e| panic!("{degree}: {e:?}"));
                assert!(read.is_empty(), "{degree}: {read:?}");
            }
        }
        case::<f64>(0.0);
        case::<f64>(1e-16);
        case::<Interval>(Interval::from_bounds(-1e-16, 1e-16));
    }

    /// **The seam of a pyramid has no change but its vertex's**, whichever end
    /// of the edge its point is at: two planar walls from the edge's foot to a
    /// point, over the sides that meet at the foot. The walls' last steps are
    /// zero, and the sine's last coefficients are roundings of any sign. A
    /// change among them lies within the band of the point.
    #[test]
    fn a_pyramids_seam_has_no_change_off_its_point() {
        fn case<T: Decide>(draws: usize) {
            let band = Band::linear(Tol::witness()).unwrap();
            let mut rng = test_utils::fuzz::start("a_pyramids_seam");
            let mut spot = |up: f64| {
                let high = rng.range(0.5, 2.5) * up;
                [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), high]
            };
            let known = [
                [
                    [-0.5281413043523028, 0.3442013372109979, 0.0],
                    [0.7644413022586247, 0.12333769232231973, 0.7638465800598051],
                    [0.06244239502503122, 0.6885734411875057, 0.0],
                    [-0.6911793172028018, -0.5526791029983722, 0.0],
                ],
                [
                    [-0.41884708196901077, -0.5915296912392496, 0.0],
                    [0.8551401127428797, 0.24428827825599697, 2.00231317999918],
                    [-1.0624667750774697, 0.14096786304719527, 0.0],
                    [0.2770480315000328, -0.8469708256897592, 0.0],
                ],
            ];
            let drawn = (0..test_utils::fuzz::scaled(draws))
                .map(|_| [spot(0.0), spot(1.0), spot(0.0), spot(0.0)]);
            for [foot, tip, a, b] in known.into_iter().chain(drawn) {
                let sides = [a, b];
                let step = |to: [f64; 3]| [0, 1, 2].map(|k| T::from_f64(to[k] - foot[k]));
                let turn = {
                    let [a, b] = sides.map(|to| [to[0] - foot[0], to[1] - foot[1]]);
                    a[0] * b[1] - a[1] * b[0]
                };
                if turn.abs() < 0.05 {
                    continue;
                }
                for turned in [false, true] {
                    let mut row = [foot, tip];
                    let mut walls = sides.map(|to| [step(to), [T::zero(); 3]]);
                    if turned {
                        row.reverse();
                        walls.iter_mut().for_each(|steps| steps.reverse());
                    }
                    let knots = (1, &[(0.0, 2), (1.0, 2)][..]);
                    let walls = [&walls[0][..], &walls[1]];
                    let read = between(knots, &row, walls, |faces, on, span, arms| {
                        let read = changes_over(faces, on, span, arms, band);
                        let read = read.expect("one row of both walls").expect("it is read");
                        let place = |c: &ChangeThere<T>| {
                            place_at(faces, on, span, c.place, band)
                                .is_some_and(|t| t.is_ok_and(|t| at_vertex(on, span, t, band)))
                        };
                        let off = |c: &Result<ChangeThere<T>, _>| !c.as_ref().is_ok_and(place);
                        read.into_iter().filter(off).collect::<Vec<_>>()
                    });
                    assert!(
                        read.is_empty(),
                        "{foot:?} {tip:?} {sides:?} {turned}: {read:?} ({})",
                        test_utils::fuzz::replay()
                    );
                }
            }
        }
        case::<f64>(300);
        case::<Interval>(20);
    }
}
