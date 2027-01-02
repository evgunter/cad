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
    Along, AlongFaces, AtAPoint, BVec, Bern, ContactArms, ContactRead, DEPTH, Directions, END_DEPTH,
    EdgeSpans, HeldImage, Piece, PieceRead, PosedRow, classify, explore, norm_bounds, round_cover,
    row_pieces, sine_factor, touch,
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
    let cover = match cover(faces, carrier, span, band)? {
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

/// Whether a face is a curved analytic one.
fn is_round<T: Real>(face: &Surface<T>) -> bool {
    !matches!(face, Surface::Plane { .. }) && face.spline_chart().is_none()
}

/// **The cover a crease's changes are read on**: two analytic faces' along
/// their carrier ([`conic_cover`]), a spline face's row beside a curved
/// analytic face ([`round_cover`]), and else the rows' ([`row_pieces`]).
/// `None` where the edge is no row of its spline faces' charts.
fn cover<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let [(plus, image_plus), (minus, image_minus)] = faces;
    if super::conic_reaches([plus, minus], carrier) {
        return super::conic_cover([plus, minus], carrier, span, true, band);
    }
    match (is_round(plus), is_round(minus)) {
        (false, true) => round_cover(
            super::wall(plus, image_plus)?,
            (minus, false),
            carrier,
            span,
            band,
        ),
        (true, false) => round_cover(
            super::wall(minus, image_minus)?,
            (plus, true),
            carrier,
            span,
            band,
        ),
        _ => row_pieces(faces, carrier, span, AtAPoint::AsItStands, band),
    }
}

/// **Every change of a crease's sign along an edge**, in the carrier's
/// order, each with its own answer; `None` where no cover reaches the edge
/// ([`cover`]).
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

/// What a cover's pieces are decided over ([`classify`]).
#[derive(Clone, Copy)]
struct Levers<'a, T: Real> {
    arms: ContactArms<'a, T>,
    /// The two faces, where the cover lies between analytic ones.
    faces: Option<AlongFaces<'a, T>>,
}

/// What is read of an edge in metres, between two of its parameters.
#[derive(Clone, Copy)]
struct Edge<'a, T: Real> {
    /// The edge's own curve, for its length; `None` where none is read
    /// ([`EdgeSpans::of`]), and no stretch is then let go by its length.
    along: Option<&'a EdgeSpans<'a, T>>,
    /// How far the narrower of its faces goes from it, at most, of those that
    /// say ([`reach_over`]).
    narrower: &'a dyn Fn((T, T)) -> Option<T>,
}

impl<T: Decide> Edge<'_, T> {
    /// Whether the edge from `from` to `to` is decided to be within the band.
    fn within(&self, (from, to): (T, T), band: Band) -> bool {
        (self.along)
            .is_some_and(|edge| matches!(edge.place(from, to, band), Ok(geom_core::Sign::Zero)))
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
    let cover = cover(faces, carrier, span, band)?;
    let along = EdgeSpans::of(carrier, span);
    let narrower = |stretch| {
        let reach = faces.map(|face| reach_over(face, (carrier, span), stretch, band));
        reach.into_iter().flatten().reduce(T::min)
    };
    let edge = Edge {
        along: along.as_ref(),
        narrower: &narrower,
    };
    let pair = [faces[0].0, faces[1].0];
    let levers = Levers {
        arms,
        faces: super::conic_reaches(pair, carrier).then_some(AlongFaces {
            faces: pair,
            carrier,
            span,
        }),
    };
    Some(cover.map(|cover| turns_of(cover, edge, levers, band)))
}

fn turns_of<T: Decide>(
    first: Vec<Piece<T>>,
    edge: Edge<'_, T>,
    levers: Levers<'_, T>,
    band: Band,
) -> Turns<T> {
    let unread = || crate::dihedral_side::unread(ContactRead::Crossing, band);
    let first_cuts = first.clone();
    let read = explore(first, levers.arms, levers.faces, END_DEPTH, band).into_iter();
    let read = read.map(|piece| asked(piece, edge, levers, band)).collect();
    let (pieces, untold) = told(read, edge, levers, band);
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
    levers: Levers<'_, T>,
    band: Band,
) -> (Vec<Asked<T>>, Vec<Hiding>) {
    let mut told = Told {
        edge,
        levers,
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
    levers: Levers<'a, T>,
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
                        let got = aside(&half, self.levers, self.band);
                        asked((half, got), self.edge, self.levers, self.band)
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

/// `piece` as read, with its [`signs_past`]. One that is a crossing by its lean
/// and parts from the other face by no more than the band is within the band:
/// rounding leans a wall that is a rounding wide.
fn asked<T: Decide>(
    (piece, got): (Piece<T>, PieceRead),
    edge: Edge<'_, T>,
    levers: Levers<'_, T>,
    band: Band,
) -> Asked<T> {
    let signs = if matches!(got, PieceRead::Touching) {
        Signs::default()
    } else {
        signs_past(&piece, edge, levers, band)
    };
    let within = signs.leans.iter().all(Option::is_none);
    let got = match got {
        PieceRead::Crossing(_) if within => PieceRead::Touching,
        got => got,
    };
    Asked { piece, got, signs }
}

/// `piece`'s class, read aside.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the piece is explored aside, as the cover's own are"
)]
fn aside<T: Decide>(piece: &Piece<T>, levers: Levers<'_, T>, band: Band) -> PieceRead {
    geom_core::k_stats::sealed(|| classify(piece, levers.arms, levers.faces, band))
        .dropped_under("F86")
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
/// than once. A piece that the edge may not hold ([`Piece::open`]) is asked as
/// the others are: whichever of a cut's readings the edge holds, its signs are
/// among those met.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a coefficient is asked only for whether its piece is halved"
)]
fn signs_past<T: Decide>(
    piece: &Piece<T>,
    edge: Edge<'_, T>,
    levers: Levers<'_, T>,
    band: Band,
) -> Signs {
    use geom_core::k_stats::sealed;
    let Ok(norms) = norm_bounds(piece) else {
        return Signs {
            leans: vec![Some(Lean::Either); 2],
            vague: true,
        };
    };
    let width = core::cell::LazyCell::new(|| {
        (edge.narrower)((piece.param(piece.num), piece.param(piece.num + 1)))
    });
    let touching = sine_factor(piece, levers.arms, levers.faces).touching;
    let mut vague = false;
    // Whether a coefficient may pass the band on the side where it is `c`.
    let mut passes = |c: T| {
        let most = norms.magnitude(c.max(T::zero()));
        let lean = sealed(|| touch(most, None, touching, band)).dropped_under("F86");
        if matches!(lean, Ok(Magnitude::Zero)) {
            return false;
        }
        let parts = width.map(|width| {
            let parts = Margin::of(most.min(T::one()) * width);
            sealed(|| decide_magnitude(ContactRead::ChangePast, parts, band))
                .dropped_under("F86")
                .map_err(Escalation::erased)
        });
        if matches!(parts, Some(Ok(Magnitude::Zero))) {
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
    Signs { leans, vague }
}

/// Whether a piece is halved: it is undecided, with directions to read, and
/// longer than an end's last piece ([`END_DEPTH`]). Where a coefficient is
/// undecided against the band or may have either sign, a half says little
/// more, only nearer where: such a piece is halved while longer than `least`,
/// and not where every coefficient may have either sign.
fn halving_may_tell<T: Decide>(asked: &Asked<T>, least: f64) -> bool {
    let Asked { piece, got, signs } = asked;
    matches!(got, PieceRead::Undecided(_))
        && piece.open.is_none()
        && piece.depth < END_DEPTH
        && (!signs.vague || share_of(piece) > least)
        && (signs.leans.iter()).any(|&lean| lean != Some(Lean::Either))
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
    let cover = match cover(faces, carrier, span, band)? {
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
/// own height, in metres. Read of a round face by its size: across its axis
/// from a ruling, and from any edge of one that is bounded. Read of a spline
/// face where its chart runs along the edge in one straight span, as a loft's
/// slab wall does. `None` elsewhere, and for a plane.
///
/// Every net row of such a chart is a line along the edge, and a point of
/// the face at `s` is a mean of the rows' points at `s` (positive weights),
/// so it is no farther from the edge than one of those is. A row whose two
/// weights are `w₀` and `w₁` is at `s` within `|w₁ − w₀| / 4·min(w₀, w₁)` of
/// its length from the point `s` of the way along it, and that point's
/// distance from the edge's is convex in `s`: greatest at one of the ends.
fn reach_over<T: Decide>(
    face: (&Surface<T>, Option<HeldImage<'_, T>>),
    (carrier, span): (&Curve3<T>, (T, T)),
    (from, to): (T, T),
    band: Band,
) -> Option<T> {
    if is_round(face.0) {
        return round_reach(face.0, carrier, (from, to));
    }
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

/// [`reach_over`] of a round face: its greatest width, square to its axis at
/// the edge's own height where the edge is a ruling, and anywhere where the
/// face is bounded. `None` round the rim of a face that runs on along its axis.
fn round_reach<T: Decide>(face: &Surface<T>, carrier: &Curve3<T>, (from, to): (T, T)) -> Option<T> {
    let on_a_ruling = matches!(carrier, Curve3::Line(_));
    let half = match *face {
        Surface::Cylinder { radius, .. } if on_a_ruling => radius.get(),
        Surface::EllipticCylinder { section, .. } if on_a_ruling => section.greatest(),
        Surface::Cone(cone) if on_a_ruling => {
            let axis = (cone.held_point(), cone.axis());
            super::parallel_radii_along(axis, carrier, (from.min(to), from.max(to)))?.1
        }
        Surface::Sphere { radius, .. } => radius.get(),
        Surface::Spheroid { radii, .. } => radii.equatorial_radius().max(radii.polar_radius()),
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            let (major, minor) = face.revolved_radii();
            major.abs() + minor
        }
        _ => return None,
    };
    Some(T::from_f64(2.0) * half)
}

/// [`reach_over`] the edge from the carrier's `t` to its `end`.
pub(crate) fn reach_past<T: Decide>(
    face: (&Surface<T>, Option<HeldImage<'_, T>>),
    (carrier, span): (&Curve3<T>, (T, T)),
    (t, end): (T, EdgeEnd),
    band: Band,
) -> Option<T> {
    let end = match end {
        EdgeEnd::Start => span.0,
        EdgeEnd::Finish => span.1,
    };
    reach_over(face, (carrier, span), (t, end), band)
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
            Along::Field(field) => NormalThere {
                normal: vec_at(field, x).normalize(),
                run: None,
            },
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
            (&carrier, span),
            (0.45, 0.55),
            band,
        );
        // The far row's point at the edge's middle, against the edge's there.
        let far = (0.9_f64 - 0.5).hypot(0.1 * 0.01 + 0.9);
        assert!(read.is_some_and(|read| read >= far), "{read:?} for {far}");
    }

    /// **A wall turns beside a cylinder where it is tangent to it**: along
    /// the cylinder's top ruling the wall leans from over it to under it,
    /// halfway between the knot and the end. Red if the cylinder's normal is
    /// not the one it has on the edge.
    #[test]
    fn a_wall_that_turns_beside_a_cylinder_turns_where_it_touches_it() {
        fn case<T: Decide>() {
            let ruling = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
            let below = Point3::new(T::zero(), T::zero(), -T::one());
            let axis = geom::Frame::new(below, Vec3::unit_x(), Vec3::unit_z());
            let tol = Tol::witness();
            let tube = Surface::Cylinder {
                frame: axis,
                radius: geom::Radius::fixture_at(1.0, tol),
            };
            let beside = |ends: [f64; 3]| {
                let step = ends.map(|z| [T::zero(), T::one(), T::from_f64(z)]);
                let knots = (1, &[(0.0, 2), (1.0, 1), (2.0, 2)][..]);
                let read = between(knots, &ruling, [&step; 2], |[wall, _], rim, span, arms| {
                    let band = Band::linear(tol).unwrap();
                    changes_over([wall, (&tube, None)], rim, span, arms, band)
                });
                let each = read.expect("one row of the wall").expect("it is read");
                each.into_iter().collect::<Result<Vec<_>, _>>().unwrap()
            };
            let turned = beside([0.5, 0.5, -0.5]);
            let [there] = turned.as_slice() else {
                panic!("one change: {turned:?}")
            };
            let band = Band::linear(tol).unwrap();
            for (face, run) in there.faces.into_iter().zip([true, false]) {
                let across = (face.normal.x.powi(2) + face.normal.y.powi(2)).sqrt();
                let upright = across.sign_within(band).map(|read| read.sign);
                assert!(
                    upright.is_ok_and(|s| s == geom_core::Sign::Zero),
                    "{face:?}"
                );
                assert_eq!(face.run.is_some(), run, "a chart's alone has a run");
            }
            assert!(beside([0.5, 0.2, 0.5]).is_empty(), "it keeps over it");
        }
        case::<f64>();
        case::<Interval>();
    }

    /// The changes along the unit circle at the origin over `span`, between
    /// the upright cylinder on it or the cone about its axis that widens by
    /// `widens` for each unit up, and the cylinder on it that leans along
    /// `x` by `leans`. The sine of the two is as `widens − leans·cos t`.
    fn round_rim<T: Decide>(
        pair: [f64; 2],
        span: (f64, f64),
    ) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
        round_rim_at(pair, span, 1.0)
    }

    /// [`round_rim`], for an edge whose arm is `arm`.
    fn round_rim_at<T: Decide>(
        [widens, leans]: [f64; 2],
        span: (f64, f64),
        arm: f64,
    ) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
        let c = T::from_f64;
        let band = Band::linear(Tol::witness()).unwrap();
        let start = geom_core::RigidMotion::<T>::identity();
        let swept = |x: f64| {
            let lean = geom_core::Vec2::new(c(x), T::zero());
            let role = geom_core::SizeRole::Computed;
            Surface::swept_from_circle(start, T::one(), lean, role, band).unwrap()
        };
        let upright = if widens == 0.0 {
            swept(0.0)
        } else {
            let apex = Point3::new(T::zero(), T::zero(), -c(1.0 / widens));
            let apex = geom::Frame::of_motion(&start).with_origin(apex);
            let slope = geom::ConeSlope::new(c(widens)).unwrap();
            Surface::Cone(geom::Cone::at_apex(apex, slope))
        };
        let size = geom_core::Size::fixture(T::one());
        let [z, x] = [
            Vec3::new(T::zero(), T::zero(), T::one()),
            Vec3::new(T::one(), T::zero(), T::zero()),
        ];
        let rim = Curve3::circle(Point3::origin(), z, size, x);
        let arm = geom_core::test_support::fixture_lever(c(arm));
        let arms = ContactArms {
            crossing: super::super::LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let faces = [(&upright, None), (&swept(leans), None)];
        changes_over(faces, &rim, (c(span.0), c(span.1)), arms, band)
            .expect("the identity means reaches two analytic faces")
            .and_then(|each| each.into_iter().collect())
    }

    const TURN: (f64, f64) = (0.0, core::f64::consts::TAU);

    /// **Two analytic faces turn along their edge as two walls do.** An
    /// upright cylinder and one that leans along `x` meet in a circle, and
    /// lie flat where it runs along `x`: a quarter turn from its start and
    /// three, once each way. Red if no cover reaches the pair, or a place is
    /// off the normals' agreement.
    #[test]
    fn two_cylinders_that_lean_apart_turn_twice_round_their_circle() {
        fn case<T: Decide>() {
            let band = Band::linear(Tol::witness()).unwrap();
            let turned = round_rim::<T>([0.0, 0.4], TURN).unwrap();
            let [there, back] = turned.as_slice() else {
                panic!("two changes: {turned:?}")
            };
            assert_ne!(there.past, back.past, "one each way");
            for (change, y) in [(there, 1.0), (back, -1.0)] {
                for face in change.faces {
                    let off = face.normal - Vec3::new(T::zero(), T::from_f64(y), T::zero());
                    let off = off.norm().sign_within(band).map(|read| read.sign);
                    let flat = off.is_ok_and(|sign| sign == geom_core::Sign::Zero);
                    assert!(flat, "flat at y = {y}: {:?}", face.normal);
                    assert!(face.run.is_none(), "an analytic face has a normal");
                }
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **How many places there are is the pair's and the edge's**: one on
    /// half the circle; on one that starts and ends where the faces lie
    /// flat, the one inside it, as a crease that closes at a vertex has no
    /// change there; none beside a cone that widens faster than the
    /// cylinder leans, however little, and two where it is a little slower.
    /// Red if a place at a vertex is counted, or a dip that keeps its sign.
    #[test]
    fn a_pair_that_comes_close_to_turning_does_not() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        fn case<T: Decide>() {
            let count = |pair, span| round_rim::<T>(pair, span).map(|c| c.len());
            assert_eq!(count([0.0, 0.4], (0.0, PI)).unwrap(), 1, "half of it");
            let from_flat = (FRAC_PI_2, FRAC_PI_2 + TAU);
            assert_eq!(count([0.0, 0.4], from_flat).unwrap(), 1, "from flat");
            assert_eq!(count([0.5, 0.4], TURN).unwrap(), 0, "a cone");
            let near = (100.0 * Tol::witness().eps()).max(1e-6);
            assert_eq!(count([0.4 + near, 0.4], TURN).unwrap(), 0, "close to it");
            assert_eq!(count([0.4 - near, 0.4], (-PI, PI)).unwrap(), 2, "just past");
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A lean of two round faces is told by the band**, at the least of
    /// their own arms: one within it is no change, one past it two, and one
    /// that is not decided is not told. So it is where the faces lean by no
    /// more all round, and where a cone beside a cylinder does over a short
    /// part of the circle alone. Red where the caller's reach is the lever.
    #[test]
    fn a_lean_of_two_round_faces_is_told_by_the_band() {
        use core::f64::consts::PI;
        fn case<T: Decide>() {
            let eps = Tol::witness().eps();
            for reach in [1.0, 1e3] {
                let told = [
                    (0.005, Some(0)),
                    (0.3, Some(0)),
                    (4.0, None),
                    (100.0, Some(2)),
                ];
                for (lean, want) in told {
                    let all_round = ([0.0, lean * eps], TURN);
                    let dip = ([0.4 - lean * eps, 0.4], (-PI, PI));
                    for (pair, span) in [all_round, dip] {
                        let read = round_rim_at::<T>(pair, span, reach);
                        let got = read.ok().map(|c| c.len());
                        assert_eq!(got, want, "{lean} of the band, {pair:?}, {reach}");
                    }
                }
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **What rounding leaves a piece is levered as the piece is**: a cone
    /// that widens as fast as the cylinder leans touches it and has no turn,
    /// though an interval of the cone's slope is past the band at the edge's
    /// arm, and within it at the faces' own. Red where the signs that a piece
    /// may have are asked at the caller's reach.
    #[test]
    fn a_touch_that_rounding_blurs_is_told_at_the_faces_own_arms() {
        let lean = 5.0 * f64::EPSILON / Tol::witness().eps();
        for reach in [1.0, 1e3] {
            let read = round_rim_at::<Interval>([lean, lean], (-0.3, 0.4), reach);
            let read = read.unwrap_or_else(|e| panic!("{reach}: {e:?}"));
            assert!(read.is_empty(), "{reach}: {read:?}");
        }
    }
}
