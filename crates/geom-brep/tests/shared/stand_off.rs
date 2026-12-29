//! **The exact stand-off of a point from a plane as stored**, the oracle
//! the far-stated rows judge a section by: `(p − q)·n` over the stored
//! `f64`s as an exact expansion ([`Expansion::difference_dot`]), rounded
//! once at the end.

use geom::Frame;
use geom_core::Point3;
use geom_core::exact::Expansion;

/// `p`'s exact stand-off from the plane through `q` with normal `n`,
/// positive on `n`'s side.
pub(crate) fn exact(p: [f64; 3], q: [f64; 3], n: [f64; 3]) -> f64 {
    Expansion::difference_dot(p, q, n).estimate()
}

/// `p`'s exact stand-off from the plane of `frame` (its origin and axis).
pub(crate) fn from_frame(frame: &Frame<f64>, p: Point3<f64>) -> f64 {
    let (q, n) = (frame.origin(), frame.axis());
    exact([p.x, p.y, p.z], [q.x, q.y, q.z], [n.x, n.y, n.z])
}
