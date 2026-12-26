//! **Whether an edge out of a point leaves it inside a corner there**
//! (`crates/geom-core/README.md`, "The consumed extent", "Two edges out
//! of one point"): the one reading of three edges out of one point, each
//! pair by [`edge_side`].
//!
//! The corner is swept counterclockwise about the face's normal from its
//! first bound to its second. Three edges out of a point, no two running
//! together, stand about it in one of two cyclic orders, and the third
//! edge is inside where the order is first bound, edge, second bound.
//!
//! **What orders them.** Take the pairs round the corner: the bound to the
//! edge, the edge to the other bound, that bound to the first. Each turns
//! left or right by its shorter turn, and the order is counterclockwise
//! where two of the three turn left. One pair within 60° orders the three
//! alone, the third edge standing apart from both.
//!
//! - A pair that leaves within 60° turns as its edges stand to each
//!   other, which [`edge_side`] proves ([`EdgeSide::Clear`]). No tangent
//!   orders it.
//! - A pair 60° or more apart ([`EdgeSide::Apart`]) turns as its
//!   directions do. That is asked only of a pair whose third edge is within
//!   60° of both, so it is no more than 120° apart and far from a tie at
//!   either end: nothing is decided.
//! - Where all three are apart, their directions' triangle orders them: its
//!   area is at least that of a 60°, 60°, 240° one.

use geom_core::{Band, Decide, NonzeroSign, Real, Vec3};

use super::at_least;
use super::edge::{EdgeRun, EdgeSide, EdgeSideRefusal, FaceAt, Unread, edge_side, keeps_aside};

/// One of a corner's two bounds: the first, which it is swept from, or
/// the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    /// The bound the corner is swept from.
    First,
    /// The bound it is swept to.
    Second,
}

/// Where [`corner_holds`] reads an edge against a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// Inside it.
    In,
    /// Outside it.
    Out,
    /// Together with one of its bounds over the whole part where both run:
    /// the first, where it runs along both, whose corner is then nothing or
    /// the whole turn ([`Self::OneBound`]).
    Along(Bound),
    /// Clear of one of its bounds along the face's normal, and to neither
    /// side of it ([`EdgeSide::Over`]). The two are not one edge: seen along
    /// the normal the edge is on the bound, and in space it is off it. The
    /// first bound where it stands so to both.
    Over(Bound),
    /// Apart from both bounds, which run together over the whole part
    /// where both run: one edge, about which the corner is nothing or the
    /// whole turn. The edges do not say which.
    OneBound,
}

/// How a pair of edges turns, the first to the second.
#[derive(Clone, Copy)]
enum Turn {
    /// By their edges, within 60°: left or right.
    Near(bool),
    /// By their directions, 60° or more apart.
    Far,
    /// Not at all: the two run together.
    Together,
    /// Not at all: one leaves over the other.
    Over,
}

/// **Whether `edge` leaves the corner's point inside the corner** swept
/// counterclockwise about the normal of the `face` it lies in, from the
/// first of `bounds` to the second (module docs). The pair of bounds is
/// read last, and not where the two pairs before it order all three.
///
/// # Errors
///
/// The refusal of a pair read, [`EdgeSideRefusal`].
pub fn corner_holds<T: crate::ScalarLanes>(
    edge: &EdgeRun<T>,
    bounds: [&EdgeRun<T>; 2],
    face: FaceAt<'_, T>,
    band: Band,
) -> Result<Holds, EdgeSideRefusal> {
    let normal = face.normal.map(Real::without_tangent).normalize();
    let [first, second] = bounds;
    let turn = |from: &EdgeRun<T>, to: &EdgeRun<T>| {
        Ok::<_, EdgeSideRefusal>(match edge_side(to, from, face, band)? {
            EdgeSide::Clear(clear) => Turn::Near(clear.side() == NonzeroSign::Positive),
            EdgeSide::Together(_) => Turn::Together,
            EdgeSide::Over(_) => Turn::Over,
            EdgeSide::Apart => Turn::Far,
        })
    };
    let after = turn(first, edge)?;
    match after {
        Turn::Together => return Ok(Holds::Along(Bound::First)),
        Turn::Over => return Ok(Holds::Over(Bound::First)),
        Turn::Near(_) | Turn::Far => {}
    }
    let before = turn(edge, second)?;
    match before {
        Turn::Together => return Ok(Holds::Along(Bound::Second)),
        Turn::Over => return Ok(Holds::Over(Bound::Second)),
        Turn::Near(_) | Turn::Far => {}
    }
    let left = match (after, before) {
        (Turn::Near(a), Turn::Near(b)) if a == b => a,
        _ => {
            let across = turn(second, first)?;
            match across {
                Turn::Together => return Ok(Holds::OneBound),
                // The corner's bounds are both in its face.
                Turn::Over => return Err(Unread::OffFace.into()),
                Turn::Near(_) | Turn::Far => {}
            }
            match [after, before, across] {
                // One near pair stands apart from the third edge.
                [Turn::Near(left), Turn::Far, Turn::Far]
                | [Turn::Far, Turn::Near(left), Turn::Far]
                | [Turn::Far, Turn::Far, Turn::Near(left)] => left,
                [Turn::Far, Turn::Far, Turn::Far] => {
                    let [a, d, b] = [first, edge, second].map(heading);
                    certain_sign(normal.dot(a.cross(d) + d.cross(b) + b.cross(a)))
                        .ok_or(Unread::Direction)?
                }
                // Three turns of under a half turn that all go one way go
                // round no point: two go the way of the order.
                turns => {
                    let pairs = [(first, edge), (edge, second), (second, first)];
                    let mut left = 0;
                    for (turn, (from, to)) in turns.into_iter().zip(pairs) {
                        let goes_left = match turn {
                            Turn::Near(left) => left,
                            _ => certain_sign(normal.dot(heading(from).cross(heading(to))))
                                .ok_or(Unread::Direction)?,
                        };
                        left += usize::from(goes_left);
                    }
                    left >= 2
                }
            }
        }
    };
    Ok(if left { Holds::In } else { Holds::Out })
}

/// **Whether `edge` is shown to stay outside the corner from the point as
/// far as the parameter `to`**, but for what of it is within the band of the
/// point. [`corner_holds`] says where it leaves, up to where it first stands
/// clear of each bound; an edge that leaves outside may bend round over the
/// face past that. This also shows that it does not on the way to `to`,
/// by how far the three can turn up to there. `false` is no proof that it
/// does.
///
/// The corner is the face's as its two bounds run: an edge of the face that
/// is not one of them is not read.
pub fn keeps_outside<T: crate::ScalarLanes>(
    edge: &EdgeRun<T>,
    to: T::Value,
    bounds: [&EdgeRun<T>; 2],
    face: FaceAt<'_, T>,
    band: Band,
) -> bool {
    let normal = face.normal.map(Real::without_tangent).normalize();
    let cut = edge.value().as_far_as(to);
    matches!(corner_holds(edge, bounds, face, band), Ok(Holds::Out))
        && bounds
            .iter()
            .all(|bound| keeps_aside(&cut, &bound.value(), normal, band))
}

/// The edge's unit direction out of the point, on the value channel.
fn heading<T: Decide>(edge: &EdgeRun<T>) -> Vec3<T::Value> {
    let edge = edge.value();
    edge.heading(edge.outward().0)
}

/// Whether `x` is positive or negative, where that is certain.
fn certain_sign<V: Decide>(x: V) -> Option<bool> {
    let (up, down) = (at_least(x, V::zero()), at_least(V::zero(), x));
    (up != down).then_some(up)
}

#[cfg(test)]
mod rows;
