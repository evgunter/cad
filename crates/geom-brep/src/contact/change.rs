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
    HeldImage, Piece, PieceRead, PosedRow, classify, explore, norm_bounds, row_pieces, touch,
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

/// How short a piece of a stretch of a box is halved, as a part of the stretch,
/// where a coefficient may have either sign ([`halving_may_tell`]): the stretch
/// is as long as the box makes it, to within two such pieces.
const AMBIGUOUS: f64 = 1.0 / 64.0;

/// How many pieces are read to find the changes that undecided ones hide
/// between two crossings ([`told`]). At a scalar that is a point a round reads a few at each place
/// where the sine is zero or enters the band, and there are at most
/// [`END_DEPTH`] rounds; at a wide box a piece may stay undecided at any
/// depth.
// work-bound: cap — the turn is not told, as `ContactRead::Crossing` unread
const HIDDEN_READS: usize = 1 << 12;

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

/// A piece as read, with which of its coefficients may pass the band.
struct Asked<T: Real> {
    piece: Piece<T>,
    got: PieceRead,
    /// [`signs_past`], and none where it is decided to touch.
    past: Option<Vec<Option<Lean>>>,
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
            let past = read[k].past.as_ref();
            past.is_some_and(|past| past.contains(&Some(Lean::One(sign))))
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

/// **`read` with every change along it between two of its crossings**, but
/// for those within the band.
///
/// A polynomial changes sign over a stretch no more often than its Bernstein
/// coefficients do, and it passes the band there on a side only where one of
/// that sign does. So the undecided pieces between two crossings hide nothing
/// where their coefficients past the band ([`signs_past`]) change sign once
/// between crossings of opposite sign, or never between two of one: the
/// rounding of a smooth seam or beside a wall's point, a dip that touches
/// flat, and a lean that the band holds are let go so. Where they change sign
/// more often, all that is hidden lies from the first of those changes to the
/// last ([`Hiding`]). That stretch is let go where it is decided to be within
/// the band by its length along the edge, and where the sine goes one way over
/// it ([`goes_one_way`]), and is halved otherwise, until its signs are decided
/// or its coefficients no longer pass the band. Between a
/// crossing and an end of the edge any change of sign may be hidden, and the
/// stretch runs from that end.
///
/// The coefficients choose what is halved and what is refused: a change is
/// still between two decided crossings.
///
/// Beside the pieces, in their order, each stretch longer than the band that
/// may hide a change where no halving tells: a face has no direction, a box's
/// sine may have either sign all along, or [`END_DEPTH`] or [`HIDDEN_READS`]
/// ran out. The pieces between two crossings
/// are read apart from the others, so none takes another's reads.
fn told<T: Decide>(
    read: Vec<Asked<T>>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> (Vec<Asked<T>>, Vec<Hiding>) {
    let (mut pieces, mut untold) = (Vec::with_capacity(read.len()), Vec::new());
    let mut read = read.into_iter().peekable();
    let mut before = None;
    while read.peek().is_some() {
        // To the next crossing, or the edge's end.
        let mut run = Vec::new();
        let mut past = None;
        while past.is_none()
            && let Some(asked) = read.next()
        {
            past = Side::of(&asked);
            run.push(asked);
        }
        let (run, hidden) = told_between((before, past), run, edge, arms, band);
        let start = pieces.len();
        untold.extend(hidden.into_iter().map(|Hiding { from, to }| Hiding {
            from: start + from,
            to: start + to,
        }));
        pieces.extend(run);
        before = past;
    }
    (pieces, untold)
}

/// The crossing at an end of a run of pieces.
#[derive(Clone, Copy)]
struct Side {
    sign: NonzeroSign,
    /// The cut that its piece is in.
    cut: u32,
}

impl Side {
    fn of<T: Real>(asked: &Asked<T>) -> Option<Self> {
        asked.got.crossing().map(|sign| Self {
            sign,
            cut: asked.piece.origin,
        })
    }
}

/// [`told`] of the pieces past the crossing `before`, or from the edge's
/// start, up to the next, `past`, which is the last of them, or to the edge's
/// end.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a stretch's length is asked for whether it is read on"
)]
fn told_between<T: Decide>(
    (before, past): (Option<Side>, Option<Side>),
    mut read: Vec<Asked<T>>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> (Vec<Asked<T>>, Vec<Hiding>) {
    let mut spent = 0;
    loop {
        let mut hidden = hiding(before.map(|side| side.sign), &read);
        hidden.retain(|hidden| {
            let stretch = hidden.stretch(&read);
            let within = geom_core::k_stats::sealed(|| edge.within(stretch, band));
            let one_way = before.zip(past).is_some_and(|sides| {
                stands_as(sides, &read, hidden)
                    && goes_one_way(&read[hidden.from..=hidden.to], band)
            });
            !within.dropped_under("F86") && !one_way
        });
        let mut halved = Vec::new();
        for hidden in &hidden {
            let read = &read[hidden.from..=hidden.to];
            let least = hidden.least(read);
            let may_tell = (hidden.from..)
                .zip(read)
                .filter(|(_, asked)| halving_may_tell(asked, least));
            halved.extend(may_tell.map(|(k, _)| k));
        }
        spent += 2 * halved.len();
        if halved.is_empty() || spent > HIDDEN_READS {
            return (read, hidden);
        }
        let mut finer = Vec::with_capacity(read.len() + halved.len());
        for (k, asked_whole) in read.into_iter().enumerate() {
            match asked_whole.got {
                PieceRead::Undecided(cause) if halved.binary_search(&k).is_ok() => {
                    let piece = asked_whole.piece;
                    let halves = piece.halves(piece.asks && cause.margin.is_invalid());
                    finer.extend(halves.map(|half| {
                        let got = aside(&half, arms, band);
                        asked((half, got), edge, arms, band)
                    }));
                }
                _ => finer.push(asked_whole),
            }
        }
        read = finer;
    }
}

/// Whether the sine has the crossings' signs at the two ends of `hidden`, or
/// none past the band. Between two pieces of one cut it is the one value, and
/// what lies from there to the crossing hides no change ([`hiding`]). Between
/// two cuts it may jump, so there the stretch's own value is asked.
fn stands_as<T: Decide>((before, past): (Side, Side), read: &[Asked<T>], hidden: &Hiding) -> bool {
    let (first, last) = (&read[hidden.from], &read[hidden.to]);
    let cut_before = hidden
        .from
        .checked_sub(1)
        .map_or(before.cut, |k| read[k].piece.origin);
    let cut_past = read
        .get(hidden.to + 1)
        .map_or(past.cut, |next| next.piece.origin);
    let holds = |lean: Option<&Option<Lean>>, side: Side| {
        lean.is_some_and(|lean| lean.is_none_or(|lean| lean == Lean::One(side.sign)))
    };
    let ends = |asked: &'_ Asked<T>| {
        let past = asked.past.as_ref();
        (
            past.and_then(|p| p.first().copied()),
            past.and_then(|p| p.last().copied()),
        )
    };
    (cut_before == first.piece.origin || holds(ends(first).0.as_ref(), before))
        && (cut_past == last.piece.origin || holds(ends(last).1.as_ref(), past))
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

/// `piece` as read, with its [`signs_past`]. One that leans past the band and
/// parts from the other face by no more than it is within the band: rounding
/// leans a wall that is a rounding wide.
fn asked<T: Decide>(
    (piece, got): (Piece<T>, PieceRead),
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Asked<T> {
    if matches!(got, PieceRead::Touching) {
        let past = Some(Vec::new());
        return Asked { piece, got, past };
    }
    let past = signs_past(&piece, edge, arms, band);
    let within = matches!(got, PieceRead::Crossing(_))
        && (past.as_ref()).is_some_and(|past| past.iter().all(Option::is_none));
    let got = if within { PieceRead::Touching } else { got };
    Asked { piece, got, past }
}

/// `piece`'s class, read aside.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the piece is explored aside, as the cover's own are"
)]
fn aside<T: Decide>(piece: &Piece<T>, arms: ContactArms<'_, T>, band: Band) -> PieceRead {
    geom_core::k_stats::sealed(|| classify(piece, arms, None, band)).dropped_under("F86")
}

/// **A stretch that may hide a change** ([`told`]): from the first piece to
/// the last of a cover, by place, whose coefficients change sign from what
/// came before.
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

    /// The shortest piece of it, as a part of its cut, that is halved where a
    /// box may have either sign ([`halving_may_tell`]), `pieces` being its
    /// own.
    fn least<T: Real>(&self, pieces: &[Asked<T>]) -> f64 {
        let at =
            |piece: &Piece<T>, num: u64| f64::from(piece.origin) + num as f64 * share_of(piece);
        let ends = pieces.first().zip(pieces.last());
        ends.map_or(0.0, |(first, last)| {
            let (first, last) = (&first.piece, &last.piece);
            (at(last, last.num + 1) - at(first, first.num)) * AMBIGUOUS
        })
    }
}

/// Every such stretch of `read`, in the edge's order, past a crossing of the
/// sign `side` or from the edge's start.
fn hiding<T: Decide>(side: Option<NonzeroSign>, read: &[Asked<T>]) -> Vec<Hiding> {
    let mut found = Vec::new();
    // Of the run since the last crossing: its sign, the last sign met, and
    // how often that changed, first and last where.
    let mut before = side.map(Lean::One);
    let mut last = before;
    let mut changed: Vec<usize> = Vec::new();
    let mut close = |changed: &mut Vec<usize>, before: Option<Lean>, after: Option<Lean>| {
        let said = usize::from(before.is_some() && after.is_some() && before != after);
        if changed.len() > said
            && let (Some(&from), Some(&to)) = (changed.first(), changed.last())
        {
            found.push(Hiding {
                from: if before.is_some() { from } else { 0 },
                to: if after.is_some() { to } else { read.len() - 1 },
            });
        }
        changed.clear();
    };
    // The place the last piece ends at, where its coefficient may have either
    // sign.
    let mut ambiguous: Option<(u32, u64)> = None;
    for (k, Asked { piece, got, past }) in read.iter().enumerate() {
        let from = ambiguous.take();
        if let Some(sign) = got.crossing() {
            let sign = Lean::One(sign);
            if last.is_some_and(|last| last != sign) {
                // The change is where the pieces before it end; at the first
                // piece it is between two crossings, and hides nothing.
                changed.push(k.saturating_sub(1));
            }
            last = Some(sign);
            close(&mut changed, before, Some(sign));
            before = Some(sign);
        } else if !matches!(got, PieceRead::Touching) {
            let Some(past) = past else {
                // Nothing says how often the sine changes sign here.
                changed.extend([k, k]);
                continue;
            };
            // Two pieces that abut have one coefficient there.
            let shared = past.first() == Some(&Some(Lean::Either)) && from == Some(piece.key());
            if past.last() == Some(&Some(Lean::Either)) {
                ambiguous = Some(piece.end_key());
            }
            for lean in past.iter().skip(usize::from(shared)).flatten() {
                if last.is_some_and(|last| *lean == Lean::Either || last != *lean) {
                    changed.push(k);
                }
                // What may be of either sign is taken to have changed.
                last = Some(match (lean, last) {
                    (Lean::Either, Some(Lean::One(last))) => Lean::One(last.flip()),
                    _ => *lean,
                });
            }
        }
    }
    close(&mut changed, before, None);
    found
}

/// Which way a coefficient that may pass the band leans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lean {
    One(NonzeroSign),
    /// Its enclosure reaches past the band to both sides, or has no sign.
    Either,
}

/// **Which of a piece's coefficients may pass the band, and to which side**, in
/// the edge's order, `None` for one that does not: each over the most that the
/// piece's norms take it to, as a lean levered as the piece's touch is, and as how far that lean parts the
/// faces over the narrower one's own width. Beside a wall's point the second
/// is what tells rounding from a turn: the wall is a rounding wide there, so
/// it leans any way, and parts from the other by nothing. `None` where the
/// piece has no direction to read a sine between. A piece that the edge may
/// not hold ([`Piece::open`]) is asked as the others are: whichever of a
/// cut's readings the edge holds, its signs are among those met.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a coefficient is asked only for whether its piece is halved"
)]
fn signs_past<T: Decide>(
    piece: &Piece<T>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Option<Vec<Option<Lean>>> {
    use geom_core::k_stats::sealed;
    let norms = norm_bounds(piece).ok()?;
    let may_pass = |read: Result<Magnitude, Indeterminate>| match read {
        Ok(Magnitude::Zero) => false,
        Ok(Magnitude::Positive) => true,
        Err(cause) => !geom_core::ladder::in_band(&cause),
    };
    let width = core::cell::LazyCell::new(|| {
        (edge.narrower)((piece.param(piece.num), piece.param(piece.num + 1)))
    });
    let passes = |c: T| {
        let most = norms.magnitude(c.max(T::zero()));
        let leans = sealed(|| touch(most, None, arms.touching, band)).dropped_under("F86");
        may_pass(leans)
            && width.is_none_or(|width| {
                let parts = Margin::of(most.min(T::one()) * width);
                let parts = sealed(|| decide_magnitude(ContactRead::ChangePast, parts, band))
                    .dropped_under("F86");
                may_pass(parts.map_err(Escalation::erased))
            })
    };
    let past = piece.sine.0.iter().map(|&c| match (passes(c), passes(-c)) {
        (false, false) => None,
        (true, false) => Some(Lean::One(NonzeroSign::Positive)),
        (false, true) => Some(Lean::One(NonzeroSign::Negative)),
        (true, true) => Some(Lean::Either),
    });
    Some(past.collect())
}

/// Whether a piece is halved: it is undecided, with directions to read, and
/// longer than an end's last piece ([`END_DEPTH`]). Where a coefficient may
/// have either sign the piece is a box's, whose halves only say nearer where
/// the box has one sign: it is halved while longer than `least`, and not where
/// every coefficient may.
fn halving_may_tell<T: Decide>(asked: &Asked<T>, least: f64) -> bool {
    let Asked { piece, got, past } = asked;
    let either = |lean: &Option<Lean>| *lean == Some(Lean::Either);
    matches!(got, PieceRead::Undecided(_))
        && piece.open.is_none()
        && piece.depth < END_DEPTH
        && past.as_ref().is_some_and(|past| {
            !past.iter().any(either) || share_of(piece) > least && !past.iter().all(either)
        })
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
/// own height, in metres. Read where the face's chart runs along the edge
/// in one straight span, as a loft's slab wall does; `None` elsewhere, and
/// for a plane.
///
/// Every net row of such a chart is a line along the edge, and a point of
/// the face at `s` is a mean of the rows' points at `s` (positive weights),
/// so it is no farther from the edge than one of those is. A row whose two
/// weights are `w₀` and `w₁` is at `s` within `|w₁ − w₀| / 4·min(w₀, w₁)` of
/// its length from the point `s` of the way along it, and that point's
/// distance from the edge's is convex in `s`: greatest at one of the ends.
fn reach_over<T: Decide>(
    face: (&Surface<T>, Option<HeldImage<'_, T>>),
    span: (T, T),
    (from, to): (T, T),
    band: Band,
) -> Option<T> {
    let (chart, image) = super::wall(face.0, face.1)?;
    let row = PosedRow::of(chart, image.0, span, band)?.ok()?;
    let net = &row.row.chart;
    if net.control_counts().0 != 2 || !matches!(row.run, super::Run::Line) {
        return None;
    }
    let ends = [row.place(0, from).at, row.place(0, to).at];
    let line = |j: usize| {
        let run = row.row.row(j);
        let point = |[x, y, z, w]: [T; 4]| Vec3::new(x / w, y / w, z / w);
        let (a, b) = (point(run[0]), point(run[1]));
        let (w0, w1) = (run[0][3], run[1][3]);
        let skew = (w1 - w0).abs() / (T::from_f64(4.0) * w0.min(w1));
        (a, b, (b - a).norm() * skew)
    };
    let (a, b, own) = line(0);
    (1..net.control_counts().1)
        .map(line)
        .map(|(p, q, off)| {
            let apart = |s: T| ((p - a) * (T::one() - s) + (q - b) * s).norm();
            ends.map(apart).into_iter().fold(T::zero(), T::max) + off + own
        })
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
                weight,
                widths,
            } => {
                let normal = vec_at(normal, x);
                NormalThere {
                    normal: normal.normalize(),
                    run: Some(*widths * normal.norm() / along / weight.at(x).powi(2)),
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
        let carrier = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(
                on(knots, degree),
                row.iter().copied().map(point).collect(),
                vec![T::one(); row.len()],
            )
            .unwrap(),
        ));
        let span = (T::zero(), c(knots.last().unwrap().0));
        let certified = Band::linear(Tol::witness()).unwrap();
        let held = [&plus, &minus].map(|wall| {
            let image = crate::Pcurve::iso_row(T::zero(), span, span);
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

    /// Two changes, `apart` from each other about `m`.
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
            for apart in [1.0 / 500.0, 1.0 / 2000.0, 1.0 / 20_000.0] {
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
            // A lean of `apart / 4` that the band tells.
            let apart = rng.log_uniform((100.0 * band.zero()).max(1e-4), 1e-1);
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
    /// stays on its side, touches flat, or leans over by no more than the
    /// band holds ends no edge and refuses nothing, and one that leans over
    /// by more is two changes.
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
                (3.0, Some(0)),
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
    /// them. From that end the sine is a cubic that dips by less than the band
    /// decides, passes it to the other side in the two pieces that hold its
    /// two zeros, and comes back past it for the rest of the edge. Red, the
    /// side of the rest, where an undecided piece is passed over.
    #[test]
    fn a_turn_between_an_end_and_the_first_decided_piece_is_read() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            for (end, way) in [(EdgeEnd::Start, 1.0), (EdgeEnd::Finish, -1.0)] {
                // `−x·(x − 1.3)·(x − 3.9)` halves of what the band decides,
                // `x` in units of `2^-13` of the edge from that end: it is
                // -0.7 at 0.6, 2.3 at 2.9, and the pieces are cut at 1, 2 and
                // 4. The sine is twice `e`.
                let (w, h) = (8192.0, 4096.0);
                let cubic = [
                    h * (h * h - 5.2 * h + 5.07),
                    way * w * (3.0 * h * h - 10.4 * h + 5.07),
                    w * w * (3.0 * h - 5.2),
                    way * w * w * w,
                ];
                let e = cubic.map(|k| -0.25 * band.escalate() * k);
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
}
