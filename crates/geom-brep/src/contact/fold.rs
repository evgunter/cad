//! **Whether the folded faces of a crease open from the ends of its edge**
//! (C7, `crates/topo/README.md`, "How the wedge at an edge is read"): what
//! check 4 asks of a crease whose faces come short of the band somewhere,
//! which its class does not say.
//!
//! One measure is read throughout, the margin that check 4 asks about: the
//! dihedral's sine, its numerator over the faces' norms, at the reach. A
//! wall that widens lowers it with its numerator level. It is the angle alone:
//! how little of a wall there is where it narrows to a point makes a crossing
//! short ([`super::WallRun`]), and leaves the faces as far apart in angle.

use geom::Curve3;
use geom_core::k_stats::Magnitude;
use geom_core::{Band, Decide, Indeterminate, Margin, NonzeroSign};

use super::{
    AlongFaces, Asked, Bern, ContactArms, ContactRead, DEPTH, END_DEPTH, EdgeFaces, End, Node,
    Piece, PieceRead, READS, WallRun, aside, classify, identity_pieces, is_zero, norm_bounds,
    record_undecided, stands, touch, toward, with_zeros,
};

/// **Whether what a cover covers has ends** (C7): an edge's are its
/// vertices, and a closed rim has none, so no stretch of it runs from one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ends {
    /// An edge's two.
    Vertices,
    /// A closed rim's.
    None,
}

/// A crease, as its folds are asked after.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Folded {
    /// The sign it crosses with, in the faces' chart normals.
    pub(crate) sign: NonzeroSign,
    /// Whether the faces' senses are one, so that their outward normals stand
    /// to each other as their chart normals do.
    pub(crate) senses_agree: bool,
    pub(crate) ends: Ends,
}

/// [`opens_from_ends`] of the edge along `carrier`, over the same cover that
/// [`super::contact_held`] read its crease on. `None` where no identity means
/// reaches the edge: the turn bound that carried its crease holds the sine
/// off zero all along it.
///
/// # Errors
///
/// As [`opens_from_ends`].
pub(crate) fn folds_open_over<T: Decide>(
    faces: EdgeFaces<'_, T>,
    carrier: &Curve3<T>,
    span: (T, T),
    crease: Folded,
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<(), Indeterminate>> {
    let (cover, analytic) = identity_pieces(faces, carrier, span, Asked::Facing, band)?;
    Some(cover.and_then(|cover| opens_from_ends(cover, crease, arms, analytic, band)))
}

/// A piece of a crease's cover, with the derivatives along its first cut of
/// the forms its sine is made of, the numerator's toward the crease's side.
/// Each is taken once, on the first cut: the difference of two halves'
/// coefficients would hold a box's width twice.
struct Paced<T> {
    /// The piece, its walls' runs taken off it: a crossing is then read by its
    /// angle.
    piece: Piece<T>,
    runs: Vec<WallRun<T>>,
    sine: Bern<T>,
    up: Vec<Bern<T>>,
    down: Vec<Bern<T>>,
}

/// The way along the edge a run goes: from its start, or from its finish.
type Way = End;

impl<T: Decide> Paced<T> {
    fn of(mut piece: Piece<T>, sign: NonzeroSign) -> Self {
        let runs = core::mem::take(&mut piece.runs);
        let rates = |forms: &[Bern<T>]| forms.iter().map(Bern::derivative).collect();
        Self {
            sine: toward(&piece.sine, sign).derivative(),
            up: rates(&piece.up),
            down: rates(&piece.down),
            runs,
            piece,
        }
    }

    fn halves(self) -> [Self; 2] {
        let split =
            |f: &[Bern<T>]| -> (Vec<Bern<T>>, Vec<Bern<T>>) { f.iter().map(Bern::halves).unzip() };
        let (s0, s1) = self.sine.halves();
        let ((u0, u1), (d0, d1)) = (split(&self.up), split(&self.down));
        let (r0, r1) = self.runs.iter().map(WallRun::halves).unzip();
        let [p, q] = self.piece.halves(false);
        [(p, r0, s0, u0, d0), (q, r1, s1, u1, d1)].map(|(piece, runs, sine, up, down)| Self {
            piece,
            runs,
            sine,
            up,
            down,
        })
    }

    /// **The most the margin's sine falls over the piece, `way` along it**,
    /// from any point of it to a later one.
    ///
    /// The sine is `N·q`, `q = √(Π up / Π down)`, so its derivative is
    /// `q·(N′ + N·Λ)` with `Λ = ½(Σ u′/u − Σ d′/d)`: the numerator's own
    /// rate, and what the norms' take from it. `N·Λ` is bounded over the
    /// piece, and what the two together fall at is a form, whose integral is
    /// the mean of its coefficients: so the fall is at most the mean of those
    /// against `way`, times the most that `q` is. Where the norms do not vary
    /// it is the numerator's fall and no more.
    fn fall(&self, sign: NonzeroSign, way: Way) -> Option<T> {
        let norms = norm_bounds(&self.piece).ok()?;
        let ratios = |rates: &[Bern<T>], forms: &[Bern<T>]| {
            let each = rates.iter().zip(forms).map(|(rate, form)| {
                let ((r, s), (a, b)) = (rate.hull(), form.hull());
                ((r / a).min(r / b), (s / a).max(s / b))
            });
            each.fold((T::zero(), T::zero()), |x, y| (x.0 + y.0, x.1 + y.1))
        };
        let (up, down) = (
            ratios(&self.up, &self.piece.up),
            ratios(&self.down, &self.piece.down),
        );
        let (lo, hi) = (up.0 - down.1, up.1 - down.0);
        let (least, most) = toward(&self.piece.sine, sign).hull();
        let products = [least * lo, least * hi, most * lo, most * hi];
        let half = T::from_f64(0.5);
        let extreme = |pick: fn(T, T) -> T| products.into_iter().reduce(pick).map(|x| x * half);
        let taken = match way {
            End::Start => extreme(T::min)?,
            End::Finish => extreme(T::max)?,
        };
        let against = |&rate: &T| match way {
            End::Start => (-(rate + taken)).max(T::zero()),
            End::Finish => (rate + taken).max(T::zero()),
        };
        let rates = &self.sine.0;
        let sum = rates.iter().map(against).fold(T::zero(), |a, b| a + b);
        let run = T::integer(rates.len()) * T::integer(1_u64 << self.piece.depth);
        Some(norms.magnitude(sum / run))
    }

    /// Whether one of its walls is decided to lie within ε of the edge.
    fn at_the_edge(&self, band: Band) -> bool {
        self.runs.iter().any(|run| {
            let most = Margin::of(run.most()).hull_bound();
            let read = aside(|| crate::dihedral::decide_magnitude(ContactRead::Opens, most, band));
            matches!(read, Ok(Magnitude::Zero))
        })
    }

    /// The margin's sine at `end` of the piece toward `sign`, from below and
    /// from above.
    fn at(&self, sign: NonzeroSign, end: End) -> Option<(T, T)> {
        let point = self.piece.point(Node::End(end));
        let norms = norm_bounds(&point).ok()?;
        let (value, _) = toward(&point.sine, sign).hull();
        let (a, b) = (value * norms.least, value * norms.most);
        Some((a.min(b), a.max(b)))
    }
}

/// How far the margin's sine falls from `before` to `after`, the next piece
/// `way` along the edge, where the two meet: across two first cuts a chart's
/// partials may jump.
fn joint<T: Decide>([before, after]: [&Paced<T>; 2], sign: NonzeroSign, way: Way) -> Option<T> {
    if before.piece.origin == after.piece.origin {
        return Some(T::zero());
    }
    let (leaving, entering) = match way {
        End::Start => (End::Finish, End::Start),
        End::Finish => (End::Start, End::Finish),
    };
    Some((before.at(sign, leaving)?.1 - after.at(sign, entering)?.0).max(T::zero()))
}

/// **Whether a crease's folded faces open from the edge's ends**, over the
/// crease's own cover, read with how its faces lie ([`Piece::facing`]).
///
/// The crease says nothing of a stretch where its faces come short of the
/// band. Where they lie flat there, their outward normals decided to agree,
/// they run on to opposite sides, and nothing is asked. Otherwise one may lie
/// over the other, and two that close between the ends may pass through each
/// other at a point that no vertex reads. So each piece that is neither past
/// the band nor flat has to lie in a run from an end of the edge along which
/// the faces open steadily: the most they close by over it, from any point to
/// a later one, is decided within ε.
///
/// **Where a wall narrows to a point at a vertex the run starts where it is
/// wider than ε.** Every point of the wall over the stretch skipped is a mean
/// of its net's rows there, each decided within ε of the edge, and the edge
/// lies on the other face: so the two pass each other by no more than ε
/// there, at any angle, which contradicts nothing ([tolerance.epsilon]). A
/// fall past that stretch is counted whole, from where it starts.
///
/// **How long they take to open is read by nothing**, as how long a crease
/// stays short is not (C7): faces that lie on each other from the end, for
/// half the edge, are no farther from ones that open at a high order than
/// the band tells apart.
///
/// **A run ends where the faces close, and never at a piece decided past the
/// band**, which a member of a box may reach before its box does. A piece is
/// halved where it is short in no run, and where it lies in the way of one
/// that is and closes by more than its share of ε. So no run stops at a sum
/// of small falls that nothing halves. One run is enough for a short piece,
/// so what is halved is in the way from the end that has the less in it: a
/// side that no halving clears comes to have the more.
///
/// Nothing is recorded where it answers `Ok`, which holds of every member of
/// a box.
///
/// # Errors
///
/// The reading of the first piece that lies in no such run, recorded.
pub(super) fn opens_from_ends<T: Decide>(
    cover: Vec<Piece<T>>,
    Folded {
        sign,
        senses_agree,
        ends,
    }: Folded,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Result<(), Indeterminate> {
    let mut read: Vec<Paced<T>> = cover
        .into_iter()
        .map(|p| {
            Paced::of(
                aside(|| with_zeros(&p, arms, faces, band)).unwrap_or(p),
                sign,
            )
        })
        .collect();
    read.sort_by_key(|p| p.piece.key());
    let within = |fall: T| is_zero(aside(|| touch(fall, None, arms.touching, band)));
    let clear = |p: &Paced<T>| {
        aside(|| classify(&p.piece, arms, faces, band)).crossing() == Some(sign)
            || p.piece.lies_flat(senses_agree, arms.touching.below(), band)
    };
    let mut spent = read.len();
    loop {
        let n = read.len();
        // How many pieces from the end that `way` starts at lie in its run.
        let run = |way: Way| -> usize {
            let mut order: Vec<&Paced<T>> = read.iter().collect();
            if way == End::Finish {
                order.reverse();
            }
            let tip = match ends {
                Ends::Vertices => order.iter().take_while(|p| p.at_the_edge(band)).count(),
                Ends::None => 0,
            };
            let mut closed = T::zero();
            let holds = |k: usize| -> bool {
                let across = if k == tip {
                    Some(T::zero())
                } else {
                    joint([order[k - 1], order[k]], sign, way)
                };
                let fall = order[k].fall(sign, way).zip(across);
                fall.is_some_and(|(fall, across)| {
                    closed = closed + fall + across;
                    order[k].piece.open.is_none() && within(closed)
                })
            };
            match ends {
                Ends::Vertices => tip + (tip..n).map(holds).take_while(|&held| held).count(),
                Ends::None => 0,
            }
        };
        let (start, finish) = (run(End::Start), run(End::Finish));
        let short: Vec<usize> = (start..n.saturating_sub(finish))
            .filter(|&k| !stands(&read, k, |p| p.piece.open, clear))
            .collect();
        let Some(&first) = short.first() else {
            return Ok(());
        };
        let closes = |k: usize, way: Way| {
            let fall = read[k].fall(sign, way);
            fall.is_none_or(|fall| !within(fall * T::integer(n)))
        };
        // What lies in the way of each short piece's run, from the end with
        // the less of it, and from both where they have as much.
        let [from_start_closes, from_finish_closes] =
            [End::Start, End::Finish].map(|way| (0..n).map(|k| closes(k, way)).collect::<Vec<_>>());
        let count = |over: &[bool]| over.iter().filter(|&&closes| closes).count();
        let (mut before, mut after) = (0, n);
        for &k in &short {
            let (from_start, from_finish) = (
                count(&from_start_closes[..k]),
                count(&from_finish_closes[k + 1..]),
            );
            if from_start <= from_finish {
                before = before.max(k);
            }
            if from_finish <= from_start {
                after = after.min(k + 1);
            }
        }
        let halved: Vec<bool> = (0..n)
            .map(|k| {
                let in_the_way =
                    (k < before && from_start_closes[k]) || (k >= after && from_finish_closes[k]);
                // An end is halved on, as far as its wall may still be wide.
                let deepest = match ends {
                    Ends::Vertices if k == 0 || k + 1 == n => END_DEPTH,
                    _ => DEPTH,
                };
                read[k].piece.depth < deepest
                    && norm_bounds(&read[k].piece).is_ok()
                    && (short.contains(&k) || in_the_way)
            })
            .collect();
        let round = halved.iter().filter(|&&halve| halve).count();
        if round == 0 || spent + 2 * round > READS {
            let piece = &read[first].piece;
            return Err(match aside(|| classify(piece, arms, faces, band)) {
                PieceRead::Undecided(_) => record_undecided(piece, arms, faces, band),
                PieceRead::Crossing(_) | PieceRead::Touching => {
                    crate::dihedral_side::unread(ContactRead::Opens, band)
                }
            });
        }
        spent += 2 * round;
        read = read
            .into_iter()
            .zip(halved)
            .flat_map(|(p, halve)| if halve { p.halves().into() } else { vec![p] })
            .collect();
    }
}
