//! **Where a chain's tip stands, held as what the author wrote and the
//! steps since** (PATHS-DESIGN §2, "The state").
//!
//! A corner is computed from the numbers its steps gave and stored as a
//! cache of them (DESIGN `[intent.stored]`), so how the pen got there does
//! not add to its rounding: it is the last number written for each
//! coordinate and the displacements since, summed once ([`Real::sum`]).
//!
//! **What that does not bound.** Each displacement is rounded before it
//! comes here: a leg's at the size of the leg, and a swept arc's at its
//! radius. So is each turn of a heading, which the next leg carries over
//! its length. A nearly level leg until a height divides all of it by its
//! slope, so a 900 m leg (about 1e-13 m) and then one at 1:10000 may be
//! 1e-9 m out along the second.
//!
//! The heading is turned as a ray at each turn, and not read off a sum of
//! the angles: a sum near π is rounded at π's size, and a leg until a
//! height divides that by its slope too.
//!
//! The chain's vertices are stored by [`Place::point`], and what is built
//! between two vertices (a line's recorded chord, an arc's centre) reads
//! them there: a stored segment is what its two ends say.

use geom_core::{Point2, Real, Vec2};

use super::CoordinateAxis;

/// **A tip's position**: per coordinate, the number last written for it
/// and then what each step since has moved it by.
#[derive(Clone, Debug)]
pub(super) struct Place<T: Real>([Vec<T>; 2]);

/// A point that a step wrote, or one it took as stored (a traced
/// crossing, a fillet's trim): nothing has moved it since.
impl<T: Real> From<Point2<T>> for Place<T> {
    fn from(written: Point2<T>) -> Self {
        Self([vec![written.x], vec![written.y]])
    }
}

impl<T: Real> Place<T> {
    /// The point, each coordinate rounded once: where the chain stores
    /// its vertex.
    pub(super) fn point(&self) -> Point2<T> {
        let [x, y] = &self.0;
        Point2::new(T::sum(x), T::sum(y))
    }

    /// This place moved by `by`.
    pub(super) fn moved_by(&self, by: Vec2<T>) -> Self {
        let [mut x, mut y] = self.0.clone();
        x.push(by.x);
        y.push(by.y);
        Self([x, y])
    }

    /// This place with its coordinate on `axis` written as `at`.
    pub(super) fn written_at(mut self, axis: CoordinateAxis, at: T) -> Self {
        let [x, y] = &mut self.0;
        *axis.of([x, y]) = vec![at];
        self
    }

    /// How far the coordinate on `axis` is from `at`, signed toward it.
    pub(super) fn to_coordinate(&self, axis: CoordinateAxis, at: T) -> T {
        let [x, y] = &self.0;
        let mut terms = axis.of([x, y]).clone();
        terms.push(-at);
        -T::sum(&terms)
    }
}
