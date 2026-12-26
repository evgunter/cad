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
//! A change lies between two pieces of the cover ([`explore`])
//! that are decided crossings of opposite sign, and nothing decided a
//! crossing between them. Its place is where the sine, a polynomial on
//! the row's knot span, passes through zero there: bisected to a dyadic
//! part of the span ([`ChangePlace`]), and then stepped once by Newton's
//! rule at the scalar ([`place_at`]), whose derivative is the root's own.
//! A dip that comes back to the sign it left is no change.
//!
//! Where the changes are, and how the faces stand there, is a selection
//! (`geom-core` README, DL5.3): it is read on the value channel, so a dual
//! has its base's, and only the place is formed at the build's scalar.

use geom::{Curve3, Surface};
use geom_core::{Band, Decide, Indeterminate, NonzeroSign, Real, Vec3};

use crate::EdgeEnd;

use super::{
    Along, Asked, BVec, Bern, ContactArms, ContactRead, DEPTH, Directions, END_DEPTH, HeldImage,
    Open, Piece, PieceRead, PosedRow, READS, TURN_DEPTH, aside, classify, norm_bounds, row_pieces,
    unread_throughout,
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
    /// The end of the edge it is within `2^-TURN_DEPTH` of its first cut
    /// from ([`TURN_DEPTH`]).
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
/// zero too flat for its slope to say where.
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
    let cover = row_pieces(faces, carrier, span, Asked::Contact, band)?;
    Some(cover.and_then(|cover| changes_of(cover, arms, band)))
}

/// **The pieces of a row's cover that the edge holds, each read**, in the
/// edge's order, every decision taken aside: which places there are is a
/// selection, and the class check 4 reads is recorded there.
///
/// A piece that could still be a crossing is halved as
/// [`super::decide_cover`] halves it, and one at an end of the edge on to
/// [`END_DEPTH`], which alone goes on past [`READS`] reads in all. A half's
/// crossing is read by its own norms, and not by its first cut's
/// ([`Piece::over_rows`]): a lean beside the corner a wall narrows to is to
/// be found here, and is left out only by what is read of its place
/// ([`crate::WedgeWalk::changes`]).
///
/// A cut whose pairing is open ([`Piece::open`]) shows no change: a turn
/// across it is between the pieces beside it, and has no place.
fn explore<T: Decide>(
    first: Vec<Piece<T>>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Vec<(Piece<T>, PieceRead)> {
    let origins = first.iter().map(|p| p.origin);
    let last = origins.max();
    let at_an_end = |p: &Piece<T>| {
        (p.origin == 0 && p.num == 0) || (Some(p.origin) == last && p.num + 1 == 1_u64 << p.depth)
    };
    let mut read: Vec<(Piece<T>, PieceRead)> = Vec::new();
    let mut round: Vec<Piece<T>> = first
        .into_iter()
        .filter(|p| p.open.is_none())
        .map(|p| Piece { whole: None, ..p })
        .collect();
    let mut spent = 0;
    while !round.is_empty() {
        spent += round.len();
        let mut undecided = Vec::new();
        for piece in round {
            let got = aside(|| classify(&piece, arms, None, band));
            let deepest = if at_an_end(&piece) { END_DEPTH } else { DEPTH };
            match got {
                PieceRead::Undecided(Open { cause, .. })
                    if piece.depth < deepest && norm_bounds(&piece).is_ok() =>
                {
                    let sides: Vec<NonzeroSign> = [NonzeroSign::Positive, NonzeroSign::Negative]
                        .into_iter()
                        .filter(|&side| !got.within(side))
                        .collect();
                    let adds = cause.margin.is_invalid()
                        || !(sides.is_empty()
                            || unread_throughout(&piece, &sides, arms, None, band));
                    if adds {
                        undecided.push((piece, cause));
                    } else {
                        read.push((piece, got));
                    }
                }
                _ => read.push((piece, got)),
            }
        }
        if spent + 2 * undecided.len() > READS {
            undecided.retain(|(piece, _)| at_an_end(piece));
        }
        round = undecided
            .into_iter()
            .flat_map(|(piece, cause)| piece.halves(piece.asks && cause.margin.is_invalid()))
            .collect();
    }
    read.sort_by_key(|(p, _)| p.key());
    read
}

fn changes_of<T: Decide>(
    first: Vec<Piece<T>>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
    let first_cuts = first.clone();
    let read = explore(first, arms, band);
    let crossings: Vec<(&Piece<T>, NonzeroSign)> = read
        .iter()
        .filter_map(|(p, got): &(Piece<T>, PieceRead)| got.crossing().map(|sign| (p, sign)))
        .collect();
    crossings
        .windows(2)
        .filter(|w| w[0].1 != w[1].1)
        .map(|w| {
            place(&first_cuts, w[0], w[1])
                .ok_or_else(|| crate::dihedral_side::unread(ContactRead::Crossing, band))
        })
        .collect()
}

/// The place between the piece `before`, whose crossing has its sign, and
/// `after`, whose has the other, where the sine passes through zero.
fn place<T: Decide>(
    first_cuts: &[Piece<T>],
    (before, sign): (&Piece<T>, NonzeroSign),
    (after, other): (&Piece<T>, NonzeroSign),
) -> Option<ChangeThere<T>> {
    let (from, to) = (before.end_key(), after.key());
    let whole = 1_u64 << END_DEPTH;
    first_cuts
        .iter()
        .filter(|cut| cut.open.is_none() && (from.0..=to.0).contains(&cut.origin))
        .find_map(|cut| {
            let lo = if cut.origin == from.0 { from.1 } else { 0 };
            let hi = if cut.origin == to.0 { to.1 } else { whole };
            let directions = cut.directions.as_deref()?;
            let num = root(&directions.sine, sign, (lo, hi))?;
            Some(ChangeThere {
                place: ChangePlace {
                    cut: cut.origin,
                    num,
                },
                past: other,
                beside: beside(first_cuts, cut.origin, num),
                faces: directions.at(step(&directions.sine, share(num))),
            })
        })
}

/// The end of the edge that the part `num` of the cut `origin` lies beside
/// ([`ChangeThere::beside`]).
fn beside<T: Real>(first_cuts: &[Piece<T>], origin: u32, num: u64) -> Option<EdgeEnd> {
    let near = 1_u64 << (HALVINGS - u32::from(TURN_DEPTH));
    let last = first_cuts.iter().map(|cut| cut.origin).max();
    if origin == 0 && num <= near {
        Some(EdgeEnd::Start)
    } else if Some(origin) == last && (1_u64 << HALVINGS) - num <= near {
        Some(EdgeEnd::Finish)
    } else {
        None
    }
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
    let cover = match row_pieces(faces, carrier, span, Asked::Contact, band)? {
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

/// **How far a face goes from the edge between the carrier's `t` and the edge's
/// `end`**, at most: its farthest point there from the edge's point at its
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
pub(crate) fn reach_past<T: Decide>(
    face: (&Surface<T>, Option<HeldImage<'_, T>>),
    span: (T, T),
    (t, end): (T, EdgeEnd),
    band: Band,
) -> Option<T> {
    let (chart, image) = super::wall(face.0, face.1)?;
    let row = PosedRow::of(chart, image.0, span, band)?.ok()?;
    let net = &row.row.chart;
    if net.control_counts().0 != 2 || !matches!(row.run, super::Run::Line) {
        return None;
    }
    let past = [
        row.place(0, t).at,
        match end {
            EdgeEnd::Start => T::zero(),
            EdgeEnd::Finish => T::one(),
        },
    ];
    let line = |j: usize| {
        let ends = row.row.row(j);
        let point = |[x, y, z, w]: [T; 4]| Vec3::new(x / w, y / w, z / w);
        let (a, b) = (point(ends[0]), point(ends[1]));
        let (w0, w1) = (ends[0][3], ends[1][3]);
        let skew = (w1 - w0).abs() / (T::from_f64(4.0) * w0.min(w1));
        (a, b, (b - a).norm() * skew)
    };
    let (a, b, own) = line(0);
    (1..net.control_counts().1)
        .map(line)
        .map(|(p, q, off)| {
            let apart = |s: T| ((p - a) * (T::one() - s) + (q - b) * s).norm();
            past.map(apart).into_iter().fold(T::zero(), T::max) + off + own
        })
        .reduce(T::max)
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

    /// Two walls of degree 1 over the row through `row`, each stepping off
    /// it by its own step at every point, and the changes along it.
    fn read<T: Decide>(
        row: [[f64; 3]; 3],
        steps: [[[f64; 3]; 3]; 2],
    ) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
        let c = T::from_f64;
        let knots = |runs: &[(f64, usize)]| {
            let run = |&(k, n): &(f64, usize)| (c(k), core::num::NonZeroUsize::new(n).unwrap());
            geom_core::spline::Knots::new(runs.iter().map(run).collect(), 1).unwrap()
        };
        let along = || knots(&[(0.0, 2), (1.0, 1), (2.0, 2)]);
        let point = |[x, y, z]: [f64; 3]| Point3::new(c(x), c(y), c(z));
        let wall = |step: [[f64; 3]; 3]| {
            let control = row.iter().zip(step).flat_map(|(&at, by)| {
                let off = [at[0] + by[0], at[1] + by[1], at[2] + by[2]];
                [point(at), point(off)]
            });
            Surface::Nurbs(Arc::new(
                geom::NurbsSurface::new(
                    along(),
                    knots(&[(0.0, 2), (1.0, 2)]),
                    control.collect(),
                    vec![T::one(); 6],
                )
                .unwrap(),
            ))
        };
        let [plus, minus] = steps.map(wall);
        let carrier = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(along(), row.map(point).to_vec(), vec![T::one(); 3]).unwrap(),
        ));
        let span = (T::zero(), c(2.0));
        let band = Band::linear(Tol::witness()).unwrap();
        let held = [&plus, &minus].map(|wall| {
            let image = crate::Pcurve::iso_row(T::zero(), span, span);
            crate::PcurveCache::certify(image, span.0, span.1, &carrier, wall, band).unwrap()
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

    /// **A sign that jumps at a knot is no place to end an edge.** Along a
    /// straight row one wall leans from above the other to below it, and
    /// the sine passes through zero halfway. Along a row that turns a corner
    /// at the knot, beside two walls that do not, the sine has one sign to
    /// the knot and the other from it and is nowhere zero: the walls lie
    /// flat nowhere, and the reading is refused. So it is where the sine
    /// starts past the knot at a few bands off zero, which leaves its first
    /// piece undecided: its polynomial is zero just before the knot, where
    /// the edge does not follow it. Red if a jump is given a place, or
    /// passes as no change.
    #[test]
    fn a_sign_that_jumps_at_a_knot_is_refused() {
        fn case<T: Decide>() {
            let straight = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
            let flat = [[0.0, 1.0, 0.0]; 3];
            let leans = [[0.0, -1.0, 0.5], [0.0, -1.0, 0.5], [0.0, -1.0, -0.5]];
            let turned = read::<T>(straight, [flat, leans]).expect("it passes through zero");
            assert_eq!(turned.len(), 1, "one change");

            let bent = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]];
            let walls = [[[1.0, 1.0, 0.0]; 3], [[0.0, 0.0, -1.0]; 3]];
            assert!(read::<T>(bent, walls).is_err(), "a jump has no place");

            let band = Band::linear(Tol::witness()).unwrap();
            let off = (3.0 * band.zero()).max(1e-9);
            let grows = [[off, 1.0, 1.0], [off, 1.0, 1.0], [1.0, 1.0, 1.0]];
            let from_near = read::<T>(bent, [grows, [[0.0, 0.0, -1.0]; 3]]);
            assert!(from_near.is_err(), "nor one that starts near zero");
        }
        case::<f64>();
        case::<Interval>();
    }
}
