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
//! A dip that comes back to the sign it left is no change.
//!
//! Where the changes are, and how the faces stand there, is a selection
//! (`geom-core` README, DL5.3): it is read on the value channel, so a dual
//! has its base's, and only the place is formed at the build's scalar.

use geom::{Curve3, Surface};
use geom_core::{Band, Decide, Indeterminate, NonzeroSign, Real, Vec3};

use crate::EdgeEnd;

use super::{
    Along, AlongFaces, BVec, Bern, ContactArms, ContactRead, DEPTH, Directions, END_DEPTH,
    HeldImage, Piece, PieceRead, PosedRow, explore, round_cover, row_pieces,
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
/// the edge is the vertex's ([`near_end`]), and a piece no farther than
/// that is passed over. `None` as [`changes_over`]; `Some(None)` where no
/// piece decides.
pub(crate) fn crossing_beside<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    end: EdgeEnd,
    band: Band,
) -> Option<Option<NonzeroSign>> {
    let Ok((first_cuts, read)) = explored(faces, carrier, span, arms, band)? else {
        return Some(None);
    };
    // The piece's own end that is the farther from the edge's `end`.
    let far = |piece: &Piece<T>| {
        let part = match end {
            EdgeEnd::Start => piece.num + 1,
            EdgeEnd::Finish => piece.num,
        };
        let cut = first_cuts.iter().find(|cut| cut.origin == piece.origin)?;
        let part = T::integer(part) / T::integer(1_u64 << piece.depth);
        Some(cut.map.at(part))
    };
    let decides = |(piece, got): &(Piece<T>, PieceRead)| {
        let sign = got.crossing()?;
        (!far(piece).is_some_and(|t| near_end(carrier, span, t, end, band))).then_some(sign)
    };
    Some(match end {
        EdgeEnd::Start => read.iter().find_map(decides),
        EdgeEnd::Finish => read.iter().rev().find_map(decides),
    })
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
    let round =
        |face: &Surface<T>| !matches!(face, Surface::Plane { .. }) && face.spline_chart().is_none();
    match (round(plus), round(minus)) {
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
        _ => row_pieces(faces, carrier, span, band),
    }
}

/// The first cuts of an edge's [`cover`], and its pieces as they are read
/// ([`explore`]).
type Explored<T> = (Vec<Piece<T>>, Vec<(Piece<T>, PieceRead)>);

/// [`cover`], and each of its pieces read.
fn explored<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<'_, T>,
    band: Band,
) -> Option<Result<Explored<T>, Indeterminate>> {
    let cover = match cover(faces, carrier, span, band)? {
        Ok(cover) => cover,
        Err(cause) => return Some(Err(cause)),
    };
    let along = AlongFaces {
        faces: [faces[0].0, faces[1].0],
        carrier,
        span,
    };
    let along = super::conic_reaches(along.faces, carrier).then_some(along);
    let read = explore(cover.clone(), arms, along, END_DEPTH, band);
    Some(Ok((cover, read)))
}

/// **Every change of a crease's sign along an edge**, in the carrier's
/// order, each with its own answer; `None` where no cover reaches the edge
/// ([`cover`]).
///
/// # Errors
///
/// The cover's own escalation; and of one change, one with no margin where
/// it has no single place: the sine jumps between two pieces, or passes
/// through zero too flat for its slope to say where.
pub(crate) fn changes_over<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<crate::EachChange<ChangeThere<T>, Indeterminate>> {
    let read = explored(faces, carrier, span, arms, band)?;
    Some(read.map(|(first_cuts, read)| changes_of(&first_cuts, &read, band)))
}

fn changes_of<T: Decide>(
    first_cuts: &[Piece<T>],
    read: &[(Piece<T>, PieceRead)],
    band: Band,
) -> Vec<Result<ChangeThere<T>, Indeterminate>> {
    let crossings: Vec<(&Piece<T>, NonzeroSign)> = read
        .iter()
        .filter_map(|(p, got): &(Piece<T>, PieceRead)| got.crossing().map(|sign| (p, sign)))
        .collect();
    crossings
        .windows(2)
        .filter(|w| w[0].1 != w[1].1)
        .map(|w| {
            place(first_cuts, w[0], w[1])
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
                beside: (before.depth.max(after.depth) > DEPTH).then(|| {
                    if share::<f64>(num) < 0.5 {
                        EdgeEnd::Start
                    } else {
                        EdgeEnd::Finish
                    }
                }),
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

    /// Two walls of degree 1 over the row through `row`, each stepping off
    /// it by its own step at every point, and the changes along it.
    fn read<T: Decide>(
        row: [[f64; 3]; 3],
        [plus, minus]: [[[f64; 3]; 3]; 2],
    ) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
        beside(row, plus, Err(minus))
    }

    /// The changes along `row` between the wall that steps off it by `step`
    /// and, as its minus face, an analytic one or a second wall.
    fn beside<T: Decide>(
        row: [[f64; 3]; 3],
        step: [[f64; 3]; 3],
        other: Result<Surface<T>, [[f64; 3]; 3]>,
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
        let plus = wall(step);
        let minus = other.unwrap_or_else(wall);
        let carrier = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(along(), row.map(point).to_vec(), vec![T::one(); 3]).unwrap(),
        ));
        let span = (T::zero(), c(2.0));
        let band = Band::linear(Tol::witness()).unwrap();
        let held = [&plus, &minus].map(|wall| {
            let image = crate::Pcurve::iso_row(T::zero(), span, span);
            wall.spline_chart().map(|_| {
                crate::PcurveCache::certify(image, span.0, span.1, &carrier, wall, band).unwrap()
            })
        });
        let arm = geom_core::test_support::fixture_lever(T::one());
        changes_over(
            [
                (&plus, held[0].as_ref().map(HeldImage::of)),
                (&minus, held[1].as_ref().map(HeldImage::of)),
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
        .and_then(|changes| changes.into_iter().collect())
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
                let step = ends.map(|z| [0.0, 1.0, z]);
                super::tests::beside(ruling, step, Ok(tube.clone())).expect("read")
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

    /// **A lean in the band has no change**, as no crossing is decided on
    /// either side of one. Whether the edge has a class there is asked by
    /// the reading of its class.
    #[test]
    fn a_lean_in_the_band_has_no_change() {
        fn case<T: Decide>() {
            let eps = Tol::witness().eps();
            let count = |lean: f64| round_rim::<T>([0.0, lean], TURN).map(|c| c.len());
            assert_eq!(count(0.3 * eps).unwrap(), 0, "tangent");
            assert_eq!(count(4.0 * eps).unwrap(), 0, "in the band");
            // The faces' own arm, their radius, is the least.
            let long = round_rim_at::<T>([0.0, 4.0 * eps], TURN, 1e3).unwrap();
            assert!(long.is_empty(), "at a longer reach");
            assert_eq!(count(100.0 * eps).unwrap(), 2, "past it");
        }
        case::<f64>();
        case::<Interval>();
    }
}
