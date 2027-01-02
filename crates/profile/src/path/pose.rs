//! **Where a chain's tip stands, held from what the author wrote**
//! (PATHS-DESIGN §2, "The state").
//!
//! An outline is rounded at the size of what its steps add, and not at
//! where it stands: it is a cache of its program, whose written numbers
//! fix its corners (DESIGN `[intent.stored]`). No step adds a rounding at
//! the sketch's distance from its origin, or at an arc's radius. The means
//! today:
//!
//! - each coordinate is the last number written there and one sum of the
//!   displacements since ([`Place`]);
//! - a swept arc's displacement is its chord, `2r·sin(θ/2)` along the
//!   heading turned `θ/2`, and does not pass through the centre
//!   (`verbs::tangent_arc_leg`);
//! - a heading is turned as a ray at each turn, and never read off a sum
//!   of the angles. A sum near π is rounded at π's size, and a nearly
//!   level leg until a height divides that by its slope.
//!
//! The chain's vertices are stored rounded once ([`Place::point`]), and
//! what is built between two vertices (a line's recorded chord, an arc's
//! centre) reads them there: a stored segment is what its two ends say.

use geom_core::{Point2, Real, Vec2};

use super::CoordinateAxis;

/// **A tip's position**: per coordinate, the number it last had written,
/// and how far the steps since have moved it, none where nothing has.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place<T: Real> {
    written: Point2<T>,
    moved: [Option<T>; 2],
}

/// A point that a step wrote, or one it took as stored (a traced
/// crossing, a fillet's trim): nothing has moved it since.
impl<T: Real> From<Point2<T>> for Place<T> {
    fn from(written: Point2<T>) -> Self {
        Self {
            written,
            moved: [None, None],
        }
    }
}

impl<T: Real> Place<T> {
    /// The point, each coordinate's sum rounded once: where the chain
    /// stores its vertex.
    pub(super) fn point(self) -> Point2<T> {
        let [x, y] = self.moved;
        Point2::new(
            x.map_or(self.written.x, |x| self.written.x + x),
            y.map_or(self.written.y, |y| self.written.y + y),
        )
    }

    /// This place moved by `by`.
    pub(super) fn moved_by(self, by: Vec2<T>) -> Self {
        let [x, y] = self.moved;
        let add = |moved: Option<T>, by| Some(moved.map_or(by, |moved| moved + by));
        Self {
            moved: [add(x, by.x), add(y, by.y)],
            ..self
        }
    }

    /// This place with its coordinate on `axis` written as `at`.
    pub(super) fn written_at(self, axis: CoordinateAxis, at: T) -> Self {
        let mut out = self;
        match axis {
            CoordinateAxis::X => (out.written.x, out.moved[0]) = (at, None),
            CoordinateAxis::Y => (out.written.y, out.moved[1]) = (at, None),
        }
        out
    }

    /// How far the coordinate on `axis` is from `at`, signed toward it.
    pub(super) fn to_coordinate(self, axis: CoordinateAxis, at: T) -> T {
        let from_written = at - axis.of([self.written.x, self.written.y]);
        axis.of(self.moved)
            .map_or(from_written, |moved| from_written - moved)
    }
}
