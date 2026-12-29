//! **Where the way two faces meet changes along an edge** (C7, "A crease
//! changes sign at a vertex"): each place where a convex crease turns
//! concave, or the other way, and the two faces' normals there.
//!
//! The dihedral's sine is zero at such a place whether the faces lie flat
//! there, fold back on each other, or one of them has no normal. Each
//! stretch beside the place is by itself a crease that closes toward its
//! end, so the three are told apart here, on the whole edge, or not at
//! all ([`crate::WedgeWalk::changes`]).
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
//! it, and is refused where no halving tells ([`told`]).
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

/// How many pieces are read to find the changes that undecided ones hide
/// ([`told`]). At a scalar that is a point a round reads a few at each place
/// where the sine is zero or enters the band, and there are at most
/// [`END_DEPTH`] rounds; at a wide box a piece may stay undecided at any
/// depth.
// work-bound: cap — the edge is refused, as `ContactRead::Crossing` unread
const HIDDEN_READS: usize = 1 << 12;

/// One face's normal at a change.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NormalThere<T: Real> {
    /// The face's own chart normal, unit, where `run` is off zero.
    pub(crate) normal: Vec3<T>,
    /// How far a spline chart leaves the edge there, square to it, over
    /// its first net row, in metres: zero where the chart has no normal.
    /// `None` for a plane, which has one everywhere.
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

fn vec_at<T: Real>(v: &BVec<T>, x: T) -> Vec3<T> {
    Vec3::new(v[0].at(x), v[1].at(x), v[2].at(x))
}

/// **Every change of a crease's sign along an edge** beside a spline
/// face, in the carrier's order; `None` where the edge is no row of the
/// faces' charts ([`row_pieces`]), and between two analytic faces.
///
/// # Errors
///
/// The cover's own escalation, and one with no margin where a change has
/// no single place: the sine jumps between two pieces, or passes through
/// zero too flat for its slope to say where; or where a stretch may hide a
/// change ([`told`]).
pub(crate) fn changes_over<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Vec<ChangeThere<T>>, Indeterminate>> {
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
    Some(cover.and_then(|cover| changes_of(cover, edge, arms, band)))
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

fn changes_of<T: Decide>(
    first: Vec<Piece<T>>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
    let first_cuts = first.clone();
    let read = explore(first, arms, None, END_DEPTH, band).into_iter();
    let read = read.map(|piece| parting(piece, edge, arms, band)).collect();
    let read = told(read, edge, arms, band)?;
    let crossings: Vec<(usize, NonzeroSign)> = read
        .iter()
        .enumerate()
        .filter_map(|(k, (_, got))| got.crossing().map(|sign| (k, sign)))
        .collect();
    let mut changes: Vec<(T, ChangeThere<T>)> = Vec::new();
    for w in crossings.windows(2).filter(|w| w[0].1 != w[1].1) {
        let leans = |k: usize, sign: NonzeroSign| {
            signs_past(&read[k].0, edge, arms, band)
                .is_some_and(|signs| signs.contains(&(sign == NonzeroSign::Positive)))
        };
        // From the last piece that leans the one way to the first after it
        // that leans the other: a flat stretch beside them is no change.
        let [(i, before), (j, past)] = [w[0], w[1]];
        let from = (i..=j).rev().find(|&k| leans(k, before)).unwrap_or(i);
        let to = (from..=j).find(|&k| leans(k, past)).unwrap_or(j);
        let start = if from == i {
            read[i].0.end_key()
        } else {
            read[from].0.key()
        };
        let end = if to == j {
            read[j].0.key()
        } else {
            read[to].0.end_key()
        };
        let change = place(&first_cuts, (start, end), before, past)
            .ok_or_else(|| crate::dihedral_side::unread(ContactRead::Crossing, band))?;
        let Some(cut) = (first_cuts.iter()).find(|cut| cut.origin == change.place.cut) else {
            unreachable!("a place is in one of the first cuts")
        };
        let t = cut.map.at(share(change.place.num));
        // Two within the band of each other are none: the crease is back on
        // its side before it has run past the band.
        let back = changes.last().is_some_and(|&(last, _)| {
            matches!(edge.along.place(last, t, band), Ok(geom_core::Sign::Zero))
        });
        if back {
            changes.pop();
        } else {
            changes.push((t, change));
        }
    }
    Ok(changes.into_iter().map(|(_, change)| change).collect())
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
/// the band by its length along the edge, and is halved otherwise, until its
/// signs are decided or its coefficients no longer pass the band. Between a
/// crossing and an end of the edge any change of sign may be hidden, and the
/// stretch runs from that end.
///
/// The coefficients choose what is halved and what is refused: a change is
/// still between two decided crossings.
///
/// # Errors
///
/// A stretch longer than the band that may hide a change, where no halving
/// tells: a face has no direction, or [`END_DEPTH`] or [`HIDDEN_READS`] ran
/// out.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a stretch's length is asked for whether it is read on"
)]
fn told<T: Decide>(
    mut read: Vec<(Piece<T>, PieceRead)>,
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Result<Vec<(Piece<T>, PieceRead)>, Indeterminate> {
    let unread = || crate::dihedral_side::unread(ContactRead::Crossing, band);
    let mut spent = 0;
    loop {
        let mut halved = Vec::new();
        for Hiding { from, to } in hiding(&read, edge, arms, band) {
            let (first, last) = (&read[from].0, &read[to].0);
            let ends = (first.param(first.num), last.param(last.num + 1));
            let length = geom_core::k_stats::sealed(|| edge.along.place(ends.0, ends.1, band))
                .dropped_under("F86");
            if matches!(length, Ok(geom_core::Sign::Zero)) {
                continue;
            }
            let before = halved.len();
            halved.extend((from..=to).filter(|&k| halving_may_tell(&read[k])));
            if halved.len() == before {
                return Err(unread());
            }
        }
        if halved.is_empty() {
            return Ok(read);
        }
        spent += 2 * halved.len();
        if spent > HIDDEN_READS {
            return Err(unread());
        }
        let mut finer = Vec::with_capacity(read.len() + halved.len());
        for (k, (piece, got)) in read.into_iter().enumerate() {
            match got {
                PieceRead::Undecided(cause) if halved.binary_search(&k).is_ok() => {
                    let halves = piece.halves(piece.asks && cause.margin.is_invalid());
                    finer.extend(halves.map(|half| {
                        let got = aside(&half, arms, band);
                        parting((half, got), edge, arms, band)
                    }));
                }
                got => finer.push((piece, got)),
            }
        }
        read = finer;
    }
}

/// `piece` as read, but for one that leans past the band and parts from the
/// other face by no more than it: that one is within the band. Rounding
/// leans a wall that is a rounding wide.
fn parting<T: Decide>(
    (piece, got): (Piece<T>, PieceRead),
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> (Piece<T>, PieceRead) {
    let within = matches!(got, PieceRead::Crossing(_))
        && signs_past(&piece, edge, arms, band).is_some_and(|signs| signs.is_empty());
    (piece, if within { PieceRead::Touching } else { got })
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

/// Every such stretch of `read`, in the edge's order.
fn hiding<T: Decide>(
    read: &[(Piece<T>, PieceRead)],
    edge: Edge<'_, T>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Vec<Hiding> {
    let mut found = Vec::new();
    // Of the run since the last crossing: its sign, the last sign met, and
    // how often that changed, first and last where.
    let mut before: Option<bool> = None;
    let mut last: Option<bool> = None;
    let mut changed: Vec<usize> = Vec::new();
    let mut close = |changed: &mut Vec<usize>, before: Option<bool>, after: Option<bool>| {
        let said = match (before, after) {
            (Some(a), Some(b)) => usize::from(a != b),
            _ => 0,
        };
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
    for (k, (piece, got)) in read.iter().enumerate() {
        if let Some(sign) = got.crossing() {
            let positive = sign == NonzeroSign::Positive;
            if last.is_some_and(|last| last != positive) {
                // The change is where the pieces before it end.
                changed.push(k - 1);
            }
            last = Some(positive);
            close(&mut changed, before, Some(positive));
            before = Some(positive);
        } else if !matches!(got, PieceRead::Touching) {
            let Some(signs) = signs_past(piece, edge, arms, band) else {
                // Nothing says how often the sine changes sign here.
                changed.extend([k, k]);
                continue;
            };
            for positive in signs {
                if last.is_some_and(|last| last != positive) {
                    changed.push(k);
                }
                last = Some(positive);
            }
        }
    }
    close(&mut changed, before, None);
    found
}

/// **The signs of a piece's coefficients that may pass the band**, in the
/// edge's order: each over the most that the piece's norms take it to, as a
/// lean levered as the piece's touch is, and as how far that lean parts the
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
) -> Option<Vec<bool>> {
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
    let passes = |c: &&T| {
        let most = norms.magnitude(c.abs());
        let leans = sealed(|| touch(most, None, arms.touching, band)).dropped_under("F86");
        may_pass(leans)
            && width.is_none_or(|width| {
                let parts = Margin::of(most.min(T::one()) * width);
                let parts = sealed(|| decide_magnitude(ContactRead::ChangePast, parts, band))
                    .dropped_under("F86");
                may_pass(parts.map_err(Escalation::erased))
            })
    };
    let past = piece.sine.0.iter().filter(passes);
    Some(past.filter_map(|c| Some(c.middle()? > 0.0)).collect())
}

/// Whether a piece may be halved: it is undecided, with directions to read,
/// and longer than an end's last piece ([`END_DEPTH`]).
fn halving_may_tell<T: Decide>((piece, got): &(Piece<T>, PieceRead)) -> bool {
    matches!(got, PieceRead::Undecided(_))
        && piece.open.is_none()
        && piece.depth < END_DEPTH
        && norm_bounds(piece).is_ok()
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
    let values = Bern(
        sine.0
            .iter()
            .map(|c| c.middle())
            .collect::<Option<Vec<f64>>>()?,
    );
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

/// **Whether the edge from `t` to one of its ends is the vertex's**: decided
/// to be within the band, measured along the edge (C7, "An edge's ends are
/// its vertices"), as a stretch between two breakpoints is
/// ([`super::stretches`]).
pub(crate) fn at_vertex<T: Decide>(carrier: &Curve3<T>, span: (T, T), t: T, band: Band) -> bool {
    super::EdgeSpans::of(carrier, span).is_some_and(|edge| {
        [(span.0, t), (t, span.1)]
            .into_iter()
            .any(|(from, to)| matches!(edge.place(from, to, band), Ok(geom_core::Sign::Zero)))
    })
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
            Along::Chart(normal, weight) => {
                let normal = vec_at(normal, x);
                NormalThere {
                    normal: normal.normalize(),
                    run: Some(normal.norm() / along / weight.at(x).powi(2)),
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

    /// Two walls over the row through the control points `row`, a line or a
    /// chain of degree `degree` on `knots`, each stepping off it by its own
    /// step at every point, and the changes along it.
    fn read_over<T: Decide>(
        (degree, knots): (usize, &[(f64, usize)]),
        row: &[[f64; 3]],
        steps: [&[[f64; 3]]; 2],
        band: Band,
    ) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
        let c = T::from_f64;
        let on = |runs: &[(f64, usize)], degree| {
            let run = |&(k, n): &(f64, usize)| (c(k), core::num::NonZeroUsize::new(n).unwrap());
            geom_core::spline::Knots::new(runs.iter().map(run).collect(), degree).unwrap()
        };
        let point = |[x, y, z]: [f64; 3]| Point3::new(c(x), c(y), c(z));
        let wall = |step: &[[f64; 3]]| {
            let control = row.iter().zip(step).flat_map(|(&at, by)| {
                let off = [at[0] + by[0], at[1] + by[1], at[2] + by[2]];
                [point(at), point(off)]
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
        changes_over(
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
            band,
        )
        .expect("one row of both walls")
    }

    /// The changes along a unit edge between two walls that leave it square to
    /// it: one by `x` to one side and the other by `x` to the other, and both
    /// up, by `e` less and more `t`. Each is a cubic in the way from the
    /// edge's middle, by its coefficients. So the sine has the sign of `x·e`.
    fn along_a_unit_edge<T: Decide>(
        [x, t, e]: [[f64; 4]; 3],
        band: Band,
    ) -> Result<Vec<f64>, Indeterminate> {
        // A cubic's control points: its blossom at `k` ends and the rest starts.
        let control = |[a, b, c, d]: [f64; 4], k: usize| {
            let h = [0, 1, 2].map(|i| if i < k { 0.5 } else { -0.5 });
            let pairs = h[0] * h[1] + h[1] * h[2] + h[2] * h[0];
            a + b * (h[0] + h[1] + h[2]) / 3.0 + c * pairs / 3.0 + d * h[0] * h[1] * h[2]
        };
        let row = [0.0, 1.0, 2.0, 3.0].map(|k| [k / 3.0, 0.0, 0.0]);
        let steps = [1.0, -1.0].map(|way| {
            [0, 1, 2, 3].map(|k| {
                [
                    0.0,
                    way * control(x, k),
                    control(e, k) + way * control(t, k),
                ]
            })
        });
        let knots = (3, &[(0.0, 4), (1.0, 4)][..]);
        let read = read_over::<T>(knots, &row, [&steps[0], &steps[1]], band)?;
        Ok(read.iter().map(|c| share::<f64>(c.place.num)).collect())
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

    /// **A change is where the lean goes over, and not where a flat stretch
    /// before it begins.** The walls lean by 0.1 one way, by nothing over the
    /// second span, the same way again, and go over in the middle of the last.
    #[test]
    fn a_change_is_past_the_flat_stretch_before_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let knots = [(0.0, 2), (1.0, 1), (2.0, 1), (3.0, 1), (4.0, 2)];
        let row = [0.0, 1.0, 2.0, 3.0, 4.0].map(|x| [x, 0.0, 0.0]);
        let leans = [-0.1, 0.0, 0.0, -0.1, 0.1].map(|z| [0.0, -1.0, z]);
        let read = read_over::<f64>((1, &knots), &row, [&[[0.0, 1.0, 0.0]; 5], &leans], band);
        let places: Vec<ChangePlace> = read.unwrap().iter().map(|c| c.place).collect();
        let [place] = places[..] else {
            panic!("{places:?}")
        };
        assert_eq!(place.cut, 3);
        assert!((share::<f64>(place.num) - 0.5).abs() < 1e-9, "{place:?}");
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
}
