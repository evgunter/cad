//! **Where a chain's tip stands and which way it heads, held from what
//! the author wrote** (PATHS-DESIGN §2, "The state").
//!
//! Rounding in an outline does not grow with its length: each of the two
//! is the last written value and one sum of what the steps since have
//! added to it. So a leg's displacement is rounded at its own size and not
//! at the sketch's distance from its origin, and a heading's box is as
//! wide as the angles summed and not multiplied at every turn.
//!
//! The chain's vertices are stored rounded once ([`Place::point`]), and
//! what is built between two vertices (a line's recorded chord, an arc's
//! centre) reads them there: a stored segment is what its two ends say.

use geom_core::{Point2, Real, UnitVec2, Vec2};

use super::{CoordinateAxis, turned};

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

    /// The displacement from here to `p`: from what was written, less
    /// what has moved since.
    pub(super) fn to(self, p: Point2<T>) -> Vec2<T> {
        let [x, y] = self.moved;
        let from_written = p - self.written;
        Vec2::new(
            x.map_or(from_written.x, |x| from_written.x - x),
            y.map_or(from_written.y, |y| from_written.y - y),
        )
    }

    /// How far the coordinate on `axis` is from `at`, signed toward it.
    pub(super) fn to_coordinate(self, axis: CoordinateAxis, at: T) -> T {
        let from_written = at - axis.of([self.written.x, self.written.y]);
        axis.of(self.moved)
            .map_or(from_written, |moved| from_written - moved)
    }
}

/// **A tip's direction**: the last written one, turned by the one sum of
/// the angles turned through since, beside the unit ray that says.
#[derive(Clone, Copy, Debug)]
pub(super) struct Heading<T: Real> {
    unit: UnitVec2<T>,
    from: Base<T>,
    /// Whether it runs back along what `from` says (`.cusp()`).
    back: bool,
}

/// What a [`Heading`] is summed from.
#[derive(Clone, Copy, Debug)]
enum Base<T: Real> {
    /// A written angle, every turn since added to it.
    Angle(T),
    /// A direction given as a ray, and the turns since, none where
    /// nothing has turned it.
    Ray(UnitVec2<T>, Option<T>),
}

/// A direction written by its components, or one that a leg's own ends
/// give: nothing has turned it since.
impl<T: Real> From<UnitVec2<T>> for Heading<T> {
    fn from(unit: UnitVec2<T>) -> Self {
        Self {
            unit,
            from: Base::Ray(unit, None),
            back: false,
        }
    }
}

impl<T: Real> Heading<T> {
    /// The direction written as the angle `theta`.
    pub(super) fn of_angle(theta: T) -> Self {
        Self {
            unit: UnitVec2::of_angle(theta),
            from: Base::Angle(theta),
            back: false,
        }
    }

    /// The unit ray.
    pub(super) fn unit(self) -> UnitVec2<T> {
        self.unit
    }

    /// This direction turned by `delta` radians: the angle joins the sum,
    /// and the ray is read off the sum afresh.
    pub(super) fn turned_by(self, delta: T) -> Self {
        let (from, unit) = match self.from {
            Base::Angle(sum) => {
                let sum = sum + delta;
                (Base::Angle(sum), UnitVec2::of_angle(sum))
            }
            Base::Ray(ray, sum) => {
                let sum = sum.map_or(delta, |sum| sum + delta);
                (Base::Ray(ray, Some(sum)), turned(ray, sum))
            }
        };
        Self {
            unit: if self.back { -unit } else { unit },
            from,
            back: self.back,
        }
    }
}

/// The reverse direction, its ray negated and never read off an angle.
impl<T: Real> core::ops::Neg for Heading<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            unit: -self.unit,
            back: !self.back,
            ..self
        }
    }
}
