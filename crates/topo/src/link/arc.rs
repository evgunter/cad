//! **A face's part of a point: arcs between real edges**
//! (`crates/topo/src/link/README.md`, "A face's arcs").
//!
//! A face's boundary passes a point some number of times, at one vertex or
//! at several, or along an edge that the point lies inside. Each pass
//! *leaves* the point along one ray, with the face on its left about the
//! outward normal, and *comes back* along another. The face's directions
//! there are arcs: from each leaving ray counterclockwise to the first ray
//! by which any pass comes back ([`first_back`]). An arc's ends are always edges
//! of the solid, and nothing divides it.
//!
//! What a corner spans between its own two edges is not that: where another
//! pass comes between them, the corner's sector holds directions that are
//! no part of the face.

use geom_core::ladder::{FreeOf, Undecided, argmin_decided};
use geom_core::{Decide, Point3, Sign, Vec3};

use super::picture::Picture;
use super::{TouchUnread, turn_unread};

/// Where a direction from `p` lies, turning counterclockwise about the
/// face's outward normal from a reference ray: on it, strictly left of
/// it, straight back, or strictly right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Turn {
    /// Along the reference ray.
    Ahead,
    /// Strictly left of it, under half a turn round.
    Left,
    /// Straight back, half a turn round.
    Back,
    /// Strictly right of it, past half a turn round.
    Right,
}

/// **`q`'s turn about `p` from the ray along `start`**, in the plane of
/// outward normal `m`.
///
/// # Errors
///
/// [`TouchUnread::PieceInBand`], where its side or its lead is in band.
pub(super) fn turn_from<T: Decide, R: Picture<T>>(
    p: Point3<T>,
    m: Vec3<T>,
    start: R,
    q: R,
    rd: R::On,
) -> Result<Turn, TouchUnread> {
    Ok(match start.turn(p, m, q, rd).ok() {
        Some(Sign::Positive) => Turn::Left,
        Some(Sign::Negative) => Turn::Right,
        Some(Sign::Zero) => match start.ahead(p, q, rd).ok() {
            Some(Sign::Positive) => Turn::Ahead,
            Some(Sign::Negative) => Turn::Back,
            _ => return Err(TouchUnread::PieceInBand),
        },
        None => return Err(TouchUnread::PieceInBand),
    })
}

/// **The order of two rays' turns about `p`**, each with its turn from one
/// reference ([`turn_from`]): the turn first, then the side within one
/// turn's half-plane. It keeps why a side read nothing: the decided argmin
/// of [`first_back`] classifies it ([`turn_unread`]), so a poisoned reading
/// stops it rather than being superseded by a candidate that closes the
/// question.
pub(super) fn turn_order<T: Decide, R: Picture<T>>(
    p: Point3<T>,
    m: Vec3<T>,
    rd: R::On,
    a: (Turn, R),
    b: (Turn, R),
) -> Result<core::cmp::Ordering, Undecided<TouchUnread>> {
    use core::cmp::Ordering::{Equal, Greater, Less};
    if a.0 != b.0 {
        return Ok(a.0.cmp(&b.0));
    }
    if matches!(a.0, Turn::Ahead | Turn::Back) {
        return Ok(Equal);
    }
    match a.1.turn(p, m, b.1, rd) {
        Ok(Sign::Positive) => Ok(Less),
        Ok(Sign::Negative) => Ok(Greater),
        Ok(Sign::Zero) => Ok(Equal),
        Err(why) => Err(turn_unread::<T>(why)),
    }
}

/// **How a ray that comes back along the leaving ray ends its arc**: what
/// no first-order reading says, and the caller reads by what the two edges
/// are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tie {
    /// A full turn on: the two sides of one edge, a slit's two edges round
    /// its tip, or a cusp whose face is the turn round outside it.
    FullTurn,
    /// At its start: a cusp whose face is the horn between the two edges,
    /// of no width at first order.
    AtStart,
}

/// A ray by which the face's boundary comes back ([`first_back`]).
#[derive(Clone, Copy, Debug)]
pub(super) enum Coming<R> {
    /// Along this ray.
    Along(R),
    /// Straight back from the leaving ray, by structure: the point lies
    /// inside the one edge that both are of.
    Straight,
}

/// The ray that ends an arc ([`first_back`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Back {
    /// This one of the rays that come back, the first in their order where
    /// several lie along each other, at this turn from the leaving ray.
    At(usize, Turn),
    /// None of them before a full turn: every one comes back along the
    /// leaving ray.
    FullTurn,
}

/// **The first of the rays `backs` counterclockwise from the leaving ray
/// `out`** about the outward normal `m`: where the face that lies left of
/// `out` ends. A face that passes the point more than once does not end at
/// its own pass's ray where another pass comes back before it.
///
/// A ray back along `out` is ordered by `tie`, asked by its index. Two rays
/// back that lie along each other end the arc at one place, so the first
/// given stands for both.
///
/// # Errors
///
/// `tie`'s own, or [`TouchUnread::PieceInBand`] where a turn, or the order
/// of the two nearest, is in band.
pub(super) fn first_back<T: Decide, R: Picture<T>, E: From<TouchUnread>>(
    p: Point3<T>,
    m: Vec3<T>,
    out: R,
    backs: impl IntoIterator<Item = Coming<R>>,
    mut tie: impl FnMut(usize) -> Result<Tie, E>,
    rd: R::On,
) -> Result<Back, E> {
    let mut clear: Vec<(usize, (Turn, R))> = Vec::new();
    for (k, back) in backs.into_iter().enumerate() {
        let (turn, ray) = match back {
            Coming::Along(ray) => (turn_from(p, m, out, ray, rd)?, ray),
            // Its turn is all that is read of it.
            Coming::Straight => (Turn::Back, out),
        };
        if turn == Turn::Ahead {
            match tie(k)? {
                Tie::FullTurn => continue,
                Tie::AtStart => return Ok(Back::At(k, turn)),
            }
        }
        clear.push((k, (turn, ray)));
    }
    // Free of ties: two rays at one turn end the arc at one place.
    let cmp = |a: &(usize, (Turn, R)), b: &(usize, (Turn, R))| {
        turn_order(p, m, rd, a.1, b.1).map(|o| match o {
            core::cmp::Ordering::Less => Sign::Negative,
            core::cmp::Ordering::Equal => Sign::Zero,
            core::cmp::Ordering::Greater => Sign::Positive,
        })
    };
    let nearest = argmin_decided(clear, cmp, FreeOf::Ties).map_err(|unpicked| {
        unpicked.refusal(
            || unreachable!("free of ties, an argmin with no in-band pair picks"),
            // The turn, then the side within one turn's half-plane: a total
            // order, which ranks in no cycle.
            || unreachable!("the turn order ranks in no cycle"),
        )
    })?;
    Ok(nearest.map_or(Back::FullTurn, |(k, (turn, _))| Back::At(k, turn)))
}
