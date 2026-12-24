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
//! A dip that comes back to the sign it left is no change.
//!
//! Where the changes are, and how the faces stand there, is a selection
//! (`geom-core` README, DL5.3): it is read on the value channel, so a dual
//! has its base's, and only the place is formed at the build's scalar.

use geom::{Curve3, Surface};
use geom_core::{Band, Decide, Indeterminate, NonzeroSign, Real, Vec3};

use super::{
    Along, BVec, Bern, ContactArms, ContactRead, DEPTH, Directions, Piece, PieceRead, explore,
    spline_cover,
};

/// How many times a bracket is halved: a place within `2^-40` of its knot
/// span, which the Newton step then squares.
const HALVINGS: u32 = 40;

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
}

impl<T: Real> Bern<T> {
    /// The polynomial's value at `x`.
    fn at(&self, x: T) -> T {
        let mut c = self.0.clone();
        while c.len() > 1 {
            for i in 0..c.len() - 1 {
                c[i] = c[i] + (c[i + 1] - c[i]) * x;
            }
            c.pop();
        }
        c[0]
    }
}

fn vec_at<T: Real>(v: &BVec<T>, x: T) -> Vec3<T> {
    Vec3::new(v[0].at(x), v[1].at(x), v[2].at(x))
}

/// **Every change of a crease's sign along an edge** beside a spline
/// face, in the carrier's order; `None` where the edge is no row of the
/// faces' charts ([`spline_cover`]), and between two analytic faces.
///
/// # Errors
///
/// The cover's own escalation, and one with no margin where a change has
/// no single place: the sine jumps between two pieces, or passes through
/// zero too flat for its slope to say where.
pub(crate) fn changes_over<T: Decide>(
    faces: [(&Surface<T>, Option<&crate::Pcurve<T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Vec<ChangeThere<T>>, Indeterminate>> {
    if super::conic_reaches([faces[0].0, faces[1].0], carrier) {
        return None;
    }
    let cover = spline_cover(faces, span, band)?;
    Some(cover.and_then(|cover| changes_of(cover, arms, band)))
}

fn changes_of<T: Decide>(
    first: Vec<Piece<T>>,
    arms: ContactArms<'_, T>,
    band: Band,
) -> Result<Vec<ChangeThere<T>>, Indeterminate> {
    let first_cuts = first.clone();
    let read = explore(first, arms, None, band);
    let crossings: Vec<(&Piece<T>, NonzeroSign)> = read
        .iter()
        .filter_map(|(p, got): &(Piece<T>, PieceRead)| got.crossing().map(|sign| (p, sign)))
        .collect();
    let changes = crossings
        .windows(2)
        .filter(|w| w[0].1 != w[1].1)
        .map(|w| {
            place(&first_cuts, w[0], w[1])
                .ok_or_else(|| crate::dihedral_side::unread(ContactRead::Crossing, band))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut there: Vec<ChangeThere<T>> = changes.iter().map(|&(there, _)| there).collect();
    if changes.iter().any(|&(_, runs_back)| runs_back) {
        there.reverse();
    }
    Ok(there)
}

/// The place between the piece `before`, whose crossing has its sign, and
/// `after`, whose has the other, where the sine passes through zero; and
/// whether the cover runs against the carrier there, as a row walked
/// against it does.
fn place<T: Decide>(
    first_cuts: &[Piece<T>],
    (before, sign): (&Piece<T>, NonzeroSign),
    (after, other): (&Piece<T>, NonzeroSign),
) -> Option<(ChangeThere<T>, bool)> {
    let (from, to) = (before.end_key(), after.key());
    let whole = 1_u64 << DEPTH;
    first_cuts
        .iter()
        .filter(|cut| (from.0..=to.0).contains(&cut.origin))
        .find_map(|cut| {
            let lo = if cut.origin == from.0 { from.1 } else { 0 };
            let hi = if cut.origin == to.0 { to.1 } else { whole };
            let directions = cut.directions.as_deref()?;
            let num = root(&directions.sine, sign, (lo, hi))?;
            let end = |x: T| cut.map.at(x).point_value();
            let runs_back = end(T::zero())? > end(T::one())?;
            let there = ChangeThere {
                place: ChangePlace {
                    cut: cut.origin,
                    num,
                },
                past: if runs_back { sign } else { other },
                faces: directions.at(share(num)),
            };
            Some((there, runs_back))
        })
}

/// `num / 2^HALVINGS`: whole numbers below `2^53`, so each is exact.
fn share<T: Real>(num: u64) -> T {
    T::integer(num) / T::integer(1_u64 << HALVINGS)
}

/// One step of Newton's rule from `x` toward `sine`'s zero.
fn step<T: Real>(sine: &Bern<T>, x: T) -> T {
    x - sine.at(x) / sine.derivative().at(x)
}

/// The part of `[lo, hi] / 2^DEPTH` where `sine` leaves `sign`; `None`
/// where it keeps it there, or its slope does not say where it leaves.
fn root<T: Decide>(sine: &Bern<T>, sign: NonzeroSign, (lo, hi): (u64, u64)) -> Option<u64> {
    let values = Bern(
        sine.0
            .iter()
            .map(|c| c.point_value())
            .collect::<Option<Vec<f64>>>()?,
    );
    let holds = |n: u64| {
        let value = values.at(share(n));
        match sign {
            NonzeroSign::Positive => value > 0.0,
            NonzeroSign::Negative => value < 0.0,
        }
    };
    let shift = HALVINGS - u32::from(DEPTH);
    let (mut lo, mut hi) = (lo << shift, hi << shift);
    if lo >= hi || holds(hi) {
        return None;
    }
    let bracket = share::<f64>(lo)..=share(hi);
    while hi - lo > 1 {
        let middle = lo + (hi - lo) / 2;
        if holds(middle) {
            lo = middle;
        } else {
            hi = middle;
        }
    }
    bracket.contains(&step(&values, share(hi))).then_some(hi)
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
    faces: [(&Surface<T>, Option<&crate::Pcurve<T>>); 2],
    span: (T, T),
    place: ChangePlace,
    band: Band,
) -> Option<Result<T, Indeterminate>> {
    let cover = match spline_cover(faces, span, band)? {
        Ok(cover) => cover,
        Err(cause) => return Some(Err(cause)),
    };
    let cut = cover.iter().find(|cut| cut.origin == place.cut)?;
    let sine = &cut.directions.as_deref()?.sine;
    Some(Ok(cut.map.at(step(sine, share(place.num)))))
}

impl<T: Decide> Directions<T> {
    /// The two faces at `x` of the first cut.
    fn at(&self, x: T) -> [NormalThere<T>; 2] {
        let along = vec_at(&self.tangent, x).norm();
        let weight = self.weight.at(x);
        self.normals.each_ref().map(|normal| match normal {
            &Along::Plane([x, y, z]) => NormalThere {
                normal: Vec3::new(x, y, z),
                run: None,
            },
            Along::Chart(normal) => {
                let normal = vec_at(normal, x);
                NormalThere {
                    normal: normal.normalize(),
                    run: Some(normal.norm() / along / (weight * weight)),
                }
            }
        })
    }
}
