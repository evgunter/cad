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
//!   directions do, so far from a tie that nothing is decided. Near a half
//!   turn it says nothing, and the other two pairs then turn opposite
//!   ways only if one of them was not read.
//! - Where all three are apart, their directions' triangle orders them: its
//!   area is at least that of a 60°, 60°, 240° one.

use geom_core::{Band, Decide, NonzeroSign, Real, Vec3};

use super::at_least;
use super::edge::{EdgeRun, EdgeSide, EdgeSideRefusal, FaceAt, Unread, edge_side};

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
    /// Together with one of its bounds over the whole part where both run.
    Along(Bound),
    /// Clear of one of its bounds along the face's normal, and to neither
    /// side of it ([`EdgeSide::Over`]). The two are not one edge: seen along
    /// the normal the edge is on the bound, and in space it is off it.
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
    /// By their directions: left or right, unread near a half turn.
    Far(Option<bool>),
    /// Not at all: the two run together.
    Together,
    /// Not at all: one leaves over the other.
    Over,
}

/// **Whether `edge` leaves the corner's point inside the corner** swept
/// counterclockwise about the normal of the `face` it lies in, from the
/// first of `bounds` to the second (module docs). The pair of bounds is read last, and not where the two
/// pairs before it order all three.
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
            EdgeSide::Apart => {
                let (from, to) = (heading(from), heading(to));
                // Past 120° the sine is no surer than the directions are.
                let short = at_least(from.dot(to), -T::Value::one() / T::Value::integer(2));
                Turn::Far(if short {
                    certain_sign(normal.dot(from.cross(to)))
                } else {
                    None
                })
            }
        })
    };
    let after = turn(first, edge)?;
    match after {
        Turn::Together => return Ok(Holds::Along(Bound::First)),
        Turn::Over => return Ok(Holds::Over(Bound::First)),
        Turn::Near(_) | Turn::Far(_) => {}
    }
    let before = turn(edge, second)?;
    match before {
        Turn::Together => return Ok(Holds::Along(Bound::Second)),
        Turn::Over => return Ok(Holds::Over(Bound::Second)),
        Turn::Near(_) | Turn::Far(_) => {}
    }
    let left = match (after, before) {
        (Turn::Near(a), Turn::Near(b)) if a == b => a,
        _ => {
            let across = turn(second, first)?;
            match across {
                Turn::Together => return Ok(Holds::OneBound),
                // The corner's bounds are both in its face.
                Turn::Over => return Err(Unread::Direction.into()),
                Turn::Near(_) | Turn::Far(_) => {}
            }
            match [after, before, across] {
                // One near pair stands apart from the third edge.
                [Turn::Near(left), Turn::Far(_), Turn::Far(_)]
                | [Turn::Far(_), Turn::Near(left), Turn::Far(_)]
                | [Turn::Far(_), Turn::Far(_), Turn::Near(left)] => left,
                [Turn::Far(_), Turn::Far(_), Turn::Far(_)] => {
                    let [a, d, b] = [first, edge, second].map(heading);
                    certain_sign(normal.dot(a.cross(d) + d.cross(b) + b.cross(a)))
                        .ok_or(Unread::Direction)?
                }
                turns => most(turns).ok_or(Unread::Direction)?,
            }
        }
    };
    Ok(if left { Holds::In } else { Holds::Out })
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

/// Which way two of three turns go and the third does not: three turns of
/// under a half turn that all go one way go round no point.
fn most(turns: [Turn; 3]) -> Option<bool> {
    let count = |way| {
        turns
            .iter()
            .filter(|t| matches!(t, Turn::Near(l) | Turn::Far(Some(l)) if *l == way))
            .count()
    };
    match (count(true), count(false)) {
        (2, _) => Some(true),
        (_, 2) => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod rows;
